//! The helper that speaks to a person's bus, against a bus that is the
//! person's to write: it must stay small, whatever is sent.

use std::fs;
use std::io::{Read, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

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
    let mut child = Command::new(env!("CARGO_BIN_EXE_rouge-memory")).arg("tell").arg(uid.to_string()).arg(&dir).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    // A helper that never connects fails the test instead of holding it.
    bus.set_nonblocking(true).unwrap();
    let until = Instant::now() + Duration::from_secs(10);
    let mut s = loop {
        match bus.accept() {
            Ok((s, _)) => break s,
            Err(e) => {
                let ended = child.try_wait().unwrap();
                assert!(ended.is_none() && Instant::now() < until, "no connection, the helper {ended:?}: {e}");
            }
        }
        std::thread::sleep(Duration::from_millis(5));
    };
    s.set_nonblocking(false).unwrap();
    s.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
    s.set_write_timeout(Some(Duration::from_secs(10))).unwrap();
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

/// The head of a method's answer: to the call numbered `to`, with a string
/// of `body` bytes to follow.
fn answer(to: u32, body: u32) -> Vec<u8> {
    let mut m = vec![b'l', 2, 0, 1];
    m.extend_from_slice(&body.to_le_bytes());
    m.extend_from_slice(&to.to_le_bytes());
    // The fields: what it answers (5, a number), and the body's type (8).
    m.extend_from_slice(&15u32.to_le_bytes());
    m.extend_from_slice(&[5, 1, b'u', 0]);
    m.extend_from_slice(&to.to_le_bytes());
    m.extend_from_slice(&[8, 1, b'g', 0, 1, b's', 0]);
    m.push(0);
    m
}

#[test]
fn a_message_of_any_size_is_not_taken_in() {
    let (mut child, mut bus) = start("huge");
    // A bus's greeting that is as it should be: the name it gives us.
    let mut hello = answer(1, 9);
    hello.extend_from_slice(b"\x04\0\0\0:1.1\0");
    bus.write_all(&hello).unwrap();
    // It reads its bus only during a call: asked to make one.
    child.stdin.as_mut().unwrap().write_all(b"F a.scope\n").unwrap();
    let size: u32 = 100 << 20;
    bus.write_all(&answer(2, size)).unwrap();
    let chunk = vec![0; 1 << 20];
    let began = Instant::now();
    let mut taken = 0;
    while taken < size && bus.write_all(&chunk).is_ok() {
        taken += chunk.len() as u32;
    }
    assert!(taken < 16 << 20, "it took {} MiB", taken >> 20);
    // Ended by the message, not by the call's time running out.
    assert!(began.elapsed() < Duration::from_secs(2), "{:?}", began.elapsed());
    drop(bus);
    drop(child.stdin.take());
    assert!(!child.wait().unwrap().success());
}
