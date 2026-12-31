//! A frame's materials: which are admitted, what each does, and the blur's health (T530;
//! docs/proposals/blur-behind.md, section 8). Pure: nothing here touches a renderer, a surface
//! or a clock (instants are inputs), so that the unit cases below drive it.
//!
//! The decision is a function of this frame's scene alone. Across frames only two things are
//! kept, both outside this decision: a material's picture with what it was made from (blur.rs,
//! its place, scale and what was behind it), and `Health`.
//!
//! - **Admission** (`admit`): materials in order, the shell's first, then the focused window's
//!   (and its popups'), then the rest front to back, and the bars the compositor draws last (so
//!   that one never takes the blur from an app's own window); admitted while there are at most
//!   `ADMIT_MAX` of them and the sum of their pictures' bytes stays within the memory cap. From
//!   the first that does not fit on, every one is drawn without. A material not on the output
//!   or wholly covered (blur.rs) takes no part and takes no room; at most `LOOKED_MAX` are
//!   looked at. So the shell's and the focused
//!   window's go first, a material is drawn without only when those before it in the order fill
//!   a cap, and a client changing its own size around a cap changes only what comes after it.
//! - **The frame**: every admitted material whose picture is stale is blurred in this frame;
//!   nothing is put off, so nothing is owed and no frame is asked for that. The caps bound the
//!   frame's work and its memory together: at most `ADMIT_MAX` blurs, of pictures that sum to
//!   the memory cap.
//! - **Wide** (OpenGL ES, `decide`): a material that only moved, or changed its size, over things
//!   at rest is given a picture of more than its box, from which the next frames draw their part.
//!   A blur's cost is bounded whatever changes behind (blur.rs, `WIDE_COSTS`), and only where it
//!   was quiet (`Stirred`): where something keeps changing each frame blurs the box, and the two
//!   do not take turns. At rest for `REST` it is given the picture of its box again.
//! - **Frozen** (pixman's move rule, `decide`): a material whose window the compositor's own
//!   grab moves, whose picture only moved (same size) and whose last blurs were slow, keeps its
//!   picture, moved with it. Decided from this frame and the picture's own record.
//! - **Failures**: a blur that fails draws its material without in that frame. A frame with any
//!   failure counts once toward `Health`.

use std::time::{Duration, Instant};

/// The most materials admitted in a frame: the most blurs a frame makes.
pub const ADMIT_MAX: usize = 32;
/// Failing frames in a row that turn the blur off.
pub const FAILS_MAX: u32 = 3;
/// Once the blur is off for failures, the first wait before one blur is tried again, and the
/// most the wait grows to (doubling at each try that fails).
pub const RETRY_FIRST: Duration = Duration::from_secs(10);
pub const RETRY_MAX: Duration = Duration::from_secs(300);

/// How long nothing has to have changed behind a material before a wide picture is made. A choice,
/// not a measurement: longer than the time between two pictures of anything that plays, and short
/// against a drag.
pub const QUIET: Duration = Duration::from_millis(100);
/// How long after its last move a material keeps its wide picture. A choice, not a measurement:
/// longer than a hand rests within a drag, and short for what the memory is held for.
pub const REST: Duration = Duration::from_millis(500);

/// The most materials looked at for admission in a frame (whether each is on the output and
/// not wholly covered, which reads what is in front of it): past them, drawn without.
pub const LOOKED_MAX: usize = 4 * ADMIT_MAX;

