//! A window's mode (T263; docs/window-frames.md, "Fullscreen and maximize:
//! the window's mode"): normal, maximized or fullscreen, with one saved
//! place and size. All of its handling is here; the rest of the compositor
//! asks `mode_of`, `mode_clip` and `mode_backdrop`, and hands requests and
//! events to the `mode_*` functions.
//!
//! - **Only the compositor changes the mode**, at once, at a request it
//!   grants or at a person's act (the zoom button, the modifier drag). The
//!   configure that follows carries the mode's states and size. Every
//!   request is answered with one configure, as xdg-shell has it, also one
//!   that changes nothing (then nothing moves and nothing is redrawn).
//! - **Nothing is decided at a commit.** The client's acknowledge and commit
//!   only decide when its buffer's size follows; until then a too-large
//!   buffer is cropped (`mode_clip`) and a fullscreen window's smaller one
//!   is centered on a black backdrop (`mode_backdrop`).
//! - **Saved** is written only on leaving `Normal`, from the window's
//!   geometry brought into range (`shape::geometry`), kept on the output.
//! - **Taken out**: a window the person takes out of fullscreen is `Normal`
//!   at once, and its client's fullscreen requests are refused (answered
//!   with a configure without the state) until the person next presses or
//!   types in one of that client's windows. The mark is the client's
//!   (`ClientMark`, on its connection, for the connection's life, also once
//!   its last window has gone): a new window of that client asking for
//!   fullscreen is mapped `Normal`.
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
    wayland::shell::xdg::ToplevelSurface,
};

use crate::state::{ClientState, Comp};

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
    /// Back in `Normal` from another mode: a buffer larger than this is
    /// drawn cropped to it, until one no larger is committed.
    crop: Option<Size<i32, Logical>>,
    /// The fullscreen backdrop's buffer (one id for the window's life, so
    /// that it is not redrawn each frame).
    backdrop: Option<SolidColorBuffer>,
}

fn with<T>(w: &Window, f: impl FnOnce(&mut WinMode) -> T) -> T {
    w.user_data().insert_if_missing(|| RefCell::new(WinMode::default()));
    f(&mut w.user_data().get::<RefCell<WinMode>>().unwrap().borrow_mut())
}

/// The taken-out mark of a client (on its `ClientState`).
#[derive(Default)]
pub struct ClientMark(AtomicBool);

fn client_mark(surface: &WlSurface) -> Option<bool> {
    let c = surface.client()?;
    Some(c.get_data::<ClientState>()?.mode_mark.0.load(Ordering::Relaxed))
}

fn set_client_mark(surface: &WlSurface, on: bool) {
    if let Some(d) = surface.client().as_ref().and_then(|c| c.get_data::<ClientState>()) {
        d.mode_mark.0.store(on, Ordering::Relaxed);
    }
}

/// A window's mode.
pub fn mode_of(w: &Window) -> Mode {
    with(w, |m| m.mode)
}

/// What the `windows` report says of a window's mode.
pub fn report(w: &Window) -> serde_json::Value {
    let taken_out = w.toplevel().and_then(|t| client_mark(t.wl_surface())).unwrap_or(false);
    with(w, |m| {
        serde_json::json!({
            "mode": m.mode.name(),
            "back_maximized": matches!(m.mode, Mode::Fullscreen { back_maximized: true }),
            "saved": m.saved.map(|r| [r.loc.x, r.loc.y, r.size.w, r.size.h]),
            "crop": m.crop.map(|s| [s.w, s.h]),
            "taken_out": taken_out,
        })
    })
}

