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
//! After a restart, the first launch an app is given is `restore`, when the desktop has windows of
//! its waiting (restore.rs, T426). It is asked before any launch is handed over, and again at each
//! that comes to the running app. A call that nobody pressed for, of the desktop's starting the app
//! again, is that question and no launch (`ask_for_windows`, T1806). Until it is known, and then until the app has answered `restore`
//! and its windows are there ([`BACK_WITHIN`] at most), launches wait here.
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
use std::sync::mpsc::Sender;
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::{Duration, Instant};

use kit_core::NodeId;
use kit_core::apps::PressAsk;
use kit_core::launch::{Launch, WaitingToken};
use kit_core::protocol::{Event, LaunchAnswer};
use kit_core::show_requests::Press;

use crate::host::{Host, Slot};
use crate::restore::{self, Found, Theirs};
use crate::windows;

/// What has not gone to the app yet.
static PENDING: Mutex<Waiting> = Mutex::new(Waiting { held: Vec::new(), gate: Gate::NotAsked, session: None, refused: Vec::new(), has_pressed_start: false });
/// The longest the launches after a `restore` wait for the app to have brought its windows back.
const BACK_WITHIN: Duration = Duration::from_secs(3);

struct Waiting {
    /// The launches, the person's close and the process's `closing`, that came before the app's
    /// thread connected, and the launches that wait for the windows to be back.
    held: Vec<Held>,
    gate: Gate,
    /// The session the desktop is asked about, at each launch that comes to the running app.
    session: Option<String>,
    /// The windows that the app refused at an earlier start, until it is given them again.
    refused: Vec<String>,
    /// This process was started with a token of the person's press.
    has_pressed_start: bool,
}

struct Held {
    event: Event,
    /// It came with a press of the person's.
    is_pressed: bool,
    /// Its token, and that it came to the running app; none: it goes as one from before the connect.
    live: Option<Option<WaitingToken>>,
}

impl Held {
    fn before(event: Event, is_pressed: bool) -> Held {
        Held { event, is_pressed, live: None }
    }

    fn is_launch(&self) -> bool {
        matches!(self.event, Event::Launch { .. })
    }
}

/// Whether launches go to the app.
enum Gate {
    /// Not before the desktop has been asked.
    NotAsked,
    Asking,
    /// Its answer, which came before the app's thread connected.
    Answered(Option<Found>),
    /// The app has `restore`, the question `number`, to answer and to draw.
    /// `answer`: whether it has answered, and then whether it refused. `ids`: what it was told.
    Restoring { number: u64, answer: Option<bool>, ids: Vec<String>, brought: Option<Sender<Theirs>> },
    Open,
}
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
fn waiting() -> MutexGuard<'static, Waiting> {
    PENDING.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A launch for the app, with its activation token: sent now, or held until its thread connects and
