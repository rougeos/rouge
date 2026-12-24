//! Launches on their way to the app (docs/app-structure.md, "Launches"): this start's own, and
//! those the session bus hands on (bus.rs, Linux), accepted there by `kit_core::launch`'s rules.
//!
//! A launch is an event (`launch`). One that comes before the app's thread has connected (the
//! start's own, or a call the bus held while it started the app) waits here, in order, and goes
//! out as the thread connects. So do, in their places among them, the person's close of the
//! window of an app that runs without one (`windowclosed`) and the `closing` of any other
//! (closing.rs): a close before the app has connected (its window closed before it drew into it,
//! T569) is the app's to know, or a kept app's first `<Window>` would count as open with no
//! window there, and any other app would end without its `onClosing`. Each launch brings the window the person
//! used last forward when one is open; with none, the app decides (it renders its `<Window>`).
//!
//! The activation token a launch carries is kept for the window it brings forward or the next one
//! the app opens, and handed to the compositor with it (T511): the token says that the person
//! asked for the window (desktop/compositor/docs/activation.md). The other way, `give_token` asks
//! the compositor for one, for a program the app starts. A token is a secret for a few seconds:
//! it is never written to a log.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::Instant;

use kit_core::launch::{Launch, WaitingToken};
use kit_core::protocol::Event;

use crate::host::{Host, Slot};
use crate::windows;

/// The launches, the person's close and the process's `closing`, that came before the app's
/// thread connected.
static PENDING: Mutex<Vec<Event>> = Mutex::new(Vec::new());
/// The latest launch's activation token, for the next window shown.
static TOKEN: Mutex<Option<WaitingToken>> = Mutex::new(None);

/// Whether the app's first content was seen, for what waits until its frame is on screen.
#[cfg(target_os = "linux")]
static CONTENT_SEEN: AtomicBool = AtomicBool::new(false);

thread_local! {
    /// Whether each window has had its first content traced since it opened (`first_content`).
    static IS_TRACED: crate::windows::PerWindow<std::cell::Cell<bool>> = const { crate::windows::PerWindow::new() };
}

/// With KIT_TRACE_LAUNCH, two lines for each window, from the launcher's start (KIT_LAUNCHED_AT,
/// the process's start as the launcher counts it): `first-commit`, the first batch applied with
/// the window open and content in it (or the window opened on content already applied), and
/// `first-frame`, the frame that put that content on screen. A cold start's figure for the
/// image's test to read on real graphics (T590). Nothing at all when the variable is unset.
pub(crate) fn first_content(slot: Slot, has_content: bool, tx: &mut rune::Tx) {
    if !has_content || !windows::is_open(slot) {
        return;
    }
    // In a sandbox, the files of copies that did not end well are removed after the first frame.
    #[cfg(target_os = "linux")]
    if kit_core::copies::waits_for_a_frame() && !CONTENT_SEEN.swap(true, Ordering::Relaxed) {
        tx.after_presented(|_h: &mut crate::view::Host, _o, _tx: &mut rune::Tx| crate::bus::first_frame());
    }
    if launched_at().is_none() || IS_TRACED.with(|all| all.of(slot)).replace(true) {
        return;
    }
    trace_first("first-commit");
    tx.after_presented(move |_h: &mut crate::view::Host, _o, _tx: &mut rune::Tx| trace_first("first-frame"));
}

/// With KIT_TRACE_LAUNCH, when the launcher started the process (KIT_LAUNCHED_AT, else now).
fn launched_at() -> Option<f64> {
    static ON: OnceLock<Option<f64>> = OnceLock::new();
    *ON.get_or_init(|| {
        std::env::var_os("KIT_TRACE_LAUNCH")
            .map(|_| std::env::var("KIT_LAUNCHED_AT").ok().and_then(|v| v.parse().ok()).unwrap_or_else(crate::now_ms))
    })
}

