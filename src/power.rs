#![allow(dead_code)]

use std::io::{Error, Result};
use crate::serial::{SerialController, SerialType};

pub struct ActuatorController {
    serial_controller: SerialController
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

impl ActuatorController {
    pub fn new() ->  Result<Self> {
        let serial_controller = match SerialController::new(){
            Ok(s) => s,
            Err(e) => return Err(Error::from(e))
        };
        Ok(Self { serial_controller })
    }

    pub fn press_power_button(&mut self, duration_ms: u8) -> Result<()> {
        self.serial_controller.send(SerialType::Actuator, &encode(ActuatorAction::Press, duration_ms))?;
        Ok(())
    }

    pub fn tap_power_button(&mut self) -> Result<()> {
        self.press_power_button(0)
    }

    pub fn scan_fingerprint(&mut self, duration_ms: u8) -> Result<()> {
        self.serial_controller.send(SerialType::Actuator, &encode(ActuatorAction::Scan, duration_ms))?;
        Ok(())
    }

    pub fn release(&mut self) -> Result<()> {
        self.serial_controller.send(SerialType::Actuator, &encode(ActuatorAction::Release, 0))?;
        Ok(())
    }

    pub fn rezero(&mut self) -> Result<()> {
        self.serial_controller.send(SerialType::Actuator, &encode(ActuatorAction::Zero, 0))?;
        Ok(())
    }
}

