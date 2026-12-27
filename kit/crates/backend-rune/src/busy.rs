//! The window's busy state (docs/threads.md, "Busy state"): when the app has not answered for a
//! set time (`KIT_BUSY_MS`, default 1000 ms), the window shows its last frame dimmed with a
//! spinner over it and takes no input until the app answers. Never empty slots, and never stale
//! content presented as live.
//!
//! Two ways the app can fail to answer, one per threading model:
//!
//! - **JavaScript on the interface thread** (an option): a script that runs long holds the
//!   thread that draws, so nothing in this process can draw the spinner; the window keeps its
//!   last frame on screen (the compositor holds its buffer) and input waits in the queue. The
//!   watchdog here only notices and reports it (the log, and the inspect request `busy`, which is
//!   answered off the interface thread). Drawing the spinner over the held frame is the
//!   compositor's part on our OS, and the system's on macOS (docs/threads.md).
//! - **JavaScript in a worker** (the default): the interface thread is free, so it draws the busy
//!   state itself. A list that waited for rows past the limit stops waiting, or events have waited
//!   for the app past the limit (a ping the app answers tells when it has reached them), and the
//!   whole window is drawn with a dimmed layer and a spinner over it, which takes every pointer
//!   event, until the app answers. A worker that has ended (`app_gone`) leaves the window busy for
//!   good, and says so in the log; with no window on screen, the process ends
//!   ([`end_without_app`]).
//!
//! The watchdog is a thread that polls every 20 ms, but only while there is something to watch:
//! a script running on the interface thread, or events the app has not answered. Otherwise it is
//! parked, and costs an idle app no wake-up at all (T416; it used to wake 50 times a second in
//! every process of ours). See [`wake`] for why a stall that begins while it is parked is never
//! missed.

use std::collections::BTreeSet;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering, fence};
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};
use std::thread::Thread;
use std::time::Duration;

use kit_core::props::Glyph;
use serde_json::{Value, json};

use crate::now_ms;

/// When JavaScript on the interface thread started its current run (wall clock, ms), or 0.
static JS_SINCE: AtomicU64 = AtomicU64::new(0);
/// The window is drawn busy (worker model).
static SHOWN: AtomicBool = AtomicBool::new(false);
/// Since when it is (wall clock, ms).
static SHOWN_AT: AtomicU64 = AtomicU64::new(0);

/// The app has not answered for [`LETS_GO_AFTER`]: its windows hold no other ([`lets_go`]).
static LETS_GO: AtomicBool = AtomicBool::new(false);
/// How long an app may leave another program's window held without an answer (`<Window isModal>`). As
/// long as our compositor waits for a program whose drawing hangs, which it finds out itself; of this
/// one it hears nothing, as the drawing side goes on answering.
const LETS_GO_AFTER: Duration = Duration::from_secs(3);

struct Log {
    /// Since when the app has not answered, if it has not.
    since: Option<f64>,
    /// Each period past the limit: when it started and how long it lasted.
    stalls: Vec<Value>,
}

static LOG: Mutex<Log> = Mutex::new(Log { since: None, stalls: Vec::new() });

/// T2211, for measuring only, to be taken out before it lands: with KIT_HANG_MEASURE, how long the
/// drawing thread and the app's take to answer a question, from the program's start on.
#[cfg(feature = "test-hooks")]
pub(crate) mod measure {
    use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
    use std::time::{Duration, Instant};

    static ON: AtomicBool = AtomicBool::new(false);
    static DREW: AtomicU64 = AtomicU64::new(0);
    static ANSWERED: AtomicU64 = AtomicU64::new(0);
    static SHOWN: AtomicU64 = AtomicU64::new(0);
    static FRAMES: AtomicU64 = AtomicU64::new(0);

    /// Since the process began, in ms (its start and the clock, both of the time since boot).
    fn age() -> u64 {
        let stat = std::fs::read_to_string("/proc/self/stat").unwrap_or_default();
        let start: u64 = stat.rsplit(')').next().and_then(|r| r.split_whitespace().nth(19)).and_then(|v| v.parse().ok()).unwrap_or(0);
        let up = std::fs::read_to_string("/proc/uptime").unwrap_or_default();
        let up: f64 = up.split_whitespace().next().and_then(|v| v.parse().ok()).unwrap_or(0.0);
        // SAFETY: a plain query.
        let hz = unsafe { libc::sysconf(libc::_SC_CLK_TCK) }.max(1) as u64;
        ((up * 1000.0) as u64).saturating_sub(start * 1000 / hz)
    }

    pub(crate) fn drew() {
        DREW.store(age(), Ordering::Release);
    }

    pub(crate) fn answered() {
        if ON.load(Ordering::Acquire) {
            ANSWERED.store(age(), Ordering::Release);
        }
    }

    pub(crate) fn shown() {
        let _ = SHOWN.compare_exchange(0, age(), Ordering::AcqRel, Ordering::Acquire);
    }

