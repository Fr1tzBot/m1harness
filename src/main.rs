mod actuator;
mod capture;
mod hid;
mod log;
mod mcp;
mod serial;
mod ssh;
mod util;

use std::error::Error;

use crate::actuator::{rezero, scan_fingerprint};
use crate::hid::{mouse_move_absolute, mouse_move_relative, press_key, tap_key, type_text};
use crate::serial::SerialController;
use crate::capture::CaptureController;
use crate::log::LogSession;
use crate::ssh::Host;
use crate::ssh::*;
use crate::util::hid::Keystroke;

fn main() -> Result<(), Box<dyn Error>>{
    let mut serial = SerialController::new()?;
    let mut capture = CaptureController::new()?;
    // let mut log_session = LogSession::new()?;
    // mcp::run(serial, capture, log_session)?;

    //SSH Functionality:
    // println!("{}", ssh_exec(Host::Linux, "echo hello from stdout!")?.0);
    // println!("{}", ssh_exec(Host::Linux, ">&2 echo hello from stderr!")?.1);
    // ssh_get_file(Host::Linux, "/home/fritz/timmy", "/home/fritz/timmy")?;
    // ssh_put_file(Host::Linux, "/home/fritz/janice", "/home/fritz/janice")?;
    // println!("{}", ssh_exec(Host::Macos, "echo hello from stdout!")?.0);
    // println!("{}", ssh_exec(Host::Macos, ">&2 echo hello from stderr!")?.1);
    // ssh_get_file(Host::Macos, "/Users/fritz/timmy",  "/home/fritz/timmy")?;
    // ssh_put_file(Host::Macos, "/home/fritz/janice", "/Users/fritz/janice")?;

    //Keybaord Functionality:
    // press_key(&mut serial, Keystroke::from_char('a')?, 3000)?;
    // tap_key(&mut serial, Keystroke::from_char('\n')?)?;
    // type_text(&mut serial, "Hello World!;\n")?;
    // type_text(&mut serial, "`1234567890-=~!@#$%^&*()_+qwertyuiop[]\\QWERTYUIOP{}|asdfghjkl;'ASDFGHJKL:\"zxcvbnm,./ZXCVBNM<>?\n")?;

    //Mouse Functionality:
    // mouse_move_relative(&mut serial, 100, 100, 0, &[])?;
    // mouse_move_absolute(&mut serial, 50000, 50000, 0, &[])?;

    //Macos Screen Capture:
    // ssh_exec(Host::Macos, "screencapture temp.png")?;

    rezero(&mut serial)?;

    Ok(())
}
