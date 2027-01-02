//! What the fingers are doing.
//!
//! It is decided once for a number of fingers, by what they do first, and
//! stands until that number changes. Before that they are open: they may rest
//! long enough to be a hold, and then still move and be something else.

use crate::{
    Button, Description, Event, Fact, Frame, Hold, Pinch, SecondaryClick, Settings, Swipe, What,
    clock::Clock,
    contacts::{Around, Finger, Held, SAME_WAY, Standing, counts, follow, is_low},
    pointer,
    vector::{Vector, add, cross, dot, length, mean, sub, times, turn},
};
use rouge_touchpad_trace::Prop;

// The travel that says what fingers are doing, in millimeters from where they
// were when they began. All ours, to be felt: the shorter, the sooner the
// content moves, and the more a resting or landing finger's wobble counts.

/// One finger moves the pointer.
const POINTER_MM: f64 = 0.3;
/// Two scroll: their middle has gone so far, both the same way.
const SCROLL_MM: f64 = 0.6;
/// For "both the same way": each has gone at least this,
const EACH_MM: f64 = 0.2;
/// and their ways are within 60 degrees of each other (`SAME_WAY`).
/// Two pinch: not going the same way, each is this much nearer to or farther
/// from their middle, or has gone this far around it. More than a scroll's, as
/// a finger that lags in a scroll changes the gap too.
const PINCH_MM: f64 = 1.5;
/// Three or four swipe: their middle has gone so far (more fingers wobble
/// more, and a swipe is long).
const SWIPE_MM: f64 = 1.5;
/// Fingers that have rested so long are a hold (a person's finger: longer
/// than a tap takes).
const HOLD_US: u64 = 180_000;
/// The travel up to the threshold is not thrown in at the first step, which
/// would jump, nor dropped. It is owed, and each later step pays some of it
/// back: at most this share of the step's own length, in the direction the
/// fingers first went. So it is paid only while they move.
const REPAID: f64 = 0.5;
/// One finger left of a gesture points again once it has been alone this long,
/// from where it is then: within it nothing moves, so that fingers that lift
/// unevenly never nudge the pointer (our choice, to be felt).
const REST_US: u64 = 100_000;
/// A frame this much older than the last is a clock that started over: what
/// was going on is ended. A lesser step back is taken as no time at all.
const STARTED_OVER_US: u64 = 1_000_000;
/// With the button down, and just after it is let go, the fingers move the
/// pointer only once one has gone this far: a tip that presses or lets go
/// rolls a little, and a click must stay where it was aimed (our choice, to
/// be felt).
const CLICK_STILL_MM: f64 = 1.5;
/// A bottom corner for the secondary click is the bottom, this share of the
/// width from its side (our choice: under half, so the middle stays primary).
const CORNER_SHARE: f64 = 0.4;
/// A tap is fingers that all lift within this of the first landing: the time
/// after which they are a hold instead, so that no touch is both,
const TAP_US: u64 = HOLD_US;
/// none having gone as far as this from where it landed (a tip flattens and
/// rolls as it strikes; our choice, to be felt). One finger does not wait for
/// it: a small nudge with a fresh touch is the commonest thing done on a pad,
/// so the pointer starts at `POINTER_MM`, and a tap may move it by less than
/// its wobble.
const TAP_MM: f64 = 1.5;
/// Two and three fingers do wait, while their touch can still be a tap: they
/// go this far before anything, so that a click with two does not scroll
/// first (our choice, to be felt).
const TAP_WAIT_MM: f64 = 1.5;
/// With tap and drag on, a tap's button stays down this long for a finger to
/// come back and drag (our choice, to be felt: the second touch of a double
/// tap comes well within it, and a lone tap's release is late by it).
const DRAG_WAIT_US: u64 = 250_000;
/// After a key that writes, a built-in pad does nothing for this long. From
/// published measurements of typing (Dhakal, Feit, Kristensson and Oulasvirta,
/// "Observations on Typing from 136 Million Keystrokes", CHI 2018): between two
/// keys lie 239 ms on average, with a standard deviation of 111. This is a
/// little over the average and one and a half of those, so that a hand does
/// not count between two keys of ordinary typing.
const TYPING_US: u64 = 400_000;
/// A finger that moved this lately when a key came was in use, and goes on.
const MOVING_US: u64 = 100_000;

