//! Scrolling: one way in for every scroll the seat gets, the input
//! library's and the check's test input alike, so that what a client is
//! sent for a scroll is decided in one place (D200: the compositor owns how
//! far a scroll moves, for every app).
//!
//! What a client is sent is `wl_pointer.axis` in surface points, the
//! protocol's unit: the same as a pointer motion, so a client takes it one
//! for one.
//!
//! A finger's scroll goes through one function of the finger's speed
//! (`Feel::factor`). The input library reports a trackpad's two-finger
//! travel at a constant gain, about 10.5 of its units a millimeter at every
//! speed (measured, T369; `UNITS_PER_MM`, touchpad.rs, says where it is from). Whether slow strokes should be damped is a
//! hypothesis from the owner's first trial ("even slow strokes moved way too
//! much"); the two values are ours, settled by trial on the hardware. A
//! wheel's clicks, a continuous source's amounts and a finger's stop are
//! sent as they come.
//!
//! The toolkits do not take what they are sent one for one: the same scroll
//! moves a GTK 4 list 2.5 points a point and a Chromium page 12. So a
//! finger's scroll is divided by its client's factor (`Toolkit::points`,
//! toolkit.rs) after the feel, and the same stroke moves every app's content
//! as far (D222, T755). Not a wheel's: its clicks are the toolkits' own to
//! scale. The protocol carries 256ths of a point, and one toolkit counts in
//! less fine steps (`Toolkit::steps`); what a step leaves out is sent with
//! the next (`Rest`), as a slow stroke divided by 12 would otherwise come out
//! short. The steps are of the app's own points, where its window is shown at
//! another size (app_scale.rs).
//! A client that reads a wheel's angle beside the distance is sent both
//! (`Toolkit::wheel_units`).
//!
//! Fingers that rest on a touchpad without moving are a hold (T449): the
//! pointer-gestures protocol's hold begin and end, sent to the pointer's
//! focus with their finger count, so that an app can stop a glide when
//! fingers come down (our apps stop one for two fingers, not for one). Only
//! holds of one or two fingers are sent: three and more stay with the
//! compositor, whose own gestures they are (T629).
//!
//! Two fingers that spread, close or turn are a pinch (T1025): its begin, its
//! changes (the scale since the begin, the turn and the travel since the last
//! change) and its end, sent the same way, as the input library gives them.
//! An app zooms by it. A pinch of three fingers or more is the compositor's
//! too, and so is every swipe (swipe.rs).
//!
//! One gesture at a time is sent, a hold or a pinch (`Holds`): a client gets
//! a begin, then exactly one end for it. Smithay keeps each client's gesture
//! objects paired as the focus moves (a cancel when the pointer leaves the
//! surface, no change and no end with no begin), so a pinch never goes on in
//! another window; we keep which touchpad's gesture is in progress. The
//! latest begin wins: any begin ends the gesture in progress (cancelled) and
//! starts its own, so that nothing waits on an end that never comes; a change
//! and an end are sent only from the touchpad whose gesture is in progress.
//! We also end it ourselves (cancelled) when a grab starts, the touchpad goes
//! away or the session is paused. A begin is not sent while a client's menu
//! holds the pointer and the pointer's focus is another client's surface.

use std::collections::VecDeque;

use smithay::{
    backend::input::{Axis, AxisSource, InputTime},
    input::pointer::{AxisFrame, GestureHoldBeginEvent, GestureHoldEndEvent, GesturePinchBeginEvent, GesturePinchEndEvent, GesturePinchUpdateEvent},
    utils::SERIAL_COUNTER,
};

use smithay::reexports::wayland_server::Resource;

use crate::state::Comp;

/// What fingers on a touchpad do that is no scroll and that an app is told.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// They rest.
    Hold,
    /// They spread, close or turn.
    Pinch,
}

/// How far a gesture is: it began (`fingers` of them), they moved (a pinch
/// only), or they lifted or began a gesture of another kind (`cancelled`).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Step {
    Begin { fingers: u32 },
    /// `by`: the travel of the fingers' middle since the last step;
    /// `scale`: since the begin, 1 there; `turn`: degrees clockwise since the
    /// last step.
    Change { by: [f64; 2], scale: f64, turn: f64 },
    End { cancelled: bool },
}

/// The hold or the pinch in progress, as sent to clients: the touchpad it
/// came from, and which of the two it is.
#[derive(Debug, Default)]
pub struct Holds {
    on: Option<(String, Kind)>,
}

