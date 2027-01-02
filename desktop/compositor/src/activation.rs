//! Activation tokens (xdg-activation-v1; T511, D225 point 4): who may bring a
//! window forward with the keyboard. The rule and its reasons are in
//! docs/activation.md.
//!
//! **A token stands for the person's last press, and is good while that press
//! is still the last one**, once, for at most `PRESS_LIFE`; for the first
//! window of an app that the person started from the desktop, `START_LIFE`.
//!
//! - `Presses` is the whole rule, with no Wayland in it: the last press (its
//!   number, the client it went to, the serials that name it, its time,
//!   whether it was used), what a request for a token gets, and whether a
//!   token opens anything when it is used.
//! - A request that names no press of its client's gets a token all the same,
//!   which opens nothing. It is remembered for a while, because the library
//!   says nothing of a token it does not know, and a window activated with
//!   one asks for attention (`WinData::attention`).
//! - **A token's text is never written to a log.** The library's type prints
//!   it with `{:?}`: neither it nor its data is ever formatted here.

use std::{
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

use smithay::{
    desktop::Window,
    input::{
        Seat,
        keyboard::{ModifiersState, keysyms},
    },
    reexports::{
        calloop::{LoopHandle, ping::make_ping},
        wayland_server::{Resource, backend::ClientId, protocol::wl_surface::WlSurface},
    },
    utils::IsAlive,
    wayland::xdg_activation::{XdgActivationHandler, XdgActivationState, XdgActivationToken, XdgActivationTokenData},
};

use crate::{
    clients::Key,
    desktops::DesktopId,
    dialogs::parents,
    feed::Owner,
    launched::{Answer, Asked, Judge, Process, WAITING},
    screens::ScreenId,
    state::{ClientState, Comp, WinData, client_id, win_id},
};

/// How long a press counts. Longer than a slow start, because the next press
/// ends a token anyway: this bounds only a wait in which the person touches
/// nothing. To be tuned.
pub const PRESS_LIFE: Duration = Duration::from_secs(10);
/// How long it counts for the windows of an app that the person started with
/// it from the desktop: a first start makes its caches and may update itself,
/// which takes longer than `PRESS_LIFE`. The next press ends this too.
pub const START_LIFE: Duration = Duration::from_secs(60);
/// The tokens remembered for each maker (`clients::Key`: a process with all
/// its connections, or an app with all its processes and sandboxes).
const TOKENS_A_MAKER: usize = 16;
/// The tokens remembered in all, never more: past it, one that opens nothing
/// is not kept, and one that opens something takes the place of the least
/// worth, of the oldest when all open something: the programs started for one
/// press are many makers. Of those not judged yet the first stay, and one more
/// is not kept: few makers have such at a time (`launched::WAITING`), and only
/// until they are judged.
const TOKENS: usize = 1024;
/// How long a token is remembered, for the attention it may still ask.
const TOKEN_KEPT: Duration = Duration::from_secs(60);
/// What a piece of the shell names in an app's place for a press that may open no window, as one on a
/// row of an app's own menu. It is no app's id.
const CAN_OPEN_NOTHING: &str = "can-open-nothing";
/// The serials kept of one press: its own, its release's, and those of the
/// modifiers and releases that followed it to the same client.
const SERIALS: usize = 16;

/// The clients whose presses are kept for what they paste, at most. As one
/// gets the keyboard the others are forgotten, so there are more than one only
/// while they are pressed and do not get it.
const PRESSED: usize = 16;

/// Two plain keys this close are typing: no program that starts then was
/// asked for (`Presses::launching`).
const TYPING: Duration = Duration::from_secs(1);

/// What a press is, as far as typing goes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Stroke {
    /// It asks for something: Return, Escape (to go away), a key with Ctrl, Alt
    /// or Super, a button.
    Command,
    Tab,
    /// Right after a Tab it asks for something too: it presses the control
    /// that the person went to. So does each further one.
    Space,
    /// Any other key.
    Plain,
}

impl Stroke {
    /// A press of the key that gives `sym`, with the modifiers that are `held`.
    pub fn of(sym: u32, held: &ModifiersState) -> Self {
        match sym {
            _ if held.ctrl || held.alt || held.logo => Stroke::Command,
            keysyms::KEY_Return | keysyms::KEY_KP_Enter | keysyms::KEY_Escape => Stroke::Command,
            // (With Shift, it goes back.)
            keysyms::KEY_Tab | keysyms::KEY_ISO_Left_Tab => Stroke::Tab,
            keysyms::KEY_space => Stroke::Space,
            _ => Stroke::Plain,
        }
    }
}

/// Why a token opens nothing. For the log and the tests, never told a client.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// A new window that came with no token, and that nobody asked for.
    NoToken,
    /// The request named no input event.
    NoSerial,
    /// The serial is not of the last press, or not of one sent to this client.
    NotItsPress,
    /// The client does not answer.
    NotAnswering,
    /// The token was made for no press.
    Powerless,
    /// The person pressed something else since.
    PressedSince,
    /// The press already brought a window forward.
    Used,
    /// The press is older than `PRESS_LIFE` (`START_LIFE`).
    Old,
    /// The press was a key that types.
    Typed,
    /// The window is on a desktop out of sight (desktops.rs).
    OutOfSight,
}

/// The last press: a key (not a modifier alone) or a button going down.
#[derive(Debug)]
struct Press<C> {
    number: u64,
    /// The client it was sent to; none for one the compositor kept (a
    /// window's frame, the desktop, the way out, a VT switch).
    to: Option<C>,
    /// The serials that name it: its own first.
    serials: Vec<u32>,
    at: Instant,
    /// The same moment as `at`, in the kernel's steps (`launched::step_now`):
    /// taken with it, as one worked out later from another reading of the
    /// clock is late by whatever held the loop up in between.
    step: u64,
    used: bool,
    /// One plain key after another: the person is typing.
    typed: bool,
    /// It was made in the shell and counts as one in `to` (`hand`), which has no serial of it.
    is_handed: bool,
    /// A service was told of it, for an app (`ask`).
    is_asked: bool,
}

/// What the person last pressed in one client: whether it is given what is
/// copied (pasted.rs).
#[derive(Debug)]
struct Pressed<C> {
    client: C,
    /// When a key or a button of it last went down or came up.
    at: Instant,
    /// Those that are still down, by the kernel's numbers: no button has a
    /// key's.
    down: Vec<u32>,
    /// Its answers (`answer`), and since when they are counted.
    answers: u32,
    counted: Instant,
}

/// The person's presses: as far as the tokens go the last one only, and the
/// last in each client for what it pastes.
#[derive(Debug)]
pub struct Presses<C> {
    last: Option<Press<C>>,
    pressed: Vec<Pressed<C>>,
    count: u64,
    /// When the last press was a plain key: its time, never which.
    plain: Option<Instant>,
    /// Nothing but spaces was pressed since a Tab.
    is_on_control: bool,
    closed: Option<Closed<C>>,
    /// The press that started an app from the desktop.
    start: Option<Start>,
    /// How many asked for something: all but what is typed.
    commands: u64,
}

/// An app that a press started from the desktop.
#[derive(Debug)]
struct Start {
    press: u64,
    app: String,
    /// A window of its has been given the keyboard for it.
    has_come: bool,
    /// A link made it: the app is that of Flatpak's sandbox, and a unit's name says nothing.
    is_sandboxed: bool,
}

/// A window that had the keyboard went: its app may open its next one in
/// front (a splash screen, then the app's window).
#[derive(Debug)]
struct Closed<C> {
    client: C,
    at: Instant,
    /// The last press then.
    press: Option<u64>,
    used: bool,
}

impl<C> Default for Presses<C> {
    fn default() -> Self {
        Self { last: None, pressed: Vec::new(), count: 0, plain: None, is_on_control: false, closed: None, start: None, commands: 0 }
    }
}

impl<C: PartialEq> Presses<C> {
    /// The person pressed a key or a button, sent to no client so far. Every
    /// token made before opens nothing from now on. `step`: now, in the
    /// kernel's steps.
    pub fn pressed(&mut self, now: Instant, step: u64, stroke: Stroke) {
        self.count += 1;
        let before = self.plain;
        let is_plain = match stroke {
            Stroke::Command => false,
            Stroke::Space => !self.is_on_control,
            Stroke::Tab | Stroke::Plain => true,
        };
        let typed = is_plain && before.is_some_and(|t| now.saturating_duration_since(t) <= TYPING);
        self.plain = is_plain.then_some(now);
        self.is_on_control = stroke == Stroke::Tab || (stroke == Stroke::Space && self.is_on_control);
        self.commands += u64::from(!is_plain);
        self.last = Some(Press { number: self.count, to: None, serials: Vec::new(), at: now, step, used: false, typed, is_handed: false, is_asked: false });
    }

    /// That press was sent to a client, with this serial.
    pub fn sent(&mut self, to: C, serial: u32) {
        if let Some(p) = self.last.as_mut().filter(|p| p.to.is_none() && p.serials.is_empty()) {
            p.to = Some(to);
            p.serials.push(serial);
        }
    }

    /// A release or a modifier was sent to a client. It names the last press
    /// too when that press went to the same client: a control acts at the
    /// release, and a toolkit names the last event it had.
    pub fn followed(&mut self, to: &C, serial: u32) {
        if let Some(p) = self.last.as_mut().filter(|p| p.to.as_ref() == Some(to)) {
            if p.serials.len() >= SERIALS {
                // The press's own stays, and the one after it: its release.
                p.serials.remove(2);
            }
            p.serials.push(serial);
        }
    }

    pub fn commands(&self) -> u64 {
        self.commands
    }

    /// A key that is no modifier, or a button, was sent to a client.
    pub fn went_down(&mut self, client: C, code: u32, now: Instant) {
        self.pressed.iter_mut().for_each(|p| p.down.retain(|c| *c != code));
        let known = self.pressed.iter().position(|p| p.client == client).map(|i| self.pressed.remove(i));
        let mut p = known.unwrap_or(Pressed { client, at: now, down: Vec::new(), answers: 0, counted: now });
        (p.at, p.answers, p.counted) = (now, 0, now);
        p.down.push(code);
        if self.pressed.len() >= PRESSED {
            self.pressed.remove(0);
        }
        self.pressed.push(p);
    }

    /// The person chose something for `to` in the shell, by a press that the shell has used
    /// (`take`), `press` by its number: that is a press in `to`, made now. No serial names it there,
    /// so whatever its client names stands for it (app_menus.rs). If they have pressed something
    /// since, that stays the last press, wherever it went.
    pub fn hand(&mut self, to: C, press: u64, now: Instant, step: u64)
    where
        C: Clone,
    {
        if self.count == press {
            self.pressed(now, step, Stroke::Command);
            if let Some(p) = &mut self.last {
                (p.to, p.is_handed) = (Some(to.clone()), true);
            }
        }
        // (Nothing of it is held down there.)
        self.went_down(to, 0, now);
        self.went_up(0, now);
    }

    /// A key or a button came up, whoever is sent it.
    pub fn went_up(&mut self, code: u32, now: Instant) {
        self.come_up(now, |c| c == code);
    }

    /// The releases of what is held will not come (a keyboard unplugged, the
    /// session paused).
    pub fn all_up(&mut self, now: Instant) {
        self.come_up(now, |_| true);
    }

    fn come_up(&mut self, now: Instant, is_up: impl Fn(u32) -> bool) {
        for p in &mut self.pressed {
            let held = p.down.len();
            p.down.retain(|c| !is_up(*c));
            if p.down.len() < held {
                p.at = now;
            }
        }
    }

    /// The client gets the keyboard: what was pressed in another no longer counts.
    pub fn only(&mut self, client: &C) {
        self.pressed.retain(|p| p.client == *client);
    }

    /// One more answer for what was pressed in this client: false if it had `most` of them for this
    /// press, or for this second of one that is held (a key that is held pastes again and again).
    pub fn answer(&mut self, client: &C, most: u32, now: Instant) -> bool {
        let Some(p) = self.pressed.iter_mut().find(|p| p.client == *client) else { return false };
        if !p.down.is_empty() && now.saturating_duration_since(p.counted) >= Duration::from_secs(1) {
            (p.answers, p.counted) = (0, now);
        }
        let has_more = p.answers < most;
        p.answers += u32::from(has_more);
        has_more
    }

