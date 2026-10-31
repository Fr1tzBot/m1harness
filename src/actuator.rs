#![allow(dead_code)]

use std::{io::Result, time::Duration};
use crate::serial::{SerialController, SerialType};

pub struct ActuatorController {
    pub serial_controller: SerialController
}

pub enum ActuatorAction {
    Zero = 0x01,
    Press = 0x02,
    Release = 0x04,
    Scan = 0x08
}

fn encode(action: ActuatorAction, duration_ms: u8) -> [u8; 2] {
    [action as u8, duration_ms]
}

pub fn press_power_button(serial_controller: &mut SerialController, duration_ms: u64) -> Result<()> {
    let duration = Duration::from_millis(duration_ms);
    serial_controller.send(SerialType::Actuator, &encode(ActuatorAction::Press, duration.as_secs() as u8))
}

pub fn tap_power_button(serial_controller: &mut SerialController) -> Result<()> {
    press_power_button(serial_controller, 0)
}

pub fn scan_fingerprint(serial_controller: &mut SerialController, duration_ms: u64) -> Result<()> {
    let duration = Duration::from_millis(duration_ms);
    serial_controller.send(SerialType::Actuator, &encode(ActuatorAction::Scan, duration.as_secs() as u8))
}

pub fn release(serial_controller: &mut SerialController) -> Result<()> {
    serial_controller.send(SerialType::Actuator, &encode(ActuatorAction::Release, 0))
}

pub fn rezero(serial_controller: &mut SerialController) -> Result<()> {
    serial_controller.send(SerialType::Actuator, &encode(ActuatorAction::Zero, 0))
}