impl Holds {
    /// What to send for a touchpad's gesture, in order. A begin ends the one
    /// in progress, from any touchpad, and is itself sent if `may_begin` and
    /// it is a hold of one or two fingers or a pinch of two; a change or an
    /// end is sent if it is of the gesture in progress.
    pub fn on(&mut self, device: &str, kind: Kind, step: Step, may_begin: bool) -> [Option<(Kind, Step)>; 2] {
        if let Step::Begin { fingers } = step {
            let ended = self.cancel();
            let of_an_app = fingers == 2 || (fingers == 1 && kind == Kind::Hold);
            if !may_begin || !of_an_app {
                return [ended, None];
            }
            self.on = Some((device.to_owned(), kind));
            return [ended, Some((kind, step))];
        }
        if !self.on.as_ref().is_some_and(|(d, k)| d == device && *k == kind) {
            return [None, None];
        }
        if matches!(step, Step::End { .. }) {
            self.on = None;
        }
        [Some((kind, step)), None]
    }

    /// The gesture in progress ends now, cancelled; what its touchpad still
    /// says of it is dropped.
    pub fn cancel(&mut self) -> Option<(Kind, Step)> {
        self.on.take().map(|(_, kind)| (kind, Step::End { cancelled: true }))
    }

    pub fn is_on(&self) -> bool {
        self.on.is_some()
    }

    /// A touchpad went away: its gesture in progress, if any, ends cancelled.
    pub fn removed(&mut self, device: &str) -> Option<(Kind, Step)> {
        if self.on.as_ref().is_some_and(|(d, _)| d == device) { self.cancel() } else { None }
    }
}

/// One scroll event as a device reports it. Each array is the horizontal
/// axis, then the vertical one.
pub struct Scroll {
    pub source: AxisSource,
    /// The amount on each axis: for a finger or a continuous source, in the
    /// input library's units (those of a pointer motion), with 0 at the end of
    /// a finger scroll; for a wheel, the library's amount for its clicks.
    pub amount: [Option<f64>; 2],
    /// A wheel's clicks, in 120ths of a click.
    pub v120: [Option<f64>; 2],
    pub time: InputTime,
    /// When the fingers were there, for their speed alone: the feel and the
    /// glide's launch. Our touchpad library spaces it evenly (pad_events.rs);
    /// else it is `time`.
    pub pace: InputTime,
    /// A stop that no glide is to follow: a finger was added, or the pad was left.
    pub is_cancelled: bool,
    /// The touchpad of a finger's scroll (edge_swipe.rs).
    pub pad: Option<crate::edge_swipe::Pad>,
}

/// How a finger's travel becomes scroll distance: each movement of the
/// fingers is multiplied by
///
/// `gain * v / (v + v_half) * (1 + (top - 1) * v² / (v² + v_grow²))`
///
/// where `v` is the fingers' speed (`Speed`), in the input library's units a
/// second. The first part damps slow strokes: `v_half` is the speed at which
/// half the gain is given (0: the gain at every speed). The second makes fast
/// ones go further: the factor grows toward `gain * top` as the fingers speed
/// up, half of that growth at `v_grow`; squared, so that it stays out of slow
/// strokes (T404: a flick on macOS goes further than the finger moved, which
/// a factor that only rises toward the gain cannot give). `top` 1 is no
/// growth. The same factor goes on both axes, so a stroke keeps its
/// direction.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Feel {
    pub gain: f64,
    pub v_half: f64,
    pub top: f64,
    pub v_grow: f64,
}

impl Feel {
    /// The built-in default (T404): slow strokes damped (half the gain at
    /// 130 units a second, about 12 mm/s of a trackpad's travel), fast ones
    /// growing toward 2.5 times, half of that at 5000 units a second. The
    /// owner tried it on the laptop and found fast scrolling better (relayed,
    /// 2026-12-22: "Fast scrolling: yes better."); before it the default was
    /// linear (gain 1, v_half 0, top 1), which the control socket still
    /// sets. Its `v_grow` is the one a `top` set alone grows with.
    pub const DEFAULT: Feel = Feel { gain: 1.0, v_half: 130.0, top: 2.5, v_grow: 5000.0 };
    pub const GAIN_MAX: f64 = 10.0;
    pub const V_HALF_MAX: f64 = 10_000.0;
    pub const TOP_MAX: f64 = 5.0;
    pub const V_GROW_MAX: f64 = 20_000.0;

