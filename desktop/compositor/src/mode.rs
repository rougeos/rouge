//! A window's mode (T263; docs/window-frames.md, "Fullscreen and maximize:
//! the window's mode"): normal, maximized or fullscreen, with one saved
//! place and size. All of its handling is here; the rest of the compositor
//! asks `mode_of`, `mode_clip`, `mode_offset`, `mode_backdrop` and
//! `effective` (through `shape::geometry`), and hands requests and events to
//! the `mode_*` functions.
//!
//! - **Only the compositor changes the mode**, at once, at a request it
//!   grants or at a person's act (the zoom button, the checks' press). The
//!   configure that follows carries the mode's states and size. Every
//!   request is answered with one configure, as xdg-shell has it, also one
//!   that changes nothing (then nothing moves and nothing is redrawn).
//!   Before the initial configure, requests fold into it.
//! - **Nothing is decided or placed at a commit.** A fullscreen window is at
//!   the output's origin and a maximized one at the usable area's, whatever
//!   its buffer; a fullscreen window's smaller buffer is drawn and hit
//!   centered on its black backdrop by an offset (`mode_offset`). A commit
//!   only lifts a crop that is no longer needed (`mode_commit`).
//! - **The effective rectangle.** Back in `Normal` from another mode, until
//!   what the client has on screen fits the saved size, the window *is* the
//!   saved rectangle: its surfaces are drawn and hit only inside it
//!   (`mode_clip`, by their real bounding box), and everything else of the
//!   window (frame, bar, buttons, shadow, corners, controls, resize bands,
//!   the size a resize starts from, what is saved next) reads that size
//!   (`effective`, through `shape::geometry`). The crop lifts when the
//!   client's geometry is at most the saved size and its surfaces are within
//!   it and `SHADOW_ROOM` around it; a geometry alone never lifts it.
//! - **Saved** is written only on leaving `Normal`, from the effective
//!   rectangle brought onto the usable area, and brought onto it again when
//!   consumed.
//! - **Taking out** (`take_out`): whatever
//!   is under the pointer and whatever its mode, at the press, before any
//!   motion and whatever grab a client holds. It depends on no hit test and
//!   no mode: it dismisses the popups of the windows it touches, ends every
//!   grab on the seat, forgets every serial a popup grab could be asked
//!   with, brings every fullscreen window out, flags the windows it touches
//!   (those brought out, the keyboard's, the one under the pointer) and
//!   starts the quiet time. Nothing a client does before or after undoes
//!   it. The key that locks calls it where nothing can be locked. (The way back to
//!   the desktop, way_back.rs, does not: it puts windows away with their modes.)
//! - **After a take-out**, two small states (`Escape` on the toplevel,
//!   `Comp::last_take_out`): a flagged window is refused fullscreen (the
//!   reply alone, one log line per take-out), through unmap and map, until
//!   the person presses in it: a press the compositor itself hit-tests, at
//!   the press, onto the window's own surfaces inside its effective
//!   rectangle (not a popup, not the frame or backdrop, not read from the
//!   pointer's focus), and delivers there. Keys lift nothing. And for
//!   `QUIET` after any take-out, fullscreen goes only to a toplevel the
//!   person pressed in since: every other request, from any client, mapped
//!   or at its first map, is refused. The limits, stated in the design: an
//!   app that asks again after `QUIET` from a new window or a new
//!   connection is not stopped by this (it is ended with Force Quit); a
//!   normal window of the screen's size, transparent or not, covers what is
//!   under it like any window.
//! - Room for minimize: the mode is an enum; no variant for it yet.

use std::{
    cell::RefCell,
    time::{Duration, Instant},
};

use smithay::{
    backend::renderer::element::solid::SolidColorBuffer,
    desktop::Window,
    reexports::{
        wayland_protocols::xdg::shell::server::xdg_toplevel,
        wayland_server::{Resource, backend::ClientId, protocol::wl_surface::WlSurface},
    },
    utils::{Logical, Point, Rectangle, Serial, Size},
    wayland::{
        compositor::with_states,
        shell::xdg::{PopupSurface, ToplevelSurface, XdgPopupSurfaceData, XdgToplevelSurfaceData},
    },
};

use crate::{screens::ScreenId, state::Comp};

/// How far outside its geometry an app's own shadow may reach while its
/// window still counts as fitting the saved size (logical points). GTK 4
/// with libadwaita draws a client-side window's shadow as `0 0 14px 5px`
/// (about 19 points: the 5-point spread and the blur's reach) and keeps 20
/// transparent points around a tiled window; GTK 3's Adwaita reaches about
/// as far. 32 leaves them room.
pub const SHADOW_ROOM: i32 = 32;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Mode {
    #[default]
    Normal,
    Maximized,
    /// `back_maximized`: where leaving fullscreen goes.
    Fullscreen { back_maximized: bool },
}

impl Mode {
    pub fn name(self) -> &'static str {
        match self {
            Mode::Normal => "normal",
            Mode::Maximized => "maximized",
            Mode::Fullscreen { .. } => "fullscreen",
        }
    }
}

/// What a client asks for (xdg_toplevel's requests).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ask {
    Fullscreen,
    Unfullscreen,
    Maximize,
    Unmaximize,
}

/// Kept on the window (its user data): dies with the toplevel.
#[derive(Default)]
struct WinMode {
    mode: Mode,
    /// The place and size it had in `Normal`, and the usable area it had them
    /// in, written on leaving it.
    saved: Option<(Rectangle<i32, Logical>, Rectangle<i32, Logical>)>,
    /// Back in `Normal` from another mode: the window is this size (its
    /// effective rectangle) until the client has reached the restore's
    /// configure and what it has fits it. Read only in `Normal`
    /// (`crop_of`); cleared on entering another mode and when the person
    /// starts a resize.
    crop: Option<Crop>,
    /// The fullscreen backdrop's buffer (one id for the window's life, so
    /// that it is not redrawn each frame).
    backdrop: Option<SolidColorBuffer>,
}

#[derive(Clone, Copy)]
struct Crop {
    size: Size<i32, Logical>,
    /// The restore's configure: no commit before the client acknowledged
    /// it lifts the crop.
    until: Awaited,
}

