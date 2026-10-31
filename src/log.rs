#![allow(dead_code)]
use std::time::{SystemTime, UNIX_EPOCH};
use std::fs::{self, File, create_dir};
use std::io::{Result, Write};
use std::io;

const MOUNT_PATH: &str = "/home/fritz/mnt/m1harness";

pub struct LogSession {
    timestamp: u64,
    capture_count: u32,
    log_dir: String,
    log_file: String
}

impl LogSession {
    pub fn new() -> Result<Self> {
        let secs = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        create_dir(format!("{MOUNT_PATH}/log-{secs}"))?;
        let log_dir: String = format!("{MOUNT_PATH}/log-{secs}/");
        let log_file: String = format!("{log_dir}log-{secs}.md");
        File::create(&log_file)?;
        println!("Creating log at {log_dir}");
        Ok(Self {
            timestamp: secs,
            capture_count: 0,
            log_dir: log_dir,
            log_file: log_file
        })
    }

    pub fn get_capture_path(&mut self) -> Result<String> {
        let out = format!("{0}/capture-{1}.jpg", self.log_dir, self.capture_count);
        self.capture_count += 1;
        self.log_event("![Alt text](image-url)")?;
        Ok(out)
    }

    pub fn log_event(&self, data: &str) -> Result<()> {
        let mut f = fs::OpenOptions::new().append(true).open(&self.log_file)?;
        println!("Logged Event: {data}");
        write!(f, "{data}\n\n")
    }
}



pub fn prompt_human(msg: &str) {
    println!("{msg}\nPress Enter to Continue:");
    let mut buf = String::new();
    io::stdin().read_line(&mut buf).unwrap();
}
