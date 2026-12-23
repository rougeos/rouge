//! The delay of drags (docs/protocol.md, "Drag delay"; T135): for each pointer input of a `track`
//! gesture, the time from the input to the presentation of the first frame that shows it (or a
//! later input of the same gesture: a move the app merged away is shown by the next one it
//! handled), with the stages between, and the intervals of the frames drawn meanwhile. Always
//! on, in a small ring, read with the `drags` request of the inspect interface.
//!
//! The stages, in wall-clock milliseconds:
//!
//! - `input`: the platform's own time for the input when it gives one (macOS: the event's
//!   timestamp), else when the window received it. The renderer stamps inputs on its own clock;
//!   that clock is mapped onto the wall clock by the smallest gap seen between an input's stamp
//!   and its handling, so an input handled at once has `input` equal to `ui`.
//! - `frame`: the start of the frame whose update handled it, when the input was handled inside
//!   one (macOS hands input to the window in its frame's update): `input` to `frame` is the wait
//!   for that frame, `frame` to `ui` the part of its update before the handler.
//! - `ui`: the interface thread handled it and sent it to the app.
//! - `received`, `handled`, `committing`, `sent`: the app's thread received it, its handler
//!   returned, React had rendered the update and started its commit, the commit was sent (the
//!   batch's `input`, from the app, read from the native module's clock, the same as ours).
//! - `submitted`: that commit reached the backend; `applied`: the interface thread applied it.
//! - `encoded`: the first frame drawn after it was encoded; `presented`: the display time that
//!   frame was aimed at, where the display paces the window (macOS), else its encoding.
//!
//! Every stage is on one clock, the system's wall clock (`now_ms`), but `input` on macOS, which is
//! the event's own time mapped onto it (above).
//!
//! The frames drawn while a gesture is held are kept too, each with its own times on the
//! interface thread: its start (after its drawable came), its update (events, the view, layout,
//! paint), its encode (uploads, the renderer's prepare and draw, the submit), the present call,
//! and the GPU's own time where the GPU reports it. So waiting for a frame and drawing one can be
//! told apart, and a long frame says where its time went.
//!
//! Cost: per input, one lock and a push into a ring of [`MOVES`] entries; per drawn frame, one
//! lock (and a push into a ring of [`FRAMES`] frames while a gesture is held). Nothing asks to
//! be told when a frame reaches the screen: a request per commit to be told so (the renderer's
//! presentation feedback) made the app fall behind a drag on Linux (T135, measured: 69 ms
//! behind became 475 ms with the app answering 40 ms late), so the time comes from the frame's
//! own pacing.

use std::collections::VecDeque;
use std::sync::Mutex;
use std::time::Instant;

use kit_core::NodeId;
use kit_core::protocol::InputAnswer;
use serde_json::{Value, json};

use crate::now_ms;

/// Inputs kept.
const MOVES: usize = 400;
/// Frame intervals kept.
const FRAMES: usize = 600;

#[derive(Clone, Default)]
struct Move {
    n: u64,
    id: NodeId,
    phase: &'static str,
    /// The renderer's own stamp for the input, in its clock's milliseconds.
    stamp: f64,
    ui: f64,
    app: Option<InputAnswer>,
    submitted: Option<f64>,
    applied: Option<f64>,
    encoded: Option<f64>,
    presented: Option<f64>,
    /// The input whose commit showed this one (itself, or a later one when it was merged away).
    shown_by: Option<u64>,
    /// The presentation time is the display's own.
    display_time: bool,
    /// The first frame drawn after the interface thread moved the element this input drags
    /// (draggable.rs), without the app.
    followed: Option<f64>,
    /// The start of the frame whose update handled this input, if one did.
    frame: Option<f64>,
}

/// One frame drawn while a gesture was held: wall-clock ms, and its parts in ms.
#[derive(Clone, Default)]
struct Frame {
    seq: u64,
    start: f64,
    /// From the previous frame's start (or its end, where the start is not known).
    interval: Option<f64>,
    update: Option<f64>,
    encode: Option<f64>,
    /// The present call, after the encode.
    present: Option<f64>,
    gpu: Option<f64>,
    damage: Option<u8>,
    draw_calls: Option<u16>,
    paint_misses: Option<u32>,
    /// Inputs of the gesture its update handled.
    inputs: u32,
    /// Inputs whose answer from the app it was the first to show.
    answers: u32,
}