/// Which materials are admitted (the module's rule). `ranks`: each material's, front to back
/// (0 the shell's, 1 the focused window's and its popups', 2 any other, 3 a bar's). `look(k)`: the bytes
/// of the picture of the material at `k`, or None when it takes no part (not on the output, or
/// wholly covered); called in admission order, at most `LOOKED_MAX` times.
pub fn admit(ranks: &[u8], max: usize, kept_max: usize, mut look: impl FnMut(usize) -> Option<usize>) -> Vec<bool> {
    let mut order: Vec<usize> = (0..ranks.len()).collect();
    order.sort_by_key(|&k| (ranks[k].min(3), k));
    let mut out = vec![false; ranks.len()];
    let (mut n, mut bytes) = (0usize, 0usize);
    for k in order.into_iter().take(LOOKED_MAX) {
        if n == max {
            break;
        }
        let Some(b) = look(k) else { continue };
        let sum = bytes.saturating_add(b);
        if sum > kept_max {
            break;
        }
        out[k] = true;
        n += 1;
        bytes = sum;
    }
    out
}

/// What an admitted material does this frame.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Decision {
    /// Its picture as it is (nothing behind it changed), or moved with it (frozen).
    Keep,
    /// Blurred now, its box.
    Blur,
    /// Blurred now, more than its box: the next frames draw from it.
    Wide,
}

/// When what is behind a material changed, where its blur reads.
#[derive(Clone, Copy, Debug, Default)]
pub struct Stirred {
    last: Option<Instant>,
    /// Nothing had changed for `QUIET` before the last change.
    alone: bool,
}

impl Stirred {
    /// It changed at `now`.
    pub fn stir(&mut self, now: Instant) {
        self.alone = self.rests(now);
        self.last = Some(now);
    }

    fn rests(&self, now: Instant) -> bool {
        self.last.is_none_or(|t| now.saturating_duration_since(t) >= QUIET)
    }

    /// Whether it may be taken to stay as it is for a while: nothing changed for `QUIET`, or not
    /// for that long before the last change (a caret that blinks, not something that plays).
    pub fn quiet(&self, now: Instant) -> bool {
        self.alone || self.rests(now)
    }
}

/// An admitted material, as its picture's record and this frame have it.
#[derive(Clone, Copy, Debug, Default)]
pub struct Now {
    /// Its picture does not show what is behind it now (none, another scale or mask, one that does
    /// not hold its box, what is behind changed where its blur reads), or is wide after a rest.
    pub stale: bool,
    /// Its picture can be drawn as it is, moved with it (same size, scale and mask).
    pub reusable: bool,
    /// It moved since its picture was made.
    pub moved: bool,
    /// The compositor's own grab moves its window (set where the scene is built).
    pub grabbed: bool,
    /// pixman: its last blurs were slow (`blur::FREEZE_OVER_MS`), or the check's forcing.
    pub slow: bool,
    /// Its box is not the one of the frame before, which had a picture.
    pub moves: bool,
    /// What is behind changed in this frame, where its blur reads.
    pub changed: bool,
    /// It was quiet there (`Stirred::quiet`).
    pub quiet: bool,
    /// There is a wide picture to make: room for it, and of use in the next frame (blur.rs).
    pub wide: bool,
}

/// Keep or blur, and how much; and whether a kept picture is a frozen one (moved with its
/// material).
pub fn decide(m: Now) -> (Decision, bool) {
    let frozen = m.grabbed && m.reusable && m.moved && m.slow;
    if frozen {
        (Decision::Keep, true)
    } else if m.stale && m.moves && !m.changed && m.quiet && m.wide {
        (Decision::Wide, false)
    } else if m.stale {
        (Decision::Blur, false)
    } else {
        (Decision::Keep, false)
    }
}

/// What a material draws, as a fingerprint: its look with a picture, or nothing.
pub fn drawing(look: u64, has_picture: bool) -> u64 {
    if has_picture { look.max(1) } else { 0 }
}