/// A configure a client must have acknowledged before its commit counts as
/// following it: its serial; or, while it is held back by the bound of 64
/// (`configure`), the one owed, whose serial is known once it is sent; or
/// nothing to wait for (the initial configure not yet sent).
#[derive(Clone, Copy, Debug)]
pub enum Awaited {
    Serial(Serial),
    Held,
    Nothing,
}

impl Awaited {
    /// What `configure` returned for a toplevel.
    pub fn from_sent(tl: &ToplevelSurface, sent: Option<Serial>) -> Self {
        match sent {
            Some(s) => Awaited::Serial(s),
            None if owed(tl, |o| o.get()) => Awaited::Held,
            None => Awaited::Nothing,
        }
    }

    /// Whether the toplevel's last acknowledgement reaches it. A held one
    /// that has gone since becomes the serial of the last configure sent
    /// (that one, or a later one: waiting for it is waiting longer).
    pub fn reached(&mut self, tl: &ToplevelSurface) -> bool {
        // Acknowledged by the commit that is being taken up, which a held one (ready.rs) is
        // later than the acknowledgment.
        let acked = drawn_serial(tl);
        let last = with_states(tl.wl_surface(), |s| {
            s.data_map.get::<XdgToplevelSurfaceData>().and_then(|d| {
                d.lock().ok().and_then(|d| d.pending_configures().last().or(d.last_acked.as_ref()).map(|c| c.serial))
            })
        });
        if let Awaited::Held = *self {
            if owed(tl, |o| o.get()) {
                return false;
            }
            *self = last.map_or(Awaited::Nothing, Awaited::Serial);
        }
        match *self {
            Awaited::Serial(want) => acked.is_some_and(|a| a >= want),
            _ => true,
        }
    }
}

fn with<T>(w: &Window, f: impl FnOnce(&mut WinMode) -> T) -> T {
    w.user_data().insert_if_missing(|| RefCell::new(WinMode::default()));
    f(&mut w.user_data().get::<RefCell<WinMode>>().unwrap().borrow_mut())
}

/// How much of a window a move keeps on the output (`mode_reach`).
pub const MOVE_REACH: i64 = 40;

/// How long after the person takes a window out of fullscreen nothing but
/// a window they pressed in since may cover the screen.
pub const QUIET: Duration = Duration::from_secs(10);

/// What the person's take-outs left on a toplevel. Kept with its surface,
/// not the window: it lasts through unmap and map.
#[derive(Default)]
struct Escape {
    /// Taken out of fullscreen by the person, and not pressed in since.
    taken_out: bool,
    /// The last press the compositor hit-tested onto its content and
    /// delivered there.
    pressed: Option<Instant>,
    /// The take-out after which a refusal of it was logged.
    logged: Option<Instant>,
}

fn escape<T>(tl: &ToplevelSurface, f: impl FnOnce(&mut Escape) -> T) -> T {
    with_states(tl.wl_surface(), |s| {
        s.data_map.insert_if_missing(|| RefCell::new(Escape::default()));
        f(&mut s.data_map.get::<RefCell<Escape>>().unwrap().borrow_mut())
    })
}

/// A window's mode.
pub fn mode_of(w: &Window) -> Mode {
    with(w, |m| m.mode)
}

/// A window's effective geometry: its client's (`raw`, brought into range
/// by `shape::geometry`), or, while it is cropped, the saved size at the
/// same origin. The one place that says what size a window is.
pub fn effective(w: &Window, raw: Rectangle<i32, Logical>) -> Rectangle<i32, Logical> {
    match crop_of(w) {
        Some(c) => Rectangle::new(raw.loc, c),
        None => raw,
    }
}

/// The crop's size, read only while the window is `Normal`: the one place
/// that says whether a window is cropped.
fn crop_of(w: &Window) -> Option<Size<i32, Logical>> {
    with(w, |m| if m.mode == Mode::Normal { m.crop.map(|c| c.size) } else { None })
}

/// The place and size a window in another mode goes back to (its home at
/// a change of scale, T361), and the usable area it was in.
pub fn saved_of(w: &Window) -> Option<(Rectangle<i32, Logical>, Rectangle<i32, Logical>)> {
    with(w, |m| m.saved)
}

/// Its screen moved `by` points to the right: the place kept for it goes with it.
pub fn shift_saved(w: &Window, by: i32) {
    with(w, |m| {
        if let Some((r, area)) = &mut m.saved {
            r.loc.x += by;
            area.loc.x += by;
        }
    });
}

/// The person starts resizing the window: they have chosen a size, so a
/// crop no longer stands.
pub fn crop_clear(w: &Window) {
    with(w, |m| m.crop = None);
}

/// What the `windows` report says of a window's mode.
pub fn report(w: &Window) -> serde_json::Value {
    let taken_out = w.toplevel().is_some_and(|t| escape(t, |e| e.taken_out));
    let outstanding = w.toplevel().map_or(0, outstanding);
    with(w, |m| {
        serde_json::json!({
            "mode": m.mode.name(),
            "back_maximized": matches!(m.mode, Mode::Fullscreen { back_maximized: true }),
            "saved": m.saved.map(|(r, _)| [r.loc.x, r.loc.y, r.size.w, r.size.h]),
            "crop": if m.mode == Mode::Normal { m.crop.map(|c| [c.size.w, c.size.h]) } else { None },
            "taken_out": taken_out,
            "outstanding": outstanding,
        })
    })
}

/// How many configures a toplevel has been sent and not acknowledged.
pub(crate) fn outstanding(tl: &ToplevelSurface) -> usize {
    with_states(tl.wl_surface(), |s| {
        s.data_map.get::<XdgToplevelSurfaceData>().map_or(0, |d| d.lock().map_or(0, |d| d.pending_configures().len()))
    })
}

/// The configure that the toplevel's committed state answers. Its role's `last_acked` is what
/// the client has said last, which a commit that waits for its picture has not brought yet.
fn drawn_serial(tl: &ToplevelSurface) -> Option<Serial> {
    tl.with_cached_state(|s| s.last_acked.as_ref().map(|c| c.serial))
}

