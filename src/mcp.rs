//! Minimal MCP (Model Context Protocol) server over stdio.
//!
//! Transport: newline-delimited JSON-RPC 2.0 on stdin/stdout.
//! IMPORTANT: stdout is the protocol channel, so nothing else may print to it.
//! Use `eprintln!` for diagnostics (see notes about `println!` in log.rs).
//!
//! Extra Cargo dependencies: serde_json = "1", base64 = "0.22"
#![allow(dead_code)]

use std::io::{self, BufRead, Write};

use base64::{engine::general_purpose::STANDARD, Engine as _};
use serde_json::{json, Value};

use crate::actuator::{self, ActuatorAction};
use crate::capture::CaptureController;
use crate::hid;
use crate::log::LogSession;
use crate::serial::SerialController;
use crate::ssh::{self, Host};
use crate::util::hid::{Key, Keystroke, Modifiers, MouseButton};

const PROTOCOL_VERSION: &str = "2025-06-18";
const SERVER_NAME: &str = "m1harness";
const SERVER_VERSION: &str = "0.1.0";

// ---------------------------------------------------------------------------
// Server state
// ---------------------------------------------------------------------------

pub struct McpServer {
    serial: SerialController,
    capture: CaptureController,
    log: LogSession,
}

/// Run the MCP server until stdin closes.
pub fn run(
    serial: SerialController,
    capture: CaptureController,
    log: LogSession,
) -> io::Result<()> {
    McpServer { serial, capture, log }.serve()
}

impl McpServer {
    fn serve(&mut self) -> io::Result<()> {
        let stdin = io::stdin();
        let stdout = io::stdout();
        eprintln!("MCP server '{SERVER_NAME}' listening on stdio");

        for line in stdin.lock().lines() {
            let line = line?;
            if line.trim().is_empty() {
                continue;
            }

            let response = match serde_json::from_str::<Value>(&line) {
                Ok(Value::Array(batch)) => {
                    let out: Vec<Value> = batch.iter().filter_map(|m| self.handle(m)).collect();
                    if out.is_empty() { None } else { Some(Value::Array(out)) }
                }
                Ok(msg) => self.handle(&msg),
                Err(e) => Some(rpc_error(Value::Null, -32700, &format!("Parse error: {e}"))),
            };

            if let Some(resp) = response {
                let mut out = stdout.lock();
                writeln!(out, "{resp}")?;
                out.flush()?;
            }
        }
        Ok(())
    }

    /// Handle one JSON-RPC message. Returns None for notifications.
    fn handle(&mut self, msg: &Value) -> Option<Value> {
        let id = msg.get("id").cloned()?; // no id => notification, no reply
        let method = msg.get("method").and_then(Value::as_str).unwrap_or("");
        let params = msg.get("params").cloned().unwrap_or(json!({}));

        Some(match method {
            "initialize" => {
                // Echo the client's protocol version if given, otherwise ours.
                let version = params
                    .get("protocolVersion")
                    .and_then(Value::as_str)
                    .unwrap_or(PROTOCOL_VERSION);
                rpc_result(
                    id,
                    json!({
                        "protocolVersion": version,
                        "capabilities": { "tools": { "listChanged": false } },
                        "serverInfo": { "name": SERVER_NAME, "version": SERVER_VERSION }
                    }),
                )
            }
            "ping" => rpc_result(id, json!({})),
            "tools/list" => rpc_result(id, json!({ "tools": tool_definitions() })),
            "tools/call" => {
                let Some(name) = params.get("name").and_then(Value::as_str) else {
                    return Some(rpc_error(id, -32602, "Missing tool name"));
                };
                let args = params.get("arguments").cloned().unwrap_or(json!({}));
                let result = match self.call_tool(name, &args) {
                    Ok(content) => json!({ "content": content, "isError": false }),
                    Err(e) => json!({ "content": [text(&e)], "isError": true }),
                };
                rpc_result(id, result)
            }
            _ => rpc_error(id, -32601, &format!("Method not found: {method}")),
        })
    }

