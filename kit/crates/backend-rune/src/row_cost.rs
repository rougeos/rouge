//! What a list's rows cost the drawing thread, frame by frame (T1581). Only in a `frame-profile`
//! build with `KIT_TRACE` set: a `trace-rows` line on the app's log for each drawn frame.
//!
//! Times are the thread's own processor time, so a wait is no work. A row's key is only counted:
//! there are thousands in a frame that asks and each takes less than the clock that would time it.

use std::cell::{Cell, RefCell};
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

/// What of ours is timed. The first five do not count inside one another: only the outermost does.
#[derive(Clone, Copy)]
pub enum Part {
    /// The renderer's question for one row.
    Row,
    /// Elements built after it, when the renderer runs a row's kept part.
    Later,
    /// The window's view.
    View,
    /// What runs for a list at each step of its scroll.
    Scroll,
    /// A batch applied.
    Apply,
    /// Within a row: a template's nodes made for a record.
    Made,
    /// Within a row: the wait for JavaScript.
    Wait,
}

const PARTS: usize = 7;

/// What was asked for since the last drawn frame.
#[derive(Default)]
struct Counts {
    keys: u64,
    rows: u64,
    new: u64,
    ns: [u64; PARTS],
    wait_wall_ns: u64,
    seen: HashSet<(NodeId, usize)>,
}

thread_local! {
    static COUNTS: RefCell<Counts> = RefCell::new(Counts::default());
    static DEPTH: Cell<u32> = const { Cell::new(0) };
}

fn clock(id: libc::clockid_t) -> u64 {
    let mut at = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    // SAFETY: the clock writes the one value it is given.
    unsafe { libc::clock_gettime(id, &mut at) };
    at.tv_sec as u64 * 1_000_000_000 + at.tv_nsec as u64
}

/// Times a part while it lives.
pub struct Timer {
    part: Part,
    cpu: Option<u64>,
    wall: u64,
    is_outer: bool,
}

fn timer(part: Part, is_outer: bool) -> Option<Timer> {
    OUT.as_ref()?;
    let counted = !is_outer || DEPTH.replace(DEPTH.get() + 1) == 0;
    let wall = if matches!(part, Part::Wait) { clock(libc::CLOCK_MONOTONIC) } else { 0 };
    Some(Timer { part, cpu: counted.then(|| clock(libc::CLOCK_THREAD_CPUTIME_ID)), wall, is_outer })
}

/// Times one of the parts that do not count inside one another.
pub fn time(part: Part) -> Option<Timer> {
    timer(part, true)
}

/// Times a part of a row, inside its `Row`.
pub fn within(part: Part) -> Option<Timer> {
    timer(part, false)
}

impl Drop for Timer {
    fn drop(&mut self) {
        if self.is_outer {
            DEPTH.set(DEPTH.get() - 1);
        }
        let Some(from) = self.cpu else { return };
        let ns = clock(libc::CLOCK_THREAD_CPUTIME_ID) - from;
        COUNTS.with(|c| {
            let c = &mut *c.borrow_mut();
            c.ns[self.part as usize] += ns;
            if matches!(self.part, Part::Wait) {
                c.wait_wall_ns += clock(libc::CLOCK_MONOTONIC) - self.wall;
            }
        });
    }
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
    let ns = clock(libc::CLOCK_MONOTONIC);
    let line = COUNTS.with(|c| {
        let c = &mut *c.borrow_mut();
        let [row, later, view, scroll, apply, made, wait] = c.ns;
        let line = format!(
            r#"{{"event":"trace-rows","ns":{ns},"keys":{},"rows":{},"new":{},"rowNs":{row},"laterNs":{later},"viewNs":{view},"scrollNs":{scroll},"applyNs":{apply},"madeNs":{made},"waitNs":{wait},"waitWallNs":{}}}"#,
            c.keys, c.rows, c.new, c.wait_wall_ns,
        );
        (c.keys, c.rows, c.new, c.ns, c.wait_wall_ns) = (0, 0, 0, [0; PARTS], 0);
        line
    });
    let _ = out.lock().unwrap().send(line);
}