impl Frame {
    /// The interface thread's own time for it: update, encode and present.
    fn busy(&self) -> Option<f64> {
        Some(self.update? + self.encode? + self.present.unwrap_or(0.0))
    }
}

#[derive(Default)]
struct Ring {
    next: u64,
    moves: VecDeque<Move>,
    /// The smallest gap seen between an input's handling (wall clock) and its stamp (the
    /// renderer's clock): maps the renderer's clock onto the wall clock.
    offset: Option<f64>,
    /// Inputs answered by a commit that the interface thread has applied, waiting for the next
    /// drawn frame: (input, when applied).
    waiting_frame: Vec<u64>,
    /// Inputs whose dragged element the interface thread moved, waiting for the next drawn frame.
    waiting_follow: Vec<u64>,
    held: bool,
    /// The frames drawn while a gesture is held (and the frame after it ends).
    frames: VecDeque<Frame>,
    last_frame: Option<f64>,
    hz: Option<f64>,
}

static RING: std::sync::LazyLock<Mutex<Ring>> = std::sync::LazyLock::new(Default::default);

/// The interface thread handled a `track` input (`stamp_s`: the renderer's stamp, in seconds):
/// returns its number.
pub(crate) fn input(id: NodeId, phase: &'static str, stamp_s: f64) -> u64 {
    let ui = now_ms();
    let stamp = stamp_s * 1000.0;
    let mut r = RING.lock().unwrap();
    r.next += 1;
    let n = r.next;
    if stamp.is_finite() && stamp > 0.0 {
        let gap = ui - stamp;
        r.offset = Some(r.offset.map_or(gap, |o| o.min(gap)));
    }
    if r.moves.len() == MOVES {
        r.moves.pop_front();
    }
    r.moves.push_back(Move { n, id, phase, stamp, ui, ..Default::default() });
    match phase {
        "down" => {
            r.held = true;
            r.last_frame = None;
        }
        "up" => r.held = false,
        _ => {}
    }
    n
}

fn find(r: &mut Ring, n: u64) -> Option<&mut Move> {
    let first = r.moves.front()?.n;
    let i = n.checked_sub(first)? as usize;
    r.moves.get_mut(i).filter(|m| m.n == n)
}

/// A commit that answers input `a.n` reached the backend.
pub(crate) fn submitted(a: InputAnswer) {
    let t = now_ms();
    let mut r = RING.lock().unwrap();
    if let Some(m) = find(&mut r, a.n) {
        m.app = Some(a);
        m.submitted = Some(t);
    }
}

/// The interface thread applied the commit that answers input `n`.
pub(crate) fn applied(n: u64) {
    let t = now_ms();
    let mut r = RING.lock().unwrap();
    if let Some(m) = find(&mut r, n) {
        m.applied = Some(t);
        r.waiting_frame.push(n);
    }
}

/// The interface thread moved the element that input `n` drags (draggable.rs).
pub(crate) fn followed(n: u64) {
    RING.lock().unwrap().waiting_follow.push(n);
}