    /// How long ago the person pressed something in this client: no time while
    /// it is held. None: not since it got the keyboard.
    pub fn since_press(&self, client: &C, now: Instant) -> Option<Duration> {
        let p = self.pressed.iter().find(|p| p.client == *client)?;
        Some(if p.down.is_empty() { now.saturating_duration_since(p.at) } else { Duration::ZERO })
    }

    /// The number of the last press.
    pub fn number(&self) -> u64 {
        self.count
    }

    /// Who the last press was sent to: none where the compositor took it itself.
    pub fn to(&self) -> Option<&C> {
        self.last.as_ref().and_then(|p| p.to.as_ref())
    }

    /// When that press was made, if it is the last one.
    pub fn made(&self, press: u64) -> Option<Instant> {
        self.last.as_ref().filter(|p| p.number == press).map(|p| p.at)
    }

    /// The person took the input back (the way out), or the screen is locked
    /// (lock.rs): no press counts, nor a window that went.
    pub fn forget(&mut self) {
        (self.last, self.closed) = (None, None);
        self.pressed.clear();
    }

    /// A dialog of `client`'s over another app's window takes the keyboard by
    /// itself: what was pressed elsewhere before has led to it, and leads to no
    /// window after it; nor does one follow another client's that went.
    pub fn led_to(&mut self, client: &C) {
        self.last.take_if(|p| p.to.as_ref().is_some_and(|to| to != client));
        self.closed.take_if(|c| c.client != *client);
    }

    /// A window of `client`'s goes that had the keyboard. However many go
    /// with nothing pressed in between, one window follows them, and its time
    /// starts with the last.
    pub fn closes(&mut self, client: C, now: Instant) {
        let press = self.last.as_ref().map(|p| p.number);
        if self.closed.as_ref().is_none_or(|c| c.press != press || !c.used) {
            self.closed = Some(Closed { client, at: now, press, used: false });
        }
    }

    /// Whether a new window of `client`'s may be that one: nothing was
    /// pressed since, and it comes soon enough. It is once it has the
    /// keyboard (`followed_by_one`).
    pub fn follows(&self, client: &C, now: Instant, life: Duration) -> bool {
        let press = self.last.as_ref().map(|p| p.number);
        self.closed.as_ref().is_some_and(|c| !c.used && c.client == *client && c.press == press && now.saturating_duration_since(c.at) <= life)
    }

    /// The window that follows has the keyboard: there is no second one.
    pub fn followed_by_one(&mut self) {
        if let Some(c) = &mut self.closed {
            c.used = true;
        }
    }

    /// The person's `press`, on the desktop, started `app`, which had no window.
    pub fn started(&mut self, press: u64, app: String) {
        self.start = Some(Start { press, app, has_come: false, is_sandboxed: false });
    }

    /// The same for a link's start (`Comp::press_goes_to`).
    fn started_in_sandbox(&mut self, press: u64, app: String) {
        self.start = Some(Start { press, app, has_come: false, is_sandboxed: true });
    }

    /// The start of `app`, if the last press made it, not long ago.
    fn start_of(&self, app: &str, now: Instant) -> Option<&Start> {
        let p = self.last.as_ref().filter(|p| now.saturating_duration_since(p.at) <= START_LIFE)?;
        self.start.as_ref().filter(|s| s.press == p.number && s.app == app)
    }

    pub fn is_start(&self, app: &str, now: Instant) -> bool {
        self.start_of(app, now).is_some()
    }

    /// The same, and a window of its has come forward.
    pub fn is_started(&self, app: &str, now: Instant) -> bool {
        self.start_of(app, now).is_some_and(|s| s.has_come)
    }

    /// A window of `app`'s is given the keyboard by itself.
    pub fn came(&mut self, app: &str) {
        if let Some(s) = self.start.as_mut().filter(|s| s.app == app) {
            s.has_come = true;
        }
    }

    /// Whether the person types: the last press was a plain key right after
    /// another, and no longer ago than two of them are apart.
    pub fn is_typing(&self, now: Instant) -> bool {
        self.last.as_ref().is_some_and(|p| p.typed && now.saturating_duration_since(p.at) <= TYPING)
    }

    /// Whether the last press was a plain key: one that types, and starts nothing.
    pub fn is_plain(&self) -> bool {
        self.plain.is_some()
    }

    /// The press a program that connects now may have been started for: its
    /// number, the client it went to and the kernel's step it was made in.
    pub fn launching(&self, now: Instant, life: Duration) -> Option<(u64, &C, u64)> {
        let p = self.last.as_ref().filter(|p| !p.typed && self.good(p.number, now, life).is_ok())?;
        Some((p.number, p.to.as_ref()?, p.step))
    }

    /// A client asks for a token and names `serial`: the press it stands for.
    /// Of one `started_for` a press every request stands for that one: a new
    /// program has no serial to name, and a toolkit names 0. A press that is
    /// over, or has brought its window forward, gives no more than none.
    pub fn request(&self, client: &C, serial: Option<u32>, started_for: Option<u64>, answering: bool, now: Instant, life: Duration) -> Result<u64, Refusal> {
        let is_its = |p: &&Press<C>| p.to.as_ref() == Some(client) && (p.is_handed || serial.is_some_and(|s| p.serials.contains(&s)));
        let p = self
            .last
            .as_ref()
            .filter(|p| started_for == Some(p.number) || is_its(p))
            .ok_or(if serial.is_some() { Refusal::NotItsPress } else { Refusal::NoSerial })?;
        if !answering {
            return Err(Refusal::NotAnswering);
        }
        self.good(p.number, now, life)?;
        Ok(p.number)
    }

    /// A service asks whether the person has just pressed something in a client that `is_it`:
    /// the press's number, once for each press. It stays good for the window it may bring forward.
    /// A plain key is none: what is typed opens nothing.
    pub fn ask(&mut self, is_it: impl Fn(&C) -> bool, now: Instant, life: Duration) -> Result<u64, Refusal> {
        let p = self.last.as_ref().filter(|p| p.to.as_ref().is_some_and(&is_it)).ok_or(Refusal::NotItsPress)?;
        let (number, is_asked) = (p.number, p.is_asked);
        self.good(number, now, life)?;
        if self.is_plain() {
            return Err(Refusal::Typed);
        }
        if is_asked {
            return Err(Refusal::Used);
        }
        self.last.as_mut().expect("it is good").is_asked = true;
        Ok(number)
    }

    /// Whether that press is still the last one, and recent enough.
    pub fn stands(&self, press: u64, now: Instant, life: Duration) -> Result<(), Refusal> {
        let p = self.last.as_ref().filter(|p| p.number == press).ok_or(Refusal::PressedSince)?;
        if now.saturating_duration_since(p.at) > life { Err(Refusal::Old) } else { Ok(()) }
    }

    /// Whether a token made for that press would open something now.
    fn good(&self, press: u64, now: Instant, life: Duration) -> Result<(), Refusal> {
        self.stands(press, now, life)?;
        if self.last.as_ref().is_some_and(|p| p.used) { Err(Refusal::Used) } else { Ok(()) }
    }

    /// Whether that press asks for something now: a token for it would open, and it was no
    /// typing.
    pub fn asks(&self, press: u64, now: Instant, life: Duration) -> bool {
        self.good(press, now, life).is_ok() && self.last.as_ref().is_some_and(|p| !p.typed)
    }

    /// Whether the last press went to `client` and gave nothing yet.
    pub fn is_unused_on(&self, client: &C) -> bool {
        self.last.as_ref().is_some_and(|p| p.to.as_ref() == Some(client) && !p.used)
    }

    /// `client` asks for something that a press on it gives, other than a window:
    /// whether the last press went to it and gave nothing yet. Now it has. (No
    /// time limit, as a menu can be held open and let go on its line.)
    pub fn take(&mut self, client: &C) -> bool {
        self.last.as_mut().is_some_and(|p| p.to.as_ref() == Some(client) && !std::mem::replace(&mut p.used, true))
    }

    /// A token made for `press` (None: for none) is used. One press brings
    /// one window forward, however many tokens were made from it.
    pub fn spend(&mut self, press: Option<u64>, now: Instant, life: Duration) -> Result<u64, Refusal> {
        let press = press.ok_or(Refusal::Powerless)?;
        self.good(press, now, life)?;
        self.last.as_mut().expect("it is good").used = true;
        Ok(press)
    }
}

/// What we keep of a token, in the library's record of it.
struct Grant {
    /// The press it was made for, good at that moment; none for one that never
    /// opens anything.
    press: Option<u64>,
    /// Of a program that may have been started for that press: whether it was.
    answer: Option<Arc<Answer>>,
    /// Who it is counted with; none for a piece of the shell, which is
    /// counted by its connection.
    maker: Option<Key>,
    /// Its maker's connection is gone (`ClientState::gone`).
    gone: Arc<AtomicBool>,
    /// The launch that it began (apps.rs), by its number: no other token says
    /// anything of that one, whatever app it names.
    launch: Option<u64>,
    /// The press started an app from the desktop with it (`Presses::started`).
    is_start: bool,
    /// Of a start that a question of the system holds up (questions.rs).
    later: Mutex<Later>,
}

/// What became of a token since it was made.
#[derive(Default)]
struct Later {
    /// A question stands for its start: it is kept however long that takes.
    is_held: bool,
    /// The person's press that answered it, when, and the app that was asked about: the token
    /// counts as made for that press, and opens a window of that app alone.
    renewed: Option<(u64, Instant, String)>,
    launch: Option<u64>,
}

impl Grant {
    fn later(&self) -> std::sync::MutexGuard<'_, Later> {
        self.later.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// A renewed one has the launch that the answer began, or none: not the one of before.
    fn launch(&self) -> Option<u64> {
        let later = self.later();
        if later.renewed.is_some() { later.launch } else { self.launch }
    }

    /// The app whose windows a renewed token is for.
    fn renewed_for(&self) -> Option<String> {
        self.later().renewed.as_ref().map(|(.., app)| app.clone())
    }

    /// The press it stands for as far as is known by now, and whether that is
    /// sure. The answer may come at any moment: read once, so that both are
    /// of the same one.
    fn press(&self) -> (Option<u64>, bool) {
        if let Some((press, ..)) = self.later().renewed {
            return (Some(press), true);
        }
        match self.answer.as_ref().map(|a| a.get()) {
            None | Some(Some(true)) => (self.press, true),
            Some(Some(false)) => (None, true),
            Some(None) => (self.press, false),
        }
    }

    /// What it is worth keeping for, made at `made`; `good`: whether a token
    /// for that press would open something now.
    fn worth(&self, made: Instant, good: impl Fn(u64) -> bool) -> Worth {
        let (press, is_sure) = self.press();
        let opens = match press {
            Some(n) if good(n) => if is_sure { Opens::Yes } else { Opens::Unknown },
            _ => Opens::No,
        };
        (opens, press.is_some(), made)
    }

    /// Whether a token of this age is still remembered. One made for no press
    /// goes with its maker, so that connections opened and closed leave
    /// nothing; one made for a press stays, as a launcher may be gone before
    /// what it started uses it.
    fn remembered(&self, age: Duration) -> bool {
        self.later().is_held || self.is_of_use(age)
    }

    /// Whether it may still open or ask for anything. Being held for a question only keeps it
    /// from being thrown away.
    fn is_of_use(&self, age: Duration) -> bool {
        let renewed = self.later().renewed.as_ref().map(|(_, at, _)| *at);
        let age = renewed.map_or(age, |at| at.elapsed());
        age < TOKEN_KEPT && (self.press().0.is_some() || !self.gone.load(Ordering::Relaxed))
    }
}

/// Whether a token opens something now, the least worth first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Opens {
    No,
    /// Who started its maker is not known yet.
    Unknown,
    Yes,
}

/// What a token is worth keeping for, the least first: whether it opens
/// something now, whether it was made for a press, when it was made.
type Worth = (Opens, bool, Instant);

