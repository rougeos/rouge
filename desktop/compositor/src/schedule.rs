//! Which materials are planned and blurred in a frame (T530; docs/proposals/blur-behind.md,
//! section 8). Two pure functions: `select` (which materials are planned at all) and `decide`
//! (which of the planned are blurred, which keep their picture, which are owed, which go
//! without, which pictures not drawn go, and whether another frame is wanted). blur.rs plans
//! every selected material first, then asks `decide`, then draws, back to front; nothing here
//! touches a renderer, a surface or a clock, so that every arrangement is a unit case below.
//!
//! The bounds, for one output's pass (the compositor keeps one cache per output's pass):
//! - **Planned**: at most `PLANNED_MAX` materials a frame, chosen in turns across clients,
//!   the longest unplanned first. With N materials on the output, each is planned within
//!   ceil(N / `PLANNED_MAX`) frames, whatever any client does.
//! - **Blurred**: at most `BLURS_MAX` blurs made a frame, and at most `Caps::budget` of area
//!   read. Past either, a material is owed.
//! - **Turns**: the materials that want a blur queue per client, the owed first, the longest
//!   owed first, then front to back. Each round gives each client one turn, in the order of
//!   their queues' heads. While another client still has a turn to take, a client takes at
//!   most half the budget. A client stopped at the half stays stopped for the frame, even when
//!   the other queues then empty: area can be left unspent, and what it wanted is owed and goes
//!   first in the next frame. Safe, not work-conserving; reopening stopped clients would need a
//!   second pass with its own end, more than the rule is worth.
//! - **The oldest always goes**: one region is at most one output (cut to it), and the budget
//!   is two, so the head with the oldest claim fits in a frame's first turn. So each frame
//!   resolves the longest owed material, and a material owed is resolved (blurred, or drawn
//!   without for memory) within as many frames as materials were planned when it became
//!   owed: at most `PLANNED_MAX`. A later material, of any client, never goes ahead of it.
//! - **Memory**: the pictures held after the frame are at most `Caps::kept_max`. A picture
//!   not drawn this frame (idle) is evicted only for a blur that is then made. A material
//!   with no room for its picture is drawn without it and is not owed: it asks for no frame.
//! - **Another frame** is wanted when a material is owed, when a picture that changed in this
//!   frame is behind a material that did not blur after it (that one sees the change in the
//!   next frame), or (`select`) when a material not planned has no picture.

use std::collections::{BTreeMap, VecDeque};

/// The most materials planned in a frame (their seen part, their backdrop, whether it
/// changed: work for every element behind each).
pub const PLANNED_MAX: usize = 64;
/// The most blurs made in a frame.
pub const BLURS_MAX: usize = 32;

/// A material of the frame, as `select` sees it, front to back.
#[derive(Clone, Copy, Debug)]
pub struct Candidate {
    /// Its client (a number for this frame; only compared).
    pub client: u32,
    /// The frame it was last planned in; None: never.
    pub planned: Option<u64>,
}

/// Which materials are planned this frame: at most `max`, a turn for each client in a round,
/// the clients in the order of their longest unplanned material (never planned first), and
/// each client's own longest unplanned first, front to back between equals.
pub fn select(cands: &[Candidate], max: usize) -> Vec<bool> {
    let key = |i: usize| (cands[i].planned.map_or(0, |f| f + 1), i);
    let mut queues: BTreeMap<u32, Vec<usize>> = BTreeMap::new();
    for (i, c) in cands.iter().enumerate() {
        queues.entry(c.client).or_default().push(i);
    }
    let mut queues: Vec<VecDeque<usize>> = queues
        .into_values()
        .map(|mut q| {
            q.sort_by_key(|&i| key(i));
            q.into()
        })
        .collect();
    let mut out = vec![false; cands.len()];
    let mut taken = 0;
    while taken < max {
        let mut heads: Vec<(u64, usize, usize)> = queues.iter().enumerate().filter_map(|(q, v)| v.front().map(|&i| (key(i).0, i, q))).collect();
        if heads.is_empty() {
            break;
        }
        heads.sort_unstable();
        for (_, i, q) in heads {
            if taken == max {
                break;
            }
            queues[q].pop_front();
            out[i] = true;
            taken += 1;
        }
    }
    out
}

