mod hid;
mod keyboard_mouse;
mod logging;
mod power;
mod ssh;
mod serial;

use crate::hid::HidController;

fn main() {
    let hid_controller = HidController::new();
}