/// Whether an acknowledgment has not reached the committed state.
pub(crate) fn is_ack_waiting(tl: &ToplevelSurface) -> bool {
    let said = with_states(tl.wl_surface(), |s| {
        s.data_map.get::<XdgToplevelSurfaceData>().and_then(|d| d.lock().ok().and_then(|d| d.last_acked.as_ref().map(|c| c.serial)))
    });
    said != drawn_serial(tl)
}

/// The most configures a toplevel may have sent and not acknowledged.
/// Smithay keeps each one until it is acknowledged (`pending_configures`,
/// src/wayland/shell/xdg/mod.rs at the pin: pushed at every send, trimmed
/// only at an acknowledgement), so a client that reads and never
/// acknowledges would make that list grow without end.
pub const OUTSTANDING_MAX: usize = 64;

/// A configure held back (the toplevel had `OUTSTANDING_MAX` outstanding):
/// owed at its next acknowledgement, with the latest state.
#[derive(Default)]
struct ConfigureOwed(std::cell::Cell<bool>);

/// A toplevel's mapping or role is over (an unmap, the role's objects
/// destroyed): a configure held back for it is owed to nobody (Astra 13).
pub fn owed_forget(surface: &smithay::reexports::wayland_server::protocol::wl_surface::WlSurface) {
    with_states(surface, |s| {
        if let Some(o) = s.data_map.get::<ConfigureOwed>() {
            o.0.set(false);
        }
    });
}

fn owed(tl: &ToplevelSurface, f: impl FnOnce(&std::cell::Cell<bool>) -> bool) -> bool {
    with_states(tl.wl_surface(), |s| {
        s.data_map.insert_if_missing(ConfigureOwed::default);
        f(&s.data_map.get::<ConfigureOwed>().unwrap().0)
    })
}

/// The one way a configure goes to a toplevel after its initial one,
/// whoever causes it (a request, the mode, a resize, the focus, the
/// decoration): sent now (`changed_only`: only if its pending state
/// changed, as `send_pending_configure`), or, while `OUTSTANDING_MAX` are
/// outstanding or its app is paused (paused.rs), held: one owed configure,
/// not a queue, sent at the next acknowledgement, or as the app goes on,
/// with the state as it is then. The compositor's own record (mode, place,
/// drawing) never waits on this.
pub fn configure(tl: &ToplevelSurface, changed_only: bool) -> Option<smithay::utils::Serial> {
    if crate::paused::is_paused(tl.wl_surface()) || outstanding(tl) >= OUTSTANDING_MAX {
        if !changed_only || tl.has_pending_changes() {
            owed(tl, |o| {
                o.set(true);
                true
            });
        }
        return None;
    }
    if changed_only { tl.send_pending_configure() } else { Some(tl.send_configure()) }
}

/// A toplevel acknowledged a configure, or its app goes on: one held back goes now.
pub fn owed_goes(tl: &ToplevelSurface) {
    if owed(tl, |o| o.replace(false)) {
        configure(tl, false);
    }
}

/// A popup's reposition held back (`OUTSTANDING_MAX` of its configures
/// outstanding): the latest token, answered at its next acknowledgement.
#[derive(Default)]
struct RepositionOwed(std::cell::Cell<Option<u32>>);

fn popup_owed<T>(p: &PopupSurface, f: impl FnOnce(&std::cell::Cell<Option<u32>>) -> T) -> T {
    with_states(p.wl_surface(), |s| {
        s.data_map.insert_if_missing(RepositionOwed::default);
        f(&s.data_map.get::<RepositionOwed>().unwrap().0)
    })
}

/// xdg_popup.reposition answered (its place is already set): the
/// repositioned event and its configure now, or, while `OUTSTANDING_MAX`
/// of the popup's configures are outstanding, at its next acknowledgement
/// with the latest token (Smithay keeps each popup configure until it is
/// acknowledged, as a toplevel's).
pub fn popup_reposition(p: &PopupSurface, token: u32) {
    let outstanding = with_states(p.wl_surface(), |s| {
        s.data_map.get::<XdgPopupSurfaceData>().map_or(0, |d| d.lock().map_or(0, |d| d.pending_configures().len()))
    });
    if outstanding >= OUTSTANDING_MAX {
        popup_owed(p, |o| o.set(Some(token)));
        return;
    }
    p.send_repositioned(token);
}

/// A popup acknowledged a configure: a reposition held back goes now.
pub fn popup_acked(p: &PopupSurface) {
    if let Some(token) = popup_owed(p, |o| o.take()) {
        p.send_repositioned(token);
    }
}

/// `v` brought into `[lo, hi]`, `hi` raised to `lo` when it is below (an
/// empty area): never a panic.
fn clamp_to(v: i64, lo: i64, hi: i64) -> i32 {
    v.clamp(lo, hi.max(lo)).clamp(i32::MIN as i64, i32::MAX as i64) as i32
}