    /// A feel from the control socket's values: `gain` above 0 and at most
    /// `GAIN_MAX`, `v_half` from 0 to `V_HALF_MAX`, `top` from 1 to
    /// `TOP_MAX`, `v_grow` above 0 and at most `V_GROW_MAX`.
    pub fn new(gain: f64, v_half: f64, top: f64, v_grow: f64) -> Result<Feel, String> {
        if !(gain.is_finite() && gain > 0.0 && gain <= Self::GAIN_MAX) {
            return Err(format!("gain is a number above 0 and at most {}", Self::GAIN_MAX));
        }
        if !(v_half.is_finite() && (0.0..=Self::V_HALF_MAX).contains(&v_half)) {
            return Err(format!("v_half is a number from 0 to {}", Self::V_HALF_MAX));
        }
        if !(top.is_finite() && (1.0..=Self::TOP_MAX).contains(&top)) {
            return Err(format!("top is a number from 1 to {}", Self::TOP_MAX));
        }
        if !(v_grow.is_finite() && v_grow > 0.0 && v_grow <= Self::V_GROW_MAX) {
            return Err(format!("v_grow is a number above 0 and at most {}", Self::V_GROW_MAX));
        }
        Ok(Feel { gain, v_half, top, v_grow })
    }

    /// What a movement made at `speed` (units a second) is multiplied by.
    pub fn factor(&self, speed: f64) -> f64 {
        let v = speed.max(0.0);
        // As before T404 when `top` is 1: the growth is then exactly 1.
        let slow = if self.v_half <= 0.0 { self.gain } else { self.gain * v / (v + self.v_half) };
        let fast = 1.0 + (self.top - 1.0) * v * v / (v * v + self.v_grow * self.v_grow);
        slow * fast
    }
}

/// The span the fingers' speed is measured over.
const WINDOW_US: u64 = 40_000;
/// A movement with none before it in its stroke: taken as made over one
/// report of a trackpad (125 a second).
const ONE_REPORT_US: u64 = 8_000;
/// A pause longer than this starts a new stroke.
const NEW_STROKE_US: u64 = 100_000;

/// The fingers' recent movements, for their speed.
#[derive(Debug, Default)]
pub struct Speed {
    /// Each movement in the window: when, and how long (a scroll's length over
    /// both axes, in units; a swipe's way, with its direction).
    recent: VecDeque<(u64, f64)>,
    /// When the movement before the window's first was made: the window's
    /// distance was travelled since then.
    before: Option<u64>,
}

impl Speed {
    pub fn reset(&mut self) {
        self.recent.clear();
        self.before = None;
    }

    /// A movement of `len` units at `t` microseconds; the fingers' speed, in
    /// units a second, over the last `WINDOW_US`.
    pub fn add(&mut self, t: u64, len: f64) -> f64 {
        let last = self.recent.back().map(|m| m.0).or(self.before);
        if last.is_some_and(|l| t < l || t - l > NEW_STROKE_US) {
            self.reset();
        }
        self.recent.push_back((t, len));
        while self.recent.len() > 1 && self.recent.front().is_some_and(|m| t - m.0 >= WINDOW_US) {
            self.before = self.recent.pop_front().map(|m| m.0);
        }
        let first = self.recent.front().map_or(t, |m| m.0);
        let span = match self.before {
            Some(b) => t - b,
            None => t - first + ONE_REPORT_US,
        }
        .max(1_000);
        let dist: f64 = self.recent.iter().map(|m| m.1).sum();
        dist / (span as f64 / 1e6)
    }
}

/// A scroll in steps of so many a point, on each axis, with what the last one
/// left out.
#[derive(Debug, Default)]
pub struct Rest([f64; 2]);

impl Rest {
    pub fn reset(&mut self) {
        self.0 = [0.0; 2];
    }

    /// What is sent of `v` points on an axis now.
    pub fn step(&mut self, axis: usize, v: f64, per: f64) -> f64 {
        let all = v + self.0[axis];
        let sent = (all * per).trunc() / per;
        self.0[axis] = all - sent;
        sent
    }
}

impl Comp {
    /// What the client under the pointer is sent for `v` points of a finger
    /// on an axis: the distance, divided by what its content makes of one, and
    /// the angle that goes with it where its toolkit reads one. Such a client
    /// gets the distance in steps of one unit of the angle, so that the two
    /// never differ.
    pub fn finger_step(&mut self, axis: usize, v: f64) -> (f64, Option<f64>) {
        let Some(surface) = self.seat.get_pointer().and_then(|p| p.current_focus()) else { return (v, None) };
        let toolkit = crate::toolkit::of(&surface);
        if !toolkit.is_corrected() {
            return (v, None);
        }
        let points = toolkit.points(self.window_of(&surface).map_or(0.0, |w| w.geometry().size.h.into()));
        match toolkit.wheel_units() {
            Some(units) => {
                let sent = self.scroll_rest.step(axis, v / points, units);
                (sent, Some(sent * units))
            }
            None if points == 1.0 => (v, None),
            None => (self.scroll_rest.step(axis, v / points, toolkit.steps() / crate::app_scale::of(&surface)), None),
        }
    }

