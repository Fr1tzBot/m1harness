#![allow(dead_code)]

use std::io::Result;
use crate::serial::SerialController;

pub struct ActuatorController {
    serial_controller: SerialController
}

impl ActuatorController {
    pub fn press_power_button(&mut self, duration_ms: u64) -> Result<()> {
        Ok(())
    }

    pub fn tap_power_button(&mut self) {
        self.press_power_button(0);
    }

    pub fn scan_fingerprint(&mut self, duration_ms: u64) -> Result<()> {
        Ok(())
    }

    pub fn rezero(&mut self) -> Result<()> {
        Ok(())
    }
}

