//! The dock while it hides (T780): off the screen until the pointer is at the screen's edge.
//!
//! - **Which one**: the surface that a piece's file names as its `dock` (dock.rs), along the bottom, while it
//!   keeps no room from the windows. That it keeps none is all that is said of it: the room and the hiding
//!   change with one commit of its, and the program is never asked.
//! - **Away** is out of sight and out of reach, and in the layer map all the same: it has its size, its scale
//!   and its buffer, its minimized windows stay in it (minimize.rs), and nothing starts for it to come. Its
//!   frame callbacks are those of any surface that is shown nowhere, one a second; but for a moment after its
//!   size or its scale changed, when it takes several to lie as the new one has it, they come as if it were
//!   seen (T2470). No timer runs and no frame is drawn for it: a pointer that moves is compared with the edge.
//!   Its program is told that the surface left the screen (`wl_surface.leave`), and that it is on it again
//!   (`enter`) with the first frame that has it: so a screen reader hears of its items that they are there and
//!   not showing (T2450).
//! - **It comes** as the pointer is in the last `EDGE` points of the screen, over its own width, with no
//!   button held. Its width is that of its input region. For one that is there already it comes as the button
//!   is let go.
//! - **It goes** `LEAVES` after the pointer has left it and what lies under it, if nothing calls it again by
//!   then. It stays while a popup of its is open and while it has the keyboard, and these two bring it too. The
//!   time does not begin while any button is held; one that goes down once it has begun changes nothing.
//! - **The piece's word** `{"dock":"look"}` brings it for `LOOK`: something is to be seen there that the person
//!   waits for (an app that could not open). It is heard once in `LOOK_EVERY`, and nothing is kept of one that
//!   comes while it cannot be shown.
//! - **Not over a full-screen window**, nor behind the lock: there it is away at once.
//! - **One that is on the screen as it begins to hide** is out, and goes as any other. One that is new is away
//!   from its first picture on: the session's start, a start of its program after an end, another main screen.
//! - **The movement** is the standard Move (kit/docs/motion.md), as the desktop's edge has it (edge.rs): turned
//!   round in the middle it goes on from the place and the speed it has. With reduced motion it is there at once.

use std::time::{Duration, Instant};

use smithay::{
    desktop::{LayerSurface, PopupManager, layer_map_for_output},
    output::Output,
    reexports::{
        calloop::{
            RegistrationToken,
            timer::{TimeoutAction, Timer},
        },
        wayland_server::{
            Resource,
            protocol::{wl_output::WlOutput, wl_surface::WlSurface},
        },
    },
    utils::{Logical, Point, Rectangle, Size},
    wayland::{
        compositor::{RectangleKind, SurfaceAttributes, with_states},
        shell::wlr_layer::{Anchor, ExclusiveZone},
    },
};

use crate::{
    launcher::{is_configured, is_of},
    render::FRAME_THROTTLE,
    screens::ScreenId,
    spring::{BACK, IN, Spring},
    state::{Comp, Edge, has_buffer},
};

/// The strip along the screen's bottom that calls it, in points.
const EDGE: f64 = 3.0;
/// What is seen over the part that takes the pointer: its shadow, in points.
const SHADOW: i32 = 12;
/// How long it stays after the pointer has left it, so that one that slips off it does not lose it.
const LEAVES: Duration = Duration::from_millis(300);
/// How long it stays for the piece's word, and how often that is heard at most.
const LOOK: Duration = Duration::from_secs(4);
const LOOK_EVERY: Duration = Duration::from_secs(10);
/// How long its program draws at the screen's pace while it is away, after another size or scale.
const SETTLES: Duration = Duration::from_secs(1);

#[derive(Default)]
pub struct Hiding {
    /// The dock's surface, while it hides.
    dock: Option<LayerSurface>,
    is_out: bool,
    /// How far down it is while it is away, in points.
    far: f64,
    way: Option<Spring>,
    /// It goes when this is due.
    goes: Option<RegistrationToken>,
    /// Until when it stays for the piece's word; when that was heard last.
    looks_until: Option<Instant>,
    looked: Option<Instant>,
    /// Its program was told that it left the screen.
    is_told_away: bool,
    /// Its size and its scale, and until when its program draws at the screen's pace for them.
    laid: Option<(Size<i32, Logical>, f64)>,
    settles_until: Option<Instant>,
    /// Another surface that is off the screen: the question's about the paused apps, with nothing in it
    /// (paused.rs).
    pub resting: Option<WlSurface>,
}