impl Comp {
    /// A request from the client: granted by changing the mode, or not.
    pub fn mode_ask(&mut self, tl: &ToplevelSurface, ask: Ask) {
        let Some(w) = self.window_for_surface(tl.wl_surface()) else { return };
        let cur = mode_of(&w);
        if ask == Ask::Fullscreen && self.fullscreen_refused(&w, tl) {
            // The reply alone: what the last configure carried, unchanged.
            if matches!(cur, Mode::Fullscreen { .. }) {
                // Never so (a take-out brings every fullscreen window out);
                // kept true here too.
                self.mode_demote(&w);
            } else {
                self.mode_reply(tl);
            }
            return;
        }
        // A mode change ends a move or a resize of the window first, before
        // the mode's own size and place are written (ruling 3).
        if matches!(
            (cur, ask),
            (Mode::Normal, Ask::Fullscreen | Ask::Maximize)
                | (Mode::Maximized, Ask::Fullscreen | Ask::Unmaximize)
                | (Mode::Fullscreen { .. }, Ask::Unfullscreen)
        ) {
            self.end_move_resize(&w);
        }
        let next = match (cur, ask) {
            (Mode::Normal, Ask::Fullscreen) => {
                self.mode_save(&w);
                Mode::Fullscreen { back_maximized: false }
            }
            (Mode::Normal, Ask::Maximize) => {
                self.mode_save(&w);
                Mode::Maximized
            }
            (Mode::Maximized, Ask::Fullscreen) => Mode::Fullscreen { back_maximized: true },
            (Mode::Maximized, Ask::Unmaximize) => {
                let size = self.mode_restore(&w);
                with(&w, |m| m.mode = Mode::Normal);
                self.mode_apply(&w, tl, size);
                return;
            }
            (Mode::Fullscreen { back_maximized }, Ask::Unfullscreen) => {
                if back_maximized {
                    Mode::Maximized
                } else {
                    let size = self.mode_restore(&w);
                    with(&w, |m| m.mode = Mode::Normal);
                    self.mode_apply(&w, tl, size);
                    return;
                }
            }
            (Mode::Fullscreen { .. }, Ask::Maximize) => {
                // Where leaving goes, nothing else.
                with(&w, |m| m.mode = Mode::Fullscreen { back_maximized: true });
                self.mode_reply(tl);
                return;
            }
            (Mode::Fullscreen { .. }, Ask::Unmaximize) => {
                with(&w, |m| m.mode = Mode::Fullscreen { back_maximized: false });
                self.mode_reply(tl);
                return;
            }
            // The state already held, or leaving one not held: nothing
            // changes, nothing moves.
            (Mode::Normal, Ask::Unfullscreen | Ask::Unmaximize)
            | (Mode::Maximized, Ask::Maximize | Ask::Unfullscreen)
            | (Mode::Fullscreen { .. }, Ask::Fullscreen) => {
                self.mode_reply(tl);
                return;
            }
        };
        with(&w, |m| {
            m.mode = next;
            m.crop = None;
        });
        self.mode_apply(&w, tl, None);
    }

    /// The check's test input: the quiet time after a take-out ends now.
    pub fn mode_quiet_over(&mut self) {
        self.last_take_out = None;
    }

    /// Whether fullscreen is refused to a toplevel now (logged once per
    /// toplevel and take-out): taken out by the person and not pressed in
    /// since; or, within `QUIET` of any take-out, not pressed in since it.
    fn fullscreen_refused(&self, w: &Window, tl: &ToplevelSurface) -> bool {
        let last = self.last_take_out;
        let (out, pressed) = escape(tl, |e| (e.taken_out, e.pressed));
        let why = if out {
            "the person took it out and has not pressed in it since"
        } else if let Some(t) = last
            && t.elapsed() < QUIET
            && pressed.is_none_or(|p| p < t)
        {
            "within ten seconds of a take-out, and not pressed in since"
        } else {
            return false;
        };
        if escape(tl, |e| std::mem::replace(&mut e.logged, last) != last) {
            tracing::info!("window {}: fullscreen refused ({why})", crate::state::win_id(w));
        }
        true
    }

    /// Every full screen window brought out: for the key that locks where
    /// nothing can be locked (`key_input`), and the checks' press
    /// (`test_take_out`). It depends on no hit test
    /// and on no window's mode, needs no motion, asks nothing of a client,
    /// and nothing a client did before or does after undoes it. In order:
    /// the popups of every window it touches are dismissed; every grab on
    /// the seat ends (a popup grab, our move or resize, a drag and drop,
    /// which is cancelled, not dropped); no serial from before it can start
    /// a popup grab; every fullscreen window is brought out (the one under
    /// the pointer under the pointer, at the same point of it; the others
    /// to where leaving goes); the windows it touches are flagged: those
    /// brought out, the keyboard's and the one under the pointer, whatever
    /// their mode; and the quiet time starts. One output, as today: with
    /// several, "every fullscreen window" becomes those on the output where
    /// it happened.
    pub fn take_out(&mut self) {
        self.take_out_with(true);
    }

    /// The way out with no window moved under the pointer (`moves_under` false): for the bar's button
    /// (full_screen_bar.rs), whose window goes back to where it was.
    pub fn take_out_with(&mut self, moves_under: bool) {
        self.hold_leaves();
        let pointer = self.seat.get_pointer().unwrap();
        let keyboard = self.seat.get_keyboard().unwrap();
        let at = pointer.current_location();
        let under = self.window_at(at);
        let keyed = keyboard.current_focus().and_then(|f| self.window_of(&f));
        let full: Vec<Window> = self
            .windows_in_sight()
            .chain(self.unmapped.iter())
            .filter(|o| matches!(mode_of(o), Mode::Fullscreen { .. }))
            .cloned()
            .collect();
        let mut touched = full.clone();
        for w in [under.clone(), keyed].into_iter().flatten() {
            if !touched.contains(&w) {
                touched.push(w);
            }
        }
        self.release_input(&touched, None);
        self.recent_input.clear();
        self.activation.presses.forget();
        self.opening_over("the way out");
        self.launcher_forget();
        for w in &full {
            if moves_under && under.as_ref() == Some(w) {
                self.mode_take_out(w, at);
            } else {
                self.mode_demote(w);
            }
        }
        self.last_take_out = Some(Instant::now());
        for w in &touched {
            if let Some(tl) = w.toplevel() {
                escape(tl, |e| e.taken_out = true);
                tracing::info!("window {}: taken out by the person", crate::state::win_id(w));
            }
        }
    }

