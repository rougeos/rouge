//! The inspect interface's `present` request (kit_core::inspect::Inspector::present): one more
//! frame, drawn even with nothing changed, and an answer once it is on screen, so that a picture
//! taken after the answer shows at least everything applied before the request.
//!
//! The request runs on the interface thread after every batch submitted before it (the handle
//! runs updates in order), notes the last batch applied, and asks the renderer to report when the
//! next frame has been shown. The frame hook (lib.rs) names the frame drawn for it. Where the
//! display system confirms presentation (a Wayland compositor's presentation feedback, Metal's
//! presented time), the answer says `"display"` with the time; where the renderer reports only
//! that the frame was handed over, `"sent"`. So too where the display system says nothing of a
//! frame for [`UNCONFIRMED`] after it was handed over: it may never (T843).

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Mutex, Once};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

/// How long the display system may take to confirm a frame that was handed over. From then on the
/// answer is `"sent"`. A frame still to be drawn, on a machine however busy, does not count.
const UNCONFIRMED: Duration = Duration::from_secs(3);

/// The last batch applied on the interface thread (lib.rs, `submit`).
static LAST_BATCH: AtomicU64 = AtomicU64::new(0);

struct Waiting {
    id: u64,
    batch: u64,
    /// The first frame drawn after the request was queued: the one that carries it.
    frame: Option<u64>,
    /// What the window's frames came to since, for a request nothing answers (`unanswered`):
    /// how many were drawn, and the others by what kept them from it.
    drawn: u32,
    undrawn: Vec<(String, u32)>,
    reply: mpsc::Sender<Reply>,
}

enum Reply {
    /// The frame that carries the request was handed over.
    Handed,
    Answer(Value),
}

static WAITING: Mutex<Vec<Waiting>> = Mutex::new(Vec::new());
static NEXT: AtomicU64 = AtomicU64::new(1);

/// A batch was applied, on the interface thread.
pub(crate) fn applied(seq: u64) {
    LAST_BATCH.store(seq, Ordering::Relaxed);
}

/// A frame ended (lib.rs's frame hook). A drawn one carries every request still without a frame.
pub(crate) fn frame_ended(f: &rune::FrameEncoded) {
    let mut w = WAITING.lock().unwrap();
    for r in w.iter_mut() {
        if f.outcome() == rune::FrameOutcome::Drawn {
            if r.frame.is_none() {
                r.frame = Some(f.seq());
                let _ = r.reply.send(Reply::Handed);
            }
            r.drawn += 1;
            continue;
        }
        let why = f.skipped().map_or_else(|| "unchanged".to_string(), |s| format!("skipped: {s:?}"));
        match r.undrawn.iter_mut().find(|(w, _)| *w == why) {
            Some((_, n)) => *n += 1,
            None => r.undrawn.push((why, 1)),
        }
    }
}

/// Why a request got no answer, as far as the window's frames tell: none came, they were not
/// drawn, or one was drawn and the display system never confirmed it.
fn unanswered(r: Option<Waiting>, timeout_s: f64) -> String {
    let mut said = format!("no frame was shown within {timeout_s} s");
    let Some(r) = r else { return said };
    match r.frame {
        Some(seq) => said += &format!("; frame {seq} was drawn for it and never confirmed ({} drawn since)", r.drawn),
        None if r.undrawn.is_empty() => said += "; the window came to no frame at all",
        None => said += "; no frame was drawn",
    }
    for (why, n) in &r.undrawn {
        said += &format!("; {n} {why}");
    }
    said
}

fn take(id: u64) -> Option<Waiting> {
    let mut w = WAITING.lock().unwrap();
    w.iter().position(|r| r.id == id).map(|i| w.remove(i))
}

fn sent(r: &Waiting) -> Value {
    json!({"frame": r.frame, "batch": r.batch, "shown": "sent"})
}

fn answer(id: u64, outcome: rune::PresentedOutcome) {
    let Some(r) = take(id) else { return };
    let v = match outcome {
        rune::PresentedOutcome::Presented(Some(at)) => {
            json!({"frame": r.frame, "batch": r.batch, "shown": "display", "shownAt": crate::drags::wall(at)})
        }
        rune::PresentedOutcome::Presented(None) => sent(&r),
        rune::PresentedOutcome::Discarded => json!({"frame": r.frame, "batch": r.batch, "discarded": true}),
    };
    let _ = r.reply.send(Reply::Answer(v));
}

/// The request: waits up to `timeout_s` for the answer.
pub(crate) fn request(timeout_s: f64) -> Result<Value, String> {
    let h = crate::HANDLE.get().ok_or("not running")?;
    let id = NEXT.fetch_add(1, Ordering::Relaxed);
    let (reply, rx) = mpsc::channel();
    h.update_if(move |_host: &mut crate::view::Host, tx: &mut rune::Tx| {
        WAITING.lock().unwrap().push(Waiting { id, batch: LAST_BATCH.load(Ordering::Relaxed), frame: None, drawn: 0, undrawn: Vec::new(), reply });
        tx.after_presented(move |_h: &mut crate::view::Host, outcome, _tx: &mut rune::Tx| answer(id, outcome));
        // Drawn even with nothing changed: the renderer draws a frame that carries a request
        // to report its presentation.
        true
    });
    let end = Instant::now() + Duration::from_secs_f64(timeout_s);
    let mut unconfirmed = None;
    loop {
        let until = unconfirmed.map_or(end, |at: Instant| at.min(end));
        match rx.recv_timeout(until.saturating_duration_since(Instant::now())) {
            Ok(Reply::Handed) => unconfirmed = Some(Instant::now() + UNCONFIRMED),
            Ok(Reply::Answer(v)) => return Ok(v),
            Err(RecvTimeoutError::Timeout) if until < end => {
                // None: the answer came just now, and is read next.
                let Some(r) = take(id) else {
                    unconfirmed = None;
                    continue;
                };
                never_confirmed(&r);
                return Ok(sent(&r));
            }
            Err(_) => return Err(unanswered(take(id), timeout_s)),
        }
    }
}

/// Once a process: a machine whose display system does not confirm frames is known by this line.
fn never_confirmed(r: &Waiting) {
    static SAID: Once = Once::new();
    SAID.call_once(|| {
        eprintln!(
            "kit: the display system did not confirm frame {} within {} s of it being drawn; such a frame is answered as sent",
            r.frame.unwrap_or_default(),
            UNCONFIRMED.as_secs()
        );
    });
}