impl Hiding {
    /// Whether there is a dock that hides, out or away.
    pub fn hides(&self) -> bool {
        self.dock.is_some()
    }

    fn is_it(&self, surface: &WlSurface) -> bool {
        self.dock.as_ref().is_some_and(|l| l.wl_surface() == surface)
    }

    /// How far apart the frame callbacks are of a surface that is shown nowhere, on a screen whose frames are
    /// `frame` apart.
    pub fn callbacks_apart(&self, surface: &WlSurface, frame: Duration) -> Duration {
        let settles = self.is_it(surface) && self.settles_until.is_some_and(|until| Instant::now() < until);
        // (The question's is drawn before it is seen.)
        if settles || self.resting.as_ref() == Some(surface) { frame } else { FRAME_THROTTLE }
    }

    /// How far below its place it is now, in points.
    fn down(&self) -> f64 {
        let to = if self.is_out { 0.0 } else { self.far };
        (to + self.way.map_or(0.0, |w| w.left)).clamp(0.0, self.far)
    }

    /// How far below its place in the layer map a layer surface is drawn and reached, in points: 0 for every
    /// other one. None: it is off the screen.
    pub fn of(&self, surface: &WlSurface) -> Option<f64> {
        if self.resting.as_ref() == Some(surface) {
            return None;
        }
        if !self.is_it(surface) {
            return Some(0.0);
        }
        Some(self.down()).filter(|d| *d < self.far)
    }

    /// `of`, for one that is off the screen too.
    pub fn below(&self, surface: &WlSurface) -> f64 {
        if self.is_it(surface) { self.down() } else { 0.0 }
    }

    fn sets_off(&mut self, is_out: bool, at_once: bool) {
        let at = self.down();
        self.is_out = is_out;
        let (to, time) = if is_out { (0.0, IN) } else { (self.far, BACK) };
        self.way = (!at_once).then(|| Spring::new(at - to, time, self.way));
    }
}

/// The part of the screen that is the dock's, `area` (in points, from the surface's corner at `at`), and what
/// lies under it down to the screen's `bottom`.
fn reach(area: Rectangle<i32, Logical>, at: Point<i32, Logical>, bottom: i32) -> Rectangle<f64, Logical> {
    let loc = area.loc + at;
    Rectangle::new(loc, (area.size.w, bottom.saturating_sub(loc.y).max(0)).into()).to_f64()
}

/// Whether the pointer calls the dock whose part of the screen that is.
fn calls(reach: Rectangle<f64, Logical>, pos: Point<f64, Logical>) -> bool {
    reach.contains(pos) && pos.y >= reach.loc.y + reach.size.h - EDGE
}

/// What a surface takes the pointer on, as one rectangle; none: all of it.
pub(crate) fn input_area(surface: &WlSurface) -> Option<Rectangle<i32, Logical>> {
    with_states(surface, |s| {
        let mut state = s.cached_state.get::<SurfaceAttributes>();
        let region = state.current().input_region.as_ref()?;
        let added = region.rects.iter().filter(|(kind, _)| matches!(kind, RectangleKind::Add)).map(|(_, r)| *r);
        Some(added.reduce(|a, b| a.merge(b)).unwrap_or_default())
    })
}

/// Whether a layer surface lies along the bottom and keeps no room there.
fn keeps_no_room(l: &LayerSurface) -> bool {
    let state = l.cached_state();
    state.anchor.contains(Anchor::BOTTOM) && !state.anchor.contains(Anchor::TOP) && !matches!(state.exclusive_zone, ExclusiveZone::Exclusive(n) if n > 0)
}

