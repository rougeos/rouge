//! A frame's materials: which take part, and what happens to each (T530;
//! docs/proposals/blur-behind.md, section 8). Two pure functions: `taking_part` (which of the
//! frame's materials are considered at all) and `step` (the whole frame's transition: from the
//! state the frames before left and what the renderer observed this frame, the next state and
//! the frame's actions). blur.rs observes, calls them, and carries the actions out; nothing
//! here touches a renderer, a surface or a clock, so that frames in a row are simulated in the
//! unit cases below.
//!
//! - **Taking part**: the shell's materials first, then the focused window's (and its popups'),
//!   then the others front to back; at most `PLANNED_MAX`. A pure function of the scene's order:
//!   it changes only when the scene does (focus moved, a window raised, one opened or closed).
//!   The others are drawn without: no picture, no state, never owed, no frame asked, O(1) each.
//!   Entering or leaving is one change of what that material draws, in that frame.
//! - **Wanting a blur**: a material taking part and seen whose picture does not show what is
//!   behind it now (`In::stale`, the renderer's observation). Not one frozen by pixman's move
//!   rule, nor one given up. One owed whose picture shows what is behind again (what changed
//!   went back) is owed no more: kept, not blurred.
//! - **The order**: the oldest claim first, a claim being the frame a material became owed (this
//!   frame for one not owed); within one claim, back to front, so that a material is blurred
//!   after what is behind it and sees it new. Blurs are taken in that order while there are
//!   fewer than `BLURS_MAX` and the area read stays within `Scene::budget`; at the first that
//!   does not fit, the rest are owed (`Defer`). So a later claim never goes ahead of an earlier
//!   one, and nothing is skipped over.
//! - **The bound**: one region is at most one output (cut to it) and the budget is two, so the
//!   first two of the order always fit. A material owed since frame f is behind, in the order,
//!   only materials owed since f or earlier: at most `PLANNED_MAX` of them, a set that only
//!   shrinks (a material owed later has a later claim). Two of them are resolved each frame
//!   (blurred), so it is resolved by frame f + `PLANNED_MAX` / 2:
//!   within 32 frames, whatever any client does, as long as it takes part.
//! - **Settling**: with nothing changing (no commit, no move, no change of focus or stacking), a
//!   material is blurred again only when a material behind it got a new picture after its own.
//!   Back to front within a claim, N materials stacked one over another and wanting (none owed)
//!   are each blurred once, after everything behind it (two at least a frame, back to front,
//!   each seeing the new pictures behind it): the frame that blurs the front one asks for no
//!   other. That is frame 1 when they all fit in one frame's budget, frame ceil(N / 2) when each
//!   reads a whole output (two a frame). Any scene of materials taking part ends within
//!   33 × (D + 1) frames, D its stacking depth (at most 63), as each owed material is blurred
//!   within 32 frames and blurring a material can make stale only those in front of it; with
//!   pictures that fail, (33 × `FAILS_MAX` + 1) × (D + 1) (each is given up after `FAILS_MAX`).
//! - **Memory** has the taking-part order too: room for pictures is given to the seen materials
//!   by rank, then front to back, each one's picture counted while the sum stays within
//!   `Scene::kept_max`; from the first past it on, they are drawn without (`Without`: no
//!   picture, not owed, no frame asked, one change of what each draws). So the shell's and the
//!   focused window's have room before any other, and the ones furthest back go first. This is
//!   decided before the order of claims is looked at.
//! - Within the frame the bound holds too: a new picture is counted before it is made, beside
//!   the old one (OpenGL ES makes it beside); where the two do not fit, idle pictures (of
//!   materials not drawn this frame, the least recently drawn first) go, then its own old one
//!   (`drop_first`). Then it fits, as every other holds at most its room. The passes that once
//!   trimmed kept and owed pictures on entry, and turned a wanting material without for room,
//!   can no longer fire (what is held is at most `room`), and are gone.
//! - **Failures** are inputs: a blur that failed draws what it drew before (nothing in front sees
//!   a change; but for a blur whose old picture had to go first for room, `drop_first`) and asks
//!   a frame (blur.rs); its material's next step counts it. After
//!   `FAILS_MAX` in a row it is given up (`GivenUp`): drawn without, asking nothing, until its
//!   picture's size or the scale changes.
//! - **Damage**: a material's damage changes (`Actions::bump`) only when it is blurred or when
//!   what it draws changes (`In::look`, or its picture gone); never for what other materials do.
//! - **Another frame** is wanted when a material is owed, or when a material kept as it is has
//!   one behind it whose damage changed this frame (it sees the change in the next frame).

use std::collections::{HashMap, HashSet};
use std::hash::Hash;

/// The most materials taking part in a frame.
pub const PLANNED_MAX: usize = 64;
/// The most blurs made in a frame.
pub const BLURS_MAX: usize = 32;
/// The blurs of one material that may fail in a row before it is given up, until its size or
/// the scale changes.
pub const FAILS_MAX: u32 = 3;

/// Which of a frame's materials take part, given each one's rank in the frame's order, front to
/// back (0: the shell's, 1: the focused window's, 2: any other): by rank, then front to back,
/// the first `max`. Three passes over the materials: O(1) each.
pub fn taking_part(ranks: &[u8], max: usize) -> Vec<bool> {
    let mut out = vec![false; ranks.len()];
    let mut taken = 0;
    for rank in 0..=2u8 {
        for (i, r) in ranks.iter().enumerate() {
            if taken == max {
                return out;
            }
            if (*r).min(2) == rank {
                out[i] = true;
                taken += 1;
            }
        }
    }
    out
}

