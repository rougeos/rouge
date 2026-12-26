//! Launches on their way to the app (docs/app-structure.md, "Launches"): this start's own, and
//! those the session bus hands on (bus.rs, Linux), accepted there by `kit_core::launch`'s rules.
//!
//! A launch is an event (`launch`). One that comes before the app's thread has connected (the
//! start's own, or a call the bus held while it started the app) waits here, in order, and goes
//! out as the thread connects. So do, in their places among them, the person's close of the
//! window of an app that runs without one (`windowclosed`) and the `closing` of any other
//! (closing.rs): a close before the app has connected (its window closed before it drew into it,
//! T569) is the app's to know, or a kept app's first `<Window>` would count as open with no
//! window there, and any other app would end without its `onClosing`.
//!
//! One that only shows the app brings the window the person used last forward at once; with none open,
//! the app decides (it renders its `<Window>`). Any other waits for the app's answer, which names the
//! window (`Asked`, T820), half a second at most.
//!
//! The activation token a launch carries is kept for the window it brings forward or the next one
//! the app opens, and handed to the compositor with it (T511): the token says that the person
//! asked for the window (desktop/compositor/docs/activation.md). The other way, `give_token` asks
//! the compositor for one, for a program the app starts. A token is a secret for a few seconds:
//! it is never written to a log.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::{Duration, Instant};

use kit_core::NodeId;
use kit_core::apps::PressAsk;
use kit_core::launch::{Launch, WaitingToken};
use kit_core::protocol::{Event, LaunchAnswer};
use kit_core::show_requests::Press;

use crate::host::{Host, Slot};
use crate::windows;

/// The launches, the person's close and the process's `closing`, that came before the app's
/// thread connected.
static PENDING: Mutex<Vec<Event>> = Mutex::new(Vec::new());
/// The latest launch's activation token, for the next window shown.
static TOKEN: Mutex<Option<WaitingToken>> = Mutex::new(None);
/// The launches that the app has been given and not answered, in order.
static ASKED: Mutex<Vec<Asked>> = Mutex::new(Vec::new());
/// How long one waits for its answer. Then the window used last comes forward, so that a launch into
/// a busy app never looks lost.
const ANSWERED_WITHIN: Duration = Duration::from_millis(500);

/// A launch that waits for the app to say which window it is answered with. Its token is spent on
/// that one alone, so a window that the app opens meanwhile for something else does not take it.
struct Asked {
    number: u64,
    token: Option<WaitingToken>,
    /// The window that took the token as it opened, when no other was open to be looked at meanwhile.
    went_to: Option<Slot>,
    /// The `id` the app has answered with, of a window that is not there yet.
    named: Option<String>,
    /// It came with the app's start, whose windows are opening: only another than the one in front of
    /// them is brought forward.
    is_start: bool,
}

/// What becomes of a launch once it is answered, or its time is over.
#[derive(Debug, PartialEq, Eq)]
enum Forward {
    /// Nothing is to do: the window has the token already, or is in front as the app starts.
    Stays,
    This(Slot),
    /// No window is open: the next one that the app opens has the token.
    Next,
}

impl Asked {
    /// `named`: the window the app has named. `last`: the one used last.
    fn forward(&self, named: Option<Slot>, last: Option<Slot>) -> Forward {
        let Some(slot) = named.or(self.went_to).or(last) else { return Forward::Next };
        let is_there = self.went_to == Some(slot) || (self.is_start && last == Some(slot));
        if is_there { Forward::Stays } else { Forward::This(slot) }
    }
}

fn asked() -> MutexGuard<'static, Vec<Asked>> {
    ASKED.lock().unwrap_or_else(PoisonError::into_inner)
}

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

