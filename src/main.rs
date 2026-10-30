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

fn main() -> Result<(), Box<dyn Error>>{
    let serial = SerialController::new()?;
    let capture = CaptureController::new()?;
    let log_file = log::new_log()?;
    Ok(())
}