/// A picture's size (pixels) and the scale it was made at (its bits): a material given up stays
/// given up until this changes.
pub type Fit = (i32, i32, u64);

/// What the frames before left of one material.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mat {
    /// Owed since this frame (a blur it should have had and did not).
    pub owed: Option<u64>,
    /// Its blurs that failed in a row, and the fit it was given up at.
    pub fails: u32,
    pub given_up: Option<Fit>,
    /// Its picture is one kept through a move (pixman's move rule): made again once it ends.
    pub frozen: bool,
    /// The move under way's choice (true: frozen), and the grab it was made in.
    pub choice: Option<(bool, u64)>,
    /// The frame it was last drawn in (which idle picture goes first).
    pub used: u64,
}

/// Every material's state across frames.
#[derive(Clone, Debug)]
pub struct State<K> {
    pub mats: HashMap<K, Mat>,
}

impl<K> Default for State<K> {
    fn default() -> Self {
        State { mats: HashMap::new() }
    }
}

/// A material taking part, as the renderer observed it this frame. Front to back.
#[derive(Clone, Debug, Default)]
pub struct In<K> {
    pub key: K,
    /// Its rank for taking part (`taking_part`: 0 the shell's, 1 the focused window's, 2 any
    /// other): room for pictures is given in the same order.
    pub rank: u8,
    /// Some of it is seen (on the output, not hidden by what is opaque in front).
    pub seen: bool,
    /// The area its blur reads (its seen box and the blur's reach, cut to the output): at most
    /// the output's; and the bytes of the picture it makes, and its fit.
    pub area: i64,
    pub bytes: usize,
    pub fit: Fit,
    /// Its picture does not show what is behind it now: it has none, its box or scale or mask
    /// changed, or what is behind changed where its blur reads (the renderer's record).
    pub stale: bool,
    /// The bytes of the picture it has now (0: none), and whether that picture may be drawn
    /// this frame as it is, moved with it (same size, scale and mask).
    pub pic: usize,
    pub reusable: bool,
    /// Its box moved since its picture was made.
    pub moved: bool,
    /// pixman's move rule: the compositor's own grab moves its window, and its last blurs were
    /// slow (`blur::FREEZE_OVER_MS`).
    pub grabbed: bool,
    pub slow: bool,
    /// Its last frame's blur: None, none was made; Some(false), it failed.
    pub last: Option<bool>,
    /// What it drew last frame, and what it draws now but for the picture's content (its place,
    /// parts, outline and seen part): fingerprints, 0 for nothing.
    pub drew: u64,
    pub look: u64,
    /// The materials behind it within the region its blur reads (indices of later items).
    pub behind: Vec<usize>,
}

impl<K> In<K> {
    /// A material with nothing observed yet (not seen); the caller sets what it observed.
    pub fn new(key: K) -> In<K> {
        In {
            key,
            rank: 2,
            seen: false,
            area: 0,
            bytes: 0,
            fit: (0, 0, 0),
            stale: false,
            pic: 0,
            reusable: false,
            moved: false,
            grabbed: false,
            slow: false,
            last: None,
            drew: 0,
            look: 0,
            behind: Vec::new(),
        }
    }
}

/// One frame.
#[derive(Clone, Debug)]
pub struct Scene<'a, K> {
    pub frame: u64,
    /// The most area read by its blurs, and the most bytes its pictures may hold.
    pub budget: i64,
    pub kept_max: usize,
    /// pixman: the picture holds its coverage (the move rule applies).
    pub masked: bool,
    /// The grabs started so far, and pixman's rule forced (None: by `In::slow`).
    pub move_no: u64,
    pub freeze: Option<bool>,
    /// Every material blurred again (the check's timing).
    pub again: bool,
    pub mats: &'a [In<K>],
    /// The pictures held by materials not drawn this frame (not in it, or not seen): their
    /// bytes. A key here and not in `mats` keeps its state.
    pub idle: &'a [(K, usize)],
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Decision {
    /// Its picture as it is: nothing behind it changed, or it is frozen.
    Keep,
    /// Blurred now.
    Blur,
    /// Owed: its picture kept (moved with it) when reusable and there is room, else none.
    Defer,
    /// Drawn without its blur, for the pictures' bound; not owed.
    Without,
    /// Drawn without, its blurs having failed `FAILS_MAX` times in a row; not owed.
    GivenUp,
    /// Taking part but not seen: draws nothing; its picture, if any, is idle.
    Hidden,
}

/// The frame's actions, for each item of `Scene::mats`, and for the frame.
#[derive(Clone, Debug)]
pub struct Actions<K> {
    pub decisions: Vec<Decision>,
    /// Its picture is dropped (none is drawn, none kept).
    pub drop: Vec<bool>,
    /// Its picture is kept as it was through a move (pixman), moved with it.
    pub frozen: Vec<bool>,
    /// A blur's old picture goes before the new one is made (no room for both): a blur that
    /// then fails draws nothing.
    pub drop_first: Vec<bool>,
    /// Its damage changes; and what it draws now (`In::drew` of the next frame).
    pub bump: Vec<bool>,
    pub drew: Vec<u64>,
    /// The idle pictures that go.
    pub evicted: Vec<K>,
    /// Another frame is wanted.
    pub again: bool,
    /// The area read, the blurs made, the most bytes held at once in the frame.
    pub spent: i64,
    pub blurs: usize,
    pub held: usize,
    /// Counted for the control socket.
    pub deferred: usize,
    pub without: usize,
    pub given_up: usize,
    pub frozen_moves: u64,
    pub live_moves: u64,
}