/// The blur's health across frames and what the clients are told (blur.rs carries it).
///
/// - **Off**: `FAILS_MAX` frames in a row, each with a blur failing, turn the blur off: nothing
///   is blurred and the clients are told. One window alone whose blur fails does it too.
/// - **Tried again**: once off, one blur (of a small picture of the compositor's own, blur.rs:
///   no client's material is needed) is tried after a wait: 10 s the first time. A try that
///   fails doubles the wait, up to 5 minutes. A try that succeeds turns the blur on (drawn), but
///   the clients are told only after a whole frame with no failure.
/// - **The wait** goes back to its first only once the blur has stayed on for as long as the
///   wait last served; off again before that, it doubles. So each of on and off is told at most
///   once a wait: off may follow an on at once, but the on after it waits the doubled wait.
/// - Its end of frame runs on every frame, a frame with no material included.
#[derive(Clone, Debug)]
pub struct Health {
    pub first: Duration,
    streak: u32,
    off: bool,
    told_on: bool,
    wait: Option<Duration>,
    retry_at: Option<Instant>,
    back_at: Option<Instant>,
}

/// What a frame's end changed of what the clients are told.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Told {
    Same,
    /// Off: the failing frames in a row, the next try after the wait.
    Off(u32, Duration),
    On,
}

impl Default for Health {
    fn default() -> Self {
        Health { first: RETRY_FIRST, streak: 0, off: false, told_on: true, wait: None, retry_at: None, back_at: None }
    }
}

impl Health {
    /// Nothing is blurred.
    pub fn off(&self) -> bool {
        self.off
    }

    /// What the clients are told: the blur is drawn.
    pub fn told_on(&self) -> bool {
        self.told_on
    }

    /// The end of a frame, every frame: whether a blur failed in it.
    pub fn end_frame(&mut self, now: Instant, failed: bool) -> Told {
        if self.off {
            return Told::Same;
        }
        self.streak = if failed { self.streak.saturating_add(1) } else { 0 };
        if self.streak >= FAILS_MAX {
            let count = self.streak;
            let w = match self.wait {
                None => self.first,
                Some(w) => w.saturating_mul(2).min(RETRY_MAX.max(self.first)),
            };
            self.off = true;
            self.streak = 0;
            self.wait = Some(w);
            self.retry_at = now.checked_add(w);
            self.back_at = None;
            let was_on = std::mem::replace(&mut self.told_on, false);
            return if was_on { Told::Off(count, w) } else { Told::Same };
        }
        if let (Some(w), Some(b)) = (self.wait, self.back_at)
            && now.saturating_duration_since(b) >= w
        {
            self.wait = None;
            self.back_at = None;
        }
        if !failed && !self.told_on {
            self.told_on = true;
            return Told::On;
        }
        Told::Same
    }

    /// Whether a blur is to be tried now.
    pub fn due(&self, now: Instant) -> bool {
        self.off && self.retry_at.is_some_and(|t| now >= t)
    }

    /// A try at `now`, and whether it was drawn.
    pub fn tried(&mut self, now: Instant, ok: bool) {
        if ok {
            self.off = false;
            self.streak = 0;
            self.retry_at = None;
            self.back_at = Some(now);
        } else {
            let w = self.wait.unwrap_or(self.first).saturating_mul(2).min(RETRY_MAX.max(self.first));
            self.wait = Some(w);
            self.retry_at = now.checked_add(w);
        }
    }

    /// How long until the next try, while off.
    pub fn retry_in(&self, now: Instant) -> Option<Duration> {
        if self.off { self.retry_at.map(|t| t.saturating_duration_since(now)) } else { None }
    }

