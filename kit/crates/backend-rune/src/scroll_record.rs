//! A recorder of real scrolling, for comparing our scrolling with a native list's under a
//! person's own hands (tests/bench/scroll_analyze.py; the canvas entry "Scrolling / Glide and stretch",
//! beside the AppKit reference, kit/apps/canvas/dev/open-appkit-ref).
//! With `KIT_SCROLL_RECORD=FILE`, every scroll event the window takes and every drawn frame's
//! scroll offsets are written to FILE as JSON lines, on a thread of their own:
//!
//! - `{"k":"ev", "t", "dx", "dy", "unit", "phase", "os_momentum", ...}`: one scroll event,
//!   `t` in seconds when it reached the window's thread, `os_momentum` whether it belongs to the
//!   system's momentum (dropped: our own glide is the only one). On macOS
//!   also the system's own record of the event: `hw` (its timestamp, same clock as `t`),
//!   `ns_phase` and `ns_momentum` (the event's phase and momentum phase), `ns_dy` (its scrolling
//!   delta, in points).
//! - `{"k":"fr", "t", "y": {key: offset}, "x": {key: offset}}`: a drawn frame, with the vertical
//!   (and, once one is not zero, horizontal) offset of each scroll area named in
//!   `KIT_SCROLL_RECORD_KEYS` (comma-separated testIDs; default
//!   `scroll-long,scroll-short,canvas-list`, the canvas's two lists and its sidebar's), only when
//!   one of them moved. A key is the area's testID; when no element has it as its key
//!   (a stage that prefixes the ids of what it shows), the element whose key ends with it is used.
//! - `{"k":"keys", "t", "found": {key: element key or null}}`: which recorded areas are on
//!   screen, whenever that changes, so a recording without offsets says why.
//! - `{"k":"zoom", "t", "enc", "view"}`: a drawn frame, with each zoomable area's content as it
//!   was drawn (zoom_view.rs, `recorded`).
//! - `{"k":"vis", "t", "shown"}`, `{"k":"focus", "t", "focused"}`: the window went off screen or
//!   came back (nothing is drawn, so nothing is recorded, while it is off screen: minimised,
//!   hidden, or covered whole by other windows), and it took or lost the keyboard.
//! - `{"k":"enc", "t", "seq", "outcome", "skip", "presents_at", "hz"}`: every frame the window
//!   ended (drawn, unchanged or skipped), the display time it was aimed at and the display's
//!   refresh rate; `{"k":"pr", "seq", "t"}`: when a drawn frame reached the screen (macOS Metal,
//!   Wayland with presentation timing). With them a recording made on any display gives frames
//!   presented against frames due. An `fr` line's `enc` is the last `enc` line's `seq` before it.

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
    /// The element key each recorded area resolved to at the last drawn frame.
    static FOUND: std::cell::RefCell<Option<Vec<Option<String>>>> = const { std::cell::RefCell::new(None) };
}

fn rec() -> Option<&'static Rec> {
    REC.get_or_init(|| {
        let out = lines_to("KIT_SCROLL_RECORD", "kit-scroll-record")?;
        let keys = std::env::var("KIT_SCROLL_RECORD_KEYS")
            .unwrap_or_else(|_| "scroll-long,scroll-short,canvas-list".into())
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        Some(Rec { out, start: Instant::now(), keys })
    })
    .as_ref()
}

/// The lines sent to the returned channel go to the file `var` names, on a thread called `thread`;
/// none when the variable is unset or the file cannot be made. The probe log writes so too.
pub(crate) fn lines_to(var: &str, thread: &str) -> Option<Sender<String>> {
    let path = std::env::var_os(var)?;
    let mut file = match std::fs::File::create(&path) {
        Ok(f) => std::io::BufWriter::new(f),
        Err(e) => {
            eprintln!("kit: {var}: {e}");
            return None;
        }
    };
    let (tx, rx) = channel::<String>();
    std::thread::Builder::new()
        .name(thread.into())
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
    Some(tx)
}

pub(crate) fn enabled() -> bool {
    rec().is_some()
}

fn t(r: &Rec) -> f64 {
    r.start.elapsed().as_secs_f64()
}