impl<K> Default for Actions<K> {
    fn default() -> Self {
        Actions {
            decisions: Vec::new(),
            drop: Vec::new(),
            frozen: Vec::new(),
            drop_first: Vec::new(),
            bump: Vec::new(),
            drew: Vec::new(),
            evicted: Vec::new(),
            again: false,
            spent: 0,
            blurs: 0,
            held: 0,
            deferred: 0,
            without: 0,
            given_up: 0,
            frozen_moves: 0,
            live_moves: 0,
        }
    }
}

/// What a material draws, as a fingerprint: its look with a picture, or nothing.
fn drawing(look: u64, has_picture: bool) -> u64 {
    if has_picture { look.max(1) } else { 0 }
}

/// The frame's transition (the module's rules).
pub fn step<K: Hash + Eq + Clone>(mut state: State<K>, scene: &Scene<'_, K>) -> (State<K>, Actions<K>) {
    use Decision::*;
    let mats = scene.mats;
    let n = mats.len();
    let frame = scene.frame;
    {
        let keep: HashSet<&K> = mats.iter().map(|m| &m.key).chain(scene.idle.iter().map(|(k, _)| k)).collect();
        state.mats.retain(|k, _| keep.contains(k));
    }
    let mut a = Actions::<K> { frozen: vec![false; n], drop_first: vec![false; n], ..Default::default() };
    let mut d: Vec<Option<Decision>> = vec![None; n];
    let mut owed: Vec<Option<u64>> = vec![None; n];
    for (i, m) in mats.iter().enumerate() {
        let e = state.mats.entry(m.key.clone()).or_default();
        match m.last {
            Some(true) => e.fails = 0,
            Some(false) => {
                e.fails = e.fails.saturating_add(1);
                if e.fails >= FAILS_MAX && e.given_up.is_none() {
                    e.given_up = Some(m.fit);
                    a.given_up += 1;
                }
            }
            None => {}
        }
        if e.given_up.is_some_and(|f| f != m.fit) {
            e.given_up = None;
            e.fails = 0;
        }
        if !m.seen {
            d[i] = Some(Hidden);
            continue;
        }
        if e.given_up.is_some() {
            d[i] = Some(GivenUp);
            continue;
        }
        if scene.masked {
            if e.choice.is_some_and(|(_, mv)| mv != scene.move_no || !m.grabbed) {
                e.choice = None;
            }
            if m.grabbed && m.reusable && m.moved && e.choice.is_none() {
                let f = scene.freeze.unwrap_or(m.slow);
                e.choice = Some((f, scene.move_no));
                if f {
                    a.frozen_moves += 1;
                } else {
                    a.live_moves += 1;
                }
            }
            a.frozen[i] = !scene.again && m.reusable && m.grabbed && e.choice.is_some_and(|(f, _)| f);
        }
        let stale = scene.again || m.stale || e.frozen;
        let wanting = !a.frozen[i] && stale;
        if !wanting {
            d[i] = Some(Keep);
            if !stale {
                e.owed = None;
            }
        }
        owed[i] = e.owed;
    }
    // Room for pictures, in the taking-part order: each seen material's picture counted while
    // the sum stays within the bound; from the first past it on, drawn without.
    let mut prio: Vec<usize> = (0..n).collect();
    prio.sort_by_key(|&i| (mats[i].rank.min(2), i));
    let mut room: usize = 0;
    let mut full = false;
    for &i in &prio {
        if matches!(d[i], Some(Hidden) | Some(GivenUp)) {
            continue;
        }
        let need = mats[i].bytes.max(mats[i].pic);
        if !full && room.saturating_add(need) <= scene.kept_max {
            room = room.saturating_add(need);
        } else {
            full = true;
            d[i] = Some(Without);
        }
    }
    // What each holds if nothing is blurred: a wanting material its reusable picture (it is
    // then owed with it), one kept its own; the others none (a hidden one's is idle). At most
    // each one's room, so at most `room` together.
    let mut held: Vec<usize> = (0..n)
        .map(|i| match d[i] {
            Some(Keep) => mats[i].pic,
            None if mats[i].reusable => mats[i].pic,
            _ => 0,
        })
        .collect();
    let used = |k: &K| state.mats.get(k).map_or(0, |e| e.used);
    let mut order: Vec<usize> = (0..scene.idle.len()).collect();
    order.sort_by_key(|&k| (used(&scene.idle[k].0), k));
    let mut order = std::collections::VecDeque::from(order);
    let mut idle_held: usize = scene.idle.iter().fold(0usize, |s, (_, b)| s.saturating_add(*b));
    let mut total: usize = held.iter().fold(idle_held, |s, b| s.saturating_add(*b));
    let kept_max = scene.kept_max;
    let mut evict = |total: &mut usize, idle_held: &mut usize, a: &mut Actions<K>| -> bool {
        let Some(k) = order.pop_front() else { return false };
        let b = scene.idle[k].1;
        *total = total.saturating_sub(b);
        *idle_held = idle_held.saturating_sub(b);
        a.evicted.push(scene.idle[k].0.clone());
        true
    };
    // Over the bound on entry, only the idle can be: they go, the least recently drawn first.
    // (No kept or owed picture is trimmed here, nor a wanting one turned without below: each
    // holds at most its room, and the rooms add up to at most `kept_max`.)
    while total > kept_max && evict(&mut total, &mut idle_held, &mut a) {}
    // The order: the oldest claim first; within a claim, back to front.
    let mut wants: Vec<usize> = (0..n).filter(|&i| d[i].is_none()).collect();
    wants.sort_by_key(|&i| (owed[i].unwrap_or(frame), std::cmp::Reverse(i)));
    let mut peak = total;
    for i in wants {
        let m = &mats[i];
        let area = m.area.max(0);
        if a.blurs >= BLURS_MAX || a.spent.saturating_add(area) > scene.budget {
            break;
        }
        // The new picture is made beside the old one, both counted; where the two do not fit
        // with every idle picture gone, the old one goes first. Then it fits: the others hold
        // at most their room, and its own is in `room`.
        while total.saturating_add(m.bytes) > kept_max && evict(&mut total, &mut idle_held, &mut a) {}
        if total.saturating_add(m.bytes) > kept_max {
            total = total.saturating_sub(held[i]);
            held[i] = 0;
            a.drop_first[i] = true;
        }
        peak = peak.max(total.saturating_add(m.bytes));
        total = total.saturating_sub(held[i]).saturating_add(m.bytes);
        held[i] = m.bytes;
        d[i] = Some(Blur);
        a.spent = a.spent.saturating_add(area);
        a.blurs += 1;
    }
    let decisions: Vec<Decision> = d.into_iter().map(|x| x.unwrap_or(Defer)).collect();
    // What each draws, and the next state.
    for (i, m) in mats.iter().enumerate() {
        let e = state.mats.entry(m.key.clone()).or_default();
        let dec = decisions[i];
        let (drop, has) = match dec {
            Blur => (false, true),
            Keep => (false, m.pic > 0),
            Defer => (held[i] == 0, held[i] > 0),
            Without | GivenUp => (true, false),
            Hidden => (false, false),
        };
        match dec {
            Blur => {
                e.owed = None;
                e.frozen = false;
                e.used = frame;
            }
            Keep => {
                if a.frozen[i] {
                    e.frozen = true;
                    e.owed = None;
                }
                e.used = frame;
            }
            Defer => {
                e.owed.get_or_insert(frame);
                e.used = frame;
                a.deferred += 1;
            }
            Without => {
                e.owed = None;
                e.used = frame;
                a.without += 1;
            }
            GivenUp => {
                e.owed = None;
                e.used = frame;
            }
            Hidden => e.owed = None,
        }
        if dec != Keep {
            a.frozen[i] = false;
        }
        let now = drawing(m.look, has);
        a.bump.push(dec == Blur || now != m.drew);
        a.drew.push(now);
        a.drop.push(drop);
    }
    a.again = decisions.contains(&Defer) || (0..n).any(|i| decisions[i] == Keep && mats[i].behind.iter().any(|&j| j < n && a.bump[j]));
    a.held = peak.max(total);
    a.decisions = decisions;
    (state, a)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One output of 1000x1000 pixels: its area, and its bytes.
    const OUT: i64 = 1_000_000;
    const OUT_BYTES: usize = 4_000_000;
    /// The prepass's caps for one output (blur.rs: `AREA_OUTPUTS`, `KEPT_OUTPUTS`).
    const BUDGET: i64 = 2 * OUT;
    const KEPT: usize = 4 * OUT_BYTES;

    /// A small generator (xorshift), so the randomized cases repeat.
    struct Rng(u64);
    impl Rng {
        fn next(&mut self) -> u64 {
            let mut x = self.0;
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            self.0 = x;
            x
        }
        fn below(&mut self, n: u64) -> u64 {
            self.next() % n.max(1)
        }
    }

    /// One material of the simulated scene, with the renderer's side of it as blur.rs keeps
    /// it: its picture, its element's damage count, and the record its picture was made from.
    #[derive(Clone, Debug)]
    struct Sim {
        rank: u8,
        /// In outputs.
        size: f64,
        /// What is behind it but materials changes every frame (a video, a typing window).
        changing: bool,
        /// Its first blurs that fail (u32::MAX: all of them).
        fail_first: u32,
        // The renderer's side.
        pic: usize,
        version: u64,
        record: Option<(Vec<(usize, u64)>, u64)>,
        outside: u64,
        drew: u64,
        tries: u32,
        last: Option<bool>,
    }

    impl Sim {
        fn new(size: f64) -> Sim {
            Sim { rank: 2, size, changing: false, fail_first: 0, pic: 0, version: 0, record: None, outside: 0, drew: 0, tries: 0, last: None }
        }
        fn area(&self) -> i64 {
            (self.size * OUT as f64) as i64
        }
        fn bytes(&self) -> usize {
            (self.size * OUT_BYTES as f64) as usize
        }
    }

    /// A scene: materials front to back (index = place), each with the materials behind it
    /// within its region (by id, later in the order), and an order that may change.
    struct World {
        sims: Vec<Sim>,
        /// overlap[a][b]: material b is behind a (when later in the order) within a's region.
        overlap: Vec<Vec<bool>>,
        /// The scene's order, front to back, as ids into `sims`.
        order: Vec<usize>,
        state: State<usize>,
        frame: u64,
        kept_max: usize,
    }

    /// What one frame did, for the checks.
    #[derive(Default)]
    struct Seen {
        asked: bool,
        blurs: usize,
        bumps: Vec<usize>,
        blurred_not_stale: Vec<usize>,
        bumped_unchanged: Vec<usize>,
        owed_too_long: Vec<(usize, u64)>,
        /// Drawn without for room while one later in the taking-part order holds a picture.
        without_before_later: Vec<(usize, usize)>,
        spent: i64,
        held: usize,
        decisions: Vec<(usize, Decision)>,
    }

    impl World {
        fn new(sims: Vec<Sim>, overlap: Vec<Vec<bool>>) -> World {
            let order = (0..sims.len()).collect();
            World { sims, overlap, order, state: State::default(), frame: 0, kept_max: KEPT }
        }

        fn stacked(n: usize, size: f64) -> World {
            World::new((0..n).map(|_| Sim::new(size)).collect(), vec![vec![true; n]; n])
        }

        /// A material arrives in front of all, overlapping nothing; its id.
        fn arrive(&mut self, sim: Sim) -> usize {
            let id = self.sims.len();
            self.sims.push(sim);
            for row in self.overlap.iter_mut() {
                row.push(false);
            }
            self.overlap.push(vec![false; id + 1]);
            self.order.insert(0, id);
            id
        }

        fn record_of(&self, id: usize, taking: &[usize]) -> (Vec<(usize, u64)>, u64) {
            let pos = self.order.iter().position(|&x| x == id).unwrap();
            let behind = taking.iter().filter(|&&b| self.order.iter().position(|&x| x == b).unwrap() > pos && self.overlap[id][b]).map(|&b| (b, self.sims[b].version)).collect();
            (behind, self.sims[id].outside)
        }

        /// One frame: what changed outside, then taking part, the step, and its actions
        /// carried out back to front, as blur.rs does.
        fn frame(&mut self) -> Seen {
            self.frame += 1;
            let f = self.frame;
            for s in self.sims.iter_mut() {
                if s.changing {
                    s.outside += 1;
                }
            }
            let ranks: Vec<u8> = self.order.iter().map(|&id| self.sims[id].rank).collect();
            let part = taking_part(&ranks, PLANNED_MAX);
            let mut seen = Seen::default();
            // Leaving the 64: the picture goes, one change of what it draws.
            for (k, &id) in self.order.iter().enumerate() {
                if !part[k] {
                    let s = &mut self.sims[id];
                    s.pic = 0;
                    s.record = None;
                    s.last = None;
                    if s.drew != 0 {
                        s.drew = 0;
                        s.version += 1;
                        seen.bumps.push(id);
                    }
                }
            }
            let taking: Vec<usize> = self.order.iter().enumerate().filter(|(k, _)| part[*k]).map(|(_, &id)| id).collect();
            let stale: Vec<bool> = taking.iter().map(|&id| self.sims[id].pic == 0 || self.sims[id].record.as_ref() != Some(&self.record_of(id, &taking))).collect();
            let ins: Vec<In<usize>> = taking
                .iter()
                .enumerate()
                .map(|(t, &id)| {
                    let s = &self.sims[id];
                    In {
                        key: id,
                        rank: s.rank,
                        seen: true,
                        area: s.area(),
                        bytes: s.bytes(),
                        fit: (1, 1, 1),
                        stale: stale[t],
                        pic: s.pic,
                        reusable: s.pic > 0,
                        last: s.last,
                        drew: s.drew,
                        look: 7,
                        behind: (t + 1..taking.len()).filter(|&b| self.overlap[id][taking[b]]).collect(),
                        ..Default::default()
                    }
                })
                .collect();
            let scene = Scene { frame: f, budget: BUDGET, kept_max: self.kept_max, masked: false, move_no: 0, freeze: None, again: false, mats: &ins, idle: &[] };
            let (state, acts) = step(std::mem::take(&mut self.state), &scene);
            self.state = state;
            seen.spent = acts.spent;
            seen.held = acts.held;
            seen.blurs = acts.blurs;
            let mut failed = false;
            // Back to front.
            for t in (0..taking.len()).rev() {
                let id = taking[t];
                seen.decisions.push((id, acts.decisions[t]));
                match acts.decisions[t] {
                    Decision::Blur => {
                        if !stale[t] {
                            seen.blurred_not_stale.push(id);
                        }
                        let record = self.record_of(id, &taking);
                        let s = &mut self.sims[id];
                        s.tries += 1;
                        if acts.drop_first[t] {
                            s.pic = 0;
                            s.record = None;
                        }
                        if s.tries <= s.fail_first {
                            s.last = Some(false);
                            failed = true;
                            // What it drew before, if it still has it.
                            if s.pic == 0 && s.drew != 0 {
                                s.drew = 0;
                                s.version += 1;
                                seen.bumps.push(id);
                            }
                            continue;
                        }
                        s.last = Some(true);
                        s.pic = s.bytes();
                        s.record = Some(record);
                    }
                    d => {
                        self.sims[id].last = None;
                        if acts.drop[t] {
                            self.sims[id].pic = 0;
                            self.sims[id].record = None;
                        }
                        if d == Decision::Keep && !stale[t] {
                            let record = self.record_of(id, &taking);
                            self.sims[id].record = Some(record);
                        }
                    }
                }
                if acts.bump[t] {
                    let s = &mut self.sims[id];
                    s.version += 1;
                    seen.bumps.push(id);
                    if acts.decisions[t] != Decision::Blur && acts.drew[t] == s.drew {
                        seen.bumped_unchanged.push(id);
                    }
                }
                self.sims[id].drew = acts.drew[t];
            }
            for (&id, m) in &self.state.mats {
                if let Some(o) = m.owed
                    && f - o > PLANNED_MAX as u64 / 2
                {
                    seen.owed_too_long.push((id, f - o));
                }
            }
            // Room in the taking-part order: none drawn without for it while one later holds a
            // picture.
            let mut prio: Vec<usize> = (0..taking.len()).collect();
            prio.sort_by_key(|&t| (self.sims[taking[t]].rank.min(2), t));
            for (p, &t) in prio.iter().enumerate() {
                if acts.decisions[t] == Decision::Without
                    && let Some(&l) = prio[p + 1..].iter().find(|&&l| self.sims[taking[l]].pic > 0)
                {
                    seen.without_before_later.push((taking[t], taking[l]));
                }
            }
            seen.asked = acts.again || failed;
            seen
        }

        /// Frames until none is asked; panics past `limit`.
        fn settle(&mut self, limit: u64) -> u64 {
            for k in 1..=limit {
                let s = self.frame();
                check(&s, self.kept_max);
                assert!(s.blurred_not_stale.is_empty(), "frame {k}: blurred with nothing changed: {:?}", s.blurred_not_stale);
                if !s.asked {
                    return k;
                }
            }
            panic!("still asking for frames after {limit}");
        }
    }

    /// The caps, a frame's bumps, and the owed bound.
    fn check(s: &Seen, kept_max: usize) {
        assert!(s.spent <= BUDGET, "area {} over {}", s.spent, BUDGET);
        assert!(s.blurs <= BLURS_MAX);
        assert!(s.held <= kept_max, "held {} over {}", s.held, kept_max);
        assert!(s.bumped_unchanged.is_empty(), "damage with nothing drawn differently: {:?}", s.bumped_unchanged);
        assert!(s.owed_too_long.is_empty(), "owed past the bound: {:?}", s.owed_too_long);
        assert!(s.without_before_later.is_empty(), "drawn without while a later one holds a picture: {:?}", s.without_before_later);
    }

    /// The coordinator's reading of 940a38450: memory has the taking-part order too. Six
    /// materials of 0.8 output each fill the pictures' bound; a seventh opens focused in front:
    /// it is blurred in its first frame, the one furthest back is drawn without, nothing else
    /// changes, and no frame is asked after.
    #[test]
    fn a_window_opened_focused_has_room_first() {
        let pic = Sim::new(0.8).bytes();
        for (rank, size) in [(1u8, 0.8), (0u8, 0.0001)] {
            let mut w = World::new((0..6).map(|_| Sim::new(0.8)).collect(), vec![vec![false; 6]; 6]);
            w.kept_max = 6 * pic;
            w.settle(8);
            assert!(w.sims.iter().all(|s| s.pic > 0), "the six are kept");
            let back = *w.order.last().unwrap();
            let mut new = Sim::new(size);
            new.rank = rank;
            let id = w.arrive(new);
            let f = w.frame();
            check(&f, w.kept_max);
            let of = |k: usize| f.decisions.iter().find(|(x, _)| *x == k).map(|(_, d)| *d);
            assert_eq!(of(id), Some(Decision::Blur), "rank {rank}: the new one is blurred in its first frame: {:?}", f.decisions);
            assert_eq!(of(back), Some(Decision::Without), "rank {rank}: the one furthest back is drawn without: {:?}", f.decisions);
            for k in 0..6 {
                if k != back {
                    assert_eq!(of(k), Some(Decision::Keep), "rank {rank}: {k} kept: {:?}", f.decisions);
                }
            }
            assert_eq!(f.bumps.iter().filter(|&&b| b != id && b != back).count(), 0, "rank {rank}: nothing else changes: {:?}", f.bumps);
            assert!(!f.asked, "rank {rank}: no frame asked after");
            assert_eq!(w.settle(2), 1, "rank {rank}: and none the frame after");
        }
    }

    /// Reader two's S1: 98 static surfaces stacked on one spot, each a material. 64 take
    /// part and settle; the 34 others hold nothing and cost nothing; then nothing is asked.
    #[test]
    fn ninety_eight_static_stacked_settle() {
        let mut w = World::stacked(98, 0.0001);
        let frames = w.settle(4);
        assert!(frames <= 2, "settled after {frames}");
        let s = w.frame();
        assert!(!s.asked && s.bumps.is_empty() && s.blurs == 0);
        assert_eq!(w.state.mats.len(), PLANNED_MAX);
        assert_eq!(w.sims.iter().filter(|s| s.pic > 0).count(), PLANNED_MAX);
    }

    /// N materials of a whole output stacked, nothing changing: each blurred once, back to
    /// front, two a frame; the frame that blurs the front one, frame ceil(N / 2), asks no other.
    /// Small ones all fit in frame 1.
    #[test]
    fn stacked_whole_outputs_settle_in_half_their_count() {
        for n in [1usize, 2, 3, 4, 6, 64] {
            let mut w = World::stacked(n, 1.0);
            w.kept_max = usize::MAX;
            let frames = w.settle(200);
            assert_eq!(frames as usize, n.div_ceil(2), "{n} stacked: frames");
            assert!(w.sims.iter().all(|s| s.tries == 1), "{n} stacked: each blurred once: {:?}", w.sims.iter().map(|s| s.tries).collect::<Vec<_>>());
        }
        for n in [1usize, 2, 3, 4, 6, 32] {
            let mut w = World::stacked(n, 2.0 / 32.0);
            assert_eq!(w.settle(10), 1, "{n} small stacked: frames");
        }
    }

    /// A video behind four stacked materials of a whole output: each is blurred within two
    /// frames of its last, none starves, and the frames end once the video stops.
    #[test]
    fn a_video_behind_four_stacked() {
        let mut w = World::stacked(4, 1.0);
        w.kept_max = usize::MAX;
        for s in w.sims.iter_mut() {
            s.changing = true;
        }
        let mut last = [0u64; 4];
        for f in 1..=60u64 {
            let s = w.frame();
            check(&s, w.kept_max);
            assert!(s.asked);
            for (id, d) in &s.decisions {
                if *d == Decision::Blur {
                    assert!(f - last[*id] <= 2, "material {id} blurred at {f}, last at {}", last[*id]);
                    last[*id] = f;
                }
            }
            assert!(last.iter().all(|l| f - l < 2), "frame {f}: {last:?}");
        }
        for s in w.sims.iter_mut() {
            s.changing = false;
        }
        let frames = w.settle(10);
        assert!(frames <= 3, "after the video: {frames} frames");
    }

    /// Reader two's S1, second case: 65 static materials side by side, one owed in the first
    /// frame: it is blurred within the bound and the scene goes quiet; the 65th takes no part.
    #[test]
    fn sixty_five_with_one_deferred() {
        let n = 65;
        let mut sims: Vec<Sim> = (0..n).map(|_| Sim::new(0.03)).collect();
        // The first 64 fill the budget but one: 2 outputs read past 64 × 0.03.
        sims[0].size = 0.2;
        let mut w = World::new(sims, vec![vec![false; n]; n]);
        let first = w.frame();
        check(&first, w.kept_max);
        assert!(first.decisions.iter().any(|(_, d)| *d == Decision::Defer), "some deferred");
        let frames = w.settle(PLANNED_MAX as u64);
        assert!(frames <= 3, "settled after {frames}");
        assert!(w.sims[..64].iter().all(|s| s.pic > 0));
        assert_eq!(w.sims[64].pic, 0);
        assert!(!w.state.mats.contains_key(&64));
    }

    /// Reader two's S2, first case: 63 other materials, two of them whole outputs that change
    /// every frame in front, and a victim of two materials behind them all. One of the victim's
    /// takes part and is blurred within the bound every time it is owed; the other takes none.
    #[test]
    fn sixty_three_clients_and_a_victim_with_two() {
        let n = 65;
        let mut sims: Vec<Sim> = (0..n).map(|_| Sim::new(0.0001)).collect();
        for s in sims.iter_mut().take(2) {
            s.size = 1.0;
            s.changing = true;
        }
        sims[63].size = 0.5;
        sims[64].size = 0.5;
        let mut overlap = vec![vec![false; n]; n];
        for row in overlap.iter_mut().take(2) {
            row[63] = true;
            row[64] = true;
        }
        let mut w = World::new(sims, overlap);
        for _ in 0..200 {
            let s = w.frame();
            check(&s, w.kept_max);
        }
        assert!(w.sims[63].pic > 0, "the victim's first is blurred");
        assert_eq!(w.sims[64].tries, 0, "the victim's second takes no part");
    }

    /// Reader two's S2, second case: 127 connections, each a whole output changing every
    /// frame, and a victim behind them. Unfocused, it takes no part (the README's limit).
    /// Focused, it takes part first and is blurred within the bound every time it is owed.
    #[test]
    fn a_hundred_twenty_seven_connections() {
        for focused in [false, true] {
            let n = 128;
            let mut sims: Vec<Sim> = (0..n).map(|_| Sim::new(1.0)).collect();
            // The video is behind them all, the victim's included.
            for s in sims.iter_mut() {
                s.changing = true;
            }
            if focused {
                sims[127].rank = 1;
            }
            let mut w = World::new(sims, vec![vec![true; n]; n]);
            w.kept_max = usize::MAX;
            let mut blurred = 0;
            for _ in 0..300 {
                let s = w.frame();
                check(&s, w.kept_max);
                blurred += s.decisions.iter().filter(|(id, d)| *id == 127 && *d == Decision::Blur).count();
            }
            if focused {
                assert!(blurred >= 300 / (PLANNED_MAX / 2 + 1), "the focused victim blurred {blurred} times in 300 frames");
            } else {
                assert_eq!(blurred, 0);
                assert_eq!(w.sims[127].pic, 0);
            }
        }
    }

    /// Reader two's two orders that broke "a later one never goes ahead": each decided in one
    /// frame, the blurs are a prefix of the order (oldest claim first), and none is skipped.
    #[test]
    fn a_later_claim_never_goes_ahead() {
        let item = |owed: Option<u64>, area: f64| -> (In<usize>, Option<u64>) {
            (In { seen: true, stale: true, area: (area * OUT as f64) as i64, bytes: 1, ..Default::default() }, owed)
        };
        // A: one client's two owed since frame 1, a newer one, a third: the two, then the newer.
        // B: three owed (1, 2, 3) of 0.7 and a newer one of 0.5: the first two only.
        type Case = (Vec<(In<usize>, Option<u64>)>, Vec<Decision>);
        let cases: [Case; 2] = [
            // Within the newer claim, back to front: the last one goes first.
            (vec![item(Some(1), 0.6), item(Some(1), 0.6), item(None, 0.6), item(None, 0.6)], vec![Decision::Blur, Decision::Blur, Decision::Defer, Decision::Blur]),
            (vec![item(Some(1), 0.7), item(Some(2), 0.7), item(Some(3), 0.7), item(None, 0.5)], vec![Decision::Blur, Decision::Blur, Decision::Defer, Decision::Defer]),
        ];
        for (k, (items, want)) in cases.into_iter().enumerate() {
            let mut state = State::default();
            let mats: Vec<In<usize>> = items
                .iter()
                .enumerate()
                .map(|(i, (m, o))| {
                    state.mats.insert(i, Mat { owed: *o, ..Default::default() });
                    In { key: i, ..m.clone() }
                })
                .collect();
            let scene = Scene { frame: 10, budget: BUDGET, kept_max: KEPT, masked: false, move_no: 0, freeze: None, again: false, mats: &mats, idle: &[] };
            let (_, a) = step(state, &scene);
            assert_eq!(a.decisions, want, "case {}", ["A", "B"][k]);
        }
    }

    /// A frozen picture (pixman's move rule) is not blurred, not owed, reads nothing, and asks
    /// for no frame, also when it was owed.
    #[test]
    fn frozen_is_free_and_quiet() {
        let mut state = State::default();
        state.mats.insert(0, Mat { owed: Some(1), choice: Some((true, 4)), ..Default::default() });
        let m = In { key: 0, seen: true, stale: true, area: OUT, bytes: 10, pic: 10, reusable: true, grabbed: true, moved: true, look: 3, drew: 3, ..Default::default() };
        let mats = [m];
        let scene = Scene { frame: 5, budget: BUDGET, kept_max: KEPT, masked: true, move_no: 4, freeze: None, again: false, mats: &mats, idle: &[] };
        let (state, a) = step(state, &scene);
        assert_eq!(a.decisions, vec![Decision::Keep]);
        assert!(a.frozen[0] && !a.again && a.spent == 0 && !a.bump[0]);
        assert!(state.mats[&0].owed.is_none() && state.mats[&0].frozen);
    }

    /// A blur that fails: counted; after `FAILS_MAX` in a row the material is given up, drawn
    /// without, asking nothing, until its fit changes.
    #[test]
    fn failing_blurs_are_given_up_until_the_fit_changes() {
        let mut w = World::stacked(3, 0.1);
        w.sims[2].fail_first = u32::MAX;
        let frames = w.settle(20);
        assert!(frames <= 2 * FAILS_MAX as u64 + 2, "settled after {frames}");
        assert_eq!(w.sims[2].tries, FAILS_MAX);
        assert!(w.state.mats[&2].given_up.is_some());
        let s = w.frame();
        assert!(!s.asked && s.blurs == 0);
    }

    /// Random scenes, more than 64 materials included, stacked and overlapping, some changing
    /// every frame, some whose pictures fail, with focus changes and raises between frames;
    /// then left alone. Every frame: the area and the bytes within their caps (the bytes at
    /// their peak), no damage with nothing drawn differently, no material blurred with nothing
    /// changed for it, none owed past the bound. Left alone, frames end within the bound.
    #[test]
    fn random_scenes_hold_the_rules() {
        let mut rng = Rng(0x5eed_1234_abcd_0001);
        for _case in 0..300 {
            let n = 1 + rng.below(100) as usize;
            let sims: Vec<Sim> = (0..n)
                .map(|_| {
                    let mut s = Sim::new([0.0001, 0.01, 0.1, 0.4, 0.8, 1.0][rng.below(6) as usize]);
                    s.changing = rng.below(6) == 0;
                    s.fail_first = [0, 0, 0, 1, 2, u32::MAX][rng.below(6) as usize];
                    s
                })
                .collect();
            let overlap: Vec<Vec<bool>> = (0..n).map(|_| (0..n).map(|_| rng.below(3) == 0).collect()).collect();
            let mut w = World::new(sims, overlap);
            w.kept_max = [KEPT, KEPT / 3, usize::MAX][rng.below(3) as usize];
            for _ in 0..40 {
                if rng.below(4) == 0 {
                    // A raise: one goes to the front.
                    let k = rng.below(n as u64) as usize;
                    let id = w.order.remove(k);
                    w.order.insert(0, id);
                }
                if rng.below(4) == 0 {
                    // The focus moves.
                    for s in w.sims.iter_mut() {
                        s.rank = 2;
                    }
                    let k = rng.below(n as u64) as usize;
                    w.sims[k].rank = 1;
                }
                let s = w.frame();
                check(&s, w.kept_max);
                assert!(s.blurred_not_stale.is_empty(), "blurred with nothing changed: {:?}", s.blurred_not_stale);
            }
            // Left alone.
            for s in w.sims.iter_mut() {
                s.changing = false;
            }
            let depth = PLANNED_MAX as u64;
            w.settle((33 * FAILS_MAX as u64 + 1) * (depth + 1));
        }
    }

    /// Taking part: the shell's, then the focused window's, then front to back.
    #[test]
    fn taking_part_by_rank_then_order() {
        let mut ranks = vec![2u8; 70];
        ranks[69] = 0;
        ranks[68] = 1;
        let t = taking_part(&ranks, PLANNED_MAX);
        assert!(t[69] && t[68]);
        assert_eq!(t.iter().filter(|x| **x).count(), PLANNED_MAX);
        assert!(t[..62].iter().all(|x| *x) && !t[62] && !t[67]);
    }
}