    /// A scroll from the seat, sent to the client under the pointer as one
    /// axis frame.
    pub fn scroll_input(&mut self, mut s: Scroll) {
        // Before all else: one that is the desktop's stays so up to its lift, whatever comes.
        if self.edge_swipe(&s) {
            return;
        }
        // (Personal setup's page may be scrolled.)
        if self.input_is_taken() && !self.personal_setup_in_front() {
            return;
        }
        self.release_comes();
        // What began on a dark screen only lit it (unused.rs): of the fingers', all up to their lift.
        let fingers = matches!(s.source, AxisSource::Finger | AxisSource::Continuous);
        let is_lift = s.amount.iter().flatten().all(|v| *v == 0.0);
        if self.unused.only_lights {
            self.unused.is_scroll_swallowed = fingers && !is_lift;
            return;
        }
        if self.unused.is_scroll_swallowed {
            self.unused.is_scroll_swallowed = fingers && !is_lift;
            if fingers {
                return;
            }
        }
        // A row of desktops on its way is there, and the scroll goes to what is under the pointer then.
        if s.amount.iter().flatten().any(|v| *v != 0.0) && self.rows_rest() {
            self.pointer_follow();
        }
        let finger = matches!(s.source, AxisSource::Finger | AxisSource::Continuous);
        // An old button's grab keeps the focus in a window that a dialog holds
        // by now (dialogs.rs). Of a scroll only its end goes in, the fingers'
        // stop: it may have begun before.
        let focus = self.seat.get_pointer().and_then(|p| p.current_focus());
        if focus.and_then(|f| self.window_of(&f)).is_some_and(|w| self.holder(&w).is_some()) {
            s.amount = s.amount.map(|a| a.filter(|v| finger && *v == 0.0));
            s.v120 = [None; 2];
            if s.amount == [None; 2] {
                return;
            }
            self.glide_forget();
        }
        let mut frame = AxisFrame::new(s.time).source(s.source);
        let mut amount = s.amount;
        if s.source != AxisSource::Finger {
            self.glide_end();
        }
        // A finger's movement, through the feel: its factor from the
        // fingers' speed, on both axes.
        if s.source == AxisSource::Finger {
            let moved = amount.map(|a| a.unwrap_or(0.0));
            let len = moved[0].hypot(moved[1]);
            if len > 0.0 {
                if !std::mem::replace(&mut self.scroll_stroke, true)
                    && let Some(surface) = self.seat.get_pointer().and_then(|p| p.current_focus())
                {
                    crate::toolkit::stroke_begins(&surface);
                }
                let speed = self.scroll_speed.add(s.pace.micros(), len);
                let k = self.scroll_feel.factor(speed);
                amount = amount.map(|a| a.map(|v| v * k));
                self.glide_moved(s.time, s.pace, amount.map(|a| a.unwrap_or(0.0)));
                for (i, a) in amount.iter_mut().enumerate() {
                    if let Some(v) = *a {
                        let (sent, angle) = self.finger_step(i, v);
                        *a = Some(sent);
                        s.v120[i] = angle.or(s.v120[i]);
                    }
                }
            } else {
                self.scroll_stroke = false;
                self.scroll_speed.reset();
                // For an app that the compositor glides for, the stop is the
                // glide's to send (glide.rs).
                let stopped = s.amount.map(|a| a == Some(0.0));
                if stopped != [false; 2] && self.glide_lifted(s.time, (!s.is_cancelled).then_some(s.pace), stopped) {
                    return;
                }
                self.scroll_rest.reset();
            }
        }
        for (i, axis) in [Axis::Horizontal, Axis::Vertical].into_iter().enumerate() {
            if let Some(v) = amount[i] {
                // Fingers lifted: libinput's zero is the stop.
                if finger && s.amount[i] == Some(0.0) {
                    frame = frame.stop(axis);
                    continue;
                }
                frame = frame.value(axis, v);
                if let Some(d) = s.v120[i] {
                    frame = frame.v120(axis, d as i32);
                }
            } else if let Some(d) = s.v120[i] {
                frame = frame.value(axis, d * 15.0 / 120.0).v120(axis, d as i32);
            }
        }
        let pointer = self.seat.get_pointer().unwrap();
        pointer.axis(self, frame);
        pointer.frame(self);
    }

