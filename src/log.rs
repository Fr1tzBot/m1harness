#![allow(dead_code)]
use std::time::{SystemTime, UNIX_EPOCH};
use std::fs::{self, File};
use std::io::Result;
use std::io;
const MOUNT_PATH: &str = "";

//Collection of logging components
pub fn new_log() -> Result<String> {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let path: String = format!("{MOUNT_PATH}/log-{secs}.md");
    File::create(&path)?;
    Ok(path)
}

pub fn log_event(data: &str, path: &str) -> Result<()> {
    fs::write(path, format!("{data}\n\n")) //MD Line Spacing
}

pub fn prompt_human(msg: &str) {
    println!("{msg}\nPress Enter to Continue:");
    let mut buf = String::new();
    io::stdin().read_line(&mut buf).unwrap();
}
