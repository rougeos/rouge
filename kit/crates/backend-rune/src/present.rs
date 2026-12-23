//! The inspect interface's `present` request (kit_core::inspect::Inspector::present): one more
//! frame, drawn even with nothing changed, and an answer once it is on screen, so that a picture
//! taken after the answer shows at least everything applied before the request. In an app of shell
//! surfaces: a frame of each one shown, and the answer once all are.
//!
//! The request runs on the interface thread after every batch submitted before it (the handle
//! runs updates in order), notes the last batch applied, and asks the renderer to report when the
//! next frame has been shown. The frame hook (lib.rs) names the frame drawn for it. Where the
//! display system confirms presentation (a Wayland compositor's presentation feedback, Metal's
//! presented time), the answer says `"display"` with the time; where the renderer reports only
//! that the frame was handed over, `"sent"`.

use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc;
use std::time::Duration;

use rune::{PresentedOutcome, Tx};
use serde_json::{Value, json};

use crate::view::Host;

/// The last batch applied on the interface thread (lib.rs, `submit`).
static LAST_BATCH: AtomicU64 = AtomicU64::new(0);

struct Waiting {
    id: u64,
    batch: u64,
    /// The first frame drawn after the request was queued: the one that carries it.
    frame: Option<u64>,
    /// How many are still to show it: the window, or each surface that is shown.
    left: usize,
    /// How it reached the screen, of those that have: at the latest of them.
    outcome: Option<PresentedOutcome>,
    reply: mpsc::Sender<Value>,
}

static WAITING: Mutex<Vec<Waiting>> = Mutex::new(Vec::new());
static NEXT: AtomicU64 = AtomicU64::new(1);

/// A batch was applied, on the interface thread.
pub(crate) fn applied(seq: u64) {
    LAST_BATCH.store(seq, Ordering::Relaxed);
}

/// A frame was drawn (lib.rs's frame hook): it carries every request still without a frame.
pub(crate) fn frame_drawn(seq: u64) {
    let mut w = WAITING.lock().unwrap();
    for r in w.iter_mut().filter(|r| r.frame.is_none()) {
        r.frame = Some(seq);
    }
}

/// Both are on the screen from the later of the two on.
fn both(a: PresentedOutcome, b: PresentedOutcome) -> PresentedOutcome {
    use PresentedOutcome::{Discarded, Presented};
    match (a, b) {
        (Discarded, _) | (_, Discarded) => Discarded,
        (Presented(Some(a)), Presented(Some(b))) => Presented(Some(a.max(b))),
        (Presented(_), Presented(_)) => Presented(None),
    }
}

fn answer(id: u64, outcome: PresentedOutcome) {
    let (r, outcome) = {
        let mut w = WAITING.lock().unwrap();
        let Some(i) = w.iter().position(|r| r.id == id) else { return };
        let r = &mut w[i];
        r.left -= 1;
        let outcome = r.outcome.map_or(outcome, |before| both(before, outcome));
        r.outcome = Some(outcome);
        if r.left > 0 {
            return;
        }
        (w.remove(i), outcome)
    };
    let v = match outcome {
        PresentedOutcome::Presented(Some(at)) => {
            json!({"frame": r.frame, "batch": r.batch, "shown": "display", "shownAt": crate::drags::wall(at)})
        }
        PresentedOutcome::Presented(None) => json!({"frame": r.frame, "batch": r.batch, "shown": "sent"}),
        PresentedOutcome::Discarded => json!({"frame": r.frame, "batch": r.batch, "discarded": true}),
    };
    let _ = r.reply.send(v);
}

/// The request: waits up to `timeout_s` for the answer.
pub(crate) fn request(timeout_s: f64) -> Result<Value, String> {
    let h = crate::HANDLE.get().ok_or("not running")?;
    let id = NEXT.fetch_add(1, Ordering::Relaxed);
    let (reply, rx) = mpsc::channel();
    // Drawn even with nothing changed: the renderer draws a frame that carries a request to report
    // its presentation.
    let shows = move |_h: &mut Host, tx: &mut Tx| {
        tx.after_presented(move |_h: &mut Host, outcome, _tx: &mut Tx| answer(id, outcome));
        true
    };
    h.app.update_if(move |h: &mut Host, tx: &mut Tx| {
        let surfaces = crate::shell::requested();
        let left = if crate::shell::active() { surfaces.len() } else { 1 };
        WAITING.lock().unwrap().push(Waiting { id, batch: LAST_BATCH.load(Ordering::Relaxed), frame: None, left, outcome: None, reply });
        if !crate::shell::active() {
            return shows(h, tx);
        }
        for o in surfaces {
            o.update_if(shows);
        }
        false
    });
    let got = rx.recv_timeout(Duration::from_secs_f64(timeout_s));
    if got.is_err() {
        WAITING.lock().unwrap().retain(|r| r.id != id);
    }
    got.map_err(|_| format!("no frame was shown within {timeout_s} s"))
}