    // -----------------------------------------------------------------------
    // Tool dispatch
    // -----------------------------------------------------------------------

    fn call_tool(&mut self, name: &str, args: &Value) -> Result<Vec<Value>, String> {
        match name {
            // ---- Keyboard ----
            "press_key" => {
                let key = req_str(args, "key")?;
                let mods = parse_modifiers(args)?;
                let duration = opt_int(args, "duration_ms", 0, 0, 60_000)? as u64;
                let ks = parse_keystroke(key, mods)?;
                hid::press_key(&mut self.serial, ks, duration).map_err(io_err)?;
                Ok(vec![text("Key pressed")])
            }
            "type_text" => {
                let t = req_str(args, "text")?;
                hid::type_text(&mut self.serial, t).map_err(io_err)?;
                Ok(vec![text(&format!("Typed {} characters", t.chars().count()))])
            }

            // ---- Mouse ----
            "mouse_move_relative" => {
                let dx = req_int(args, "dx", -128, 127)? as i8;
                let dy = req_int(args, "dy", -128, 127)? as i8;
                let scroll = opt_int(args, "scroll", 0, -128, 127)? as i8;
                let buttons = parse_buttons(args, "buttons", &[])?;
                hid::mouse_move_relative(&mut self.serial, dx, dy, scroll, &buttons)
                    .map_err(io_err)?;
                Ok(vec![text("Mouse moved (relative)")])
            }
            "mouse_move_absolute" => {
                let x = req_int(args, "x", 0, 32_767)? as u16;
                let y = req_int(args, "y", 0, 32_767)? as u16;
                let scroll = opt_int(args, "scroll", 0, -128, 127)? as i8;
                let buttons = parse_buttons(args, "buttons", &[])?;
                hid::mouse_move_absolute(&mut self.serial, x, y, scroll, &buttons)
                    .map_err(io_err)?;
                Ok(vec![text("Mouse moved (absolute)")])
            }
            "mouse_click" => {
                let x = req_int(args, "x", 0, 32_767)? as u16;
                let y = req_int(args, "y", 0, 32_767)? as u16;
                let button = parse_buttons(args, "button", &[MouseButton::LEFT])?
                    .first()
                    .copied()
                    .unwrap_or(MouseButton::LEFT);
                hid::mouse_click(&mut self.serial, button, x, y).map_err(io_err)?;
                Ok(vec![text("Mouse clicked")])
            }
            "mouse_drag" => {
                let x1 = req_int(args, "x1", 0, 32_767)? as u16;
                let y1 = req_int(args, "y1", 0, 32_767)? as u16;
                let x2 = req_int(args, "x2", 0, 32_767)? as u16;
                let y2 = req_int(args, "y2", 0, 32_767)? as u16;
                let duration = opt_int(args, "duration_ms", 500, 1, 60_000)? as u64;
                let buttons = parse_buttons(args, "buttons", &[MouseButton::LEFT])?;
                hid::mouse_drag(&mut self.serial, x1, y1, x2, y2, &buttons, duration)
                    .map_err(io_err)?;
                Ok(vec![text("Mouse dragged")])
            }

            // ---- Actuator ----
            // position/home are optional overrides of the defaults in actuator.rs, for tuning
            "power_button_press" => {
                let d = opt_int(args, "duration_s", 0, 0, 255)? as u8;
                let (target, home) = parse_positions(args, actuator::PRESSED_POSITION)?;
                actuator::actuate(&mut self.serial, ActuatorAction::Press, d, target, home).map_err(io_err)?;
                Ok(vec![text(&format!("Power button pressed for {d}s (position {target}, home {home})"))])
            }
            "power_button_tap" => {
                actuator::tap_power_button(&mut self.serial).map_err(io_err)?;
                Ok(vec![text("Power button tapped")])
            }
            "scan_fingerprint" => {
                let d = opt_int(args, "duration_s", 1, 0, 255)? as u8;
                let (target, home) = parse_positions(args, actuator::SCAN_POSITION)?;
                actuator::actuate(&mut self.serial, ActuatorAction::Scan, d, target, home).map_err(io_err)?;
                Ok(vec![text(&format!("Fingerprint scan actuated for {d}s (position {target}, home {home})"))])
            }
            "actuator_release" => {
                let (_, home) = parse_positions(args, actuator::HOME_POSITION)?;
                actuator::actuate(&mut self.serial, ActuatorAction::Release, 0, home, home).map_err(io_err)?;
                Ok(vec![text(&format!("Actuators released (home {home})"))])
            }
            "actuator_rezero" => {
                let (_, home) = parse_positions(args, actuator::HOME_POSITION)?;
                actuator::actuate(&mut self.serial, ActuatorAction::Zero, 0, home, home).map_err(io_err)?;
                Ok(vec![text(&format!("Actuators re-zeroed (home {home})"))])
            }

            // ---- Screen capture (camera) ----
            "capture_image" => {
                let path = self.log.get_capture_path().map_err(io_err)?;
                self.capture.capture(&path).map_err(|e| e.to_string())?;
                let bytes = std::fs::read(&path).map_err(io_err)?;
                Ok(vec![
                    json!({
                        "type": "image",
                        "data": STANDARD.encode(bytes),
                        "mimeType": "image/jpeg"
                    }),
                    text(&format!("Saved to {path}")),
                ])
            }

            // ---- SSH ----
            "ssh_exec" => {
                let host = parse_host(args)?;
                let cmd = req_str(args, "command")?;
                let (stdout, stderr, code) = ssh::ssh_exec(host, cmd).map_err(io_err)?;
                Ok(vec![text(&format!(
                    "exit code: {code}\n--- stdout ---\n{stdout}\n--- stderr ---\n{stderr}"
                ))])
            }
            "ssh_get_file" => {
                let host = parse_host(args)?;
                let remote = req_str(args, "remote_path")?;
                let local = req_str(args, "local_path")?;
                ssh::ssh_get_file(host, remote, local).map_err(io_err)?;
                Ok(vec![text(&format!("Downloaded {remote} -> {local}"))])
            }
            "ssh_put_file" => {
                let host = parse_host(args)?;
                let local = req_str(args, "local_path")?;
                let remote = req_str(args, "remote_path")?;
                ssh::ssh_put_file(host, local, remote).map_err(io_err)?;
                Ok(vec![text(&format!("Uploaded {local} -> {remote}"))])
            }

            // ---- Logging ----
            "log_event" => {
                let data = req_str(args, "text")?;
                self.log.log_event(data).map_err(io_err)?;
                Ok(vec![text("Logged")])
            }

            other => Err(format!("Unknown tool: {other}")),
        }
    }
}