/// A planned material that is seen, as `decide` sees it. Front to back: `behind` names
/// later items.
#[derive(Clone, Debug, Default)]
pub struct Item {
    /// Its client (a number for this frame; only compared).
    pub client: u32,
    /// The area its blur reads (its seen box and the blur's reach, cut to the output): at
    /// most the output's.
    pub area: i64,
    /// The bytes of the picture its blur makes.
    pub bytes: usize,
    /// Its picture does not show what is behind it now (or it has none).
    pub stale: bool,
    /// Owed since this frame (a blur it should have had and did not).
    pub owed: Option<u64>,
    /// The bytes of the picture it has now; 0: none.
    pub pic: usize,
    /// Its picture may be drawn this frame as it is, moved with it (when not blurred).
    pub reusable: bool,
    /// Its picture is kept on purpose while the compositor moves its window (pixman's move
    /// rule): not blurred, not owed.
    pub frozen: bool,
    /// The items behind it within the region its blur reads.
    pub behind: Vec<usize>,
}

/// A kept picture of a material not drawn this frame.
#[derive(Clone, Copy, Debug)]
pub struct Idle {
    pub bytes: usize,
    /// The frame it was last drawn in.
    pub used: u64,
}

/// The frame's caps.
#[derive(Clone, Copy, Debug)]
pub struct Caps {
    /// The frame's number.
    pub frame: u64,
    /// The most area read by its blurs.
    pub budget: i64,
    /// The most bytes the pictures may hold after it.
    pub kept_max: usize,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Decision {
    /// Its picture as it is: nothing behind it changed, or it is frozen.
    Keep,
    /// Blurred now.
    Blur,
    /// Owed: its picture kept (moved with it) when reusable, else none this frame.
    Defer,
    /// Drawn without its blur, for the pictures' bound; not owed.
    Without,
}

#[derive(Debug, Default)]
pub struct Outcome {
    pub decisions: Vec<Decision>,
    /// The idle pictures that go (index in `idle`), each with the item it made room for; None:
    /// the bound was passed already on entry (it shrank).
    pub evicted: Vec<(usize, Option<usize>)>,
    /// Another frame is wanted.
    pub again: bool,
    /// The area read, the blurs made.
    pub spent: i64,
    pub blurs: usize,
    /// The bytes the pictures hold after the frame, idle ones included.
    pub held: usize,
    /// For each item, whether it has a picture after the frame (for `Defer`: whether its
    /// reusable picture stays; it may go when the bound was passed on entry).
    pub keeps: Vec<bool>,
}

/// The frame's decisions (the module's rules).
pub fn decide(items: &[Item], idle: &[Idle], caps: Caps) -> Outcome {
    let n = items.len();
    let wanting = |it: &Item| !it.frozen && (it.stale || it.owed.is_some());
    let mut d: Vec<Option<Decision>> = items.iter().map(|it| (!wanting(it)).then_some(Decision::Keep)).collect();
    // What each holds if nothing is blurred: a wanting material its reusable picture (it is
    // then owed with it), the others theirs.
    let mut held: Vec<usize> = items.iter().map(|it| if !wanting(it) || it.reusable { it.pic } else { 0 }).collect();
    let mut order: Vec<usize> = (0..idle.len()).collect();
    order.sort_by_key(|&k| (idle[k].used, k));
    let mut order = VecDeque::from(order);
    let mut idle_held: usize = idle.iter().map(|i| i.bytes).sum();
    let mut total: usize = held.iter().sum::<usize>() + idle_held;
    let mut out = Outcome::default();
    // Over the bound on entry: the idle go, then the owed ones' pictures, then pictures kept,
    // the back first.
    while total > caps.kept_max {
        let Some(k) = order.pop_front() else { break };
        total -= idle[k].bytes;
        idle_held -= idle[k].bytes;
        out.evicted.push((k, None));
    }
    for i in (0..n).rev() {
        if total <= caps.kept_max {
            break;
        }
        if held[i] > 0 && d[i].is_none() {
            total -= held[i];
            held[i] = 0;
        }
    }
    for i in (0..n).rev() {
        if total <= caps.kept_max {
            break;
        }
        if held[i] > 0 && d[i] == Some(Decision::Keep) {
            total -= held[i];
            held[i] = 0;
            d[i] = Some(Decision::Without);
        }
    }
    // The turns.
    let claim = |i: usize| (items[i].owed.unwrap_or(caps.frame), i);
    let mut queues: BTreeMap<u32, VecDeque<usize>> = BTreeMap::new();
    let mut wants: Vec<usize> = (0..n).filter(|&i| d[i].is_none()).collect();
    wants.sort_by_key(|&i| claim(i));
    for i in wants {
        queues.entry(items[i].client).or_default().push_back(i);
    }
    let mut spent_by: BTreeMap<u32, i64> = BTreeMap::new();
    let mut done: Vec<u32> = Vec::new();
    let half = caps.budget / 2;
    'rounds: loop {
        let mut heads: Vec<((u64, usize), u32)> =
            queues.iter().filter(|(c, q)| !done.contains(*c) && !q.is_empty()).map(|(c, q)| (claim(q[0]), *c)).collect();
        if heads.is_empty() {
            break;
        }
        heads.sort_unstable();
        for (_, c) in heads {
            if out.blurs >= BLURS_MAX {
                break 'rounds;
            }
            let Some(&i) = queues.get(&c).and_then(|q| q.front()) else { continue };
            let others = queues.iter().any(|(o, q)| *o != c && !done.contains(o) && !q.is_empty());
            let a = items[i].area;
            let mine = spent_by.get(&c).copied().unwrap_or(0);
            if out.spent + a > caps.budget || (others && mine + a > half) {
                done.push(c);
                continue;
            }
            if let Some(q) = queues.get_mut(&c) {
                q.pop_front();
            }
            let need = total - held[i] + items[i].bytes;
            if need > caps.kept_max.saturating_add(idle_held) {
                // No room even with every idle picture gone: none goes for it.
                total -= held[i];
                held[i] = 0;
                d[i] = Some(Decision::Without);
                continue;
            }
            while total - held[i] + items[i].bytes > caps.kept_max {
                let Some(k) = order.pop_front() else { break };
                total -= idle[k].bytes;
                idle_held -= idle[k].bytes;
                out.evicted.push((k, Some(i)));
            }
            total = total - held[i] + items[i].bytes;
            held[i] = items[i].bytes;
            d[i] = Some(Decision::Blur);
            out.spent += a;
            *spent_by.entry(c).or_default() += a;
            out.blurs += 1;
        }
    }
    let decisions: Vec<Decision> = d.into_iter().map(|x| x.unwrap_or(Decision::Defer)).collect();
    // A picture that changed this frame, seen by a material in front that did not blur
    // after it (drawing is back to front): that one is stale at the next frame.
    let changed = |b: usize| decisions[b] == Decision::Blur || (items[b].pic > 0 && held[b] == 0);
    out.again = decisions.contains(&Decision::Defer)
        || (0..n).any(|j| decisions[j] != Decision::Blur && items[j].behind.iter().any(|&b| b < n && changed(b)));
    out.held = total;
    out.keeps = held.iter().map(|h| *h > 0).collect();
    out.decisions = decisions;
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One output of 1000x1000 pixels: its area, and its bytes.
    const OUT: i64 = 1_000_000;
    const OUT_BYTES: usize = 4_000_000;