#[derive(Clone, Copy, Debug)]
enum Doing {
    /// Nothing is on the pad.
    Nothing,
    /// Fingers that have not said what they are doing.
    Open { since: u64, may_hold: bool, is_held: bool, least_mm: f64 },
    Pointer { owed: Vector },
    Scroll { owed: Vector },
    Swipe { owed: Vector },
    Pinch { scale: f64 },
    /// Fingers left over from a gesture: nothing, until all lift or one more
    /// comes. A single one is open again from `free_at`, an even time.
    Spent { free_at: Option<u64> },
    /// A button is down: the finger that has gone farthest moves the pointer,
    /// and nothing else happens, however many rest beside it.
    Drag { is_moving: bool, owed: Vector },
}

/// The fingers from the first landing to the last lift.
#[derive(Clone, Copy, Debug)]
struct Touch {
    since: u64,
    /// The most there have been at once.
    fingers: u32,
    is_tap: bool,
}

/// The button a tap holds down, with tap and drag on.
#[derive(Clone, Copy, Debug)]
enum TapHeld {
    /// For a finger to come back, until then.
    Waiting { until: u64 },
    /// It did: the button is down until it lifts.
    Dragging,
}

/// One touchpad's fingers, frame by frame.
pub struct Pad {
    description: Description,
    settings: Settings,
    fingers: Vec<Finger>,
    /// The contacts that are not: held back, and palms.
    aside: Vec<Finger>,
    /// How many are on the pad, tracked or not.
    count: u32,
    doing: Doing,
    /// The buttons the pad itself reports, at the last frame.
    pressed: Vec<Button>,
    /// What a press of a pad that is one button was told as.
    told_as: Option<Button>,
    /// The pad's width and height, in millimeters.
    size: Vector,
    touch: Touch,
    tap_held: Option<TapHeld>,
    is_gliding: bool,
    /// When the last key that writes was pressed, and whether the lid is shut.
    key_at: Option<u64>,
    is_shut: bool,
    clock: Clock,
    /// The last frame's arrival.
    got: u64,
    /// The times of whatever is told now (`Event`).
    t: u64,
    even: u64,
}

impl Pad {
    pub fn new(description: &Description, settings: Settings) -> Pad {
        let clock = Clock::new(description.header.msc);
        let axes = &description.header.axes;
        let mm = |a: &rouge_touchpad_trace::Axis| f64::from(a.max.saturating_sub(a.min)) / f64::from(a.res.max(1));
        let size = [mm(&axes.x), mm(&axes.y)];
        let (fingers, pressed) = (Vec::new(), Vec::new());
        Pad {
            description: description.clone(),
            settings,
            fingers,
            aside: Vec::new(),
            count: 0,
            doing: Doing::Nothing,
            pressed,
            told_as: None,
            size,
            touch: Touch { since: 0, fingers: 0, is_tap: false },
            tap_held: None,
            is_gliding: false,
            key_at: None,
            is_shut: false,
            clock,
            got: 0,
            t: 0,
            even: 0,
        }
    }