/// Each frame the window ended (rows.rs's hook, lib.rs).
pub(crate) fn frame_encoded(f: &rune::FrameEncoded) {
    if f.outcome() != rune::FrameOutcome::Drawn {
        return;
    }
    let mut r = RING.lock().unwrap();
    if !r.held && r.waiting_frame.is_empty() && r.waiting_follow.is_empty() && r.last_frame.is_none() {
        return;
    }
    let at = wall(f.at());
    if let Some(hz) = f.refresh_hz() {
        r.hz = Some(hz);
    }
    let start = f.started().map(wall).unwrap_or(at);
    // The inputs this frame's update handled: those the interface thread handled between its
    // start and its end.
    let mut inputs = 0;
    for m in r.moves.iter_mut().rev() {
        if m.ui < start {
            break;
        }
        if m.ui <= at && m.frame.is_none() {
            m.frame = Some(start);
            inputs += 1;
        }
    }
    let gpu = f.gpu_stats();
    let frame = Frame {
        seq: f.seq(),
        start,
        interval: r.last_frame.map(|l| start - l),
        update: f.update_ms(),
        encode: f.encode_ms(),
        present: f.present_returned().map(|p| wall(p) - at),
        gpu: gpu.and_then(|g| g.gpu_us).map(|us| us as f64 / 1000.0),
        damage: gpu.map(|g| g.damage_pct),
        draw_calls: gpu.map(|g| g.draw_calls),
        paint_misses: f.cache_counts().map(|c| c.paint_misses),
        inputs,
        answers: r.waiting_frame.len() as u32,
    };
    if r.frames.len() == FRAMES {
        r.frames.pop_front();
    }
    r.frames.push_back(frame);
    // One frame past the gesture's end, then nothing until the next press.
    r.last_frame = if r.held { Some(start) } else { None };
    for n in std::mem::take(&mut r.waiting_follow) {
        if let Some(m) = find(&mut r, n) {
            m.followed = Some(f.presents_at().map(wall).unwrap_or(at));
        }
    }
    let (presented, display_time) = match f.presents_at() {
        Some(i) => (wall(i), true),
        None => (at, false),
    };
    for n in std::mem::take(&mut r.waiting_frame) {
        let Some(m) = find(&mut r, n) else { continue };
        m.encoded = Some(at);
        // This input, and every earlier one of the same element not yet shown: the app merged
        // them away, or handled them without a commit of their own; this frame is the first that
        // shows where they led.
        let id = m.id;
        for m in r.moves.iter_mut().rev().skip_while(|m| m.n > n) {
            if m.shown_by.is_some() {
                break;
            }
            if m.id == id {
                m.shown_by = Some(n);
                m.presented = Some(presented);
                m.display_time = display_time;
            }
        }
    }
}

/// `at` on the wall clock; it may be ahead (a frame's display time).
pub(crate) fn wall(at: Instant) -> f64 {
    let now = Instant::now();
    now_ms() - now.saturating_duration_since(at).as_secs_f64() * 1000.0 + at.saturating_duration_since(now).as_secs_f64() * 1000.0
}

fn spread(mut v: Vec<f64>) -> Value {
    if v.is_empty() {
        return Value::Null;
    }
    v.sort_by(|a, b| a.total_cmp(b));
    let q = |p: f64| (v[((v.len() - 1) as f64 * p).round() as usize] * 10.0).round() / 10.0;
    json!({"n": v.len(), "median": q(0.5), "p95": q(0.95), "worst": q(1.0)})
}

/// The frames kept: the spread of each part, the share of each interval the interface thread was
/// busy, the slowest frames in full, and the last ones.
fn frames(r: &Ring) -> Value {
    let fs = &r.frames;
    let of = |g: &dyn Fn(&Frame) -> Option<f64>| spread(fs.iter().filter_map(g).collect());
    let row = |f: &Frame| {
        let ms = |v: Option<f64>| v.map(|v| (v * 100.0).round() / 100.0);
        json!({
            "seq": f.seq, "interval": ms(f.interval), "update": ms(f.update), "encode": ms(f.encode),
            "present": ms(f.present), "busy": ms(f.busy()), "gpu": ms(f.gpu), "damage": f.damage,
            "drawCalls": f.draw_calls, "paintMisses": f.paint_misses, "inputs": f.inputs, "answers": f.answers,
        })
    };
    let mut slow: Vec<&Frame> = fs.iter().filter(|f| f.interval.is_some()).collect();
    slow.sort_by(|a, b| b.interval.unwrap_or(0.0).total_cmp(&a.interval.unwrap_or(0.0)));
    json!({
        "hz": r.hz,
        "n": fs.len(),
        "interval": of(&|f| f.interval),
        // The interface thread's own time per frame, and the rest of each interval (waiting for
        // the display, or for something else: input, the app's commit).
        "busy": of(&|f| f.busy()),
        "idle": of(&|f| Some(f.interval? - f.busy()?)),
        "update": of(&|f| f.update),
        "encode": of(&|f| f.encode),
        "present": of(&|f| f.present),
        "gpu": of(&|f| f.gpu),
        "slowest": slow.iter().take(5).map(|f| row(f)).collect::<Vec<_>>(),
        "recent": fs.iter().rev().take(60).rev().map(row).collect::<Vec<_>>(),
    })
}