    fn caps(frame: u64) -> Caps {
        Caps { frame, budget: 2 * OUT, kept_max: 4 * OUT_BYTES }
    }

    fn item(client: u32, outputs: f64) -> Item {
        Item {
            client,
            area: (outputs * OUT as f64) as i64,
            bytes: (outputs * OUT_BYTES as f64) as usize,
            stale: true,
            ..Default::default()
        }
    }

    /// The caller's part, as blur.rs does it: what a decision leaves for the next frame in a
    /// scene where nothing else changes.
    fn step(items: &mut [Item], out: &Outcome, frame: u64) {
        let changed: Vec<bool> = (0..items.len()).map(|b| out.decisions[b] == Decision::Blur || (items[b].pic > 0 && !out.keeps[b])).collect();
        for (j, it) in items.iter_mut().enumerate() {
            let seen_change = out.decisions[j] != Decision::Blur && it.behind.iter().any(|&b| changed[b]);
            match out.decisions[j] {
                Decision::Keep => {}
                Decision::Blur => {
                    it.pic = it.bytes;
                    it.reusable = true;
                    it.owed = None;
                }
                Decision::Defer => {
                    it.owed.get_or_insert(frame);
                }
                Decision::Without => it.owed = None,
            }
            if !out.keeps[j] {
                it.pic = 0;
                it.reusable = false;
            }
            it.stale = it.pic == 0 || seen_change;
        }
    }