    /// A touchpad's hold or pinch, from the seat or the check's test input:
    /// sent to the pointer's focus (Smithay keeps it to that surface's client).
    pub fn gesture_input(&mut self, device: &str, kind: Kind, step: Step, time: InputTime) {
        // What was in progress ended with the lock, and its end, when it comes,
        // ends nothing.
        if self.input_is_taken() {
            return;
        }
        // (Not as fingers rest or lift: the one that has just clicked does.)
        if kind == Kind::Pinch {
            self.release_comes();
        }
        // What began on a dark screen only lit it (unused.rs): all of it, up to its end.
        match step {
            Step::Begin { .. } => {
                self.unused.swallowed_gesture = self.unused.only_lights.then(|| device.to_owned());
                if self.unused.only_lights {
                    return;
                }
            }
            Step::Change { .. } if self.unused.swallowed_gesture.as_deref() == Some(device) => return,
            Step::End { .. } if self.unused.swallowed_gesture.take_if(|d| d == device).is_some() => return,
            _ => {}
        }
        // A client's menu keeps the pointer's focus where it was when it
        // opened (from the keyboard, another client's surface): a gesture
        // begun then is not that other client's to have.
        // (`client_grab` outlives its grab: the pointer's grab says whether
        // that menu's is the one held now.)
        let pointer = self.seat.get_pointer();
        let focus_client = pointer.as_ref().and_then(|p| p.current_focus()).and_then(|s| s.client()).map(|c| c.id());
        let held = pointer.as_ref().and_then(|p| p.with_grab(|serial, g| (serial, g.is::<smithay::desktop::PopupPointerGrab<Comp>>())));
        let menu_client = self
            .client_grab
            .as_ref()
            .filter(|g| g.popup_root.is_some() && held == Some((g.serial, true)))
            .map(|g| g.client.clone());
        // Three or four that rest on a row of desktops on its way hold it (swipe.rs).
        match (kind, step) {
            (Kind::Hold, Step::Begin { fingers }) if self.screens[self.pointer_screen()].row.goes() => self.swipe_begins(device, fingers),
            (Kind::Hold, Step::End { cancelled }) => self.swipe_lifts(device, cancelled, time),
            _ => {}
        }
        let may_begin = menu_client.is_none() || menu_client == focus_client;
        let sends = self.holds.on(device, kind, step, may_begin);
        // Two fingers stop a glide, as in our own apps (kit/docs/scrolling.md,
        // "Fingers that rest"): one is a pointer about to move, and more than
        // two do not scroll. (A pinch's hold came before it, but not from
        // fingers that move as they land.)
        if step == (Step::Begin { fingers: 2 }) {
            self.glide_touched(sends[1].is_some_and(|(kind, _)| kind == Kind::Hold));
        }
        for sent in sends {
            self.send_gesture(sent, time);
        }
    }

    /// The hold or the pinch in progress, if any, ends now, cancelled, and a
    /// glide with it (glide.rs): before a grab starts (while the pointer's
    /// focus is still its surface), at a pause.
    pub fn cancel_hold(&mut self) {
        self.glide_leave();
        self.swipe_ends();
        let sent = self.holds.cancel();
        self.send_gesture(sent, InputTime::now());
    }

    /// A touchpad went away, with its gesture in progress if it had one.
    pub fn hold_device_removed(&mut self, device: &str) {
        self.glide_end();
        self.swipe_device_removed(device);
        self.edge_swipe_device_removed(device);
        let sent = self.holds.removed(device);
        self.send_gesture(sent, InputTime::now());
    }

    fn send_gesture(&mut self, sent: Option<(Kind, Step)>, time: InputTime) {
        let (Some((kind, step)), Some(pointer)) = (sent, self.seat.get_pointer()) else { return };
        let serial = SERIAL_COUNTER.next_serial();
        match (kind, step) {
            (Kind::Hold, Step::Begin { fingers }) => pointer.gesture_hold_begin(self, &GestureHoldBeginEvent { serial, time, fingers }),
            (Kind::Hold, Step::End { cancelled }) => pointer.gesture_hold_end(self, &GestureHoldEndEvent { serial, time, cancelled }),
            (Kind::Hold, Step::Change { .. }) => {}
            (Kind::Pinch, Step::Begin { fingers }) => pointer.gesture_pinch_begin(self, &GesturePinchBeginEvent { serial, time, fingers }),
            (Kind::Pinch, Step::Change { by, scale, turn }) => {
                pointer.gesture_pinch_update(self, &GesturePinchUpdateEvent { time, delta: (by[0], by[1]).into(), scale, rotation: turn })
            }
            (Kind::Pinch, Step::End { cancelled }) => pointer.gesture_pinch_end(self, &GesturePinchEndEvent { serial, time, cancelled }),
        }
    }

