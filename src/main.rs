mod actuator;
mod capture;
mod hid;
mod serial;
mod log;
mod ssh;
mod util;

use crate::serial::SerialController;
use crate::capture::CaptureController;

fn main() {
    let serial = SerialController::new().expect("Failed to initialize Serial Controller");
    let capture = CaptureController::new().expect("Failed to Initialize Capture Controller.");
    let log_file = log::new_log();
}
