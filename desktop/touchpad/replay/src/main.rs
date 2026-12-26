//! rouge-touchpad-replay: a trace's events sent to the headless compositor at
//! the times they were recorded (T478, stage 1).
//!
//!   rouge-touchpad-replay TRACE [--socket PATH] [--dry-run]
//!
//! At stage 1 the compositor still takes a touchpad's events from the stock
//! input library, so what is replayed is the trace's `lib` lines: each one
//! becomes the control socket's test request for it (`test_scroll`,
//! `test_motion`, `test_button`, `test_hold`, `test_pinch`), sent when its time comes on
//! the wall clock, with its own time (`time_us`) moved to the compositor's
//! clock by one offset (a whole number of milliseconds), so that the
//! compositor sees the recorded speeds and gaps, and a client the same
//! milliseconds in every replay. The test requests answer only on the headless backend started with
//! `ROUGE_COMPOSITOR_TEST_INPUT=1`: this cannot move anything on a session
//! in use. Swipes are counted and left out: the compositor does not take them
//! from the library yet. The contacts themselves wait for the stage that
//! reads them.
//!
//! The socket is `$XDG_RUNTIME_DIR/$WAYLAND_DISPLAY.control` unless given.
//! `--dry-run` prints the requests, one a line, with their times from the
//! first, and sends nothing. At the end one line of JSON: how many were sent,
//! what was left out, and how late the latest one went.

use std::{
    collections::BTreeMap,
    io::{BufRead, BufReader, Write},
    os::unix::net::UnixStream,
    process::ExitCode,
    time::{Duration, Instant},
};

use rouge_touchpad_trace::{Button, LibEvent, Line, ScrollSource, Trace, read};
use serde_json::{Value, json};

const USAGE: &str = "usage: rouge-touchpad-replay TRACE [--socket PATH] [--dry-run]";

/// The kernel's button codes.
fn code(b: Button) -> u32 {
    match b {
        Button::Left => 0x110,
        Button::Right => 0x111,
        Button::Middle => 0x112,
    }
}

/// The request for a library event at `time_us` on the compositor's clock,
/// or the name of its kind when it is not replayed.
fn request(ev: &LibEvent, time_us: u64) -> Result<Value, &'static str> {
    let mut r = match *ev {
        LibEvent::Scroll { source, dx, dy, v120_x, v120_y } => {
            let source = match source {
                ScrollSource::Finger => "finger",
                ScrollSource::Continuous => "continuous",
                ScrollSource::Wheel => "wheel",
                ScrollSource::WheelTilt => "wheel_tilt",
            };
            let mut r = json!({"cmd": "test_scroll", "source": source});
            for (k, v) in [("dx", dx), ("dy", dy), ("v120_x", v120_x), ("v120_y", v120_y)] {
                if let Some(v) = v {
                    r[k] = json!(v);
                }
            }
            r
        }
        LibEvent::Motion { dx, dy, .. } => json!({"cmd": "test_motion", "dx": dx, "dy": dy}),
        LibEvent::Button { button, pressed } => json!({
            "cmd": "test_button", "x": 0, "y": 0, "still": true,
            "state": if pressed { "press" } else { "release" }, "button": code(button),
        }),
        LibEvent::HoldBegin { fingers } => json!({"cmd": "test_hold", "phase": "begin", "fingers": fingers}),
        LibEvent::HoldEnd { cancelled } => json!({"cmd": "test_hold", "phase": "end", "cancelled": cancelled}),
        LibEvent::PinchBegin { fingers } => json!({"cmd": "test_pinch", "phase": "begin", "fingers": fingers}),
        LibEvent::PinchUpdate { dx, dy, scale, angle } => {
            json!({"cmd": "test_pinch", "phase": "change", "scale": scale, "turn": angle, "dx": dx, "dy": dy})
        }
        LibEvent::PinchEnd { cancelled } => json!({"cmd": "test_pinch", "phase": "end", "cancelled": cancelled}),
        LibEvent::SwipeBegin { .. } => return Err("swipe_begin"),
        LibEvent::SwipeUpdate { .. } => return Err("swipe_update"),
        LibEvent::SwipeEnd { .. } => return Err("swipe_end"),
    };
    r["time_us"] = json!(time_us);
    Ok(r)
}

