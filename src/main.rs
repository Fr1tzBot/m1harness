mod actuator;
mod capture;
mod hid;
mod serial;
mod log;
mod ssh;
mod util;

use std::error::Error;

use crate::serial::SerialController;
use crate::capture::CaptureController;
use crate::log::LogSession;
use crate::ssh::Host;
use crate::ssh::*;

fn main() -> Result<(), Box<dyn Error>>{
    let mut serial = SerialController::new()?;
    let mut capture = CaptureController::new()?;
    let mut log_session = LogSession::new()?;
    capture.capture(&log_session.get_capture_path()?)?;
    println!("{}", ssh_exec(Host::Linux, "echo hello world!")?.0);
    Ok(())
}