/// Which tokens go so that one more can be remembered: of the `own` of its
/// maker, those over its share; of `all`, the `least` worth, when they are
/// full. None: the new one, which `opens` something or not, is not worth it,
/// and none goes: one that would go opens more or, of all, as much. Only a
/// good one takes the place of another maker's that is as good.
fn room_for<T>(mut own: Vec<(Worth, T)>, all: usize, least: Option<(Worth, T)>, opens: Opens) -> Option<Vec<T>> {
    own.sort_by_key(|(w, _)| *w);
    own.truncate((own.len() + 1).saturating_sub(TOKENS_A_MAKER));
    let least = least.filter(|_| all - own.len() >= TOKENS);
    let stays = |o: Opens| o > opens || (o == opens && opens != Opens::Yes);
    if own.iter().any(|((o, ..), _)| *o > opens) || least.as_ref().is_some_and(|((o, ..), _)| stays(*o)) {
        return None;
    }
    Some(own.into_iter().chain(least).map(|(_, t)| t).collect())
}

/// A window that may come forward: from a good token, until it is shown and
/// no menu, move or held button has the input, or until the press no longer
/// stands or the window has the keyboard.
struct Consent {
    surface: WlSurface,
    press: u64,
    /// How long that press counts for it (`Comp::life_for`).
    life: Duration,
    /// The screen and the desktop that our guess for this press has shown (`Comp::take_link`):
    /// while that screen shows it, that they have left the one of the press there is our doing.
    moved: Option<(ScreenId, DesktopId)>,
}

/// The last link that a service handed on (`Comp::press_goes_to`): the person's press, which is
/// taken for it, the app, and how far it is. It is over, and gone, once the app has named its
/// window; it counts no more after another press, after `life`, and at a lock.
struct Link {
    press: u64,
    app: String,
    life: Duration,
    at: Stage,
}

enum Stage {
    /// The app had no window: its next one is brought forward.
    Waiting,
    /// This window is the one for the link so far, by our choice: the app may name another, once.
    /// `moved`: as `Consent`'s. `is_failed`: it could not be brought forward.
    Guessed { surface: WlSurface, moved: Option<(ScreenId, DesktopId)>, is_failed: bool },
}

/// A window whose token was used before it was known who started the token's
/// maker: judged once that is, or once the press no longer stands.
struct Unanswered {
    surface: WlSurface,
    press: u64,
    answer: Arc<Answer>,
    /// A token named it: it is not only new.
    is_named: bool,
}

/// How a new window takes the keyboard whether or not a press asked for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InFront {
    /// Nothing has the keyboard, or a window of the same app.
    Free,
    /// One of its client's had it until it went: once (`Presses::follows`).
    Follows,
}

/// Whether two windows are of one app for the keyboard: of one connection, or
/// of two that are one program's (`clients::is_one`). A toolkit may show a
/// dialog of its app's from a connection of its own (GTK's in an Electron app).
pub(crate) fn is_of_same_app(a: &Window, b: &Window) -> bool {
    let of = |w: &Window| w.toplevel().and_then(|t| t.wl_surface().client());
    let (a, b) = (of(a), of(b));
    let both = a.as_ref().and_then(|c| c.get_data::<ClientState>()).zip(b.as_ref().and_then(|c| c.get_data::<ClientState>()));
    a.as_ref().map(|c| c.id()) == b.as_ref().map(|c| c.id()) || both.is_some_and(|(a, b)| crate::clients::is_one(a, b))
}

/// A judge whose answers wake this loop. They have nothing else to do there:
/// each turn of ours ends with `activation_follow`.
fn judge_for<D>(handle: &LoopHandle<'static, D>) -> Result<Judge, String> {
    let (wake, answers) = make_ping().map_err(|e| format!("no way to wake the event loop: {e}"))?;
    handle.insert_source(answers, |_, _, _| {}).map_err(|e| format!("the answers on who starts a program: {e}"))?;
    Ok(Judge::new(move || wake.ping()))
}

/// The compositor's side of the protocol.
pub struct Activation {
    state: XdgActivationState,
    pub presses: Presses<ClientId>,
    /// One, as only the last press counts.
    consent: Option<Consent>,
    /// The press of the shell's last token that named an app with no window,
    /// and that app: its first window may use the press as if it had shown
    /// the token (`open_unasked`).
    named: Option<(u64, String)>,
    link: Option<Link>,
    /// The press of its last one that named any app: it leads to the app, and not to the window that
    /// the app picks (`activation_follow`).
    for_app: Option<u64>,
    /// `WAITING` at most, one for each surface, press and answer.
    unanswered: Vec<Unanswered>,
    /// `PRESS_LIFE`; shorter for the check, through a test-only variable.
    pub life: Duration,
    judge: Judge,
}

impl Activation {
    pub fn new(dh: &smithay::reexports::wayland_server::DisplayHandle, handle: &LoopHandle<'static, Comp>) -> Result<Self, String> {
        Ok(Self {
            state: XdgActivationState::new::<Comp>(dh),
            presses: Presses::default(),
            consent: None,
            named: None,
            link: None,
            for_app: None,
            unanswered: Vec::new(),
            life: PRESS_LIFE,
            judge: judge_for(handle)?,
        })
    }

    /// The screen is locked (lock.rs): no token made before is good again, also
    /// after it, and none that was used waits any more.
    pub fn forget(&mut self) {
        self.presses.forget();
        self.consent = None;
        self.link = None;
        self.unanswered.clear();
    }

    /// For the check: a press of nobody's in particular, and a good token
    /// for it, as the person's own start of an app gives one.
    pub fn press_token(&mut self) -> String {
        self.presses.pressed(Instant::now(), crate::launched::step_now(), Stroke::Command);
        let press = self.presses.last.as_ref().map(|p| p.number);
        let (token, data) = self.state.create_external_token(None::<XdgActivationTokenData>);
        data.user_data.insert_if_missing_threadsafe(|| Grant { press, answer: None, maker: None, gone: Arc::default(), launch: None, is_start: false, later: Default::default() });
        token.as_str().to_owned()
    }

    /// How many tokens are remembered (for the check).
    pub fn tokens(&self) -> usize {
        self.state.tokens().count()
    }

    /// Forgets what need not be remembered, and makes room for `new`, a
    /// token of `client`'s. Whether that one is remembered.
    fn make_room(&mut self, client: &ClientId, new: &Grant, now: Instant) -> bool {
        let Self { state, presses, life, .. } = self;
        let worth = |g: &Grant, made| g.worth(made, |n| presses.good(n, now, *life).is_ok());
        let (mut all, mut own, mut least) = (0, Vec::new(), None::<(Worth, XdgActivationToken)>);
        state.retain_tokens(|t, d| {
            let Some(g) = d.user_data.get::<Grant>().filter(|g| g.remembered(now.saturating_duration_since(d.timestamp))) else { return false };
            // One that is held for a question is not pushed out, and counts for nobody.
            if g.later().is_held {
                return true;
            }
            all += 1;
            let worth = worth(g, d.timestamp);
            if least.as_ref().is_none_or(|(w, _)| worth < *w) {
                least = Some((worth, t.clone()));
            }
            if g.maker == new.maker && (g.maker.is_some() || d.client_id.as_ref() == Some(client)) {
                own.push((worth, t.clone()));
            }
            true
        });
        let Some(over) = room_for(own, all, least, worth(new, now).0) else { return false };
        for t in &over {
            state.remove_token(t);
        }
        true
    }

    /// Keeps the token of a start that waits for a question. Returns the press it was made for
    /// and whether the person asked for that start: that press is still the last one, gave no
    /// window yet, was no typing, and is known to be theirs. None and false of a token not known.
    pub fn hold(&mut self, token: &XdgActivationToken, now: Instant) -> (Option<u64>, bool) {
        let Some(grant) = self.state.data_for_token(token).and_then(|d| d.user_data.get::<Grant>()) else { return (None, false) };
        grant.later().is_held = true;
        let (press, is_sure) = grant.press();
        (press, is_sure && press.is_some_and(|press| self.presses.asks(press, now, self.life)))
    }

    /// The question is down with nothing said: the token is as before.
    pub fn let_go(&mut self, token: &XdgActivationToken) {
        if let Some(grant) = self.state.data_for_token(token).and_then(|d| d.user_data.get::<Grant>()) {
            grant.later().is_held = false;
        }
    }

    /// The window of `surface` is judged once `answer` is there, or once
    /// `press` no longer stands. False: too many wait. Another program's for
    /// the same window waits beside it: either may be the one that was
    /// started for the press.
    fn wait_for(&mut self, surface: &WlSurface, press: u64, answer: &Arc<Answer>, is_named: bool) -> bool {
        if let Some(u) = self.unanswered.iter_mut().find(|u| u.surface == *surface && u.press == press && Arc::ptr_eq(&u.answer, answer)) {
            u.is_named |= is_named;
            return true;
        }
        let has_room = self.unanswered.len() < WAITING;
        if has_room {
            self.unanswered.push(Unanswered { surface: surface.clone(), press, answer: answer.clone(), is_named });
        }
        has_room
    }

    /// Whether something may yet say that the person asked for the window of
    /// `surface`: a good token that waits for the input, or an answer that is
    /// not there, on a token's maker or on its own program.
    fn is_open(&self, surface: &WlSurface) -> bool {
        self.consent.as_ref().is_some_and(|c| c.surface == *surface) || self.unanswered.iter().any(|u| u.surface == *surface)
    }

    /// The press of the shell's token that named the app of the sandbox that
    /// `client` came through. What the client says of itself counts for
    /// nothing. Whether the press still stands, and was not used, is judged
    /// where a shown token is (`activation_use`).
    fn named_for(&self, client: &ClientState) -> Option<u64> {
        let (press, app) = self.named.as_ref()?;
        (client.app.as_ref()?.id.as_ref() == Some(app)).then_some(*press)
    }

    /// The link that is for `client`, while its press stands: the app is its sandbox's word.
    fn link_of(&self, client: &ClientState) -> Option<&Link> {
        let link = self.link.as_ref()?;
        let is_apps = crate::awake::is_flatpak_app(client, &link.app);
        (is_apps && self.presses.stands(link.press, Instant::now(), link.life).is_ok()).then_some(link)
    }

    /// The window of `surface` has come forward, or is gone: nothing of a
    /// token waits for it any more.
    pub fn settled(&mut self, surface: &WlSurface) {
        self.consent.take_if(|c| c.surface == *surface);
        self.unanswered.retain(|u| u.surface != *surface);
    }
}

impl Comp {
    /// A process connects: whether the person's last press may have asked for
    /// it is looked at (launched.rs).
    pub fn started_for(&self, process: Process) -> Option<Asked> {
        let now = Instant::now();
        let (number, to, press) = self.activation.presses.launching(now, self.activation.life)?;
        let app = self.dh.backend_handle().get_client_data(to.clone()).ok()?;
        let app = app.downcast_ref::<ClientState>()?.process?;
        self.activation.judge.ask(process, app, number, press)
    }

    /// The person answered the question that held up a start of `app`, with `press`: that press
    /// opens the app, as one in the launcher does (questions.rs). The start's `token`, if it had
    /// one that is remembered, counts from now on as one made for it. A start with no token
    /// (a command, another program) shows none: the app's first window takes the press.
    pub fn open_answered(&mut self, token: Option<&XdgActivationToken>, app: String, press: u64) {
        if let Some(grant) = token.and_then(|t| self.activation.state.data_for_token(t)).and_then(|d| d.user_data.get::<Grant>()) {
            let mut later = grant.later();
            (later.is_held, later.renewed) = (false, Some((press, Instant::now(), app.clone())));
        }
        self.activation.for_app = Some(press);
        self.opening_begins(press);
        let launch = self.launch_begins(app.clone(), true);
        if let Some(grant) = token.and_then(|t| self.activation.state.data_for_token(t)).and_then(|d| d.user_data.get::<Grant>()) {
            grant.later().launch = launch;
            // (The yes is the press of a start from the desktop, of an app that still has no window.)
            if grant.is_start && launch.is_some() {
                self.activation.presses.started(press, app.clone());
            }
        }
        // (An app that shows no token takes the press with its first window.)
        self.activation.named = Some((press, app));
    }