/// A launch for the app, with its activation token: sent now, or held until its thread connects.
pub(crate) fn deliver(launch: Launch, token: Option<String>) {
    // Held while it is sent, so that one cannot pass those still waiting.
    let mut pending = waiting();
    if !crate::connected() {
        crate::trace_window("held", &format!(r#""item":"launch:{}""#, kind(&launch)));
        keep_token(token);
        pending.push(Event::Launch { launch, ask: None });
        return;
    }
    let ask = if launch == Launch::Activate {
        keep_token(token);
        bring_forward();
        None
    } else {
        Some(ask(token, false))
    };
    crate::emit(Event::Launch { launch, ask });
}

/// The app is asked which window a launch is answered with: the number of the question.
fn ask(token: Option<String>, is_start: bool) -> u64 {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    let number = NEXT.fetch_add(1, Ordering::Relaxed);
    let token = token.map(|t| WaitingToken::new(t, Instant::now()));
    asked().push(Asked { number, token, went_to: None, named: None, is_start });
    let _ = std::thread::Builder::new().name("kit-launch-asked".into()).spawn(move || {
        std::thread::sleep(ANSWERED_WITHIN);
        let Some(h) = crate::HANDLE.get() else { return };
        h.app.update_if(move |_, _| {
            if let Some(late) = take_asked(|a| a.number == number) {
                crate::trace_window("launch-late", &format!(r#""ask":{number}"#));
                forward(late, None);
            }
            false
        });
    });
    number
}

fn take_asked(is_it: impl Fn(&Asked) -> bool) -> Option<Asked> {
    let mut all = asked();
    let at = all.iter().position(is_it)?;
    Some(all.remove(at))
}

/// The app's answer to a launch (`Request::Launched`), after the batches sent before it.
pub(crate) fn answered(number: u64, answer: LaunchAnswer) {
    let slot = match &answer {
        LaunchAnswer::Root(root) => windows::slot_with(*root),
        LaunchAnswer::Named(id) => windows::named().into_iter().find(|(_, name)| name.as_ref() == Some(id)).map(|(slot, _)| slot),
        LaunchAnswer::Any | LaunchAnswer::Refused => None,
    };
    crate::trace_window("launch-answered", &format!(r#""ask":{number},"window":{}"#, slot.map_or("null".into(), |s| s.to_string())));
    let Some(mut asked_for) = take_asked(|a| a.number == number) else {
        // Its time was over, and its press spent: the window named comes forward by the app's own right.
        return slot.into_iter().for_each(bring_slot);
    };
    match answer {
        LaunchAnswer::Refused => {}
        LaunchAnswer::Named(id) if slot.is_none() => {
            asked_for.named = Some(id);
            asked().push(asked_for);
        }
        _ => forward(asked_for, slot),
    }
}

fn forward(asked: Asked, named: Option<Slot>) {
    match asked.forward(named, windows::for_a_launch().map(|(slot, _)| slot)) {
        Forward::Stays => {}
        Forward::Next => {
            if let Some(token) = asked.token {
                *TOKEN.lock().unwrap() = Some(token);
            }
        }
        Forward::This(slot) => match asked.token.and_then(|t| t.take(Instant::now())) {
            Some(token) => {
                if let Some(app) = windows::of_slot(slot) {
                    app.activate(token);
                }
            }
            None => bring_slot(slot),
        },
    }
}

/// A window that is to come forward for a request to show an item, and is not open: its name (None:
/// the next that opens), and the request's press. Apart from the launches above: no other window is
/// given it. It needs no end of its own: its press gives nothing once the request is over.
static COMING: Mutex<Option<(Option<String>, Press)>> = Mutex::new(None);

/// The app's code has a window come forward, for a request it is answering: the one called `named`,
/// at once or as it opens, or with no name the one used last, or else the next that opens.
pub(crate) fn come_forward(named: Option<String>, press: Press) {
    let open = match &named {
        Some(name) => windows::named().into_iter().find(|(_, called)| called.as_ref() == Some(name)).map(|(slot, _)| slot),
        None => windows::for_a_launch().map(|(slot, _)| slot),
    };
    match open {
        Some(slot) => raise(slot, press),
        None => *COMING.lock().unwrap() = Some((named, press)),
    }
}

/// A window comes forward for a request only with that request's own token, while it lives: with
/// none, nothing is done, by no other token and not by the app's own right.
fn raise(slot: Slot, press: Press) {
    let token = press();
    crate::trace_window("come-forward", &format!(r#""press":{}"#, token.is_some()));
    if let (Some(token), Some(app)) = (token, windows::of_slot(slot)) {
        app.activate(token);
    }
}

/// A window is about to open. With no other that a launch may go to, it takes the token of one that
/// waits for its answer: there is none it could be taken from, and the window need not wait for the
/// app's word. A dialog of another program's window never does.
pub(crate) fn opens(slot: Slot) {
    if !windows::is_alone_for_a_launch(slot) || TOKEN.lock().unwrap().is_some() {
        return;
    }
    if let Some(a) = asked().iter_mut().find(|a| a.token.is_some()) {
        *TOKEN.lock().unwrap() = a.token.take();
        a.went_to = Some(slot);
    }
}

/// A window has opened: the one that a launch was answered with, if the app has named it already.
pub(crate) fn opened(slot: Slot) {
    while let Some(a) = take_asked(|a| a.named.as_deref().is_some_and(|id| windows::is_called(slot, id))) {
        forward(a, Some(slot));
    }
    let coming = COMING.lock().unwrap().take_if(|(named, _)| named.as_deref().is_none_or(|id| windows::is_called(slot, id)));
    if let Some((_, press)) = coming {
        raise(slot, press);
    }
}

/// The window with the node `root` comes forward (`Request::BringForward`).
pub(crate) fn bring(root: NodeId) {
    windows::slot_with(root).into_iter().for_each(bring_slot);
}

/// An open window comes forward by the app's own right, unless it has the keyboard already: a press
/// of the person's is not to be spent on that.
fn bring_slot(slot: Slot) {
    if let Some(app) = windows::of_slot(slot) {
        let again = app.clone();
        app.update_if(move |h: &mut Host, _| {
            if !h.window_in_use {
                show(&again);
            }
            false
        });
    }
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
        Event::Launch { launch, .. } => format!("launch:{}", kind(launch)),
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
    for mut event in pending.drain(..) {
        if let Event::Launch { launch, ask: number } = &mut event
            && *launch != Launch::Activate
        {
            *number = Some(ask(None, true));
        }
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
    pending.retain(|event| !matches!(event, Event::Launch { .. }));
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
    keep_token(kit_core::launch::own_token());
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
    crate::trace_window("show-window", "");
    match take_token() {
        Some(t) => app.activate(t),
        None => app.open(),
    }
}

/// Answers with one `activationtoken` (kit-core's protocol.rs), by [`ask_token`].
pub(crate) fn give_token(req: u64) {
    ask_token(None, move |token| crate::emit(Event::ActivationToken { req, environment: kit_core::launch::token_environment(token.as_deref()) }));
}

/// Asks the compositor for a token for a program the app starts now, for the person's last press or
/// key. From a piece of the shell, on the surface the person last used; else for an ordinary window.
/// `app`: the one that the token is for, which our compositor then shows as opening. On the
/// JavaScript thread.
pub(crate) fn ask_token(app: Option<&str>, answer: impl FnOnce(Option<String>) + Send + 'static) {
    if crate::shell::active() {
        ask_shell(app, answer);
    } else {
        ask_window(taken(), app, answer);
    }
}

/// As [`ask_token`], for a program that is known later: a window's press is taken now, and its token
/// asked for with the app's id. A piece of the shell asks now, with `app` as far as it is named.
pub(crate) fn press_token(app: Option<&str>) -> PressAsk {
    let (tx, rx) = std::sync::mpsc::channel();
    let answer = move |token| _ = tx.send(token);
    if crate::shell::active() {
        ask_shell(app, answer);
        return Box::new(move |_| rx);
    }
    let press = taken();
    Box::new(move |found| {
        ask_window(press, Some(found), answer);
        rx
    })
}

/// The press that an ordinary window's token is asked for: the person's last in this app, with the
/// app's own handle, which outlives its windows. None off Wayland.
fn taken() -> Option<(rune::AppHandle<Host>, rune::LaunchPress)> {
    let app = &crate::HANDLE.get()?.app;
    Some((app.clone(), app.launch_press()?))
}

fn ask_window(press: Option<(rune::AppHandle<Host>, rune::LaunchPress)>, app: Option<&str>, answer: impl FnOnce(Option<String>) + Send + 'static) {
    let answer = checked(answer);
    let app = sendable(app);
    if let Some(token) = test_token(app) {
        return answer(Some(token));
    }
    match press {
        Some((handle, press)) => handle.activation_token(press, app, answer),
        None => answer(None),
    }
}

fn ask_shell(app: Option<&str>, answer: impl FnOnce(Option<String>) + Send + 'static) {
    let answer = checked(answer);
    let app = sendable(app);
    if let Some(token) = test_token(app) {
        return answer(Some(token));
    }
    let app = app.map(str::to_string);
    let Some(h) = crate::HANDLE.get() else { return answer(None) };
    h.app.update_if(move |h, _tx| {
        match (crate::shell::last_used(h), app) {
            (Some(o), Some(app)) => o.activation_token_for(app, answer),
            (Some(o), None) => o.activation_token(answer),
            (None, _) => answer(None),
        }
        false
    });
}

/// `answer`, given only what may be a token.
fn checked(answer: impl FnOnce(Option<String>) + Send + 'static) -> impl FnOnce(Option<String>) + Send + 'static {
    move |token: Option<String>| answer(token.as_deref().and_then(kit_core::launch::token).map(str::to_string))
}

/// Longer than a name on the bus can be it is no app's, and may be more than a request can carry.
fn sendable(app: Option<&str>) -> Option<&str> {
    app.filter(|id| id.len() <= 255)
}

/// The behaviour checks' build has a token from `KIT_TEST_PRESS_TOKEN`, where there is no
/// compositor, with the app's id for its `{app}`.
fn test_token(_app: Option<&str>) -> Option<String> {
    #[cfg(feature = "test-hooks")]
    if let Ok(token) = std::env::var("KIT_TEST_PRESS_TOKEN") {
        return Some(token.replace("{app}", _app.unwrap_or("nobody")));
    }
    None
}

/// The window the person used last comes forward, when one is open that is no dialog of another
/// program's window (the renderer's request collapses with others).
fn bring_forward() {
    if let Some((_, app)) = windows::for_a_launch() {
        show(&app);
    }
}

#[cfg(test)]
mod answers {
    use super::*;

    #[test]
    fn a_launch_brings_forward_the_window_it_is_answered_with() {
        let asked = |went_to, is_start| Asked { number: 1, token: None, went_to, named: None, is_start };
        // The one named, or else the one used last, or else the next that opens.
        assert_eq!(asked(None, false).forward(Some(2), Some(0)), Forward::This(2));
        assert_eq!(asked(None, false).forward(None, Some(0)), Forward::This(0));
        assert_eq!(asked(None, false).forward(None, None), Forward::Next);
        // Its token went with a window as that opened: only another is brought forward still.
        assert_eq!(asked(Some(2), false).forward(Some(2), Some(2)), Forward::Stays);
        assert_eq!(asked(Some(2), false).forward(None, Some(0)), Forward::Stays);
        assert_eq!(asked(Some(2), false).forward(Some(1), Some(2)), Forward::This(1));
        // The app starts with it: the window in front stays, another named comes over it.
        assert_eq!(asked(None, true).forward(None, Some(1)), Forward::Stays);
        assert_eq!(asked(None, true).forward(Some(1), Some(1)), Forward::Stays);
        assert_eq!(asked(None, true).forward(Some(0), Some(1)), Forward::This(0));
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
            pending.push(Event::Launch { launch: Launch::Activate, ask: None });
            pending.push(Event::WindowClosed { root: None, hold: None });
            panic!("the launches in hand");
        });
        assert!(panicked.join().is_err() && PENDING.is_poisoned());
        assert!(take_back());
        let left: Vec<String> = waiting().drain(..).map(|e| name(&e)).collect();
        assert_eq!(left, ["windowclosed"]);
    }
}