    /// The person's input taken back from windows (the take-out; a client
    /// marked not answering, state.rs): their popups dismissed, then the
    /// pointer's and the keyboard's grabs ended: every grab (`client`
    /// None), or only those of that client (one it holds the keyboard's
    /// focus in, or a pointer grab started on one of its surfaces: a popup
    /// grab, a drag and drop, a move or resize it asked for; the
    /// compositor's own moves start on no surface and are kept). A drag and
    /// drop ended this way is cancelled. Never from inside a grab.
    pub fn release_input(&mut self, windows: &[Window], client: Option<&ClientId>) {
        use smithay::desktop::PopupManager;
        let pointer = self.seat.get_pointer().unwrap();
        let keyboard = self.seat.get_keyboard().unwrap();
        for w in windows {
            if let Some(tl) = w.toplevel() {
                let root = tl.wl_surface().clone();
                let popups: Vec<_> = PopupManager::popups_for_surface(&root).map(|(p, _)| p).collect();
                for p in popups {
                    tracing::debug!(target: "rouge_compositor::popup_grab", "popup of window {} dismissed: input taken back", crate::state::win_id(w));
                    let _ = PopupManager::dismiss_popup(&root, &p);
                }
            }
        }
        // A finished menu goes too: it is off `client_grab` (finished.rs).
        self.finished_goes();
        // Which grabs end: at the take-out, any; for a client, the one it
        // was given (`client_grab`), if it is still the pointer's or the
        // keyboard's (its serial says so). A grab's start data is not read:
        // a popup grab's has no focus, nor often a drag's.
        let (end_pointer, end_keyboard, root) = match client {
            None => (pointer.is_grabbed(), keyboard.is_grabbed(), None),
            Some(id) => match self.client_grab.as_ref().filter(|g| &g.client == id) {
                // (The pointer may have a drag begun from inside its menu.)
                Some(g) => (pointer.with_grab(|s, _| s).is_some_and(|s| s == g.serial || Some(s) == g.drag), keyboard.with_grab(|s, _| s) == Some(g.serial), g.popup_root.clone()),
                None => (false, false, None),
            },
        };
        let had = self.client_grab.as_ref().and_then(|g| g.had.clone());
        // Nor is the pointer kept for a press of theirs any longer.
        if self.held_press.as_ref().is_some_and(|h| client.is_none_or(|id| &h.client == id)) {
            self.held_press = None;
            self.pointer_recheck = true;
        }
        if client.is_none() || self.client_grab.as_ref().is_some_and(|g| Some(&g.client) == client) {
            // Its menus end as at the lock (`end_menus`), and not only on the screen.
            if let Some(mut menus) = self.client_grab.take().and_then(|g| g.popup) {
                let _ = menus.ungrab(smithay::desktop::PopupUngrabStrategy::All);
            }
        }
        if end_pointer {
            let time = smithay::backend::input::InputTime::now();
            // A move or resize grab clears `grab_window` itself as it ends
            // (grabs.rs, `unset`).
            pointer.unset_grab(self, smithay::utils::SERIAL_COUNTER.next_serial(), time);
        }
        if end_keyboard {
            keyboard.unset_grab(self);
            // The keyboard was on the popup (or on what is left of it): back
            // to its toplevel if that is a window on screen (keys still
            // reach the client, as designed), else on (T441).
            // Or it is on the root, where the pointer grab's end puts it, and
            // that is a bar, which never takes it (T879).
            if let Some(root) = root {
                let bar = self.layer_of(&root).is_some() && !self.layer_takes_keyboard(&root);
                let on_popup = keyboard.current_focus().is_some_and(|f| if f == root { bar } else { !f.is_alive() || f.client().map(|c| c.id()).as_ref() == client });
                if on_popup {
                    self.keyboard_after_menu(Some(root), had);
                }
            }
        }
    }

    /// The zoom button, or a double press on a bar: maximized, or back.
    pub fn mode_zoom(&mut self, w: &Window) {
        let Some(tl) = w.toplevel().cloned() else { return };
        match mode_of(w) {
            Mode::Normal => self.mode_ask(&tl, Ask::Maximize),
            Mode::Maximized => self.mode_ask(&tl, Ask::Unmaximize),
            Mode::Fullscreen { .. } => {}
        }
    }

    /// A window taken out of maximized or fullscreen, whether its client
    /// answers or not: `Normal` at once, at its saved size, under the
    /// pointer at the same proportion across what was shown, on the usable
    /// area with its bar reachable, and the point pressed on it. It flags
    /// nothing (`take_out` does). Returns where the window is.
    pub fn mode_take_out(&mut self, w: &Window, pointer_at: Point<f64, Logical>) -> Point<i32, Logical> {
        let screen = self.window_screen(w);
        let Some(loc) = self.space.element_location(w) else { return Default::default() };
        let Some(tl) = w.toplevel().cloned() else { return loc };
        let cur = mode_of(w);
        if cur == Mode::Normal {
            return loc;
        }
        let shown = match cur {
            Mode::Maximized => self.zoomed_rect(&tl),
            _ => self.output_rect(screen),
        };
        let size = self.mode_restore(w).unwrap_or_else(|| crate::shape::geometry(w).size);
        with(w, |m| m.mode = Mode::Normal);
        let frac = |p: f64, at: i32, len: i32| if len > 0 { ((p - at as f64) / len as f64).clamp(0.0, 1.0) } else { 0.5 };
        let x = pointer_at.x - frac(pointer_at.x, shown.loc.x, shown.size.w) * size.w as f64;
        let y = pointer_at.y - frac(pointer_at.y, shown.loc.y, shown.size.h) * size.h as f64;
        let u = self.usable_rect(screen);
        let bar = if crate::decorations::decorated(&tl) { crate::decorations::BAR as i64 } else { 0 };
        let (ux, uy, uw, uh) = (u.loc.x as i64, u.loc.y as i64, u.size.w as i64, u.size.h as i64);
        let at: Point<i32, Logical> = Point::from((
            clamp_to(x.round() as i64, ux, ux + uw - size.w as i64),
            clamp_to(y.round() as i64, uy + bar, uy + uh - size.h as i64),
        ));
        // And the point pressed is on the window (its bar included), so a
        // drag from it carries the window (ruling 5).
        let (px, py) = (pointer_at.x.floor() as i64, pointer_at.y.floor() as i64);
        let at = Point::from((
            clamp_to(at.x as i64, px - size.w as i64 + 1, px),
            clamp_to(at.y as i64, py - size.h as i64 + 1, py + bar),
        ));
        self.space.relocate_element(w, at);
        self.mode_apply(w, &tl, Some(size));
        at
    }

    /// A fullscreen grant withdrawn: where leaving goes (a window not yet
    /// shown: `Normal`, its size the client's choice).
    fn mode_demote(&mut self, w: &Window) {
        let Some(tl) = w.toplevel().cloned() else { return };
        let Mode::Fullscreen { back_maximized } = mode_of(w) else { return };
        self.end_move_resize(w);
        if self.space.element_location(w).is_none() {
            with(w, |m| {
                m.mode = Mode::Normal;
                m.saved = None;
                m.crop = None;
            });
            self.mode_apply(w, &tl, None);
        } else if back_maximized {
            with(w, |m| m.mode = Mode::Maximized);
            self.mode_apply(w, &tl, None);
        } else {
            let size = self.mode_restore(w);
            with(w, |m| m.mode = Mode::Normal);
            self.mode_apply(w, &tl, size);
        }
    }