// ---------------------------------------------------------------------------
// Tool definitions (JSON schemas)
// ---------------------------------------------------------------------------

fn tool(name: &str, description: &str, props: Value, required: &[&str]) -> Value {
    json!({
        "name": name,
        "description": description,
        "inputSchema": {
            "type": "object",
            "properties": props,
            "required": required
        }
    })
}

fn int_prop(desc: &str, min: i64, max: i64) -> Value {
    json!({ "type": "integer", "minimum": min, "maximum": max, "description": desc })
}

fn str_prop(desc: &str) -> Value {
    json!({ "type": "string", "description": desc })
}

fn buttons_prop(desc: &str) -> Value {
    json!({
        "type": "array",
        "items": { "type": "string", "enum": ["left", "right", "middle", "back", "forward"] },
        "description": desc
    })
}

fn position_prop(desc: &str) -> Value {
    int_prop(desc, actuator::POSITION_MIN as i64, actuator::POSITION_MAX as i64)
}

fn host_prop() -> Value {
    json!({ "type": "string", "enum": ["linux", "macos"], "description": "Target host" })
}

fn tool_definitions() -> Vec<Value> {
    vec![
        tool(
            "press_key",
            "Press a key (optionally with modifiers) on the target's USB keyboard and release it. \
             `key` is a single US-layout character (e.g. \"a\", \"A\", \"!\") or a name such as \
             enter, escape, tab, space, backspace, delete, capslock, up, down, left, right, home, \
             end, pageup, pagedown, insert, printscreen, f1..f24.",
            json!({
                "key": str_prop("Character or key name"),
                "modifiers": {
                    "type": "array",
                    "items": { "type": "string", "enum": ["ctrl", "shift", "alt", "gui",
                        "lctrl", "lshift", "lalt", "lgui", "rctrl", "rshift", "ralt", "rgui"] },
                    "description": "Modifier keys to hold (gui = Cmd/Windows/Super)"
                },
                "duration_ms": int_prop("How long to hold the key (default 0 = tap)", 0, 60000)
            }),
            &["key"],
        ),
        tool(
            "type_text",
            "Type a string on the target's keyboard (US QWERTY layout, ASCII only).",
            json!({ "text": str_prop("Text to type") }),
            &["text"],
        ),
        tool(
            "mouse_move_relative",
            "Move the mouse by a relative offset, optionally scrolling and/or holding buttons.",
            json!({
                "dx": int_prop("Horizontal delta", -128, 127),
                "dy": int_prop("Vertical delta", -128, 127),
                "scroll": int_prop("Scroll wheel delta (default 0)", -128, 127),
                "buttons": buttons_prop("Buttons held during the move")
            }),
            &["dx", "dy"],
        ),
        tool(
            "mouse_move_absolute",
            "Move the mouse to an absolute position (HID absolute coordinates, 0-32767).",
            json!({
                "x": int_prop("X position", 0, 32767),
                "y": int_prop("Y position", 0, 32767),
                "scroll": int_prop("Scroll wheel delta (default 0)", -128, 127),
                "buttons": buttons_prop("Buttons held during the move")
            }),
            &["x", "y"],
        ),
        tool(
            "mouse_click",
            "Move to an absolute position and click a mouse button.",
            json!({
                "x": int_prop("X position", 0, 32767),
                "y": int_prop("Y position", 0, 32767),
                "button": { "type": "string",
                    "enum": ["left", "right", "middle", "back", "forward"],
                    "description": "Button to click (default left)" }
            }),
            &["x", "y"],
        ),
        tool(
            "mouse_drag",
            "Press at (x1,y1), drag to (x2,y2) with the button held, then release.",
            json!({
                "x1": int_prop("Start X", 0, 32767),
                "y1": int_prop("Start Y", 0, 32767),
                "x2": int_prop("End X", 0, 32767),
                "y2": int_prop("End Y", 0, 32767),
                "buttons": buttons_prop("Buttons to hold (default [left])"),
                "duration_ms": int_prop("Drag duration (default 500)", 1, 60000)
            }),
            &["x1", "y1", "x2", "y2"],
        ),
        tool(
            "power_button_press",
            "Press the target's power button with the actuator and hold it for duration_s seconds.",
            json!({
                "duration_s": int_prop("Hold time in seconds (default 0 = tap)", 0, 255),
                "position": position_prop("Pressed stepper position (default from actuator.rs)"),
                "home": position_prop("Stepper position to return to (default from actuator.rs)")
            }),
            &[],
        ),
        tool(
            "power_button_tap",
            "Tap the target's power button with the actuator.",
            json!({}),
            &[],
        ),
        tool(
            "scan_fingerprint",
            "Actuate the fingerprint scanner (Touch ID) for duration_s seconds.",
            json!({
                "duration_s": int_prop("Scan time in seconds (default 1)", 0, 255),
                "position": position_prop("Scan stepper position (default from actuator.rs)"),
                "home": position_prop("Stepper position to return to (default from actuator.rs)")
            }),
            &[],
        ),
        tool(
            "actuator_release",
            "Release any actuator currently pressed.",
            json!({ "home": position_prop("Stepper position to return to (default from actuator.rs)") }),
            &[],
        ),
        tool(
            "actuator_rezero",
            "Re-zero the actuator position.",
            json!({ "home": position_prop("Stepper position to go to after zeroing (default from actuator.rs)") }),
            &[],
        ),
        tool(
            "capture_image",
            "Capture a frame from the camera pointed at the target's screen. Returns the image \
             and also saves it in the current log session.",
            json!({}),
            &[],
        ),
        tool(
            "ssh_exec",
            "Run a shell command over SSH on the Linux or macOS host. Returns exit code, stdout, stderr.",
            json!({ "host": host_prop(), "command": str_prop("Command to run") }),
            &["host", "command"],
        ),
        tool(
            "ssh_get_file",
            "Download a file from a remote host over SFTP.",
            json!({
                "host": host_prop(),
                "remote_path": str_prop("Path on the remote host"),
                "local_path": str_prop("Destination path on this machine")
            }),
            &["host", "remote_path", "local_path"],
        ),
        tool(
            "ssh_put_file",
            "Upload a file to a remote host over SFTP (overwrites if it exists).",
            json!({
                "host": host_prop(),
                "local_path": str_prop("Source path on this machine"),
                "remote_path": str_prop("Destination path on the remote host")
            }),
            &["host", "local_path", "remote_path"],
        ),
        tool(
            "log_event",
            "Append a note to the current log session's markdown log.",
            json!({ "text": str_prop("Text to log") }),
            &["text"],
        ),
    ]
}