/// The `drags` request: the last inputs with their stages (ms after the input), the spread of
/// the whole delay and of each stage over the last gesture and over every input kept, and the
/// frame intervals.
pub(crate) fn report() -> Value {
    let r = RING.lock().unwrap();
    let offset = r.offset.unwrap_or(0.0);
    let input_at = |m: &Move| if m.stamp > 0.0 { (m.stamp + offset).min(m.ui) } else { m.ui };
    let stages = |m: &Move| -> Vec<(&'static str, Option<f64>)> {
        let a = m.app;
        vec![
            ("ui", Some(m.ui)),
            ("received", a.map(|a| a.received)),
            ("handled", a.map(|a| a.handled)),
            ("committing", a.map(|a| a.committing).filter(|c| *c > 0.0)),
            ("sent", a.map(|a| a.sent)),
            ("submitted", m.submitted),
            ("applied", m.applied),
            ("encoded", m.encoded),
            ("presented", m.presented),
        ]
    };
    let row = |m: &Move| {
        let t0 = input_at(m);
        let mut o = serde_json::Map::new();
        o.insert("n".into(), json!(m.n));
        o.insert("id".into(), json!(m.id));
        o.insert("phase".into(), json!(m.phase));
        o.insert("input".into(), json!(t0));
        for (k, v) in stages(m) {
            if let Some(v) = v {
                o.insert(k.into(), json!(((v - t0) * 100.0).round() / 100.0));
            }
        }
        if let Some(v) = m.frame {
            o.insert("frame".into(), json!(((v - t0) * 100.0).round() / 100.0));
        }
        if let Some(v) = m.followed {
            o.insert("followed".into(), json!(((v - t0) * 100.0).round() / 100.0));
        }
        if let Some(s) = m.shown_by
            && s != m.n
        {
            o.insert("shownBy".into(), json!(s));
        }
        Value::Object(o)
    };
    let summary = |ms: &[&Move]| {
        let shown: Vec<&&Move> = ms.iter().filter(|m| m.presented.is_some()).collect();
        let delay = spread(shown.iter().map(|m| m.presented.unwrap() - input_at(m)).collect());
        // Each stage's own time, over the inputs that went through the app themselves.
        let own: Vec<&&Move> = shown.iter().filter(|m| m.shown_by == Some(m.n) && m.app.is_some()).copied().collect();
        let mut st = serde_json::Map::new();
        let names = ["input", "ui", "received", "handled", "committing", "sent", "submitted", "applied", "encoded", "presented"];
        for w in names.windows(2) {
            let d: Vec<f64> = own
                .iter()
                .filter_map(|m| {
                    let s = stages(m);
                    let get = |k: &str| if k == "input" { Some(input_at(m)) } else { s.iter().find(|(n, _)| *n == k).and_then(|(_, v)| *v) };
                    Some(get(w[1])? - get(w[0])?)
                })
                .collect();
            st.insert(format!("{}-{}", w[0], w[1]), spread(d));
        }
        // The wait for the frame that handled the input, and the part of its update before.
        st.insert("input-frame".into(), spread(ms.iter().filter_map(|m| Some(m.frame? - input_at(m))).collect()));
        st.insert("frame-ui".into(), spread(ms.iter().filter_map(|m| Some(m.ui - m.frame?)).collect()));
        // The interface thread's own frame, for inputs whose dragged element it moved (draggable.rs).
        st.insert("input-followed".into(), spread(ms.iter().filter_map(|m| Some(m.followed? - input_at(m))).collect()));
        json!({
            "inputs": ms.len(),
            "shown": shown.len(),
            "merged": shown.iter().filter(|m| m.shown_by != Some(m.n)).count(),
            "delay": delay,
            "stages": st,
            "displayTime": shown.iter().all(|m| m.display_time),
        })
    };
    let all: Vec<&Move> = r.moves.iter().collect();
    let last_down = r.moves.iter().rposition(|m| m.phase == "down").unwrap_or(0);
    let last: Vec<&Move> = r.moves.iter().skip(last_down).collect();
    json!({
        // Where `input` comes from: the platform's own time for the event (macOS), or when the
        // window received it.
        "clock": if cfg!(target_os = "macos") { "platform" } else { "arrival" },
        "last": summary(&last),
        "all": summary(&all),
        "frames": frames(&r),
        "held": r.held,
        "inputs": r.moves.iter().rev().take(300).rev().map(row).collect::<Vec<_>>(),
    })
}
