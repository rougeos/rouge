//! The glide after a flick, for apps of other toolkits (T755, D222;
//! docs/proposals/touchpad.md, section 7.4). Our own apps glide by
//! themselves, from the plain scroll and its stop (kit/docs/scrolling.md); so
//! does an app of an unknown toolkit, by its own rules (`Toolkit::is_corrected`). For the toolkits we
//! know (toolkit.rs) the compositor glides: it goes on sending the finger's
//! scroll after the lift, along the same curve as our apps', and holds the
//! scroll's stop back until the glide is over. Every toolkit follows that,
//! and adds no glide of its own (KDE's views only with what is said below).
//!
//! The curve, its launch and the lifts that glide are the framework's, in a
//! crate of plain math (desktop/touchpad/glide).
//!
//! **The stop is the delicate part.** To a toolkit, a stop that comes while
//! its content moves is a flick, and it glides on by itself. So (measured,
//! docs/toolkits.md):
//!
//! - a glide that ran out is stopped at once: it moves no more;
//! - two fingers put down stop it at once, and then the hold event says that
//!   they rest there, which ends a toolkit's own glide;
//! - whatever else ends it (a key, a button), and a lift too slow to glide:
//!   nothing more is sent, so the content stands still, and the stop follows
//!   `QUIET_US` after the last movement. For GTK 3 and Firefox, which the hold
//!   event does not stop or not always, and for GPUI, that is every ending
//!   (`rests`);
//! - a pointer that leaves is as fingers put down, or for those two no stop.
//!
//! **KDE's views** glide on from any stop, at the speed of the last frames,
//! whatever time passed since them, and ignore the hold event: a cut glide
//! runs on 800 points. Without a stop a bare list of theirs stays moving, and
//! takes the next click to stop. So their stop, whatever it is for, follows
//! `SLOW_FRAMES` of one unit each, forward and back in turn so that the
//! content ends where it was, stamped `SLOW_APART_US` apart and sent together
//! with it.
//!
//! One finger that rests, or moves the pointer over the same window, ends
//! nothing, nor does a mouse: as in our own apps.
//!
//! `Glides` takes its input as `FingerScroll`, whoever reads the touchpad, and
//! holds no clock and nothing of Wayland; the rest of this file sends what it
//! says.

use rouge_touchpad_glide::{Glide, Stroke};
use smithay::{
    backend::input::{Axis, AxisSource, InputTime},
    input::pointer::AxisFrame,
    reexports::{
        calloop::timer::{TimeoutAction, Timer},
        wayland_server::protocol::wl_surface::WlSurface,
    },
};
use std::time::Duration;

use crate::{
    screens::ScreenId,
    scroll::{Kind, Step},
    state::Comp,
    toolkit::Toolkit,
};

/// How long after the last movement a stop starts no glide in any toolkit
/// (200 ms was too short for Chromium, 3 tries of 8).
const QUIET_US: u64 = 300_000;

/// What goes before a stop to KDE's views (measured, docs/toolkits.md): four
/// pairs of half a point forward and back. Three pairs left a view running on
/// 11 points; six frames one way moved a bare list 3 at every lift; with one
/// time on all of them a view ran on 2,800. Their stamps, and the stop's, are
/// up to 128 ms ahead: a stroke that begins 20 ms later moves as it should.
const SLOW_FRAMES: u64 = 8;
const SLOW_APART_US: u64 = 16_000;

/// The hold that `glide_leave` says: how long it lasts, and whose it is among
/// the touchpads' own (scroll.rs, `Holds`; no device has a name like it).
const REST: Duration = Duration::from_millis(100);
const OURS: &str = "the glide";

/// The touchpad's scroll, from any reader of it. `time_us` is the event's time,
/// in microseconds of the monotonic clock. `pace_us` is when the fingers were
/// there, evenly spaced, for the launch's speed alone (our library's `even`;
/// the input library has one time for both).
#[derive(Clone, Copy, Debug)]
pub enum FingerScroll {
    /// The fingers moved: points on each axis (horizontal, vertical), after
    /// the feel (scroll.rs).
    Move { time_us: u64, pace_us: u64, by: [f64; 2] },
    /// They lifted.
    Lift { time_us: u64, pace_us: Option<u64> },
    /// Two fingers were put down; `told`: the app is told so, right after (the
    /// hold event).
    Touch { told: bool },
}

/// What is sent to the app.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Say {
    /// A scroll of this many points.
    Scroll([f64; 2]),
    /// The scroll's stop.
    Stop,
}

