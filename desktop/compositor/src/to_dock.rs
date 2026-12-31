//! The windows on their way to the dock, as they are minimized, and back from it (T2464). The path is in
//! way.rs, the design in T1941.
//!
//! - **What moves.** Away, the picture that leaving.rs makes of a window that goes; back, the one that
//!   entering.rs puts together of a window that comes. Here is only where it is drawn: `carried`. Its dialogs go
//!   with it as they lie on it.
//! - **Where to.** The place that the dock names for its small picture (pictures.rs), which it does some frames
//!   later. It sets off at once all the same, toward the end of the dock's bar, and turns to the place once that
//!   is named. Not named within `NAMED`: it goes no further, and fades there.
//! - **In front** of the other windows and of the dock, under the dock's menus and the bar (render.rs, `along`).
//!   The dock's small picture is not drawn meanwhile.
//! - **The app's icon** at the small picture's corner is the dock's own drawing. It comes at the end of the way
//!   there alone: until the window is `ICON_COMES` times its place in the dock the dock is told that it is on its
//!   way (dock.rs, `coming`), and draws none. From there the dock fades it in, and what it has in front of the
//!   place (pictures.rs) is drawn over the window too, whole from `ICON_WHOLE` on. On the way back the icon goes
//!   with the dock's item, at once.
//! - **Called back on its way** it turns round, both ways. One that its app closes on its way fades where it is.
//! - **For all else it is where it goes**: away, it is minimized from the first moment, and what lies under its
//!   picture takes the pointer; back, it is at its place, with the keyboard.
//! - **A fade in place instead**: with reduced motion, without a small picture (it is past the bounds, or was not
//!   in sight), from another screen than the dock's, and for one that has not come whole yet.
//! - **At its end at once**: the lock, a row of desktops that moves, and a screen that goes or has another scale.

use std::time::{Duration, Instant};

use smithay::{
    desktop::Window,
    utils::{Logical, Rectangle, Scale},
};

use crate::leaving::{ENDED, Rect, faded};
use crate::screens::ScreenId;
use crate::state::{Comp, win_id};
use crate::way::{Points, Way, carried};

/// The icon begins to come as the window is this many times as large as its place in the dock, by its longer
/// side, and what is over the window of it is whole at this.
const ICON_COMES: f64 = 2.5;
const ICON_WHOLE: f64 = 1.25;
/// How long the dock has to name a window's place.
const NAMED: Duration = Duration::from_millis(250);
/// The most on their way at once, as many as may leave at once (leaving.rs). One more fades in its place.
const MOST: usize = 4;
/// Each has ended by then. (With the screen off no frame comes to end it, and its picture is large.)
const LONGEST: Duration = Duration::from_secs(2);

struct OnWay {
    /// The window's number. Its dialogs are on this way too.
    root: u64,
    screen: ScreenId,
    /// The screen's part of the plane, and its scale.
    area: Rectangle<i32, Logical>,
    scale: f64,
    is_away: bool,
    /// The window's body at its place on the desktop, and its place in the dock.
    place: Points,
    slot: Points,
    way: Way,
    /// As it was when it set off last, for the check's `held`, and when that was.
    set_off: Way,
    since: Instant,
    /// Until when the dock may name its place. None: it has.
    waits: Option<Instant>,
    /// It goes no further, and fades since then.
    fades: Option<Instant>,
}

impl OnWay {
    fn send(&mut self) {
        let screen_w = f64::from(self.area.size.w);
        for way in [&mut self.way, &mut self.set_off] {
            if self.is_away { way.away(self.place, self.slot, screen_w) } else { way.back(self.place) }
        }
    }

    fn strength(&self) -> f64 {
        self.fades.map_or(1.0, |t| faded(t.elapsed().as_secs_f64()))
    }

    /// How many times as large as its place in the dock the window is now.
    fn over_slot(&self) -> f64 {
        let body = self.way.body();
        (body.size.w / self.slot.size.w).max(body.size.h / self.slot.size.h)
    }

    /// On its way there, and not yet near enough for its icon.
    fn is_coming(&self) -> bool {
        self.is_away && self.fades.is_none() && self.over_slot() > ICON_COMES
    }
}

#[derive(Default)]
pub struct Ways {
    all: Vec<OnWay>,
    /// The check's: each is as it is this long after it set off, and stays so.
    held: Option<Duration>,
    /// Those that the dock was last told are coming.
    told: Vec<u64>,
    /// Since start: how many set off, turned round, and faded on their way.
    set_off: u64,
    turned: u64,
    faded: u64,
}