// ---------------------------------------------------------------------------
// JSON-RPC / content helpers
// ---------------------------------------------------------------------------

fn rpc_result(id: Value, result: Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "result": result })
}

fn rpc_error(id: Value, code: i32, message: &str) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } })
}

fn text(s: &str) -> Value {
    json!({ "type": "text", "text": s })
}

fn io_err(e: io::Error) -> String {
    e.to_string()
}

// ---------------------------------------------------------------------------
// Argument parsing
// ---------------------------------------------------------------------------

fn req_str<'a>(args: &'a Value, key: &str) -> Result<&'a str, String> {
    args.get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("Missing or invalid string argument '{key}'"))
}

fn req_int(args: &Value, key: &str, min: i64, max: i64) -> Result<i64, String> {
    let v = args
        .get(key)
        .and_then(Value::as_i64)
        .ok_or_else(|| format!("Missing or invalid integer argument '{key}'"))?;
    check_range(key, v, min, max)
}

fn opt_int(args: &Value, key: &str, default: i64, min: i64, max: i64) -> Result<i64, String> {
    match args.get(key) {
        None | Some(Value::Null) => Ok(default),
        Some(v) => {
            let v = v
                .as_i64()
                .ok_or_else(|| format!("Argument '{key}' must be an integer"))?;
            check_range(key, v, min, max)
        }
    }
}