    /// The feel of finger scrolling changed now (the control socket's
    /// `set_scrolling`).
    pub fn set_scroll_feel(&mut self, feel: Feel) {
        self.scroll_feel = feel;
        self.scroll_speed.reset();
        tracing::info!("finger scrolling: gain {}, v_half {} units/s, top {}, v_grow {} units/s", feel.gain, feel.v_half, feel.top, feel.v_grow);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    type Gesture = (Kind, Step);

    fn begin(fingers: u32) -> Gesture {
        (Kind::Hold, Step::Begin { fingers })
    }

    fn end(cancelled: bool) -> Gesture {
        (Kind::Hold, Step::End { cancelled })
    }

    fn pinch(step: Step) -> Gesture {
        (Kind::Pinch, step)
    }

    fn spread(scale: f64) -> Gesture {
        pinch(Step::Change { by: [0.0, 0.0], scale, turn: 0.0 })
    }

    fn sent(g: Option<Gesture>) -> String {
        let Some((kind, step)) = g else { return "-".into() };
        let of = if kind == Kind::Pinch { "pinch " } else { "" };
        match step {
            Step::Begin { fingers } => format!("{of}begin {fingers}"),
            Step::Change { scale, .. } => format!("{of}{scale}"),
            Step::End { cancelled } => format!("{of}end {cancelled}"),
        }
    }

    /// What the client is sent for a sequence, in order.
    fn run(h: &mut Holds, events: &[(&str, Gesture)]) -> Vec<String> {
        events.iter().flat_map(|&(d, (kind, step))| h.on(d, kind, step, true)).flatten().map(|e| sent(Some(e))).collect()
    }

    #[test]
    fn a_pinch_goes_from_its_begin_to_one_end() {
        let mut h = Holds::default();
        // The fingers rested first, as the input library says it.
        let got = run(&mut h, &[
            ("a", begin(2)),
            ("a", end(true)),
            ("a", pinch(Step::Begin { fingers: 2 })),
            ("a", spread(1.25)),
            ("a", spread(1.5)),
            ("a", pinch(Step::End { cancelled: false })),
        ]);
        assert_eq!(got, ["begin 2", "end true", "pinch begin 2", "pinch 1.25", "pinch 1.5", "pinch end false"]);
        assert!(run(&mut h, &[("a", spread(2.0)), ("a", pinch(Step::End { cancelled: false }))]).is_empty(), "after its end");
    }

    #[test]
    fn a_pinch_and_a_hold_are_one_at_a_time() {
        let mut h = Holds::default();
        // One that begins ends the other, of the kind that was on, and what
        // the first still says is dropped.
        let got = run(&mut h, &[
            ("a", pinch(Step::Begin { fingers: 2 })),
            ("b", begin(1)),
            ("a", spread(1.5)),
            ("a", pinch(Step::End { cancelled: false })),
            ("a", end(false)),
            ("b", end(false)),
        ]);
        assert_eq!(got, ["pinch begin 2", "pinch end true", "begin 1", "end false"]);
        // A change is sent only from the touchpad whose pinch it is.
        let got = run(&mut h, &[("a", pinch(Step::Begin { fingers: 2 })), ("b", spread(3.0))]);
        assert_eq!(got, ["pinch begin 2"]);
        assert_eq!(sent(h.removed("a")), "pinch end true", "its touchpad gone");
    }

    #[test]
    fn a_pinch_of_other_than_two_fingers_is_not_sent() {
        let mut h = Holds::default();
        for fingers in [0, 1, 3, 4, 5] {
            assert!(run(&mut h, &[("a", pinch(Step::Begin { fingers })), ("a", spread(1.5)), ("a", pinch(Step::End { cancelled: false }))]).is_empty(), "{fingers}");
        }
    }

    #[test]
    fn two_touchpads_holds_overlapping_the_latest_begin_wins() {
        let mut h = Holds::default();
        let got = run(&mut h, &[("a", begin(2)), ("b", begin(2)), ("a", end(false)), ("b", end(false))]);
        assert_eq!(got, ["begin 2", "end true", "begin 2", "end false"]);
    }

    #[test]
    fn a_begin_never_ended_ends_at_the_next() {
        let mut h = Holds::default();
        let got = run(&mut h, &[("a", begin(2)), ("a", begin(2)), ("a", end(false))]);
        assert_eq!(got, ["begin 2", "end true", "begin 2", "end false"]);
        // And another touchpad's, after one that never ended.
        let got = run(&mut h, &[("a", begin(2)), ("b", begin(1)), ("b", end(true))]);
        assert_eq!(got, ["begin 2", "end true", "begin 1", "end true"]);
    }

    #[test]
    fn a_begin_has_exactly_one_end() {
        let mut h = Holds::default();
        assert!(run(&mut h, &[("a", end(false))]).is_empty(), "an end with none in progress");
        assert_eq!(run(&mut h, &[("a", begin(2))]), ["begin 2"]);
        assert_eq!(sent(h.cancel()), "end true", "a grab or a pause");
        assert_eq!(sent(h.cancel()), "-");
        assert!(run(&mut h, &[("a", end(false))]).is_empty(), "the touchpad's own end after it");
        assert_eq!(run(&mut h, &[("a", begin(1))]), ["begin 1"]);
        assert_eq!(sent(h.removed("b")), "-", "another touchpad gone");
        assert_eq!(sent(h.removed("a")), "end true", "its own touchpad gone");
        assert!(run(&mut h, &[("a", end(false))]).is_empty());
    }

    #[test]
    fn three_fingers_and_more_are_not_sent() {
        let mut h = Holds::default();
        for n in [0, 3, 4, 5] {
            assert!(run(&mut h, &[("a", begin(n)), ("a", end(false))]).is_empty());
        }
        // A three-finger begin is the latest: the hold in progress ends.
        assert_eq!(run(&mut h, &[("a", begin(2)), ("b", begin(3)), ("a", end(false))]), ["begin 2", "end true"]);
    }

    #[test]
    fn a_begin_that_may_not_be_sent_still_ends_the_one_in_progress() {
        let mut h = Holds::default();
        assert_eq!(run(&mut h, &[("a", begin(2))]), ["begin 2"]);
        let got: Vec<_> = h.on("a", Kind::Hold, Step::Begin { fingers: 2 }, false).into_iter().map(sent).collect();
        assert_eq!(got, ["end true", "-"]);
        assert!(run(&mut h, &[("a", end(false))]).is_empty());
    }

    #[test]
    fn factor_is_the_gain_at_full_speed_and_half_at_v_half() {
        let f = Feel::new(1.5, 100.0, 1.0, 1300.0).unwrap();
        assert_eq!(f.factor(100.0), 0.75);
        assert!((f.factor(1e9) - 1.5).abs() < 1e-6);
        assert_eq!(f.factor(0.0), 0.0);
        assert_eq!(f.factor(-5.0), 0.0);
        // Rises with the speed.
        let mut last = 0.0;
        for v in [1.0, 10.0, 50.0, 200.0, 500.0, 5000.0] {
            let k = f.factor(v);
            assert!(k > last, "{v}: {k} after {last}");
            last = k;
        }
    }

    #[test]
    fn v_half_zero_is_a_constant_gain() {
        let f = Feel::new(0.7, 0.0, 1.0, 1300.0).unwrap();
        for v in [0.0, 1.0, 200.0, 1e6] {
            assert_eq!(f.factor(v), 0.7);
        }
    }

    #[test]
    fn top_one_is_the_curve_without_growth() {
        // Whatever v_grow: gain * v / (v + v_half), as before T404.
        for grow in [1.0, 1300.0, 20_000.0] {
            let f = Feel::new(1.5, 100.0, 1.0, grow).unwrap();
            for v in [0.0, 3.0, 100.0, 777.0, 1e6] {
                assert_eq!(f.factor(v), 1.5 * v / (v + 100.0), "{grow} {v}");
            }
        }
    }

    #[test]
    fn growth_goes_above_the_gain_toward_gain_times_top() {
        let f = Feel::new(1.0, 0.0, 2.0, 1000.0).unwrap();
        assert_eq!(f.factor(0.0), 1.0);
        // Half the growth at v_grow.
        assert!((f.factor(1000.0) - 1.5).abs() < 1e-12);
        assert!((f.factor(1e7) - 2.0).abs() < 1e-6);
        assert!(f.factor(1e9) <= 2.0);
        // Rises with the speed, and is continuous: no step between neighbours.
        let mut last = f.factor(0.0);
        let mut v = 1.0;
        while v < 1e6 {
            let k = f.factor(v);
            assert!(k >= last, "{v}: {k} after {last}");
            assert!(k - last < 0.01, "{v}: a step of {}", k - last);
            last = k;
            v *= 1.01;
        }
    }

    #[test]
    fn growth_stays_out_of_slow_strokes() {
        // The first value T404 offers (top 2.5, v_grow 5000) and its earlier
        // comparison (top 2, v_grow 1300) against the slow damping alone (E:
        // v_half 130), at 10 and 30 mm/s of a trackpad's travel (about 10.5
        // units a millimeter): within 1% and 6%.
        let e = Feel::new(1.0, 130.0, 1.0, 1300.0).unwrap();
        for (top, grow) in [(2.5, 5000.0), (2.0, 1300.0)] {
            let p = Feel::new(1.0, 130.0, top, grow).unwrap();
            for (v, within) in [(105.0, 0.01), (315.0, 0.06)] {
                let r = p.factor(v) / e.factor(v);
                assert!(r >= 1.0 && r - 1.0 < within, "{top} {grow} {v}: {r}");
            }
            // And above one at a flick's speed, where the damping alone is not.
            assert!(e.factor(5000.0) < 1.0 && p.factor(5000.0) > 1.5, "{top} {grow}");
        }
    }

    #[test]
    fn the_default_is_t404s_curve() {
        assert_eq!(Feel::DEFAULT, Feel::new(1.0, 130.0, 2.5, 5000.0).unwrap());
        let f = Feel::DEFAULT;
        // Half the gain, near enough, at 130 a second (the growth adds under 0.2%).
        assert!((f.factor(130.0) - 0.5).abs() < 0.001, "{}", f.factor(130.0));
        // Damped below the gain at an ordinary stroke's speed (750 a second,
        // about 70 mm/s), above it from a brisk one (2000), toward 2.5.
        assert!((f.factor(750.0) - 0.8804).abs() < 0.0001, "{}", f.factor(750.0));
        assert!(f.factor(2000.0) > 1.0);
        assert!((f.factor(5000.0) - 1.7057).abs() < 0.0001, "{}", f.factor(5000.0));
        assert!(f.factor(1e7) < 2.5 && f.factor(1e7) > 2.49);
        let mut last = 0.0;
        for v in [1.0, 10.0, 105.0, 315.0, 1000.0, 3000.0, 10_000.0, 50_000.0] {
            let k = f.factor(v);
            assert!(k > last, "{v}: {k} after {last}");
            last = k;
        }
    }

    #[test]
    fn values_out_of_bounds_are_refused() {
        for (g, h) in [(0.0, 10.0), (-1.0, 10.0), (10.5, 10.0), (f64::NAN, 10.0), (1.0, -1.0), (1.0, 20_000.0), (1.0, f64::INFINITY)] {
            assert!(Feel::new(g, h, 1.0, 1300.0).is_err(), "{g} {h}");
        }
        for (top, grow) in [(0.99, 1300.0), (5.5, 1300.0), (f64::NAN, 1300.0), (2.0, 0.0), (2.0, -5.0), (2.0, 30_000.0), (2.0, f64::INFINITY)] {
            assert!(Feel::new(1.0, 130.0, top, grow).is_err(), "{top} {grow}");
        }
        assert!(Feel::new(10.0, 0.0, 1.0, 1300.0).is_ok());
        assert!(Feel::new(0.01, 10_000.0, 5.0, 20_000.0).is_ok());
    }

    #[test]
    fn an_isolated_movement_is_taken_over_one_report() {
        // A movement with none before it in its stroke: over 8 ms.
        let mut s = Speed::default();
        assert!((s.add(3_000_000, 2.0) - 250.0).abs() < 1e-6);
    }

    #[test]
    fn a_slow_restart_after_a_pause_does_not_inherit_the_speed() {
        let mut s = Speed::default();
        let mut t = 1_000_000;
        for _ in 0..10 {
            t += 8_000;
            s.add(t, 40.0); // 5,000 units a second
        }
        // 150 ms of nothing, then a crawl: 1 unit every 8 ms.
        t += 150_000;
        assert!((s.add(t, 1.0) - 125.0).abs() < 1e-6);
        t += 8_000;
        assert!((s.add(t, 1.0) - 125.0).abs() < 1e-6);
    }

    #[test]
    fn speed_of_a_steady_stroke() {
        // 6 units every 8 ms: 750 units a second, from the first movement on.
        let mut s = Speed::default();
        for i in 0..20u64 {
            let v = s.add(1_000_000 + i * 8_000, 6.0);
            assert!((v - 750.0).abs() < 1e-6, "movement {i}: {v}");
        }
    }

    #[test]
    fn speed_follows_a_slowing_stroke_within_the_window() {
        let mut s = Speed::default();
        let mut t = 0;
        for _ in 0..10 {
            t += 8_000;
            s.add(t, 8.0);
        }
        // Then 1 unit every 8 ms: after 40 ms, only the slow movements count.
        let mut v = 0.0;
        for _ in 0..5 {
            t += 8_000;
            v = s.add(t, 1.0);
        }
        assert!((v - 125.0).abs() < 1e-6, "{v}");
    }

    #[test]
    fn a_pause_or_a_clock_going_back_starts_a_new_stroke() {
        let mut s = Speed::default();
        s.add(1_000_000, 50.0);
        s.add(1_008_000, 50.0);
        // 200 ms later: as a first movement, over one report.
        assert!((s.add(1_208_000, 4.0) - 500.0).abs() < 1e-6);
        // A time before the last: the same.
        assert!((s.add(1_100_000, 4.0) - 500.0).abs() < 1e-6);
        s.reset();
        assert!((s.add(5, 8.0) - 1000.0).abs() < 1e-6);
    }
}
