#![allow(dead_code)]
use std::thread::sleep;
use std::time::Duration;
use std::sync::atomic::{AtomicU64, Ordering};
use std::io::{Error, ErrorKind, Result};
use serialport::SerialPort;

use crate::keyboard_mouse::{Keystroke, MouseButton, encode_mousebuttons};

const SYNC: u8 = 0xAA; //RS232 Sync frame
const KEY: u8 = 0x01; //KEY Type
const MOUSE: u8 = 0x02; //MOUSE Type
const SHIFT: u8 = 0x02; //Shift Key
const BAUD: u32  = 38400; //Matches Arduino Code
const SERIAL_PORT: &str = "/dev/ttyS0";
static DELAY_MS: AtomicU64 = AtomicU64::new(12); // the 328P SoftwareSerial needs pacing

struct HidController {
    serial_port: Box<dyn SerialPort>
}

impl HidController {
    fn new(&self) -> serialport::Result<Self> {
        let serial_port = serialport::new(SERIAL_PORT, BAUD)
        .data_bits(serialport::DataBits::Eight)
        .parity(serialport::Parity::None) //Simple parity because we have to decode it ourselves
        .stop_bits(serialport::StopBits::One)
        .flow_control(serialport::FlowControl::None)
        .timeout(Duration::from_millis(100))
        .open()?;
        Ok(Self { serial_port })
    }

    //Collection of HID control components
    fn press_key(&mut self, keystroke: Keystroke, duration_ms: u64) -> Result<()> {
        self.send(KEY, &keystroke.encode())?; // key down
        sleep(Duration::from_millis(duration_ms));
        self.send(KEY, &[0; 8])?;
        Ok(())
    }

    ///Tap a given key as fast as we can with the given DELAY_MS
    fn tap_key(&mut self, keystroke: Keystroke) -> Result<()> {
        self.send(KEY, &keystroke.encode())?;
        self.send(KEY, &[0; 8])?;
        Ok(())
    }

    fn type_text(&mut self, text: &str) -> Result<()> {
        for c in text.chars() {
            self.tap_key(
                match Keystroke::from_char(c) {
                Some(k) => k,
                None => return Err(Error::new(ErrorKind::InvalidData, ""))
            })?;
        }
        Ok(())
    }

    fn mouse_move_relative(&mut self, dx: i8, dy: i8, dscroll: i8, buttons: Vec<MouseButton>) -> Result<()>{
        self.send(MOUSE, &[encode_mousebuttons(buttons), dx as u8, dy as u8, dscroll as u8])
    }

    ///Unknown functionality absolute movement
    fn mouse_move_absolute(&mut self, x: u16, y: u16, dscroll: i8, buttons: Vec<MouseButton>) ->  Result<()> {
        let [xl, xh] = x.to_le_bytes();
        let [yl, yh] = y.to_le_bytes();
        self.send(MOUSE, &[encode_mousebuttons(buttons), xl, xh, yl, yh, dscroll as u8])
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


    ///Send a single serial packet
    fn send(&mut self, kind: u8, payload: &[u8]) -> Result<()> {
        let chk = payload.iter().fold(kind, |a, b| a ^ b); //Rustic checksum calculation
        let mut frame = vec![SYNC, kind]; //Generate our packet with the SYNC and TYPE bytes set

        frame.extend_from_slice(payload); //Add data bytes
        frame.push(chk); //Finally add checksum byte

        self.serial_port.as_mut().write_all(&frame)?; //Write the fully formed packet to the given port
        self.serial_port.flush()?;

        //Delay a bit
        sleep(Duration::from_millis(DELAY_MS.load(Ordering::Relaxed)));
        Ok(())
    }
}

///Linear interpolation Util for mouse drag
fn lerp(a: u16, b: u16, i: u64, n: u64) -> u16 {
    (a as i64 + (b as i64 - a as i64) * i as i64 / n as i64) as u16
}