/// One scroll event as the window took it; `os_momentum`: it belongs to the system's momentum.
pub(crate) fn event(ev: &WindowEvent, os_momentum: bool) {
    let Some(r) = rec() else { return };
    if let WindowEvent::Focused(f) = ev {
        let _ = r.out.send(serde_json::json!({ "k": "focus", "t": t(r), "focused": f }).to_string());
        return;
    }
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
    #[cfg_attr(not(target_os = "macos"), allow(unused_mut, reason = "macOS adds the event's own time and phases"))]
    let mut line = serde_json::json!({
        "k": "ev", "t": now, "dx": dx, "dy": dy, "unit": unit, "phase": phase,
        "os_momentum": os_momentum,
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

/// The window went off screen (`shown` false) or came back.
pub(crate) fn visibility(_: &mut Host, shown: bool, _: &mut rune::Tx) {
    let Some(r) = rec() else { return };
    let _ = r.out.send(serde_json::json!({ "k": "vis", "t": t(r), "shown": shown }).to_string());
}

/// Every frame the window ended, drawn or not, for frames presented against frames due: `seq`,
/// `outcome` (drawn, unchanged, skipped), `skip` (why a frame was skipped), `presents_at` (the
/// display time it was aimed at) and `hz` (the display's refresh rate), on the recording's clock.
pub(crate) fn encoded(f: &rune::FrameEncoded) {
    let Some(r) = rec() else { return };
    let at = |i: Instant| i.saturating_duration_since(r.start).as_secs_f64();
    let outcome = match f.outcome() {
        rune::FrameOutcome::Drawn => "drawn",
        rune::FrameOutcome::Unchanged => "unchanged",
        _ => "skipped",
    };
    SEQ.set(f.seq());
    let _ = r.out.send(
        serde_json::json!({
            "k": "enc", "t": at(f.at()), "seq": f.seq(), "outcome": outcome, "skip": f.skipped().map(|s| format!("{s:?}")),
            "presents_at": f.presents_at().map(at), "hz": f.refresh_hz(),
        })
        .to_string(),
    );
}

/// A drawn frame reached the screen (`t`, the display's own time). Null: the system discarded it,
/// or gives no present times at all (a macOS virtual machine's display reports none).
pub(crate) fn presented(p: &rune::FramePresented) {
    let Some(r) = rec() else { return };
    let t = p.presented_at().map(|i| i.saturating_duration_since(r.start).as_secs_f64());
    let _ = r.out.send(serde_json::json!({ "k": "pr", "seq": p.seq(), "t": t }).to_string());
}

thread_local! {
    static SEQ: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// A drawn frame: the offsets of the recorded scroll areas, when one of them moved.
pub(crate) fn frame(rt: &Runtime<Host>) {
    let Some(r) = rec() else { return };
    for view in crate::zoom_view::recorded(rt) {
        let _ = r.out.send(serde_json::json!({ "k": "zoom", "t": t(r), "enc": SEQ.get(), "view": view }).to_string());
    }
    let found: Vec<Option<String>> = r.keys.iter().map(|k| resolve(rt, k)).collect();
    // Each area's (x, y), flattened: x then y per key.
    let now: Vec<f64> = found
        .iter()
        .flat_map(|k| k.as_deref().and_then(|k| rt.scroll_offset_f64(k)).map_or([f64::NAN, f64::NAN], |o| [o.0, o.1]))
        .collect();
    FOUND.with_borrow_mut(|last| {
        if last.as_ref() != Some(&found) {
            let map: serde_json::Map<String, serde_json::Value> =
                r.keys.iter().zip(&found).map(|(k, f)| (k.clone(), serde_json::json!(f))).collect();
            let _ = r.out.send(serde_json::json!({ "k": "keys", "t": t(r), "found": map }).to_string());
            *last = Some(found);
        }
    });
    let moved = LAST.with_borrow_mut(|last| {
        let moved = last.len() != now.len() || last.iter().zip(&now).any(|(a, b)| !(a == b || (a.is_nan() && b.is_nan())));
        last.clone_from(&now);
        moved
    });
    if !moved {
        return;
    }
    let axis = |i: usize| -> serde_json::Map<String, serde_json::Value> {
        r.keys
            .iter()
            .enumerate()
            .filter(|(j, _)| now[2 * j + i].is_finite())
            .map(|(j, k)| (k.clone(), serde_json::json!(now[2 * j + i])))
            .collect()
    };
    let (x, y) = (axis(0), axis(1));
    let mut line = serde_json::json!({ "k": "fr", "t": t(r), "y": y, "enc": SEQ.get() });
    if x.values().any(|v| v.as_f64() != Some(0.0)) {
        line["x"] = serde_json::Value::Object(x);
    }
    let _ = r.out.send(line.to_string());
}

/// The element key of the scroll area recorded as `key`: the element keyed so, or else the one
/// whose key ends with it after a separator (an id a stage prefixed); none when it is not shown.
fn resolve(rt: &Runtime<Host>, key: &str) -> Option<String> {
    if rt.scroll_offset_f64(key).is_some() {
        return Some(key.to_string());
    }
    let tree = rt.state.tree();
    let mut keys: Vec<&str> = tree
        .nodes
        .values()
        .map(|n| n.key.as_str())
        .filter(|k| k.len() > key.len() && k.ends_with(key) && !k.as_bytes()[k.len() - key.len() - 1].is_ascii_alphanumeric())
        .collect();
    keys.sort_unstable();
    keys.into_iter().find(|k| rt.scroll_offset_f64(k).is_some()).map(str::to_string)
}