    /// For a service that asks (press_asked.rs): an activation token made for the person's last
    /// press, if that went to a client of `app`, which has a window, and by `Presses::ask`'s rules.
    /// `asking` is the service's client. A locked screen has forgotten every press.
    pub fn token_for_press(&mut self, asking: ClientId, app: &str) -> Option<String> {
        let dh = self.dh.clone();
        let is_apps = |client: &ClientId| {
            let data = dh.backend_handle().get_client_data(client.clone()).ok();
            data.is_some_and(|d| d.downcast_ref::<ClientState>().is_some_and(|c| crate::awake::is_flatpak_app(c, app)))
        };
        let has_window = self.windows().filter_map(client_id).any(|c| is_apps(&c));
        let now = Instant::now();
        let asked = match has_window {
            true => self.activation.presses.ask(is_apps, now, self.activation.life),
            false => Err(Refusal::NoToken),
        };
        let press = match asked {
            Ok(press) => press,
            Err(why) => {
                tracing::debug!("a service asks for a press in an app: none, {why:?}");
                return None;
            }
        };
        let known = self.dh.backend_handle().get_client_data(asking.clone()).ok()?;
        let known = known.downcast_ref::<ClientState>()?;
        let grant = Grant { press: Some(press), answer: None, maker: crate::clients::key_of(known), gone: known.gone.clone(), launch: None, is_start: false, later: Default::default() };
        if !self.activation.make_room(&asking, &grant, now) {
            return None;
        }
        tracing::debug!("a token for the person's press {press}, to a service that asked for it");
        let (token, data) = self.activation.state.create_external_token(None::<XdgActivationTokenData>);
        data.user_data.insert_if_missing_threadsafe(|| grant);
        Some(token.as_str().to_owned())
    }

    /// A service says that what it does for the press of `token` is `app`'s to show: the portal,
    /// which hands a link to a browser (press_asked.rs). The token may never reach the window that
    /// shows it (an X11 app's, whose bridge reads none; a running app that drops it), so the person's
    /// press leads to the app: its window comes forward, or the next one it shows. By the press's own
    /// rules: the last one, not used, recent; an app with no window has as long as one started from
    /// the desktop. From here on the press is the link's alone (`Link`).
    pub fn press_goes_to(&mut self, token: &str, app: &str) {
        let now = Instant::now();
        let data = self.activation.state.data_for_token(&XdgActivationToken::from(token.to_owned()));
        let Some((Some(press), true)) = data.and_then(|d| d.user_data.get::<Grant>()).map(Grant::press) else { return };
        // (One in front comes first; a minimized one comes back.)
        let dh = self.dh.clone();
        let is_apps = |w: &&Window| {
            let data = client_id(w).and_then(|c| dh.backend_handle().get_client_data(c).ok());
            data.is_some_and(|d| d.downcast_ref::<ClientState>().is_some_and(|c| crate::awake::is_flatpak_app(c, app)))
        };
        let shown = self.window_to_ask_over(app, None).or_else(|| self.windows().rev().filter(|w| w.toplevel().is_some()).find(is_apps).cloned());
        let shown = shown.and_then(|w| w.toplevel().map(|t| t.wl_surface().clone()));
        let life = if shown.is_some() { self.activation.life } else { START_LIFE };
        if !self.activation.presses.asks(press, now, life) {
            tracing::debug!("a service says who the person's press {press} goes to: it counts no more");
            return;
        }
        // What was noted of an older start of the app is over.
        self.activation.named.take_if(|(_, a)| a == app);
        let at = match &shown {
            Some(surface) => Stage::Guessed { surface: surface.clone(), moved: None, is_failed: false },
            None => Stage::Waiting,
        };
        self.activation.link = Some(Link { press, app: app.to_owned(), life, at });
        match shown {
            Some(surface) => self.activation_use(Some(press), surface),
            None => {
                // Taken now, so that nothing else comes forward for it while the app starts.
                let _ = self.activation.presses.spend(Some(press), now, life);
                self.activation.presses.started_in_sandbox(press, app.to_owned());
            }
        }
    }

    /// The window of `surface` is there for the link's press: `named` is the press of a token that
    /// named it, none for one that is new. The first window of an app that had none takes it, as our
    /// guess. After a guess, the app knows better which window: the one that it names comes forward,
    /// once. Whether the link has settled what happens to this window.
    fn take_link(&mut self, surface: &WlSurface, named: Option<u64>) -> bool {
        let Some(client) = surface.client() else { return false };
        let Some(link) = client.get_data::<ClientState>().and_then(|c| self.activation.link_of(c)) else { return false };
        let (press, life) = (link.press, link.life);
        if named.is_some_and(|n| n != press) {
            return false;
        }
        let moved = match &link.at {
            Stage::Waiting => None,
            Stage::Guessed { .. } if named.is_none() => return false,
            // It names our guess: nothing more to do, for this window or another.
            Stage::Guessed { surface: guess, is_failed: false, .. } if guess == surface => {
                self.activation.link = None;
                return true;
            }
            Stage::Guessed { moved, .. } => *moved,
        };
        // (One that nobody named is our guess. One that is named ends the link.)
        match named {
            None => self.link_guesses(surface),
            Some(_) => self.activation.link = None,
        }
        self.activation.consent = Some(Consent { surface: surface.clone(), press, life, moved });
        self.activation_follow();
        true
    }

    /// The link that waits has its window: `surface` is our guess.
    fn link_guesses(&mut self, surface: &WlSurface) {
        if let Some(link) = &mut self.activation.link {
            link.at = Stage::Guessed { surface: surface.clone(), moved: None, is_failed: false };
        }
    }

    /// A window is shown that takes the keyboard by itself (state.rs): the first of an app that a
    /// link waits for has what the link's press was for, so no later one takes it.
    pub(crate) fn link_has(&mut self, window: &Window) {
        let Some(surface) = window.toplevel().map(|t| t.wl_surface().clone()) else { return };
        let data = surface.client().filter(|_| !self.is_of_another_app(window));
        let waits = data.is_some_and(|c| c.get_data::<ClientState>().and_then(|c| self.activation.link_of(c)).is_some_and(|l| matches!(l.at, Stage::Waiting)));
        if waits {
            self.link_guesses(&surface);
        }
    }

    /// Whether a window of the last session's came back where the person made the link's press.
    pub(crate) fn is_where_pressed(&self, window: &Window) -> bool {
        let Some(press) = self.activation.link.as_ref().map(|l| l.press) else { return false };
        let screen = self.window_screen(window);
        self.space.away(window).unwrap_or(self.screens[screen].row.in_sight()) == self.desktop_at(screen, press)
    }

    /// The window of a good token, once it is shown and nothing holds the
    /// input: raised, with the keyboard. From the request itself, and from
    /// the loop's pass while it waits. Never from inside a grab.
    pub fn activation_follow(&mut self) {
        self.activation_answered();
        let Some(c) = &self.activation.consent else { return };
        let shown = self.window_for_surface(&c.surface).filter(|w| self.space.element_location(w).is_some());
        if let Err(why) = self.activation.presses.stands(c.press, Instant::now(), c.life) {
            self.activation.consent = None;
            if let Some(w) = shown {
                self.ask_attention(&w, why);
            }
            return;
        }
        if !c.surface.alive() {
            self.activation.consent = None;
            return;
        }
        let Some(w) = shown.filter(|_| !self.is_input_held()) else { return };
        let (press, moved, surface) = (c.press, c.moved, c.surface.clone());
        let w = if self.activation.for_app == Some(press) { self.nearest_of_app(w) } else { w };
        let shown = self.go_to_window(&w, press, moved);
        // What became of our guess: whether it came, and what a screen shows for it.
        if let Some(Link { at: Stage::Guessed { surface: guess, moved, is_failed }, .. }) = &mut self.activation.link
            && *guess == surface
        {
            (*moved, *is_failed) = (shown.ok().flatten().or(*moved), shown.is_err());
        }
        if shown.is_err() {
            self.activation.consent = None;
            return self.ask_attention(&w, Refusal::OutOfSight);
        }
        tracing::debug!("window {}: comes forward, asked for by the person's press {press}", win_id(&w));
        self.note_came(&w);
        self.focus_window(&w);
        self.pointer_recheck = true;
    }

    /// The window is given the keyboard by itself: its app's start, if it is one's, has a window.
    pub(crate) fn note_came(&mut self, w: &Window) {
        if let Some(app) = w.toplevel().and_then(|t| self.app_of(t.wl_surface())) {
            self.activation.presses.came(&app);
        }
    }

    /// The person goes to an app whose window is out of sight: its front one of those in sight, if it
    /// has any there.
    fn nearest_of_app(&self, w: Window) -> Window {
        if self.space.away(&w).is_none() {
            return w;
        }
        // (One look at who is who for all of them.)
        let who = self.apps_who();
        let app = |w: &Window| self.shown_as(w, &who);
        let its = app(&w);
        let near = self.windows_in_sight().rev().find(|o| its.is_some() && app(o) == its).map(crate::dialogs::root_of);
        // (A dialog may be over another app's window.)
        near.filter(|o| app(o) == its).unwrap_or(w)
    }

    /// The press that a new window comes from, as far as is known: that of its token, good or not by
    /// now; else the last one in its app; and for the first window of its client, what its program was
    /// started for. `open_unasked` says which of them bring it forward.
    pub fn opened_by(&self, w: &Window, is_first: bool) -> Option<u64> {
        if let Some(press) = w.user_data().get::<std::cell::RefCell<WinData>>().and_then(|d| d.borrow_mut().opened_by.take()) {
            return Some(press);
        }
        let client = w.toplevel()?.wl_surface().client()?;
        let known = client.get_data::<ClientState>()?;
        let a = &self.activation;
        let its = a.presses.launching(Instant::now(), a.life).filter(|(_, to, _)| client.id() == **to).map(|(n, ..)| n);
        // (A program may show its first window long after its start, for another reason.)
        let is_new = crate::apps::now().saturating_sub(known.came) < crate::apps::LATE;
        let asked = known.asked.as_ref().filter(|a| is_new && a.answer.get() == Some(true)).map(|a| a.press);
        let linked = a.link_of(known).filter(|l| matches!(l.at, Stage::Waiting)).map(|l| l.press);
        linked.or(its).or_else(|| asked.or_else(|| a.named_for(known)).filter(|_| is_first))
    }

    /// The app of a surface's connection (`awake::id_of`): its sandbox's word, or
    /// its unit's name, never the program's own.
    fn app_of(&self, surface: &WlSurface) -> Option<String> {
        let client = surface.client()?;
        let known = client.get_data::<ClientState>()?;
        let app = crate::awake::id_of(known)?;
        // A link's start is of Flatpak's sandbox: a unit of that name is not the app.
        let is_other = self.activation.presses.start_of(app, Instant::now()).is_some_and(|s| s.is_sandboxed) && !crate::awake::is_flatpak_app(known, app);
        (!is_other).then(|| app.to_owned())
    }

    /// Whether `app` shows a window other than that of `surface`.
    fn has_window_beside(&self, app: &str, surface: &WlSurface) -> bool {
        self.windows().filter_map(|w| w.toplevel()).any(|t| t.wl_surface() != surface && self.app_of(t.wl_surface()).as_deref() == Some(app))
    }

    /// How long the last press counts for the window of `surface`: longer for
    /// the first window of the app that it started.
    fn life_for(&self, surface: &WlSurface) -> Duration {
        let now = Instant::now();
        let is_first = self.app_of(surface).is_some_and(|a| self.activation.presses.is_start(&a, now) && !self.has_window_beside(&a, surface));
        if is_first { START_LIFE } else { self.activation.life }
    }

    /// Whether a menu, a move or a button of the mouse holds the input. A
    /// button may be held with no grab: a layer that takes the keyboard ends a
    /// menu's grabs under it.
    fn is_input_held(&self) -> bool {
        !self.buttons_down.is_empty()
            || self.seat.get_keyboard().is_some_and(|k| k.is_grabbed())
            || self.seat.get_pointer().is_some_and(|p| p.is_grabbed())
    }

    /// Whether the app of an open window may bring it forward with no press of
    /// the person's: while another window of the app has the keyboard (`is_of_same_app`), as it
    /// may open a new one there. Judged now and not kept for later. Nobody has
    /// it while an app opens (opening.rs). A dialog of another app's window
    /// goes by that window, whatever its own app has (T664).
    fn is_its_apps_turn(&self, window: &Window) -> bool {
        let is_free = !self.is_opening() && !self.keyboard_is_kept() && !self.is_input_held();
        is_free
            && self.space.element_location(window).is_some()
            && !self.is_of_another_app(window)
            && self.keyboard_window().is_ok_and(|w| w.is_some_and(|w| w != *window && is_of_same_app(&w, window)))
    }

