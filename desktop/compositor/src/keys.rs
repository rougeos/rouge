//! Keys: what a key from the seat does and where its press went (T555), so that its release
//! goes the same way, and the repeat of a held key that no app was sent.

use smithay::{
    reexports::calloop::RegistrationToken,
    reexports::wayland_server::Resource,
    reexports::wayland_server::protocol::wl_surface::WlSurface,
    utils::{IsAlive, Logical, Point, Serial},
};

use crate::{
    activation::Stroke,
    password::Did,
    state::Comp,
};

/// Where a key's press went (T555): forwarded to the focused client, kept as
/// a VT switch, as a system key for the shell or as the launcher's, dropped while an app
/// opens (opening.rs), or the lock's: the key that locks, and any while it is
/// locked (lock.rs). Written at every press of the code, over what was there, and taken at its release, so that a
/// press and its release go the same way whatever changed between them (the
/// shell piece's state, a keyboard unplugged, a release that never came).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyFate {
    Forwarded,
    Vt,
    System(crate::feed::SystemKey),
    Launcher,
    Dropped,
    Locked,
    /// Kept for a typing method, which is asked about it (typing.rs).
    Typed,
    /// An arrow that moves a window (dock_move.rs).
    Moves,
}

/// The release of `code`, decided from where its press went (`fates`, whose
/// record of it is taken): whether it is kept too (its press was a VT key or
/// a system key), and whether the repeat of the key repeating (`repeating`)
/// ends with it. A release with no record (its press came before the
/// compositor started, or before the session's pause cleared the records)
/// goes to the client. A pure function, so that the rule the ordinary release
/// and the pause's releases share is tested alone (below).
fn release_decision(
    fates: &mut std::collections::HashMap<smithay::input::keyboard::Keycode, KeyFate>,
    repeating: Option<smithay::input::keyboard::Keycode>,
    code: smithay::input::keyboard::Keycode,
) -> (bool, bool) {
    match fates.remove(&code) {
        Some(KeyFate::Vt | KeyFate::Launcher | KeyFate::Dropped | KeyFate::Locked) => (true, false),
        Some(KeyFate::System(_) | KeyFate::Typed | KeyFate::Moves) => (true, repeating == Some(code)),
        Some(KeyFate::Forwarded) | None => (false, false),
    }
}

/// The modifiers in force as X's eight bits (Shift, Lock, Control, Mod1 to Mod5).
fn real_modifiers(xkb: &std::sync::Mutex<smithay::input::keyboard::Xkb>) -> u32 {
    use smithay::input::keyboard::xkb::STATE_MODS_EFFECTIVE;
    let xkb = xkb.lock().unwrap();
    // SAFETY: the state is not kept.
    unsafe { xkb.state() }.serialize_mods(STATE_MODS_EFFECTIVE) & 0xff
}

/// The keyboard's repeat, told to clients, and used for the system keys
/// kept for the shell (T555): the delay before a held key repeats, in
/// milliseconds, and the repeats a second.
pub const REPEAT_DELAY_MS: i32 = 600;

pub const REPEAT_RATE: i32 = 25;

/// The longest a held system key repeats, its release not come.
pub const REPEAT_LIMIT: std::time::Duration = std::time::Duration::from_secs(10);

/// What a held key that no app was sent does again.
#[derive(Clone, Copy)]
enum Repeats {
    System(crate::feed::SystemKey),
    Typed(crate::typing::Key),
    Moves(Point<i32, Logical>),
}

/// A held key's repeat: the key, its timer, and when it was pressed
/// (which press it is).
pub struct KeyRepeat {
    pub code: smithay::input::keyboard::Keycode,
    what: Repeats,
    pub token: RegistrationToken,
    pub since: std::time::Instant,
}

impl Comp {
    /// A key from the seat (the screen backend, or the check's test input):
    /// to the focused client, except Ctrl+Alt+F1..F12, which are kept and
    /// answered with the VT to switch to (0 for a kept release), and, while
    /// a piece of the shell says `keys = system`, the system keys (volume,
    /// the lights, the media keys: feed.rs), which are kept and sent on that
    /// piece's feed (answered 0). So are the desktops' keys (desktops.rs), and the launcher's, while a piece has
    /// the launcher (launcher.rs). Caps Lock goes to the client as any key;
    /// its state after the key goes on the feed. While the screen is locked
    /// (lock.rs) the VT keys and the system keys do as ever, and every other
    /// key is kept: it types the password. The key that locks is kept too.
    pub fn key_input(&mut self, code: smithay::input::keyboard::Keycode, state: smithay::backend::input::KeyState, time: smithay::backend::input::InputTime) {
        let field = self.typing_field();
        if self.typing.waits(crate::typing::Waiting::Key(code, state, time, field, std::time::Instant::now())) {
            self.typing.is_leaving |= state == smithay::backend::input::KeyState::Pressed && self.is_way_out(code);
            return;
        }
        self.key_is_done(code, state, time, field);
    }

