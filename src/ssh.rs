#![allow(dead_code)]
//Collection of ssh-controlling functions

enum Host {
    Linux,
    Macos
}

fn ssh_exec(host: Host, command: &str, timout_ms: i32) -> (&str, i32) {
    //TODO Implement
    ("blah", 0)
}

fn ssh_get_file(host: Host, remote_path: &str, local_path: &str) {
    //TODO Implement
}

fn ssh_put_file(host: Host, remote_path: &str, local_path: &str) {
    //TODO Implement
}
