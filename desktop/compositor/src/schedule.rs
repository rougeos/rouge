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
//!   behind it now (`In::stale`, the renderer's observation; a picture keeps the place where it
//!   was made, so one put off or frozen while it moved stays stale until it is made where it
//!   is). Not one frozen by pixman's move rule, nor one given up. One owed whose picture shows
//!   what is behind again (what changed went back) is owed no more: kept, not blurred. A
//!   material only idle (in no frame) or hidden keeps no claim: back, it claims anew.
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
//!   decided before the order of claims is looked at. One drawn without for room stays so while
//!   the scene's order is the same, for `ROOM_KEEP_MS` (and so do those after it): another
//!   client's resizing does not make its blur come and go frame by frame.
//! - Within the frame the bound holds too, counted in the order the prepass carries it out:
//!   first every picture that goes is freed (the idle evicted, the pictures of those drawn
//!   without, an old picture that cannot be reused); then the blurs, back to front, each new
//!   picture made beside its old one. Where the two do not fit, idle pictures (the least
//!   recently drawn first) go, then its own old one (`drop_first`). Then it fits, as every other
//!   holds at most its room. `Actions::held` is that order's peak, and the unit model replays
//!   it on its own.
//! - **Failures** are inputs: a blur that failed draws what it drew before (nothing in front sees
//!   a change; but for a blur whose old picture had to go first, `drop_first`) and asks a frame
//!   (blur.rs); its material's next step counts it. After `FAILS_MAX` in a row it is given up
//!   (`GivenUp`): drawn without, asking nothing, until its picture's size or the scale changes.
//!   Being hidden is decided first and does not end it. Failures with none drawn between,
//!   anywhere, turn the blur off before that (`Health`).
//! - **Damage**: a material's damage changes (`Actions::bump`) only when it is blurred or when
//!   what it draws changes (`In::look`, or its picture gone); never for what other materials do.
//! - **Another frame** is wanted when a material is owed, or when a material kept as it is has
//!   one behind it whose damage changed this frame (it sees the change in the next frame).

use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};
use std::time::{Duration, Instant};