    /// One whole frame, its own time in microseconds; what it made is added
    /// to `out`.
    pub fn frame(&mut self, frame: &Frame, out: &mut Vec<Event>) {
        if frame.t.saturating_add(STARTED_OVER_US) < self.got {
            self.end(self.got, out);
            (self.got, self.t, self.even) = (0, 0, 0);
            self.key_at = None;
        }
        let got = frame.t.max(self.got);
        self.tick(got, out);
        if self.is_shut {
            (self.got, self.t) = (got, got.max(self.t));
            return;
        }
        let time = self.clock.read(got, frame.msc);
        // How long since the last frame: by either clock, the longer.
        let gap = (got - self.got).max(time.at.saturating_sub(self.even));
        self.got = got;
        self.t = got.max(self.t);
        self.even = time.at.max(self.even);

        let mut all = std::mem::take(&mut self.fingers);
        all.append(&mut self.aside);
        let mut all = follow(&mut all, &frame.c, &self.description, &time, gap, got);
        let around = Around {
            got,
            is_down: !frame.btn.is_empty(),
            is_typing: self.key_at.is_some_and(|at| got < at.saturating_add(TYPING_US)),
            is_pressure_pad: self.description.header.props.contains(&Prop::Pressurepad),
            is_built_in: self.description.is_built_in,
            size: self.size,
        };
        let is_dropped = counts(&mut all, &around);
        (self.fingers, self.aside) = all.drain(..).partition(|f| f.standing == Standing::Finger);
        let tracked = self.fingers.len() as u32;
        let count = tracked.max(frame.n.saturating_sub(self.aside.len() as u32));
        // A touch that turns out to hold a palm or a thumb is no tap.
        self.touch.is_tap &= !is_dropped;
        let before = std::mem::replace(&mut self.count, count);
        // Every finger new, and none unseen: the ones before have lifted.
        let is_touch = count > 0 && (before == 0 || (count == tracked && self.fingers.iter().all(|f| f.is_new)));
        let is_pressing = self.pressed.is_empty() && !frame.btn.is_empty();
        let is_let_go = !self.pressed.is_empty() && frame.btn.is_empty();

        if is_pressing {
            // What was going on ends, and no glide comes of it.
            self.close(true, out);
            self.release_tap(out);
        }
        if is_touch {
            self.close(is_dropped, out);
            if matches!(self.tap_held, Some(TapHeld::Waiting { .. })) && count == 1 && frame.btn.is_empty() {
                self.tap_held = Some(TapHeld::Dragging);
            } else {
                self.release_tap(out);
            }
            self.tell(What::Touched, out);
            let is_tap = self.settings.tap_to_click && !self.is_gliding;
            // The caller stops the glide at this touch.
            self.is_gliding = false;
            self.touch = Touch { since: got, fingers: count, is_tap };
        }
        // Whether it can still be a tap.
        let has_left = self.fingers.iter().any(|f| length(sub(f.at, f.born)) >= TAP_MM);
        self.touch.fingers = self.touch.fingers.max(count);
        self.touch.is_tap &= !has_left && got.saturating_sub(self.touch.since) <= TAP_US && frame.btn.is_empty();

        let is_tap_drag = count > 0 && matches!(self.tap_held, Some(TapHeld::Dragging));
        if !frame.btn.is_empty() || is_let_go || is_tap_drag {
            if is_pressing || !matches!(self.doing, Doing::Drag { .. }) {
                self.start_drag();
            }
            self.drag(out);
        } else if count == 0 {
            self.close(is_dropped, out);
            if before > 0 {
                self.lift(got, out);
            }
        } else if is_touch {
            self.open(0.0);
        } else if count > before || is_dropped {
            self.close(true, out);
            self.open(0.0);
        } else if count < before {
            let is_left_over = matches!(self.doing, Doing::Scroll { .. } | Doing::Swipe { .. } | Doing::Pinch { .. } | Doing::Spent { .. });
            self.close(false, out);
            if is_left_over {
                self.doing = Doing::Spent { free_at: (count == 1).then(|| self.even + REST_US) };
            } else {
                self.open(0.0);
            }
        } else {
            if let Doing::Spent { free_at: Some(free_at) } = self.doing
                && self.even >= free_at
            {
                // From where it was before this frame's step; and no hold of
                // it, which would stop a glide in other toolkits' apps.
                for f in &mut self.fingers {
                    f.anchor = sub(f.at, f.step);
                }
                self.doing = Doing::Open { since: self.t, may_hold: false, is_held: false, least_mm: 0.0 };
            }
            self.moved(out);
        }

        self.buttons(&frame.btn, out);
        if is_let_go {
            self.close(false, out);
            if count > 0 {
                self.open(CLICK_STILL_MM);
            }
        }
    }

    /// The last finger lifted: a tap is a click now, and a tap's drag is over.
    fn lift(&mut self, got: u64, out: &mut Vec<Event>) {
        let was_drag = matches!(self.tap_held, Some(TapHeld::Dragging));
        self.release_tap(out);
        if !std::mem::take(&mut self.touch.is_tap) || got.saturating_sub(self.touch.since) > TAP_US {
            return;
        }
        let which = match self.touch.fingers {
            1 => Button::Left,
            2 => Button::Right,
            3 => Button::Middle,
            _ => return,
        };
        self.tell(What::Button { which, is_down: true }, out);
        // The second tap of two is a click of its own, and waits for nothing.
        if which == Button::Left && self.settings.tap_and_drag && !was_drag {
            self.tap_held = Some(TapHeld::Waiting { until: self.t.saturating_add(DRAG_WAIT_US) });
        } else {
            self.tell(What::Button { which, is_down: false }, out);
        }
    }

