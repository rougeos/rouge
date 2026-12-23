//! Activation tokens (xdg-activation-v1; T511, D225 point 4): who may bring a
//! window forward with the keyboard. The rule and its reasons are in
//! docs/activation.md.
//!
//! **A token stands for the person's last press, and is good while that press
//! is still the last one**, once, for at most `PRESS_LIFE`.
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

use std::time::{Duration, Instant};

use smithay::{
    desktop::Window,
    input::Seat,
    reexports::wayland_server::{Resource, backend::ClientId, protocol::wl_surface::WlSurface},
    utils::IsAlive,
    wayland::xdg_activation::{XdgActivationHandler, XdgActivationState, XdgActivationToken, XdgActivationTokenData},
};

use crate::state::{Comp, WinData, win_id};

/// How long a press counts. Longer than a slow start, because the next press
/// ends a token anyway: this bounds only a wait in which the person touches
/// nothing. To be tuned.
pub const PRESS_LIFE: Duration = Duration::from_secs(10);
/// The tokens remembered for each client, the oldest dropped first.
const TOKENS_A_CLIENT: usize = 16;
/// The tokens remembered in all: past it, one that opens nothing is not kept.
const TOKENS: usize = 1024;
/// How long a token is remembered, for the attention it may still ask.
const TOKEN_KEPT: Duration = Duration::from_secs(60);
/// The serials kept of one press: its own, its release's, and those of the
/// modifiers and releases that followed it to the same client.
const SERIALS: usize = 16;

/// Why a token opens nothing. For the log and the tests, never told a client.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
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
    /// The press is older than `PRESS_LIFE`.
    Old,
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
    used: bool,
}

/// The person's presses, as far as the tokens go: the last one only.
#[derive(Debug)]
pub struct Presses<C> {
    last: Option<Press<C>>,
    count: u64,
}

impl<C> Default for Presses<C> {
    fn default() -> Self {
        Self { last: None, count: 0 }
    }
}

impl<C: PartialEq> Presses<C> {
    /// The person pressed a key or a button, sent to no client so far. Every
    /// token made before opens nothing from now on.
    pub fn pressed(&mut self, now: Instant) {
        self.count += 1;
        self.last = Some(Press { number: self.count, to: None, serials: Vec::new(), at: now, used: false });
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
                p.serials.remove(1);
            }
            p.serials.push(serial);
        }
    }

    /// The person took the input back (the way out): no press counts.
    pub fn forget(&mut self) {
        self.last = None;
    }

    /// A client asks for a token and names `serial`: the press it stands for.
    pub fn request(&self, client: &C, serial: Option<u32>, answering: bool) -> Result<u64, Refusal> {
        let serial = serial.ok_or(Refusal::NoSerial)?;
        let p = self
            .last
            .as_ref()
            .filter(|p| p.to.as_ref() == Some(client) && p.serials.contains(&serial))
            .ok_or(Refusal::NotItsPress)?;
        if !answering {
            return Err(Refusal::NotAnswering);
        }
        Ok(p.number)
    }

    /// Whether that press is still the last one, and recent enough.
    pub fn stands(&self, press: u64, now: Instant, life: Duration) -> Result<(), Refusal> {
        let p = self.last.as_ref().filter(|p| p.number == press).ok_or(Refusal::PressedSince)?;
        if now.saturating_duration_since(p.at) > life { Err(Refusal::Old) } else { Ok(()) }
    }

    /// A token made for `press` (None: for none) is used. One press brings
    /// one window forward, however many tokens were made from it.
    pub fn spend(&mut self, press: Option<u64>, now: Instant, life: Duration) -> Result<u64, Refusal> {
        let press = press.ok_or(Refusal::Powerless)?;
        self.stands(press, now, life)?;
        let p = self.last.as_mut().expect("it stands");
        if p.used {
            return Err(Refusal::Used);
        }
        p.used = true;
        Ok(press)
    }
}

/// The press a token was made for, in the library's record of the token.
struct Grant(Option<u64>);

/// A window that may come forward: from a good token, until it is shown and
/// no menu, move or held button has the input, or until the press no longer
/// stands.
struct Consent {
    surface: WlSurface,
    press: u64,
}

/// The compositor's side of the protocol.
pub struct Activation {
    state: XdgActivationState,
    pub presses: Presses<ClientId>,
    /// One, as only the last press counts.
    consent: Option<Consent>,
    /// `PRESS_LIFE`; shorter for the check, through a test-only variable.
    pub life: Duration,
}

impl Activation {
    pub fn new(dh: &smithay::reexports::wayland_server::DisplayHandle) -> Self {
        Self { state: XdgActivationState::new::<Comp>(dh), presses: Presses::default(), consent: None, life: PRESS_LIFE }
    }

