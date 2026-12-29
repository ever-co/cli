//! Verify the process boundary using a disposable product on a private PATH.
#![cfg(unix)]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::process::{Command, Stdio};

#[test]
fn product_keeps_router_pid_arguments_and_exit_status() {
    let dir = std::env::temp_dir().join(format!("ever-process-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let binary = dir.join("ever-one");
    fs::write(&binary, "#!/bin/sh\nprintf '%s\\n' \"$$\" \"$@\"\nexit 6\n").unwrap();
    fs::set_permissions(&binary, fs::Permissions::from_mode(0o700)).unwrap();
    let process = Command::new(env!("CARGO_BIN_EXE_ever"))
        .env_clear()
        .env("HOME", &dir)
        .env("PATH", &dir)
        .args(["one", "dev", "--dir", "a folder"])
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let pid = process.id();
    let out = process.wait_with_output().unwrap();
    assert_eq!(out.status.code(), Some(6));
    assert_eq!(
        out.stdout,
        format!("{pid}\ndev\n--dir\na folder\n").as_bytes()
    );
    fs::remove_dir_all(&dir).unwrap();
}