    /// Whether this key's press leads away from what is typed: Escape, or one with Command, Control or Option,
    /// which that key's own press begins. For a key that waits: what is held is what will be held then.
    fn is_way_out(&mut self, code: smithay::input::keyboard::Keycode) -> bool {
        use smithay::input::keyboard::keysyms;
        let kb = self.seat.get_keyboard().unwrap();
        let mut keys = kb.pressed_keys();
        keys.retain(|held| !self.typing.lets_go(*held));
        kb.with_xkb_state(self, |context| {
            let xkb = context.xkb().lock().unwrap();
            // SAFETY: the state is not kept.
            let sym = |code| unsafe { xkb.state() }.key_get_one_sym(code).raw();
            let leads = |code| {
                matches!(
                    sym(code),
                    keysyms::KEY_Control_L | keysyms::KEY_Control_R | keysyms::KEY_Alt_L | keysyms::KEY_Alt_R | keysyms::KEY_Meta_L | keysyms::KEY_Meta_R | keysyms::KEY_Super_L | keysyms::KEY_Super_R
                )
            };
            sym(code) == keysyms::KEY_Escape || leads(code) || keys.iter().any(|held| leads(*held))
        })
    }

    /// `field`: the one that keys are written in as text now, if this one was typed there (typing.rs).
    pub fn key_is_done(
        &mut self,
        code: smithay::input::keyboard::Keycode,
        state: smithay::backend::input::KeyState,
        time: smithay::backend::input::InputTime,
        field: Option<u64>,
    ) {
        self.release_comes();
        if let Some(vt) = self.key_does(code, state, time, field).filter(|v| *v > 0) {
            self.change_vt(vt);
        }
    }

    /// Whether the seat is not to see this key (reader.rs); the reader is told it then.
    fn reader_takes_first(&mut self, code: smithay::input::keyboard::Keycode, pressed: bool, time: smithay::backend::input::InputTime, may_hear: bool, may_take: bool) -> bool {
        let kb = self.seat.get_keyboard().unwrap();
        let (first, sym, modifiers) = kb.with_xkb_state(self, |context| {
            let key = smithay::input::keyboard::KeysymHandle::new(context.xkb(), code);
            (key.raw_syms().first().map_or(0, |s| s.raw()), key.modified_sym(), real_modifiers(context.xkb()))
        });
        if !self.reader.takes_first(code.raw(), first, sym.raw(), modifiers, pressed, time.micros(), may_take) {
            return false;
        }
        if may_hear {
            self.reader.says(code.raw(), pressed, sym, modifiers, true);
        }
        true
    }

