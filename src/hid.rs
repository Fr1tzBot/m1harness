use std::thread::sleep;
use std::time::Duration;
use std::sync::atomic::{AtomicU64, Ordering};
use serialport::SerialPort;

use crate::keyboard::{Key, Keystroke};

const SYNC: u8 = 0xAA; //RS232 Sync frame
const KEY: u8 = 0x01; //KEY Type
const MOUSE: u8 = 0x02; //MOUSE Type
const SHIFT: u8 = 0x02; //Shift Key
const BAUD: u32  = 38400; //Matches Arduino Code
const SERIAL_PORT: &str = "/dev/ttyS0";
static DELAY_MS: AtomicU64 = AtomicU64::new(12); // the 328P SoftwareSerial needs pacing

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MouseButton {
    Left,
    Right
}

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
    fn press_key(&self, keystroke: Keystroke, duration_ms: i32) {
        //TODO: Implement
    }

    // fn type_text(&self, text: Vec<&char>, modifiers: Vec<&str>, hold_ms: i32) {
    //     for c in text {
    //         self.press_key(self.encode_char(c), modifiers.clone(), hold_ms);
    //     }
    // }

    fn mouse_move(&self, x: i32, y: i32) {
        //TODO Implement
    }

    fn mouse_move_timed(&self, x1: i32, y1: i32, x2: i32, y2: i32, duration_ms: i32) {
        let mut reg_x = x1;
        let mut reg_y = y1;
        self.mouse_move(x1, y1);
        for _i in 0..duration_ms {
            reg_x+=(x2-x1)/duration_ms;
            reg_y+=(y2-y1)/duration_ms;
            self.mouse_move(reg_x, reg_y);
            sleep(Duration::from_millis(1));
        }
        self.mouse_move(x2, y2);
    }

    fn mouse_button(&self, button: MouseButton, state: bool) {
        //TODO Implement
        //Set specified button to that state
    }

    fn mouse_click(&self, button: MouseButton, x: i32, y: i32) {
        //1. move to specified position
        self.mouse_move(x, y);
        //2. Click mouse
        self.mouse_button(button, true);
        //3. Release mouse
        self.mouse_button(button, false);
    }

    fn mouse_drag(&self, x1: i32, y1: i32, x2: i32, y2: i32, duration_ms: i32) {
        self.mouse_button(MouseButton::Left, true);
        self.mouse_move_timed(x1, y1, x2, y2, duration_ms);
        self.mouse_button(MouseButton::Left, false);
    }


    ///Send a single serial packet
    fn send(&self, port: &mut dyn serialport::SerialPort, kind: u8, payload: &[u8]) -> std::io::Result<()> {
        let chk = payload.iter().fold(kind, |a, b| a ^ b); //Rustic checksum calculation
        let mut frame = vec![SYNC, kind]; //Generate our packet with the SYNC and TYPE bytes set

        frame.extend_from_slice(payload); //Add data bytes
        frame.push(chk); //Finally add checksum byte

        port.write_all(&frame)?; //Write the fully formed packet to the given port
        port.flush()?;

        //Delay a bit
        sleep(Duration::from_millis(DELAY_MS.load(Ordering::Relaxed)));
        Ok(())
    }

    ///Tap a given key as fast as we can with the given DELAY_MS
    fn tap_key(&self, port: &mut dyn serialport::SerialPort, keystroke: Keystroke) -> std::io::Result<()> {
        self.send(port, KEY, keystroke.encode())?; // key down
        self.send(port, KEY, &[0; 8]) // key up
    }

    //Should be split into type_text and chars_to_hid
    fn type_text(&self, port: &mut dyn serialport::SerialPort, text: &str) -> std::io::Result<()> {
        Ok(())
    }

    //Send a mouse packet
    fn mouse(&self, port: &mut dyn serialport::SerialPort, buttons: u8, dx: i8, dy: i8, wheel: i8) -> std::io::Result<()> {
        self.send(port, MOUSE, &[buttons & 7, dx as u8, dy as u8, wheel as u8])
    }
}