fn check_range(key: &str, v: i64, min: i64, max: i64) -> Result<i64, String> {
    if v < min || v > max {
        Err(format!("Argument '{key}' = {v} out of range [{min}, {max}]"))
    } else {
        Ok(v)
    }
}

fn parse_host(args: &Value) -> Result<Host, String> {
    match req_str(args, "host")?.to_ascii_lowercase().as_str() {
        "linux" => Ok(Host::Linux),
        "macos" | "mac" => Ok(Host::Macos),
        other => Err(format!("Unknown host '{other}' (expected 'linux' or 'macos')")),
    }
}

/// Optional (position, home) overrides for actuator tools.
fn parse_positions(args: &Value, default_target: i16) -> Result<(i16, i16), String> {
    let (min, max) = (actuator::POSITION_MIN as i64, actuator::POSITION_MAX as i64);
    let target = opt_int(args, "position", default_target as i64, min, max)? as i16;
    let home = opt_int(args, "home", actuator::HOME_POSITION as i64, min, max)? as i16;
    Ok((target, home))
}

fn button_from_name(name: &str) -> Result<MouseButton, String> {
    match name.to_ascii_lowercase().as_str() {
        "left" => Ok(MouseButton::LEFT),
        "right" => Ok(MouseButton::RIGHT),
        "middle" => Ok(MouseButton::MIDDLE),
        "back" => Ok(MouseButton::BACK),
        "forward" => Ok(MouseButton::FORWARD),
        other => Err(format!("Unknown mouse button '{other}'")),
    }
}

