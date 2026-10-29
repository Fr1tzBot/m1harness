mod hid_controller;
mod util;
mod logging;
mod actuator_controller;
mod ssh;
mod serial;

use crate::serial::SerialController;

fn main() {
    let serial_controller = SerialController::new().expect("Failed to initialize Serial Controller");
}