    /// A press at `pos` that the compositor hit-tested, at the press, onto
    /// `hit` and delivered to it (button_input checks both): if `hit` is
    /// one of a window's own surfaces (not a popup) inside its effective
    /// rectangle, the window has been pressed in: its taken-out flag goes,
    /// and the quiet time no longer holds it.
    pub fn mode_press_delivered(&mut self, hit: &WlSurface, pos: Point<f64, Logical>) {
        if self.in_popup(hit) {
            return;
        }
        let Some(w) = self.window_of(hit) else { return };
        let Some(loc) = self.space.element_location(&w) else { return };
        let Some(tl) = w.toplevel() else { return };
        let r = Rectangle::new(loc, crate::shape::geometry(&w).size).to_f64();
        if r.contains(pos) {
            escape(tl, |e| {
                e.taken_out = false;
                e.pressed = Some(Instant::now());
            });
        }
    }

    /// The window was unmapped (a null buffer): `Normal`, nothing saved;
    /// placed again when it maps. Its taken-out flag stays.
    pub fn mode_unmapped(&mut self, w: &Window) {
        with(w, |m| *m = WinMode::default());
        if let Some(tl) = w.toplevel() {
            owed_forget(tl.wl_surface());
            tl.with_pending_state(|s| {
                s.states.unset(xdg_toplevel::State::Maximized);
                s.states.unset(xdg_toplevel::State::Fullscreen);
                s.size = None;
            });
        }
    }

    /// Where a window that maps goes, if its mode places it. A fullscreen
    /// grant that would be refused now is withdrawn first.
    pub fn mode_place_at_map(&mut self, w: &Window) -> Option<Point<i32, Logical>> {
        if matches!(mode_of(w), Mode::Fullscreen { .. })
            && let Some(tl) = w.toplevel().cloned()
            && self.fullscreen_refused(w, &tl)
        {
            self.mode_demote(w);
        }
        self.mode_place(w)
    }

    /// At the toplevel's commit: nothing is placed; a crop goes once what
    /// the client has fits the saved size: its geometry at most that size,
    /// and its surfaces' bounding box within it and `SHADOW_ROOM` around.
    pub fn mode_commit(&mut self, w: &Window) {
        let Some(tl) = w.toplevel() else { return };
        // A maximized window's committed frame may have changed (Astra 11).
        if mode_of(w) == Mode::Maximized
            && let Some(at) = self.mode_place(w)
            && self.space.element_location(w).is_some_and(|l| l != at)
        {
            self.space.relocate_element(w, at);
            self.pointer_moved = true;
            self.schedule_redraw();
        }
        let Some(mut crop) = with(w, |m| if m.mode == Mode::Normal { m.crop } else { None }) else { return };
        let reached = crop.until.reached(tl);
        with(w, |m| {
            if let Some(c) = m.crop.as_mut() {
                c.until = crop.until;
            }
        });
        if !reached {
            return;
        }
        let c = crop.size;
        let geo = crate::shape::own(w);
        let bbox = crate::shape::bbox(w);
        let rel = Rectangle::new(bbox.loc - geo.loc, bbox.size);
        let room = Rectangle::new(
            (-SHADOW_ROOM, -SHADOW_ROOM).into(),
            (c.w.saturating_add(2 * SHADOW_ROOM), c.h.saturating_add(2 * SHADOW_ROOM)).into(),
        );
        if geo.size.w <= c.w && geo.size.h <= c.h && room.contains_rect(rel) {
            with(w, |m| m.crop = None);
            self.schedule_redraw();
        }
    }

    /// The output or the usable area changed: maximized and fullscreen
    /// windows, mapped or waiting to map, fill theirs again. A configure is
    /// sent only when the size or states it carries change.
    pub fn mode_refit(&mut self) -> Vec<ToplevelSurface> {
        let mut sent = Vec::new();
        let windows: Vec<Window> = self.windows().chain(self.unmapped.iter()).filter(|w| mode_of(w) != Mode::Normal).cloned().collect();
        for w in windows {
            let Some(tl) = w.toplevel().cloned() else { continue };
            self.mode_set_pending(&w, &tl, None);
            if let Some(at) = self.mode_place(&w)
                && self.space.element_location(&w).is_some_and(|l| l != at)
            {
                self.space.relocate_element(&w, at);
                self.pointer_moved = true;
                self.schedule_redraw();
            }
            if tl.is_initial_configure_sent() && configure(&tl, true).is_some() {
                sent.push(tl);
            }
        }
        sent
    }

    /// The offset (logical) at which a window's surfaces are drawn and hit
    /// from its place: a fullscreen window's smaller buffer centered on the
    /// output; nothing otherwise. Every place that draws or hits a window's
    /// surfaces adds it.
    pub fn mode_offset(&self, w: &Window) -> Point<i32, Logical> {
        if !matches!(mode_of(w), Mode::Fullscreen { .. }) {
            return Point::default();
        }
        let out = self.output_rect(self.window_screen(w)).size;
        let g = crate::shape::own(w).size;
        Point::from((((out.w as i64 - g.w as i64) / 2).max(0) as i32, ((out.h as i64 - g.h as i64) / 2).max(0) as i32))
    }

    /// The rectangle (global) a window's surfaces are drawn and hit in,
    /// when its mode cuts them: fullscreen to the output, maximized to the
    /// usable area, a cropped window to its effective rectangle. By the
    /// surfaces' real bounding box, not their declared geometry. None: not
    /// cut.
    pub fn mode_clip(&self, w: &Window) -> Option<Rectangle<i32, Logical>> {
        let loc = self.space.drawn_location(w)?;
        let (mode, crop) = (mode_of(w), crop_of(w));
        let to = match mode {
            Mode::Fullscreen { .. } => self.output_rect(self.window_screen(w)),
            Mode::Maximized => {
                let mut to = self.zoomed_rect(w.toplevel()?);
                to.loc += self.space.slide(w);
                to
            }
            Mode::Normal => Rectangle::new(loc, crop?),
        };
        let geo = crate::shape::own(w);
        let bbox = crate::shape::bbox(w);
        let origin = loc - geo.loc + self.mode_offset(w);
        let content = Rectangle::new(origin + bbox.loc, bbox.size);
        if to.contains_rect(content) {
            return None;
        }
        Some(content.intersection(to).unwrap_or(Rectangle::new(to.loc, Size::default())))
    }