    fn key_does(
        &mut self,
        code: smithay::input::keyboard::Keycode,
        state: smithay::backend::input::KeyState,
        time: smithay::backend::input::InputTime,
        field: Option<u64>,
    ) -> Option<i32> {
        use smithay::input::keyboard::{FilterResult, keysyms};
        let pressed = state == smithay::backend::input::KeyState::Pressed;
        // The kernel's number of the key.
        let number = code.raw().saturating_sub(8);
        if !pressed {
            self.activation.presses.went_up(number, std::time::Instant::now());
            self.switcher_up(number);
        }
        // Before the key is routed: the bar is given the keyboard, and the key then goes to it
        // as any key, with a serial it can open its menu with.
        let is_kept_back = pressed && self.asking_keeps_key();
        if pressed {
            self.asking_hears_key();
        }
        let is_menu = pressed && !is_kept_back && self.is_menu_key(code);
        if is_menu {
            self.menu_key_pressed();
        }
        // The dock's key the same way; where the dock can not have the keyboard it is nobody's
        // (dock_keys.rs).
        let is_dock = pressed && !is_kept_back && self.is_dock_key(code);
        let is_for_dock = is_dock && !self.input_is_taken() && self.dock_key_pressed();
        // The panel that waits for its picture has this key.
        if pressed {
            self.launcher_turned();
        }
        self.keyboard_follow();
        // The screen reader's own modifier never reaches the seat (reader.rs).
        let may_hear = !self.keys_are_taken() && !is_kept_back;
        if !may_hear {
            self.reader.hushes();
        }
        // The press that only lights the screen, or that woke the computer (unused.rs).
        let is_waking = pressed && self.unused.takes_wake_key(time.micros());
        // (Not that one, nor one of a window moved from the dock.)
        let may_take = may_hear && !is_menu && !is_dock && !self.unused.only_lights && !is_waking && self.dock_move.is_none();
        if !self.reader.is_idle() && self.reader_takes_first(code, pressed, time, may_hear, may_take) {
            return None;
        }
        let waiting_goes = if pressed { self.waiting_key_goes(code) } else { None };
        let is_waiting = pressed && self.is_waiting_key(code);
        let kb = self.seat.get_keyboard().unwrap();
        let focus = kb.current_focus();
        let keyed = focus.as_ref().and_then(|f| f.client()).map(|c| c.id());
        let serial = smithay::utils::SERIAL_COUNTER.next_serial();
        // For a token (activation.rs): whether the key is a modifier, which
        // alone is no press of the person's. None for a key the seat absorbs
        // (one already held, on another keyboard say): no client is sent it.
        let mut modifier = None;
        // And whether it may be typing (`Presses::pressed`).
        let mut stroke = Stroke::Command;
        // What the launcher's key asks for.
        let mut launcher = None;
        let mut desktop = None;
        // What the key that switches apps asks (switcher.rs).
        let mut switch = None;
        // What it does to a window that is moved from the dock (dock_move.rs).
        let mut moves = None;
        // The typing method is switched (typing.rs), and whether by Control-Space.
        let mut turns = None;
        // The window that Alt-F4 is to close (shortcut_key.rs).
        let mut closes = None;
        // The one that Command-M minimizes (minimize.rs).
        let mut minimizes = None;
        // The window whose app Command-H hides, or with Option every other one (minimize.rs).
        let mut hides = None;
        // Where the key that goes to what waits leads (waiting_key.rs).
        let mut waiting = None;
        // An app opens, and nobody has the keyboard, or still the launcher it
        // was started from (opening.rs): this key is dropped, and whether it
        // was Escape.
        let is_dropping = self.is_opening() && focus.as_ref().is_none_or(|f| !f.alive() || self.launcher_holds(f));
        let mut dropped = None;
        // Escape, with no Command, Control or Option, ends the drag in
        // progress (drag.rs) and is nobody else's.
        let mut ends_drag = false;
        // Escape, with the keyboard in the dock and nothing open over it, gives it back.
        let mut leaves_dock = false;
        // Command-Escape (way_back.rs).
        let mut goes_back = false;
        let is_locked = self.lock.is_shut();
        // It is typed for a question for an administrator (administrator.rs), or on nothing while one stands and
        // for a moment after.
        let is_asked = self.asking.has_keys() || is_kept_back;
        // While one stands, also without the keys, none of them moves the keyboard, or a window.
        // A sign-in's desktop is arriving (lock.rs): open already, and no key is an app's yet.
        let is_arriving = self.lock.is_arriving();
        // Personal setup shows: no key of the desktop's does anything, and what is typed is its.
        let is_setup = self.personal_setup_in_front();
        let is_taken = is_locked || is_arriving || self.asking.has_input() || is_kept_back || is_setup;
        // A question stands and the keys are the app's all the same.
        let is_beside = !is_locked && !is_asked && self.asking.has_input();
        // The screen reader is to be turned on or off (reader_switch.rs).
        let mut switches_reader = false;
        // Control alone went down: what is said stops (voice.rs).
        let mut hushes = false;
        // The key that locks; and what a key did to the password.
        let mut is_lock = false;
        let mut typed = Did::Nothing;
        // A key that is written in a field as text, or that a typing method is asked about.
        let mut asked = None;
        // What a screen reader is told of this key, and whether the key is its own.
        let is_heard = may_hear && !self.reader.is_idle();
        let mut heard = None;
        let mut is_readers = false;
        let kept = kb.input::<i32, _>(self, code, state, serial, time, |data, held, keysym| {
            let code = keysym.raw_code();
            modifier = Some(keysym.raw_syms().first().is_some_and(|s| s.is_modifier_key()));
            if is_heard {
                heard = Some((keysym.modified_sym(), real_modifiers(keysym.xkb())));
            }
            if !pressed {
                // A release goes where its press went (`KeyFate`).
                return if data.release_is_kept(code) { FilterResult::Intercept(0) } else { FilterResult::Forward };
            }
            let sym = keysym.modified_sym().raw();
            stroke = Stroke::of(sym, held);
            // Who gets a system key is decided by the key's first-level
            // symbol: no modifier changes it (Shift+Play is XF86AudioPause on
            // the standard layouts, and still the bar's).
            let first = keysym.raw_syms().first().map(|s| s.raw());
            hushes = matches!(first, Some(keysyms::KEY_Control_L | keysyms::KEY_Control_R)) && !(held.alt || held.logo || held.shift);
            // A press on a dark screen only lights it (unused.rs): it runs no command, and at the
            // lock the first one is not typed (the next ones are, dark or not).
            // The screen reader's keys, before all but the terminals': also on a dark screen,
            // which whoever cannot see does not know of, and at the lock.
            let fate = if data.reader_switch.is_enabled() && crate::reader_switch::is_key(first, || crate::layout::letter_of(&keysym), held) {
                switches_reader = true;
                KeyFate::Dropped
            } else if let Some(key) = first.and_then(crate::feed::SystemKey::from_sym).filter(|&key| data.volume_takes(key)) {
                // Where nobody is signed in and the reader is on (volume.rs): as its keys, also on
                // a dark screen.
                KeyFate::System(key)
            } else if is_waking || data.unused.only_lights && !is_locked {
                KeyFate::Dropped
            } else if (keysyms::KEY_XF86Switch_VT_1..=keysyms::KEY_XF86Switch_VT_12).contains(&sym) {
                KeyFate::Vt
            } else if let Some(view) = crate::launcher::view_of_key(first, sym, held).filter(|_| !is_taken && data.dock_move.is_none() && data.launcher_key_kept()) {
                launcher = Some(view);
                KeyFate::Launcher
            } else if let Some(way) = crate::desktops::way_of_key(first, held).filter(|_| !is_taken) {
                desktop = Some(way);
                KeyFate::Dropped
            } else if let Some(key) = first.and_then(crate::feed::SystemKey::from_sym)
                && data.system_keys_kept()
            {
                KeyFate::System(key)
            } else if is_arriving && !crate::lock::is_key(|| crate::layout::letter_of(&keysym), held) {
                KeyFate::Dropped
            } else if (data.lock.is_shut() || data.asking.has_input()) && crate::typing::switch_of(first, held) == Some(true) && data.typing_may_switch() && !data.asking_awaits_pause() {
                // (Control-Space alone: the key 한/영 is for Korean, which is not there.)
                data.lock_program.any_key(None);
                turns = Some(true);
                KeyFate::Locked
            } else if is_locked || is_asked && !crate::lock::is_key(|| crate::layout::letter_of(&keysym), held) {
                let one = [keysym.modified_sym()];
                let xkb = keysym.xkb().lock().unwrap();
                // Several at once, on some layouts. Read in place: a copy of them
                // would stay behind in memory.
                // SAFETY: the state is not kept.
                let all = unsafe { xkb.state() }.key_get_syms(code);
                let syms = if all.len() > 1 { all } else { &one };
                typed = if is_locked { data.lock_key(syms, held) } else { data.asking_key(syms, held) };
                KeyFate::Locked
            } else if crate::lock::is_key(|| crate::layout::letter_of(&keysym), held) {
                is_lock = true;
                KeyFate::Locked
            } else if is_setup && crate::way_back::is_key(first, held) {
                goes_back = true;
                KeyFate::Dropped
            } else if is_dock && !is_for_dock
                || is_beside
                    && (is_menu
                        || is_waiting
                        || crate::desktops::way_of_key(first, held).is_some()
                        || crate::launcher::view_of_key(first, sym, held).is_some()
                        || crate::switcher::act_of(number, first, held, data.shortcut_key, data.switching()).is_some()
                        || crate::shortcut_key::closes(first, held, data.shortcut_key)
                        || crate::shortcut_key::quits_or_shuts(crate::layout::letter_of(&keysym), held)
                        || sym == keysyms::KEY_Escape && !(held.ctrl || held.alt || held.logo || held.shift) && focus.as_ref().is_some_and(|f| data.is_banners(f))
                        || crate::minimize::is_key(|| crate::layout::letter_of(&keysym), held)
                        || crate::minimize::hide_key(|| crate::layout::letter_of(&keysym), held).is_some())
            {
                // What would switch, close, minimize or hide is nobody's while it stands, and no app's either.
                KeyFate::Dropped
            } else if data.dock_move.is_some() {
                let act = crate::dock_move::act_of(sym, held);
                moves = Some(act);
                if matches!(act, crate::dock_move::Act::Step(_)) { KeyFate::Moves } else { KeyFate::Dropped }
            } else if let Some(act) = crate::switcher::act_of(number, first, held, data.shortcut_key, data.switching()).filter(|_| !is_setup) {
                switch = Some(act);
                KeyFate::Dropped
            } else if let Some(is_held) = crate::typing::switch_of(first, held).filter(|_| data.typing_may_switch()) {
                turns = Some(is_held);
                KeyFate::Dropped
            } else if !is_setup
                && crate::shortcut_key::closes(first, held, data.shortcut_key)
                && let Some(w) = focus.as_ref().and_then(|f| data.window_of(f))
            {
                closes = Some(w);
                KeyFate::Dropped
            } else if !is_setup
                && crate::minimize::is_key(|| crate::layout::letter_of(&keysym), held)
                && let Some(w) = focus.as_ref().and_then(|f| data.window_of(f))
            {
                minimizes = Some(w);
                KeyFate::Dropped
            } else if let Some(others) = crate::minimize::hide_key(|| crate::layout::letter_of(&keysym), held).filter(|_| !is_setup)
                && let Some(w) = focus.as_ref().and_then(|f| data.window_of(f))
            {
                hides = Some((w, others));
                KeyFate::Dropped
            } else if data.drag.is_some() && sym == keysyms::KEY_Escape && !(held.ctrl || held.alt || held.logo) {
                ends_drag = true;
                KeyFate::Dropped
            } else if sym == keysyms::KEY_Escape && !(held.ctrl || held.alt || held.logo || held.shift) && data.dock_keys_in_front() {
                leaves_dock = true;
                KeyFate::Dropped
            } else if let Some(goes) = waiting_goes.filter(|_| !is_setup) {
                waiting = Some(goes);
                KeyFate::Dropped
            } else if sym == keysyms::KEY_Escape
                && !(held.ctrl || held.alt || held.logo || held.shift)
                && focus.as_ref().is_some_and(|f| data.is_banners(f))
            {
                waiting = Some(crate::waiting_key::Goes::Back);
                KeyFate::Dropped
            } else if is_heard
                && !is_menu
                && !is_dock
                && data.reader.takes(first.unwrap_or(0), sym, real_modifiers(keysym.xkb()), modifier == Some(true))
            {
                is_readers = true;
                KeyFate::Dropped
            } else if is_dropping && modifier == Some(false) {
                dropped = Some(sym == keysyms::KEY_Escape);
                KeyFate::Dropped
            } else if modifier == Some(false) && field.is_some() && !(held.ctrl || held.alt || held.logo) {
                asked = Some(crate::typing::Key { code, sym: keysym.modified_sym(), time, is_shifted: held.shift, is_caps: held.caps_lock, is_of_list: false });
                KeyFate::Typed
            } else {
                if modifier == Some(false) {
                    data.typing_breaks_off();
                }
                KeyFate::Forwarded
            };
            // Every press writes where it went, over whatever an earlier press
            // of the code left (a release that never came).
            data.key_fates.insert(code, fate);
            if data.key_repeat.as_ref().is_some_and(|r| r.code == code || (modifier == Some(false) && matches!(r.what, Repeats::Typed(_)))) {
                data.key_repeat_stop();
            }
            match fate {
                KeyFate::Vt => FilterResult::Intercept((sym - keysyms::KEY_XF86Switch_VT_1 + 1) as i32),
                KeyFate::System(key) => {
                    if data.system_key(key, false) {
                        data.key_repeat_start(code, Repeats::System(key));
                    } else {
                        // No feed took it: no repeat of a press nobody saw.
                        data.key_repeat_stop();
                    }
                    FilterResult::Intercept(0)
                }
                KeyFate::Launcher | KeyFate::Dropped | KeyFate::Locked | KeyFate::Typed | KeyFate::Moves => FilterResult::Intercept(0),
                KeyFate::Forwarded => {
                    if modifier == Some(false)
                        && let Some(c) = &keyed
                    {
                        data.copy_again(c);
                    }
                    // Before the key goes: what it is to be read with.
                    if modifier == Some(false)
                        && let Some(client) = focus.as_ref().and_then(|f| f.client())
                    {
                        data.translate_key(&client, code, crate::layout::letter_of(&keysym), *held);
                    }
                    FilterResult::Forward
                }
            }
        });
        // A key that the desktop keeps for itself leads out of the app, and gives the pointer
        // back first. (The volume's and its like, and what is typed through a method, do not.)
        if pressed && matches!(self.key_fates.get(&code), Some(KeyFate::Vt | KeyFate::Launcher | KeyFate::Dropped | KeyFate::Locked | KeyFate::Moves)) {
            self.hold_leaves();
        }
        if let Some((sym, modifiers)) = heard {
            self.reader.says(code.raw(), pressed, sym, modifiers, is_readers);
        }
        if hushes {
            self.voice_hush();
        }
        if switches_reader {
            self.reader_switch_toggle();
            // (The keys alone: reader_kept.rs.)
            self.reader_kept_tells(self.reader_switch.wish());
        }
        // (Before its window is pinged for the press: one ping serves both.)
        if pressed && kept.is_none() && modifier == Some(false) && field.is_some() {
            self.typing_app_reads();
        }
        // A key that went to the focused client, and only such a key, pings
        // its window and is remembered for its client: a kept key gives no
        // client a serial of input to present, nor a ping to time.
        if pressed && kept.is_none() {
            self.key_went(code, serial, focus.as_ref());
        } else if !pressed
            && kept.is_none()
            && let Some(press) = self.key_presses.remove(&code)
        {
            if self.key_releases.len() >= 16 {
                self.key_releases.pop_front();
            }
            self.key_releases.push_back((serial, press));
        }
        // A key that is not a modifier is the person's last press, sent to
        // the focused client or to none (a VT switch, the launcher's key); a
        // system key is none (the volume says nothing of where the person is),
        // nor is a key dropped while an app opens: it went nowhere. Nor is
        // any key under the lock, also one that goes to another terminal.
        // A modifier or a release names the press before it.
        let to = keyed.filter(|_| kept.is_none() && modifier.is_some());
        // The first press of a choice of app or window is the person's, as the launcher's key is.
        let is_switch = self.switching().is_none() && matches!(switch, Some(crate::switcher::Act::Tab(..) | crate::switcher::Act::Window(..)));
        if pressed && modifier == Some(false) && !is_locked && (kept != Some(0) || launcher.is_some() || is_switch || asked.is_some()) {
            let now = std::time::Instant::now();
            self.activation.presses.pressed(now, crate::launched::step_now(), stroke);
            if let Some(c) = to {
                self.activation.presses.sent(c.clone(), serial.into());
                self.activation.presses.went_down(c, number, now);
                if let Some(focus) = kb.current_focus() {
                    self.question_pressed(&focus);
                    self.memory_pressed(&focus);
                }
            }
            self.question_press_look();
            if launcher.is_none() {
                self.opening_over("another press");
                self.launcher_forget();
            }
        } else if let Some(c) = to {
            self.activation.presses.followed(&c, serial.into());
        }
        // The library tells of the modifiers with a key only, and this one is
        // kept: one pressed under the lock and let go after it (lock.rs).
        if !pressed && kept.is_some() && modifier == Some(true) {
            kb.advertise_modifier_state(self);
        }
        let caps = kb.modifier_state().caps_lock;
        self.feed_caps_lock(caps);
        match dropped {
            Some(true) => self.opening_over("Escape"),
            Some(false) => self.opening_typed(),
            None => {}
        }
        if ends_drag {
            self.drag_escape();
        }
        if leaves_dock {
            self.dock_keys_leave();
        }
        if goes_back {
            self.way_back();
        }
        if is_asked {
            self.asking_typed(typed);
        } else {
            self.lock_typed(typed);
        }
        // Last: they may move the keyboard, which the next key then follows.
        if let Some(view) = launcher {
            self.switcher_cancel();
            self.launcher_key(view, time);
        }
        if let Some(act) = switch {
            self.switcher_act(act, number);
        }
        match moves {
            Some(crate::dock_move::Act::Step(by)) => {
                self.dock_move_step(by);
                self.key_repeat_start(code, Repeats::Moves(by));
            }
            Some(crate::dock_move::Act::PutDown) => self.dock_move_ends(),
            Some(crate::dock_move::Act::PutBack) => self.dock_move_back(),
            Some(crate::dock_move::Act::Nothing) | None => {}
        }
        if let Some(is_held) = turns {
            self.typing_switches(is_held);
        }
        let held = kb.modifier_state();
        self.switcher_modifiers(&held);
        self.typing.is_choosing &= held.ctrl;
        self.typing.has_lit = held.ctrl && (self.typing.has_lit || self.unused.only_lights || is_waking);
        // (A window held by a dialog is not closed, as by its button.)
        if let Some(w) = closes
            && self.holder(&w).is_none()
        {
            self.close_asked(&w);
        }
        if let Some(w) = minimizes {
            self.minimize(&w);
        }
        if let Some((w, others)) = hides {
            self.hide_app(&w, others);
        }
        if let Some(goes) = waiting {
            self.waiting_key(goes);
        }
        if let Some(way) = desktop {
            self.switcher_cancel();
            self.step_desktop(self.pointer_screen(), way);
        }
        // Where nothing could open it again it is not locked, and the log says so. The key leads to
        // the desktop all the same: a picture of a locked screen, which an app can draw over the
        // whole screen, never stands after it.
        if is_lock && self.lock_order("the key").is_err() {
            self.take_out();
        }
        if let (Some(field), Some(key)) = (field, asked) {
            // (Its repeat first: where the method can't be asked, what waited is done inside the second call,
            // and this key's release may be in it.)
            self.key_repeat_start(code, Repeats::Typed(key));
            self.typing_key(field, key);
        }
        // Last of all: the library has told of the modifiers by now.
        self.translate_sync();
        kept
    }

