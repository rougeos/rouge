//! The probe log at the framework's level (desktop/touchpad/docs/probe-log.md): with
//! `KIT_PROBE_RECORD=FILE`, what the framework gets from the pointer and the touchpad is written to
//! FILE as JSON lines, to be set beside the logs of the same strokes at the protocol level and on
//! macOS.
//!
//! - `move`, `button`, `pinch` and a finger's `scroll` are the window's events as they reach the
//!   framework.
//! - A glide is ours, drawn here, and no window event says it: after the fingers lift, what an
//!   element's `onScroll` is told is written as a `scroll` with `momentum`.
//!
//! Only these five kinds: no key, no text, nothing of the machine or the person.

use std::collections::HashMap;
use std::sync::mpsc::Sender;
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

use kit_core::NodeId;
use kit_core::protocol::Event;
use rune::{GesturePhase, PointerButton, WheelDelta, WindowEvent};
use serde_json::{Value, json};

use crate::scroll_record::lines_to;

struct Log {
    out: Sender<String>,
    state: Mutex<State>,
}

#[derive(Default)]
struct State {
    /// A pinch's scale since its begin.
    scale: f64,
    /// The fingers lifted and nothing has been touched since: offsets that change now glide.
    lifted: bool,
    /// A line of this glide has been written.
    gliding: bool,
    /// Each scroll area's offset as `onScroll` was last told it.
    offsets: HashMap<NodeId, (f32, f32)>,
}

static LOG: OnceLock<Option<Log>> = OnceLock::new();

fn log() -> Option<&'static Log> {
    LOG.get_or_init(|| {
        let out = lines_to("KIT_PROBE_RECORD", "kit-probe-log")?;
        let clock = if cfg!(target_os = "macos") { "uptime" } else { "monotonic" };
        let _ = out.send(
            json!({ "k": "probe", "v": 1, "writer": "kit", "level": "framework", "clock": clock, "times": "us" }).to_string(),
        );
        Some(Log { out, state: Mutex::default() })
    })
    .as_ref()
}

pub(crate) fn enabled() -> bool {
    log().is_some()
}

/// Now, in microseconds, on the clock the header names.
fn now_us() -> u64 {
    #[cfg(target_os = "macos")]
    let clock = libc::CLOCK_UPTIME_RAW;
    #[cfg(not(target_os = "macos"))]
    let clock = libc::CLOCK_MONOTONIC;
    let mut ts = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    // SAFETY: clock_gettime writes the struct given.
    unsafe { libc::clock_gettime(clock, &mut ts) };
    ts.tv_sec as u64 * 1_000_000 + ts.tv_nsec as u64 / 1000
}

/// One line: `fields`, its kind, the event's own time (`at`, when the renderer gives one) and now.
fn write(l: &Log, kind: &str, at: Option<Instant>, mut fields: Value) {
    let arr = now_us();
    fields["k"] = json!(kind);
    fields["t"] = json!(at.map_or(arr, |at| arr.saturating_sub(at.elapsed().as_micros() as u64)));
    fields["arr"] = json!(arr);
    let _ = l.out.send(fields.to_string());
}

/// The kernel's code for a button.
fn code(b: PointerButton) -> u32 {
    match b {
        PointerButton::Primary => 0x110,
        PointerButton::Secondary => 0x111,
        PointerButton::Middle => 0x112,
        PointerButton::Back => 0x113,
        PointerButton::Forward => 0x114,
        PointerButton::Other(n) => u32::from(n),
        _ => 0,
    }
}

fn phase(p: GesturePhase) -> &'static str {
    match p {
        GesturePhase::Began => "begin",
        GesturePhase::Ended => "end",
        _ => "change",
    }
}

/// A window event as the framework got it, at `at`; `os_momentum`: the system's momentum, which
/// our scrolling drops (platform.rs), so no app gets it.
pub(crate) fn event(ev: &WindowEvent, os_momentum: bool, at: Option<Instant>) {
    let Some(l) = log() else { return };
    let mut s = l.state.lock().unwrap();
    match *ev {
        WindowEvent::PointerMoved { x, y, .. } => write(l, "move", at, json!({ "x": x, "y": y })),
        WindowEvent::PointerButton { button, pressed, .. } => {
            s.lifted = false;
            let state = if pressed { "press" } else { "release" };
            write(l, "button", at, json!({ "button": code(button), "state": state }));
        }
        WindowEvent::Wheel { delta, phase: p, .. } if !os_momentum => {
            let (dx, dy, unit, source) = match delta {
                WheelDelta::Points { dx, dy } => (dx, dy, "pt", None),
                WheelDelta::Lines { dx, dy } => (dx, dy, "line", Some("wheel")),
                _ => return,
            };
            // Only a finger's scroll, which comes in points, ends in a lift that can glide.
            s.lifted = unit == "pt" && matches!(p, GesturePhase::Ended);
            s.gliding = false;
            let mut fields = json!({ "unit": unit, "source": source, "phase": phase(p), "momentum": "none" });
            for (key, v) in [("dx", dx), ("dy", dy)] {
                if v != 0.0 {
                    fields[key] = json!(v);
                }
            }
            write(l, "scroll", at, fields);
        }
        WindowEvent::PinchGesture { delta, phase: p, .. } => {
            s.lifted = false;
            if matches!(p, GesturePhase::Began) {
                s.scale = 1.0;
            }
            s.scale *= 1.0 + delta;
            write(l, "pinch", at, json!({ "phase": phase(p), "scale": s.scale }));
        }
        _ => {}
    }
}

/// An event on its way to the app: of those, a glide's offsets.
pub(crate) fn sent(e: &Event) {
    let Some(l) = log() else { return };
    let &Event::Scroll { id, x, y } = e else { return };
    let mut s = l.state.lock().unwrap();
    let (last_x, last_y) = s.offsets.insert(id, (x, y)).unwrap_or_default();
    // The sign of a scroll event's amounts: content that moves down and right is positive.
    let (dx, dy) = (last_x - x, last_y - y);
    if !s.lifted || (dx == 0.0 && dy == 0.0) {
        return;
    }
    let momentum = if s.gliding { "change" } else { "begin" };
    s.gliding = true;
    let mut fields = json!({ "unit": "pt", "source": null, "phase": "none", "momentum": momentum });
    for (key, v) in [("dx", dx), ("dy", dy)] {
        if v != 0.0 {
            fields[key] = json!(v);
        }
    }
    write(l, "scroll", None, fields);
}