/// One of a window's first-content lines (`first-commit`, `release`, `first-frame`, and `size-told`
/// at each size told to the app, view_size.rs), with `ms` from the launcher's start and the window's
/// hold (first_content.rs): nothing when unset.
pub(crate) fn trace_first(what: &str) {
    if let Some(launched) = launched_at() {
        eprintln!(r#"{{"event":"trace-launch","what":"{what}","ms":{:.1},"hold":"{}"}}"#, crate::now_ms() - launched, crate::first_content::hold());
    }
}

/// The window opens, or its state goes (a further one's): its first content is traced again.
pub(crate) fn forget_first_content(slot: Slot) {
    IS_TRACED.with(|all| all.forget(slot));
}

/// What waits, taken whatever became of the last thread that held it: the process's closing goes
/// through here on its way to let the app's name go, and must not end on another's panic. Each
/// holder leaves whole events in it.
fn waiting() -> MutexGuard<'static, Vec<Event>> {
    PENDING.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A launch for the app: sent now, or held until its thread connects.
pub(crate) fn deliver(launch: Launch) {
    // Held while it is sent, so that one cannot pass those still waiting.
    let mut pending = waiting();
    if !crate::connected() {
        crate::trace_window("held", &format!(r#""item":"launch:{}""#, kind(&launch)));
        pending.push(Event::Launch(launch));
        return;
    }
    bring_forward();
    crate::emit(Event::Launch(launch));
}

/// The person's close of a kept app's window (`windowclosed`), or the process's `closing`: sent
/// now, or held, in its place, until the app's thread connects.
pub(crate) fn send_or_hold(event: Event) {
    let mut pending = waiting();
    if !crate::connected() {
        crate::trace_window("held", &format!(r#""item":"{}""#, name(&event)));
        pending.push(event);
        return;
    }
    crate::emit(event);
}

fn kind(launch: &Launch) -> &'static str {
    match launch {
        Launch::Activate => "activate",
        Launch::Open { .. } => "open",
        Launch::Link { .. } => "link",
        Launch::Action { .. } => "action",
    }
}

/// An event's name in the window's trace.
fn name(event: &Event) -> String {
    match event {
        Event::Launch(l) => format!("launch:{}", kind(l)),
        Event::WindowClosed { .. } => "windowclosed".into(),
        Event::Closing { .. } => "closing".into(),
        _ => "other".into(),
    }
}

/// The app's thread connects (`connect` sets where events go): what waited goes out, in order,
/// before any launch or close that comes after.
pub(crate) fn connected(connect: impl FnOnce()) {
    let mut pending = waiting();
    connect();
    let held: Vec<String> = pending.iter().map(name).collect();
    crate::trace_window("connected", &format!(r#""window_open":{},"sent":{:?}"#, windows::is_any_open(), held));
    for event in pending.drain(..) {
        crate::emit(event);
    }
    // What `deliver` does for a launch that is not held: a token that still waits came with one
    // that was, and is for the window open now. (A held launch with none asks nothing here: the
    // window it would bring forward is only now getting its first content.)
    if TOKEN.lock().unwrap().is_some() {
        bring_forward();
    }
}

/// The launches that wait for the app's thread to connect are taken back: the process ends, and their
/// callers are told to send them again (bus.rs, `release`). False once the thread has connected: the
/// app was handed them, and may have acted on them. A close or a `closing` that waits stays.
#[cfg(target_os = "linux")]
pub(crate) fn take_back() -> bool {
    let mut pending = waiting();
    if crate::connected() {
        return false;
    }
    pending.retain(|event| !matches!(event, Event::Launch(_)));
    true
}

/// Keeps a launch's activation token for the next window shown; none keeps the earlier one.
pub(crate) fn keep_token(token: Option<String>) {
    if let Some(t) = token {
        *TOKEN.lock().unwrap() = Some(WaitingToken::new(t, Instant::now()));
    }
}

/// The token this process was started with, kept as a launch's. The launcher takes it from the
/// process's environment once this has read it (launch.mjs), so that no program the app starts,
/// on whichever thread and before its first window or after, is handed it.
pub(crate) fn keep_start_token() {
    let token = std::env::var("XDG_ACTIVATION_TOKEN").ok();
    keep_token(token.as_deref().and_then(kit_core::launch::token).map(str::to_string));
}

/// The token that waits for the next window shown, once, if it has not waited too long.
fn take_token() -> Option<String> {
    TOKEN.lock().unwrap().take()?.take(Instant::now())
}

/// The window open from the start is made with the token that waits (the start's own, or that of
/// the call the bus started the app for): asked before the drawing loop runs, the renderer takes
/// it as it makes the window.
pub(crate) fn start_window(app: &rune::AppHandle<Host>) {
    #[cfg(target_os = "linux")]
    crate::command_token::forget();
    if windows::is_any_open() {
        made(app);
    }
}

/// A window is about to be made: with the token that waits, if one does.
pub(crate) fn made(app: &rune::AppHandle<Host>) {
    if let Some(t) = take_token() {
        app.activate(t);
    }
}

/// Shows a window of the app's, or brings it forward, with the latest launch's token when one waits
/// (taken: it is good once). Without one the renderer asks the compositor for its own, which is
/// good only if the person's last press was in this app.
pub(crate) fn show(app: &rune::AppHandle<Host>) {
    match take_token() {
        Some(t) => app.activate(t),
        None => app.open(),
    }
}

/// Answers with one `activationtoken` (kit-core's protocol.rs), by [`ask_token`].
pub(crate) fn give_token(req: u64) {
    ask_token(move |token| crate::emit(Event::ActivationToken { req, token }));
}

/// Asks the compositor for a token for a program the app starts now. From the shell surface the
/// person last used, whose last press or key the renderer names; none anywhere else for now: the
/// renderer has no such call for an ordinary window. The behaviour checks' build has it from
/// `KIT_TEST_PRESS_TOKEN`, where there is no compositor. On the JavaScript thread.
pub(crate) fn ask_token(answer: impl FnOnce(Option<String>) + Send + 'static) {
    let answer = move |token: Option<String>| answer(token.as_deref().and_then(kit_core::launch::token).map(str::to_string));
    #[cfg(feature = "test-hooks")]
    if let Ok(token) = std::env::var("KIT_TEST_PRESS_TOKEN") {
        return answer(Some(token));
    }
    let Some(h) = crate::HANDLE.get().filter(|_| crate::shell::active()) else { return answer(None) };
    h.app.update_if(move |h, _tx| {
        match crate::shell::last_used(h) {
            Some(o) => o.activation_token(answer),
            None => answer(None),
        }
        false
    });
}

/// The window the person used last comes forward, when one is open that is no dialog of another
/// program's window (the renderer's request collapses with others).
fn bring_forward() {
    if let Some(app) = windows::for_a_launch() {
        show(&app);
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;

    /// The closing takes them back before it lets the app's name go: it must not end on that.
    #[test]
    fn launches_are_taken_back_after_a_panic_with_them_in_hand() {
        let panicked = std::thread::spawn(|| {
            let mut pending = waiting();
            pending.push(Event::Launch(Launch::Activate));
            pending.push(Event::WindowClosed { root: None, hold: None });
            panic!("the launches in hand");
        });
        assert!(panicked.join().is_err() && PENDING.is_poisoned());
        assert!(take_back());
        let left: Vec<String> = waiting().drain(..).map(|e| name(&e)).collect();
        assert_eq!(left, ["windowclosed"]);
    }
}
