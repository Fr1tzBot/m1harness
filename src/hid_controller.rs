#![allow(dead_code)]
use std::thread::sleep;
use std::time::Duration;
use std::io::{Error, ErrorKind, Result};

use crate::serial_controller::{SerialController, SerialType};
use crate::util::math;
use crate::util::hid::{Keystroke, MouseButton};
use crate::util::hid;
///Press a given key and hold for the specified time before releasing
pub fn press_key(serial_controller: &mut SerialController, keystroke: Keystroke, duration_ms: u64) -> Result<()> {
    serial_controller.send(SerialType::KEYBOARD, &keystroke.encode())?; // key down
    sleep(Duration::from_millis(duration_ms));
    serial_controller.send(SerialType::MOUSE, &[0; 8])?;
    Ok(())
}

///Tap a given key as fast as we can with the given DELAY_MS
pub fn tap_key(serial_controller: &mut SerialController, keystroke: Keystroke) -> Result<()> {
    press_key(serial_controller, keystroke, 0)?;
    Ok(())
}

pub fn type_text(serial_controller: &mut SerialController, text: &str) -> Result<()> {
    for c in text.chars() {
        tap_key(
            serial_controller,
            match Keystroke::from_char(c) {
                Some(k) => k,
                None => return Err(Error::new(ErrorKind::InvalidData, format!("Invalid Character {c}.")))
            }
        )?;
    }
    Ok(())
}

pub fn mouse_move_relative(serial_controller: &mut SerialController, dx: i8, dy: i8, dscroll: i8, buttons: Vec<MouseButton>) -> Result<()>{
    serial_controller.send(SerialType::MOUSE, &[hid::encode_mousebuttons(buttons), dx as u8, dy as u8, dscroll as u8])
}

///Unknown functionality absolute movement
fn mouse_move_absolute(serial_controller: &mut SerialController, x: u16, y: u16, dscroll: i8, buttons: Vec<MouseButton>) ->  Result<()> {
    let [xl, xh] = x.to_le_bytes();
    let [yl, yh] = y.to_le_bytes();
    serial_controller.send(SerialType::MOUSE, &[hid::encode_mousebuttons(buttons), xl, xh, yl, yh, dscroll as u8])
}


fn mouse_drag(serial_controller: &mut SerialController, x1: u16, y1: u16, x2: u16, y2: u16, buttons: Vec<MouseButton>, duration_ms: u64) -> Result<()>{
    const STEP_MS: u64 = 10;
    let steps = (duration_ms / STEP_MS).max(1);
    let delay = Duration::from_millis(duration_ms / steps);

    // 1. Move to the start with no buttons held, and let the cursor settle
    mouse_move_absolute(serial_controller, x1, x2, 0, vec![])?;
    sleep(Duration::from_millis(20));

    // 2. Press at the start position
    mouse_move_absolute(serial_controller, x1, y1, 0, buttons.clone())?;
    sleep(Duration::from_millis(20));

    // 3. Move toward the target with the button held
    for i in 1..=steps {
        let x = math::lerp(x1, x2, i, steps);
        let y = math::lerp(y1, y2, i, steps);
        mouse_move_absolute(serial_controller, x, y, 0, buttons.clone())?;
        sleep(delay);
    }

    // 4. Release at the target (same coordinates, so the cursor doesn't jump)
    mouse_move_absolute(serial_controller, x2, y2, 0, vec![])?;
    Ok(())
}

fn mouse_click(serial_controller: &mut SerialController, button: MouseButton, x: u16, y: u16) -> Result<()> {
    //1. move to specified position
    mouse_move_absolute(serial_controller, x, y, 0, vec![])?;
    //2. Click mouse
    mouse_move_absolute(serial_controller, x, y, 0, vec![button])?;
    //3. Release mouse
    mouse_move_absolute(serial_controller, x, y, 0, vec![])?;
    Ok(())
}