    /// A fullscreen window's black backdrop (global): the output, the
    /// window's own (a press there reaches no client).
    pub fn mode_backdrop(&self, w: &Window) -> Option<Rectangle<i32, Logical>> {
        let is_full = matches!(mode_of(w), Mode::Fullscreen { .. }) && self.space.element_location(w).is_some();
        // (It slides with its window.)
        is_full.then(|| {
            let mut out = self.output_rect(self.window_screen(w));
            out.loc += self.space.slide(w);
            out
        })
    }

    /// The backdrop's rectangle and buffer, for drawing.
    pub fn mode_backdrop_draw(&self, w: &Window) -> Option<(Rectangle<i32, Logical>, SolidColorBuffer)> {
        let r = self.mode_backdrop(w)?;
        let buf = with(w, |m| {
            let b = m.backdrop.get_or_insert_with(|| SolidColorBuffer::new(r.size, [0.0, 0.0, 0.0, 1.0]));
            b.resize(r.size);
            b.clone()
        });
        Some((r, buf))
    }

    /// Whether the front window is fullscreen, or a dialog that stands on one
    /// that is (T664): it is then above the top layer (below the overlay one).
    pub fn mode_front_fullscreen(&self, screen: ScreenId) -> bool {
        self.front_fullscreen(screen).is_some()
    }

    /// Whether `w` is on the screen and over the whole of it, wherever in the stack (scanout.rs).
    pub fn still_fullscreen(&self, w: &Window) -> bool {
        matches!(mode_of(w), Mode::Fullscreen { .. }) && self.windows_in_sight().any(|e| e == w)
    }

    /// The fullscreen window that is in front, or under the dialog in front.
    pub fn front_fullscreen(&self, screen: ScreenId) -> Option<Window> {
        let is_full = |w: &Window| matches!(mode_of(w), Mode::Fullscreen { .. });
        // (Asked at every pass: without one full screen there is no window to place.)
        if !self.windows_in_sight().any(is_full) {
            return None;
        }
        // Not of a pass's windows: asked outside one too.
        let front = self.windows_in_sight().rev().find(|w| self.window_screen(w) == screen)?;
        if is_full(front) {
            return Some(front.clone());
        }
        crate::dialogs::parents(front).find(is_full).filter(|w| self.stand_together(front, w))
    }

    /// The place the mode gives a window (None: the person's or the
    /// cascade's): the output's origin, or the usable area's.
    fn mode_place(&self, w: &Window) -> Option<Point<i32, Logical>> {
        match mode_of(w) {
            Mode::Normal => None,
            // Placed by the frame it has committed, which is what is drawn
            // and hit (Astra 11); its size is configured from the frame it
            // asked for (`zoomed_rect`).
            Mode::Maximized => {
                let u = self.usable_rect(self.window_screen(w));
                let bar = if crate::decorations::decorated(w.toplevel()?) { crate::decorations::BAR } else { 0 };
                Some(Point::from((u.loc.x, u.loc.y.saturating_add(bar))))
            }
            Mode::Fullscreen { .. } => Some(self.output_rect(self.window_screen(w)).loc),
        }
    }

    /// Saved: the window's effective rectangle now, on leaving `Normal`.
    fn mode_save(&self, w: &Window) {
        let screen = self.window_screen(w);
        let Some(loc) = self.space.element_location(w) else {
            with(w, |m| m.saved = None);
            return;
        };
        let size = crate::shape::geometry(w).size;
        crate::scale::home_left(w, size);
        let r = self.on_usable(w, Rectangle::new(loc, size));
        with(w, |m| m.saved = Some((r, self.usable_rect(screen))));
    }

    /// Back to `Normal`: to the saved place (consumed, brought onto the
    /// usable area as it is now), cropped to the saved size until the
    /// client follows. Returns the size to configure.
    fn mode_restore(&mut self, w: &Window) -> Option<Size<i32, Logical>> {
        let screen = self.window_screen(w);
        let saved = with(w, |m| m.saved.take());
        // A change of scale while it was in the mode kept the saved place
        // as its home (T361): fitted to the area as it is now.
        let home = self.home_restore(w);
        let r = match (home, saved) {
            (Some(r), _) => self.on_usable(w, r),
            (None, Some((r, _))) => self.on_usable(w, r),
            // It never was Normal on the output (it mapped maximized or
            // fullscreen): two thirds of the usable area, or its client's
            // smallest size, centered.
            (None, None) => {
                let u = self.usable_rect(screen);
                let (uw, uh) = (u.size.w as i64, u.size.h as i64);
                let min = Comp::smallest_of(w);
                let s = Size::from(((uw * 2 / 3).max(min.w as i64).max(1) as i32, (uh * 2 / 3).max(min.h as i64).max(1) as i32));
                self.on_usable(w, Rectangle::new(
                    (clamp_to(u.loc.x as i64 + (uw - s.w as i64) / 2, i32::MIN as i64, i32::MAX as i64), clamp_to(u.loc.y as i64 + (uh - s.h as i64) / 2, i32::MIN as i64, i32::MAX as i64)).into(),
                    s,
                ))
            }
        };
        // The restore's configure is not sent yet: `mode_apply` notes it.
        with(w, |m| m.crop = Some(Crop { size: r.size, until: Awaited::Nothing }));
        if self.space.element_location(w).is_some() {
            self.space.relocate_element(w, r.loc);
        }
        Some(r.size)
    }

    /// Where a move puts a window, kept reachable: at least `MOVE_REACH`
    /// points of it across on the output, and its top (its bar's, on a
    /// server frame) between the usable area's top and `MOVE_REACH` points
    /// above its bottom, so not behind the dock (ruling 5).
    pub fn mode_reach(&self, w: &Window, at: Point<i32, Logical>) -> Point<i32, Logical> {
        self.mode_reach_sized(w, at, crate::shape::geometry(w).size)
    }