    /// The idle pictures left after a frame.
    fn left(idle: &[Idle], out: &Outcome) -> Vec<Idle> {
        idle.iter().enumerate().filter(|(k, _)| !out.evicted.iter().any(|(e, _)| e == k)).map(|(_, i)| *i).collect()
    }

    /// Frames until no other is wanted; panics past `limit`.
    fn settle(items: &mut [Item], idle: &[Idle], limit: u64) -> (u64, Vec<Outcome>) {
        let mut outs = Vec::new();
        let mut idle = idle.to_vec();
        for f in 1..=limit {
            let o = decide(items, &idle, caps(f));
            let again = o.again;
            idle = left(&idle, &o);
            step(items, &o, f);
            outs.push(o);
            if !again {
                return (f, outs);
            }
        }
        panic!("still asking for frames after {limit}");
    }

    /// Reader two's S1: 4 back pictures of 0.8 outputs, a middle one of 0.9 that cannot fit
    /// beside them, 15 thin strips in front whose regions together pass the budget. Before:
    /// the middle one evicted the strips every frame, which blurred again, for ever. Now the
    /// middle one goes without, nothing kept is evicted for it, and the scene settles.
    #[test]
    fn s1_twenty_static_surfaces_settle() {
        let mut items: Vec<Item> = Vec::new();
        for _ in 0..15 {
            let mut f = item(3, 0.01);
            f.area = (0.17 * OUT as f64) as i64;
            items.push(f);
        }
        items.push(item(2, 0.9));
        for _ in 0..4 {
            items.push(item(1, 0.8));
        }
        let (frames, outs) = settle(&mut items, &[], 8);
        assert!(frames <= 5, "settled in {frames}");
        let last = outs.last().unwrap();
        assert_eq!(last.blurs, 0);
        assert!(!last.again);
        assert!(outs.iter().all(|o| o.held <= caps(0).kept_max));
        // A quiet frame after: nothing blurred, nothing asked.
        let o = decide(&items, &[], caps(99));
        assert_eq!(o.blurs, 0);
        assert!(!o.again);
    }

    /// S1 (eviction before it is known to free enough): with idle pictures too small to make
    /// room, none is evicted.
    #[test]
    fn s1_no_eviction_that_does_not_admit() {
        let mut back = item(1, 1.0);
        back.stale = false;
        back.pic = 32 * OUT_BYTES / 10;
        let big = item(2, 1.0);
        let idle = [Idle { bytes: OUT_BYTES / 4, used: 1 }, Idle { bytes: OUT_BYTES / 4, used: 2 }];
        let o = decide(&[big, back], &idle, caps(5));
        assert_eq!(o.decisions[0], Decision::Without);
        assert!(o.evicted.is_empty());
        assert!(!o.again);
    }

    /// S1 (the reserve bypassed by the first material): the budget holds whatever the order,
    /// and the owed go first.
    #[test]
    fn s4_budget_holds_with_owed_behind() {
        let mut a = item(1, 1.0);
        a.owed = Some(1);
        let mut b = item(2, 1.0);
        b.owed = Some(2);
        let c = item(3, 1.0);
        let o = decide(&[c, a, b], &[], caps(5));
        assert!(o.spent <= 2 * OUT);
        assert_eq!(o.decisions, vec![Decision::Defer, Decision::Blur, Decision::Blur]);
    }

    /// Reader two's S2: 32 tiny materials of one client behind a victim of another. Before,
    /// the victim was past the count of materials seen, for good. Now it is served in the
    /// first frame (one turn per client), and the 32 within two.
    #[test]
    fn s2_thirty_two_tiny_behind_a_victim() {
        let mut items = vec![item(9, 0.5)];
        for _ in 0..32 {
            items.push(item(1, 0.000_001));
        }
        let o = decide(&items, &[], caps(1));
        assert_eq!(o.decisions[0], Decision::Blur);
        assert_eq!(o.blurs, BLURS_MAX);
        let (frames, _) = settle(&mut items, &[], 4);
        assert!(frames <= 3);
    }

