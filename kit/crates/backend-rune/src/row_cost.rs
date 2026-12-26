//! What a list's rows cost the drawing thread, frame by frame (T1581). Only in a `frame-profile`
//! build with `KIT_TRACE` set: a `trace-rows` line on the app's log for each drawn frame.

use std::cell::RefCell;
use std::collections::HashSet;
use std::io::Write;
use std::sync::mpsc::Sender;
use std::sync::{LazyLock, Mutex};

use kit_core::NodeId;

/// The line is written by a thread of its own, so that no write falls within a frame.
static OUT: LazyLock<Option<Mutex<Sender<String>>>> = LazyLock::new(|| {
    std::env::var_os("KIT_TRACE")?;
    let (send, recv) = std::sync::mpsc::channel::<String>();
    std::thread::spawn(move || {
        for mut line in recv {
            // In one write: the app's JavaScript writes to the same file, on its own thread.
            line.push('\n');
            let _ = std::io::stderr().write_all(line.as_bytes());
        }
    });
    Some(Mutex::new(send))
});

/// What was asked for since the last drawn frame.
#[derive(Default)]
struct Counts {
    keys: u64,
    rows: u64,
    new: u64,
    seen: HashSet<(NodeId, usize)>,
}

thread_local! {
    static COUNTS: RefCell<Counts> = RefCell::new(Counts::default());
}

/// A row's key was asked for.
pub fn key() {
    if OUT.is_some() {
        COUNTS.with(|c| c.borrow_mut().keys += 1);
    }
}

/// Row `i` of `list` was asked for.
pub fn row(list: NodeId, i: usize) {
    if OUT.is_some() {
        COUNTS.with(|c| {
            let c = &mut *c.borrow_mut();
            c.rows += 1;
            c.new += u64::from(c.seen.insert((list, i)));
        });
    }
}

/// A frame was drawn.
pub fn frame() {
    let Some(out) = OUT.as_ref() else { return };
    let mut at = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    // SAFETY: the clock writes the one value it is given.
    unsafe { libc::clock_gettime(libc::CLOCK_MONOTONIC, &mut at) };
    let ns = at.tv_sec as u64 * 1_000_000_000 + at.tv_nsec as u64;
    let line = COUNTS.with(|c| {
        let c = &mut *c.borrow_mut();
        let line = format!(r#"{{"event":"trace-rows","ns":{ns},"keys":{},"rows":{},"new":{}}}"#, c.keys, c.rows, c.new);
        (c.keys, c.rows, c.new) = (0, 0, 0);
        line
    });
    let _ = out.lock().unwrap().send(line);
}
