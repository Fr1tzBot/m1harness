# m1harness

A hardware-in-the-loop harness for fully remote, hands-off development on an Apple Silicon (M1) MacBook Air.

m1harness lets a separate Linux controller machine drive an M1 laptop the way a person sitting in front of it
would: typing on its keyboard, moving its mouse, pressing its power button, touching its Touch ID sensor, watching
its screen, and running commands over SSH on either of its operating systems (macOS or Linux). Every one of these
capabilities is exposed as a tool through a [Model Context Protocol](https://modelcontextprotocol.io) (MCP) server,
so an AI agent can operate the machine end to end, including through reboots, boot pickers and login screens
where SSH is not available.

> **Status:** experimental personal project, built with heavy use of AI/LLM tools. Hardware addresses, paths and
> calibration values are currently hard-coded for one specific setup (see [Configuration](#configuration)).

## Not affiliated with Asahi Linux

This is a standalone personal project built with heavy use of AI/LLM tools. It is **not affiliated with, endorsed
by, or associated with Asahi Linux** in any way. It uses m1n1 as an external tool only.

Nothing from this project (code, traces, findings, or drivers) is or will be contributed to Asahi Linux, m1n1, or
the Linux kernel. Asahi Linux forbids AI-assisted contributions (see https://asahilinux.org/llm-policy/), so please
don't submit anything derived from this repository to those projects, and don't ask their maintainers for support
with it. Any eventual driver will be a standalone program.

## Contents

- [Architecture](#architecture)
- [Hardware](#hardware)
- [MCP tools](#mcp-tools)
- [Repository layout](#repository-layout)
- [Building](#building)
- [Configuration](#configuration)
- [Serial protocol](#serial-protocol)
- [Logging](#logging)
- [Safety notes](#safety-notes)
- [License](#license)

## Architecture

```
                    ┌──────────────────────────── controller (Linux) ────────────────────────────┐
  MCP client  ◄──►  │  m1harness (Rust)                                                          │
  (stdio)           │   ├─ hid / actuator ──► RS-232 (/dev/ttyS0, 38400 8N1)                     │
                    │   ├─ capture ─────────► V4L2 video device (index 0)                        │
                    │   ├─ ssh ─────────────► TCP/22 on the target (macOS and Linux)             │
                    │   └─ log ─────────────► markdown session log + captured frames             │
                    └──────────────┬─────────────────────────────────────────────────────────────┘
                                   │ RS-232
                    ┌──────────────▼──────────────── Arduino Uno R3 ─────────────────────────────┐
                    │  ATmega328P  (hid/main)                                                    │
                    │   ├─ SoftwareSerial RX on pin 2 (inverted RS-232 levels)                   │
                    │   ├─ actuator frames ──► stepper motor (power button / Touch ID)           │
                    │   └─ HID frames ───────► UART 115200 ──► ATmega16U2  (hid/usb, LUFA)       │
                    └──────────────────────────────────────────────────────────┬─────────────────┘
                                                                               │ USB HID
                                                                               │ (keyboard + mouse)
                                                                       ┌───────▼────────┐
                                                                       │  M1 MacBook Air │
                                                                       └────────────────┘
```

The Uno's ATmega16U2, normally a USB-to-serial bridge, is reflashed with custom LUFA firmware so that it
enumerates on the target as a composite USB keyboard, relative mouse and absolute-position mouse. The ATmega328P
receives commands from the controller, forwards HID frames to the 16U2 over the board's internal UART, and drives
the stepper actuator directly.

## Hardware

| Component | Purpose |
| --- | --- |
| Linux controller with an RS-232 port | Runs m1harness; talks to the Arduino over `/dev/ttyS0` |
| Arduino Uno R3 | ATmega328P command router and stepper driver; ATmega16U2 USB HID device |
| 4-wire stepper motor (2048 steps/rev) on a driver board, plus a zero/limit switch | Presses the power button and Touch ID sensor |
| Conductive actuator tip | Enrolled as a fingerprint in macOS so the actuator can unlock Touch ID |
| HDMI capture device (or camera) exposed via V4L2 | Lets the controller see the target's screen |
| Single-port USB-C hub | Carries HDMI out, the HID device and an external drive to the laptop |
| SSH access to both macOS and Linux on the target | Command execution and file transfer once an OS is up |

### Wiring

RS-232 from the controller into the Uno (see [`hid/README.md`](hid/README.md)):

- DB9 pin 5 (GND) → Arduino GND
- DB9 pin 3 (TXD) → Arduino pin 2 through a 20 kΩ resistor
- 1N4148 diode from Arduino pin 2 to ground (cathode on pin 2) to clamp the negative RS-232 swing

Stepper driver inputs IN1–IN4 connect to Arduino pins 8, 10, 9 and 11; the zero/limit switch is on pin 12
(see [`hid/main/actuator.ino`](hid/main/actuator.ino)).

## MCP tools

The server speaks newline-delimited JSON-RPC 2.0 over stdin/stdout (MCP protocol version `2025-06-18`).

| Tool | Description |
| --- | --- |
| `press_key` | Press a key, optionally with modifiers (`ctrl`, `shift`, `alt`, `gui`, left/right variants), and hold it for `duration_ms` |
| `type_text` | Type an ASCII string using a US QWERTY layout |
| `mouse_move_relative` | Move by `dx`/`dy` (−128…127), with optional scroll and held buttons |
| `mouse_move_absolute` | Move to absolute HID coordinates `x`/`y` (0…32767) |
| `mouse_click` | Move to an absolute position and click `left`, `right`, `middle`, `back` or `forward` |
| `mouse_drag` | Press at one position, drag to another over `duration_ms`, release |
| `power_button_press` | Hold the power button with the actuator for `duration_s` seconds |
| `power_button_tap` | Tap the power button |
| `scan_fingerprint` | Hold the actuator on the Touch ID sensor for `duration_s` seconds |
| `actuator_release` | Return the actuator to its home position |
| `actuator_rezero` | Re-find the limit switch, then return home |
| `capture_image` | Grab a fresh frame of the target's screen; returned to the client and saved to the session log |
| `ssh_exec` | Run a command on the `macos` or `linux` host; returns exit code, stdout and stderr |
| `ssh_get_file` | Download a file from a host over SFTP |
| `ssh_put_file` | Upload a file to a host over SFTP (overwrites) |
| `log_event` | Append a note to the session log |

Actuator tools accept optional `position` and `home` overrides (in steps, within −1400…0) so travel can be tuned
live without reflashing firmware.

## Repository layout

```
src/                 Rust controller
  main.rs            Entry point
  mcp.rs             MCP server and tool definitions
  serial.rs          Framed RS-232 link to the Arduino
  hid.rs             Keyboard and mouse commands
  actuator.rs        Stepper positions and actuator commands
  capture.rs         V4L2 frame capture (nokhwa)
  ssh.rs             SSH/SFTP to the target's macOS and Linux installs
  log.rs             Per-session markdown log
  util/              HID keycode tables and helpers
hid/
  main/              ATmega328P sketch: RS-232 receiver, frame router, stepper control
  usb/               ATmega16U2 LUFA firmware: composite keyboard/mouse/absolute-mouse device
  uno_linkstats/     Diagnostic sketch for measuring RS-232 link quality
  lufa/              LUFA submodule
  serial_hid.hex     Prebuilt 16U2 HID firmware (older build)
  stock_uno_16u2.hex Stock Uno 16U2 USB-serial firmware, for restoring the board
m1n1/                m1n1 submodule (Apple Silicon bootloader / hypervisor tooling)
shell.nix            Dev shell for the controller and firmware
m1n1.nix             Separate dev shell for building m1n1 and its proxyclient
layout.md            Design notes and the original function list
```

## Building

The project uses Nix for its toolchains. Clone with submodules:

```sh
git clone --recurse-submodules <repo-url>
cd m1harness
nix-shell            # or `direnv allow` (the repo ships a `use nix` .envrc)
```

### Controller

```sh
cargo build --release
```

`src/main.rs` currently contains commented-out examples for exercising each subsystem directly. To run the MCP
server, enable the `LogSession::new()` and `mcp::run(...)` lines in `main`, then register the binary with your MCP
client as a stdio server. Unsafe Rust is forbidden crate-wide (`unsafe_code = "forbid"`).

### Arduino firmware

From `hid/`:

```sh
make setup     # one-time arduino-cli config
make deploy    # build both firmwares, upload the 328P sketch, then flash the 16U2 over DFU
```

`make deploy` uploads the 328P sketch over `/dev/ttyACM0`, then pauses: short the 16U2's reset pins to enter DFU
mode, confirm it appears in `lsusb`, and press Enter to flash the HID firmware. Flashing uses `doas`; substitute
`sudo` if needed. `make clean` restores the stock USB-serial firmware. The 328P sketch requires the
`AccelStepper` Arduino library.

### m1n1

```sh
nix-shell m1n1.nix --run 'make -C m1n1 -j$(nproc)'
```

## Configuration

Settings are currently compile-time constants:

| Setting | Location |
| --- | --- |
| Target SSH addresses, username, key path, password-file path | `src/ssh.rs` |
| Serial port, baud rate and pacing delay | `src/serial.rs` |
| Actuator home, press and scan positions; safe travel range | `src/actuator.rs` (range must match `hid/main/actuator.ino`) |
| Log output directory | `src/log.rs` |
| Capture device | `src/capture.rs` (V4L2 index 0) |

SSH authenticates with the configured private key first and falls back to a password read from a local file outside
the repository. Never commit credentials.

## Serial protocol

Controller → 328P frames, at 38400 baud 8N1:

```
[0xAA] [TYPE] [PAYLOAD ...] [CHECKSUM]
```

| Type | Meaning | Payload |
| --- | --- | --- |
| `0x01` | Keyboard report | 8 bytes: modifiers, reserved, 6 keycodes |
| `0x02` | Relative mouse | 4 bytes: buttons, dx, dy, wheel (int8) |
| `0x04` | Actuator | 6 bytes: action, hold seconds, target (int16 LE), home (int16 LE) |
| `0x08` | Absolute mouse | 6 bytes: buttons, x (uint16 LE), y (uint16 LE), wheel |

The checksum is the XOR of the type and payload bytes. The 328P handles actuator frames itself and forwards HID
frames unchanged to the 16U2 at 115200 baud. Actuator actions are `0x01` zero, `0x02` press, `0x04` release and
`0x08` scan.

## Logging

Each MCP session creates a timestamped directory containing a markdown log (`log-<unix time>.md`) and every
captured frame (`capture-<n>.jpg`). Images are linked relatively, so the log renders wherever the directory is
mounted.

## Safety notes

- **The MCP server grants full control of the target**, including arbitrary shell commands over SSH. Only connect
  it to clients and agents you trust, and use a dedicated, limited account on the target.
- The actuator physically presses hardware. Positions are range-checked on both the controller and the firmware;
  re-zero after power loss and keep travel limits conservative.
- The stepper coils are de-energised when idle to avoid heat build-up.

## License

m1harness is licensed under the [GNU General Public License v3.0](LICENSE).

Submodules and vendored firmware keep their own licenses: [LUFA](https://github.com/abcminiuser/lufa) (MIT-style)
and [m1n1](https://github.com/AsahiLinux/m1n1) (MIT).