    /// S2 (an owed material past the count keeps the budget): owed materials of one client
    /// take at most half while another waits, and the victim's owed blur is served first.
    #[test]
    fn s2_owed_do_not_hold_the_budget() {
        let mut items = Vec::new();
        for k in 0..2 {
            let mut big = item(1, 1.0);
            big.owed = Some(k);
            items.push(big);
        }
        let mut victim = item(2, 0.6);
        victim.owed = Some(5);
        items.push(victim);
        let o = decide(&items, &[], caps(6));
        assert_eq!(o.decisions, vec![Decision::Blur, Decision::Defer, Decision::Blur]);
    }

    /// Reader two's S3 and C4: a frozen picture (a move by the compositor's grab) is not
    /// blurred, not owed, takes no budget, and asks for no frame, also when it was owed.
    #[test]
    fn s3_c4_frozen_is_free_and_quiet() {
        let mut f = item(1, 1.0);
        f.frozen = true;
        f.owed = Some(1);
        f.pic = OUT_BYTES;
        f.reusable = true;
        let mut other = item(2, 1.0);
        other.owed = Some(3);
        let o = decide(&[f.clone(), other], &[], caps(4));
        assert_eq!(o.decisions, vec![Decision::Keep, Decision::Blur]);
        assert_eq!(o.spent, OUT);
        let o = decide(&[f], &[], caps(5));
        assert!(!o.again);
    }

    /// The coordinator's fairness rule: however many materials another client keeps changing,
    /// a client's owed material is served in its first turn.
    #[test]
    fn owed_served_whatever_another_client_does() {
        let mut items: Vec<Item> = (0..40).map(|_| item(1, 0.3)).collect();
        let mut victim = item(2, 1.0);
        victim.owed = Some(10);
        items.push(victim);
        for it in items.iter_mut().take(40) {
            it.owed = Some(1);
        }
        let o = decide(&items, &[], caps(11));
        assert_eq!(o.decisions[40], Decision::Blur);
        assert!(o.spent <= 2 * OUT);
    }

    /// The coordinator's case: 100 clients of one material each: every one is planned by the
    /// second frame.
    #[test]
    fn hundred_clients_all_planned_by_frame_two() {
        let mut cands: Vec<Candidate> = (0..100).map(|c| Candidate { client: c, planned: None }).collect();
        let mut ever = [false; 100];
        for f in 1..=2u64 {
            let s = select(&cands, PLANNED_MAX);
            assert_eq!(s.iter().filter(|x| **x).count(), PLANNED_MAX);
            for (i, x) in s.iter().enumerate() {
                if *x {
                    ever[i] = true;
                    cands[i].planned = Some(f);
                }
            }
        }
        assert!(ever.iter().all(|x| *x));
    }

