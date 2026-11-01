#![allow(dead_code)]
use serialport::SerialPort;
use std::time::Duration;
use std::io::Result;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread::sleep;

const BAUD: u32  = 38400; //Matches Arduino Code
const SERIAL_PORT: &str = "/dev/ttyS0";
const SYNC: u8 = 0xAA; //RS232 Sync frame
static DELAY_MS: AtomicU64 = AtomicU64::new(12); // the 328P SoftwareSerial needs pacing

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SerialType {
    Keyboard = 0x01,
    Mouse = 0x02,
    Actuator = 0x04,
    MouseAbsolute = 0x08
}

pub struct SerialController {
    serial_port: Box<dyn SerialPort>
}

impl SerialController {
    pub fn new() -> serialport::Result<Self> {
        let serial_port = serialport::new(SERIAL_PORT, BAUD)
        .data_bits(serialport::DataBits::Eight)
        .parity(serialport::Parity::None) //Custom Checksum because we have to decode it ourselves
        .stop_bits(serialport::StopBits::One)
        .flow_control(serialport::FlowControl::None)
        .timeout(Duration::from_millis(100))
        .open()?;
        Ok(Self { serial_port })
    }

    ///Pacing delay applied after every send
    pub fn send_delay_ms() -> u64 {
        DELAY_MS.load(Ordering::Relaxed)
    }

    ///Send a single serial packet
    pub fn send(&mut self, kind: SerialType, payload: &[u8]) -> Result<()> {
        let chk = payload.iter().fold(kind as u8, |a, b| a ^ b); //Rustic checksum calculation
        let mut frame = vec![SYNC, kind as u8]; //Generate our packet with the SYNC and TYPE bytes set

        frame.extend_from_slice(payload); //Add data bytes
        frame.push(chk); //Finally add checksum byte

        self.serial_port.as_mut().write_all(&frame)?; //Write the fully formed packet to the given port
        self.serial_port.flush()?;

        //Delay a bit
        sleep(Duration::from_millis(DELAY_MS.load(Ordering::Relaxed)));
        Ok(())
    }
}