impl Comp {
    /// The dock as it is seen on `screen` while it keeps room there: what it takes the pointer on (its
    /// bar, without the room its surface has for the shadow and a name), with the edge and the depth of
    /// the strip it keeps. None while it hides, or has said nothing of the pointer yet.
    pub(crate) fn dock_drawn(&self, screen: ScreenId) -> Option<(Rectangle<i32, Logical>, Edge, i32)> {
        let surface = self.dock_surface()?;
        let zone = self.screens[screen].layer_zones.get(&surface.wl_surface().id())?;
        let at = layer_map_for_output(&self.screens[screen].output).layer_geometry(&surface)?.loc + self.output_rect(screen).loc;
        let mut seen = input_area(surface.wl_surface()).filter(|r| !r.is_empty())?;
        seen.loc += at;
        Some((seen, zone.edge, zone.amount))
    }

    /// The dock's surface, once it has said how it is.
    pub(crate) fn dock_surface(&self) -> Option<LayerSurface> {
        self.shell.iter().enumerate().filter(|(_, p)| p.dock.is_some()).find_map(|(i, p)| {
            self.screens.ids().find_map(|s| {
                let map = layer_map_for_output(&self.screens[s].output);
                map.layers().find(|l| is_of(self, l, i, p.dock.as_deref()) == Some(true) && is_configured(l.wl_surface())).cloned()
            })
        })
    }

    /// The layer surfaces are others: whether the dock hides, and how far it has to go. From `layers_changed`.
    pub fn hiding_look(&mut self) {
        let Some(l) = self.dock_surface().filter(keeps_no_room) else {
            if self.hiding.dock.is_some() {
                self.hiding_ends();
                self.pointer_recheck = true;
                self.schedule_redraw();
            }
            return;
        };
        let screen = self.surface_screen(l.wl_surface());
        let place = layer_map_for_output(&self.screens[screen].output).layer_geometry(&l).unwrap_or_default();
        let over = input_area(l.wl_surface()).map_or(0, |a| a.loc.y.saturating_sub(SHADOW).clamp(0, place.size.h));
        let far = f64::from(self.output_rect(screen).size.h.saturating_sub(place.loc.y + over).max(0));
        if !self.hiding.is_it(l.wl_surface()) {
            self.hiding_ends();
            (self.hiding.is_out, self.hiding.dock) = (has_buffer(l.wl_surface()), Some(l));
        }
        self.hiding.far = far;
        let laid = (place.size, self.scale(screen));
        if self.hiding.laid.replace(laid) != Some(laid) {
            self.hiding.settles_until = Some(Instant::now() + SETTLES);
        }
        self.hiding_rule();
        self.hiding_tells();
    }

    /// The surface that was the dock hides no more.
    fn hiding_ends(&mut self) {
        self.hiding_waits_no_more();
        if let Some(l) = self.hiding.dock.take().filter(|_| self.hiding.is_told_away) {
            self.tell_on_screen(&l, true);
        }
        self.hiding = Hiding { looked: self.hiding.looked, ..Default::default() };
    }

    /// Tells the dock's program whether it is on the screen, where that is not what it was told last.
    fn hiding_tells(&mut self) {
        let Some(l) = self.hiding.dock.clone() else { return };
        let is_away = self.hiding.of(l.wl_surface()).is_none();
        if std::mem::replace(&mut self.hiding.is_told_away, is_away) != is_away {
            self.tell_on_screen(&l, !is_away);
        }
    }

    /// (Not with `Output::leave` and `enter`: the layer map enters all that is in it at each arranging, and by
    /// that record the surface is on its output all the time.)
    fn tell_on_screen(&self, l: &LayerSurface, is_on: bool) {
        let is_in = |s: &ScreenId| layer_map_for_output(&self.screens[*s].output).layers().any(|o| o == l);
        let (Some(screen), Some(client)) = (self.screens.ids().find(is_in), l.wl_surface().client()) else { return };
        l.with_surfaces(|s, _| {
            for bound in self.screens[screen].output.client_outputs(&client) {
                if is_on {
                    s.enter(&bound);
                } else {
                    s.leave(&bound);
                }
            }
        });
    }