    /// The wait the next try is after (for the log).
    pub fn wait(&self) -> Duration {
        self.wait.unwrap_or(self.first)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const OUT: usize = 4_000_000;

    /// A scene as admission reads it: each material's rank and its picture's size in outputs
    /// (None: takes no part).
    fn run(mats: &[(u8, Option<f64>)], kept: usize) -> Vec<bool> {
        let ranks: Vec<u8> = mats.iter().map(|m| m.0).collect();
        admit(&ranks, ADMIT_MAX, kept, |k| mats[k].1.map(|o| (o * OUT as f64) as usize))
    }

    /// The shell's first, then the focused window's, then the rest front to back.
    #[test]
    fn admission_order() {
        let mats = [(2, Some(0.5)), (1, Some(0.5)), (2, Some(0.5)), (0, Some(0.5)), (1, Some(0.5))];
        // Room for three.
        assert_eq!(run(&mats, 3 * OUT / 2), vec![false, true, false, true, true]);
        // Room for four: the first of the others, front to back.
        assert_eq!(run(&mats, 2 * OUT), vec![true, true, false, true, true]);
    }

    /// A bar's comes after every app's own, wherever it is in the scene.
    #[test]
    fn a_bar_takes_no_apps_place() {
        let mut mats = vec![(3u8, Some(0.0)); 3];
        mats.extend([(2, Some(0.0)); ADMIT_MAX - 1]);
        let a = run(&mats, usize::MAX);
        assert!(a[3..].iter().all(|x| *x), "every app's own");
        assert_eq!(a[..3], [true, false, false], "then the bars, front to back");
        assert_eq!(run(&[(3, Some(1.0)), (2, Some(1.5))], 2 * OUT), vec![false, true], "nor its memory");
    }

    /// The count cap: past `ADMIT_MAX`, drawn without, whatever the room.
    #[test]
    fn the_count_cap() {
        let mut mats = vec![(2u8, Some(0.0)); ADMIT_MAX + 5];
        mats[ADMIT_MAX + 4].0 = 0;
        let a = run(&mats, usize::MAX);
        assert_eq!(a.iter().filter(|x| **x).count(), ADMIT_MAX);
        assert!(a[ADMIT_MAX + 4], "the shell's first");
        assert!(a[..ADMIT_MAX - 1].iter().all(|x| *x) && !a[ADMIT_MAX - 1]);
    }

    /// The memory cap: from the first that does not fit on, drawn without, even a smaller one
    /// after it; so a client changing its own size around the cap changes only what comes
    /// after it in the order.
    #[test]
    fn the_memory_cap_is_a_prefix() {
        let kept = 2 * OUT;
        let mats = [(2, Some(0.9)), (2, Some(0.9)), (2, Some(0.5)), (2, Some(0.1))];
        assert_eq!(run(&mats, kept), vec![true, true, false, false]);
        let grown = [(2, Some(1.5)), (2, Some(0.9)), (2, Some(0.5)), (2, Some(0.1))];
        assert_eq!(run(&grown, kept), vec![true, false, false, false], "only those after it");
        let shrunk = [(2, Some(0.1)), (2, Some(0.9)), (2, Some(0.5)), (2, Some(0.1))];
        assert_eq!(run(&shrunk, kept), vec![true, true, true, true]);
        // The focused window's growing does not touch the shell's.
        assert_eq!(run(&[(1, Some(1.8)), (0, Some(0.5))], kept), vec![false, true]);
    }

    /// Wholly covered, or off the output: no part, no room; and no more than `LOOKED_MAX`
    /// looked at.
    #[test]
    fn a_whole_cover_takes_no_room() {
        assert_eq!(run(&[(2, Some(0.5)), (2, None), (2, Some(0.5))], OUT), vec![true, false, true]);
        let mut mats = vec![(2u8, None); LOOKED_MAX + 1];
        mats[LOOKED_MAX].1 = Some(0.1);
        let ranks: Vec<u8> = mats.iter().map(|m| m.0).collect();
        let mut looked = 0;
        let a = admit(&ranks, ADMIT_MAX, OUT, |k| {
            looked += 1;
            mats[k].1.map(|o| (o * OUT as f64) as usize)
        });
        assert_eq!(looked, LOOKED_MAX);
        assert!(!a[LOOKED_MAX]);
    }

    /// The empty scene: nothing admitted, and its frame ends like any other (below).
    #[test]
    fn the_empty_scene() {
        assert!(run(&[], OUT).is_empty());
        let t0 = Instant::now();
        let mut h = Health::default();
        h.end_frame(t0, true);
        h.end_frame(t0, true);
        // A frame with no material: clean, so the run is broken.
        assert_eq!(h.end_frame(t0, false), Told::Same);
        h.end_frame(t0, true);
        h.end_frame(t0, true);
        assert!(!h.off());
    }

    /// Keep, blur, frozen.
    #[test]
    fn decisions() {
        let base = Now { stale: true, reusable: true, moved: true, grabbed: true, slow: true, ..Default::default() };
        assert_eq!(decide(base), (Decision::Keep, true), "a slow grab: frozen");
        assert_eq!(decide(Now { slow: false, ..base }), (Decision::Blur, false), "a fast one: live");
        assert_eq!(decide(Now { grabbed: false, ..base }), (Decision::Blur, false), "a client's own move: blurred");
        assert_eq!(decide(Now { reusable: false, ..base }), (Decision::Blur, false), "resized: blurred");
        assert_eq!(decide(Now { stale: false, moved: false, ..base }), (Decision::Keep, false));
        assert_eq!(decide(Now::default()), (Decision::Keep, false));
        let moves = Now { stale: true, moves: true, quiet: true, wide: true, ..Default::default() };
        assert_eq!(decide(moves), (Decision::Wide, false), "only its place changed");
        assert_eq!(decide(Now { stale: false, ..moves }), (Decision::Keep, false), "its picture holds the new place");
        assert_eq!(decide(Now { changed: true, ..moves }), (Decision::Blur, false), "something behind changed in this frame");
        assert_eq!(decide(Now { quiet: false, ..moves }), (Decision::Blur, false), "something behind keeps changing");
        assert_eq!(decide(Now { wide: false, ..moves }), (Decision::Blur, false), "no room, or of no use");
        assert_eq!(decide(Now { moves: false, ..moves }), (Decision::Blur, false), "at rest: the box");
    }

    /// Something that plays is never quiet, a caret that blinks is.
    #[test]
    fn what_plays_is_not_quiet() {
        let ms = Duration::from_millis;
        let t0 = Instant::now();
        let mut s = Stirred::default();
        assert!(s.quiet(t0), "nothing ever changed");
        s.stir(t0);
        assert!(s.quiet(t0 + ms(1)), "one change after a long time");
        for k in 1..60 {
            s.stir(t0 + ms(42 * k));
            assert!(!s.quiet(t0 + ms(42 * k + 41)), "24 pictures a second");
        }
        assert!(s.quiet(t0 + ms(42 * 59) + QUIET));
        for k in 1..10 {
            s.stir(t0 + ms(5000 + 530 * k));
            assert!(s.quiet(t0 + ms(5000 + 530 * k + 16)), "a caret");
        }
    }

    /// Whatever changes behind a material that moves in every frame, and whenever: over a while
    /// it costs at most a quarter more than a blur of the box in each frame, with a wide picture
    /// at its dearest, two of them. Every pattern of twelve frames, over and over.
    #[test]
    fn the_worst_that_changes_behind_can_do() {
        let t0 = Instant::now();
        let frames = 12 * 20;
        let mut most = 0;
        for pattern in 0u32..1 << 12 {
            let (mut s, mut wide, mut cost) = (Stirred::default(), false, 0);
            for k in 0..frames {
                let now = t0 + Duration::from_micros(16_667) * k;
                let changed = (pattern >> (k % 12)) & 1 == 1;
                if changed {
                    s.stir(now);
                }
                let (d, _) = decide(Now { stale: changed || !wide, moves: true, changed, quiet: s.quiet(now), wide: true, ..Default::default() });
                match d {
                    Decision::Keep => assert!(wide && !changed, "a picture that shows something else is kept"),
                    Decision::Blur => (wide, cost) = (false, cost + 1),
                    Decision::Wide => (wide, cost) = (true, cost + 2),
                }
            }
            most = most.max(cost);
        }
        assert!(most * 4 <= frames * 5, "{most} blurs of the box in {frames} frames");
        assert!(most > frames, "a wide picture is not free: {most}");
    }

    /// Three failing frames in a row turn it off, once; a clean frame between, never.
    #[test]
    fn three_failing_frames() {
        let t0 = Instant::now();
        let mut h = Health::default();
        assert_eq!(h.end_frame(t0, true), Told::Same);
        assert_eq!(h.end_frame(t0, true), Told::Same);
        assert_eq!(h.end_frame(t0, true), Told::Off(FAILS_MAX, RETRY_FIRST));
        assert!(h.off() && !h.told_on());
        assert_eq!(h.end_frame(t0, true), Told::Same, "off: nothing more");
        let mut h = Health::default();
        for _ in 0..20 {
            assert_eq!(h.end_frame(t0, true), Told::Same);
            assert_eq!(h.end_frame(t0, true), Told::Same);
            assert_eq!(h.end_frame(t0, false), Told::Same);
        }
        assert!(!h.off() && h.told_on());
    }

    /// The empty scene: its frames end too, so a blur tried again and drawn is told on after a
    /// whole frame with no material left (the reader's fourth look, F2's gap).
    #[test]
    fn failure_then_recovery_with_no_material_left() {
        let s = Duration::from_secs;
        let t0 = Instant::now();
        let mut h = Health::default();
        for _ in 0..FAILS_MAX {
            h.end_frame(t0, true);
        }
        assert!(h.off());
        let t1 = t0 + s(10);
        assert!(h.due(t1));
        h.tried(t1, true);
        assert!(!h.off() && !h.told_on());
        // The window closes: frames with no material.
        assert_eq!(h.end_frame(t1, false), Told::On);
        assert!(h.told_on());
    }

    /// Tried again after 10 s, doubling to 5 minutes; off again
    /// before the wait served doubles it, healthy that long resets it; on then off at once,
    /// and no on before the doubled wait.
    #[test]
    fn the_retry_and_its_wait() {
        let s = Duration::from_secs;
        let t0 = Instant::now();
        let mut h = Health::default();
        for _ in 0..FAILS_MAX {
            h.end_frame(t0, true);
        }
        let mut now = t0 + s(10);
        let mut waits = Vec::new();
        for _ in 0..7 {
            h.tried(now, false);
            let w = h.retry_in(now).unwrap();
            waits.push(w.as_secs());
            now += w;
        }
        assert_eq!(waits, [20, 40, 80, 160, 300, 300, 300]);
        now += s(300);
        h.tried(now, true);
        assert_eq!(h.end_frame(now, true), Told::Same, "a failing frame: not told yet");
        assert_eq!(h.end_frame(now, false), Told::On);
        // Off again at once: the wait doubled (at its most), and no on before it.
        for _ in 0..FAILS_MAX {
            h.end_frame(now, true);
        }
        assert!(h.off());
        assert_eq!(h.retry_in(now), Some(s(300)));
        for k in 0..300 {
            assert!(!h.due(now + s(k)));
            assert_eq!(h.end_frame(now + s(k), false), Told::Same);
        }
        now += s(300);
        h.tried(now, true);
        assert_eq!(h.end_frame(now, false), Told::On);
        // Healthy for the wait served: the first wait again.
        now += s(300);
        assert_eq!(h.end_frame(now, false), Told::Same);
        for _ in 0..FAILS_MAX - 1 {
            h.end_frame(now, true);
        }
        assert_eq!(h.end_frame(now, true), Told::Off(FAILS_MAX, s(10)));
        // The check's shorter first wait.
        let mut q = Health { first: Duration::from_millis(300), ..Default::default() };
        for _ in 0..FAILS_MAX - 1 {
            q.end_frame(t0, true);
        }
        assert_eq!(q.end_frame(t0, true), Told::Off(FAILS_MAX, Duration::from_millis(300)));
        q.tried(t0, false);
        assert_eq!(q.retry_in(t0), Some(Duration::from_millis(600)));
    }
}
