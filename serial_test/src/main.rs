//! Quick test for the serial -> USB HID bridge.
//! Usage: hidtest [PORT] [BAUD] [stress [DELAY_MS]]
//!   hidtest /dev/ttyS0 9600            normal smoke test
//!   hidtest /dev/ttyS0 9600 stress     send 200 frames for the uno_linkstats meter
//! Click into a text editor on the target machine first; you have 5 seconds.

use std::{sync::atomic::{AtomicU64, Ordering}, thread::sleep, time::Duration};

const SYNC: u8 = 0xAA; //RS232 Sync frame
const KEY: u8 = 0x01; //KEY Type
const MOUSE: u8 = 0x02; //MOUSE Type
const SHIFT: u8 = 0x02;
const BAUD: u32  = 38400; //Matches Arduino Code
const SERIAL_PORT: &str = "/dev/ttyS0";
static DELAY_MS: AtomicU64 = AtomicU64::new(12); // the 328P SoftwareSerial needs pacing


///Send a single serial packet
fn send(port: &mut dyn serialport::SerialPort, kind: u8, payload: &[u8]) -> std::io::Result<()> {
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
fn tap(port: &mut dyn serialport::SerialPort, code: u8, mods: u8) -> std::io::Result<()> {
    send(port, KEY, &[mods, 0, code, 0, 0, 0, 0, 0])?; // key down
    send(port, KEY, &[0; 8]) // key up
}

//Should be split into type_text and chars_to_hid
fn type_text(port: &mut dyn serialport::SerialPort, text: &str) -> std::io::Result<()> {
    for c in text.chars() {
        // For pairs sharing a key: unshifted char first, shifted char second
        let sh = |shifted: char| if c == shifted { SHIFT } else { 0 };

        match c {
            // Letters and digits
            'a'..='z' => tap(port, 0x04 + (c as u8 - b'a'), 0)?,
            'A'..='Z' => tap(port, 0x04 + (c as u8 - b'A'), SHIFT)?,
            '1'..='9' => tap(port, 0x1E + (c as u8 - b'1'), 0)?,
            '0' => tap(port, 0x27, 0)?,

            // Shifted number row (ASCII order doesn't match key order, so only partly rangeable)
            '!' => tap(port, 0x1E, SHIFT)?,
            '@' => tap(port, 0x1F, SHIFT)?,
            '#'..='%' => tap(port, 0x20 + (c as u8 - b'#'), SHIFT)?, // # $ %
            '^' => tap(port, 0x23, SHIFT)?,
            '&' => tap(port, 0x24, SHIFT)?,
            '*' => tap(port, 0x25, SHIFT)?,
            '('..=')' => tap(port, 0x26 + (c as u8 - b'('), SHIFT)?,

            // Control / whitespace
            '\n' => tap(port, 0x28, 0)?,
            '\x1b' => tap(port, 0x29, 0)?,
            '\x08' => tap(port, 0x2A, 0)?,
            '\t' => tap(port, 0x2B, 0)?,
            ' ' => tap(port, 0x2C, 0)?,

            // Keys that share a keycode, differing only by shift
            '-' | '_' => tap(port, 0x2D, sh('_'))?,
            '=' | '+' => tap(port, 0x2E, sh('+'))?,
            '[' | '{' => tap(port, 0x2F, sh('{'))?,
            ']' | '}' => tap(port, 0x30, sh('}'))?,
            '\\' | '|' => tap(port, 0x31, sh('|'))?,
            ';' | ':' => tap(port, 0x33, sh(':'))?,
            '\'' | '"' => tap(port, 0x34, sh('"'))?,
            '`' | '~' => tap(port, 0x35, sh('~'))?,
            ',' | '<' => tap(port, 0x36, sh('<'))?,

            // Contiguous in both ASCII and HID
            '.'..='/' => tap(port, 0x37 + (c as u8 - b'.'), 0)?,     // . /
            '>'..='?' => tap(port, 0x37 + (c as u8 - b'>'), SHIFT)?, // > ?

            _ => {}
        }
    }
    Ok(())
}

//Send a mouse packet
fn mouse(port: &mut dyn serialport::SerialPort, buttons: u8, dx: i8, dy: i8, wheel: i8) -> std::io::Result<()> {
    send(port, MOUSE, &[buttons & 7, dx as u8, dy as u8, wheel as u8])
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut port = serialport::new(SERIAL_PORT, BAUD)
        .data_bits(serialport::DataBits::Eight)
        .parity(serialport::Parity::None) //Simple parity because we have to decode it ourselves
        .stop_bits(serialport::StopBits::One)
        .flow_control(serialport::FlowControl::None)
        .timeout(Duration::from_millis(100))
        .open()?;
    println!("opened {SERIAL_PORT} at {BAUD} 8N1");

    //Old stress test code
    // if args.next().as_deref() == Some("stress") {
    //     if let Some(d) = args.next() { DELAY_MS.store(d.parse()?, Ordering::Relaxed); }
    //     println!("stress: 200 key frames (2200 bytes), {} ms gap", DELAY_MS.load(Ordering::Relaxed));
    //     for i in 0..200u32 {
    //         let n = i as u8;
    //         send(&mut *port, KEY, &[n, 0, n.wrapping_mul(7), n.wrapping_mul(13), !n, 0x55, 0xAA, (n >> 1)])?;
    //     }
    //     println!("sent 200 frames; check the meter");
    //     return Ok(());
    // }

    // println!("click into a text editor on the target now...");
    // for i in (1..=5).rev() {
    //     println!("  starting in {i}");
    //     sleep(Duration::from_secs(1));
    // }

    println!("typing");
    type_text(&mut *port, "Hello from Rust 123\n")?;
    type_text(&mut *port, "Hello world! RS232 isnt dead yet!\n")?;

    println!("moving mouse in a square");
    for (dx, dy) in [(40, 0), (0, 40), (-40, 0), (0, -40)] {
        for _ in 0..5 {
            mouse(&mut *port, 0, dx / 5, dy / 5, 0)?;
        }
    }

    println!("left click");
    mouse(&mut *port, 1, 0, 0, 0)?;
    mouse(&mut *port, 0, 0, 0, 0)?;

    println!("done");
    Ok(())
}
