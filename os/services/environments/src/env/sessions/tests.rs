use super::*;
use std::io::{Read, Write};
use std::os::unix::net::UnixListener;
use std::time::Duration;

fn scratch(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("re-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("sessions")).unwrap();
    dir
}

#[test]
fn a_holder_is_reached_through_no_link_and_only_at_a_socket() {
    let dir = scratch("connect");
    let folder = dir.join("sessions");
    let _outside = UnixListener::bind(dir.join("outside")).unwrap();
    let _holder = UnixListener::bind(folder.join("real")).unwrap();
    std::os::unix::fs::symlink(dir.join("outside"), folder.join("link")).unwrap();
    std::fs::write(folder.join("file"), "x").unwrap();
    assert!(connect(&folder, "real").is_ok());
    for bad in ["link", "file", "none", "../outside"] {
        assert!(connect(&folder, bad).is_err(), "{bad}");
    }
    // The folder itself as a link.
    std::os::unix::fs::symlink(&folder, dir.join("other")).unwrap();
    assert!(connect(&dir.join("other"), "real").is_err());
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn what_a_holder_says_of_itself_is_bounded() {
    assert_eq!(info(br#"{"name":"work","windows":2}"#), Some(("work".into(), 2)));
    let long = format!(r#"{{"name":"a\nb{}","windows":1}}"#, "x".repeat(500));
    let (name, _) = info(long.as_bytes()).unwrap();
    assert!(name.chars().count() <= 64 && !name.contains('\n'), "{name}");
    assert_eq!(info(b"{"), None);
    assert_eq!(info(br#"{"name":"x","windows":-1}"#), None);
}

/// A window and a holder, with `relay` between them.
fn between(early: Vec<u8>, why: Option<&'static str>) -> (UnixStream, UnixStream, std::thread::JoinHandle<()>) {
    let (window, ours) = UnixStream::pair().unwrap();
    let (holder, theirs) = UnixStream::pair().unwrap();
    for stream in [&window, &holder] {
        stream.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    }
    let running = std::thread::spawn(move || relay(ours, theirs, early, move || why.map(str::to_owned)));
    (window, holder, running)
}

fn framed(frames: &[(u8, &[u8])]) -> Vec<u8> {
    let mut bytes = Vec::new();
    for (kind, payload) in frames {
        crate::frame::put(&mut bytes, *kind, payload);
    }
    bytes
}

fn all(mut stream: &UnixStream) -> Vec<u8> {
    let mut bytes = Vec::new();
    let _ = stream.read_to_end(&mut bytes);
    bytes
}

#[test]
fn frames_go_both_ways_and_those_that_are_not_a_sides_to_send_close_it() {
    use crate::frame::*;
    let early = framed(&[(INPUT, b"early")]);
    let (mut window, mut holder, running) = between(early.clone(), None);
    let input = framed(&[(INPUT, b"ls\r"), (SIZE, &size(30, 100))]);
    window.write_all(&input).unwrap();
    let mut got = vec![0; early.len() + input.len()];
    holder.read_exact(&mut got).unwrap();
    assert_eq!(got, [early, input].concat());
    let output = framed(&[(IN_FORCE, &size(30, 100)), (OUTPUT, b"hi"), (REPLAYED, b""), (ENDED, &[0; 4])]);
    holder.write_all(&output).unwrap();
    drop(holder);
    // Ended: nothing is added.
    assert_eq!(all(&window), output);
    running.join().unwrap();
    // A window may not end a session or ask the holder's own.
    for kind in [END, INFO, ATTACH, ENDED] {
        let (mut window, holder, running) = between(Vec::new(), None);
        window.write_all(&framed(&[(kind, b"")])).unwrap();
        assert_eq!(all(&holder), b"", "{kind}");
        running.join().unwrap();
    }
    // Nor a holder send what is not output.
    let (window, mut holder, running) = between(Vec::new(), None);
    holder.write_all(&framed(&[(INFO, b"{}")])).unwrap();
    assert_eq!(all(&window), b"");
    running.join().unwrap();
}

#[test]
fn a_window_that_detaches_is_passed_on_and_let_go() {
    use crate::frame::*;
    let (mut window, holder, running) = between(Vec::new(), None);
    window.write_all(&framed(&[(DETACH, b"")])).unwrap();
    assert_eq!(all(&holder), framed(&[(DETACH, b"")]));
    assert_eq!(all(&window), b"");
    running.join().unwrap();
}

#[test]
fn a_stream_that_stops_without_an_end_says_why_where_that_is_known() {
    use crate::frame::*;
    let (window, holder, running) = between(Vec::new(), Some("dev mode is off"));
    drop(holder);
    let said = all(&window);
    assert_eq!(said, framed(&[(OUTPUT, b"\r\n\x1b[0m[dev mode is off]\r\n")]));
    running.join().unwrap();
}

#[test]
fn a_window_that_reads_nothing_is_let_go_when_its_holder_drops_it() {
    use crate::frame::*;
    let (window, mut holder, running) = between(Vec::new(), None);
    let chunk = framed(&[(OUTPUT, &[b'x'; 60_000])]);
    holder.set_write_timeout(Some(Duration::from_secs(1))).unwrap();
    // Until the way is full: the relay holds no more than it may.
    let mut sent = 0;
    while holder.write_all(&chunk).is_ok() {
        sent += chunk.len();
        assert!(sent < 8 << 20, "held without end");
    }
    // It took some before it was full.
    assert!(sent > 200_000, "{sent}");
    drop(holder);
    running.join().unwrap();
    drop(window);
}