/// The most materials taking part in a frame.
pub const PLANNED_MAX: usize = 64;
/// The most blurs made in a frame.
pub const BLURS_MAX: usize = 32;
/// The blurs of one material that may fail in a row before it is given up, until its size or
/// the scale changes.
pub const FAILS_MAX: u32 = 3;
/// One drawn without for room stays so this long (ms) while the scene's order is the same, so
/// that another client's resizing does not make its blur come and go frame by frame.
pub const ROOM_KEEP_MS: u64 = 1000;
/// Once the blur is off for failures, the first wait before one blur is tried again, and the
/// most the wait grows to (doubling at each try that fails).
pub const RETRY_FIRST: Duration = Duration::from_secs(10);
pub const RETRY_MAX: Duration = Duration::from_secs(300);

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
    /// Drawn without for room: the scene's order then, and when (`ROOM_KEEP_MS`).
    pub out: Option<(u64, u64)>,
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
    /// A time in ms, from any start (`ROOM_KEEP_MS`).
    pub ms: u64,
    pub mats: &'a [In<K>],
    /// The pictures held by materials not drawn this frame (not in it, or not seen): their
    /// bytes.
    pub idle: &'a [(K, usize)],
    /// The keys whose state is kept though not in `mats` (blur.rs: the cache's entries, kept
    /// for `KEEP` after a material was last in a frame), so that a give-up outlives a frame out
    /// of the scene. A key in none of `mats`, `idle` and this loses its state.
    pub known: &'a [K],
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
    /// Its picture is dropped, before the frame's first blur (none is drawn, none kept).
    pub drop: Vec<bool>,
    /// Drawn without for room because it was in the frames before (`ROOM_KEEP_MS`).
    pub kept_out: Vec<bool>,
    /// Its picture is kept as it was through a move (pixman), moved with it.
    pub frozen: Vec<bool>,
    /// A blur's old picture goes before the frame's first blur (it cannot be reused, or there
    /// is no room for both): a blur that then fails draws nothing.
    pub drop_first: Vec<bool>,
    /// Its damage changes; and what it draws now (`In::drew` of the next frame).
    pub bump: Vec<bool>,
    pub drew: Vec<u64>,
    /// The idle pictures that go.
    pub evicted: Vec<K>,
    /// Another frame is wanted.
    pub again: bool,
    /// The area read, the blurs made, the most bytes held at once in the frame (in the
    /// prepass's order, after the frees).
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
            kept_out: Vec::new(),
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
    let kept_max = scene.kept_max;
    {
        let in_mats: HashSet<&K> = mats.iter().map(|m| &m.key).collect();
        let in_idle: HashSet<&K> = scene.idle.iter().map(|(k, _)| k).chain(scene.known).collect();
        state.mats.retain(|k, _| in_mats.contains(k) || in_idle.contains(k));
        // Only idle (not in the frame): no claim, as one hidden has none.
        for (k, e) in state.mats.iter_mut() {
            if !in_mats.contains(k) {
                e.owed = None;
            }
        }
    }
    // The scene's order, for the rule that keeps one drawn without for room so (`ROOM_KEEP_MS`).
    let order = {
        let mut h = std::collections::hash_map::DefaultHasher::new();
        for m in mats {
            m.key.hash(&mut h);
            m.rank.min(2).hash(&mut h);
        }
        h.finish()
    };
    let mut a = Actions::<K> { frozen: vec![false; n], drop_first: vec![false; n], kept_out: vec![false; n], ..Default::default() };
    let mut d: Vec<Option<Decision>> = vec![None; n];
    let mut owed: Vec<Option<u64>> = vec![None; n];
    for (i, m) in mats.iter().enumerate() {
        let e = state.mats.entry(m.key.clone()).or_default();
        match m.last {
            Some(true) => e.fails = 0,
            Some(false) => e.fails = e.fails.saturating_add(1),
            None => {}
        }
        // Not seen: decided before its fit is compared (a hidden one's fit is none).
        if !m.seen {
            d[i] = Some(Hidden);
            continue;
        }
        if e.given_up.is_some_and(|f| f != m.fit) {
            e.given_up = None;
            e.fails = 0;
        }
        if e.fails >= FAILS_MAX && e.given_up.is_none() {
            e.given_up = Some(m.fit);
            a.given_up += 1;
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
    // the sum stays within the bound; from the first past it on, drawn without. One drawn
    // without for room stays so while the order is the same, for `ROOM_KEEP_MS`.
    let mut prio: Vec<usize> = (0..n).collect();
    prio.sort_by_key(|&i| (mats[i].rank.min(2), i));
    let mut room: usize = 0;
    let mut full = false;
    for &i in &prio {
        if matches!(d[i], Some(Hidden) | Some(GivenUp)) {
            continue;
        }
        let Some(e) = state.mats.get_mut(&mats[i].key) else { continue };
        let held_out = e.out.is_some_and(|(o, t)| o == order && scene.ms.saturating_sub(t) < ROOM_KEEP_MS);
        let need = mats[i].bytes.max(mats[i].pic);
        if !full && !held_out && room.saturating_add(need) <= kept_max {
            room = room.saturating_add(need);
            e.out = None;
        } else {
            full = true;
            d[i] = Some(Without);
            a.kept_out[i] = held_out;
            if !held_out {
                e.out = Some((order, scene.ms));
            }
        }
    }
    // The blurs: the oldest claim first; within a claim, back to front; at the first that does
    // not fit the frame's count or area, the rest are owed.
    let mut wants: Vec<usize> = (0..n).filter(|&i| d[i].is_none()).collect();
    wants.sort_by_key(|&i| (owed[i].unwrap_or(frame), std::cmp::Reverse(i)));
    for i in wants {
        let area = mats[i].area.max(0);
        if a.blurs >= BLURS_MAX || a.spent.saturating_add(area) > scene.budget {
            break;
        }
        d[i] = Some(Blur);
        a.spent = a.spent.saturating_add(area);
        a.blurs += 1;
    }
    let decisions: Vec<Decision> = d.into_iter().map(|x| x.unwrap_or(Defer)).collect();
    // Memory, in the order the prepass carries it out: first every picture that goes is freed
    // (the idle evicted, those that keep none, the old ones that go first); then the blurs,
    // back to front, each new picture made beside its old one, which goes after.
    // An old picture that cannot be reused always goes first.
    let has = |i: usize| mats[i].pic > 0;
    let mut old: Vec<usize> = (0..n)
        .map(|i| match decisions[i] {
            Keep if has(i) => mats[i].pic,
            Defer | Blur if has(i) && mats[i].reusable => mats[i].pic,
            _ => 0,
        })
        .collect();
    a.drop = (0..n).map(|i| has(i) && matches!(decisions[i], Without | GivenUp | Defer | Blur) && old[i] == 0).collect();
    for i in 0..n {
        if decisions[i] == Blur && has(i) && !mats[i].reusable {
            a.drop_first[i] = true;
            a.drop[i] = false;
        }
    }
    let used = |k: &K| state.mats.get(k).map_or(0, |e| e.used);
    let mut idle_order: Vec<usize> = (0..scene.idle.len()).collect();
    idle_order.sort_by_key(|&k| (used(&scene.idle[k].0), k));
    let mut idle_order = std::collections::VecDeque::from(idle_order);
    let mut live: usize = old.iter().chain(scene.idle.iter().map(|(_, b)| b)).fold(0usize, |s, b| s.saturating_add(*b));
    for i in (0..n).rev() {
        if decisions[i] != Blur {
            continue;
        }
        let b = mats[i].bytes;
        while live.saturating_add(b) > kept_max {
            if let Some(k) = idle_order.pop_front() {
                live = live.saturating_sub(scene.idle[k].1);
                a.evicted.push(scene.idle[k].0.clone());
            } else if old[i] > 0 {
                live = live.saturating_sub(old[i]);
                old[i] = 0;
                a.drop_first[i] = true;
            } else {
                break;
            }
        }
        live = live.saturating_add(b).saturating_sub(old[i]);
    }
    // The peak, replayed with what was decided: after the frees, then each blur.
    {
        let idle_left: usize = idle_order.iter().fold(0usize, |s, &k| s.saturating_add(scene.idle[k].1));
        let mut cur = old.iter().fold(idle_left, |s, b| s.saturating_add(*b));
        let mut peak = cur;
        for i in (0..n).rev() {
            if decisions[i] == Blur {
                peak = peak.max(cur.saturating_add(mats[i].bytes));
                cur = cur.saturating_add(mats[i].bytes).saturating_sub(old[i]);
            }
        }
        a.held = peak;
    }
    // What each draws, and the next state.
    for (i, m) in mats.iter().enumerate() {
        let e = state.mats.entry(m.key.clone()).or_default();
        let dec = decisions[i];
        let has_now = match dec {
            Blur => true,
            Keep => m.pic > 0,
            Defer => old[i] > 0,
            Without | GivenUp | Hidden => false,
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
        let now = drawing(m.look, has_now);
        a.bump.push(dec == Blur || now != m.drew);
        a.drew.push(now);
    }
    a.again = decisions.contains(&Defer) || (0..n).any(|i| decisions[i] == Keep && mats[i].behind.iter().any(|&j| j < n && a.bump[j]));
    a.decisions = decisions;
    (state, a)
}

/// The blur's health across frames, the cache's one count of failures and what the clients are
/// told (blur.rs carries it; pure, the instants are inputs, so that its cases drive it).
///
/// - **Off**: at the end of an ordinary frame where the blurs failed `FAILS_MAX` times in a row
///   with none succeeding between (anywhere, whatever the materials), the blur is off: nothing
///   is blurred and the clients are told. So one window alone whose blur fails turns it off.
///   A material failing while others succeed is given up by itself (`step`).
/// - **Tried again**: once off, one blur (of a material taking part) is tried after a wait: 10 s
///   the first time. A try that fails doubles the wait, up to 5 minutes; a time with nothing to
///   try waits again as long. A try that succeeds turns the blur on (drawn), but the clients
///   are told only after a whole ordinary frame with no failure.
/// - **The wait** goes back to its first only once the blur has stayed on for as long as the
///   wait last served; off again before that, it doubles. So each of on and off is told at most
///   once a wait: off may follow an on at once (a clean frame, then three failures), but the
///   on after it comes only after the doubled wait.
#[derive(Clone, Debug)]
pub struct Health {
    pub first: Duration,
    streak: u32,
    failed_in_frame: bool,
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
    /// Off: the blurs failed in a row (their count), the next try after the wait.
    Off(u32, Duration),
    On,
}

impl Default for Health {
    fn default() -> Self {
        Health { first: RETRY_FIRST, streak: 0, failed_in_frame: false, off: false, told_on: true, wait: None, retry_at: None, back_at: None }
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

    /// One blur of an ordinary frame, in the order made (back to front). Failures in a row,
    /// anywhere: three failing at the end of a frame turn the blur off for every window, even
    /// when others were drawn earlier in that frame. By design: what makes a blur fail is the
    /// renderer (an allocation, a draw), not a value a client sets (README, the material's
    /// security notes).
    pub fn blur(&mut self, ok: bool) {
        if ok {
            self.streak = 0;
        } else {
            self.streak = self.streak.saturating_add(1);
            self.failed_in_frame = true;
        }
    }

    /// The end of an ordinary frame (the blur on).
    pub fn end_frame(&mut self, now: Instant) -> Told {
        let failed = std::mem::take(&mut self.failed_in_frame);
        if self.off {
            return Told::Same;
        }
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

    /// A try at `now`: None, nothing to try (the same wait again); its result.
    pub fn tried(&mut self, now: Instant, ok: Option<bool>) {
        let w = self.wait.unwrap_or(self.first);
        match ok {
            None => self.retry_at = now.checked_add(w),
            Some(true) => {
                self.off = false;
                self.streak = 0;
                self.retry_at = None;
                self.back_at = Some(now);
            }
            Some(false) => {
                let w = w.saturating_mul(2).min(RETRY_MAX.max(self.first));
                self.wait = Some(w);
                self.retry_at = now.checked_add(w);
            }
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
    /// it: its picture (its bytes, the size and the place it was made at), its element's damage
    /// count, and the record its picture was made from.
    #[derive(Clone, Debug)]
    struct Sim {
        rank: u8,
        /// In outputs.
        size: f64,
        /// Where it is (a place, any unit).
        pos: i64,
        /// In the frame (else its picture, if any, is idle), and seen (else Hidden).
        present: bool,
        covered: bool,
        /// What is behind it but materials changes every frame (a video, a typing window).
        changing: bool,
        /// Its first blurs that fail (u32::MAX: all of them); its next blurs whose drawing of
        /// what is behind fails (blur.rs, `Fail::Behind`: not counted).
        fail_first: u32,
        behind_fails: u32,
        // The renderer's side.
        pic: usize,
        pic_size: f64,
        at: i64,
        version: u64,
        record: Option<(Vec<(usize, u64)>, u64)>,
        outside: u64,
        drew: u64,
        tries: u32,
        last: Option<bool>,
    }

    impl Sim {
        fn new(size: f64) -> Sim {
            Sim {
                rank: 2,
                size,
                pos: 0,
                present: true,
                covered: false,
                changing: false,
                fail_first: 0,
                behind_fails: 0,
                pic: 0,
                pic_size: 0.0,
                at: 0,
                version: 0,
                record: None,
                outside: 0,
                drew: 0,
                tries: 0,
                last: None,
            }
        }
        fn area(&self) -> i64 {
            (self.size * OUT as f64) as i64
        }
        fn bytes(&self) -> usize {
            (self.size * OUT_BYTES as f64) as usize
        }
        fn reusable(&self) -> bool {
            self.pic > 0 && self.pic_size == self.size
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
        /// The bytes live at their most in the frame, carried out as blur.rs does (the frees,
        /// then each blur back to front, the new picture beside the old): not step's report.
        peak: usize,
        decisions: Vec<(usize, Decision)>,
        kept_out: Vec<usize>,
        /// The blurs' outcomes for `Health`, in the order made: the blur's own (None: what is
        /// behind could not be drawn, which says nothing of it).
        outcomes: Vec<Option<bool>>,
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

        fn live(&self) -> usize {
            self.sims.iter().map(|s| s.pic).sum()
        }

        /// One frame: what changed outside, then taking part, the step, and its actions
        /// carried out as blur.rs does.
        fn frame(&mut self) -> Seen {
            self.frame += 1;
            let f = self.frame;
            for s in self.sims.iter_mut() {
                if s.changing {
                    s.outside += 1;
                }
            }
            let scene_order: Vec<usize> = self.order.iter().copied().filter(|&id| self.sims[id].present).collect();
            let ranks: Vec<u8> = scene_order.iter().map(|&id| self.sims[id].rank).collect();
            let part = taking_part(&ranks, PLANNED_MAX);
            let mut seen = Seen::default();
            // Leaving the 64: the picture goes, one change of what it draws.
            for (k, &id) in scene_order.iter().enumerate() {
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
            let taking: Vec<usize> = scene_order.iter().enumerate().filter(|(k, _)| part[*k]).map(|(_, &id)| id).collect();
            let stale: Vec<bool> = taking
                .iter()
                .map(|&id| {
                    let s = &self.sims[id];
                    s.pic == 0 || !s.reusable() || s.at != s.pos || s.record.as_ref() != Some(&self.record_of(id, &taking))
                })
                .collect();
            let ins: Vec<In<usize>> = taking
                .iter()
                .enumerate()
                .map(|(t, &id)| {
                    let s = &self.sims[id];
                    if s.covered {
                        return In { key: id, rank: s.rank, seen: false, last: s.last, drew: s.drew, ..Default::default() };
                    }
                    In {
                        key: id,
                        rank: s.rank,
                        seen: true,
                        area: s.area(),
                        bytes: s.bytes(),
                        fit: ((s.size * 1000.0) as i32, 1, 1),
                        stale: stale[t],
                        pic: s.pic,
                        reusable: s.reusable(),
                        moved: s.at != s.pos,
                        last: s.last,
                        drew: s.drew,
                        look: 7 + s.pos as u64,
                        behind: (t + 1..taking.len()).filter(|&b| self.overlap[id][taking[b]]).collect(),
                        ..Default::default()
                    }
                })
                .collect();
            // Idle: pictures of materials not in the frame, or not seen.
            let idle: Vec<(usize, usize)> =
                (0..self.sims.len()).filter(|&id| self.sims[id].pic > 0 && (!self.sims[id].present || (taking.contains(&id) && self.sims[id].covered))).map(|id| (id, self.sims[id].pic)).collect();
            // The cache keeps an entry a while after its material left the frame: all of them here.
            let known: Vec<usize> = (0..self.sims.len()).collect();
            let scene = Scene { frame: f, budget: BUDGET, kept_max: self.kept_max, masked: false, move_no: 0, freeze: None, again: false, ms: f * 16, mats: &ins, idle: &idle, known: &known };
            let (state, acts) = step(std::mem::take(&mut self.state), &scene);
            self.state = state;
            seen.spent = acts.spent;
            seen.blurs = acts.blurs;
            // Before the first blur: what goes is freed.
            for k in &acts.evicted {
                self.sims[*k].pic = 0;
                self.sims[*k].record = None;
            }
            for (t, &id) in taking.iter().enumerate() {
                if acts.drop[t] || acts.drop_first[t] {
                    let s = &mut self.sims[id];
                    s.pic = 0;
                    s.record = None;
                }
            }
            let mut live = self.live();
            seen.peak = live;
            let mut failed = false;
            // Back to front.
            for t in (0..taking.len()).rev() {
                let id = taking[t];
                seen.decisions.push((id, acts.decisions[t]));
                if acts.kept_out[t] {
                    seen.kept_out.push(id);
                }
                let mut bump = acts.bump[t];
                let mut drew = acts.drew[t];
                match acts.decisions[t] {
                    Decision::Blur => {
                        if !stale[t] {
                            seen.blurred_not_stale.push(id);
                        }
                        let record = self.record_of(id, &taking);
                        let s = &mut self.sims[id];
                        s.tries += 1;
                        // The new picture beside the old.
                        live += s.bytes();
                        seen.peak = seen.peak.max(live);
                        let behind_failed = s.behind_fails > 0;
                        if behind_failed {
                            s.behind_fails -= 1;
                        }
                        seen.outcomes.push(if behind_failed { None } else { Some(s.tries > s.fail_first) });
                        if behind_failed {
                            // Not counted: not blurred this frame, wanted again in the next.
                            live -= s.bytes();
                            s.last = None;
                            failed = true;
                            if s.reusable() {
                                bump = drew != s.drew;
                            } else {
                                drew = 0;
                                bump = s.drew != 0;
                            }
                        } else if s.tries <= s.fail_first {
                            live -= s.bytes();
                            s.last = Some(false);
                            failed = true;
                            // What it drew before, if it still has it (moved with it).
                            if s.reusable() {
                                bump = drew != s.drew;
                            } else {
                                drew = 0;
                                bump = s.drew != 0;
                            }
                        } else {
                            live -= s.pic;
                            s.last = Some(true);
                            s.pic = s.bytes();
                            s.pic_size = s.size;
                            s.at = s.pos;
                            s.record = Some(record);
                        }
                    }
                    d => {
                        self.sims[id].last = None;
                        // A deferred picture is drawn at the new place; where it was made is
                        // kept (`at`), so that it stays owed (reader two's C1).
                        if d == Decision::Keep && !stale[t] {
                            let record = self.record_of(id, &taking);
                            self.sims[id].record = Some(record);
                        }
                    }
                }
                if bump {
                    let s = &mut self.sims[id];
                    s.version += 1;
                    seen.bumps.push(id);
                    if acts.decisions[t] != Decision::Blur && drew == s.drew {
                        seen.bumped_unchanged.push(id);
                    }
                }
                self.sims[id].drew = drew;
            }
            for (&id, m) in &self.state.mats {
                if let Some(o) = m.owed
                    && f - o > PLANNED_MAX as u64 / 2
                {
                    seen.owed_too_long.push((id, f - o));
                }
            }
            // Room in the taking-part order: none drawn without for it while one later holds
            // a picture it draws.
            let mut prio: Vec<usize> = (0..taking.len()).collect();
            prio.sort_by_key(|&t| (self.sims[taking[t]].rank.min(2), t));
            for (p, &t) in prio.iter().enumerate() {
                if acts.decisions[t] == Decision::Without
                    && let Some(&l) = prio[p + 1..].iter().find(|&&l| !matches!(acts.decisions[l], Decision::Hidden | Decision::GivenUp) && self.sims[taking[l]].pic > 0)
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

    /// The caps (the bytes at their peak as carried out), a frame's bumps, the owed bound, and
    /// room in the taking-part order.
    fn check(s: &Seen, kept_max: usize) {
        assert!(s.spent <= BUDGET, "area {} over {}", s.spent, BUDGET);
        assert!(s.blurs <= BLURS_MAX);
        assert!(s.peak <= kept_max, "bytes live at their peak {} over {}", s.peak, kept_max);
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
            let scene = Scene { frame: 10, budget: BUDGET, kept_max: KEPT, masked: false, move_no: 0, freeze: None, again: false, ms: 0, mats: &mats, idle: &[], known: &[] };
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
        let scene = Scene { frame: 5, budget: BUDGET, kept_max: KEPT, masked: true, move_no: 4, freeze: None, again: false, ms: 0, mats: &mats, idle: &[], known: &[] };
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
    /// every frame, some whose pictures fail, with focus changes, raises, moves, resizes,
    /// materials covered and uncovered, leaving the frame and coming back (their pictures idle
    /// meanwhile) between frames; then left alone. Every frame: the area within its cap, the
    /// bytes live within theirs at their peak as carried out, no damage with nothing drawn
    /// differently, no material blurred with nothing changed for it, none owed past the bound,
    /// none drawn without for room while a later one holds a picture. Left alone, frames end
    /// within the bound.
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
                    for s in w.sims.iter_mut().filter(|s| s.rank == 1) {
                        s.rank = 2;
                    }
                    let k = rng.below(n as u64) as usize;
                    if w.sims[k].rank != 0 {
                        w.sims[k].rank = 1;
                    }
                }
                for _ in 0..rng.below(4) {
                    let k = rng.below(n as u64) as usize;
                    let s = &mut w.sims[k];
                    match rng.below(5) {
                        0 => s.pos += 1 + rng.below(3) as i64,
                        1 => s.size = [0.0001, 0.01, 0.1, 0.4, 0.8, 1.0][rng.below(6) as usize],
                        2 => s.covered = !s.covered,
                        3 => s.present = !s.present,
                        _ => s.rank = if s.rank == 0 { 2 } else { 0 },
                    }
                }
                let s = w.frame();
                check(&s, w.kept_max);
                assert!(s.blurred_not_stale.is_empty(), "blurred with nothing changed: {:?}", s.blurred_not_stale);
            }
            // Left alone.
            for s in w.sims.iter_mut() {
                s.changing = false;
            }
            // Room kept out for a second at most once the order stays (`ROOM_KEEP_MS`): within
            // the bound below.
            let depth = PLANNED_MAX as u64;
            w.settle((33 * FAILS_MAX as u64 + 1) * (depth + 1));
        }
    }

    /// A scene of `In`s, one frame, from a given state.
    fn one(state: State<usize>, mats: &[In<usize>], idle: &[(usize, usize)], kept_max: usize, ms: u64) -> (State<usize>, Actions<usize>) {
        let scene = Scene { frame: 10, budget: BUDGET, kept_max, masked: false, move_no: 0, freeze: None, again: false, ms, mats, idle, known: &[] };
        step(state, &scene)
    }

    fn seen(key: usize, size: f64) -> In<usize> {
        let b = (size * OUT_BYTES as f64) as usize;
        In { key, rank: 2, seen: true, area: (size * OUT as f64) as i64, bytes: b, fit: ((size * 1000.0) as i32, 1, 1), look: 5, ..Default::default() }
    }

    /// Reader two's C2: a material only idle (not in the frame) keeps no claim, as one hidden
    /// keeps none; back in the frame, it claims anew.
    #[test]
    fn an_idle_material_keeps_no_claim() {
        let mut state = State::default();
        state.mats.insert(0, Mat { owed: Some(1), ..Default::default() });
        state.mats.insert(1, Mat { owed: Some(1), ..Default::default() });
        let (state, _) = one(state, &[In { stale: true, ..seen(1, 0.1) }], &[(0, 100)], KEPT, 0);
        assert!(state.mats[&0].owed.is_none(), "idle: no claim");
        assert!(state.mats.contains_key(&0), "its state is kept while its picture is");
        // A hidden one neither.
        let mut state = State::default();
        state.mats.insert(2, Mat { owed: Some(1), ..Default::default() });
        let (state, a) = one(state, &[In { key: 2, seen: false, ..Default::default() }], &[], KEPT, 0);
        assert_eq!(a.decisions, vec![Decision::Hidden]);
        assert!(state.mats[&2].owed.is_none());
    }

    /// Reader two's E1: a material resized (its old picture not reusable) next to others that
    /// fill the bound: the old one goes before the new one is made.
    #[test]
    fn a_picture_that_cannot_be_reused_goes_first() {
        let mut w = World::new((0..3).map(|_| Sim::new(0.85)).collect(), vec![vec![false; 3]; 3]);
        w.kept_max = (2.67 * OUT_BYTES as f64) as usize;
        w.settle(6);
        w.sims[0].size = 0.86;
        let s = w.frame();
        check(&s, w.kept_max);
        assert!(s.decisions.contains(&(0, Decision::Blur)), "{:?}", s.decisions);
        // With one alone and a bound of 1.5 pictures.
        let mut w = World::new(vec![Sim::new(1.0)], vec![vec![false]]);
        w.kept_max = (1.5 * OUT_BYTES as f64) as usize;
        w.settle(4);
        w.sims[0].size = 0.99;
        let s = w.frame();
        check(&s, w.kept_max);
    }

    /// Reader two's E2: a shell's material behind three others that fill the bound: the one
    /// furthest back of theirs is drawn without, and its picture is freed before the shell's
    /// blur is made.
    #[test]
    fn what_goes_is_freed_before_the_first_blur() {
        let mut w = World::new((0..3).map(|_| Sim::new(0.85)).collect(), vec![vec![false; 4]; 4]);
        w.kept_max = (2.67 * OUT_BYTES as f64) as usize;
        w.settle(6);
        let mut shell = Sim::new(0.85);
        shell.rank = 0;
        w.sims.push(shell);
        w.overlap.iter_mut().for_each(|r| r.resize(4, false));
        w.order.push(3);
        let s = w.frame();
        check(&s, w.kept_max);
        assert!(s.decisions.contains(&(3, Decision::Blur)) && s.decisions.contains(&(2, Decision::Without)), "{:?}", s.decisions);
    }

    /// The bytes live at their most in a frame, carried out as blur.rs does: the idle evicted
    /// and the pictures that go freed first, then each blur back to front, the new picture
    /// beside the old; a blur that succeeds frees its old one.
    fn replay(mats: &[In<usize>], idle: &[(usize, usize)], a: &Actions<usize>) -> usize {
        let mut pics: Vec<usize> = mats.iter().map(|m| m.pic).collect();
        let idle_live: usize = idle.iter().filter(|(k, _)| !a.evicted.contains(k)).map(|(_, b)| b).sum();
        for (i, p) in pics.iter_mut().enumerate() {
            if a.drop[i] || a.drop_first[i] {
                *p = 0;
            }
        }
        let mut live = pics.iter().sum::<usize>() + idle_live;
        let mut peak = live;
        for i in (0..mats.len()).rev() {
            if a.decisions[i] == Decision::Blur {
                live += mats[i].bytes;
                peak = peak.max(live);
                live -= pics[i];
            }
        }
        peak
    }

    /// Reader two's E3: memory is counted in the order the blurs are made (back to front),
    /// whatever the order of claims. F in front is owed and holds a whole output, K behind
    /// keeps 0.67, B between them is new; the bound is 2.7 outputs. F claims first, but B's blur
    /// is made first, so F's old picture goes before F's blur.
    #[test]
    fn memory_in_the_order_blurs_are_made() {
        let kept = (2.7 * OUT_BYTES as f64) as usize;
        let mut state = State::default();
        state.mats.insert(0, Mat { owed: Some(1), ..Default::default() });
        let f = In { stale: true, pic: OUT_BYTES, reusable: true, ..seen(0, 1.0) };
        let b = In { stale: true, ..seen(1, 1.0) };
        let k = In { pic: (0.67 * OUT_BYTES as f64) as usize, reusable: true, ..seen(2, 0.67) };
        let mats = [f, b, k];
        let (_, a) = one(state, &mats, &[], kept, 0);
        assert_eq!(a.decisions, vec![Decision::Blur, Decision::Blur, Decision::Keep]);
        assert!(a.drop_first[0], "F's old picture goes first");
        let peak = replay(&mats, &[], &a);
        assert!(peak <= kept && a.held == peak, "peak {peak}, reported {}, bound {kept}", a.held);
    }

    /// Reader two's F3: a material given up and then covered for a frame stays given up; a
    /// change of its fit tries it again.
    #[test]
    fn hidden_keeps_a_give_up_and_a_new_fit_ends_it() {
        let mut state = State::default();
        state.mats.insert(0, Mat { fails: FAILS_MAX, given_up: Some((100, 1, 1)), ..Default::default() });
        let m = In { fit: (100, 1, 1), stale: true, ..seen(0, 0.1) };
        let (state, a) = one(state, &[In { key: 0, seen: false, ..Default::default() }], &[], KEPT, 0);
        assert_eq!(a.decisions, vec![Decision::Hidden]);
        let (state, a) = one(state, std::slice::from_ref(&m), &[], KEPT, 0);
        assert_eq!(a.decisions, vec![Decision::GivenUp], "still given up after being hidden");
        let (state, a) = one(state, &[In { fit: (120, 1, 1), ..m.clone() }], &[], KEPT, 0);
        assert_eq!(a.decisions, vec![Decision::Blur], "a new fit: tried again");
        assert!(state.mats[&0].given_up.is_none() && state.mats[&0].fails == 0);
    }

    /// The coordinator's reading of 372f101b9: a material given up, out of the frame for one
    /// frame while its entry is kept, and back at the same fit, is still given up: no blur
    /// tried, no fresh tries.
    #[test]
    fn a_give_up_outlives_a_frame_out_of_the_scene() {
        let mut state = State::default();
        state.mats.insert(0, Mat { fails: FAILS_MAX, given_up: Some((100, 1, 1)), ..Default::default() });
        let out = Scene { frame: 10, budget: BUDGET, kept_max: KEPT, masked: false, move_no: 0, freeze: None, again: false, ms: 0, mats: &[], idle: &[], known: &[0] };
        let (state, _) = step(state, &out);
        assert!(state.mats.get(&0).is_some_and(|m| m.given_up.is_some()), "kept while its entry is");
        let m = In { fit: (100, 1, 1), stale: true, ..seen(0, 0.1) };
        let (state, a) = one(state, std::slice::from_ref(&m), &[], KEPT, 16);
        assert_eq!((a.decisions[0], a.blurs, a.given_up), (Decision::GivenUp, 0, 0));
        // Its entry gone too (past `KEEP`): its state goes, and it is tried afresh.
        let (state, _) = one(state, &[], &[], KEPT, 32);
        assert!(!state.mats.contains_key(&0));
    }

    /// The coordinator's ruling on 4cc861c23: what is behind not drawn (another client's buffer)
    /// for 100 frames in a row turns nothing off and gives nothing up; it is tried at most once a
    /// frame, inside the frame's bounds, and blurred once it can be drawn.
    #[test]
    fn what_is_behind_not_drawn_turns_nothing_off() {
        let mut w = World::new(vec![Sim::new(0.5), Sim::new(0.5)], vec![vec![false; 2]; 2]);
        w.settle(4);
        w.sims[0].behind_fails = 100;
        w.sims[0].pos = 10;
        let mut h = Health::default();
        let t0 = Instant::now();
        for f in 0..100 {
            let s = w.frame();
            check(&s, w.kept_max);
            let mine: Vec<Decision> = s.decisions.iter().filter(|(id, _)| *id == 0).map(|(_, d)| *d).collect();
            assert_eq!(mine, vec![Decision::Blur], "frame {f}: one try a frame, never given up");
            assert!(s.asked, "frame {f}: the next frame is asked");
            for o in s.outcomes.iter().flatten() {
                h.blur(*o);
            }
            assert_eq!(h.end_frame(t0), Told::Same);
            assert!(!h.off() && h.told_on());
        }
        assert_eq!(w.sims[0].behind_fails, 0);
        w.settle(4);
        assert_eq!(w.sims[0].at, 10, "blurred where it is once it can be drawn");
        assert!(w.state.mats[&0].given_up.is_none() && w.state.mats[&0].fails == 0);
    }

    /// A change of what a material draws (its look) is one bump, then none.
    #[test]
    fn a_changed_look_is_one_bump() {
        let m = In { pic: 10, reusable: true, drew: drawing(5, true), ..seen(0, 0.1) };
        let (state, a) = one(State::default(), std::slice::from_ref(&m), &[], KEPT, 0);
        assert_eq!((a.decisions[0], a.bump[0]), (Decision::Keep, false));
        let moved = In { look: 6, ..m.clone() };
        let (state, a) = one(state, std::slice::from_ref(&moved), &[], KEPT, 0);
        assert_eq!((a.decisions[0], a.bump[0]), (Decision::Keep, true));
        let again = In { drew: a.drew[0], ..moved };
        let (_, a) = one(state, std::slice::from_ref(&again), &[], KEPT, 0);
        assert!(!a.bump[0]);
    }

    /// Rank 0 before rank 1, for taking part and for room: with 64 of the focused window's in
    /// front, the shell's behind them all still take part; with room for one picture, the
    /// shell's behind the focused window's has it.
    #[test]
    fn rank_zero_before_rank_one() {
        let mut ranks = vec![1u8; 66];
        ranks[64] = 0;
        ranks[65] = 0;
        let t = taking_part(&ranks, PLANNED_MAX);
        assert!(t[64] && t[65] && t[..62].iter().all(|x| *x) && !t[62] && !t[63]);
        let focused = In { rank: 1, stale: true, ..seen(0, 0.8) };
        let shell = In { rank: 0, stale: true, ..seen(1, 0.8) };
        let (_, a) = one(State::default(), &[focused, shell], &[], (1.0 * OUT_BYTES as f64) as usize, 0);
        assert_eq!(a.decisions, vec![Decision::Without, Decision::Blur]);
    }

    /// Reader two's G1: one drawn without for room stays so while the order is the same, for
    /// `ROOM_KEEP_MS`, whatever room another's resizing frees; a change of order, or the time,
    /// gives it room again.
    #[test]
    fn drawn_without_for_room_stays_while_the_order_does() {
        let kept = (2.67 * OUT_BYTES as f64) as usize;
        let mk = |m_size: f64| vec![seen(0, 0.8), seen(1, 0.8), seen(2, m_size), In { stale: true, ..seen(3, 0.5) }];
        let (state, a) = one(State::default(), &mk(0.8), &[], kept, 0);
        assert_eq!(a.decisions[3], Decision::Without);
        let (state, a) = one(state, &mk(0.2), &[], kept, 16);
        assert_eq!(a.decisions[3], Decision::Without, "still without: the same order");
        assert!(a.kept_out[3] && !a.bump[3]);
        let (state, a) = one(state, &mk(0.2), &[], kept, 16 + ROOM_KEEP_MS);
        assert_eq!(a.decisions[3], Decision::Blur, "room again after the time");
        let (state, a) = one(state, &mk(0.8), &[], kept, 16 + ROOM_KEEP_MS + 16);
        assert_eq!(a.decisions[3], Decision::Without);
        let mut other = mk(0.2);
        other.swap(0, 1);
        let (_, a) = one(state, &other, &[], kept, 16 + ROOM_KEEP_MS + 32);
        assert_eq!(a.decisions[3], Decision::Blur, "room again: the order changed");
    }

    /// Reader two's C1, as the prepass must keep it: a window moved while its blur is put off
    /// stays owed (its picture was made elsewhere) and is blurred at its new place.
    #[test]
    fn moved_while_put_off_is_blurred_where_it_is() {
        let mut w = World::new(vec![Sim::new(0.01), Sim::new(1.0), Sim::new(1.0)], vec![vec![false; 3]; 3]);
        w.settle(4);
        w.sims[1].changing = true;
        w.sims[2].changing = true;
        w.sims[0].pos = 50;
        let s = w.frame();
        assert!(s.decisions.contains(&(0, Decision::Defer)), "{:?}", s.decisions);
        w.sims[1].changing = false;
        w.sims[2].changing = false;
        w.settle(40);
        assert_eq!(w.sims[0].at, 50, "blurred where it is");
    }

    /// The blur's health (reader two's F1, F2): one window alone whose blur fails turns it off
    /// after `FAILS_MAX`; failures with a success between do not.
    #[test]
    fn one_window_failing_alone_turns_it_off() {
        let t0 = Instant::now();
        let mut h = Health::default();
        for k in 0..FAILS_MAX {
            h.blur(false);
            let told = h.end_frame(t0);
            assert_eq!(told == Told::Same, k + 1 < FAILS_MAX, "frame {k}: {told:?}");
        }
        assert!(h.off() && !h.told_on());
        let mut h = Health::default();
        for _ in 0..20 {
            h.blur(false);
            h.blur(false);
            h.blur(true);
            assert_eq!(h.end_frame(t0), Told::Same);
        }
        assert!(!h.off() && h.told_on());
    }

    /// The coordinator's reading of 372f101b9: on, then off at once, is each told once a wait:
    /// off, the wait, a try drawn, a clean frame tells on; three failures tell off with the
    /// wait doubled, and no on comes before that doubled wait has passed.
    #[test]
    fn on_then_off_at_once_and_no_on_before_the_doubled_wait() {
        let s = Duration::from_secs;
        let t0 = Instant::now();
        let mut h = Health::default();
        for _ in 0..FAILS_MAX {
            h.blur(false);
        }
        assert_eq!(h.end_frame(t0), Told::Off(FAILS_MAX, s(10)));
        let t1 = t0 + s(10);
        assert!(h.due(t1));
        h.tried(t1, Some(true));
        h.blur(true);
        assert_eq!(h.end_frame(t1), Told::On);
        for _ in 0..FAILS_MAX {
            h.blur(false);
        }
        assert_eq!(h.end_frame(t1), Told::Off(FAILS_MAX, s(20)));
        // Nothing is tried, so nothing told, before the doubled wait.
        for k in 0..20 {
            let now = t1 + s(k);
            assert!(!h.due(now), "{k} s");
            assert_eq!(h.end_frame(now), Told::Same);
            assert!(h.off() && !h.told_on());
        }
        assert!(h.due(t1 + s(20)));
    }

    /// Tried again after 10 s, doubling to 5 minutes; a success turns the blur on, but the
    /// clients are told only after a whole frame with no failure; off again before the wait
    /// served has passed, the wait doubles; healthy that long, it is the first again.
    #[test]
    fn the_blur_is_tried_again_and_told_once_a_wait() {
        let s = Duration::from_secs;
        let t0 = Instant::now();
        let mut h = Health::default();
        for _ in 0..FAILS_MAX {
            h.blur(false);
        }
        assert_eq!(h.end_frame(t0), Told::Off(FAILS_MAX, s(10)));
        assert!(!h.due(t0 + s(9)) && h.due(t0 + s(10)));
        let mut now = t0 + s(10);
        let mut waits = Vec::new();
        for _ in 0..7 {
            h.tried(now, Some(false));
            let w = h.retry_in(now).unwrap();
            waits.push(w.as_secs());
            now += w;
        }
        assert_eq!(waits, [20, 40, 80, 160, 300, 300, 300]);
        // Nothing to try: the same wait again.
        h.tried(now, None);
        assert_eq!(h.retry_in(now), Some(s(300)));
        now += s(300);
        h.tried(now, Some(true));
        assert!(!h.off() && !h.told_on(), "drawn, not yet told");
        // A frame with a failure: not told yet.
        h.blur(false);
        h.blur(true);
        assert_eq!(h.end_frame(now), Told::Same);
        h.blur(true);
        assert_eq!(h.end_frame(now), Told::On);
        // Off again before the wait served (300 s): doubled from it, at its most.
        now += s(60);
        for _ in 0..FAILS_MAX {
            h.blur(false);
        }
        assert_eq!(h.end_frame(now), Told::Off(FAILS_MAX, s(300)));
        // Back, and healthy for the wait served: the first wait again.
        now += s(300);
        h.tried(now, Some(true));
        h.blur(true);
        assert_eq!(h.end_frame(now), Told::On);
        now += s(300);
        assert_eq!(h.end_frame(now), Told::Same);
        for _ in 0..FAILS_MAX {
            h.blur(false);
        }
        assert_eq!(h.end_frame(now), Told::Off(FAILS_MAX, s(10)));
        // The check's shorter first wait.
        let mut q = Health { first: Duration::from_millis(300), ..Default::default() };
        for _ in 0..FAILS_MAX {
            q.blur(false);
        }
        assert_eq!(q.end_frame(t0), Told::Off(FAILS_MAX, Duration::from_millis(300)));
        q.tried(t0, Some(false));
        assert_eq!(q.retry_in(t0), Some(Duration::from_millis(600)));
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