    /// A key's press went to the focused client.
    fn key_went(&mut self, code: smithay::input::keyboard::Keycode, serial: Serial, focus: Option<&WlSurface>) {
        // An app may read a scroll otherwise with it held (a zoom).
        self.glide_end();
        if let Some(w) = focus.and_then(|f| self.window_of(f)) {
            self.ping_window(&w);
        }
        self.note_input(serial, focus);
        self.key_presses.insert(code, serial);
    }

    /// A key that is held and was kept for a typing method goes to the focused client after all, as a
    /// key, and so will its release.
    pub fn key_goes_on(&mut self, key: crate::typing::Key) {
        self.keyboard_follow();
        let kb = self.seat.get_keyboard().unwrap();
        let focus = kb.current_focus();
        let client = focus.as_ref().and_then(|f| f.client()).map(|c| c.id());
        if let Some(c) = &client {
            self.copy_again(c);
        }
        let serial = smithay::utils::SERIAL_COUNTER.next_serial();
        self.key_fates.insert(key.code, KeyFate::Forwarded);
        // The app repeats it.
        if self.key_repeat.as_ref().is_some_and(|r| r.code == key.code) {
            self.key_repeat_stop();
        }
        kb.input_forward(self, key.code, smithay::backend::input::KeyState::Pressed, serial, key.time, false);
        self.typing_app_reads();
        self.key_went(key.code, serial, focus.as_ref());
        if let Some(c) = client {
            self.activation.presses.sent(c.clone(), serial.into());
            self.activation.presses.went_down(c, key.code.raw().saturating_sub(8), std::time::Instant::now());
        }
    }