    pub(crate) fn start() {
        if std::env::var_os("KIT_HANG_MEASURE").is_none() || ON.swap(true, Ordering::AcqRel) {
            return;
        }
        let redraws = true;
        std::thread::spawn(move || {
            let began = age();
            eprintln!("hang-measure began at={began}");
            // When the questions that are open were first put: the drawing thread's, the app's.
            let (mut draw_since, mut app_since) = (None::<u64>, None::<u64>);
            let (mut steady_draw, mut steady_app) = (0, 0);
            let (mut max_draw, mut max_app, mut max_late, mut said_shown) = (0, 0, 0, false);
            let (mut draws, mut apps, mut told, mut drawn_at) = (0u64, 0u64, Instant::now(), Instant::now());
            loop {
                let t = Instant::now();
                let asked = age();
                draw_since.get_or_insert(asked);
                app_since.get_or_insert(asked);
                if let Some(h) = crate::HANDLE.get() {
                    let redraw = redraws && drawn_at.elapsed() >= Duration::from_secs(1);
                    if redraw {
                        drawn_at = Instant::now();
                    }
                    h.update_if(move |_, tx| {
                        if redraw {
                            tx.after_presented(|_: &mut crate::view::Host, p, _| {
                                if p.is_presented() {
                                    FRAMES.fetch_add(1, Ordering::Relaxed);
                                }
                            });
                        }
                        drew();
                        crate::emit(kit_core::protocol::Event::Ping { seq: super::sent_so_far() });
                        redraw
                    });
                }
                std::thread::sleep(Duration::from_millis(100));
                max_late = max_late.max(t.elapsed().as_millis().saturating_sub(100) as u64);
                for (since, at, max, steady, n, name) in [(&mut draw_since, &DREW, &mut max_draw, &mut steady_draw, &mut draws, "draw"), (&mut app_since, &ANSWERED, &mut max_app, &mut steady_app, &mut apps, "app")] {
                    let at = at.load(Ordering::Acquire);
                    if let Some(from) = *since
                        && at >= from
                    {
                        *since = None;
                        *n += 1;
                        if *n == 1 {
                            eprintln!("hang-measure first-{name} at={at}");
                        }
                        // Questions put after the first frame.
                        let shown = SHOWN.load(Ordering::Acquire);
                        if shown != 0 && from > shown {
                            *steady = (*steady).max(at - from);
                        }
                        // The first one is the start, told apart.
                        if *n > 1 && at - from > *max {
                            *max = at - from;
                            eprintln!("hang-measure max-{name} ms={} at={at}", *max);
                        }
                    }
                }
                let shown = SHOWN.load(Ordering::Acquire);
                if shown != 0 && !said_shown {
                    said_shown = true;
                    eprintln!("hang-measure first-frame at={shown}");
                }
                if told.elapsed() >= Duration::from_secs(5) {
                    told = Instant::now();
                    let open = age() - draw_since.unwrap_or_else(age).min(age());
                    let open_app = age() - app_since.unwrap_or_else(age).min(age());
                    eprintln!("hang-measure now at={at} draws={draws} apps={apps} max_draw={max_draw} max_app={max_app} max_late={max_late} steady_draw={steady_draw} steady_app={steady_app} presented={} open_draw={open} open_app={open_app}", FRAMES.load(Ordering::Relaxed), at = age());
                }
            }
        });
    }
}

pub fn limit() -> Duration {
    static MS: std::sync::OnceLock<u64> = std::sync::OnceLock::new();
    Duration::from_millis(*MS.get_or_init(|| std::env::var("KIT_BUSY_MS").ok().and_then(|v| v.parse().ok()).unwrap_or(1000)))
}

/// JavaScript starts running on the interface thread (node-host's interface-thread model).
pub fn js_enter() {
    JS_SINCE.store(now_ms() as u64, Ordering::Release);
    wake();
}

/// JavaScript returned on the interface thread.
pub fn js_leave() {
    JS_SINCE.store(0, Ordering::Release);
    end();
}

impl Log {
    fn begin(&mut self, at: f64, why: &str) {
        if self.since.is_none() {
            self.since = Some(at);
            eprintln!("kit: the app has not answered for {} ms ({why}); the window is busy", (now_ms() - at).round());
        }
    }

    fn end(&mut self) {
        if let Some(at) = self.since.take() {
            let ms = now_ms() - at;
            eprintln!("kit: the app answered after {} ms", ms.round());
            self.stalls.push(json!({"at": at, "ms": ms}));
        }
    }
}

fn begin(at: f64, why: &str) {
    LOG.lock().unwrap().begin(at, why);
}

fn end() {
    LOG.lock().unwrap().end();
}

/// The wait that `wait` holds the start of was read as over the limit, begun at `since`: said in the
/// log and, with `is_drawn`, the window is drawn busy.
///
/// Nothing if that wait has ended since it was read: it is read again under the log's lock, which an
/// answer is taken under too ([`pong`], [`answered`]). Without that, an answer that came between the
/// two found no busy window to end, and the window was drawn busy after it: for good, as nothing was
/// left for the app to answer (T858).
fn too_late(wait: &AtomicU64, since: u64, why: &str, is_drawn: bool) {
    let_answer_in(wait, since);
    let is_new = {
        let mut l = LOG.lock().unwrap();
        if wait.load(Ordering::Acquire) != since {
            return;
        }
        l.begin(since as f64, why);
        is_drawn && set_shown()
    };
    if is_new {
        redraw();
    }
}

/// Whether the app's windows hold no other program's window now: it has not answered for
/// [`LETS_GO_AFTER`], or never will.
pub fn lets_go() -> bool {
    LETS_GO.load(Ordering::Acquire) || gone()
}

/// The app has not answered since `since`, for [`LETS_GO_AFTER`]. Read again under the log's lock, as
/// in [`too_late`].
fn let_go(since: u64) {
    let is_new = {
        let _l = LOG.lock().unwrap();
        WAITING_SINCE.load(Ordering::Acquire) == since && !LETS_GO.swap(true, Ordering::AcqRel)
    };
    if is_new {
        crate::window::holds_or_lets_go();
    }
}

/// The app answered: its windows hold again what they held.
fn hold_again() {
    if LETS_GO.swap(false, Ordering::AcqRel) {
        crate::window::holds_or_lets_go();
    }
}