    /// A client bound a screen, and was told of each surface of its that is on it: the dock is not, while it is
    /// away.
    pub fn hiding_bound(&self, output: &Output, bound: &WlOutput) {
        let Some(l) = self.hiding.dock.as_ref().filter(|l| self.hiding.is_told_away && l.wl_surface().client() == bound.client()) else { return };
        if self.screens[self.surface_screen(l.wl_surface())].output == *output {
            l.with_surfaces(|s, _| s.leave(bound));
        }
    }

    /// The part of the plane that is the dock's while it is out, and what lies under it.
    fn hiding_reach(&self, l: &LayerSurface) -> Option<Rectangle<f64, Logical>> {
        let screen = self.surface_screen(l.wl_surface());
        let place = layer_map_for_output(&self.screens[screen].output).layer_geometry(l)?;
        let out = self.output_rect(screen);
        let area = input_area(l.wl_surface()).unwrap_or(Rectangle::from_size(place.size));
        Some(reach(area, place.loc + out.loc, out.loc.y + out.size.h))
    }

    /// The pointer moved to `pos`.
    pub fn hiding_pointer(&mut self, pos: Point<f64, Logical>) {
        let Some(l) = &self.hiding.dock else { return };
        if self.hold.is_held() {
            return;
        }
        if !self.hiding.is_out {
            let out = self.output_rect(self.surface_screen(l.wl_surface())).to_f64();
            if pos.y < out.loc.y + out.size.h - EDGE {
                return;
            }
        }
        self.hiding_rule();
    }

    /// Whether it is out now, by all that brings it, keeps it and sends it away.
    pub fn hiding_rule(&mut self) {
        let Some(l) = self.hiding.dock.clone() else { return };
        let is_full = self.mode_front_fullscreen(self.surface_screen(l.wl_surface()));
        // (A full screen window that slides back has not covered it yet: way_back.rs.)
        if is_full && self.way_back.is_sliding() && !self.input_is_taken() {
            return;
        }
        if self.input_is_taken() || is_full {
            self.hiding.looks_until = None;
            return self.hiding_goes(true);
        }
        if self.hiding_is_wanted(&l) {
            self.hiding_comes();
        } else if self.hiding.is_out && self.buttons_down.is_empty() && self.hiding.goes.is_none() {
            let now = Instant::now();
            let stays = self.hiding.looks_until.map_or(Duration::ZERO, |until| until.saturating_duration_since(now)).max(LEAVES);
            let timer = self.handle.insert_source(Timer::from_deadline(now + stays), |_, _, state: &mut Comp| {
                state.hiding.goes = None;
                // (As it is now: what this turn of the loop brought is not looked at yet.)
                if !state.hiding.dock.clone().is_some_and(|l| state.hiding_is_wanted(&l)) {
                    state.hiding_goes(false);
                }
                TimeoutAction::Drop
            });
            match timer {
                Ok(t) => self.hiding.goes = Some(t),
                Err(e) => {
                    tracing::warn!("the dock's timer could not be set ({e}): it goes now");
                    self.hiding_goes(false);
                }
            }
        }
    }

    /// Whether a popup of its, the keyboard or the pointer brings it, or keeps it.
    fn hiding_is_wanted(&self, l: &LayerSurface) -> bool {
        let holds = |f: &WlSurface| f == l.wl_surface();
        if PopupManager::popups_for_surface(l.wl_surface()).next().is_some() || self.seat.get_keyboard().and_then(|k| k.current_focus()).as_ref().is_some_and(holds) {
            return true;
        }
        let pos = self.seat.get_pointer().map(|p| p.current_location()).unwrap_or_default();
        self.hiding_reach(l).is_some_and(|r| if self.hiding.is_out { r.contains(pos) } else { calls(r, pos) && self.buttons_down.is_empty() && !self.hold.is_held() })
    }

    /// The piece's word: something is to be seen in it.
    pub fn hiding_shows(&mut self) {
        let now = Instant::now();
        let Some(l) = &self.hiding.dock else { return };
        let is_covered = self.input_is_taken() || self.mode_front_fullscreen(self.surface_screen(l.wl_surface()));
        if is_covered || self.hiding.looked.is_some_and(|at| now.duration_since(at) < LOOK_EVERY) {
            tracing::debug!("the dock is not shown for its piece's word: {}", if is_covered { "it would not be seen" } else { "it was, a moment ago" });
            return;
        }
        (self.hiding.looked, self.hiding.looks_until) = (Some(now), Some(now + LOOK));
        self.hiding_comes();
        self.hiding_rule();
    }

