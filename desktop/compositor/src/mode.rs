//! A window's mode (T263; docs/window-frames.md, "Fullscreen and maximize:
//! the window's mode"): normal, maximized or fullscreen, with one saved
//! place and size. All of its handling is here; the rest of the compositor
//! asks `mode_of`, `mode_clip`, `mode_offset`, `mode_backdrop` and
//! `effective` (through `shape::geometry`), and hands requests and events to
//! the `mode_*` functions.
//!
//! - **Only the compositor changes the mode**, at once, at a request it
//!   grants or at a person's act (the zoom button, the modifier drag). The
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
//! - **Taken out**: the person's act that begins on a fullscreen window
//!   (the modifier drag; later a reserved key) takes it out, whatever the
//!   client does between the press and the motion, and marks its client
//!   (`ClientMark`, on its connection, for the connection's life). Marking
//!   demotes every fullscreen grant of that client, mapped or waiting to
//!   map; while marked, its fullscreen requests are answered with the reply
//!   alone (one log line per mark). The mark lifts only on input delivered
//!   to one of the client's toplevels: a press the pointer gave to one of
//!   its window surfaces inside the effective rectangle (no grab holding the
//!   pointer, not a frame, not a layer, not a popup), or a key forwarded to
//!   it that is not a modifier.
//! - Room for minimize: the mode is an enum; no variant for it yet.

use std::{
    cell::RefCell,
    sync::atomic::{AtomicBool, Ordering},
};

use smithay::{
    backend::renderer::element::solid::SolidColorBuffer,
    desktop::Window,
    reexports::{
        wayland_protocols::xdg::shell::server::xdg_toplevel,
        wayland_server::{Resource, protocol::wl_surface::WlSurface},
    },
    utils::{Logical, Point, Rectangle, Size},
    wayland::{
        compositor::with_states,
        shell::xdg::{ToplevelSurface, XdgToplevelSurfaceData},
    },
};

use crate::state::{ClientState, Comp};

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
    /// The place and size it had in `Normal`, written on leaving it.
    saved: Option<Rectangle<i32, Logical>>,
    /// Back in `Normal` from another mode: the window is this size (its
    /// effective rectangle) until what its client has fits it.
    crop: Option<Size<i32, Logical>>,
    /// The fullscreen backdrop's buffer (one id for the window's life, so
    /// that it is not redrawn each frame).
    backdrop: Option<SolidColorBuffer>,
}

fn with<T>(w: &Window, f: impl FnOnce(&mut WinMode) -> T) -> T {
    w.user_data().insert_if_missing(|| RefCell::new(WinMode::default()));
    f(&mut w.user_data().get::<RefCell<WinMode>>().unwrap().borrow_mut())
}

/// The taken-out mark of a client (on its `ClientState`), and whether a
/// refusal was logged since it was set.
#[derive(Default)]
pub struct ClientMark {
    on: AtomicBool,
    logged: AtomicBool,
}

fn client_mark(surface: &WlSurface) -> bool {
    surface.client().and_then(|c| c.get_data::<ClientState>().map(|d| d.mode_mark.on.load(Ordering::Relaxed))).unwrap_or(false)
}

fn set_client_mark(surface: &WlSurface, on: bool) {
    if let Some(d) = surface.client().as_ref().and_then(|c| c.get_data::<ClientState>()) {
        d.mode_mark.on.store(on, Ordering::Relaxed);
        d.mode_mark.logged.store(false, Ordering::Relaxed);
    }
}

/// Whether this refusal is the first since the client was marked.
fn first_refusal(surface: &WlSurface) -> bool {
    surface
        .client()
        .and_then(|c| c.get_data::<ClientState>().map(|d| !d.mode_mark.logged.swap(true, Ordering::Relaxed)))
        .unwrap_or(false)
}

/// A window's mode.
pub fn mode_of(w: &Window) -> Mode {
    with(w, |m| m.mode)
}

/// A window's effective geometry: its client's (`raw`, brought into range
/// by `shape::geometry`), or, while it is cropped, the saved size at the
/// same origin. The one place that says what size a window is.
pub fn effective(w: &Window, raw: Rectangle<i32, Logical>) -> Rectangle<i32, Logical> {
    match with(w, |m| m.crop) {
        Some(c) => Rectangle::new(raw.loc, c),
        None => raw,
    }
}

/// What the `windows` report says of a window's mode.
pub fn report(w: &Window) -> serde_json::Value {
    let taken_out = w.toplevel().is_some_and(|t| client_mark(t.wl_surface()));
    let outstanding = w.toplevel().map_or(0, outstanding);
    with(w, |m| {
        serde_json::json!({
            "mode": m.mode.name(),
            "back_maximized": matches!(m.mode, Mode::Fullscreen { back_maximized: true }),
            "saved": m.saved.map(|r| [r.loc.x, r.loc.y, r.size.w, r.size.h]),
            "crop": m.crop.map(|s| [s.w, s.h]),
            "taken_out": taken_out,
            "outstanding": outstanding,
        })
    })
}