impl Comp {
    /// A request from the client: granted by changing the mode, or not.
    pub fn mode_ask(&mut self, tl: &ToplevelSurface, ask: Ask) {
        let Some(w) = self.window_for_surface(tl.wl_surface()) else { return };
        let marked = client_mark(tl.wl_surface()).unwrap_or(false);
        let cur = mode_of(&w);
        let next = match (cur, ask) {
            (Mode::Normal | Mode::Maximized, Ask::Fullscreen) if marked => {
                // Refused: the person took this client's window out of
                // fullscreen and has not touched it since.
                tracing::info!("window {}: fullscreen refused (taken out by the person)", crate::state::win_id(&w));
                self.mode_apply(&w, tl, None);
                return;
            }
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
    /// modifier drag's first motion, later a reserved key), whether its
    /// client answers or not: `Normal` at once, at its saved size, kept
    /// under the pointer. Returns where it is put.
    pub fn mode_take_out(&mut self, w: &Window, pointer_at: Point<f64, Logical>) -> Point<i32, Logical> {
        let Some(loc) = self.space.element_location(w) else { return Default::default() };
        let Some(tl) = w.toplevel().cloned() else { return loc };
        let cur = mode_of(w);
        if cur == Mode::Normal {
            return loc;
        }
        let width = crate::shape::geometry(w).size.w;
        let size = self.mode_restore(w);
        with(w, |m| m.mode = Mode::Normal);
        if matches!(cur, Mode::Fullscreen { .. }) {
            set_client_mark(tl.wl_surface(), true);
            tracing::info!("window {}: taken out of fullscreen by the person", crate::state::win_id(w));
        }
        // Under the pointer: a server-framed window at the same proportion
        // across its width (a client framing itself keeps its corner).
        let mut at = loc;
        if let Some(s) = size.filter(|_| crate::decorations::decorated(&tl))
            && width > 0
        {
            let off = (pointer_at.x - loc.x as f64) * s.w as f64 / width as f64;
            at.x = (pointer_at.x - off).round() as i32;
        }
        self.mode_apply(w, &tl, size);
        self.space.relocate_element(w, at);
        at
    }

    /// Input the person gave reached this client: its mark goes.
    pub fn mode_input_reached(&mut self, surface: &WlSurface) {
        if client_mark(surface) == Some(true) {
            set_client_mark(surface, false);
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

    /// Where a window that maps goes, if its mode places it.
    pub fn mode_place_at_map(&self, w: &Window) -> Option<Point<i32, Logical>> {
        self.mode_place(w)
    }

    /// At the toplevel's commit: the buffer's size has followed, or not.
    /// The mode does not change; a crop that is no longer needed goes, and
    /// a fullscreen window stays centered on its backdrop.
    pub fn mode_commit(&mut self, w: &Window) {
        let size = crate::shape::geometry(w).size;
        let changed = with(w, |m| match m.crop {
            Some(c) if size.w <= c.w && size.h <= c.h => {
                m.crop = None;
                true
            }
            _ => false,
        });
        if let Some(at) = self.mode_place(w)
            && self.space.element_location(w).is_some_and(|l| l != at)
        {
            self.space.relocate_element(w, at);
            self.schedule_redraw();
        } else if changed {
            self.schedule_redraw();
        }
    }

    /// The usable area changed (a layer's exclusive zone): maximized
    /// windows fill it again.
    pub fn mode_refit(&mut self) {
        let windows: Vec<Window> = self.space.elements().filter(|w| mode_of(w) == Mode::Maximized).cloned().collect();
        for w in windows {
            let Some(tl) = w.toplevel().cloned() else { continue };
            let usable = self.zoomed_rect(&tl);
            if tl.with_pending_state(|s| s.size) != Some(usable.size) || self.space.element_location(&w) != Some(usable.loc) {
                self.mode_apply(&w, &tl, None);
            }
        }
    }

    /// The rectangle (global) a window's surfaces are drawn and hit in,
    /// when its mode cuts them: fullscreen to the output, maximized to the
    /// usable area, back in normal to the saved size until the client
    /// follows. None: not cut.
    pub fn mode_clip(&self, w: &Window) -> Option<Rectangle<i32, Logical>> {
        let loc = self.space.element_location(w)?;
        let content = Rectangle::new(loc, crate::shape::geometry(w).size);
        let (mode, crop) = with(w, |m| (m.mode, m.crop));
        let to = match mode {
            Mode::Fullscreen { .. } => self.output_rect(),
            Mode::Maximized => self.zoomed_rect(w.toplevel()?),
            Mode::Normal => Rectangle::new(loc, crop?),
        };
        // Only when something is cut.
        if to.contains_rect(content) {
            return None;
        }
        Some(content.intersection(to).unwrap_or(Rectangle::new(loc, Size::default())))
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
    /// cascade's).
    fn mode_place(&self, w: &Window) -> Option<Point<i32, Logical>> {
        match mode_of(w) {
            Mode::Normal => None,
            Mode::Maximized => Some(self.zoomed_rect(w.toplevel()?).loc),
            Mode::Fullscreen { .. } => {
                // Centered while smaller than the output, at its corner when
                // as large or larger (then cropped to it).
                let out = self.output_rect();
                let g = crate::shape::geometry(w).size;
                Some(Point::from((out.loc.x + ((out.size.w - g.w) / 2).max(0), out.loc.y + ((out.size.h - g.h) / 2).max(0))))
            }
        }
    }

    /// Saved: the window's place and size now, on leaving `Normal`.
    fn mode_save(&self, w: &Window) {
        let Some(loc) = self.space.element_location(w) else {
            with(w, |m| m.saved = None);
            return;
        };
        let r = self.on_output(Rectangle::new(loc, crate::shape::geometry(w).size));
        with(w, |m| m.saved = Some(r));
    }

    /// Back to `Normal`: to the saved place (consumed), cropped to the
    /// saved size until the client follows. Returns the size to configure.
    fn mode_restore(&mut self, w: &Window) -> Option<Size<i32, Logical>> {
        let saved = with(w, |m| m.saved.take());
        let r = match saved {
            Some(r) => r,
            // It never was Normal on the output (it mapped maximized or
            // fullscreen): two thirds of the usable area, centered.
            None => {
                let u = self.usable_rect();
                let s = Size::from(((u.size.w * 2 / 3).max(1), (u.size.h * 2 / 3).max(1)));
                Rectangle::new((u.loc.x + (u.size.w - s.w) / 2, u.loc.y + (u.size.h - s.h) / 2).into(), s)
            }
        };
        with(w, |m| m.crop = Some(r.size));
        if self.space.element_location(w).is_some() {
            self.space.relocate_element(w, r.loc);
        }
        Some(r.size)
    }

    /// A rectangle kept on the output: its size at most the output's, its
    /// place such that it is inside.
    fn on_output(&self, r: Rectangle<i32, Logical>) -> Rectangle<i32, Logical> {
        let out = self.usable_rect();
        let w = r.size.w.clamp(1, out.size.w.max(1));
        let h = r.size.h.clamp(1, out.size.h.max(1));
        let x = r.loc.x.clamp(out.loc.x, out.loc.x + out.size.w - w);
        let y = r.loc.y.clamp(out.loc.y, out.loc.y + out.size.h - h);
        Rectangle::new((x, y).into(), (w, h).into())
    }

    /// The answer to a request that changes nothing: xdg-shell has the
    /// compositor answer every one of these requests with a configure (it
    /// carries the states unchanged); nothing is moved or redrawn.
    fn mode_reply(&self, tl: &ToplevelSurface) {
        if tl.is_initial_configure_sent() {
            tl.send_configure();
        }
    }

    /// The configure for the mode (with `size` for `Normal`), and the place.
    fn mode_apply(&mut self, w: &Window, tl: &ToplevelSurface, size: Option<Size<i32, Logical>>) {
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
        if let Some(at) = self.mode_place(w)
            && self.space.element_location(w).is_some()
        {
            self.space.relocate_element(w, at);
        }
        if tl.is_initial_configure_sent() {
            tl.send_configure();
        }
        self.schedule_redraw();
    }
}