/// In the behaviour checks' build only: with KIT_TEST_LATE_ANSWER, the app's answer comes just after
/// its wait was read as too long. Waits for it, 10 s at most; a trace line says that it waits
/// (`read-late`), and another that the answer has come (`answered-late`).
fn let_answer_in(_wait: &AtomicU64, _since: u64) {
    #[cfg(feature = "test-hooks")]
    if std::env::var_os("KIT_TEST_LATE_ANSWER").is_some() {
        eprintln!(r#"{{"event":"trace-busy","what":"read-late"}}"#);
        let until = std::time::Instant::now() + Duration::from_secs(10);
        while _wait.load(Ordering::Acquire) == _since {
            if std::time::Instant::now() >= until {
                return;
            }
            std::thread::sleep(Duration::from_millis(1));
        }
        eprintln!(r#"{{"event":"trace-busy","what":"answered-late"}}"#);
    }
}

// ------------------------------------------------------------------ events the app has not reached
//
// Worker model: every event sent to the app is counted. While some are unanswered, the watchdog
// sends a `ping` carrying the count; the app answers `pong` when it reaches it, which, events
// being delivered in order, means it has handled all of them. Events that have waited past the
// limit draw the window busy until the app answers. An app that is idle gets no pings.

/// Events sent to the app (not counting pings, `presented`, `error`, `closed`, `closing`,
/// `commandkey`, `motionreduced`, `displayscale`, `windowshown` and `windowfocus`, which nobody
/// waits on).
static SENT: AtomicU64 = AtomicU64::new(0);
/// The count of the last event an input made (`input_made`), and the app's answer to the last it has
/// answered: what a held input waits for.
static INPUT_SENT: AtomicU64 = AtomicU64::new(0);
static INPUT_ANSWER: Answer = Answer { input: AtomicU64::new(0), batches: AtomicU64::new(0) };
/// The highest count the app has answered.
static ANSWERED: AtomicU64 = AtomicU64::new(0);
/// Since when (wall clock, ms) events have waited for the app, or 0.
static WAITING_SINCE: AtomicU64 = AtomicU64::new(0);
/// The app's JavaScript thread has ended: nothing will answer again.
static GONE: AtomicBool = AtomicBool::new(false);
/// The window has closed (the process is ending): the app's thread ending is expected.
static CLOSING: AtomicBool = AtomicBool::new(false);

/// An event was handed to the app's sink.
pub fn sent(e: &kit_core::protocol::Event) -> bool {
    use kit_core::protocol::Event;
    if matches!(
        e,
        Event::Ping { .. }
            | Event::Presented { .. }
            | Event::Error { .. }
            | Event::Closed
            | Event::Closing { .. }
            | Event::DisplayScale { .. }
            | Event::CommandKey
            | Event::MotionReduced { .. }
            | Event::WindowShown { .. }
            | Event::WindowFocus { .. }
    ) {
        return false;
    }
    let n = expect_answer();
    if input_made(e) {
        INPUT_SENT.store(n, Ordering::Release);
    }
    true
}

/// The app has one more thing to answer, an event or a ping alone: the compositor's (ping.rs), and a
/// close its window refused (closing.rs: were nothing to answer, an app that is stuck would never be
/// found so, and its window would refuse for good). The count it answers.
pub fn expect_answer() -> u64 {
    let n = SENT.fetch_add(1, Ordering::AcqRel) + 1;
    ANSWERED_ALL.store(false, Ordering::Release);
    let _ = WAITING_SINCE.compare_exchange(0, now_ms() as u64, Ordering::AcqRel, Ordering::Acquire);
    // With the app on the interface thread these events arm nothing ([`armed`]).
    if !crate::rows::js_here() {
        wake();
    }
    n
}

/// The count of what the app has been sent to answer.
pub fn sent_so_far() -> u64 {
    SENT.load(Ordering::Acquire)
}

/// The app has handled everything up to `count`. On the interface thread it handles each event as it
/// is sent.
pub fn has_reached(count: u64) -> bool {
    crate::rows::js_here() || ANSWERED.load(Ordering::Acquire) >= count
}

/// The app answered the ping numbered `seq`: it has handled every event sent before it. Those still
/// waiting are timed from now: an app that answers is slow, not stuck.
pub fn pong(seq: u64) {
    #[cfg(feature = "test-hooks")]
    measure::answered();
    #[cfg(target_os = "linux")]
    crate::ping::code_turned();
    let is_news = ANSWERED.fetch_max(seq, Ordering::AcqRel) < seq;
    input_answered(ANSWERED.load(Ordering::Acquire));
    let was_shown = {
        // One step for the watchdog, which decides under the same lock ([`too_late`]).
        let mut l = LOG.lock().unwrap();
        if ANSWERED.load(Ordering::Acquire) >= SENT.load(Ordering::Acquire) {
            WAITING_SINCE.store(0, Ordering::Release);
        } else if is_news {
            WAITING_SINCE.store(now_ms() as u64, Ordering::Release);
        }
        let was = !GONE.load(Ordering::Acquire) && SHOWN.swap(false, Ordering::AcqRel);
        if was {
            l.end();
        }
        was
    };
    hold_again();
    if was_shown {
        redraw();
    } else if held_input() && input_outstanding() == (0, 0) {
        // Input waits in the renderer for this answer: the loop goes on with it. A turn of the
        // loop, not a rebuild: the answer's own batch rebuilds the tree when it is applied, and
        // the renderer feeds the input once that is done. A rebuild here would make every list
        // on screen report its range again, an event that a held input then waited for.
        wake_loop();
    }
    settle_held();
}

/// A JavaScript thread connected (a new worker): it answers from now on.
///
/// Nothing is drawn for it. Where the one before had ended, what the window holds is that one's: the
/// busy layer stays over it until the new one's first batch, which draws the window. Its buttons are
/// as they were told, until it says otherwise (windows.rs, `heed`).
pub fn connected() {
    let was_gone = {
        // One step for the watchdog, as [`pong`]'s.
        let _l = LOG.lock().unwrap();
        ANSWERED.store(SENT.load(Ordering::Acquire), Ordering::Release);
        WAITING_SINCE.store(0, Ordering::Release);
        GONE.swap(false, Ordering::AcqRel)
    };
    if LETS_GO.swap(false, Ordering::AcqRel) || was_gone {
        crate::window::holds_or_lets_go();
    }
    #[cfg(target_os = "linux")]
    crate::ping::code_turned();
}

// ------------------------------------------------------------------ an answer outstanding
//
// The inspect interface's `act` names a node as it is once the app has answered every event sent
// before it (T440): until then the renderer's tree is the one from before the app's answer, and
// a press on a control that answer enables is refused (inspect.rs, `act`).

/// Batches the app has submitted: the number of the last.
static SUBMITTED: AtomicU64 = AtomicU64::new(0);
/// The numbers of those not applied yet. Each by its number, not a count of the applied: a batch is applied
/// once every window it changed has taken it, so a later one for another window may be applied first, and
/// must not stand in for it (T1998).
static UNAPPLIED: Mutex<BTreeSet<u64>> = Mutex::new(BTreeSet::new());
/// The calls with passwords on their way to the fields (password.rs, `Asked`). Not counted as batches: one
/// for the fields of another window takes a turn more, so a batch that the app sent later may be applied first.
static CALLS: AtomicU64 = AtomicU64::new(0);

/// The set, taken from a poisoned lock too: a panic elsewhere must not take every later key with it.
fn unapplied() -> MutexGuard<'static, BTreeSet<u64>> {
    UNAPPLIED.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A batch from the app was handed to the interface thread (on the app's own). Its number, for
/// [`batch_applied`].
pub fn batch_submitted() -> u64 {
    #[cfg(target_os = "linux")]
    crate::ping::code_turned();
    // Numbered and noted in one step: whoever reads the number finds the batch.
    let mut waiting = unapplied();
    let batch = SUBMITTED.fetch_add(1, Ordering::AcqRel) + 1;
    waiting.insert(batch);
    batch
}

/// The interface thread applied the batch numbered `batch`: every window it changed has taken it.
pub fn batch_applied(batch: u64) {
    unapplied().remove(&batch);
    settle_held();
}

/// The app calls a service with passwords (on its own thread).
pub fn call_begins() {
    CALLS.fetch_add(1, Ordering::AcqRel);
}

/// The call has gone out, or never will. Nothing wakes the loop for a key that waits: the call is asked of
/// the renderer, whose loop runs it in a turn, and asks for the held input as that turn ends.
pub fn call_ends() {
    CALLS.fetch_sub(1, Ordering::AcqRel);
    settle_held();
}

/// Of the first `batches` that the app submitted those not applied yet, and its calls.
pub(crate) fn not_applied(batches: u64) -> u64 {
    unapplied().range(..=batches).count() as u64 + CALLS.load(Ordering::Acquire)
}

/// The unit tests that submit batches take turns: what is not applied is the process's.
#[cfg(test)]
pub(crate) static TEST_BATCHES: Mutex<()> = Mutex::new(());

/// Asks the app at once whether it has reached every event sent so far, with a ping as the
/// watchdog's: an act waiting for the answer then waits for the app, not for the watchdog's next
/// ping, which comes at most every 50 ms.
pub fn ask() {
    if GONE.load(Ordering::Acquire) || crate::rows::js_here() {
        return;
    }
    let sent = SENT.load(Ordering::Acquire);
    if sent > ANSWERED.load(Ordering::Acquire) {
        crate::emit(kit_core::protocol::Event::Ping { seq: sent });
    }
}

/// The answer to the last input the app was sent: whether it is still to come (none while the
/// app is gone, or runs on the interface thread, where nothing pings it), then the batches it
/// had sent by that answer that are not applied yet, and its calls (the input hold, and `act` and
/// `idle`).
pub fn input_outstanding() -> (u64, u64) {
    if GONE.load(Ordering::Acquire) || crate::rows::js_here() {
        return (0, 0);
    }
    let answered = ANSWERED.load(Ordering::Acquire);
    if answered < INPUT_SENT.load(Ordering::Acquire) {
        return (1, 0);
    }
    input_answered(answered);
    (0, not_applied(INPUT_ANSWER.batches.load(Ordering::Acquire)))
}

/// The app has answered every event up to `answered`: once that covers the last input, the
/// batches it had sent by then are read. The batches answering an event come before the pong that
/// says it was answered, on the same path; read later (the count of the input set just after a ping
/// took it), the count only grows.
fn input_answered(answered: u64) {
    let input = INPUT_SENT.load(Ordering::Acquire);
    if input <= answered {
        INPUT_ANSWER.is_to(input, &SUBMITTED);
    }
}

/// The last input the app has answered, and the batches it had submitted by then.
struct Answer {
    input: AtomicU64,
    batches: AtomicU64,
}

impl Answer {
    /// The app has answered `input`. Its own thread and the interface's both say so, and may at once: the
    /// batches are there before the input is, so whoever finds it answered finds them too. Each may write
    /// them, as they only grow: read late, it is at most what the app has handed over by now.
    fn is_to(&self, input: u64, submitted: &AtomicU64) {
        if self.input.load(Ordering::Acquire) < input {
            self.batches.fetch_max(submitted.load(Ordering::Acquire), Ordering::AcqRel);
            self.input.fetch_max(input, Ordering::AcqRel);
        }
    }
}

/// The event is one a person's press, key or text directly causes. Anything the renderer sends
/// because something scrolled, loaded, moved or was laid out is a stream (a list's ranges and
/// rows, scrolling, hovering, the pointer's place, a drag's moves, a pinch, a picture's load),
/// which an input never waits for: an app is sent those without pause while a list or a drag
/// moves, and an input waiting for all of them would wait for a lull.
fn input_made(e: &kit_core::protocol::Event) -> bool {
    use kit_core::protocol::Event;
    match e {
        Event::Press { .. }
        | Event::DoublePress { .. }
        | Event::LongPress { .. }
        | Event::Action { .. }
        | Event::Context { .. }
        | Event::Row { .. }
        | Event::Key { .. }
        | Event::KeyDown { .. }
        | Event::Navigate { .. }
        | Event::Input { .. }
        | Event::Password { .. }
        | Event::Submit { .. }
        | Event::Focus { .. }
        | Event::FocusWithin { .. }
        | Event::Adjust { .. }
        | Event::Dismiss { .. } => true,
        Event::Track { phase, .. } | Event::Drag { phase, .. } => *phase != "move",
        _ => false,
    }
}

/// The events the app has not answered (none while it is gone, or runs on the interface thread,
/// where nothing pings it), and the batches it sent that are not applied yet, with its calls.
pub fn outstanding() -> (u64, u64) {
    let events = if GONE.load(Ordering::Acquire) || crate::rows::js_here() {
        0
    } else {
        SENT.load(Ordering::Acquire).saturating_sub(ANSWERED.load(Ordering::Acquire))
    };
    (events, not_applied(SUBMITTED.load(Ordering::Acquire)))
}

// ------------------------------------------------------------------ the input hold
//
// T444 (docs/proposals/held-input.md): the renderer asks, for each discrete input (a button, a
// key, input-method text), whether it must wait; a held input waits with everything after it, in
// order, and is judged once the app has answered the last input sent before it (`input_made`:
// not the streams a list or a drag sends meanwhile) and the tree is rebuilt from that answer.
// Nothing waits while that answer is in. The bound is the busy
// limit: once the window is drawn busy, presses are dropped (the busy layer took them before;
// the renderer never drops a release, which then goes at once), and keys wait for the answer
// (type-ahead through a stall), for at most `TYPE_AHEAD_MS` more.

/// How long keys wait through a stall, past the moment the window was drawn busy.
const TYPE_AHEAD_MS: u64 = 10_000;

/// The hold is on: always, but with `KIT_INPUT_HOLD=0`, a diagnostic to measure without it (not
/// a setting).
pub fn hold_on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var("KIT_INPUT_HOLD").map_or(true, |v| v != "0"))
}

/// Input waits in the renderer's hold.
fn held_input() -> bool {
    hold_on() && rune::input_held()
}

/// Input waits in the renderer's hold (from any thread; the inspect interface's `act`).
pub fn input_waiting() -> bool {
    held_input()
}

/// The highest input's count a ping of the hold's own has asked about.
static ASKED: AtomicU64 = AtomicU64::new(0);

/// The renderer's question: may this input go now?
pub fn hold_verdict(kind: rune::HoldInput) -> rune::InputHold {
    use rune::{HoldInput, InputHold};
    if input_outstanding() == (0, 0) {
        return InputHold::Go;
    }
    if shown() {
        let busy_for = (now_ms() as u64).saturating_sub(SHOWN_AT.load(Ordering::Acquire));
        return match kind {
            HoldInput::Pointer => InputHold::Drop,
            HoldInput::Key if GONE.load(Ordering::Acquire) || busy_for > TYPE_AHEAD_MS => InputHold::Drop,
            HoldInput::Key => InputHold::Wait,
        };
    }
    // Ask the app now whether it has reached the last input, once for it: its answer, not the
    // watchdog's next ping (at most every 50 ms), lets the input go.
    let input = INPUT_SENT.load(Ordering::Acquire);
    if ASKED.fetch_max(input, Ordering::AcqRel) < input {
        ask();
    }
    InputHold::Wait
}

// ------------------------------------------------------------------ input that strict order holds
//
// T444 (docs/proposals/held-input.md): a discrete input that comes while the app has an answer
// outstanding waits for that answer. With `KIT_HOLD_TRACE` set, each event sent to the app is
// followed by a ping, so its answer is known the moment the app has handled it, and each
// discrete input that reaches the window's hook is logged on stderr when the app has answered
// everything sent before it:
//
//     {"event":"hold","kind":"key","at":<arrival, wall ms>,"waited":<ms>,"held":<ms>}
//
// `waited` is from its arrival to the hook, `held` from the hook to that answer (0 when nothing
// was outstanding), `replayed` whether it came out of the renderer's hold (then `waited` is
// mostly the time it was held). Without the hold (`KIT_INPUT_HOLD=0`) strict order would hold
// the input for `held`. Each time the app has answered
// everything sent to it, `{"event":"answered","at":<wall ms>}`: how long the app took to answer
// an input, whether or not the next one came in time to wait for it.

/// The trace is on (`KIT_HOLD_TRACE`).
pub fn hold_trace() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var("KIT_HOLD_TRACE").is_ok_and(|v| !v.is_empty() && v != "0"))
}