    /// The release of `code`: whether its press was kept (a VT key, a system
    /// key, the launcher's, one dropped while an app opens, the Escape that
    /// ended a drag, any while the screen was locked), so that the release is not forwarded either; a
    /// system key's repeat ends with it. One decision for the ordinary release
    /// and for the releases made when the session pauses (udev.rs). A key held
    /// as the screen was locked counts as one pressed under the lock
    /// (`Comp::held_ends`).
    pub fn release_is_kept(&mut self, code: smithay::input::keyboard::Keycode) -> bool {
        let repeating = self.key_repeat.as_ref().map(|r| r.code);
        let (kept, stop) = release_decision(&mut self.key_fates, repeating, code);
        if stop {
            self.key_repeat_stop();
        }
        kept
    }

    /// Whether the system keys are kept from clients now: a piece that takes
    /// them runs with its feed open, or is between two starts (its first
    /// included). One left stopped, or running with its feed closed, gives
    /// them back to the focused client.
    pub fn system_keys_kept(&mut self) -> bool {
        // One piece has the keys (pieces.rs).
        let Some(i) = self.shell.iter().position(|p| p.keys) else { return false };
        let p = &self.shell[i];
        !p.stopped && (!p.is_running() || self.feed_is_open(i))
    }

    /// A system key that the compositor kept: for the volume here (volume.rs), or told to the piece
    /// that has the keys (feed.rs). True when somebody took it.
    fn system_key(&mut self, key: crate::feed::SystemKey, repeat: bool) -> bool {
        if self.volume_takes(key) {
            self.volume_key(key);
            return true;
        }
        self.feed_key(key, repeat)
    }