/// The replay's plan: each request with its time from the first event, in
/// microseconds, and the kinds left out with their counts. `base_us` is the
/// compositor's clock at the first event.
fn plan(trace: &Trace, base_us: u64) -> (Vec<(u64, Value)>, BTreeMap<&'static str, u32>) {
    let libs: Vec<_> = trace.lines.iter().filter_map(|l| if let Line::Lib(e) = l { Some(e) } else { None }).collect();
    let t0 = libs.first().map_or(0, |e| e.t);
    let (mut sent, mut skipped) = (Vec::new(), BTreeMap::new());
    for e in libs {
        let at = e.t - t0;
        match request(&e.ev, base_us + at) {
            Ok(r) => sent.push((at, r)),
            Err(kind) => *skipped.entry(kind).or_insert(0) += 1,
        }
    }
    (sent, skipped)
}

/// The monotonic clock, in microseconds: the compositor's input clock.
fn monotonic_us() -> u64 {
    let mut ts = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    // SAFETY: clock_gettime writes the struct given.
    unsafe { libc::clock_gettime(libc::CLOCK_MONOTONIC, &mut ts) };
    ts.tv_sec as u64 * 1_000_000 + ts.tv_nsec as u64 / 1000
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (mut file, mut socket, mut dry) = (None, None, false);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--socket" => socket = it.next().cloned(),
            "--dry-run" => dry = true,
            _ if file.is_none() && !a.starts_with("--") => file = Some(a.clone()),
            _ => {
                eprintln!("{USAGE}");
                return ExitCode::from(2);
            }
        }
    }
    let Some(file) = file else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    let trace = match std::fs::File::open(&file).map(BufReader::new) {
        Ok(f) => match read(f) {
            Ok(t) => t,
            Err(e) => {
                eprintln!("{file}: {e}");
                return ExitCode::FAILURE;
            }
        },
        Err(e) => {
            eprintln!("{file}: {e}");
            return ExitCode::from(2);
        }
    };
    if trace.header.lib.is_none() {
        eprintln!("{file}: no library events (its header has no `lib`): nothing to replay at stage 1");
        return ExitCode::FAILURE;
    }

    if dry {
        let (sent, skipped) = plan(&trace, 0);
        for (at, r) in &sent {
            println!("{}", json!({"at_us": at, "request": r}));
        }
        println!("{}", json!({"ok": true, "sent": 0, "planned": sent.len(), "skipped": skipped}));
        return ExitCode::SUCCESS;
    }

    let path = socket.unwrap_or_else(|| {
        let dir = std::env::var("XDG_RUNTIME_DIR").unwrap_or_default();
        let display = std::env::var("WAYLAND_DISPLAY").unwrap_or_default();
        format!("{dir}/{display}.control")
    });
    let stream = match UnixStream::connect(&path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("{path}: {e}");
            return ExitCode::FAILURE;
        }
    };
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let mut answers = BufReader::new(stream.try_clone().expect("a socket can be cloned"));
    let mut out = stream;

    // A little ahead, so that the first event is not already late, and on a
    // whole millisecond: a client gets times in milliseconds, so the same
    // gaps from the first event then come to the same milliseconds in every
    // replay.
    let now_us = monotonic_us();
    let base = (now_us + 20_000).div_ceil(1000) * 1000;
    let start = Instant::now() + Duration::from_micros(base - now_us);
    let (sent, skipped) = plan(&trace, base);
    let mut late_max = Duration::ZERO;
    for (at, r) in &sent {
        let due = start + Duration::from_micros(*at);
        let now = Instant::now();
        if due > now {
            std::thread::sleep(due - now);
        } else {
            late_max = late_max.max(now - due);
        }
        let mut answer = String::new();
        let ok = writeln!(out, "{r}").is_ok() && answers.read_line(&mut answer).is_ok_and(|n| n > 0);
        let a: Value = serde_json::from_str(&answer).unwrap_or(Value::Null);
        if !ok || a["ok"] != json!(true) {
            println!("{}", json!({"ok": false, "request": r, "answer": a}));
            return ExitCode::FAILURE;
        }
    }
    println!("{}", json!({"ok": true, "sent": sent.len(), "skipped": skipped, "late_max_us": late_max.as_micros() as u64}));
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;
    use rouge_touchpad_trace::synth;

    #[test]
    fn each_kind_becomes_its_request() {
        let r = request(&LibEvent::Scroll { source: ScrollSource::Finger, dx: None, dy: Some(-2.5), v120_x: None, v120_y: None }, 7).unwrap();
        assert_eq!(r, json!({"cmd": "test_scroll", "source": "finger", "dy": -2.5, "time_us": 7}));
        let r = request(&LibEvent::Scroll { source: ScrollSource::Wheel, dx: None, dy: Some(15.0), v120_x: None, v120_y: Some(120.0) }, 7).unwrap();
        assert_eq!(r, json!({"cmd": "test_scroll", "source": "wheel", "dy": 15.0, "v120_y": 120.0, "time_us": 7}));
        let r = request(&LibEvent::Motion { dx: 1.0, dy: -1.0, ux: 9.0, uy: 9.0 }, 8).unwrap();
        assert_eq!(r, json!({"cmd": "test_motion", "dx": 1.0, "dy": -1.0, "time_us": 8}));
        let r = request(&LibEvent::Button { button: Button::Right, pressed: false }, 9).unwrap();
        assert_eq!(r, json!({"cmd": "test_button", "x": 0, "y": 0, "still": true, "state": "release", "button": 0x111, "time_us": 9}));
        let r = request(&LibEvent::HoldBegin { fingers: 2 }, 1).unwrap();
        assert_eq!(r, json!({"cmd": "test_hold", "phase": "begin", "fingers": 2, "time_us": 1}));
        let r = request(&LibEvent::HoldEnd { cancelled: true }, 1).unwrap();
        assert_eq!(r, json!({"cmd": "test_hold", "phase": "end", "cancelled": true, "time_us": 1}));
        let r = request(&LibEvent::PinchBegin { fingers: 2 }, 1).unwrap();
        assert_eq!(r, json!({"cmd": "test_pinch", "phase": "begin", "fingers": 2, "time_us": 1}));
        let r = request(&LibEvent::PinchUpdate { dx: 0.5, dy: 0.0, scale: 1.25, angle: -3.0 }, 1).unwrap();
        assert_eq!(r, json!({"cmd": "test_pinch", "phase": "change", "scale": 1.25, "turn": -3.0, "dx": 0.5, "dy": 0.0, "time_us": 1}));
        let r = request(&LibEvent::PinchEnd { cancelled: false }, 1).unwrap();
        assert_eq!(r, json!({"cmd": "test_pinch", "phase": "end", "cancelled": false, "time_us": 1}));
        assert_eq!(request(&LibEvent::SwipeBegin { fingers: 3 }, 1), Err("swipe_begin"));
    }

    #[test]
    fn the_plan_keeps_the_recorded_gaps_from_the_base() {
        let t = synth::generate(&synth::Pad::invented(), 1_000_000, &synth::named("replay-check").unwrap());
        let (sent, skipped) = plan(&t, 5_000_000);
        assert_eq!(sent[0].0, 0);
        assert!(sent.windows(2).all(|w| w[0].0 <= w[1].0));
        for (at, r) in &sent {
            assert_eq!(r["time_us"], json!(5_000_000 + at));
        }
        // Everything is sent: holds, scrolls with their stops, motion, buttons, the pinch.
        assert!(skipped.is_empty(), "{skipped:?}");
        for cmd in ["test_hold", "test_scroll", "test_motion", "test_button", "test_pinch"] {
            assert!(sent.iter().any(|(_, r)| r["cmd"] == cmd), "{cmd}");
        }
        let stops = sent.iter().filter(|(_, r)| r["cmd"] == "test_scroll" && r["dy"] == json!(0.0)).count();
        assert_eq!(stops, 2);
        // The same trace, the same plan.
        assert_eq!(plan(&t, 5_000_000).0, sent);
    }
}