/// An input that reached the hook while the app had an answer outstanding.
struct Held {
    kind: &'static str,
    arrived: f64,
    reached: f64,
    replayed: bool,
}

static HELD: Mutex<Vec<Held>> = Mutex::new(Vec::new());
/// Every event sent has been answered since the last `answered` line.
static ANSWERED_ALL: AtomicBool = AtomicBool::new(true);

/// An event the app counts was handed to it: a ping behind it, while the trace is on.
pub fn trail() {
    if hold_trace() && !GONE.load(Ordering::Acquire) && !crate::rows::js_here() {
        crate::emit(kit_core::protocol::Event::Ping { seq: SENT.load(Ordering::Acquire) });
    }
}

/// A discrete input reached the window's hook, `waited_ms` after it arrived.
pub fn input_reached(kind: &'static str, waited_ms: f64) {
    let reached = now_ms();
    let arrived = reached - waited_ms;
    let replayed = rune::input_replayed();
    if outstanding() == (0, 0) {
        log_held(kind, arrived, reached, reached, replayed);
        return;
    }
    HELD.lock().unwrap().push(Held { kind, arrived, reached, replayed });
    // The answer may have come between the two reads.
    settle_held();
}

/// Logs the inputs waiting for the app's answer, once it has answered everything.
fn settle_held() {
    if !hold_trace() || outstanding() != (0, 0) {
        return;
    }
    let done = std::mem::take(&mut *HELD.lock().unwrap());
    let at = now_ms();
    if !ANSWERED_ALL.swap(true, Ordering::AcqRel) {
        eprintln!("{}", json!({"event": "answered", "at": (at * 100.0).round() / 100.0}));
    }
    for h in done {
        log_held(h.kind, h.arrived, h.reached, at, h.replayed);
    }
}