    /// The tokens that were used too early to judge, and can be by now: one
    /// at a time, as the others still count for the same window (`is_open`).
    fn activation_answered(&mut self) {
        let now = Instant::now();
        loop {
            let Activation { unanswered, presses, life, .. } = &mut self.activation;
            let Some(i) = unanswered.iter().position(|u| u.answer.get().is_some() || presses.stands(u.press, now, *life).is_err()) else { return };
            let u = unanswered.remove(i);
            if u.is_named && u.answer.get() == Some(true) && self.take_link(&u.surface, Some(u.press)) {
                continue;
            }
            // No answer: the press no longer stands, and that is the reason.
            self.activation_use((u.answer.get() != Some(false)).then_some(u.press), u.surface);
        }
    }

    /// A token made for `press` (None: for none) is used on `surface`.
    fn activation_use(&mut self, press: Option<u64>, surface: WlSurface) {
        let life = self.life_for(&surface);
        match self.activation.presses.spend(press, Instant::now(), life) {
            Ok(press) => {
                tracing::debug!("a good token for {:?}, from the person's press {press}", surface.id());
                self.activation.consent = Some(Consent { surface, press, life, moved: None });
                self.activation_follow();
            }
            Err(why) => match self.window_for_surface(&surface) {
                Some(w) if self.is_its_apps_turn(&w) => {
                    tracing::debug!("window {}: comes forward, brought by its app, which has the keyboard", win_id(&w));
                    self.focus_window(&w);
                    self.pointer_recheck = true;
                }
                Some(w) => self.ask_attention(&w, why),
                None => {}
            },
        }
    }

    /// The window that has the keyboard, or gets it back: when the layer
    /// surface that holds it exclusively goes, as an app that opens is
    /// waited for no longer (opening.rs), or as the lock opens (lock.rs). None: nobody has it, nor had it.
    /// `Err`: somebody had it and no window is left, or a layer surface has it
    /// that no window waits for, or that a window would take it from.
    pub(crate) fn keyboard_window(&self) -> Result<Option<Window>, ()> {
        let focus = self.seat.get_keyboard().and_then(|k| k.current_focus()).filter(|f| f.alive());
        let is_exclusive = self.exclusive_layer().is_some();
        if is_exclusive || self.input_is_taken() || (self.is_opening() && focus.is_none()) {
            return match self.keyboard_had() {
                Some(had) => self.window_back(Some(&had)).map(Some).ok_or(()),
                None if is_exclusive => Err(()),
                None => Ok(None),
            };
        }
        let Some(f) = focus else { return Ok(None) };
        match self.feed_owner(&f) {
            Owner::Window(s) => Ok(self.window_for_surface(&s)),
            Owner::Layer => Err(()),
            Owner::Unknown => Ok(None),
        }
    }

    /// Whether a new window takes the keyboard whether or not a press asked
    /// for it. A window that waits for a layer surface to let the keyboard go
    /// counts as having it, and the new one waits in its place
    /// (`focus_window`).
    ///
    /// A dialog goes by the window it belongs to: it takes the keyboard from
    /// that window, whichever app each is of; from another app's not while the
    /// person types there. So a dialog of another app's window never comes
    /// forward because its own app has the keyboard somewhere else. And no
    /// window takes it by itself from another app's dialog but a dialog of that
    /// one: not one that only has the same parent, nor for a press or a window
    /// of before (`Presses::led_to`) (T664; dialogs.rs, rule 1).
    pub fn opens_in_front(&self, window: &Window) -> Option<InFront> {
        let client = client_id(window);
        let Activation { presses, life, .. } = &self.activation;
        let (now, is_others) = (Instant::now(), self.is_of_another_app(window));
        // While an app starts, another connection of its may take over: it may start itself anew.
        let app = window.toplevel().and_then(|t| Some((t.wl_surface(), self.app_of(t.wl_surface())?)));
        let starts = app.as_ref().filter(|(_, a)| !is_others && presses.is_start(a, now));
        match self.keyboard_window() {
            Ok(None) => Some(InFront::Free),
            // The person waits for another app's (opening.rs).
            _ if self.is_opening() => None,
            Ok(Some(w)) if is_of_same_app(&w, window) && !is_others => Some(InFront::Free),
            Ok(Some(w)) if parents(window).any(|p| p == w) && (client_id(&w) == client || !presses.is_typing(now)) => Some(InFront::Free),
            // The window that came forward has gone: the app's next one takes its place.
            Ok(Some(_)) if starts.is_some_and(|(s, a)| presses.is_started(a, now) && !self.has_window_beside(a, s)) => Some(InFront::Free),
            Ok(Some(_)) => client.filter(|c| !is_others && presses.follows(c, now, *life)).map(|_| InFront::Follows),
            Err(()) => None,
        }
    }

    /// A new window that does not take the keyboard by itself, just shown: it
    /// goes directly under the window that has it, or under the window that
    /// one is a dialog of, so that it covers nothing the person is at; if it
    /// is a dialog itself, directly over its parent (dialogs.rs, `stack`). If
    /// the last press asked for it, by a token, by starting its program or by
    /// going to its app, it comes forward from there before it is drawn; else it
    /// asks for attention.
    ///
    /// `is_first`: no window of its client's was shown before. The first
    /// window of an app that the shell's token named takes that token's
    /// press, though it showed no token (`Activation::named_for`).
    ///
    /// One of the last session's that comes back (`is_back`, restore.rs) goes
    /// where it was in that one's order, asks for nothing, and counts as one that
    /// the person had asked for.
    pub fn open_unasked(&mut self, window: &Window, is_first: bool, is_back: bool) {
        if is_back {
            self.restore_stack(window);
        } else {
            self.stack(window);
        }
        if let Some(d) = window.user_data().get::<std::cell::RefCell<WinData>>() {
            d.borrow_mut().unasked = !is_back;
        }
        let Some(surface) = window.toplevel().map(|t| t.wl_surface().clone()) else { return };
        if self.activation.consent.as_ref().is_some_and(|c| c.surface == surface) {
            self.activation_follow();
            return;
        }
        // The window that a link's press waits for: whatever is still asked about its program. One of
        // the last session's only where the person pressed: the app names another if it means that.
        if !self.is_of_another_app(window) && (!is_back || self.is_where_pressed(window)) && self.take_link(&surface, None) {
            return;
        }
        let a = &self.activation;
        // With no good token: the press may have been in its app, or its
        // program started for it. A press that was typing is neither
        // (`launching`): its app opens windows in front while it has the
        // keyboard, and not once the person's own click has brought another
        // window forward. Nor is a press in a window of its own app, or one that
        // its program was started for, one for a dialog of another app's window
        // (T664): the person was in that one.
        let client = surface.client();
        let is_others = self.is_of_another_app(window);
        let its = a.presses.launching(Instant::now(), a.life).filter(|(_, to, _)| !is_others && client.as_ref().is_some_and(|c| c.id() == **to)).map(|(n, ..)| n);
        if its.is_some() {
            self.activation_use(its, surface);
            return;
        }
        let client = client.filter(|_| !is_others);
        let asked = client.as_ref().and_then(|c| c.get_data::<ClientState>()?.asked.clone());
        // Last: the app of its sandbox may be the one that the shell's token
        // named, though the window shows none.
        let named = client.clone().filter(|_| is_first).and_then(|c| self.activation.named_for(c.get_data::<ClientState>()?));
        // One of the last session's asks for nothing, unless a link waits for its app: the person
        // clicked, and it is not brought to them.
        let is_quiet = is_back && !client.as_ref().and_then(|c| self.activation.link_of(c.get_data::<ClientState>()?)).is_some_and(|l| matches!(l.at, Stage::Waiting));
        match asked.map(|a| (a.answer.get(), a)) {
            Some((Some(true), a)) => self.activation_use(Some(a.press), surface),
            Some((None, a)) if self.activation.wait_for(&surface, a.press, &a.answer, false) => {}
            _ if named.is_some() => self.activation_use(named, surface),
            _ if is_quiet => {}
            _ => self.ask_attention(window, Refusal::NoToken),
        }
    }

    /// The window asks for attention: its app wanted it forward and the
    /// person did not ask for it. Nothing moves. Until it has the keyboard,
    /// or is no longer shown. Every refusal ends here, and it is one only when
    /// nothing is left that could still say that the person did ask.
    pub(crate) fn ask_attention(&mut self, w: &Window, why: Refusal) {
        // Before the person's first press or key there is nothing they are
        // busy with: what a session's start brings back by itself asks for
        // nothing (T1523).
        if why == Refusal::NoToken && self.activation.presses.number() == 0 {
            return;
        }
        if w.toplevel().is_some_and(|t| self.activation.is_open(t.wl_surface())) {
            return;
        }
        let focused = self.seat.get_keyboard().and_then(|k| k.current_focus()).and_then(|f| self.window_of(&f));
        if focused.as_ref() == Some(w) || self.space.element_location(w).is_none() {
            return;
        }
        if let Some(d) = w.user_data().get::<std::cell::RefCell<WinData>>()
            && !std::mem::replace(&mut d.borrow_mut().attention, true)
        {
            // In an image's journal too: a window that should have had the keyboard is found there (T3213).
            tracing::info!("window {}: asks for attention ({why:?})", win_id(w));
            self.feed_attention();
        }
    }
}

impl Comp {
    /// A window was just shown and no window has the keyboard: what holds it, for the journal. With
    /// no window to take it from, a new one has it, but for a grab, a surface of the shell's or a
    /// wait (T3213). Nothing of the window but its number.
    pub(crate) fn log_shown_without_keyboard(&self, w: &Window) {
        let kb = self.seat.get_keyboard().unwrap();
        let focus = kb.current_focus();
        if focus.as_ref().is_some_and(|f| self.window_of(f).is_some()) {
            return;
        }
        let on = match &focus {
            None => "nobody",
            Some(f) if self.in_popup(f) => "a popup",
            Some(f) if self.layer_root(f).is_some() => "a layer surface",
            Some(_) => "another surface",
        };
        let waits = w.toplevel().is_some_and(|t| self.activation.is_open(t.wl_surface()));
        tracing::info!(
            "window {}: shown without the keyboard: it is on {on}; grabbed: keys {}, pointer {}; buttons down {}; held exclusively {}; an app opens {}; its press waits {waits}",
            win_id(w),
            kb.is_grabbed(),
            self.seat.get_pointer().is_some_and(|p| p.is_grabbed()),
            self.buttons_down.len(),
            self.keyboard_is_kept(),
            self.is_opening(),
        );
    }
}

impl XdgActivationHandler for Comp {
    fn activation_state(&mut self) -> &mut XdgActivationState {
        &mut self.activation.state
    }

    fn token_created(&mut self, _token: XdgActivationToken, data: XdgActivationTokenData) -> bool {
        let Some(client) = data.client_id.clone() else { return false };
        let Ok(known) = self.dh.backend_handle().get_client_data(client.clone()) else { return false };
        let Some(known) = known.downcast_ref::<ClientState>() else { return false };
        let serial = data.serial.as_ref().filter(|(_, seat)| Seat::<Self>::from_resource(seat).is_some()).map(|(s, _)| u32::from(*s));
        let now = Instant::now();
        let answering = !self.client_stuck(&client);
        let Activation { presses, life, .. } = &self.activation;
        let mut press = presses.request(&client, serial, None, answering, now, *life);
        // With no press of its own: that of the app that started it.
        let mut answer = None;
        if let Some(a) = known.asked.as_ref().filter(|a| press.is_err() && a.answer.get() != Some(false)) {
            press = presses.request(&client, serial, Some(a.press), answering, now, *life);
            answer = press.is_ok().then(|| a.answer.clone());
        }
        match press {
            Ok(n) if answer.is_some() => tracing::debug!("a token for the person's press {n}, to {client:?}, a program started for it"),
            Ok(n) => tracing::debug!("a token for the person's press {n}, to {client:?}"),
            Err(why) => tracing::debug!("a token that opens nothing, to {client:?}: {why:?}"),
        }
        // The person opens an app from the shell: nobody has the keyboard until
        // its window is there (opening.rs). Where maybe none comes, what is typed
        // is for the window in front.
        let can_open_nothing = data.app_id.as_deref() == Some(CAN_OPEN_NOTHING);
        let opens = press.ok().filter(|_| answer.is_none() && known.shell.is_some() && !can_open_nothing);
        let mut grant = Grant { press: press.ok(), answer, maker: crate::clients::key_of(known), gone: known.gone.clone(), launch: None, is_start: false, later: Default::default() };
        // Only one that opens something for sure names an app, and none that an
        // app in a sandbox asked for.
        let is_sure = matches!(grant.press(), (Some(_), true));
        let names = data.app_id.clone().filter(|id| known.app.is_none() && is_sure && crate::awake::is_app_id(id));
        let remembered = self.activation.make_room(&client, &grant, now);
        if let Some(press) = opens.filter(|_| remembered) {
            self.opening_begins(press);
        }
        if let Some(id) = names.filter(|_| remembered) {
            if known.shell.is_some() {
                self.activation.for_app = grant.press;
            }
            grant.launch = self.launch_begins(id.clone(), known.shell.is_some());
            // (A launch begins only for an app with no window.)
            if let Some(press) = opens.filter(|_| grant.launch.is_some()) {
                self.activation.presses.started(press, id.clone());
                grant.is_start = true;
                self.activation.named = Some((press, id));
            }
        }
        data.user_data.insert_if_missing_threadsafe(|| grant);
        remembered
    }