    fn release_tap(&mut self, out: &mut Vec<Event>) {
        if self.tap_held.take().is_some() {
            self.tell(What::Button { which: Button::Left, is_down: false }, out);
        }
    }

    /// Tells what the buttons did. A pad with a right button of its own says
    /// which is which; one that is a single button is told apart here.
    fn buttons(&mut self, now: &[Button], out: &mut Vec<Event>) {
        if self.description.header.buttons.contains(&Button::Right) {
            for which in [Button::Left, Button::Right, Button::Middle] {
                let is_down = now.contains(&which);
                if is_down != self.pressed.contains(&which) {
                    self.tell(What::Button { which, is_down }, out);
                }
            }
        } else if now.is_empty() {
            if let Some(which) = self.told_as.take() {
                self.tell(What::Button { which, is_down: false }, out);
            }
        } else if self.told_as.is_none() {
            let which = self.which();
            self.told_as = Some(which);
            self.tell(What::Button { which, is_down: true }, out);
        }
        self.pressed = now.to_vec();
    }

    /// Which button a press of the whole pad means.
    fn which(&self) -> Button {
        let is_right_corner = match self.settings.secondary_click {
            SecondaryClick::TwoFingers => {
                return match self.count {
                    2 => Button::Right,
                    3 => Button::Middle,
                    _ => Button::Left,
                };
            }
            SecondaryClick::BottomRight => true,
            SecondaryClick::BottomLeft => false,
        };
        // The finger that presses is the lowest.
        let Some(at) = self.every_finger().map(|f| f.at).max_by(|a, b| a[1].total_cmp(&b[1])) else { return Button::Left };
        let from_side = if is_right_corner { self.size[0] - at[0] } else { at[0] };
        if is_low(at, self.size) && from_side <= self.size[0] * CORNER_SHARE { Button::Right } else { Button::Left }
    }

    /// Every contact that is no palm: a thumb held back may well be what
    /// presses.
    fn every_finger(&self) -> impl Iterator<Item = &Finger> {
        self.fingers.iter().chain(self.aside.iter().filter(|f| f.standing != Standing::Palm))
    }

    /// A button went down: the fingers drag from where they are.
    fn start_drag(&mut self) {
        for f in self.fingers.iter_mut().chain(&mut self.aside) {
            f.anchor = f.at;
        }
        self.doing = Doing::Drag { is_moving: false, owed: [0.0; 2] };
    }

    /// The finger that has gone farthest since it landed or the button went
    /// down moves the pointer.
    fn drag(&mut self, out: &mut Vec<Event>) {
        let Doing::Drag { mut is_moving, mut owed } = self.doing else { return };
        let far = |f: &Finger| length(sub(f.at, f.anchor));
        let Some(mover) = self.every_finger().max_by(|a, b| far(a).total_cmp(&far(b))) else { return };
        let (step, speed) = (mover.step, mover.speed);
        if !is_moving && far(mover) >= CLICK_STILL_MM {
            (is_moving, owed) = (true, sub(sub(mover.at, mover.anchor), step));
        }
        if is_moving && step != [0.0; 2] {
            let raw_mm = repay(&mut owed, step);
            let points = times(raw_mm, pointer::gain(speed, self.settings.speed));
            self.tell(What::Motion { points, raw_mm }, out);
        }
        self.doing = Doing::Drag { is_moving, owed };
    }

    /// Time passed with no frame.
    pub fn tick(&mut self, now_us: u64, out: &mut Vec<Event>) {
        while let Some(due) = self.wake_at().filter(|due| *due <= now_us) {
            // Due before now, and never before what was told last.
            self.t = self.t.max(due);
            self.even += due.saturating_sub(self.got);
            if matches!(self.tap_held, Some(TapHeld::Waiting { until }) if until == due) {
                self.release_tap(out);
            } else if let Doing::Open { since, may_hold, least_mm, .. } = self.doing {
                self.doing = Doing::Open { since, may_hold, is_held: true, least_mm };
                self.touch.is_tap = false;
                self.tell(What::Hold(Hold::Begin { fingers: self.count }), out);
            }
        }
    }