fn log_held(kind: &str, arrived: f64, reached: f64, answered: f64, replayed: bool) {
    let r = |v: f64| (v * 100.0).round() / 100.0;
    eprintln!("{}", json!({"event": "hold", "kind": kind, "at": r(arrived), "waited": r(reached - arrived), "held": r(answered - reached), "replayed": replayed}));
}

/// The app's JavaScript thread has ended (and no new one has connected).
pub fn gone() -> bool {
    GONE.load(Ordering::Acquire)
}

/// The window has closed; the app's thread is expected to end with the process.
pub fn closing() {
    CLOSING.store(true, Ordering::Release);
}

/// The app's JavaScript thread has ended (node-host's cleanup hook on the worker's environment):
/// said in the log, and the window is drawn busy from now on. With no window on screen (a piece of
/// the desktop, an app kept without its window, one whose window still waits for its first content)
/// the process ends instead.
pub fn app_gone(why: &str) {
    if CLOSING.load(Ordering::Acquire) || GONE.swap(true, Ordering::AcqRel) {
        return;
    }
    crate::unfinished::set(None, None);
    let gone = json!({"event": "app-gone", "why": why, "at": now_ms()});
    if crate::first_content::is_unseen() {
        eprintln!("{gone}");
        end_without_app();
    }
    eprintln!("kit: the app's JavaScript thread has stopped ({why}); the window is busy and takes no input");
    eprintln!("{gone}");
    {
        let mut l = LOG.lock().unwrap();
        l.since.get_or_insert(now_ms());
    }
    crate::window::holds_or_lets_go();
    show();
}