#[derive(Debug, Default, PartialEq)]
enum Now {
    /// Nothing held back: no scroll, or one under the fingers.
    #[default]
    Still,
    /// Since when, and how far of it was sent.
    Gliding { glide: Glide, from: u64, sent: [f64; 2] },
    /// The content stands; its stop comes `QUIET_US` after the last movement.
    Waiting,
}

/// The glide, or the stop held back, of the one scroll there can be.
#[derive(Debug, Default)]
pub struct Glides {
    stroke: Stroke,
    now: Now,
    /// The last movement sent, under the fingers or of the glide.
    moved: u64,
}

impl Glides {
    /// A finger's scroll, for an app that `rests` at the hold event.
    pub fn on(&mut self, event: FingerScroll, rests: bool) -> Option<Say> {
        match event {
            FingerScroll::Move { time_us, pace_us, by } => {
                // The stop held back is never sent: to the app it is one
                // scroll that goes on.
                self.now = Now::Still;
                self.stroke.moved(pace_us, by);
                self.moved = time_us;
                None
            }
            // (One lift ends a scroll; a second says nothing new.)
            FingerScroll::Lift { .. } if self.now != Now::Still => None,
            FingerScroll::Lift { time_us, pace_us } => {
                // (No pace: a lift that no glide comes of.)
                let glide = match pace_us {
                    Some(pace_us) => self.stroke.lift(pace_us),
                    None => {
                        self.stroke = Stroke::new();
                        None
                    }
                };
                match glide {
                    Some(glide) => self.now = Now::Gliding { glide, from: time_us, sent: [0.0; 2] },
                    None if time_us.saturating_sub(self.moved) >= QUIET_US => return Some(Say::Stop),
                    None => self.now = Now::Waiting,
                }
                None
            }
            FingerScroll::Touch { told } => {
                if self.now == Now::Still {
                    return None;
                }
                if told && rests {
                    self.now = Now::Still;
                    return Some(Say::Stop);
                }
                self.now = Now::Waiting;
                None
            }
        }
    }

    /// A frame begins, at `t`: the glide's next step.
    pub fn frame(&mut self, t: u64, rests: bool) -> Option<Say> {
        let Now::Gliding { glide, from, sent } = &mut self.now else { return None };
        let at = t.saturating_sub(*from) as f64 / 1e6;
        if glide.is_over(at) {
            self.now = if rests { Now::Still } else { Now::Waiting };
            return rests.then_some(Say::Stop);
        }
        let to = glide.at(at);
        let step = [to[0] - sent[0], to[1] - sent[1]];
        if step == [0.0; 2] {
            return None;
        }
        *sent = to;
        self.moved = self.moved.max(t);
        Some(Say::Scroll(step))
    }

    /// Something else than the fingers ends the glide, now.
    pub fn end(&mut self) {
        if matches!(self.now, Now::Gliding { .. }) {
            self.now = Now::Waiting;
        }
    }

    /// The stop held back, if it is time.
    pub fn due(&mut self, t: u64) -> Option<Say> {
        (self.now == Now::Waiting && t >= self.moved + QUIET_US).then(|| {
            self.now = Now::Still;
            Say::Stop
        })
    }

    /// When `due` has it.
    pub fn waits_until(&self) -> Option<u64> {
        (self.now == Now::Waiting).then_some(self.moved + QUIET_US)
    }

    /// The app is not scrolled any more (the pointer leaves it): whether it
    /// still had a stop to come.
    pub fn leave(&mut self) -> bool {
        std::mem::take(&mut self.now) != Now::Still
    }

    pub fn is_gliding(&self) -> bool {
        matches!(self.now, Now::Gliding { .. })
    }
}

/// Who a held back stop is for, and on which axes.
#[derive(Debug, Default)]
pub struct GlideOf {
    surface: Option<WlSurface>,
    axes: [bool; 2],
    /// Which way the last movement went on each axis: 1, -1 or 0.
    heading: [f64; 2],
}

/// The way of a movement, on each axis.
fn heading(by: [f64; 2]) -> [f64; 2] {
    by.map(|v| if v == 0.0 { 0.0 } else { v.signum() })
}

/// Whether an app of this toolkit ends its own glide at the hold event, if the
/// stop and the hold come together. GTK 3 does not know the event; Firefox
/// does, and glided on all the same in 2 tries of 9. GPUI apps may glide on
/// by themselves from a stop that follows a movement within 40 ms (Sonora).
fn rests(toolkit: Toolkit) -> bool {
    !matches!(toolkit, Toolkit::Gtk3 | Toolkit::Wx | Toolkit::Firefox | Toolkit::Gpui)
}