    /// A system key was pressed and told: if it is a level, it steps again
    /// after the keyboard's delay, then at its rate, while it is held; a press
    /// of another system key ends the repeat of the one before. It also ends
    /// when the feed that was told goes, when a keyboard is unplugged, and
    /// after `repeat_limit` (10 s: a level's whole range is about 4 s of
    /// repeats), in one line of the log: a release that never comes (a sleep
    /// with no pause of the session) cannot make it repeat for ever.
    /// So does a key that is held for a typing method.
    fn key_repeat_start(&mut self, code: smithay::input::keyboard::Keycode, what: Repeats) {
        use smithay::reexports::calloop::timer::{TimeoutAction, Timer};
        self.key_repeat_stop();
        if matches!(&what, Repeats::System(key) if !key.repeats()) {
            return;
        }
        let delay = std::time::Duration::from_millis(REPEAT_DELAY_MS as u64);
        let every = std::time::Duration::from_millis(1000 / REPEAT_RATE as u64);
        let since = std::time::Instant::now();
        let t = self.handle.insert_source(Timer::from_duration(delay), move |_, _, state: &mut Comp| {
            // Ours still (the same press), or it ends.
            if !state.key_repeat.as_ref().is_some_and(|r| r.code == code && r.since == since)
                || !matches!(state.key_fates.get(&code), Some(KeyFate::System(_) | KeyFate::Typed | KeyFate::Moves))
            {
                return TimeoutAction::Drop;
            }
            // Taken while it runs: what it calls may end it, and this source
            // is not removed from inside its own callback.
            let r = state.key_repeat.take();
            if since.elapsed() > state.repeat_limit {
                tracing::warn!("a key held for more than {} s: its repeat ends (its release did not come)", state.repeat_limit.as_secs_f32());
                return TimeoutAction::Drop;
            }
            let goes_on = match what {
                Repeats::System(key) => state.system_key(key, true),
                Repeats::Typed(key) => state.typing_repeats(key),
                Repeats::Moves(by) => state.dock_move_step(by),
            };
            if !goes_on {
                return TimeoutAction::Drop;
            }
            state.key_repeat = r;
            TimeoutAction::ToDuration(every)
        });
        match t {
            Ok(token) => self.key_repeat = Some(KeyRepeat { code, what, token, since }),
            Err(e) => tracing::warn!("a held key cannot repeat: {e}"),
        }
    }