/// The app's thread has ended and no window is on screen for a person to see it by and to close: the
/// process ends, so that what started it starts it again (our compositor a piece of the desktop,
/// its unit an app kept without its window). A piece that stayed drew its last frame for ever and
/// answered nothing (T809). With status 1: 0 is an app that asked to end, and 69 asks not to be
/// started again. The line comes last, as the compositor keeps a process's last line. `_exit`, for
/// the reason [`crate::shell::unavailable`] gives.
fn end_without_app() -> ! {
    eprintln!("kit: the app's JavaScript thread has stopped and no window is on screen: the process ends with status 1");
    // SAFETY: `_exit` takes any status and does not return; nothing is torn down under the
    // threads still running.
    unsafe { libc::_exit(1) }
}

/// What took the app's tree down while a window of it was on screen ([`app_failed`]).
static FAILED: OnceLock<String> = OnceLock::new();

/// The app's whole tree was taken down by an error that nothing caught (a built app;
/// packages/react/src/reconciler.ts). Its thread goes on, but it can draw nothing any more. With a
/// window on screen the app is left as it is, and this returns: the person can close it. With none
/// it would be a process that nobody sees, and, as its id's one process, it would take every later
/// launch and show nothing: it ends ([`end_failed`]; T306). `has_drawn`: a frame of the app's has
/// been on screen; before that, a window that was just released shows nothing yet. A piece of the
/// desktop is left as it is too.
pub(crate) fn app_failed(error: &str, has_drawn: bool) {
    if CLOSING.load(Ordering::Acquire) || crate::shell::active() {
        return;
    }
    if !has_drawn || crate::first_content::is_unseen() {
        end_failed(error);
    }
    let _ = FAILED.set(error.to_owned());
}

/// The window of an app kept without one has gone, closed by the person or with the app's tree. With
/// no app left behind it, the process ends.
pub(crate) fn window_gone() {
    if gone() {
        end_without_app();
    }
    if let Some(error) = FAILED.get() {
        end_failed(error);
    }
}

/// With status 1 and one line that says why, so that what started the app hears it and may start it
/// again. The work the app said it had under way goes with it, and the line says so.
fn end_failed(error: &str) -> ! {
    let cut = if crate::unfinished::is_under_way() { ", and the work it had under way was cut short" } else { "" };
    crate::unfinished::set(None, None);
    // The launches still waiting for the app's code (T714).
    #[cfg(target_os = "linux")]
    crate::bus::app_loaded(false);
    let app = crate::first_content::app_id().unwrap_or("the app");
    eprintln!("kit: {app} failed with no window on screen{cut}: the process ends with status 1: {error}");
    // SAFETY: as in `end_without_app`.
    unsafe { libc::_exit(1) }
}

fn show() {
    if set_shown() {
        redraw();
    }
}

/// Whether it was not drawn busy before.
fn set_shown() -> bool {
    let is_new = !SHOWN.swap(true, Ordering::AcqRel);
    if is_new {
        SHOWN_AT.store(now_ms() as u64, Ordering::Release);
    }
    is_new
}

/// After a change of what [`shown`] says: the view is run again, and a frame drawn even when that
/// changes nothing in it (present.rs). What a frame tells the compositor is read as it is handed over
/// (shape.rs): one built before the change and drawn between it and the next may have told the other
/// word, and no later frame would come to mend it.
///
/// The second is a precaution. Only the GPU painter may leave out a frame that looks like the last, and
/// only in a window at rest; no check has made it do so here (T858).
fn redraw() {
    if let Some(h) = crate::HANDLE.get() {
        h.update_each(|_, tx| {
            draw_anyway(tx);
            true
        });
    }
}

