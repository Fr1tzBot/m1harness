#![allow(dead_code)]
use num_enum::TryFromPrimitive;
use std::io::{Error, ErrorKind, Result};

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, TryFromPrimitive)]
pub enum Key {
    None = 0x0,
    A = 0x04,
    B = 0x05,
    C = 0x06,
    D = 0x07,
    E = 0x08,
    F = 0x09,
    G = 0x0a,
    H = 0x0b,
    I = 0x0c,
    J = 0x0d,
    K = 0x0e,
    L = 0x0f,
    M = 0x10,
    N = 0x11,
    O = 0x12,
    P = 0x13,
    Q = 0x14,
    R = 0x15,
    S = 0x16,
    T = 0x17,
    U = 0x18,
    V = 0x19,
    W = 0x1a,
    X = 0x1b,
    Y = 0x1c,
    Z = 0x1d,


    ONE = 0x1e,
    TWO = 0x1f,
    THREE = 0x20,
    FOUR = 0x21,
    FIVE = 0x22,
    SIX = 0x23,
    SEVEN = 0x24,
    EIGHT = 0x25,
    NINE = 0x26,
    ZERO = 0x27,

    Enter = 0x28,
    Escape = 0x29,
    Backspace = 0x2A,
    Tab = 0x2B,
    Space = 0x2C,
    CapsLock = 0x39,

    // Punctuation (US layout)
    Minus = 0x2D,
    Equal = 0x2E,
    LeftBracket = 0x2F,
    RightBracket = 0x30,
    Backslash = 0x31,
    Semicolon = 0x33,
    Apostrophe = 0x34,
    Grave = 0x35,
    Comma = 0x36,
    Period = 0x37,
    Slash = 0x38,

    F1 = 0x3A, F2 = 0x3B, F3 = 0x3C, F4 = 0x3D,
    F5 = 0x3E, F6 = 0x3F, F7 = 0x40, F8 = 0x41,
    F9 = 0x42, F10 = 0x43, F11 = 0x44, F12 = 0x45,

    PrintScreen = 0x46,
    ScrollLock = 0x47,
    Pause = 0x48,
    Insert = 0x49,
    Home = 0x4A,
    PageUp = 0x4B,
    Delete = 0x4C,
    End = 0x4D,
    PageDown = 0x4E,

    Right = 0x4F,
    Left = 0x50,
    Down = 0x51,
    Up = 0x52,

    NumLock = 0x53,

    // F13-F24 exist too
    F13 = 0x68, F14 = 0x69, F15 = 0x6A, F16 = 0x6B,
    F17 = 0x6C, F18 = 0x6D, F19 = 0x6E, F20 = 0x6F,
    F21 = 0x70, F22 = 0x71, F23 = 0x72, F24 = 0x73,
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Modifiers {
    LCTRL = 0x01, //0b 00000001
    LSHIFT = 0x02,//0b 00000010
    LALT = 0x04,  //0b 00000100
    LGUI = 0x08,  //0b 00001000
    RCTRL = 0x10, //0b 00010000
    RSHIFT = 0x20,//0b 00100000
    RALT = 0x40,  //0b 01000000
    RGUI = 0x80   //0b 10000000
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MouseButton {
    LEFT =    0x01,
    RIGHT =   0x02,
    MIDDLE =  0x04,
    BACK =    0x08,
    FORWARD = 0x10
}


pub struct Keystroke {
    pub modifiers: Vec<Modifiers>,
    pub key: Key
}

impl From<Key> for Keystroke {
    fn from(value: Key) -> Self {
        Keystroke { modifiers: vec![], key: value }
    }
}

impl Keystroke {
    pub fn from_char(c: char) -> Result<Self> {
        let (shift, key) = char_to_hid(c)?;
        let key = Key::try_from(key);

        Ok(Keystroke {
            modifiers: if shift { vec![Modifiers::LSHIFT] } else { vec![] },
            key: key.map_err(|e| Error::new(ErrorKind::InvalidData, e.to_string()))?,
        })
    }

    pub fn encode(&self) -> [u8; 8] {
        let mods = self.modifiers.iter().fold(0u8, |acc, m| acc | *m as u8);
        [mods, 0x00, self.key as u8, 0, 0, 0, 0, 0]
    }
}

pub fn encode_mousebuttons(mousebuttons: &[MouseButton])  -> u8{
    mousebuttons.iter().fold(0u8, |acc, m| acc | *m as u8)
}

/// Returns (needs_shift, keycode) for a char on a US QWERTY layout.
pub fn char_to_hid(c: char) -> Result<(bool, u8)> {
    let r = match c {
        'a'..='z' => (false, 0x04 + (c as u8 - b'a')),
        'A'..='Z' => (true, 0x04 + (c as u8 - b'A')),
        '1'..='9' => (false, 0x1E + (c as u8 - b'1')),
        '0' => (false, 0x27),

        '!' => (true, 0x1E), '@' => (true, 0x1F), '#' => (true, 0x20),
        '$' => (true, 0x21), '%' => (true, 0x22), '^' => (true, 0x23),
        '&' => (true, 0x24), '*' => (true, 0x25), '(' => (true, 0x26),
        ')' => (true, 0x27),

        '\n' => (false, 0x28),
        '\t' => (false, 0x2B),
        ' '  => (false, 0x2C),

        '-' => (false, 0x2D), '_' => (true, 0x2D),
        '=' => (false, 0x2E), '+' => (true, 0x2E),
        '[' => (false, 0x2F), '{' => (true, 0x2F),
        ']' => (false, 0x30), '}' => (true, 0x30),
        '\\' => (false, 0x31), '|' => (true, 0x31),
        ';' => (false, 0x33), ':' => (true, 0x33),
        '\'' => (false, 0x34), '"' => (true, 0x34),
        '`' => (false, 0x35), '~' => (true, 0x35),
        ',' => (false, 0x36), '<' => (true, 0x36),
        '.' => (false, 0x37), '>' => (true, 0x37),
        '/' => (false, 0x38), '?' => (true, 0x38),
        _ => return Err(Error::new(ErrorKind::InvalidData, format!("Invalid Character {c}."))),
    };
    Ok(r)
}