impl Comp {
    fn now_us(&self) -> u64 {
        Duration::from(self.clock.now()).as_micros() as u64
    }

    /// The fingers moved, `by` so many points after the feel.
    pub fn glide_moved(&mut self, time: InputTime, pace: InputTime, by: [f64; 2]) {
        self.glide_of.surface = None;
        self.glide_of.heading = heading(by);
        self.glides.on(FingerScroll::Move { time_us: time.micros(), pace_us: pace.micros(), by }, true);
        for (axis, by) in self.glide_of.axes.iter_mut().zip(by) {
            *axis |= by != 0.0;
        }
    }

    /// The fingers lifted, with a stop on these axes: whether that stop is
    /// ours to send, now or later; if not, it is sent as it came.
    pub fn glide_lifted(&mut self, time: InputTime, pace: Option<InputTime>, stopped: [bool; 2]) -> bool {
        if self.glide_of.surface.is_some() {
            for (axis, stopped) in self.glide_of.axes.iter_mut().zip(stopped) {
                *axis |= stopped;
            }
            return true;
        }
        let GlideOf { axes: moved, heading, .. } = std::mem::take(&mut self.glide_of);
        let surface = self.seat.get_pointer().and_then(|p| p.current_focus()).map(|f| f.0);
        let toolkit = surface.as_ref().map_or(Toolkit::Unknown, crate::toolkit::of);
        if !toolkit.is_corrected() {
            self.glides = Glides::default();
            return false;
        }
        self.glide_of = GlideOf { surface, axes: [moved[0] || stopped[0], moved[1] || stopped[1]], heading };
        let say = self.glides.on(FingerScroll::Lift { time_us: time.micros(), pace_us: pace.map(|p| p.micros()) }, rests(toolkit));
        self.glide_says(say, time.micros());
        if self.glides.is_gliding()
            && let Some(screen) = self.glide_screen()
        {
            self.schedule_redraw_on(screen.bit());
        }
        true
    }

    /// Two fingers were put down; the hold event that says so to the app follows,
    /// if `told`.
    pub fn glide_touched(&mut self, told: bool) {
        let say = self.glides.on(FingerScroll::Touch { told }, rests(self.glide_toolkit()));
        self.glide_says(say, self.now_us());
    }

    /// The app gets something else (a key, a button): the glide ends there.
    pub fn glide_end(&mut self) {
        self.glides.end();
        self.glide_says(None, self.now_us());
    }

    /// No glide follows from how the fingers moved so far.
    pub fn glide_forget(&mut self) {
        (self.glides, self.glide_of) = Default::default();
    }

    /// The pointer is about to leave the surface that glides, or a grab to
    /// take it: its stop is sent while it can be, and that a finger rests, for
    /// a moment (the leave ends it as well), so that the app adds no glide of
    /// its own.
    pub fn glide_leave(&mut self) {
        if !self.glides.leave() {
            return;
        }
        if !rests(self.glide_toolkit()) {
            // A stop now would set it gliding, and later it is not there to
            // get one: it is left without.
            self.glide_of = GlideOf::default();
            self.scroll_rest.reset();
            return;
        }
        self.glide_says(Some(Say::Stop), self.now_us());
        if !self.holds.is_on() {
            self.gesture_input(OURS, Kind::Hold, Step::Begin { fingers: 1 }, InputTime::now());
            let ends = self.handle.insert_source(Timer::from_duration(REST), |_, _, state| {
                state.gesture_input(OURS, Kind::Hold, Step::End { cancelled: true }, InputTime::now());
                TimeoutAction::Drop
            });
            if ends.is_err() {
                self.gesture_input(OURS, Kind::Hold, Step::End { cancelled: true }, InputTime::now());
            }
        }
    }

    /// The pointer is about to be over `under`: the surface that glides, if
    /// it is another, is left.
    pub fn glide_over(&mut self, under: Option<&WlSurface>) {
        if self.glide_of.surface.as_ref().is_some_and(|s| under != Some(s)) {
            self.glide_leave();
        }
    }

    fn glide_toolkit(&self) -> Toolkit {
        self.glide_of.surface.as_ref().map_or(Toolkit::Unknown, crate::toolkit::of)
    }

    /// A frame begins: the glide's next step goes out before the frame
    /// callbacks, so that the app draws it in its next frame.
    pub fn glide_frame(&mut self, screen: ScreenId) {
        if self.glides.is_gliding() && self.glide_screen() == Some(screen) {
            let t = self.refresh_us(screen);
            let say = self.glides.frame(t, rests(self.glide_toolkit()));
            self.glide_says(say, t);
        }
    }