impl Ways {
    fn of(&self, root: u64) -> Option<&OnWay> {
        self.all.iter().find(|w| w.root == root)
    }

    /// Whether the window is on its way, and so not in the dock.
    pub fn has(&self, root: u64) -> bool {
        self.of(root).is_some()
    }

    /// Whether the window is on its way to the dock and far from it: the dock draws no icon for it yet.
    pub fn is_coming(&self, root: u64) -> bool {
        self.of(root).is_some_and(OnWay::is_coming)
    }

    /// How strong what the dock has in front of the window's place is drawn over the window, near the end of its
    /// way there. None: it is not.
    pub fn front_strength(&self, root: u64) -> Option<f64> {
        let w = self.of(root).filter(|w| w.is_away && w.fades.is_none() && w.waits.is_none())?;
        Some(((ICON_COMES - w.over_slot()) / (ICON_COMES - ICON_WHOLE)).min(1.0)).filter(|s| *s > 0.0)
    }

    /// Whether those that are coming are others than at the last call.
    pub fn coming_changed(&mut self) -> bool {
        let now: Vec<u64> = self.all.iter().filter(|w| w.is_coming()).map(|w| w.root).collect();
        let is_other = now != self.told;
        self.told = now;
        is_other
    }

    /// Where a picture is drawn that belongs at `rect`, in the pixels of a pass at `scale`, of the window on its
    /// way or a dialog of it, and how strong. None: the window is on no way.
    pub fn carried(&self, root: u64, rect: Rect, scale: f64) -> Option<(Rect, f64)> {
        let w = self.of(root)?;
        let to = carried(rect.to_f64().to_logical(Scale::from(scale)), w.place, w.way.body());
        // Each edge rounded alone, so that at rest it is the picture's own pixels.
        let edge = |v: f64| (v * scale).round() as i32;
        let (x0, y0, x1, y1) = (edge(to.loc.x), edge(to.loc.y), edge(to.loc.x + to.size.w), edge(to.loc.y + to.size.h));
        Some((Rectangle::new((x0, y0).into(), (x1.saturating_sub(x0).max(1), y1.saturating_sub(y0).max(1)).into()), w.strength()))
    }

    /// None is on its way on `screen` any more: each is where it goes.
    pub fn end(&mut self, screen: ScreenId) {
        self.all.retain(|w| w.screen != screen);
    }

    /// None that set off `LONGEST` ago is on its way any more.
    pub fn end_late(&mut self) {
        let is_held = self.held.is_some();
        self.all.retain(|w| is_held || w.since.elapsed() < LONGEST);
    }

    /// The screen is locked.
    pub fn forget(&mut self) {
        self.all.clear();
    }

    fn take(&mut self, root: u64) -> Option<OnWay> {
        Some(self.all.remove(self.all.iter().position(|w| w.root == root)?))
    }

    pub fn report(&self) -> serde_json::Value {
        let four = |r: Points| [r.loc.x, r.loc.y, r.size.w, r.size.h];
        let all = self.all.iter().map(|w| {
            serde_json::json!({ "window": w.root, "away": w.is_away, "at": four(w.way.body()), "place": four(w.place), "slot": four(w.slot), "named": w.waits.is_none(), "strength": w.strength(), "coming": w.is_coming(), "front": self.front_strength(w.root) })
        });
        serde_json::json!({ "windows": all.collect::<Vec<_>>(), "set_off": self.set_off, "turned": self.turned, "faded": self.faded })
    }
}

impl Comp {
    /// Where the window's body is, with its bar, in points from its screen's corner.
    fn body_place(&self, w: &Window) -> Option<Points> {
        let at = self.space.element_location(w)?;
        let body = self.frame_rect(w).unwrap_or_else(|| Rectangle::new(at, crate::shape::geometry(w).size));
        let corner = self.output_rect(self.window_screen(w)).loc;
        Some(Rectangle::new(body.loc - corner, body.size).to_f64()).filter(|r| !r.is_empty())
    }

    fn sets_off(&mut self, root: u64, screen: ScreenId, is_away: bool, (place, slot): (Points, Points), was: Option<OnWay>, waits: Option<Instant>) {
        match &was {
            Some(_) => self.ways.turned += 1,
            None => self.ways.set_off += 1,
        }
        let way = was.map_or_else(|| Way::at(if is_away { place } else { slot }), |w| w.way);
        let mut now = OnWay { root, screen, area: self.output_rect(screen), scale: self.draw_scale(screen), is_away, place, slot, way, set_off: way, since: Instant::now(), waits, fades: None };
        now.send();
        self.ways.all.push(now);
        self.let_go_later(LONGEST);
        self.schedule_redraw_on(screen.bit());
    }

