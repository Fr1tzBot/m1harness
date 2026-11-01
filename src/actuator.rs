#![allow(dead_code)]

use std::io::{Error, ErrorKind, Result};
use crate::serial::{SerialController, SerialType};

//Stepper positions (steps). Sent with every packet, so tune these here without reflashing the 328P.
//0 is the zero switch. Must stay inside POSITION_MIN..=POSITION_MAX or the firmware ignores the packet.
pub const HOME_POSITION: i16 = -800;
pub const PRESSED_POSITION: i16 = -1100;
pub const SCAN_POSITION: i16 = -1070;

//Safe travel range, must match POSITION_MIN/POSITION_MAX in hid/main/actuator.ino
pub const POSITION_MIN: i16 = -1400;
pub const POSITION_MAX: i16 = 0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActuatorAction {
    Zero = 0x01,
    Press = 0x02,
    Release = 0x04,
    Scan = 0x08
}

///[action, hold_s, target lo, target hi, home lo, home hi]
fn encode(action: ActuatorAction, duration_s: u8, target: i16, home: i16) -> [u8; 6] {
    let [tl, th] = target.to_le_bytes();
    let [hl, hh] = home.to_le_bytes();
    [action as u8, duration_s, tl, th, hl, hh]
}

///Send a raw actuator command.
///Press/Scan: move to `target`, hold for `duration_s` (0 = no hold), then return to `home`.
///Release: return to `home` (target ignored). Zero: re-find the zero switch, then go to `home` (target ignored).
pub fn actuate(serial_controller: &mut SerialController, action: ActuatorAction, duration_s: u8, target: i16, home: i16) -> Result<()> {
    for (name, pos) in [("target", target), ("home", home)] {
        if !(POSITION_MIN..=POSITION_MAX).contains(&pos) {
            return Err(Error::new(ErrorKind::InvalidInput,
                format!("{name} position {pos} outside safe range {POSITION_MIN}..={POSITION_MAX}")));
        }
    }
    serial_controller.send(SerialType::Actuator, &encode(action, duration_s, target, home))
}

pub fn press_power_button(serial_controller: &mut SerialController, duration_s: u8) -> Result<()> {
    actuate(serial_controller, ActuatorAction::Press, duration_s, PRESSED_POSITION, HOME_POSITION)
}

pub fn tap_power_button(serial_controller: &mut SerialController) -> Result<()> {
    press_power_button(serial_controller, 0)
}

pub fn scan_fingerprint(serial_controller: &mut SerialController, duration_s: u8) -> Result<()> {
    actuate(serial_controller, ActuatorAction::Scan, duration_s, SCAN_POSITION, HOME_POSITION)
}

pub fn release(serial_controller: &mut SerialController) -> Result<()> {
    actuate(serial_controller, ActuatorAction::Release, 0, HOME_POSITION, HOME_POSITION)
}

pub fn rezero(serial_controller: &mut SerialController) -> Result<()> {
    actuate(serial_controller, ActuatorAction::Zero, 0, HOME_POSITION, HOME_POSITION)
}
