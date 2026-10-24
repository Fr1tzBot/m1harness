//! Quick test for the serial -> USB HID bridge.
//! Usage: hidtest [PORT] [BAUD] [stress [DELAY_MS]]
//!   hidtest /dev/ttyS0 9600            normal smoke test
//!   hidtest /dev/ttyS0 9600 stress     send 200 frames for the uno_linkstats meter
//! Click into a text editor on the target machine first; you have 5 seconds.

use std::{env, sync::atomic::{AtomicU64, Ordering}, thread::sleep, time::Duration};

const SYNC: u8 = 0xAA;
const KEY: u8 = 0x01;
const MOUSE: u8 = 0x02;
const SHIFT: u8 = 0x02;
static DELAY_MS: AtomicU64 = AtomicU64::new(12); // the 328P SoftwareSerial needs pacing

fn send(port: &mut dyn serialport::SerialPort, kind: u8, payload: &[u8]) -> std::io::Result<()> {
    let chk = payload.iter().fold(kind, |a, b| a ^ b);
    let mut frame = vec![SYNC, kind];
    frame.extend_from_slice(payload);
    frame.push(chk);
    port.write_all(&frame)?;
    port.flush()?;
    sleep(Duration::from_millis(DELAY_MS.load(Ordering::Relaxed)));
    Ok(())
}

fn tap(port: &mut dyn serialport::SerialPort, code: u8, mods: u8) -> std::io::Result<()> {
    send(port, KEY, &[mods, 0, code, 0, 0, 0, 0, 0])?; // key down
    send(port, KEY, &[0; 8]) // key up
}

/// Letters, digits, space, newline only (enough for a smoke test).
fn type_text(port: &mut dyn serialport::SerialPort, text: &str) -> std::io::Result<()> {
    for c in text.chars() {
        match c {
            'a'..='z' => tap(port, 0x04 + (c as u8 - b'a'), 0)?,
            'A'..='Z' => tap(port, 0x04 + (c as u8 - b'A'), SHIFT)?,
            '1'..='9' => tap(port, 0x1E + (c as u8 - b'1'), 0)?,
            '0' => tap(port, 0x27, 0)?,
            ' ' => tap(port, 0x2C, 0)?,
            '\n' => tap(port, 0x28, 0)?,
            _ => {}
        }
    }
    Ok(())
}

fn mouse(port: &mut dyn serialport::SerialPort, buttons: u8, dx: i8, dy: i8, wheel: i8) -> std::io::Result<()> {
    send(port, MOUSE, &[buttons & 7, dx as u8, dy as u8, wheel as u8])
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args().skip(1);
    let path = args.next().unwrap_or_else(|| {
        if cfg!(windows) { "COM1".into() } else { "/dev/ttyS0".into() }
    });
    let baud: u32 = args.next().map(|b| b.parse()).transpose()?.unwrap_or(9600);

    let mut port = serialport::new(&path, baud)
        .data_bits(serialport::DataBits::Eight)
        .parity(serialport::Parity::None)
        .stop_bits(serialport::StopBits::One)
        .flow_control(serialport::FlowControl::None)
        .timeout(Duration::from_millis(100))
        .open()?;
    println!("opened {path} at {baud} 8N1");

    if args.next().as_deref() == Some("stress") {
        if let Some(d) = args.next() { DELAY_MS.store(d.parse()?, Ordering::Relaxed); }
        println!("stress: 200 key frames (2200 bytes), {} ms gap", DELAY_MS.load(Ordering::Relaxed));
        for i in 0..200u32 {
            let n = i as u8;
            send(&mut *port, KEY, &[n, 0, n.wrapping_mul(7), n.wrapping_mul(13), !n, 0x55, 0xAA, (n >> 1)])?;
        }
        println!("sent 200 frames; check the meter");
        return Ok(());
    }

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
