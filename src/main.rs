mod actuator_controller;
mod capture_controller;
mod hid_controller;
mod serial_controller;
mod session_controller;
mod ssh_controller;
mod util;

use crate::serial_controller::SerialController;
use crate::capture_controller::CaptureController;

fn main() {
    let serial_controller = SerialController::new().expect("Failed to initialize Serial Controller");
    let capture_controller = CaptureController::new().expect("Failed to Initialize Capture Controller.");
}