    /// When it wants a tick, if nothing comes before.
    pub fn wake_at(&self) -> Option<u64> {
        let hold = match self.doing {
            Doing::Open { since, may_hold: true, is_held: false, .. } if self.count <= 4 => Some(since.saturating_add(HOLD_US)),
            _ => None,
        };
        let release = match self.tap_held {
            Some(TapHeld::Waiting { until }) => Some(until),
            _ => None,
        };
        hold.into_iter().chain(release).min()
    }

    pub fn fact(&mut self, fact: Fact, now_us: u64, out: &mut Vec<Event>) {
        self.tick(now_us, out);
        match fact {
            Fact::Settings(settings) => {
                self.settings = settings;
                self.touch.is_tap &= settings.tap_to_click;
                if matches!(self.tap_held, Some(TapHeld::Waiting { .. })) && !(settings.tap_to_click && settings.tap_and_drag) {
                    self.t = self.t.max(now_us);
                    self.release_tap(out);
                }
            }
            Fact::Glide(is_gliding) => self.is_gliding = is_gliding,
            Fact::Key { is_typing } => {
                if is_typing && self.description.is_built_in && self.settings.disable_while_typing {
                    self.typed(now_us, out);
                }
            }
            Fact::Lid(is_shut) => {
                if self.description.is_built_in {
                    if is_shut {
                        self.end(now_us, out);
                    }
                    self.is_shut = is_shut;
                }
            }
        }
    }

    /// A key that writes: fingers that rest are held back, and one that is
    /// moving, or drags, goes on.
    fn typed(&mut self, now_us: u64, out: &mut Vec<Event>) {
        self.key_at = Some(now_us);
        self.touch.is_tap = false;
        if matches!(self.tap_held, Some(TapHeld::Waiting { .. })) {
            self.t = self.t.max(now_us);
            self.release_tap(out);
        }
        if !self.pressed.is_empty() || self.tap_held.is_some() {
            return;
        }
        let is_still = |f: &Finger| now_us.saturating_sub(f.moved_at) >= MOVING_US || length(sub(f.at, f.born)) < TAP_MM;
        if !self.fingers.iter().any(is_still) {
            return;
        }
        self.t = self.t.max(now_us);
        self.close(true, out);
        let (held, fingers): (Vec<Finger>, Vec<Finger>) = std::mem::take(&mut self.fingers).into_iter().partition(is_still);
        self.fingers = fingers;
        self.aside.extend(held.into_iter().map(|mut f| {
            f.hold(Held::Typing);
            f
        }));
        self.count = self.fingers.len() as u32;
        if self.count > 0 {
            self.open(0.0);
        }
    }

    /// A pause, sleep or a hand-over: everything in progress is ended, and
    /// the state is empty.
    pub fn end(&mut self, now_us: u64, out: &mut Vec<Event>) {
        self.t = now_us.max(self.t);
        self.even += now_us.saturating_sub(self.got);
        self.close(true, out);
        self.buttons(&[], out);
        self.release_tap(out);
        self.touch.is_tap = false;
        self.fingers.clear();
        self.aside.clear();
        self.count = 0;
        self.clock.forget();
    }

    fn tell(&self, what: What, out: &mut Vec<Event>) {
        out.push(Event { t: self.t, even: self.even, what });
    }

    /// What is going on ends.
    fn close(&mut self, is_cancelled: bool, out: &mut Vec<Event>) {
        let what = match std::mem::replace(&mut self.doing, Doing::Nothing) {
            Doing::Open { is_held: true, .. } => What::Hold(Hold::End { is_cancelled }),
            Doing::Scroll { .. } => What::ScrollLifted { is_cancelled },
            Doing::Swipe { .. } => What::Swipe(Swipe::End { is_cancelled }),
            Doing::Pinch { .. } => What::Pinch(Pinch::End { is_cancelled }),
            _ => return,
        };
        self.tell(what, out);
    }

    /// The fingers begin something new, from where they are, once they have
    /// gone `least_mm` (or the gesture's own travel, if that is more).
    fn open(&mut self, least_mm: f64) {
        for f in &mut self.fingers {
            f.anchor = f.at;
        }
        self.doing = Doing::Open { since: self.t, may_hold: least_mm == 0.0, is_held: false, least_mm };
    }

