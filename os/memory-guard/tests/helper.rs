//! The helper that speaks to a person's bus, against a bus that is the
//! person's to write: it must stay small, whatever is sent.

use std::fs;
use std::io::{Read, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};

fn folder(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("rouge-memory-helper-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d
}

/// The helper, connected to a bus of the test's and greeted by it.
fn start(name: &str) -> (Child, UnixStream) {
    let dir = folder(name);
    let bus = UnixListener::bind(dir.join("bus")).unwrap();
    // SAFETY: no arguments.
    let uid = unsafe { libc::getuid() };
    let child = Command::new(env!("CARGO_BIN_EXE_rouge-memory")).arg("tell").arg(uid.to_string()).arg(&dir).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    let (mut s, _) = bus.accept().unwrap();
    let mut said = Vec::new();
    while !said.windows(7).any(|w| w == b"BEGIN\r\n") {
        let mut b = [0; 256];
        let n = s.read(&mut b).unwrap();
        assert!(n > 0, "the helper went away: {}", String::from_utf8_lossy(&said));
        said.extend_from_slice(&b[..n]);
    }
    s.write_all(b"OK 0123456789abcdef0123456789abcdef\r\nAGREE_UNIX_FD\r\n").unwrap();
    (child, s)
}

#[test]
fn it_is_small_and_the_first_to_go() {
    let (mut child, _bus) = start("limits");
    let proc = PathBuf::from(format!("/proc/{}", child.id()));
    let limits = fs::read_to_string(proc.join("limits")).unwrap();
    let data = limits.lines().find(|l| l.starts_with("Max data size")).unwrap();
    assert_eq!(data.split_whitespace().nth(3), Some(rouge_memory::helper::DATA.to_string().as_str()));
    assert_eq!(fs::read_to_string(proc.join("oom_score_adj")).unwrap().trim(), "1000");
    child.kill().unwrap();
    child.wait().unwrap();
}

#[test]
fn a_message_of_any_size_is_not_taken_in() {
    let (mut child, mut bus) = start("huge");
    // It reads its bus only during a call: asked to make one. A write that
    // nothing reads fails the test instead of holding it.
    child.stdin.as_mut().unwrap().write_all(b"F a.scope\n").unwrap();
    bus.set_write_timeout(Some(std::time::Duration::from_secs(10))).unwrap();
    // A reply that announces 100 MiB.
    let size: u32 = 100 << 20;
    let mut head = vec![b'l', 2, 0, 1];
    head.extend_from_slice(&size.to_le_bytes());
    head.extend_from_slice(&1u32.to_le_bytes());
    head.extend_from_slice(&0u32.to_le_bytes());
    bus.write_all(&head).unwrap();
    let chunk = vec![0; 1 << 20];
    let mut taken = 0;
    while taken < size && bus.write_all(&chunk).is_ok() {
        taken += chunk.len() as u32;
    }
    assert!(taken < 40 << 20, "it took {} MiB", taken >> 20);
    drop(bus);
    drop(child.stdin.take());
    assert!(!child.wait().unwrap().success());
}