    /// The window has just been minimized, and is among those that leave: with all of `its` it goes to the dock.
    pub fn goes_to_dock(&mut self, root: &Window, its: &[Window]) {
        let id = win_id(root);
        // (One that fades on its way has no picture to go on with: a new one leaves from its place.)
        let was = self.ways.take(id).filter(|w| w.fades.is_none());
        if self.reduced_motion || self.window_pictures.size_of(id).is_none() || self.ways.all.len() >= MOST {
            return;
        }
        let named = self.dock_slot(id);
        let (Some((screen, (x, y))), Some((at, slot)), Some(body)) = (self.leaving.whole_on(root), named.or_else(|| self.dock_end()), self.body_place(root)) else { return };
        if screen != at {
            return;
        }
        let was = was.filter(|w| w.screen == screen);
        // From where it was seen last: it may have moved since, and its picture has not.
        let place = Rectangle::new((x - body.size.w / 2.0, y - body.size.h / 2.0).into(), body.size);
        self.sets_off(id, screen, true, (place, slot), was, named.is_none().then(|| Instant::now() + NAMED));
        for w in its {
            self.leaving.goes_along(w, id, |p| self.backend.smaller_pictures(p));
        }
    }

    /// The window is back from the dock, and is among those that enter: with all of `its` it comes from there.
    pub fn comes_from_dock(&mut self, root: &Window, its: &[Window]) {
        let id = win_id(root);
        let screen = self.window_screen(root);
        let was = self.ways.take(id).filter(|w| w.fades.is_none() && w.screen == screen);
        let slot = was.as_ref().map(|w| w.slot).or_else(|| self.dock_slot(id).filter(|(at, _)| *at == screen).map(|(_, slot)| slot));
        let (Some(slot), Some(place), false, true) = (slot, self.body_place(root), self.reduced_motion, self.entering.has_window(id)) else { return };
        self.sets_off(id, screen, false, (place, slot), was, None);
        for w in its {
            self.entering.goes_along(win_id(w), id);
        }
    }

    /// The window is closed. On its way, it goes no further, and fades.
    pub fn way_ends(&mut self, w: &Window) {
        let id = win_id(w);
        if let Some(way) = self.ways.all.iter_mut().find(|o| o.root == id && o.fades.is_none()) {
            way.fades = Some(Instant::now());
            self.ways.faded += 1;
            self.leaving.goes_along(w, id, |p| self.backend.smaller_pictures(p));
        }
    }

    /// Before each frame of `screen`: each on its way is where it is now, and those that are there let go.
    pub fn ways_prepare(&mut self, screen: ScreenId) {
        if self.ways.all.is_empty() {
            return;
        }
        let (now, refresh, frame, held) = (Instant::now(), self.refresh_us(screen), self.frame_duration(screen), self.ways.held);
        let (area, scale) = (self.output_rect(screen), self.draw_scale(screen));
        let mut all = std::mem::take(&mut self.ways.all);
        all.retain_mut(|w| {
            if w.screen != screen {
                return true;
            }
            if (w.area, w.scale) != (area, scale) {
                return false;
            }
            if w.fades.is_some() {
                return w.strength() >= ENDED;
            }
            if w.is_away {
                match self.dock_slot(w.root).filter(|(at, _)| *at == screen) {
                    Some((_, slot)) => {
                        w.waits = None;
                        if slot != w.slot {
                            w.slot = slot;
                            w.send();
                        }
                    }
                    None if w.waits.is_some_and(|until| now >= until) => {
                        w.fades = Some(now);
                        self.ways.faded += 1;
                        return true;
                    }
                    None => {}
                }
            } else {
                let Some(place) = self.windows().find(|o| win_id(o) == w.root).and_then(|o| self.body_place(o)) else { return false };
                if place != w.place {
                    w.place = place;
                    w.send();
                }
            }
            w.way = held.map_or_else(|| w.way.step(refresh, frame), |t| w.set_off.after(t));
            held.is_some() || !w.way.is_there()
        });
        self.ways.all = all;
    }

    /// The check's: every one held as it is `t` after it set off, or let run.
    pub fn hold_ways(&mut self, t: Option<Duration>) {
        self.ways.held = t;
        self.schedule_redraw();
    }
}