    fn hiding_comes(&mut self) {
        self.hiding_waits_no_more();
        if !self.hiding.is_out {
            self.hiding_moves(true, false);
        }
    }

    fn hiding_goes(&mut self, at_once: bool) {
        self.hiding_waits_no_more();
        self.hiding.looks_until = None;
        if self.hiding.is_out || at_once && self.hiding.way.is_some() {
            self.hiding_moves(false, at_once);
        }
    }

    fn hiding_waits_no_more(&mut self) {
        if let Some(t) = self.hiding.goes.take() {
            self.handle.remove(t);
        }
    }

    fn hiding_moves(&mut self, is_out: bool, at_once: bool) {
        self.hiding.sets_off(is_out, at_once || self.reduced_motion);
        self.hiding_moved();
    }

    /// What is under a pointer that stands still may be another now.
    fn hiding_moved(&mut self) {
        self.pointer_recheck = true;
        self.hiding_tells();
        if let Some(l) = &self.hiding.dock {
            self.schedule_redraw_on(self.surface_screen(l.wl_surface()).bit());
        }
    }

    /// Whether the dock is on its way on that screen: the next frame has its next step.
    pub fn hiding_is_moving(&self, screen: ScreenId) -> bool {
        self.hiding.way.is_some() && self.hiding.dock.as_ref().is_some_and(|l| self.surface_screen(l.wl_surface()) == screen)
    }

    /// A frame of `screen` begins: the dock's next step.
    pub fn hiding_frame(&mut self, screen: ScreenId) {
        // (No layer surface changes as a window goes over the whole screen.)
        if self.hiding.is_out && self.mode_front_fullscreen(screen) {
            self.hiding_rule();
        }
        if !self.hiding_is_moving(screen) {
            return;
        }
        self.hiding.way = self.hiding.way.and_then(|w| w.step(self.refresh_us(screen), self.frame_duration(screen)));
        self.pointer_recheck = true;
        self.hiding_tells();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A dock of 400 by 72, 8 over the bottom of a screen of 1200 by 800, in a surface with room above it.
    fn its() -> Rectangle<f64, Logical> {
        reach(Rectangle::new((400, 36).into(), (400, 72).into()), (0, 684).into(), 800)
    }

    #[test]
    fn it_is_called_at_the_edge_over_its_own_width() {
        for (at, is_called) in [((600.0, 799.0), true), ((400.0, 797.0), true), ((600.0, 796.9), false), ((600.0, 750.0), false), ((399.0, 799.0), false), ((800.0, 799.0), false)] {
            assert_eq!(calls(its(), at.into()), is_called, "{at:?}");
        }
    }

    #[test]
    fn what_lies_under_it_is_its_own_too() {
        for (at, is_its) in [((600.0, 720.0), true), ((600.0, 795.0), true), ((600.0, 799.9), true), ((600.0, 719.0), false), ((390.0, 750.0), false)] {
            assert_eq!(its().contains(at), is_its, "{at:?}");
        }
    }

    #[test]
    fn it_turns_round_from_where_it_is() {
        let mut h = Hiding { far: 116.0, ..Default::default() };
        assert_eq!(h.down(), 116.0);
        h.sets_off(true, false);
        assert_eq!(h.down(), 116.0, "it has not moved yet");
        h.way = h.way.map(|w| w.after(Duration::from_millis(100)));
        let (at, speed) = (h.down(), h.way.unwrap().speed);
        assert!(at > 0.0 && at < 116.0 && speed < 0.0, "{at} {speed}");
        h.sets_off(false, false);
        assert!((h.down() - at).abs() < 1e-9 && h.way.unwrap().speed == speed);
        h.sets_off(false, true);
        assert_eq!((h.down(), h.way.is_none()), (116.0, true), "at once");
        h.sets_off(true, true);
        assert_eq!(h.down(), 0.0);
    }
}
