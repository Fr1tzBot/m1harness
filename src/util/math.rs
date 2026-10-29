#![allow(dead_code)]
///Linear interpolation Util for mouse drag
pub fn lerp(a: u16, b: u16, i: u64, n: u64) -> u16 {
    (a as i64 + (b as i64 - a as i64) * i as i64 / n as i64) as u16
}

