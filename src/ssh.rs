#![allow(dead_code)]
use std::{io::Read, net::TcpStream, path::Path};
use std::io::{Error, ErrorKind, Result};
use std::io;
use std::fs::File;

use ssh2::Session;

const ADDRESS_LINUX: &str = "192.168.1.85:22";
const ADDRESS_MACOS: &str = "192.168.1.21:22";
const USERNAME: &str = "fritz";
const PRIVKEY_PATH: &str = "/home/fritz/.ssh/id_ed25519";
const SSH_TIMEOUT: u32 = 10000;

//Collection of ssh-controlling functions
pub enum Host {
    Linux,
    Macos
}

fn new_session(host: Host) -> Result<Session> {
    let tcp = TcpStream::connect(
        match host {
            Host::Linux=> ADDRESS_LINUX,
            Host::Macos => ADDRESS_MACOS
        }
    )?;
    let mut sesh = Session::new()?;
    sesh.set_timeout(SSH_TIMEOUT);
    sesh.set_tcp_stream(tcp);
    sesh.handshake()?;
    sesh.userauth_pubkey_file(USERNAME, None, Path::new(PRIVKEY_PATH), None)?;
    if !sesh.authenticated() {
        return Err(Error::new(ErrorKind::InvalidData, format!("SSH Authentication Failed.")));
    }

    Ok(sesh)
}

pub fn ssh_exec(host: Host, command: &str) -> Result<(String, String, i32)> {
    let sesh = new_session(host)?;
    let mut channel = sesh.channel_session()?;

    let mut stdout = String::new();
    let mut stderr = String::new();
    channel.exec(command)?;

    channel.read_to_string(&mut stdout)?;
    channel.stderr().read_to_string(&mut stderr)?;
    channel.wait_close()?;

    Ok((stdout, stderr, channel.exit_status()?))
}

pub fn ssh_get_file(host: Host, remote_path: &str, local_path: &str) -> Result<()> {
    let local_path = Path::new(local_path);
    let remote_path = Path::new(remote_path);

    let sesh = new_session(host)?;
    let sftp = sesh.sftp()?;

    let mut src = sftp.open(remote_path)?;
    let mut dst = File::create(local_path)?;
    io::copy(&mut src, &mut dst)?;
    Ok(())
}

pub fn ssh_put_file(host: Host, local_path: &str, remote_path: &str) -> Result<()> {
    let local_path = Path::new(local_path);
    let remote_path = Path::new(remote_path);

    let sesh = new_session(host)?;
    let sftp = sesh.sftp()?;

    let mut src = File::open(local_path)?;
    let mut dst = sftp.create(remote_path)?; // truncates if it exists
    io::copy(&mut src, &mut dst)?;
    Ok(())
}