    /// The held system key's repeat ends (its release, another system key,
    /// its feed gone, a keyboard unplugged, the session leaving the VT).
    pub fn key_repeat_stop(&mut self) {
        if let Some(r) = self.key_repeat.take() {
            self.handle.remove(r.token);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::feed::SystemKey;
    use smithay::input::keyboard::Keycode;
    use std::collections::HashMap;

    /// A press: its record written over whatever was there, as `key_input`.
    fn press(fates: &mut HashMap<Keycode, KeyFate>, code: Keycode, fate: KeyFate) {
        fates.insert(code, fate);
    }

    #[test]
    fn a_kept_press_keeps_its_release_once_and_ends_its_repeat() {
        // T555, the outside readings' item 5: one rule for every release.
        let (vt, vol, mute, a) = (Keycode::new(67 + 8), Keycode::new(115 + 8), Keycode::new(113 + 8), Keycode::new(30 + 8));
        let (space, esc, b) = (Keycode::new(57 + 8), Keycode::new(1 + 8), Keycode::new(48 + 8));
        let mut fates = HashMap::new();
        press(&mut fates, vt, KeyFate::Vt);
        press(&mut fates, space, KeyFate::Launcher);
        press(&mut fates, esc, KeyFate::Dropped);
        press(&mut fates, b, KeyFate::Locked);
        press(&mut fates, vol, KeyFate::System(SystemKey::VolumeUp));
        press(&mut fates, mute, KeyFate::System(SystemKey::Mute));
        press(&mut fates, a, KeyFate::Forwarded);
        // A forwarded key goes to the client.
        assert_eq!(release_decision(&mut fates, Some(vol), a), (false, false));
        // A kept VT key: kept, no repeat touched.
        assert_eq!(release_decision(&mut fates, Some(vol), vt), (true, false));
        // So are the launcher's, one dropped while an app opened, and one of a
        // locked screen, also when it comes after the lock.
        assert_eq!(release_decision(&mut fates, Some(vol), space), (true, false));
        assert_eq!(release_decision(&mut fates, Some(vol), esc), (true, false));
        assert_eq!(release_decision(&mut fates, Some(vol), b), (true, false));
        // A system key that is not the one repeating: kept, the repeat goes on.
        assert_eq!(release_decision(&mut fates, Some(vol), mute), (true, false));
        // The repeating one: kept, and its repeat ends.
        assert_eq!(release_decision(&mut fates, Some(vol), vol), (true, true));
        // Each is forgotten: a second release of the same code, with no
        // record, is the client's.
        for code in [vt, vol, mute, space, esc, a] {
            assert_eq!(release_decision(&mut fates, None, code), (false, false));
        }
        assert!(fates.is_empty());
    }

    #[test]
    fn the_pause_releases_keep_what_was_kept_and_forward_the_rest() {
        // T555, item 5: the releases the session's pause sends for every held
        // key (udev.rs), through the same rule: a held VT key and a held
        // system key are not forwarded, an ordinary key is.
        let (vt, vol, a, b) = (Keycode::new(59 + 8), Keycode::new(225 + 8), Keycode::new(30 + 8), Keycode::new(48 + 8));
        let mut fates = HashMap::new();
        press(&mut fates, a, KeyFate::Forwarded);
        press(&mut fates, vt, KeyFate::Vt);
        press(&mut fates, vol, KeyFate::System(SystemKey::BrightnessUp));
        press(&mut fates, b, KeyFate::Forwarded);
        let held = [a, vt, vol, b];
        let forwarded: Vec<Keycode> = held.into_iter().filter(|&c| !release_decision(&mut fates, Some(vol), c).0).collect();
        assert_eq!(forwarded, [a, b]);
    }

    #[test]
    fn a_stale_kept_record_does_not_swallow_a_later_forwarded_release() {
        // T555, the second reading (a): a kept press whose release never came
        // (its keyboard unplugged, a release lost); the bar then gives the
        // keys back, and the same key is pressed again and forwarded. Its
        // release is the client's: the second press wrote over the first.
        let vol = Keycode::new(115 + 8);
        let mut fates = HashMap::new();
        press(&mut fates, vol, KeyFate::System(SystemKey::VolumeUp));
        press(&mut fates, vol, KeyFate::Forwarded);
        assert_eq!(release_decision(&mut fates, None, vol), (false, false));
        assert!(fates.is_empty());
    }

    #[test]
    fn a_forwarded_press_keeps_its_release_forwarded_when_the_bar_takes_the_keys_back() {
        // (b): the press went to the client while no piece had the keys; the
        // bar starts (or opens its feed) before the release. The release is
        // the client's, whatever the bar's state now.
        let vol = Keycode::new(114 + 8);
        let mut fates = HashMap::new();
        press(&mut fates, vol, KeyFate::Forwarded);
        assert_eq!(release_decision(&mut fates, None, vol), (false, false));
    }

    #[test]
    fn a_kept_press_keeps_its_release_kept_when_the_bar_stops() {
        // (c): the press was the bar's; the bar is left stopped before the
        // release. The release is still kept: the client never had the press.
        let vol = Keycode::new(115 + 8);
        let mut fates = HashMap::new();
        press(&mut fates, vol, KeyFate::System(SystemKey::VolumeUp));
        assert_eq!(release_decision(&mut fates, Some(vol), vol), (true, true));
    }

    #[test]
    fn one_code_has_one_record_whether_its_press_was_a_vt_switch_or_a_system_key() {
        // (d): a layout that puts a VT switch and a system key on one code.
        // The press decides (a VT switch first, by its modified symbol), and
        // its one record is what the release reads: a stale record of the
        // other kind is written over, never left behind.
        let code = Keycode::new(68 + 8);
        let mut fates = HashMap::new();
        press(&mut fates, code, KeyFate::System(SystemKey::BrightnessDown));
        press(&mut fates, code, KeyFate::Vt);
        // Kept, as a VT switch: the repeat of the earlier system press is
        // not touched by this release (key_input stopped it at the press).
        assert_eq!(release_decision(&mut fates, Some(code), code), (true, false));
        assert!(fates.is_empty());
        press(&mut fates, code, KeyFate::Vt);
        press(&mut fates, code, KeyFate::System(SystemKey::BrightnessDown));
        assert_eq!(release_decision(&mut fates, Some(code), code), (true, true));
        assert!(fates.is_empty());
    }
}