    /// How many tokens are remembered (for the check).
    pub fn tokens(&self) -> usize {
        self.state.tokens().count()
    }

    /// Room for one more token of this client's. Returns whether one that
    /// opens nothing may be remembered too.
    fn make_room(&mut self, client: &ClientId) -> bool {
        self.state.retain_tokens(|_, d| d.timestamp.elapsed() < TOKEN_KEPT);
        let mut own: Vec<(Instant, XdgActivationToken)> =
            self.state.tokens().filter(|(_, d)| d.client_id.as_ref() == Some(client)).map(|(t, d)| (d.timestamp, t.clone())).collect();
        own.sort_by_key(|(at, _)| *at);
        let over = (own.len() + 1).saturating_sub(TOKENS_A_CLIENT);
        for (_, t) in own.into_iter().take(over) {
            self.state.remove_token(&t);
        }
        self.tokens() < TOKENS
    }
}

impl Comp {
    /// The window of a good token, once it is shown and nothing holds the
    /// input: raised, with the keyboard. From the request itself, and from
    /// the loop's pass while it waits. Never from inside a grab.
    pub fn activation_follow(&mut self) {
        let Some(c) = &self.activation.consent else { return };
        let shown = self.window_for_surface(&c.surface).filter(|w| self.space.element_location(w).is_some());
        if let Err(why) = self.activation.presses.stands(c.press, Instant::now(), self.activation.life) {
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
        let grabbed = self.seat.get_keyboard().is_some_and(|k| k.is_grabbed()) || self.seat.get_pointer().is_some_and(|p| p.is_grabbed());
        let Some(w) = shown.filter(|_| !grabbed) else { return };
        let press = c.press;
        self.activation.consent = None;
        tracing::debug!("window {}: comes forward, asked for by the person's press {press}", win_id(&w));
        self.focus_window(&w);
        self.pointer_recheck = true;
    }

    /// The window asks for attention: its app wanted it forward and the
    /// person did not ask for it. Nothing moves. Until it has the keyboard,
    /// or is no longer shown.
    fn ask_attention(&mut self, w: &Window, why: Refusal) {
        let focused = self.seat.get_keyboard().and_then(|k| k.current_focus()).and_then(|f| self.window_of(&f));
        if focused.as_ref() == Some(w) || self.space.element_location(w).is_none() {
            return;
        }
        if let Some(d) = w.user_data().get::<std::cell::RefCell<WinData>>()
            && !std::mem::replace(&mut d.borrow_mut().attention, true)
        {
            tracing::debug!("window {}: asks for attention (its token opens nothing: {why:?})", win_id(w));
        }
    }
}

impl XdgActivationHandler for Comp {
    fn activation_state(&mut self) -> &mut XdgActivationState {
        &mut self.activation.state
    }

    fn token_created(&mut self, _token: XdgActivationToken, data: XdgActivationTokenData) -> bool {
        let Some(client) = data.client_id.clone() else { return false };
        let serial = data.serial.as_ref().filter(|(_, seat)| Seat::<Self>::from_resource(seat).is_some()).map(|(s, _)| u32::from(*s));
        let press = self.activation.presses.request(&client, serial, !self.client_stuck(&client));
        match press {
            Ok(n) => tracing::debug!("a token for the person's press {n}, to {client:?}"),
            Err(why) => tracing::debug!("a token that opens nothing, to {client:?}: {why:?}"),
        }
        data.user_data.insert_if_missing_threadsafe(|| Grant(press.ok()));
        self.activation.make_room(&client) || press.is_ok()
    }

