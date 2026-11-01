mod actuator;
mod capture;
mod hid;
mod serial;
mod log;
mod ssh;
mod util;

use std::error::Error;

use crate::actuator::scan_fingerprint;
use crate::hid::{mouse_move_relative, press_key, tap_key, type_text};
use crate::serial::SerialController;
use crate::capture::CaptureController;
use crate::log::LogSession;
use crate::ssh::Host;
use crate::ssh::*;
use crate::util::hid::Keystroke;

fn main() -> Result<(), Box<dyn Error>>{
    let mut serial = SerialController::new()?;
    // let mut capture = CaptureController::new()?;
    // let mut log_session = LogSession::new()?;
    // capture.capture(&log_session.get_capture_path()?)?;
    // println!("{}", ssh_exec(Host::Linux, "echo hello world!")?.0);

    //Keybaord Functionality:
    press_key(&mut serial, Keystroke::from_char('a')?, 3000)?;
    tap_key(&mut serial, Keystroke::from_char('\n')?)?;
    type_text(&mut serial, "Hello World!;\n")?;

    mouse_move_relative(&mut serial, 100, 100, 0, &[])?;
    Ok(())
}
