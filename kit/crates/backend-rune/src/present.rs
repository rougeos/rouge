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

use rune::{PresentedOutcome, Tx};
use serde_json::{Value, json};

use crate::drawers::{self, Drawer};
use crate::host::OWN_WINDOW;
use crate::view::Host;
use crate::windows;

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
    /// How many show it: each window that is shown, or each surface.
    asked: usize,
    /// The names of those that drew a frame for it, and how it reached the screen, of those that
    /// have: how many, and at the latest of them.
    handed: Vec<Option<String>>,
    shown: usize,
    outcome: Option<PresentedOutcome>,
    /// What the window's frames came to since, for a request nothing answers (`unanswered`):
    /// how many were drawn, and the others by what kept them from it.
    drawn: u32,
    undrawn: Vec<(String, u32)>,
    reply: mpsc::Sender<Reply>,
}

enum Reply {
    /// The frame that carries the request was handed over, by each that shows it.
    Handed,
    Answer(Value),
    /// An app of shell surfaces asks for none to be shown now: there will be no frame.
    NoSurface,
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
            r.frame.get_or_insert(f.seq());
            if r.handed.len() < r.asked && !r.handed.iter().any(|name| name.as_deref() == f.window()) {
                r.handed.push(f.window().map(str::to_string));
                if r.handed.len() == r.asked {
                    let _ = r.reply.send(Reply::Handed);
                }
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
        r.shown += 1;
        let outcome = r.outcome.map_or(outcome, |before| both(before, outcome));
        r.outcome = Some(outcome);
        if r.shown < r.asked {
            return;
        }
        (w.remove(i), outcome)
    };
    let v = match outcome {
        PresentedOutcome::Presented(Some(at)) => {
            json!({"frame": r.frame, "batch": r.batch, "shown": "display", "shownAt": crate::drags::wall(at)})
        }
        PresentedOutcome::Presented(None) => sent(&r),
        PresentedOutcome::Discarded => json!({"frame": r.frame, "batch": r.batch, "discarded": true}),
    };
    let _ = r.reply.send(Reply::Answer(v));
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
        let (others, is_own_window) = if crate::shell::active() {
            (crate::shell::requested().into_iter().map(Drawer::Surface).collect(), false)
        } else {
            let windows = windows::on_screen();
            let others = windows.iter().filter(|slot| **slot != OWN_WINDOW).filter_map(|slot| drawers::of_slot(*slot)).collect::<Vec<_>>();
            (others, windows.is_empty() || windows.contains(&OWN_WINDOW))
        };
        let asked = others.len() + usize::from(is_own_window);
        if asked == 0 {
            let _ = reply.send(Reply::NoSurface);
            return false;
        }
        WAITING.lock().unwrap().push(Waiting {
            id,
            batch: LAST_BATCH.load(Ordering::Relaxed),
            frame: None,
            asked,
            handed: Vec::new(),
            shown: 0,
            outcome: None,
            drawn: 0,
            undrawn: Vec::new(),
            reply,
        });
        for d in others {
            d.update_if(shows);
        }
        is_own_window && shows(h, tx)
    });
    let end = Instant::now() + Duration::from_secs_f64(timeout_s);
    let mut unconfirmed = None;
    loop {
        let until = unconfirmed.map_or(end, |at: Instant| at.min(end));
        match rx.recv_timeout(until.saturating_duration_since(Instant::now())) {
            Ok(Reply::Handed) => unconfirmed = Some(Instant::now() + UNCONFIRMED),
            Ok(Reply::Answer(v)) => return Ok(v),
            Ok(Reply::NoSurface) => return Err("no frame was shown: the app has no shell surface to show one".into()),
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