/// its windows are back.
pub(crate) fn deliver(launch: Launch, token: Option<String>) {
    // Held while it is sent, so that one cannot pass those still waiting.
    let mut pending = waiting();
    if !crate::connected() {
        crate::trace_window("held", &format!(r#""item":"launch:{}""#, kind(&launch)));
        let is_pressed = token.is_some() || pending.has_pressed_start;
        keep_token(token);
        pending.held.push(Held::before(Event::Launch { launch, ask: None, is_by_press: false }, is_pressed));
        return;
    }
    let token = token.map(|t| WaitingToken::new(t, Instant::now()));
    if matches!(pending.gate, Gate::Open) && pending.session.is_none() {
        return hand_on(launch, token);
    }
    crate::trace_window("held", &format!(r#""item":"launch:{}""#, kind(&launch)));
    pending.held.push(Held { is_pressed: token.is_some(), event: Event::Launch { launch, ask: None, is_by_press: false }, live: Some(token) });
    // A running app is not told of an offer that the person has taken: it is asked.
    if matches!(pending.gate, Gate::Open) {
        ask_again(&mut pending);
    }
}

/// A call to show the app that nobody pressed for, to one that has its launch or needs none: the
/// app is given nothing for it. The desktop is asked again which windows wait, which is what such a
/// call is for. A question that is under way, or to come at the start, is that already.
pub(crate) fn ask_for_windows() {
    let mut pending = waiting();
    crate::trace_window("held", r#""item":"launch:without-press""#);
    if matches!(pending.gate, Gate::Open) {
        ask_again(&mut pending);
    }
}

/// A launch for the running app goes to it now.
fn hand_on(launch: Launch, token: Option<WaitingToken>) {
    let is_by_press = launch == Launch::Activate && token.is_some();
    let ask = if launch == Launch::Activate {
        keep(token);
        bring_forward();
        None
    } else {
        Some(ask(token, false))
    };
    crate::emit(Event::Launch { launch, ask, is_by_press });
}

/// The app is asked which window a launch is answered with: the number of the question.
fn ask(token: Option<WaitingToken>, is_start: bool) -> u64 {
    let number = next_number();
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

fn next_number() -> u64 {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

// ------------------------------------------------------------------ the windows that come back

/// At the app's start, once its loop can be reached: the desktop is asked which windows of
/// `session` wait. None: it has none to tell of, and nothing is asked then or later.
pub(crate) fn ask_the_desktop(session: Option<String>) {
    let mut pending = waiting();
    pending.session = session;
    if pending.session.is_some() {
        pending.refused = crate::window_names::refused().map_or_else(Vec::new, |refused| refused.ids);
        ask_again(&mut pending);
    } else {
        pending.gate = Gate::Open;
        advance(&mut pending);
    }
}

fn ask_again(pending: &mut Waiting) {
    let Some(session) = pending.session.clone() else { return };
    pending.gate = Gate::Asking;
    let is_asked = restore::ask(session, |found| {
        let mut pending = waiting();
        pending.gate = Gate::Answered(found);
        advance(&mut pending);
    });
    if !is_asked {
        pending.gate = Gate::Open;
        advance(pending);
    }
}

/// Answers with one `heldwindows` (kit-core's protocol.rs): the windows that the desktop may still
/// ask the app for, by the session it had as it started. An app without one knows of none that it had.
pub(crate) fn tell_held(req: u64) {
    // What the app refused may be asked for again, so it is not forgotten.
    let tell = move |windows: Option<Vec<String>>| {
        let windows = windows.map(|mut held| {
            held.extend(crate::window_names::refused().into_iter().flat_map(|refused| refused.ids));
            held
        });
        crate::emit(Event::HeldWindows { req, windows })
    };
    let session = waiting().session.clone();
    if !session.is_some_and(|session| restore::ask_held(session, tell)) {
        tell(None);
    }
}

/// Hands the app what it may have now.
fn advance(pending: &mut Waiting) {
    if !crate::connected() {
        return;
    }
    match std::mem::replace(&mut pending.gate, Gate::Open) {
        Gate::Open => release(pending),
        Gate::Answered(found) => match with_refused(found, std::mem::take(&mut pending.refused)) {
            Some(found) => restore_windows(pending, found),
            None => release(pending),
        },
        still => pending.gate = still,
    }
}

/// What the desktop tells of, and behind it the windows that the app refused before (window_names.rs).
fn with_refused(found: Option<Found>, refused: Vec<String>) -> Option<Found> {
    if refused.is_empty() {
        return found;
    }
    let mut all = found.unwrap_or(Found { windows: Vec::new(), brought: None });
    for id in refused {
        if !all.windows.contains(&id) {
            all.windows.push(id);
        }
    }
    Some(all)
}

/// The app is given `restore`, ahead of the launches that wait.
fn restore_windows(pending: &mut Waiting, found: Found) {
    // One that only shows the app, and that nobody pressed for: `restore` stands for it, so that
    // no window asks to come forward.
    pending.held.retain(|h| h.is_pressed || !matches!(h.event, Event::Launch { launch: Launch::Activate, .. }));
    // One that was pressed for brings the window that is there forward now, as ever.
    for held in &mut pending.held {
        if matches!(held.event, Event::Launch { launch: Launch::Activate, .. }) && held.live.as_ref().is_some_and(Option::is_some) {
            keep(held.live.take().flatten());
            bring_forward();
        }
    }
    let number = next_number();
    pending.gate = Gate::Restoring { number, answer: None, ids: found.windows.clone(), brought: found.brought };
    crate::trace_window("restore", &format!(r#""ask":{number},"windows":{}"#, found.windows.len()));
    crate::emit(Event::Launch { launch: Launch::Restore { windows: found.windows }, ask: Some(number), is_by_press: false });
    let _ = std::thread::Builder::new().name("kit-restore-late".into()).spawn(move || {
        std::thread::sleep(BACK_WITHIN);
        let Some(h) = crate::HANDLE.get() else { return };
        h.app.update_if(move |_, _| {
            let mut pending = waiting();
            if matches!(pending.gate, Gate::Restoring { number: n, .. } if n == number) {
                crate::trace_window("restore-late", &format!(r#""ask":{number}"#));
                back(&mut pending);
            }
            false
        });
    });
}

/// The app has answered `restore`, or taken too long: the desktop is told, and what waited goes on.
/// On the drawing thread.
fn back(pending: &mut Waiting) {
    let Gate::Restoring { answer, brought, .. } = std::mem::replace(&mut pending.gate, Gate::Open) else { return };
    if answer == Some(false) {
        crate::window_names::forget_refused();
    }
    if let Some(brought) = brought {
        let _ = brought.send(crate::window_names::connection());
    }
    release(pending);
}

/// The desktop was told a window's name (window_names.rs): the last of an app that has answered
/// `restore` is what it waited for.
pub(crate) fn named() {
    let mut pending = waiting();
    if matches!(pending.gate, Gate::Restoring { answer: Some(_), .. }) && crate::window_names::all_named() {
        back(&mut pending);
    }
}

/// Whether `number` answers `restore`. It is heeded then: no window comes forward for it.
/// `is_refused`: the app cannot bring them, and they are kept for a later start.
fn answered_restore(number_of: u64, is_refused: bool) -> bool {
    let mut pending = waiting();
    match &mut pending.gate {
        Gate::Restoring { number, answer, ids, .. } if *number == number_of => {
            *answer = Some(is_refused);
            if is_refused {
                crate::window_names::refuse(ids);
            }
        }
        _ => return false,
    }
    if crate::window_names::all_named() {
        back(&mut pending);
    }
    true
}

/// What waits goes to the app, in order.
fn release(pending: &mut Waiting) {
    let mut is_before = false;
    for held in std::mem::take(&mut pending.held) {
        match (held.event, held.live) {
            (Event::Launch { launch, .. }, Some(token)) => hand_on(launch, token),
            (mut event, None) => {
                is_before = true;
                if let Event::Launch { launch, ask: number, is_by_press } = &mut event {
                    if *launch == Launch::Activate {
                        *is_by_press = held.is_pressed;
                    } else {
                        *number = Some(ask(None, true));
                    }
                }
                crate::emit(event);
            }
            (event, Some(_)) => crate::emit(event),
        }
    }
    // What `deliver` does for a launch that is not held: a token that still waits came with one
    // that was, and is for the window open now. (A held launch with none asks nothing here: the
    // window it would bring forward is only now getting its first content.)
    if is_before && TOKEN.lock().unwrap().is_some() {
        bring_forward();
    }
}

fn take_asked(is_it: impl Fn(&Asked) -> bool) -> Option<Asked> {
    let mut all = asked();
    let at = all.iter().position(is_it)?;
    Some(all.remove(at))
}

/// The app's answer to a launch (`Request::Launched`), after the batches sent before it.
pub(crate) fn answered(number: u64, answer: LaunchAnswer) {
    if answered_restore(number, matches!(answer, LaunchAnswer::Refused)) {
        return;
    }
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
                    asked_forward(slot);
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
        asked_forward(slot);
        app.activate(token);
    }
}

/// A window is about to open. With no other that a launch may go to, it takes the token of one that
/// waits for its answer: there is none it could be taken from, and the window need not wait for the
/// app's word. A dialog of another program's window never does.
pub(crate) fn opens(slot: Slot) {
    ASKED_FORWARD.lock().unwrap().0 = Some((slot, true));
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

/// The window this process last asked the display server to have in front, until that window itself
/// says that it has the keyboard. Only its own word counts: another's may be older than the request
/// (it had just opened), and says nothing about what is still to be carried out (T3057).
///
/// A request that is refused stays here, as nothing is said of it. The next request for the window
/// that is in front then asks the display server, once: from there on that window is the one here.
static ASKED_FORWARD: Mutex<AskedForward> = Mutex::new(AskedForward(None));

/// A window's slot, and whether it was asked for by being opened only.
struct AskedForward(Option<(Slot, bool)>);

impl AskedForward {
    fn heard_keyboard(&mut self, slot: Slot) {
        self.0.take_if(|(asked, _)| *asked == slot);
    }

    /// A window that has opened behind the others says so once: its opening is answered.
    fn heard_behind(&mut self, slot: Slot) {
        self.0.take_if(|asked| *asked == (slot, true));
    }

    fn forget(&mut self, slot: Slot) {
        self.0.take_if(|(asked, _)| *asked == slot);
    }

    fn is_other_than(&self, slot: Slot) -> bool {
        self.0.is_some_and(|(asked, _)| asked != slot)
    }
}

fn asked_forward(slot: Slot) {
    ASKED_FORWARD.lock().unwrap().0 = Some((slot, false));
}

/// A window is gone: another may be given its slot.
pub(crate) fn forget_asked_forward(slot: Slot) {
    ASKED_FORWARD.lock().unwrap().forget(slot);
}

/// A window heard that it has the keyboard.
pub(crate) fn heard_keyboard(slot: Slot) {
    ASKED_FORWARD.lock().unwrap().heard_keyboard(slot);
}

/// A window heard that it is not the active one.
pub(crate) fn heard_behind(slot: Slot) {
    ASKED_FORWARD.lock().unwrap().heard_behind(slot);
}

/// An open window comes forward by the app's own right. On Linux not one that has the keyboard
/// already, with no other window asked forward since: a press of the person's is not to be spent on
/// that.
///
/// `window_in_use` is no word on whether the window is in front, or has the keyboard now: it is what
/// the window has heard. The renderer queues a window's loss of the keyboard for its next frame, so
/// an order in between found it "in use" behind the window that had just opened, and was dropped for
/// good (T2212). Our compositor's word that a window is no longer the active one is heard at once,
/// but not before it is sent: an app that asks for its windows one after the other, the one in front
/// last, asks for that one while it still has the keyboard as far as anyone knows. So a window that
/// is "in use" is asked for all the same once another was (T3057). macOS gives no such word, has no
/// press to keep, and is always asked.
///
/// On the drawing thread, and in the turn of the request: what is said to one window's own queue
/// (`update_if`, `AppHandle::open`) is carried out in the order the windows were made, not in the
/// order it was said (T3057). The renderer's own window takes its orders in one line with the others'.
fn bring_slot(slot: Slot) {
    let Some(app) = windows::of_slot(slot) else { return };
    let is_in_use = crate::activation::is_in_use(slot);
    crate::trace_window("bring", &format!(r#""slot":{slot},"window_in_use":{is_in_use}"#));
    let is_other_asked = ASKED_FORWARD.lock().unwrap().is_other_than(slot);
    if cfg!(target_os = "macos") || !is_in_use || is_other_asked {
        asked_forward(slot);
        match windows::made_window(slot) {
            Some(window) => {
                crate::trace_window("show-window", "");
                match take_token() {
                    Some(t) => window.activate(t),
                    // Not `open()` alone, by which each window asks for a token of its own and
                    // takes the answers window by window. The app's own requests are answered in
                    // the order made. With nothing to ask with, or off Wayland, it is `open()`
                    // at once: with no serial the renderer's requests are in one line too.
                    None => ask_for(own_press(&window), None, move |token| match token {
                        Some(t) => window.activate(t),
                        None => window.open(),
                    }),
                }
            }
            // Not made yet: it comes on screen after this turn.
            None => show(&app),
        }
    }
}

/// The person's close of a kept app's window (`windowclosed`), or the process's `closing`: sent
/// now, or held, in its place, until the app's thread connects.
pub(crate) fn send_or_hold(event: Event) {
    let mut pending = waiting();
    if !crate::connected() {
        crate::trace_window("held", &format!(r#""item":"{}""#, name(&event)));
        pending.held.push(Held::before(event, false));
        return;
    }
    crate::emit(event);
}

fn kind(launch: &Launch) -> &'static str {
    match launch {
        Launch::Activate => "activate",
        Launch::Restore { .. } => "restore",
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
/// before any launch or close that comes after. The launches stay while the windows are not back
/// (above); a close or a `closing` does not.
pub(crate) fn connected(connect: impl FnOnce()) {
    let mut pending = waiting();
    connect();
    let held: Vec<String> = pending.held.iter().map(|h| name(&h.event)).collect();
    crate::trace_window("connected", &format!(r#""window_open":{},"sent":{:?}"#, windows::is_any_open(), held));
    if matches!(pending.gate, Gate::Open) {
        release(&mut pending);
        // (Also with nothing held: a token kept without a launch.)
        if TOKEN.lock().unwrap().is_some() {
            bring_forward();
        }
        return;
    }
    let (launches, others): (Vec<Held>, Vec<Held>) = std::mem::take(&mut pending.held).into_iter().partition(Held::is_launch);
    pending.held = launches;
    others.into_iter().for_each(|h| crate::emit(h.event));
    advance(&mut pending);
}

/// The launches that the app's thread has not been handed are taken back: the process ends, and their
/// callers are told to send them again (bus.rs, `release`). False once the thread has connected and
/// none waits: the app was handed them, and may have acted on them. A close or a `closing` that
/// waits stays.
#[cfg(target_os = "linux")]
pub(crate) fn take_back() -> bool {
    let mut pending = waiting();
    if crate::connected() && !pending.held.iter().any(Held::is_launch) {
        return false;
    }
    pending.held.retain(|h| !h.is_launch());
    true
}

/// Keeps a launch's activation token for the next window shown; none keeps the earlier one.
pub(crate) fn keep_token(token: Option<String>) {
    keep(token.map(|t| WaitingToken::new(t, Instant::now())));
}

fn keep(token: Option<WaitingToken>) {
    if token.is_some() {
        *TOKEN.lock().unwrap() = token;
    }
}

/// The token this process was started with, kept as a launch's. The launcher takes it from the
/// process's environment once this has read it (launch.mjs), so that no program the app starts,
/// on whichever thread and before its first window or after, is handed it.
pub(crate) fn keep_start_token() {
    let token = kit_core::launch::own_token();
    waiting().has_pressed_start |= token.is_some();
    keep_token(token);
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

/// What a token has in the place of an app's name where the press may open no window: no app can have
/// this name. Our compositor then leaves the keyboard where it is (docs/activation.md there).
const CAN_OPEN_NOTHING: &str = "can-open-nothing";

/// Answers with one `activationtoken` (kit-core's protocol.rs), by [`ask_token`].
pub(crate) fn give_token(req: u64, can_open_nothing: bool) {
    ask_token(can_open_nothing.then_some(CAN_OPEN_NOTHING), move |token| crate::emit(Event::ActivationToken { req, environment: kit_core::launch::token_environment(token.as_deref()) }));
}

/// Asks the compositor for a token for a program the app starts now, for the person's last press or
/// key. `app`: the one that the token is for, which our compositor then shows as opening. On any thread: the press and the request go through the
/// app's handle. `answer` is called on the drawing thread, or as the app ends on whichever drops the
/// request.
pub(crate) fn ask_token(app: Option<&str>, answer: impl FnOnce(Option<String>) + Send + 'static) {
    ask_for(taken(), app, answer);
}

/// As [`ask_token`], for a program that is known later: the press is taken now, and its token asked
/// for with the app's id. A piece of the shell asks now, with `app` as far as it is named: from the
/// token on nobody has the keyboard, until a window takes it. Where it is not `is_sure` that the app
/// comes, it asks later too.
pub(crate) fn press_token(app: Option<&str>, is_sure: bool) -> PressAsk {
    let (tx, rx) = std::sync::mpsc::channel();
    let answer = move |token| _ = tx.send(token);
    let press = taken();
    if crate::shell::active() && is_sure {
        ask_for(press, app, answer);
        return Box::new(move |_| rx);
    }
    Box::new(move |found| {
        ask_for(press, Some(found), answer);
        rx
    })
}

/// The press that a token is asked for: the person's last in this app, whichever of its surfaces had
/// it (a window, a piece of the shell, a menu out of either), with the app's own handle, which outlives
/// them. None off Wayland.
fn taken() -> Option<(rune::AppHandle<Host>, rune::LaunchPress)> {
    let app = &crate::HANDLE.get()?.app;
    Some((app.clone(), app.launch_press()?))
}

/// The press a window is brought forward with: as [`taken`], or, with none left (a Quit closed the
/// window it was in), the serial that the renderer's own `open()` of `window` would ask with.
fn own_press(window: &rune::WindowHandle) -> Option<(rune::AppHandle<Host>, rune::LaunchPress)> {
    #[cfg(target_os = "linux")]
    return taken().or_else(|| {
        use rune_window::platform::wayland::{WindowExtWayland, latest_input_serial};
        let display = window.native_window()?.wayland_display_ptr()?.as_ptr() as usize;
        let last = latest_input_serial(display)?;
        let press = rune::LaunchPress { display, seat: last.seat, serial: last.serial, surface: last.source_surface };
        Some((crate::HANDLE.get()?.app.clone(), press))
    });
    #[cfg(not(target_os = "linux"))]
    {
        let _ = window;
        taken()
    }
}

fn ask_for(press: Option<(rune::AppHandle<Host>, rune::LaunchPress)>, app: Option<&str>, answer: impl FnOnce(Option<String>) + Send + 'static) {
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

    /// The order of words that no check can force on the display server (T3057): `1` has just
    /// opened, `0` is asked for, and `1`'s word of the keyboard arrives after that.
    #[test]
    fn only_the_asked_windows_own_word_ends_a_request() {
        let mut asked = AskedForward(Some((0, false)));
        asked.heard_keyboard(1);
        assert!(asked.is_other_than(1), "`1` is still to be asked, whatever it heard");
        asked.heard_behind(0);
        assert!(asked.is_other_than(1), "older than the request for an open window");
        asked.heard_keyboard(0);
        assert!(!asked.is_other_than(1));
        // One that opened behind the others has its answer.
        let mut opened = AskedForward(Some((2, true)));
        opened.heard_behind(2);
        assert!(!opened.is_other_than(1));
        // One that is gone is asked for no more: its slot may be another window's.
        let mut gone = AskedForward(Some((3, false)));
        gone.forget(3);
        assert!(!gone.is_other_than(1));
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
            pending.held.push(Held::before(Event::Launch { launch: Launch::Activate, ask: None, is_by_press: false }, false));
            pending.held.push(Held::before(Event::WindowClosed { root: None, hold: None, is_quit: false }, false));
            panic!("the launches in hand");
        });
        assert!(panicked.join().is_err() && PENDING.is_poisoned());
        assert!(take_back());
        let left: Vec<String> = waiting().held.drain(..).map(|h| name(&h.event)).collect();
        assert_eq!(left, ["windowclosed"]);
    }
}