/// The same of what the app's own state does not draw ([`answered`], which it is told).
pub fn redraw_others() {
    for d in crate::drawers::others() {
        d.update_if(|_, tx| {
            draw_anyway(tx);
            true
        });
    }
}

fn draw_anyway(tx: &mut rune::Tx) {
    tx.after_presented(|_: &mut crate::view::Host, _, _: &mut rune::Tx| {});
}

/// A turn of the interface thread's loop, the view not run again.
fn wake_loop() {
    if let Some(h) = crate::HANDLE.get() {
        h.update_if(|_, _| false);
    }
}

// ------------------------------------------------------------------ the watchdog's thread
//
// It polls every 20 ms while something is armed, and is parked otherwise. Two states arm it, and
// each is set in one place, which wakes it:
//
// - `JS_SINCE` set: [`js_enter`];
// - events the app has not answered (`SENT` above `ANSWERED`, worker and single models):
//   [`sent`].
//
// Everything else it does follows from those two: pings are sent only while events wait, the
// busy state begins only past the limit of one of them, and a list waiting for rows reports
// itself ([`rows_unanswered`]) from the thread that waits. So while neither is armed there is
// nothing for it to notice, and it parks.

/// The watchdog's thread, once started.
static WATCHER: OnceLock<Thread> = OnceLock::new();
/// The watchdog is parked, or about to park.
static PARKED: AtomicBool = AtomicBool::new(false);
/// How many times it has been woken from parking (the inspect request `busy`).
static WAKES: AtomicU64 = AtomicU64::new(0);

/// After setting an armed state: wakes the watchdog if it is parked.
///
/// No wake is missed. The setter stores its state, then (after a full fence) reads `PARKED`; the
/// watchdog stores `PARKED`, then (after a full fence) reads the states. Of two such sequences
/// with sequentially consistent fences, at least one reads the other's store: either the
/// watchdog sees the state and does not park, or the setter sees `PARKED` and unparks it. An
/// unpark that comes between the watchdog's last look and its `park()` is kept as the thread's
/// token, and `park()` then returns at once. A stall that begins while it is parked is therefore
/// seen at the next 20 ms poll after it begins, as when it never parked; the conformance check
/// `busy.noticed-while-parked` holds that, in both models that arm it.
///
/// The cost on the setter's side is a fence and a load, and a system call only when the watchdog
/// was parked (the first script or event after a quiet period).
fn wake() {
    fence(Ordering::SeqCst);
    // Acquire: having seen `PARKED`, the setter also sees `WATCHER`, set before it.
    if PARKED.load(Ordering::Acquire)
        && let Some(t) = WATCHER.get()
    {
        t.unpark();
    }
}

/// Whether something is armed: a script is running on the interface thread, or events wait for
/// an app whose JavaScript is elsewhere and still running.
fn armed() -> bool {
    JS_SINCE.load(Ordering::Relaxed) != 0
        || (!GONE.load(Ordering::Relaxed) && !crate::rows::js_here() && SENT.load(Ordering::Relaxed) > ANSWERED.load(Ordering::Relaxed))
}

/// How long the watchdog keeps polling after it last saw something armed, before it parks: a run
/// of short scripts (one a frame while something moves) then costs it no wake each.
const LINGER_MS: f64 = 250.0;

/// Starts the watchdog thread (once): it notices a script that has run on the interface thread
/// for longer than the limit, and, in the worker model, events the app has not reached.
pub fn start_watchdog() {
    static STARTED: AtomicBool = AtomicBool::new(false);
    if STARTED.swap(true, Ordering::AcqRel) {
        return;
    }
    let _ = std::thread::Builder::new().name("kit-busy".into()).spawn(|| {
        // Set here, before it can first park, so that a setter that sees `PARKED` finds it.
        let _ = WATCHER.set(std::thread::current());
        let limit = limit().as_secs_f64() * 1000.0;
        let (mut pinged, mut pinged_at, mut last) = (0u64, 0.0f64, now_ms());
        let mut armed_at = last;
        loop {
            if !armed() && now_ms() - armed_at >= LINGER_MS {
                PARKED.store(true, Ordering::Release);
                fence(Ordering::SeqCst);
                while !armed() {
                    std::thread::park();
                }
                PARKED.store(false, Ordering::Relaxed);
                WAKES.fetch_add(1, Ordering::Relaxed);
                // Parked is not held: the time asleep is not the machine's sleep (below).
                last = now_ms();
            }
            std::thread::sleep(Duration::from_millis(20));
            let now = now_ms();
            // This thread itself was held (the machine slept): the app was too, so the wait
            // starts again from now rather than counting the sleep against the app.
            if now - last > limit {
                let _ = WAITING_SINCE.try_update(Ordering::AcqRel, Ordering::Acquire, |s| (s != 0).then_some(now as u64));
            }
            last = now;
            if armed() {
                armed_at = now;
            }
            let since = JS_SINCE.load(Ordering::Acquire);
            if since != 0 && now - since as f64 >= limit {
                too_late(&JS_SINCE, since, "a script is running on the interface thread", false);
            }
            if GONE.load(Ordering::Acquire) || crate::rows::js_here() {
                continue;
            }
            let sent = SENT.load(Ordering::Acquire);
            if sent <= ANSWERED.load(Ordering::Acquire) {
                continue;
            }
            let _ = WAITING_SINCE.compare_exchange(0, now as u64, Ordering::AcqRel, Ordering::Acquire);
            if sent > pinged && now - pinged_at >= 50.0 {
                pinged = sent;
                pinged_at = now;
                crate::emit(kit_core::protocol::Event::Ping { seq: sent });
            }
            let waiting = WAITING_SINCE.load(Ordering::Acquire);
            if waiting != 0 && now - waiting as f64 >= limit {
                too_late(&WAITING_SINCE, waiting, "events are waiting for the app", true);
            }
            if waiting != 0 && now - waiting as f64 >= LETS_GO_AFTER.as_secs_f64() * 1000.0 {
                let_go(waiting);
            }
        }
    });
}