    /// `mode_reach` for the window at `size` (the one it is being asked to
    /// take).
    pub fn mode_reach_sized(&self, w: &Window, at: Point<i32, Logical>, size: Size<i32, Logical>) -> Point<i32, Logical> {
        let screen = self.window_screen(w);
        let out = self.output_rect(screen);
        let u = self.place_area(screen);
        let bar = if w.toplevel().is_some_and(crate::decorations::decorated) { crate::decorations::BAR as i64 } else { 0 };
        let (ox, ow, uy, uh) = (out.loc.x as i64, out.size.w as i64, u.loc.y as i64, u.size.h as i64);
        Point::from((
            clamp_to(at.x as i64, ox + MOVE_REACH - size.w as i64, ox + ow - MOVE_REACH),
            clamp_to(at.y as i64, uy + bar, uy + uh - MOVE_REACH + bar),
        ))
    }

    /// A window whose top can no longer be pressed comes back, by as little as that takes (T122): its client
    /// took another size, or the menu bar or the dock came over it, on a screen that is the main one now or
    /// has another size. One that has not drawn yet what it was asked for is judged by that size. Not one
    /// that the person is resizing: the resize has its own bounds.
    pub(crate) fn reach_again(&mut self, w: &Window) {
        if mode_of(w) != Mode::Normal || w.toplevel().is_none_or(|t| crate::grabs::is_resizing(t.wl_surface())) {
            return;
        }
        let Some(at) = self.space.element_location(w) else { return };
        let size = crate::scale::asked_of(w).unwrap_or_else(|| crate::shape::geometry(w).size);
        let to = self.mode_reach_sized(w, at, size);
        if to != at {
            self.space.relocate_element(w, to);
            self.pointer_moved = true;
            self.schedule_redraw();
        }
    }

    /// A window's content rectangle kept on the usable area with a server
    /// frame's bar above it (Astra 16): its size at most the area's less the
    /// bar (at least one point), but no smaller than its client's smallest
    /// (T956), its place such that it and its bar are inside, or at the
    /// area's start on a side too long for it. An empty area gives its
    /// corner.
    fn on_usable(&self, window: &Window, r: Rectangle<i32, Logical>) -> Rectangle<i32, Logical> {
        let screen = self.window_screen(window);
        let u = self.usable_rect(screen);
        let min = Comp::smallest_of(window);
        let bar = bar_of(window).clamp(0, (u.size.h - 1).max(0)) as i64;
        let (ux, uy, uw, uh) = (u.loc.x as i64, u.loc.y as i64 + bar, u.size.w.max(1) as i64, (u.size.h as i64 - bar).max(1));
        let w = clamp_to(r.size.w as i64, 1, uw.max(min.w as i64));
        let h = clamp_to(r.size.h as i64, 1, uh.max(min.h as i64));
        let x = clamp_to(r.loc.x as i64, ux, ux + uw - w as i64);
        let y = clamp_to(r.loc.y as i64, uy, uy + uh - h as i64);
        Rectangle::new((x, y).into(), (w, h).into())
    }

    /// The answer to a request that changes nothing: xdg-shell has the
    /// compositor answer every one of these requests with a configure (it
    /// carries what the last one did, unchanged); nothing is moved or
    /// redrawn.
    fn mode_reply(&self, tl: &ToplevelSurface) {
        if tl.is_initial_configure_sent() {
            configure(tl, false);
        }
    }

    /// The states and size the mode gives, as the pending state (`size`
    /// for `Normal`).
    fn mode_set_pending(&self, w: &Window, tl: &ToplevelSurface, size: Option<Size<i32, Logical>>) {
        let screen = self.window_screen(w);
        let mode = mode_of(w);
        let size = match mode {
            Mode::Normal => size.map(|s| crate::app_scale::ask(tl, s)),
            Mode::Maximized => Some(crate::app_scale::ask_filling(tl, self.zoomed_rect(tl).size)),
            Mode::Fullscreen { .. } => Some(crate::app_scale::ask_filling(tl, self.output_rect(screen).size)),
        };
        tl.with_pending_state(|s| {
            s.size = size;
            match mode {
                Mode::Normal => {
                    s.states.unset(xdg_toplevel::State::Maximized);
                    s.states.unset(xdg_toplevel::State::Fullscreen);
                }
                Mode::Maximized => {
                    s.states.set(xdg_toplevel::State::Maximized);
                    s.states.unset(xdg_toplevel::State::Fullscreen);
                }
                Mode::Fullscreen { .. } => {
                    s.states.unset(xdg_toplevel::State::Maximized);
                    s.states.set(xdg_toplevel::State::Fullscreen);
                }
            }
        });
    }

    /// The configure for the mode (with `size` for `Normal`), and the place.
    fn mode_apply(&mut self, w: &Window, tl: &ToplevelSurface, size: Option<Size<i32, Logical>>) {
        self.mode_set_pending(w, tl, size);
        if let Some(at) = self.mode_place(w)
            && self.space.element_location(w).is_some()
        {
            self.space.relocate_element(w, at);
        }
        if tl.is_initial_configure_sent() {
            let sent = configure(tl, false);
            // Back in `Normal` with a crop: this is the restore's configure.
            if mode_of(w) == Mode::Normal {
                let until = Awaited::from_sent(tl, sent);
                with(w, |m| {
                    if let Some(c) = m.crop.as_mut() {
                        c.until = until;
                    }
                });
            }
        }
        self.dialogs_again(w);
        // (The dock does not offer to move one that is full screen.)
        self.dock_changed();
        // What is under a still pointer may have changed (state.rs,
        // `pointer_follow`).
        self.pointer_moved = true;
        self.schedule_redraw();
    }
}

/// The bar a window has or has asked for (a server frame's), in points: the
/// room kept above its content when it is put back on the usable area.
fn bar_of(w: &Window) -> i32 {
    let Some(tl) = w.toplevel() else { return 0 };
    if crate::decorations::decorated(tl) || crate::decorations::frame_asked(tl) { crate::decorations::BAR } else { 0 }
}
