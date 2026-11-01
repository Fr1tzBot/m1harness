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
        eprintln!("Creating log at {log_dir}");
        Ok(Self {
            timestamp: secs,
            capture_count: 0,
            log_dir: log_dir,
            log_file: log_file
        })
    }

    pub fn get_capture_path(&mut self) -> Result<String> {
        let name = format!("capture-{}.jpg", self.capture_count);
        let out = format!("{}{name}", self.log_dir);
        self.capture_count += 1;
        //Relative link so the markdown log renders wherever the log dir is mounted
        self.log_event(&format!("![{name}]({name})"))?;
        Ok(out)
    }

    pub fn log_event(&self, data: &str) -> Result<()> {
        let mut f = fs::OpenOptions::new().append(true).open(&self.log_file)?;
        eprintln!("Logged Event: {data}");
        write!(f, "{data}\n\n")
    }
}



pub fn prompt_human(msg: &str) {
    eprintln!("{msg}\n");
}