    /// After a frame: the next one is wanted while a glide goes on, whether
    /// or not this one had anything to draw.
    pub fn glide_next(&mut self, screen: ScreenId, drawn: bool) {
        if !self.glides.is_gliding() || self.glide_screen() != Some(screen) {
            return;
        }
        match &self.backend {
            // The refresh that shows it draws the next.
            crate::backend::Backend::Udev(_) if drawn => self.screens[screen].dirty = true,
            crate::backend::Backend::Udev(_) => {
                self.screens[screen].dirty = true;
                self.render_after(screen, self.frame_duration(screen));
            }
            crate::backend::Backend::Headless(_) => self.schedule_redraw_on(screen.bit()),
        }
    }

    /// The screen whose passes carry the glide: that of the surface that glides.
    fn glide_screen(&self) -> Option<ScreenId> {
        self.glide_of.surface.as_ref().map(|s| self.surface_screen(s))
    }

    /// The refresh a pass of `screen` is drawn in, in microseconds: the screen's
    /// own time for it, so that the steps of a glide, and of the desktop's edge
    /// (edge.rs), are as even as its refreshes, whenever in one the pass began;
    /// now, where the screen gave none lately.
    pub(crate) fn refresh_us(&self, screen: ScreenId) -> u64 {
        let (now, frame) = (self.now_us(), self.frame_duration(screen).as_micros() as u64);
        match self.screens[screen].last_refresh_us {
            Some(last) if last <= now && now - last < 4 * frame => last + (now - last) / frame * frame,
            _ => now,
        }
    }

    /// Sends what the glide says, and sees to what it has yet to say.
    fn glide_says(&mut self, say: Option<Say>, t: u64) {
        if let Some(say) = say {
            let pointer = self.seat.get_pointer().unwrap();
            // Another surface has the pointer: that app has lost it, and with
            // it the scroll.
            if self.glide_of.surface.is_none() || pointer.current_focus().map(|f| f.0) != self.glide_of.surface {
                self.glides.leave();
                self.glide_of = GlideOf::default();
                return;
            }
            let mut t = t;
            if say == Say::Stop
                && let Some(units) = self.glide_toolkit().wheel_units()
            {
                for n in 0..SLOW_FRAMES {
                    let turn = if n % 2 == 0 { 1.0 } else { -1.0 };
                    let mut frame = AxisFrame::new(InputTime::from_micros(t)).source(AxisSource::Finger);
                    for (i, axis) in [Axis::Horizontal, Axis::Vertical].into_iter().enumerate() {
                        let way = self.glide_of.heading[i] * turn;
                        if way != 0.0 {
                            frame = frame.value(axis, way / units).v120(axis, way as i32);
                        }
                    }
                    pointer.axis(self, frame);
                    pointer.frame(self);
                    t += SLOW_APART_US;
                }
            }
            let mut frame = AxisFrame::new(InputTime::from_micros(t)).source(AxisSource::Finger);
            let mut any = false;
            for (i, axis) in [Axis::Horizontal, Axis::Vertical].into_iter().enumerate() {
                match say {
                    Say::Scroll(by) => {
                        self.glide_of.heading[i] = heading(by)[i];
                        let (v, angle) = self.finger_step(i, by[i]);
                        if v != 0.0 {
                            frame = frame.value(axis, v);
                            if let Some(a) = angle {
                                frame = frame.v120(axis, a as i32);
                            }
                            any = true;
                        }
                    }
                    Say::Stop if self.glide_of.axes[i] => {
                        frame = frame.stop(axis);
                        any = true;
                    }
                    Say::Stop => {}
                }
            }
            if any {
                pointer.axis(self, frame);
                pointer.frame(self);
            }
            if say == Say::Stop {
                self.scroll_rest.reset();
                self.glide_of = GlideOf::default();
            }
        }
        if let Some(until) = self.glides.waits_until() {
            let wait = Duration::from_micros(until.saturating_sub(self.now_us()));
            let timer = self.handle.insert_source(Timer::from_duration(wait), |_, _, state| {
                let t = state.now_us();
                let say = state.glides.due(t);
                state.glide_says_once(say, t);
                TimeoutAction::Drop
            });
            if timer.is_err() {
                tracing::error!("no timer for a scroll's stop: sent at once");
                self.glide_leave();
            }
        }
    }