    fn request_activation(&mut self, _token: XdgActivationToken, data: XdgActivationTokenData, surface: WlSurface) {
        let press = data.user_data.get::<Grant>().and_then(|g| g.0);
        match self.activation.presses.spend(press, Instant::now(), self.activation.life) {
            Ok(press) => {
                self.activation.consent = Some(Consent { surface, press });
                self.activation_follow();
            }
            Err(why) => {
                if let Some(w) = self.window_for_surface(&surface) {
                    self.ask_attention(&w, why);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The strip, a mail app and an editor.
    const STRIP: u32 = 1;
    const MAIL: u32 = 2;
    const LIFE: Duration = PRESS_LIFE;

    /// A press sent to `to` with `serial`.
    fn press(p: &mut Presses<u32>, to: u32, serial: u32, now: Instant) {
        p.pressed(now);
        p.sent(to, serial);
    }

    #[test]
    fn a_press_gives_its_client_one_window_forward() {
        let (mut p, t) = (Presses::default(), Instant::now());
        press(&mut p, STRIP, 7, t);
        let n = p.request(&STRIP, Some(7), true);
        assert_eq!(n, Ok(1));
        assert_eq!(p.spend(n.ok(), t, LIFE), Ok(1));
    }

    #[test]
    fn the_release_and_the_modifiers_after_a_press_name_it_too() {
        let (mut p, t) = (Presses::default(), Instant::now());
        press(&mut p, STRIP, 7, t);
        p.followed(&STRIP, 8);
        p.followed(&STRIP, 9);
        for s in [7, 8, 9] {
            assert_eq!(p.request(&STRIP, Some(s), true), Ok(1), "serial {s}");
        }
        // However many follow, the press's own serial stays.
        for s in 10..100 {
            p.followed(&STRIP, s);
        }
        assert_eq!(p.request(&STRIP, Some(7), true), Ok(1));
        assert_eq!(p.request(&STRIP, Some(99), true), Ok(1));
        assert!(p.last.as_ref().unwrap().serials.len() <= SERIALS);
    }

    #[test]
    fn a_request_must_name_a_press_of_its_own_client() {
        let (mut p, t) = (Presses::default(), Instant::now());
        // Before any press.
        assert_eq!(p.request(&STRIP, Some(1), true), Err(Refusal::NotItsPress));
        press(&mut p, STRIP, 7, t);
        assert_eq!(p.request(&STRIP, None, true), Err(Refusal::NoSerial));
        assert_eq!(p.request(&STRIP, Some(6), true), Err(Refusal::NotItsPress), "a made-up serial, or a focus event's");
        assert_eq!(p.request(&MAIL, Some(7), true), Err(Refusal::NotItsPress), "another client's serial");
        assert_eq!(p.request(&STRIP, Some(7), false), Err(Refusal::NotAnswering));
    }

    #[test]
    fn a_release_sent_to_another_client_names_nothing() {
        let (mut p, t) = (Presses::default(), Instant::now());
        press(&mut p, STRIP, 7, t);
        p.followed(&MAIL, 8);
        assert_eq!(p.request(&MAIL, Some(8), true), Err(Refusal::NotItsPress));
        assert_eq!(p.request(&STRIP, Some(8), true), Err(Refusal::NotItsPress));
    }

    #[test]
    fn a_press_the_compositor_kept_gives_nobody_a_token() {
        let (mut p, t) = (Presses::default(), Instant::now());
        press(&mut p, MAIL, 7, t);
        let before = p.request(&MAIL, Some(7), true).ok();
        // On a frame, or the desktop: sent to nobody. Its release, or a
        // modifier's, may still reach a client.
        p.pressed(t);
        p.followed(&MAIL, 8);
        assert_eq!(p.request(&MAIL, Some(8), true), Err(Refusal::NotItsPress));
        assert_eq!(p.request(&MAIL, Some(7), true), Err(Refusal::NotItsPress));
        assert_eq!(p.spend(before, t, LIFE), Err(Refusal::PressedSince));
    }

    #[test]
    fn the_way_out_forgets_the_press_and_what_follows_it() {
        let (mut p, t) = (Presses::default(), Instant::now());
        press(&mut p, MAIL, 7, t);
        let before = p.request(&MAIL, Some(7), true).ok();
        p.forget();
        p.followed(&MAIL, 8);
        assert_eq!(p.request(&MAIL, Some(8), true), Err(Refusal::NotItsPress));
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
            let n = p.request(&STRIP, Some(7), true).ok();
            press(&mut p, to, 8, t);
            assert_eq!(p.spend(n, t, LIFE), Err(Refusal::PressedSince), "the next press went to {to}");
        }
    }

    #[test]
    fn one_press_brings_one_window_forward() {
        let (mut p, t) = (Presses::default(), Instant::now());
        press(&mut p, STRIP, 7, t);
        let (a, b) = (p.request(&STRIP, Some(7), true).ok(), p.request(&STRIP, Some(7), true).ok());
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
        let n = p.request(&STRIP, Some(7), true).ok();
        let (at_the_end, past) = (t + Duration::from_secs(10), t + Duration::from_millis(10_001));
        assert_eq!(p.stands(1, at_the_end, LIFE), Ok(()));
        assert_eq!(p.stands(1, past, LIFE), Err(Refusal::Old));
        assert_eq!(p.spend(n, past, LIFE), Err(Refusal::Old));
        // Refused, it was not used up.
        assert_eq!(p.spend(n, at_the_end, LIFE), Ok(1));
    }

    #[test]
    fn a_token_made_for_no_press_opens_nothing() {
        let (mut p, t) = (Presses::default(), Instant::now());
        press(&mut p, STRIP, 7, t);
        assert_eq!(p.spend(None, t, LIFE), Err(Refusal::Powerless));
    }
}