/// Worker model: a list waited for rows past the limit. The window is drawn busy from the next
/// frame until the app's next batch is applied.
///
/// An answer that comes just after the wait was given up is not missed: rows are answered by a batch
/// (docs/lists.md), and this thread, which waited, is the one that applies it.
pub fn rows_unanswered(asked_at: f64) {
    begin(asked_at, "a list is waiting for its rows");
    show();
}

/// A batch from the app was applied: it is answering again. Returns whether the window was
/// drawn busy (it must be drawn again; a frame is asked for, as [`redraw`] does).
pub fn answered(tx: &mut rune::Tx) -> bool {
    // One step for the watchdog, as [`pong`]'s.
    let mut l = LOG.lock().unwrap();
    // Events still waiting are timed from now: the app is running.
    let _ = WAITING_SINCE.try_update(Ordering::AcqRel, Ordering::Acquire, |s| (s != 0).then_some(now_ms() as u64));
    let was = SHOWN.swap(false, Ordering::AcqRel);
    if was {
        l.end();
        draw_anyway(tx);
    }
    drop(l);
    hold_again();
    was
}

/// Whether the window is drawn busy.
pub fn shown() -> bool {
    SHOWN.load(Ordering::Acquire) || GONE.load(Ordering::Acquire)
}

/// The busy layer: the window's content dimmed, the spinner in the middle, every pointer event
/// taken.
pub fn layer() -> rune::El {
    use rune::{Spring, col, el, icon};
    // Dimmed and marked as the compositor marks any window that does not answer, in both
    // appearances: black at 35%, and the library's spinner (spinner.tsx) at 32 points in white.
    // Drawn here: the app's code is not running.
    let dim = rune::Color::srgba_u8(0, 0, 0, 90);
    let part = |path: &str, color: rune::Color| {
        let glyph = Glyph { v: 24, o: path.to_string(), f: None, faint: None };
        icon(crate::icons::drawing(&glyph, 1.9, false), 32.0).color(color).pin(Some(0.0), Some(0.0), None, None)
    };
    col()
        .key("kit-busy")
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .fill(dim)
        .items_center()
        .justify_center()
        .motion(Spring::NONE)
        .on_press(|_: &mut crate::view::Host, _: &mut rune::Tx| {})
        .child(
            el().w(32.0)
                .h(32.0)
                .child(part("M12 3a9 9 0 1 1 0 18a9 9 0 1 1 0 -18", rune::Color::srgba_u8(255, 255, 255, 51)))
                .child(part("M12 3A9 9 0 0 1 20.157 15.804", rune::Color::srgba_u8(255, 255, 255, 255)).looping(crate::paint::turn(0.96))),
        )
}

/// The inspect request `busy`, answered off the interface thread: whether the app is answering,
/// since when it has not, and each period past the limit.
pub fn report() -> Value {
    let l = LOG.lock().unwrap();
    let js = JS_SINCE.load(Ordering::Acquire);
    json!({
        "busy": l.since.is_some(),
        "since": l.since,
        "js_running_ms": (js != 0).then(|| now_ms() - js as f64),
        "shown": shown(),
        "gone": GONE.load(Ordering::Acquire),
        "unanswered_events": SENT.load(Ordering::Acquire).saturating_sub(ANSWERED.load(Ordering::Acquire)),
        "limit_ms": limit().as_millis() as u64,
        "stalls": l.stalls,
        "watcher": {"parked": PARKED.load(Ordering::Relaxed), "wakes": WAKES.load(Ordering::Relaxed)},
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_later_batch_does_not_stand_in_for_one_that_is_not_applied() {
        let _alone = TEST_BATCHES.lock().unwrap_or_else(PoisonError::into_inner);
        let [first, second] = [batch_submitted(), batch_submitted()];
        batch_applied(second);
        assert_eq!(not_applied(first), 1);
        batch_applied(first);
        assert_eq!(not_applied(second), 0);
    }

    /// Two threads, as the app's and the interface's: one answers an input with a batch, and the other looks
    /// as soon as it is answered.
    #[test]
    fn whoever_finds_an_input_answered_finds_its_batches() {
        const ROUNDS: u64 = 200_000;
        let answer = Answer { input: AtomicU64::new(0), batches: AtomicU64::new(0) };
        let [submitted, answered, seen] = [const { AtomicU64::new(0) }; 3];
        let until = |count: &AtomicU64, n: u64| {
            for turn in 1u64.. {
                if count.load(Ordering::Acquire) >= n {
                    return;
                }
                if turn % 1000 == 0 { std::thread::yield_now() } else { std::hint::spin_loop() }
            }
        };
        let missed = std::thread::scope(|threads| {
            threads.spawn(|| {
                for n in 1..=ROUNDS {
                    submitted.store(n, Ordering::Release);
                    answered.store(n, Ordering::Release);
                    answer.is_to(n, &submitted);
                    until(&seen, n);
                }
            });
            let mut missed = 0;
            for n in 1..=ROUNDS {
                until(&answered, n);
                answer.is_to(n, &submitted);
                missed += u64::from(answer.batches.load(Ordering::Acquire) < n);
                seen.store(n, Ordering::Release);
            }
            missed
        });
        assert_eq!(missed, 0, "of {ROUNDS}");
    }
}