/// Accepts either an array of names or a single string; falls back to `default`.
fn parse_buttons(args: &Value, key: &str, default: &[MouseButton]) -> Result<Vec<MouseButton>, String> {
    match args.get(key) {
        None | Some(Value::Null) => Ok(default.to_vec()),
        Some(Value::String(s)) => Ok(vec![button_from_name(s)?]),
        Some(Value::Array(a)) => a
            .iter()
            .map(|v| {
                v.as_str()
                    .ok_or_else(|| format!("'{key}' must contain strings"))
                    .and_then(button_from_name)
            })
            .collect(),
        Some(_) => Err(format!("'{key}' must be a string or array of strings")),
    }
}

fn parse_modifiers(args: &Value) -> Result<Vec<Modifiers>, String> {
    let Some(v) = args.get("modifiers") else { return Ok(vec![]) };
    if v.is_null() {
        return Ok(vec![]);
    }
    let arr = v.as_array().ok_or("'modifiers' must be an array of strings")?;
    arr.iter()
        .map(|m| {
            let name = m.as_str().ok_or("'modifiers' must contain strings")?;
            match name.to_ascii_lowercase().as_str() {
                "ctrl" | "control" | "lctrl" => Ok(Modifiers::LCTRL),
                "shift" | "lshift" => Ok(Modifiers::LSHIFT),
                "alt" | "option" | "lalt" => Ok(Modifiers::LALT),
                "gui" | "cmd" | "command" | "meta" | "super" | "win" | "lgui" => Ok(Modifiers::LGUI),
                "rctrl" => Ok(Modifiers::RCTRL),
                "rshift" => Ok(Modifiers::RSHIFT),
                "ralt" => Ok(Modifiers::RALT),
                "rgui" => Ok(Modifiers::RGUI),
                other => Err(format!("Unknown modifier '{other}'")),
            }
        })
        .collect()
}

fn named_key(name: &str) -> Option<Key> {
    Some(match name.to_ascii_lowercase().as_str() {
        "enter" | "return" => Key::Enter,
        "escape" | "esc" => Key::Escape,
        "backspace" => Key::Backspace,
        "tab" => Key::Tab,
        "space" => Key::Space,
        "capslock" => Key::CapsLock,
        "printscreen" => Key::PrintScreen,
        "scrolllock" => Key::ScrollLock,
        "pause" => Key::Pause,
        "insert" => Key::Insert,
        "home" => Key::Home,
        "pageup" => Key::PageUp,
        "delete" | "del" => Key::Delete,
        "end" => Key::End,
        "pagedown" => Key::PageDown,
        "right" => Key::Right,
        "left" => Key::Left,
        "down" => Key::Down,
        "up" => Key::Up,
        "numlock" => Key::NumLock,
        "f1" => Key::F1, "f2" => Key::F2, "f3" => Key::F3, "f4" => Key::F4,
        "f5" => Key::F5, "f6" => Key::F6, "f7" => Key::F7, "f8" => Key::F8,
        "f9" => Key::F9, "f10" => Key::F10, "f11" => Key::F11, "f12" => Key::F12,
        "f13" => Key::F13, "f14" => Key::F14, "f15" => Key::F15, "f16" => Key::F16,
        "f17" => Key::F17, "f18" => Key::F18, "f19" => Key::F19, "f20" => Key::F20,
        "f21" => Key::F21, "f22" => Key::F22, "f23" => Key::F23, "f24" => Key::F24,
        _ => return None,
    })
}

fn parse_keystroke(key: &str, extra_mods: Vec<Modifiers>) -> Result<Keystroke, String> {
    let mut ks = if let Some(k) = named_key(key) {
        Keystroke::from(k)
    } else if key.chars().count() == 1 {
        Keystroke::from_char(key.chars().next().unwrap()).map_err(io_err)?
    } else {
        return Err(format!("Unknown key '{key}'"));
    };
    ks.modifiers.extend(extra_mods);
    Ok(ks)
}