    /// One client's many materials do not take another's planning.
    #[test]
    fn select_takes_turns() {
        let mut cands: Vec<Candidate> = (0..200).map(|_| Candidate { client: 1, planned: None }).collect();
        cands.push(Candidate { client: 2, planned: Some(7) });
        let s = select(&cands, PLANNED_MAX);
        assert!(s[200]);
        assert_eq!(s.iter().filter(|x| **x).count(), PLANNED_MAX);
    }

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
        fn unit(&mut self) -> f64 {
            (self.next() >> 11) as f64 / (1u64 << 53) as f64
        }
    }

    fn random_scene(rng: &mut Rng) -> (Vec<Item>, Vec<Idle>) {
        let n = 1 + rng.below(PLANNED_MAX as u64) as usize;
        let clients = 1 + rng.below(6) as u32;
        let mut items: Vec<Item> = (0..n)
            .map(|_| {
                let outputs = [0.000_01, 0.01, 0.1, 0.4, 0.8, 1.0][rng.below(6) as usize] * (0.5 + rng.unit() / 2.0);
                let mut it = item(rng.below(clients as u64) as u32, outputs);
                it.stale = rng.below(3) > 0;
                it.pic = if rng.below(2) == 0 { it.bytes } else { 0 };
                it.stale |= it.pic == 0;
                it.reusable = it.pic > 0 && rng.below(2) == 0;
                it.owed = (rng.below(4) == 0).then(|| rng.below(50));
                it
            })
            .collect();
        for (j, it) in items.iter_mut().enumerate() {
            for b in j + 1..n {
                if rng.below(8) == 0 {
                    it.behind.push(b);
                }
            }
        }
        let idle = (0..rng.below(5)).map(|_| Idle { bytes: (rng.unit() * OUT_BYTES as f64) as usize, used: rng.below(50) }).collect();
        (items, idle)
    }

    /// How deep materials stack over materials (0: none over another).
    fn depth(items: &[Item]) -> usize {
        let mut d = vec![0usize; items.len()];
        for j in (0..items.len()).rev() {
            d[j] = items[j].behind.iter().map(|&b| d[b] + 1).max().unwrap_or(0);
        }
        d.into_iter().max().unwrap_or(0)
    }

    /// The coordinator's invariants, over random frames: the area read is at most the budget;
    /// at most `BLURS_MAX` blurs; the pictures held at most the bound; nothing evicted unless
    /// the material it made room for is then blurred (or the bound was passed on entry); a
    /// scene where nothing changes asks no frame after `PLANNED_MAX` × (its depth + 1) frames;
    /// a material owed is resolved within `PLANNED_MAX` frames, whatever another client does.
    #[test]
    fn invariants_hold_over_random_frames() {
        let mut rng = Rng(0x5eed_1234_abcd_0001);
        for _case in 0..2000 {
            let (mut items, mut idle) = random_scene(&mut rng);
            let c = Caps { frame: 100, budget: 2 * OUT, kept_max: (rng.unit() * 5.0 * OUT_BYTES as f64) as usize };
            let entry: usize = items.iter().map(|it| it.pic).sum::<usize>() + idle.iter().map(|i| i.bytes).sum::<usize>();
            let o = decide(&items, &idle, c);
            assert!(o.spent <= c.budget);
            assert!(o.blurs <= BLURS_MAX);
            assert!(o.held <= c.kept_max, "held {} over {}", o.held, c.kept_max);
            for (_, why) in &o.evicted {
                match why {
                    Some(i) => assert_eq!(o.decisions[*i], Decision::Blur),
                    None => assert!(entry > c.kept_max),
                }
            }
            // Settling, with nothing else changing.
            let limit = PLANNED_MAX as u64 * (depth(&items) as u64 + 1);
            let mut settled = false;
            for f in 101..101 + limit {
                let o = decide(&items, &idle, Caps { frame: f, ..c });
                assert!(o.spent <= c.budget && o.blurs <= BLURS_MAX && o.held <= c.kept_max);
                let again = o.again;
                idle = left(&idle, &o);
                step(&mut items, &o, f);
                if !again {
                    settled = true;
                    break;
                }
            }
            assert!(settled, "not settled within {limit} frames");
        }
    }

    /// An owed material of client 0 against a client that changes everything behind its own
    /// materials every frame and adds new ones: resolved within `PLANNED_MAX` frames.
    #[test]
    fn owed_resolved_within_the_bound_against_any_client() {
        let mut rng = Rng(0x0dd_ba11_0002);
        for _case in 0..500 {
            let mut items: Vec<Item> = Vec::new();
            let n_other = rng.below(PLANNED_MAX as u64 - 1) as usize;
            for _ in 0..n_other {
                let mut it = item(1 + rng.below(4) as u32, 0.2 + rng.unit() * 0.8);
                it.owed = (rng.below(2) == 0).then(|| rng.below(10));
                items.push(it);
            }
            let mut victim = item(0, 0.2 + rng.unit() * 0.8);
            victim.owed = Some(5);
            items.insert(rng.below(items.len() as u64 + 1) as usize, victim);
            let v = items.iter().position(|it| it.client == 0).unwrap();
            let c = Caps { frame: 10, budget: 2 * OUT, kept_max: usize::MAX };
            let mut served = false;
            for f in 10..10 + PLANNED_MAX as u64 {
                let o = decide(&items, &[], Caps { frame: f, ..c });
                if o.decisions[v] == Decision::Blur || o.decisions[v] == Decision::Without {
                    served = true;
                    break;
                }
                // The others: owed ones that were served come back stale (newer), the rest stay owed.
                for (i, it) in items.iter_mut().enumerate() {
                    if i == v {
                        continue;
                    }
                    if o.decisions[i] == Decision::Defer {
                        it.owed.get_or_insert(f);
                    } else {
                        it.owed = None;
                    }
                    it.stale = true;
                    it.area = (rng.unit().max(0.01) * OUT as f64) as i64;
                }
            }
            assert!(served, "the victim was not served within {PLANNED_MAX} frames");
        }
    }
}
