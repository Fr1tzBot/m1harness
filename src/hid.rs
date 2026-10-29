#![allow(dead_code)]
use std::thread::sleep;
use std::time::Duration;
use std::io::{Error, ErrorKind, Result};

use crate::keyboard_mouse::{Keystroke, MouseButton, encode_mousebuttons};
use crate::serial::{SerialController, SerialType};


pub struct HidController {
    serial_controller: SerialController
}

impl HidController {
    pub fn new() ->  Result<Self> {
        let serial_controller = match SerialController::new(){
            Ok(s) => s,
            Err(e) => return Err(Error::from(e))
        };
        Ok(Self { serial_controller })
    }

    ///Press a given key and hold for the specified time before releasing
    pub fn press_key(&mut self, keystroke: Keystroke, duration_ms: u64) -> Result<()> {
        self.serial_controller.send(SerialType::KEYBOARD, &keystroke.encode())?; // key down
        sleep(Duration::from_millis(duration_ms));
        self.serial_controller.send(SerialType::MOUSE, &[0; 8])?;
        Ok(())
    }

    ///Tap a given key as fast as we can with the given DELAY_MS
    pub fn tap_key(&mut self, keystroke: Keystroke) -> Result<()> {
        self.press_key(keystroke, 0)?;
        Ok(())
    }

    pub fn type_text(&mut self, text: &str) -> Result<()> {
        for c in text.chars() {
            self.tap_key(
                match Keystroke::from_char(c) {
                Some(k) => k,
                None => return Err(Error::new(ErrorKind::InvalidData, format!("Invalid Character {c}.")))
            })?;
        }
        Ok(())
    }

    pub fn mouse_move_relative(&mut self, dx: i8, dy: i8, dscroll: i8, buttons: Vec<MouseButton>) -> Result<()>{
        self.serial_controller.send(SerialType::MOUSE, &[encode_mousebuttons(buttons), dx as u8, dy as u8, dscroll as u8])
    }

    ///Unknown functionality absolute movement
    fn mouse_move_absolute(&mut self, x: u16, y: u16, dscroll: i8, buttons: Vec<MouseButton>) ->  Result<()> {
        let [xl, xh] = x.to_le_bytes();
        let [yl, yh] = y.to_le_bytes();
        self.serial_controller.send(SerialType::MOUSE, &[encode_mousebuttons(buttons), xl, xh, yl, yh, dscroll as u8])
    }


    fn mouse_drag(&mut self, x1: u16, y1: u16, x2: u16, y2: u16, buttons: Vec<MouseButton>, duration_ms: u64) -> Result<()>{
        const STEP_MS: u64 = 10;
        let steps = (duration_ms / STEP_MS).max(1);
        let delay = Duration::from_millis(duration_ms / steps);

        // 1. Move to the start with no buttons held, and let the cursor settle
        self.mouse_move_absolute(x1, x2, 0, vec![])?;
        sleep(Duration::from_millis(20));

        // 2. Press at the start position
        self.mouse_move_absolute(x1, y1, 0, buttons.clone())?;
        sleep(Duration::from_millis(20));

        // 3. Move toward the target with the button held
        for i in 1..=steps {
            let x = lerp(x1, x2, i, steps);
            let y = lerp(y1, y2, i, steps);
            self.mouse_move_absolute(x, y, 0, buttons.clone())?;
            sleep(delay);
        }

        // 4. Release at the target (same coordinates, so the cursor doesn't jump)
        self.mouse_move_absolute(x2, y2, 0, vec![])?;
        Ok(())
    }

    fn mouse_click(&mut self, button: MouseButton, x: u16, y: u16) -> Result<()> {
        //1. move to specified position
        self.mouse_move_absolute(x, y, 0, vec![])?;
        //2. Click mouse
        self.mouse_move_absolute(x, y, 0, vec![button])?;
        //3. Release mouse
        self.mouse_move_absolute(x, y, 0, vec![])?;
        Ok(())
    }


}

///Linear interpolation Util for mouse drag
fn lerp(a: u16, b: u16, i: u64, n: u64) -> u16 {
    (a as i64 + (b as i64 - a as i64) * i as i64 / n as i64) as u16
}