    /// The same fingers as a frame ago.
    fn moved(&mut self, out: &mut Vec<Event>) {
        if self.fingers.iter().all(|f| f.step == [0.0; 2]) {
            return;
        }
        let step = mean(self.fingers.iter().filter(|f| !f.is_new).map(|f| f.step));
        if let Doing::Open { is_held, .. } = self.doing {
            // A scroll begins with its first movement; a pinch's fingers may well
            // leave their middle where it is.
            let Some(doing) = self.decide().filter(|d| step != [0.0; 2] || !matches!(d, Doing::Scroll { .. })) else { return };
            if is_held {
                self.tell(What::Hold(Hold::End { is_cancelled: true }), out);
            }
            self.doing = doing;
            // Only the pointer may have moved before a tap's click.
            self.touch.is_tap &= matches!(doing, Doing::Pointer { .. });
            match doing {
                Doing::Swipe { .. } => self.tell(What::Swipe(Swipe::Begin { fingers: self.count }), out),
                Doing::Pinch { .. } => self.tell(What::Pinch(Pinch::Begin), out),
                _ => {}
            }
        }
        let what = match &mut self.doing {
            Doing::Pointer { owed } if step != [0.0; 2] => {
                let raw_mm = repay(owed, step);
                let speed = self.fingers.first().map_or(0.0, |f| f.speed);
                What::Motion { points: times(raw_mm, pointer::gain(speed, self.settings.speed)), raw_mm }
            }
            Doing::Scroll { owed } if step != [0.0; 2] => {
                let about = if self.settings.natural_scrolling { -1.0 } else { 1.0 };
                What::Scroll { mm: times(repay(owed, step), about) }
            }
            Doing::Swipe { owed } if step != [0.0; 2] => What::Swipe(Swipe::Update { mm: repay(owed, step) }),
            Doing::Pinch { scale } => {
                let [a, b] = &self.fingers[..] else { return };
                let (was, is) = (sub(sub(b.at, b.step), sub(a.at, a.step)), sub(b.at, a.at));
                // Fingers a millimeter apart have no gap to speak of.
                if a.is_new || b.is_new || length(was) < 1.0 || length(is) < 1.0 {
                    return;
                }
                *scale *= length(is) / length(was);
                What::Pinch(Pinch::Update { scale: *scale, rotation: turn(was, is), mm: step })
            }
            _ => return,
        };
        self.tell(what, out);
    }

    /// What open fingers are doing, if they have gone far enough to tell.
    fn decide(&self) -> Option<Doing> {
        let Doing::Open { least_mm, .. } = self.doing else { return None };
        let least_mm = if self.touch.is_tap && self.touch.fingers >= 2 { least_mm.max(TAP_WAIT_MM) } else { least_mm };
        let gone = |f: &Finger| sub(f.at, f.anchor);
        let middle = mean(self.fingers.iter().map(gone));
        // Owed: the way up to the frame before this one, whose own step is
        // paid in full.
        let owed = mean(self.fingers.iter().map(|f| sub(gone(f), f.step)));
        match (self.count, &self.fingers[..]) {
            (1, [_]) => (length(middle) >= POINTER_MM.max(least_mm)).then_some(Doing::Pointer { owed }),
            (2, [a, b]) => {
                let (u, v) = (gone(a), gone(b));
                let is_one_way = length(u) >= EACH_MM && length(v) >= EACH_MM && dot(u, v) >= SAME_WAY * length(u) * length(v);
                if is_one_way {
                    return (length(middle) >= SCROLL_MM.max(least_mm)).then_some(Doing::Scroll { owed });
                }
                let (was, is) = (sub(b.anchor, a.anchor), sub(b.at, a.at));
                let apart = (length(is) - length(was)).abs() / 2.0;
                let around = cross(was, is).abs() / (2.0 * length(was).max(1.0));
                (apart.max(around) >= PINCH_MM).then_some(Doing::Pinch { scale: 1.0 })
            }
            // A pad that tracks one of the two.
            (2, [_]) => (length(middle) >= SCROLL_MM.max(least_mm)).then_some(Doing::Scroll { owed }),
            (3 | 4, [_, ..]) => (length(middle) >= SWIPE_MM).then_some(Doing::Swipe { owed }),
            _ => None,
        }
    }
}

/// A step, with what it pays of the owed travel.
fn repay(owed: &mut Vector, step: Vector) -> Vector {
    let all = length(*owed);
    if all == 0.0 {
        return step;
    }
    let paid = times(*owed, (REPAID * length(step) / all).min(1.0));
    *owed = sub(*owed, paid);
    add(step, paid)
}