/// How many configures a toplevel has been sent and not acknowledged.
fn outstanding(tl: &ToplevelSurface) -> usize {
    with_states(tl.wl_surface(), |s| {
        s.data_map.get::<XdgToplevelSurfaceData>().map_or(0, |d| d.lock().map_or(0, |d| d.pending_configures().len()))
    })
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
/// outstanding, held: one owed configure, not a queue, sent at the next
/// acknowledgement with the state as it is then. The compositor's own
/// record (mode, place, drawing) never waits on this.
pub fn configure(tl: &ToplevelSurface, changed_only: bool) -> Option<smithay::utils::Serial> {
    if outstanding(tl) >= OUTSTANDING_MAX {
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

/// A toplevel acknowledged a configure: one held back goes now.
pub fn configure_acked(tl: &ToplevelSurface) {
    if owed(tl, |o| o.replace(false)) {
        configure(tl, false);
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
        if ask == Ask::Fullscreen && client_mark(tl.wl_surface()) {
            // Refused: the person took this client's window out of
            // fullscreen and has given it no input since. The reply alone:
            // what the last configure carried, unchanged.
            if first_refusal(tl.wl_surface()) {
                tracing::info!("window {}: fullscreen refused (its client was taken out by the person)", crate::state::win_id(&w));
            }
            if matches!(cur, Mode::Fullscreen { .. }) {
                // Never so (marking demotes every grant); kept true here too.
                self.mode_demote(&w);
            } else {
                self.mode_reply(tl);
            }
            return;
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
        with(&w, |m| m.mode = next);
        self.mode_apply(&w, tl, None);
    }

    /// The check's test input: the quiet time after a take-out ends now
    /// (none yet: the checks of rulings 1 and 2 come first).
    pub fn mode_quiet_over(&mut self) {}

    /// The zoom button, or a double press on a bar: maximized, or back.
    pub fn mode_zoom(&mut self, w: &Window) {
        let Some(tl) = w.toplevel().cloned() else { return };
        match mode_of(w) {
            Mode::Normal => self.mode_ask(&tl, Ask::Maximize),
            Mode::Maximized => self.mode_ask(&tl, Ask::Unmaximize),
            Mode::Fullscreen { .. } => {}
        }
    }

    /// The person takes a window out of maximized or fullscreen (the
    /// modifier drag when it acts, later a reserved key), whether its
    /// client answers or not: `Normal` at once, at its saved size, under the
    /// pointer at the same proportion across what was shown, on the usable
    /// area with its bar reachable. A client's own move request takes its
    /// window out too, unmarked. `by_person` and `began_fullscreen`: the
    /// person's act, begun on a fullscreen window: the client is marked
    /// even if it left fullscreen since. Returns where the window is.
    pub fn mode_take_out(&mut self, w: &Window, pointer_at: Point<f64, Logical>, by_person: bool, began_fullscreen: bool) -> Point<i32, Logical> {
        let Some(loc) = self.space.element_location(w) else { return Default::default() };
        let Some(tl) = w.toplevel().cloned() else { return loc };
        let cur = mode_of(w);
        let mark = by_person && (began_fullscreen || matches!(cur, Mode::Fullscreen { .. }));
        if cur == Mode::Normal {
            if mark {
                self.mode_mark(&tl);
            }
            return loc;
        }
        let shown = match cur {
            Mode::Maximized => self.zoomed_rect(&tl),
            _ => self.output_rect(),
        };
        let size = self.mode_restore(w).unwrap_or_else(|| crate::shape::geometry(w).size);
        with(w, |m| m.mode = Mode::Normal);
        let frac = |p: f64, at: i32, len: i32| if len > 0 { ((p - at as f64) / len as f64).clamp(0.0, 1.0) } else { 0.5 };
        let x = pointer_at.x - frac(pointer_at.x, shown.loc.x, shown.size.w) * size.w as f64;
        let y = pointer_at.y - frac(pointer_at.y, shown.loc.y, shown.size.h) * size.h as f64;
        let u = self.usable_rect();
        let bar = if crate::decorations::decorated(&tl) { crate::decorations::BAR as i64 } else { 0 };
        let (ux, uy, uw, uh) = (u.loc.x as i64, u.loc.y as i64, u.size.w as i64, u.size.h as i64);
        let at = Point::from((
            clamp_to(x.round() as i64, ux, ux + uw - size.w as i64),
            clamp_to(y.round() as i64, uy + bar, uy + uh - size.h as i64),
        ));
        self.mode_apply(w, &tl, Some(size));
        self.space.relocate_element(w, at);
        if mark {
            tracing::info!("window {}: taken out of fullscreen by the person", crate::state::win_id(w));
            self.mode_mark(&tl);
        }
        at
    }

    /// Mark a client taken out: every fullscreen grant of it is demoted,
    /// mapped or waiting to map.
    fn mode_mark(&mut self, tl: &ToplevelSurface) {
        set_client_mark(tl.wl_surface(), true);
        let Some(client) = tl.wl_surface().client() else { return };
        let granted: Vec<Window> = self
            .space
            .elements()
            .chain(self.unmapped.iter())
            .filter(|w| {
                w.toplevel().is_some_and(|t| t.wl_surface().client().is_some_and(|c| c == client))
                    && matches!(mode_of(w), Mode::Fullscreen { .. })
            })
            .cloned()
            .collect();
        for w in granted {
            self.mode_demote(&w);
        }
    }

    /// A fullscreen grant withdrawn: where leaving goes (a window not yet
    /// shown: `Normal`, its size the client's choice).
    fn mode_demote(&mut self, w: &Window) {
        let Some(tl) = w.toplevel().cloned() else { return };
        let Mode::Fullscreen { back_maximized } = mode_of(w) else { return };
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

    /// A press the pointer delivered (no grab held it) to `target` at
    /// `pos`: if it is one of a window's own surfaces (not a popup, not a
    /// layer) inside the window's effective rectangle, its client's mark
    /// goes.
    pub fn mode_press_delivered(&mut self, target: &WlSurface, pos: Point<f64, Logical>) {
        if !client_mark(target) || self.in_popup(target) {
            return;
        }
        let Some(w) = self.window_of(target) else { return };
        let Some(loc) = self.space.element_location(&w) else { return };
        let r = Rectangle::new(loc, crate::shape::geometry(&w).size).to_f64();
        if r.contains(pos) {
            set_client_mark(target, false);
        }
    }

    /// A key forwarded (not kept by the compositor, not a modifier) to the
    /// keyboard's focus: if that is a window's, its client's mark goes.
    pub fn mode_key_delivered(&mut self, focus: &WlSurface) {
        if client_mark(focus) && self.window_of(focus).is_some() && !self.in_popup(focus) {
            set_client_mark(focus, false);
        }
    }

    /// The window was unmapped (a null buffer): `Normal`, nothing saved;
    /// placed again when it maps. The client's mark stays.
    pub fn mode_unmapped(&mut self, w: &Window) {
        with(w, |m| *m = WinMode::default());
        if let Some(tl) = w.toplevel() {
            tl.with_pending_state(|s| {
                s.states.unset(xdg_toplevel::State::Maximized);
                s.states.unset(xdg_toplevel::State::Fullscreen);
                s.size = None;
            });
        }
    }

    /// Where a window that maps goes, if its mode places it. A fullscreen
    /// grant of a marked client is withdrawn first.
    pub fn mode_place_at_map(&mut self, w: &Window) -> Option<Point<i32, Logical>> {
        if matches!(mode_of(w), Mode::Fullscreen { .. }) && w.toplevel().is_some_and(|t| client_mark(t.wl_surface())) {
            self.mode_demote(w);
        }
        self.mode_place(w)
    }

    /// At the toplevel's commit: nothing is placed; a crop goes once what
    /// the client has fits the saved size: its geometry at most that size,
    /// and its surfaces' bounding box within it and `SHADOW_ROOM` around.
    pub fn mode_commit(&mut self, w: &Window) {
        let Some(c) = with(w, |m| m.crop) else { return };
        let geo = crate::shape::sane_rect(w.geometry());
        let bbox = crate::shape::sane_rect(w.bbox());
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
    pub fn mode_refit(&mut self) {
        let windows: Vec<Window> = self.space.elements().chain(self.unmapped.iter()).filter(|w| mode_of(w) != Mode::Normal).cloned().collect();
        for w in windows {
            let Some(tl) = w.toplevel().cloned() else { continue };
            self.mode_set_pending(&w, &tl, None);
            if let Some(at) = self.mode_place(&w)
                && self.space.element_location(&w).is_some_and(|l| l != at)
            {
                self.space.relocate_element(&w, at);
                self.schedule_redraw();
            }
            if tl.is_initial_configure_sent() {
                configure(&tl, true);
            }
        }
    }

    /// The offset (logical) at which a window's surfaces are drawn and hit
    /// from its place: a fullscreen window's smaller buffer centered on the
    /// output; nothing otherwise. Every place that draws or hits a window's
    /// surfaces adds it.
    pub fn mode_offset(&self, w: &Window) -> Point<i32, Logical> {
        if !matches!(mode_of(w), Mode::Fullscreen { .. }) {
            return Point::default();
        }
        let out = self.output_rect().size;
        let g = crate::shape::sane_rect(w.geometry()).size;
        Point::from((((out.w as i64 - g.w as i64) / 2).max(0) as i32, ((out.h as i64 - g.h as i64) / 2).max(0) as i32))
    }

    /// The rectangle (global) a window's surfaces are drawn and hit in,
    /// when its mode cuts them: fullscreen to the output, maximized to the
    /// usable area, a cropped window to its effective rectangle. By the
    /// surfaces' real bounding box, not their declared geometry. None: not
    /// cut.
    pub fn mode_clip(&self, w: &Window) -> Option<Rectangle<i32, Logical>> {
        let loc = self.space.element_location(w)?;
        let (mode, crop) = with(w, |m| (m.mode, m.crop));
        let to = match mode {
            Mode::Fullscreen { .. } => self.output_rect(),
            Mode::Maximized => self.zoomed_rect(w.toplevel()?),
            Mode::Normal => Rectangle::new(loc, crop?),
        };
        let geo = crate::shape::sane_rect(w.geometry());
        let bbox = crate::shape::sane_rect(w.bbox());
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
        (matches!(mode_of(w), Mode::Fullscreen { .. }) && self.space.element_location(w).is_some()).then(|| self.output_rect())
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

    /// Whether the front window is fullscreen: it is then above the top
    /// layer (below the overlay one).
    pub fn mode_front_fullscreen(&self) -> bool {
        self.space.elements().last().is_some_and(|w| matches!(mode_of(w), Mode::Fullscreen { .. }))
    }

    /// The place the mode gives a window (None: the person's or the
    /// cascade's): the output's origin, or the usable area's.
    fn mode_place(&self, w: &Window) -> Option<Point<i32, Logical>> {
        match mode_of(w) {
            Mode::Normal => None,
            Mode::Maximized => Some(self.zoomed_rect(w.toplevel()?).loc),
            Mode::Fullscreen { .. } => Some(self.output_rect().loc),
        }
    }

    /// Saved: the window's effective rectangle now, on leaving `Normal`.
    fn mode_save(&self, w: &Window) {
        let Some(loc) = self.space.element_location(w) else {
            with(w, |m| m.saved = None);
            return;
        };
        let r = self.on_usable(Rectangle::new(loc, crate::shape::geometry(w).size));
        with(w, |m| m.saved = Some(r));
    }

    /// Back to `Normal`: to the saved place (consumed, brought onto the
    /// usable area as it is now), cropped to the saved size until the
    /// client follows. Returns the size to configure.
    fn mode_restore(&mut self, w: &Window) -> Option<Size<i32, Logical>> {
        let saved = with(w, |m| m.saved.take());
        let r = match saved {
            Some(r) => self.on_usable(r),
            // It never was Normal on the output (it mapped maximized or
            // fullscreen): two thirds of the usable area, centered.
            None => {
                let u = self.usable_rect();
                let (uw, uh) = (u.size.w as i64, u.size.h as i64);
                let s = Size::from(((uw * 2 / 3).max(1) as i32, (uh * 2 / 3).max(1) as i32));
                self.on_usable(Rectangle::new(
                    (clamp_to(u.loc.x as i64 + (uw - s.w as i64) / 2, i32::MIN as i64, i32::MAX as i64), clamp_to(u.loc.y as i64 + (uh - s.h as i64) / 2, i32::MIN as i64, i32::MAX as i64)).into(),
                    s,
                ))
            }
        };
        with(w, |m| m.crop = Some(r.size));
        if self.space.element_location(w).is_some() {
            self.space.relocate_element(w, r.loc);
        }
        Some(r.size)
    }

    /// A rectangle kept on the usable area: its size at most the area's
    /// (at least one point), its place such that it is inside. An empty
    /// area gives its corner.
    fn on_usable(&self, r: Rectangle<i32, Logical>) -> Rectangle<i32, Logical> {
        let u = self.usable_rect();
        let (ux, uy, uw, uh) = (u.loc.x as i64, u.loc.y as i64, u.size.w.max(1) as i64, u.size.h.max(1) as i64);
        let w = clamp_to(r.size.w as i64, 1, uw);
        let h = clamp_to(r.size.h as i64, 1, uh);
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
        let mode = mode_of(w);
        let size = match mode {
            Mode::Normal => size,
            Mode::Maximized => Some(self.zoomed_rect(tl).size),
            Mode::Fullscreen { .. } => Some(self.output_rect().size),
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
            configure(tl, false);
        }
        self.schedule_redraw();
    }
}