    fn request_activation(&mut self, _token: XdgActivationToken, data: XdgActivationTokenData, surface: WlSurface) {
        // One forgotten by now opens nothing and asks for nothing, whether or
        // not another token has been made since (`make_room`).
        let Some(grant) = data.user_data.get::<Grant>().filter(|g| g.is_of_use(data.timestamp.elapsed())) else { return };
        // A token that a question's answer made good again is for the app that was asked about:
        // to any other it is one made for no press.
        if let Some(app) = grant.renewed_for() {
            let its = surface.client().and_then(|c| c.get_data::<ClientState>().and_then(|d| d.app.as_ref()?.id.clone()));
            if its.as_ref() != Some(&app) {
                return self.activation_use(None, surface);
            }
        }
        let (press, is_sure) = grant.press();
        if is_sure
            && let Some(w) = self.unmapped.iter().find(|w| w.toplevel().is_some_and(|t| *t.wl_surface() == surface))
            && let Some(d) = w.user_data().get::<std::cell::RefCell<WinData>>()
        {
            d.borrow_mut().opened_by = press;
        }
        if let Some(launch) = grant.launch() {
            self.launch_taken(launch, &surface);
        }
        if let (true, Some(press)) = (is_sure, press)
            && self.take_link(&surface, Some(press))
        {
            return;
        }
        if let (false, Some(press), Some(answer)) = (is_sure, press, &grant.answer)
            && self.activation.wait_for(&surface, press, answer, true)
        {
            return;
        }
        self.activation_use(press.filter(|_| is_sure), surface);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The strip, a mail app and an editor.
    const STRIP: u32 = 1;
    const MAIL: u32 = 2;
    const LIFE: Duration = PRESS_LIFE;
    /// The kernel's step a press is made in.
    const STEP: u64 = 5_000;

    /// A press sent to `to` with `serial`.
    fn press(p: &mut Presses<u32>, to: u32, serial: u32, now: Instant) {
        p.pressed(now, STEP, Stroke::Command);
        p.sent(to, serial);
    }

    #[test]
    fn a_client_was_pressed_until_it_loses_the_keyboard() {
        const V: u32 = 47;
        const LEFT: u32 = 0x110;
        let (mut p, t) = (Presses::default(), Instant::now());
        let at = |s| t + Duration::from_secs(s);
        let s = |n| Some(Duration::from_secs(n));
        assert_eq!(p.since_press(&MAIL, t), None);
        p.went_down(MAIL, V, t);
        assert_eq!(p.since_press(&MAIL, at(30)), s(0), "held");
        p.went_down(MAIL, LEFT, at(30));
        p.went_up(V, at(31));
        assert_eq!(p.since_press(&MAIL, at(40)), s(0), "one of the two is held");
        p.went_up(LEFT, at(41));
        assert_eq!(p.since_press(&MAIL, at(43)), s(2), "from its release");
        p.went_up(LEFT, at(43));
        assert_eq!(p.since_press(&MAIL, at(43)), s(2), "nothing of it came up");
        // Another client's press is that one's alone.
        p.went_down(STRIP, LEFT, at(44));
        assert_eq!((p.since_press(&MAIL, at(44)), p.since_press(&STRIP, at(44))), (s(3), s(0)));
        p.only(&STRIP);
        assert_eq!((p.since_press(&MAIL, at(44)), p.since_press(&STRIP, at(44))), (None, s(0)));
        // A key whose release never came is held where it is pressed again.
        p.went_down(STRIP, V, at(45));
        p.went_down(MAIL, V, at(46));
        p.went_up(LEFT, at(46));
        assert_eq!((p.since_press(&MAIL, at(47)), p.since_press(&STRIP, at(47))), (s(0), s(1)));
        p.all_up(at(48));
        assert_eq!((p.since_press(&MAIL, at(49)), p.since_press(&STRIP, at(49))), (s(1), s(3)));
        p.forget();
        assert_eq!((p.since_press(&MAIL, at(49)), p.since_press(&STRIP, at(49))), (None, None));
    }

    #[test]
    fn a_press_has_so_many_answers() {
        let (mut p, t) = (Presses::default(), Instant::now());
        let at = |ms| t + Duration::from_millis(ms);
        let given = |p: &mut Presses<u32>, ms| (0..10).filter(|_| p.answer(&MAIL, 3, at(ms))).count();
        assert_eq!(given(&mut p, 0), 0, "not pressed");
        p.went_down(MAIL, 47, t);
        assert_eq!((given(&mut p, 0), given(&mut p, 999)), (3, 0));
        assert_eq!((given(&mut p, 1_000), given(&mut p, 1_900)), (3, 0), "the next second it is held");
        p.went_up(47, at(1_950));
        assert_eq!(given(&mut p, 3_000), 0, "it is over");
        p.went_down(MAIL, 47, at(3_100));
        assert_eq!(given(&mut p, 3_100), 3);
    }

    #[test]
    fn the_clients_kept_as_pressed_are_the_latest() {
        let (mut p, t) = (Presses::default(), Instant::now());
        for client in 0..=PRESSED as u32 {
            p.went_down(client, 30, t);
            p.went_down(1, 31, t);
        }
        assert_eq!(p.pressed.len(), PRESSED);
        assert!(p.since_press(&0, t).is_none() && p.since_press(&1, t).is_some());
    }

    #[test]
    fn a_service_is_told_of_a_press_once_and_only_in_that_app() {
        let (mut p, t) = (Presses::default(), Instant::now());
        let at = |s| t + Duration::from_secs(s);
        let mail = |c: &u32| *c == MAIL;
        assert_eq!(p.ask(mail, t, LIFE), Err(Refusal::NotItsPress), "nothing was pressed");
        press(&mut p, STRIP, 7, t);
        assert_eq!(p.ask(mail, t, LIFE), Err(Refusal::NotItsPress), "pressed in another");
        press(&mut p, MAIL, 8, t);
        let n = p.number();
        assert_eq!((p.ask(mail, t, LIFE), p.ask(mail, t, LIFE)), (Ok(n), Err(Refusal::Used)), "once");
        assert_eq!(p.spend(Some(n), t, LIFE), Ok(n), "and it still brings its window forward");
        press(&mut p, MAIL, 9, t);
        assert_eq!(p.spend(Some(p.number()), t, LIFE), Ok(n + 1));
        assert_eq!(p.ask(mail, t, LIFE), Err(Refusal::Used), "one that brought a window forward");
        press(&mut p, MAIL, 10, t);
        assert_eq!(p.ask(mail, at(11), LIFE), Err(Refusal::Old));
        press(&mut p, MAIL, 11, t);
        p.forget();
        assert_eq!(p.ask(mail, t, LIFE), Err(Refusal::NotItsPress), "forgotten, as at a lock");
    }

    #[test]
    fn a_service_is_not_told_of_a_key_that_types() {
        use Stroke::{Command, Plain, Space, Tab};
        let told = |strokes: &[Stroke]| {
            let (mut p, t) = (Presses::default(), Instant::now());
            for (n, s) in (1..).zip(strokes) {
                p.pressed(t, STEP, *s);
                p.sent(MAIL, n);
            }
            p.ask(|c| *c == MAIL, t, LIFE)
        };
        assert_eq!((told(&[Command]), told(&[Plain, Command])), (Ok(1), Ok(2)));
        assert_eq!((told(&[Tab, Space]), told(&[Tab, Space, Space])), (Ok(2), Ok(3)), "a control pressed, and pressed again");
        for typed in [&[Plain][..], &[Space], &[Tab], &[Command, Plain], &[Command, Space], &[Tab, Plain, Space]] {
            assert_eq!(told(typed), Err(Refusal::Typed), "{typed:?}");
        }
    }

    #[test]
    fn a_press_gives_its_client_one_window_forward() {
        let (mut p, t) = (Presses::default(), Instant::now());
        press(&mut p, STRIP, 7, t);
        let n = p.request(&STRIP, Some(7), None, true, t, LIFE);
        assert_eq!(n, Ok(1));
        assert_eq!(p.spend(n.ok(), t, LIFE), Ok(1));
    }

    #[test]
    fn one_window_follows_those_that_went_with_the_keyboard() {
        let (mut p, t) = (Presses::default(), Instant::now());
        let later = |s| t + Duration::from_secs(s);
        assert!(!p.follows(&MAIL, t, LIFE), "none went");
        // The way each starts: a press, then the window that has the keyboard goes.
        let goes = |p: &mut Presses<u32>, n: u32| {
            press(p, STRIP, n, t);
            p.closes(MAIL, t);
        };
        goes(&mut p, 1);
        assert!(!p.follows(&STRIP, t, LIFE), "another app's");
        for _ in 0..2 {
            assert!(p.follows(&MAIL, later(10), LIFE), "looked at, it is not used");
        }
        p.followed_by_one();
        assert!(!p.follows(&MAIL, later(10), LIFE), "a second one");
        p.closes(MAIL, t);
        assert!(!p.follows(&MAIL, t, LIFE), "the one that followed went too");
        p.closes(STRIP, t);
        assert!(!p.follows(&STRIP, t, LIFE), "another's went after it");
        goes(&mut p, 2);
        p.closes(MAIL, later(9));
        assert!(p.follows(&MAIL, later(19), LIFE), "10 s from the last that went");
        assert!(!p.follows(&MAIL, later(20), LIFE), "and no more");
        goes(&mut p, 3);
        p.pressed(t, STEP, Stroke::Plain);
        assert!(!p.follows(&MAIL, t, LIFE), "after a key");
        goes(&mut p, 4);
        p.forget();
        assert!(!p.follows(&MAIL, t, LIFE), "after the way out");
        // With no press at all: the session's first apps.
        p.closes(MAIL, t);
        assert!(p.follows(&MAIL, t, LIFE));
        p.forget();
        assert!(!p.follows(&MAIL, t, LIFE), "after the way out, with no press before it either");
    }

    #[test]
    fn once_another_app_s_dialog_has_taken_the_keyboard_no_press_of_before_opens_a_window() {
        const FILES: u32 = 90;
        let (mut p, t) = (Presses::default(), Instant::now());
        press(&mut p, MAIL, 7, t);
        p.closes(MAIL, t);
        p.led_to(&FILES);
        assert!(p.launching(t, LIFE).is_none() && !p.follows(&MAIL, t, LIFE));
        assert!(p.request(&MAIL, Some(7), None, true, t, LIFE).is_err() && p.spend(Some(1), t, LIFE).is_err());
        // The dialog's app's own, and the press on it before it is sent, stay.
        press(&mut p, FILES, 8, t);
        p.closes(FILES, t);
        p.led_to(&FILES);
        assert!(p.launching(t, LIFE).is_some() && p.follows(&FILES, t, LIFE));
        p.pressed(t, STEP, Stroke::Command);
        p.led_to(&FILES);
        p.sent(FILES, 9);
        assert_eq!(p.request(&FILES, Some(9), None, true, t, LIFE), Ok(3));
    }

    #[test]
    fn a_start_from_the_desktop_counts_for_a_minute_until_the_next_press() {
        let (mut p, t) = (Presses::default(), Instant::now());
        let later = |s| t + Duration::from_secs(s);
        press(&mut p, STRIP, 1, t);
        p.started(p.number(), "a.b".to_owned());
        assert!(p.is_start("a.b", later(60)) && !p.is_start("a.b", later(61)) && !p.is_start("a.c", t));
        assert!(!p.is_started("a.b", t), "no window has come forward");
        assert_eq!(p.spend(Some(p.number()), later(30), LIFE), Err(Refusal::Old), "to all else it is as any press");
        assert!(p.spend(Some(p.number()), later(30), START_LIFE).is_ok() && !p.is_started("a.b", later(31)), "whose window?");
        p.came("a.b");
        assert!(p.is_started("a.b", later(31)));
        press(&mut p, STRIP, 2, t);
        assert!(!p.is_start("a.b", later(31)), "the person pressed");
    }

    #[test]
    fn a_start_outlasts_the_one_window_that_follows_a_window_gone() {
        let (mut p, t) = (Presses::default(), Instant::now());
        let later = |s| t + Duration::from_secs(s);
        press(&mut p, STRIP, 1, t);
        p.started(p.number(), "a.b".to_owned());
        p.came("a.b");
        // Two loading windows, one after the other: only the first that goes is followed.
        p.closes(MAIL, t);
        p.followed_by_one();
        p.closes(MAIL, later(1));
        assert!(!p.follows(&MAIL, later(1), LIFE));
        assert!(p.is_started("a.b", later(1)), "the app's next window is let in by the start");
        assert!(!p.is_started("a.b", later(61)));
    }

    #[test]
    fn two_plain_keys_soon_after_each_other_are_typing_for_a_moment() {
        let (mut p, t) = (Presses::<u32>::default(), Instant::now());
        let at = |ms| t + Duration::from_millis(ms);
        assert!(!p.is_typing(t), "no press at all");
        p.pressed(at(0), STEP, Stroke::Plain);
        assert!(!p.is_typing(at(0)), "one key");
        p.pressed(at(200), STEP, Stroke::Plain);
        assert!(p.is_typing(at(200)) && p.is_typing(at(1200)));
        assert!(!p.is_typing(at(1201)), "a while after the last");
        p.pressed(at(400), STEP, Stroke::Command);
        assert!(!p.is_typing(at(400)), "Return, a shortcut or a button ends it");
    }

    #[test]
    fn return_escape_and_a_shortcut_are_no_typing() {
        let held = ModifiersState::default();
        for sym in [keysyms::KEY_Return, keysyms::KEY_KP_Enter, keysyms::KEY_Escape] {
            assert_eq!(Stroke::of(sym, &held), Stroke::Command, "{sym:#x}");
        }
        assert_eq!(Stroke::of(keysyms::KEY_a, &ModifiersState { ctrl: true, ..held }), Stroke::Command);
        // Shift writes a capital.
        assert_eq!(Stroke::of(keysyms::KEY_A, &ModifiersState { shift: true, ..held }), Stroke::Plain);
        assert_eq!(Stroke::of(keysyms::KEY_BackSpace, &held), Stroke::Plain);
    }

    #[test]
    fn a_space_after_a_tab_presses_a_control() {
        use Stroke::{Command, Plain, Space, Tab};
        let is_typing = |strokes: &[Stroke]| {
            let (mut p, t) = (Presses::<u32>::default(), Instant::now());
            strokes.iter().for_each(|s| p.pressed(t, STEP, *s));
            p.is_typing(t)
        };
        assert!(!is_typing(&[Tab, Space]) && !is_typing(&[Plain, Plain, Tab, Tab, Space]));
        assert!(!is_typing(&[Tab, Space, Plain]), "the count starts again");
        assert!(is_typing(&[Tab, Space, Plain, Plain]));
        assert!(!is_typing(&[Tab, Space, Space]), "the same control again");
        // Where text is typed: a space after anything else.
        assert!(is_typing(&[Plain, Space]) && is_typing(&[Tab, Plain, Space]) && is_typing(&[Space, Space]));
        assert!(is_typing(&[Tab, Tab]) && is_typing(&[Plain, Tab]) && is_typing(&[Tab, Plain]));
        assert!(!is_typing(&[Tab, Command]) && !is_typing(&[Tab, Command, Space]));
    }

    #[test]
    fn the_release_and_the_modifiers_after_a_press_name_it_too() {
        let (mut p, t) = (Presses::default(), Instant::now());
        press(&mut p, STRIP, 7, t);
        p.followed(&STRIP, 8);
        p.followed(&STRIP, 9);
        for s in [7, 8, 9] {
            assert_eq!(p.request(&STRIP, Some(s), None, true, t, LIFE), Ok(1), "serial {s}");
        }
        // However many follow, the press's own serial and its release's stay.
        for s in 10..100 {
            p.followed(&STRIP, s);
        }
        for s in [7, 8, 99] {
            assert_eq!(p.request(&STRIP, Some(s), None, true, t, LIFE), Ok(1), "serial {s}, after 90 more");
        }
        assert!(p.last.as_ref().unwrap().serials.len() <= SERIALS);
    }

    #[test]
    fn a_request_must_name_a_press_of_its_own_client() {
        let (mut p, t) = (Presses::default(), Instant::now());
        // Before any press.
        assert_eq!(p.request(&STRIP, Some(1), None, true, t, LIFE), Err(Refusal::NotItsPress));
        press(&mut p, STRIP, 7, t);
        assert_eq!(p.request(&STRIP, None, None, true, t, LIFE), Err(Refusal::NoSerial));
        assert_eq!(p.request(&STRIP, Some(6), None, true, t, LIFE), Err(Refusal::NotItsPress), "a made-up serial, or a focus event's");
        assert_eq!(p.request(&MAIL, Some(7), None, true, t, LIFE), Err(Refusal::NotItsPress), "another client's serial");
        assert_eq!(p.request(&STRIP, Some(7), None, false, t, LIFE), Err(Refusal::NotAnswering));
    }

    #[test]
    fn what_is_chosen_for_an_app_in_the_shell_is_a_press_in_that_app() {
        // T741.
        const SHELL: u32 = 1;
        let mut p = Presses::default();
        let t = Instant::now();
        press(&mut p, SHELL, 10, t);
        let old = p.number();
        assert!(p.take(&SHELL) && !p.take(&SHELL), "one press gives one thing");
        p.hand(2, old, t, 0);
        // The app names what it had last, or nothing.
        for serial in [Some(3), None] {
            assert_eq!(p.request(&2, serial, None, true, t, LIFE), Ok(p.number()));
        }
        assert!(p.request(&3, Some(10), None, true, t, LIFE).is_err() && p.request(&SHELL, Some(10), None, true, t, LIFE).is_err());
        assert!(p.good(old, t, LIFE).is_err(), "nothing the shell made of its press opens anything now");
        assert!(!p.take(&SHELL) && p.since_press(&2, t) == Some(Duration::ZERO));
        // It is over as any press is.
        let later = t + Duration::from_secs(4);
        assert_eq!(p.since_press(&2, later), Some(Duration::from_secs(4)), "it is not held");
        press(&mut p, 3, 11, later);
        assert!(p.request(&2, Some(3), None, true, later, LIFE).is_err());
    }

    #[test]
    fn a_press_made_while_an_app_is_asked_stays_the_last() {
        // T741.
        const SHELL: u32 = 1;
        let (mut p, t) = (Presses::default(), Instant::now());
        press(&mut p, SHELL, 10, t);
        let chosen = p.number();
        assert!(p.take(&SHELL));
        press(&mut p, SHELL, 12, t);
        p.hand(2, chosen, t, 0);
        assert!(p.take(&SHELL), "the second press still gives what it is for");
        assert_eq!(p.since_press(&2, t), Some(Duration::ZERO), "and the app may paste");
        assert!(p.request(&2, None, None, true, t, LIFE).is_err());
    }

    #[test]
    fn a_release_sent_to_another_client_names_nothing() {
        let (mut p, t) = (Presses::default(), Instant::now());
        press(&mut p, STRIP, 7, t);
        p.followed(&MAIL, 8);
        assert_eq!(p.request(&MAIL, Some(8), None, true, t, LIFE), Err(Refusal::NotItsPress));
        assert_eq!(p.request(&STRIP, Some(8), None, true, t, LIFE), Err(Refusal::NotItsPress));
    }

    #[test]
    fn a_press_the_compositor_kept_gives_nobody_a_token() {
        let (mut p, t) = (Presses::default(), Instant::now());
        press(&mut p, MAIL, 7, t);
        let before = p.request(&MAIL, Some(7), None, true, t, LIFE).ok();
        // On a frame, or the desktop: sent to nobody. Its release, or a
        // modifier's, may still reach a client.
        p.pressed(t, STEP, Stroke::Command);
        p.followed(&MAIL, 8);
        assert_eq!(p.request(&MAIL, Some(8), None, true, t, LIFE), Err(Refusal::NotItsPress));
        assert_eq!(p.request(&MAIL, Some(7), None, true, t, LIFE), Err(Refusal::NotItsPress));
        assert_eq!(p.spend(before, t, LIFE), Err(Refusal::PressedSince));
    }

    #[test]
    fn the_way_out_forgets_the_press_and_what_follows_it() {
        let (mut p, t) = (Presses::default(), Instant::now());
        press(&mut p, MAIL, 7, t);
        let before = p.request(&MAIL, Some(7), None, true, t, LIFE).ok();
        p.forget();
        p.followed(&MAIL, 8);
        assert_eq!(p.request(&MAIL, Some(8), None, true, t, LIFE), Err(Refusal::NotItsPress));
        assert_eq!(p.spend(before, t, LIFE), Err(Refusal::PressedSince));
        // The numbers go on: an old token never fits a new press.
        press(&mut p, MAIL, 9, t);
        assert_eq!(p.spend(before, t, LIFE), Err(Refusal::PressedSince));
    }

    #[test]
    fn a_later_press_ends_a_token_whoever_it_goes_to() {
        for to in [STRIP, MAIL] {
            let (mut p, t) = (Presses::default(), Instant::now());
            press(&mut p, STRIP, 7, t);
            let n = p.request(&STRIP, Some(7), None, true, t, LIFE).ok();
            press(&mut p, to, 8, t);
            assert_eq!(p.spend(n, t, LIFE), Err(Refusal::PressedSince), "the next press went to {to}");
        }
    }

    #[test]
    fn one_press_brings_one_window_forward() {
        let (mut p, t) = (Presses::default(), Instant::now());
        press(&mut p, STRIP, 7, t);
        let (a, b) = (p.request(&STRIP, Some(7), None, true, t, LIFE).ok(), p.request(&STRIP, Some(7), None, true, t, LIFE).ok());
        assert_eq!(p.spend(a, t, LIFE), Ok(1));
        assert_eq!(p.spend(a, t, LIFE), Err(Refusal::Used), "the same token again");
        assert_eq!(p.spend(b, t, LIFE), Err(Refusal::Used), "a second token of the same press");
        // The window that waits to be shown still may.
        assert_eq!(p.stands(1, t, LIFE), Ok(()));
    }

    #[test]
    fn a_press_counts_for_ten_seconds() {
        let (mut p, t) = (Presses::default(), Instant::now());
        press(&mut p, STRIP, 7, t);
        let n = p.request(&STRIP, Some(7), None, true, t, LIFE).ok();
        let (at_the_end, past) = (t + Duration::from_secs(10), t + Duration::from_millis(10_001));
        assert_eq!(p.stands(1, at_the_end, LIFE), Ok(()));
        assert_eq!(p.stands(1, past, LIFE), Err(Refusal::Old));
        assert_eq!(p.spend(n, past, LIFE), Err(Refusal::Old));
        // Refused, it was not used up.
        assert_eq!(p.spend(n, at_the_end, LIFE), Ok(1));
    }

    #[test]
    fn a_token_opens_something_until_its_press_is_used_or_over() {
        let (mut p, t) = (Presses::default(), Instant::now());
        press(&mut p, STRIP, 7, t);
        let past = t + LIFE + Duration::from_millis(1);
        assert_eq!(p.good(1, t, LIFE), Ok(()));
        assert_eq!(p.good(1, past, LIFE), Err(Refusal::Old));
        assert_eq!(p.spend(Some(1), t, LIFE), Ok(1));
        assert_eq!(p.good(1, t, LIFE), Err(Refusal::Used));
        press(&mut p, STRIP, 8, t);
        assert_eq!((p.good(1, t, LIFE), p.good(2, t, LIFE)), (Err(Refusal::PressedSince), Ok(())));
    }

    #[test]
    fn a_press_that_is_used_or_over_gives_no_more_than_none() {
        let (mut p, t) = (Presses::default(), Instant::now());
        press(&mut p, STRIP, 7, t);
        assert_eq!(p.request(&STRIP, Some(7), None, true, t + LIFE, LIFE), Ok(1));
        assert_eq!(p.request(&STRIP, Some(7), None, true, t + LIFE + Duration::from_millis(1), LIFE), Err(Refusal::Old));
        assert_eq!(p.spend(Some(1), t, LIFE), Ok(1));
        assert_eq!(p.request(&STRIP, Some(7), None, true, t, LIFE), Err(Refusal::Used));
    }

    #[test]
    fn a_program_started_for_a_press_asks_as_the_app_it_went_to() {
        let (mut p, t) = (Presses::default(), Instant::now());
        assert_eq!(p.launching(t, LIFE), None, "before any press");
        press(&mut p, STRIP, 7, t);
        assert_eq!(p.launching(t + LIFE, LIFE), Some((1, &STRIP, STEP)));
        for serial in [None, Some(0), Some(7)] {
            assert_eq!(p.request(&MAIL, serial, Some(1), true, t, LIFE), Ok(1), "it names {serial:?}");
        }
        assert_eq!(p.request(&MAIL, None, Some(1), false, t, LIFE), Err(Refusal::NotAnswering));
        let past = t + LIFE + Duration::from_millis(1);
        assert_eq!(p.launching(past, LIFE), None);
        assert_eq!(p.request(&MAIL, None, Some(1), true, past, LIFE), Err(Refusal::Old));
        // One press, one window: whoever uses it first.
        assert_eq!(p.spend(Some(1), t, LIFE), Ok(1));
        assert_eq!(p.launching(t, LIFE), None);
        assert_eq!(p.request(&MAIL, None, Some(1), true, t, LIFE), Err(Refusal::Used));
        // The person went on, in the same app or another.
        press(&mut p, STRIP, 8, t);
        assert_eq!(p.request(&MAIL, None, Some(1), true, t, LIFE), Err(Refusal::NoSerial));
        assert_eq!(p.request(&MAIL, Some(0), Some(1), true, t, LIFE), Err(Refusal::NotItsPress));
        // A press sent to nobody starts nothing.
        p.pressed(t, STEP, Stroke::Command);
        assert_eq!(p.launching(t, LIFE), None);
    }

    #[test]
    fn nothing_that_starts_while_the_person_types_was_asked_for() {
        let (mut p, t) = (Presses::default(), Instant::now());
        let at = |ms| t + Duration::from_millis(ms);
        let mut key = |ms, plain| {
            p.pressed(at(ms), STEP, if plain { Stroke::Plain } else { Stroke::Command });
            p.sent(STRIP, 1);
            p.launching(at(ms), LIFE).is_some()
        };
        assert!(key(0, true), "one letter: a program that opens something with it");
        assert!(!key(1_000, true), "the second within a second");
        assert!(!key(1_100, true));
        assert!(key(1_200, false), "Return, or a shortcut: it asks for something");
        assert!(key(1_300, true), "and typing starts again after it");
        assert!(key(2_301, true), "a second and more since the last");
        // Typing says nothing of a token asked for with the press itself.
        assert!(!key(2_400, true));
        assert_eq!(p.request(&STRIP, Some(1), None, true, at(2_400), LIFE), Ok(7));
    }

    #[test]
    fn a_token_is_remembered_a_minute_and_one_for_no_press_only_while_its_maker_is_there() {
        let gone = Arc::new(AtomicBool::new(false));
        let grant = |press, answer| Grant { press, answer, maker: Some(Key::Process(7)), gone: gone.clone(), launch: None, is_start: false, later: Default::default() };
        let (made_for_one, made_for_none) = (grant(Some(1), None), grant(None, None));
        let within = TOKEN_KEPT - Duration::from_millis(1);
        assert!(made_for_one.remembered(within) && made_for_none.remembered(within));
        assert!(!made_for_one.remembered(TOKEN_KEPT) && !made_for_none.remembered(TOKEN_KEPT));
        gone.store(true, Ordering::Relaxed);
        assert!(made_for_one.remembered(within) && !made_for_none.remembered(within));
        // Of a program that may have been started for the press: as one made
        // for it, until the answer is that it was not.
        let answer = |yes: Option<bool>| {
            let a = Arc::new(Answer::default());
            yes.into_iter().for_each(|y| a.give(y));
            grant(Some(1), Some(a))
        };
        for (yes, stays) in [(None, true), (Some(true), true), (Some(false), false)] {
            let g = answer(yes);
            assert_eq!((g.press(), g.remembered(within)), ((stays.then_some(1), yes.is_some()), stays), "{yes:?}");
        }
    }

    #[test]
    fn an_answer_that_comes_while_a_token_is_ranked_changes_nothing_of_its_rank() {
        let (t, answer) = (Instant::now(), Arc::new(Answer::default()));
        let g = Grant { press: Some(1), answer: Some(answer.clone()), maker: None, gone: Arc::default(), launch: None, is_start: false, later: Default::default() };
        let no_comes = |_| {
            answer.give(false);
            true
        };
        assert_eq!(g.worth(t, no_comes), (Opens::Unknown, true, t));
        assert_eq!(g.worth(t, |_| true), (Opens::No, false, t), "and from then on it opens nothing");
    }

    #[test]
    fn an_answer_wakes_the_loop_with_nothing_else_going_on() {
        let mut one = smithay::reexports::calloop::EventLoop::<()>::try_new().unwrap();
        let judge = judge_for(&one.handle()).unwrap();
        let me = Process::connected_now(std::process::id() as _);
        let asked = judge.ask(me, me, 1, 0).unwrap();
        // It sleeps first, whether or not the answer is there already.
        let (start, long) = (Instant::now(), Duration::from_secs(20));
        one.dispatch(Some(long), &mut ()).unwrap();
        while asked.answer.get().is_none() && start.elapsed() < long {
            one.dispatch(Some(long), &mut ()).unwrap();
        }
        assert!(asked.answer.get().is_some() && start.elapsed() < long, "it slept for {:?}", start.elapsed());
    }

    /// `n` tokens of one maker, the oldest first, named by their place; of
    /// each, whether it opens something and whether it was made for a press.
    fn own(n: u32, what: fn(u32) -> (Opens, bool)) -> Vec<(Worth, u32)> {
        let t = Instant::now();
        (0..n).map(|i| ((what(i).0, what(i).1, t + Duration::from_secs(i.into())), i)).collect()
    }
    /// One of all, the oldest.
    fn other(what: (Opens, bool)) -> Option<(Worth, u32)> {
        Some(((what.0, what.1, Instant::now()), 99))
    }
    const NOTHING: (Opens, bool) = (Opens::No, false);
    /// Made for a press, which is over.
    const OVER: (Opens, bool) = (Opens::No, true);
    /// Made by a program that may have been started for the last press.
    const UNKNOWN: (Opens, bool) = (Opens::Unknown, true);
    const GOOD: (Opens, bool) = (Opens::Yes, true);

    #[test]
    fn a_maker_keeps_sixteen_and_those_that_open_something_go_last() {
        let room = |own: Vec<_>, opens| room_for(own, 100, other(NOTHING), opens);
        assert_eq!(room(own(15, |_| NOTHING), Opens::No), Some(vec![]));
        assert_eq!(room(own(16, |_| NOTHING), Opens::No), Some(vec![0]), "the oldest");
        assert_eq!(room(own(16, |i| if i == 0 { GOOD } else { NOTHING }), Opens::No), Some(vec![1]), "the oldest is good: the next goes");
        assert_eq!(room(own(16, |i| if i == 0 { OVER } else { NOTHING }), Opens::No), Some(vec![1]), "the oldest was made for a press: the next goes");
        assert_eq!(room(own(16, |i| if i < 15 { GOOD } else { NOTHING }), Opens::Yes), Some(vec![15]), "however new the one that opens nothing");
        assert_eq!(room(own(16, |_| GOOD), Opens::Yes), Some(vec![0]));
        assert_eq!(room(own(16, |_| GOOD), Opens::No), None, "a good one never goes for one that opens nothing");
    }

    #[test]
    fn when_no_more_are_remembered_none_goes_for_a_token_that_is_not_kept() {
        let room = |n, all, opens| room_for(own(n, |_| NOTHING), all, other(NOTHING), opens);
        assert_eq!(room(3, TOKENS - 1, Opens::No), Some(vec![]), "the last place");
        assert_eq!(room(3, TOKENS, Opens::No), None);
        assert_eq!(room(16, TOKENS, Opens::No), Some(vec![0]), "in the place of its maker's own");
        assert_eq!(room(16, TOKENS + 1, Opens::No), None, "its maker's oldest stays, as the new one is not kept");
        assert_eq!(room(3, TOKENS, Opens::Yes), Some(vec![99]), "a good one: the least worth of all goes");
        assert_eq!(room(16, TOKENS, Opens::Yes), Some(vec![0]), "one goes, not two");
    }

    #[test]
    fn a_token_not_judged_yet_is_worth_more_than_nothing_and_less_than_a_good_one() {
        let of_its_maker = |all: fn(u32) -> (Opens, bool), opens| room_for(own(16, all), 100, other(NOTHING), opens);
        assert_eq!(of_its_maker(|i| if i == 0 { UNKNOWN } else { OVER }, Opens::Unknown), Some(vec![1]));
        assert_eq!(of_its_maker(|_| UNKNOWN, Opens::No), None);
        assert_eq!(of_its_maker(|_| GOOD, Opens::Unknown), None);
        // Many programs at once push out neither a good one nor each other's.
        let of_all = |least, opens| room_for(own(3, |_| UNKNOWN), TOKENS, other(least), opens);
        assert_eq!(of_all(NOTHING, Opens::Unknown), Some(vec![99]));
        assert_eq!(of_all(UNKNOWN, Opens::Unknown), None);
        assert_eq!(of_all(UNKNOWN, Opens::Yes), Some(vec![99]));
    }

    #[test]
    fn a_good_token_is_kept_when_all_are_good() {
        // Of many programs started for one press, none with its share full.
        let of_all = |least, opens| room_for(own(3, |_| GOOD), TOKENS, other(least), opens);
        assert_eq!(of_all(GOOD, Opens::Yes), Some(vec![99]), "the oldest goes");
        assert_eq!(of_all(GOOD, Opens::Unknown), None);
        assert_eq!(of_all(GOOD, Opens::No), None);
    }

    #[test]
    fn a_press_that_typed_or_gave_its_window_asks_for_nothing() {
        let (mut p, t) = (Presses::<u32>::default(), Instant::now());
        p.pressed(t, STEP, Stroke::Command);
        assert!(p.asks(1, t, LIFE));
        p.pressed(t, STEP, Stroke::Plain);
        p.pressed(t, STEP, Stroke::Plain);
        assert!(!p.asks(3, t, LIFE), "typing");
        press(&mut p, STRIP, 7, t);
        assert_eq!(p.spend(Some(4), t, LIFE), Ok(4));
        assert!(!p.asks(4, t, LIFE), "used");
    }

    #[test]
    fn a_held_token_is_kept_and_no_more_than_that() {
        let grant = Grant { press: Some(1), answer: None, maker: None, gone: Arc::default(), launch: Some(3), is_start: false, later: Default::default() };
        grant.later().is_held = true;
        assert!(grant.remembered(TOKEN_KEPT) && !grant.is_of_use(TOKEN_KEPT));
        // Made good again with no launch of its own: not the one of before.
        grant.later().renewed = Some((2, Instant::now(), "org.example.Mail".into()));
        assert_eq!((grant.launch(), grant.renewed_for().as_deref()), (None, Some("org.example.Mail")));
    }

    #[test]
    fn a_token_made_for_no_press_opens_nothing() {
        let (mut p, t) = (Presses::default(), Instant::now());
        press(&mut p, STRIP, 7, t);
        assert_eq!(p.spend(None, t, LIFE), Err(Refusal::Powerless));
    }
}
