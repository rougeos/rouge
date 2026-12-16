//! A recorder of real scrolling, for comparing our scrolling physics with the platform's under a
//! person's own hands (tests/bench/scroll_analyze.py; the canvas entry "Scrolling: compare").
//! With `KIT_SCROLL_RECORD=FILE`, every scroll event the window takes and every drawn frame's
//! scroll offsets are written to FILE as JSON lines, on a thread of their own:
//!
//! - `{"k":"ev", "t", "dx", "dy", "unit", "phase", "os_momentum", "mode", ...}`: one scroll event,
//!   `t` in seconds when it reached the window's thread, `os_momentum` whether it belongs to the
//!   system's momentum (and was dropped, in our own mode). On macOS also the system's own record
//!   of the event: `hw` (its timestamp, same clock as `t`), `ns_phase` and `ns_momentum` (the
//!   event's phase and momentum phase), `ns_dy` (its scrolling delta, in points).
//! - `{"k":"fr", "t", "y": {key: offset}}`: a drawn frame, with the vertical offset of each scroll
//!   area named in `KIT_SCROLL_RECORD_KEYS` (comma-separated testIDs; default
//!   `scroll-own,scroll-platform`), only when one of them moved.
//! - `{"k":"mode", "t", "platform"}`: the scrolling switched between ours and the platform's.

use std::io::Write;
use std::sync::mpsc::{Sender, channel};
use std::sync::OnceLock;
use std::time::Instant;

use rune::{GesturePhase, Runtime, WheelDelta, WindowEvent};

use crate::view::Host;

struct Rec {
    out: Sender<String>,
    start: Instant,
    keys: Vec<String>,
}

static REC: OnceLock<Option<Rec>> = OnceLock::new();

thread_local! {
    static LAST: std::cell::RefCell<Vec<f64>> = const { std::cell::RefCell::new(Vec::new()) };
}

fn rec() -> Option<&'static Rec> {
    REC.get_or_init(|| {
        let path = std::env::var_os("KIT_SCROLL_RECORD")?;
        let mut file = match std::fs::File::create(&path) {
            Ok(f) => std::io::BufWriter::new(f),
            Err(e) => {
                eprintln!("kit: KIT_SCROLL_RECORD: {e}");
                return None;
            }
        };
        let (tx, rx) = channel::<String>();
        std::thread::Builder::new()
            .name("kit-scroll-record".into())
            .spawn(move || {
                // Written as they come, flushed whenever the queue runs dry, so a recording survives
                // the process being stopped.
                while let Ok(line) = rx.recv() {
                    let _ = writeln!(file, "{line}");
                    while let Ok(line) = rx.try_recv() {
                        let _ = writeln!(file, "{line}");
                    }
                    let _ = file.flush();
                }
            })
            .ok()?;
        let keys = std::env::var("KIT_SCROLL_RECORD_KEYS")
            .unwrap_or_else(|_| "scroll-own,scroll-platform".into())
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        Some(Rec { out: tx, start: Instant::now(), keys })
    })
    .as_ref()
}

pub(crate) fn enabled() -> bool {
    rec().is_some()
}

fn t(r: &Rec) -> f64 {
    r.start.elapsed().as_secs_f64()
}

/// One scroll event as the window took it; `os_momentum`: it belongs to the system's momentum.
pub(crate) fn event(ev: &WindowEvent, os_momentum: bool, platform: bool) {
    let Some(r) = rec() else { return };
    let WindowEvent::Wheel { delta, phase, .. } = ev else { return };
    let (dx, dy, unit) = match *delta {
        WheelDelta::Points { dx, dy } => (dx, dy, "pt"),
        WheelDelta::Lines { dx, dy } => (dx, dy, "line"),
        _ => return,
    };
    let phase = match phase {
        GesturePhase::Began => "began",
        GesturePhase::Moved => "moved",
        GesturePhase::Ended => "ended",
        #[allow(unreachable_patterns)]
        _ => "other",
    };
    let now = t(r);
    let mut line = serde_json::json!({
        "k": "ev", "t": now, "dx": dx, "dy": dy, "unit": unit, "phase": phase,
        "os_momentum": os_momentum, "mode": if platform { "platform" } else { "own" },
    });
    #[cfg(target_os = "macos")]
    if let Some(ns) = crate::platform::macos::current_scroll() {
        // The event's own time, placed on the recording's clock by its age.
        line["hw"] = serde_json::json!(now - ns.age);
        line["ns_phase"] = serde_json::json!(ns.phase);
        line["ns_momentum"] = serde_json::json!(ns.momentum);
        line["ns_dy"] = serde_json::json!(ns.dy);
    }
    let _ = r.out.send(line.to_string());
}

pub(crate) fn mode(platform: bool) {
    let Some(r) = rec() else { return };
    let _ = r.out.send(serde_json::json!({ "k": "mode", "t": t(r), "platform": platform }).to_string());
}

/// A drawn frame: the offsets of the recorded scroll areas, when one of them moved.
pub(crate) fn frame(rt: &Runtime<Host>) {
    let Some(r) = rec() else { return };
    let ys: Vec<f64> = r.keys.iter().map(|k| rt.scroll_offset_f64(k).map_or(f64::NAN, |o| o.1)).collect();
    let moved = LAST.with_borrow_mut(|last| {
        let moved = last.len() != ys.len() || last.iter().zip(&ys).any(|(a, b)| !(a == b || (a.is_nan() && b.is_nan())));
        last.clone_from(&ys);
        moved
    });
    if !moved {
        return;
    }
    let y: serde_json::Map<String, serde_json::Value> =
        r.keys.iter().zip(&ys).filter(|(_, v)| v.is_finite()).map(|(k, v)| (k.clone(), serde_json::json!(v))).collect();
    let _ = r.out.send(serde_json::json!({ "k": "fr", "t": t(r), "y": y }).to_string());
}
