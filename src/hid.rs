#![allow(dead_code)]
use std::thread::sleep;
use std::time::Duration;
use std::io::{Error, ErrorKind, Result};

use crate::serial::{SerialController, SerialType};
use crate::util::math;
use crate::util::hid::{Keystroke, MouseButton};
use crate::util::hid;
///Press a given key and hold for the specified time before releasing
pub fn press_key(serial_controller: &mut SerialController, keystroke: Keystroke, duration_ms: u64) -> Result<()> {
    serial_controller.send(SerialType::Keyboard, &keystroke.encode())?; // key down
    sleep(Duration::from_millis(duration_ms));
    serial_controller.send(SerialType::Keyboard, &[0; 8])?;
    Ok(())
}

///Tap a given key as fast as we can
pub fn tap_key(serial_controller: &mut SerialController, keystroke: Keystroke) -> Result<()> {
    press_key(serial_controller, keystroke, 0)?;
    Ok(())
}

pub fn type_text(serial_controller: &mut SerialController, text: &str) -> Result<()> {
    for c in text.chars() {
        tap_key(
            serial_controller,
            Keystroke::from_char(c)?
        )?;
    }
    Ok(())
}

pub fn mouse_move_relative(serial_controller: &mut SerialController, dx: i8, dy: i8, dscroll: i8, buttons: &[MouseButton]) -> Result<()>{
    serial_controller.send(SerialType::Mouse, &[hid::encode_mousebuttons(buttons), dx as u8, dy as u8, dscroll as u8])
}

///Max HID absolute coordinate (descriptor uses a signed 16-bit logical max)
pub const ABS_MAX: u16 = 32767;

///Send a single raw absolute mouse report, x/y in 0..=ABS_MAX (clamped)
fn send_absolute(serial_controller: &mut SerialController, x: u16, y: u16, dscroll: i8, buttons: &[MouseButton]) -> Result<()> {
    let [xl, xh] = x.min(ABS_MAX).to_le_bytes();
    let [yl, yh] = y.min(ABS_MAX).to_le_bytes();
    serial_controller.send(SerialType::MouseAbsolute, &[hid::encode_mousebuttons(buttons), xl, xh, yl, yh, dscroll as u8])
}

///Move to an absolute position, x/y in 0..=ABS_MAX (clamped), then scroll there if dscroll != 0
pub fn mouse_move_absolute(serial_controller: &mut SerialController, x: u16, y: u16, dscroll: i8, buttons: &[MouseButton]) ->  Result<()> {
    let x = x.min(ABS_MAX);
    // Hosts drop absolute reports whose position hasn't changed since the last one (including
    // (0,0) right after enumeration), even if another pointer moved the cursor since.
    // Step one unit away first so the real target always registers as a change.
    let nudge_x = if x > 0 { x - 1 } else { x + 1 };
    send_absolute(serial_controller, nudge_x, y, 0, buttons)?;
    send_absolute(serial_controller, x, y, 0, buttons)?;
    // Scroll as its own report: hosts apply the wheel before the motion when both share a report,
    // which scrolls whatever was under the old cursor position
    if dscroll != 0 {
        send_absolute(serial_controller, x, y, dscroll, buttons)?;
    }
    Ok(())
}



pub fn mouse_drag(serial_controller: &mut SerialController, x1: u16, y1: u16, x2: u16, y2: u16, buttons: &[MouseButton], duration_ms: u64) -> Result<()>{
    // each send already sleeps for the serial pacing delay, so steps can't be shorter than that
    let step_ms = SerialController::send_delay_ms().max(10);
    let steps = (duration_ms / step_ms).max(1);
    let delay = Duration::from_millis((duration_ms / steps).saturating_sub(SerialController::send_delay_ms()));

    // 1. Move to the start with no buttons held, and let the cursor settle
    mouse_move_absolute(serial_controller, x1, y1, 0, &[])?;
    sleep(Duration::from_millis(20));

    // 2. Press at the start position
    send_absolute(serial_controller, x1, y1, 0, buttons)?;
    sleep(Duration::from_millis(20));

    // 3. Move toward the target with the button held
    for i in 1..=steps {
        let x = math::lerp(x1, x2, i, steps);
        let y = math::lerp(y1, y2, i, steps);
        send_absolute(serial_controller, x, y, 0, buttons)?;
        sleep(delay);
    }

    // 4. Release at the target (same coordinates, so the cursor doesn't jump)
    send_absolute(serial_controller, x2, y2, 0, &[])?;
    Ok(())
}

pub fn mouse_click(serial_controller: &mut SerialController, button: MouseButton, x: u16, y: u16) -> Result<()> {
    //1. move to specified position, give the cursor time to land before pressing
    mouse_move_absolute(serial_controller, x, y, 0, &[])?;
    sleep(Duration::from_millis(20));
    //2. Click mouse, hold long enough that press and release land in separate USB reports
    send_absolute(serial_controller, x, y, 0, &[button])?;
    sleep(Duration::from_millis(30));
    //3. Release mouse
    send_absolute(serial_controller, x, y, 0, &[])?;
    Ok(())
}