    /// As `glide_says`, for a timer: one that finds the stop not due yet (a
    /// scroll went on since) leaves it to the timer of its own.
    fn glide_says_once(&mut self, say: Option<Say>, t: u64) {
        if say.is_some() {
            self.glide_says(say, t);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MS: u64 = 1000;

    /// 10 movements of 24 points, 8 ms apart (3000 a second), from `t`; when
    /// the last was.
    fn flick(g: &mut Glides, t: u64) -> u64 {
        for i in 0..10 {
            assert_eq!(g.on(FingerScroll::Move { time_us: t + i * 8 * MS, pace_us: t + i * 8 * MS, by: [0.0, 24.0] }, true), None);
        }
        t + 72 * MS
    }

    fn lift(g: &mut Glides, t: u64) -> Option<Say> {
        g.on(FingerScroll::Lift { time_us: t, pace_us: Some(t) }, true)
    }

    #[test]
    fn a_flick_glides_as_far_as_ours_then_stops() {
        for rests in [true, false] {
            let mut g = Glides::default();
            let t = flick(&mut g, 1_000 * MS) + 8 * MS;
            assert_eq!(lift(&mut g, t), None);
            let (mut far, mut said, mut last) = (0.0, None, t);
            for i in 1..200 {
                match g.frame(t + i * 16_667, rests) {
                    Some(Say::Scroll(by)) => {
                        assert!(by[0] == 0.0 && by[1] > 0.0, "{by:?}");
                        far += by[1];
                        last = t + i * 16_667;
                    }
                    Some(Say::Stop) => {
                        assert!(said.is_none());
                        said = Some(i);
                    }
                    None => {}
                }
            }
            // 682 points for 3000 a second (kit/docs/scrolling.md).
            assert!((far - 681.5).abs() < 1.0, "{far}");
            assert!(!g.is_gliding());
            if rests {
                assert!(said.is_some() && g.waits_until().is_none());
            } else {
                assert!(said.is_none());
                assert_eq!((g.due(last + 299 * MS), g.due(last + 300 * MS), g.due(last + 301 * MS)), (None, Some(Say::Stop), None));
            }
        }
    }

    #[test]
    fn a_touch_stops_it_at_once_where_the_app_is_told_of_it() {
        for (told, rests, at_once) in [(true, true, true), (true, false, false), (false, true, false)] {
            let mut g = Glides::default();
            let t = flick(&mut g, MS) + 8 * MS;
            lift(&mut g, t);
            g.frame(t + 100 * MS, rests);
            assert_eq!(g.on(FingerScroll::Touch { told }, rests).is_some(), at_once);
            assert!(!g.is_gliding() && g.frame(t + 116 * MS, rests).is_none());
            assert_eq!(g.waits_until(), (!at_once).then_some(t + 400 * MS));
        }
    }

    #[test]
    fn a_key_ends_it_and_the_stop_waits() {
        let mut g = Glides::default();
        let t = flick(&mut g, MS) + 8 * MS;
        lift(&mut g, t);
        g.frame(t + 100 * MS, true);
        g.end();
        assert_eq!((g.frame(t + 116 * MS, true), g.due(t + 200 * MS), g.due(t + 400 * MS)), (None, None, Some(Say::Stop)));
    }

    #[test]
    fn a_lift_too_slow_to_glide_waits_and_one_at_rest_does_not() {
        let mut g = Glides::default();
        for i in 0..10 {
            g.on(FingerScroll::Move { time_us: (1 + i * 8) * MS, pace_us: (1 + i * 8) * MS, by: [0.0, 0.4] }, true);
        }
        assert_eq!((lift(&mut g, 80 * MS), g.is_gliding(), g.waits_until()), (None, false, Some(373 * MS)));
        let t = flick(&mut g, 1_000 * MS);
        assert_eq!((lift(&mut g, t + 300 * MS), g.waits_until()), (Some(Say::Stop), None));
    }

    #[test]
    fn fingers_that_scroll_on_take_the_stop_back() {
        let mut g = Glides::default();
        let t = flick(&mut g, MS) + 8 * MS;
        lift(&mut g, t);
        g.frame(t + 16 * MS, true);
        flick(&mut g, t + 50 * MS);
        assert!(!g.is_gliding() && g.waits_until().is_none() && !g.leave());
    }

    #[test]
    fn an_app_left_in_a_glide_had_a_stop_to_come() {
        let mut g = Glides::default();
        let t = flick(&mut g, MS) + 8 * MS;
        lift(&mut g, t);
        assert!(g.leave() && !g.leave() && !g.is_gliding());
        assert_eq!(g.on(FingerScroll::Touch { told: true }, true), None);
    }
}
