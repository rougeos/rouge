use super::*;

/// A recorded trial: its readings, and the swap the machine had.
fn replay(text: &str, halved: bool) -> Option<(f64, Why)> {
    let total: u64 = text.lines().filter_map(|l| l.split("SwapTotal ").nth(1)).next().unwrap().trim().parse().unwrap();
    let mut price = Price::default();
    text.lines().filter(|l| !l.starts_with('#')).find_map(|l| {
        let f: Vec<f64> = l.split_whitespace().map(|w| w.parse().unwrap()).collect();
        let (avail, free, ratio, stall) = (f[1] as u64, f[2] as u64, f[3], f[4] / 100.0);
        // Not recorded either: zram holds what swap has taken.
        let orig = (total - free) * MIB;
        let r = Reading {
            available: avail * MIB,
            swap_total: total * MIB,
            swap_free: free * MIB,
            zram: Some((orig, (orig as f64 / ratio) as u64)),
            // Not recorded: judged by the average. The price of the moment is
            // taken below as if all that zram holds had just gone out.
            swapped: None,
            // Not recorded: the trials' loads were anonymous memory.
            anon: u64::MAX,
            full_us: None,
            disk: None,
        };
        judge(room(&r, price.take(Duration::from_secs_f64(f[0]), r.zram.map(|z| (z.0, 0)), r.zram), false), Some(stall), halved).map(|w| (f[0], w))
    })
}

#[test]
fn recorded_healthy_loads_are_left_alone() {
    for t in [include_str!("healthy-4g.txt"), include_str!("healthy-8g.txt"), include_str!("healthy-8g-stalled.txt")] {
        assert_eq!(replay(t, false), None, "{}", t.lines().next().unwrap());
    }
}

#[test]
fn recorded_runaways_are_caught_in_time() {
    // With the second by which the guard acted in the trial: none of these
    // had lost a program by then.
    for (t, by) in [
        (include_str!("runaway-4g.txt"), 23.0),
        (include_str!("runaway-8g.txt"), 56.0),
        (include_str!("four-4g.txt"), 13.0),
        (include_str!("thrash-4g.txt"), 17.0),
    ] {
        let (at, _) = replay(t, false).unwrap_or_else(|| panic!("never: {}", t.lines().next().unwrap()));
        assert!(at <= by && at > 5.0, "{at} s: {}", t.lines().next().unwrap());
    }
}

/// A machine of `gib` GiB as zram is set up on it (its size the memory's,
/// at most 16 GiB), with `available` MiB and `used` MiB of swap taken.
fn machine(gib: u64, available: u64, used: u64) -> Reading {
    let total = gib.min(16) * 1024 * MIB;
    let used = (used * MIB).min(total);
    Reading {
        available: available * MIB,
        swap_total: total,
        swap_free: total - used,
        zram: Some((used, (used as f64 / 2.5) as u64)),
        swapped: None,
        anon: u64::MAX,
        full_us: None,
        disk: None,
    }
}

#[test]
fn larger_machines_act_later_in_proportion() {
    for (gib, last_fine) in [(8, 5000), (16, 13000), (32, 13000)] {
        assert_eq!(judge(room(&machine(gib, 100, last_fine), 0.0, false), Some(0.0), false), None, "{gib} GiB");
    }
    // Swap but for the tenth oomd keeps: only what is available is left.
    assert_eq!(judge(room(&machine(8, 100, 7500), 0.0, false), Some(0.0), false), Some(Why::Room));
    assert_eq!(judge(room(&machine(16, 100, 14800), 0.0, false), Some(0.0), false), Some(Why::Room));
    assert_eq!(judge(room(&machine(32, 100, 14800), 0.0, false), Some(0.0), false), Some(Why::Room));
}

#[test]
fn room_without_swap_is_what_is_available() {
    let mut r = machine(8, 900, 0);
    (r.zram, r.swap_total, r.swap_free) = (None, 0, 0);
    assert_eq!(room(&r, 0.0, false), 900 * MIB);
}

/// rouge-disk-swap's max_pool_percent.
const POOL_PERCENT: u64 = 30;

/// `total` MiB of memory with our 8 GiB of swap on the disk and zswap's pool
/// at `POOL_PERCENT` of memory, `pool` MiB of it taken by 2.5 times as much.
fn on_disk(total: u64, available: u64, pool: u64) -> Reading {
    let disk = Disk {
        total: 8192 * MIB,
        free: (8192 - pool * 5 / 2) * MIB,
        stored: pool * 5 / 2 * MIB,
        pool: pool * MIB,
        limit: total * MIB / 100 * POOL_PERCENT,
    };
    Reading { available: available * MIB, swap_total: disk.total, swap_free: disk.free, disk: Some(disk), anon: u64::MAX, ..Reading::default() }
}

#[test]
fn zswaps_free_pool_counts_as_zrams_and_the_disk_a_little() {
    // An empty pool of 1200 MiB takes in twice as much while the ratio is not
    // known, which gives half of it back; the disk adds its 512.
    assert_eq!(room(&on_disk(4000, 300, 0), 0.0, false), (300 + 1200 + 512) * MIB);
    // Full: what is available and the disk's share.
    let full = on_disk(4000, 300, 1200);
    assert_eq!(room(&full, 0.0, false), 812 * MIB);
    assert_eq!(judge(room(&full, 0.0, false), Some(0.0), false), Some(Why::Room));
    // No more than there is to move.
    assert_eq!(room(&Reading { anon: 40 * MIB, ..on_disk(4000, 300, 0) }, 0.0, false), 320 * MIB);
    assert_eq!(room(&Reading { anon: 40 * MIB, ..full }, 0.0, false), 340 * MIB);
    // Of a disk nearly full nothing.
    let d = full.disk.unwrap();
    assert_eq!(room(&Reading { disk: Some(Disk { free: d.total / 10, ..d }), ..full }, 0.0, false), 300 * MIB);
    // A swap that is neither is no room.
    assert_eq!(room(&Reading { disk: None, ..full }, 0.0, false), 300 * MIB);
}

#[test]
fn after_go_on_the_disks_share_is_halved_with_the_limit() {
    let ms = Duration::from_millis;
    let none = on_disk(4000, 0, 1200);
    assert_eq!(room(&none, 0.0, true), 256 * MIB);
    let mut j = Judge::default();
    j.went_on(ms(25_000));
    let (room, stall) = j.look(ms(25_100), Some(&none)).unwrap();
    assert_eq!(j.why(ms(25_100), room, stall), Some(Why::Room));
}

#[test]
fn it_is_over_is_reached_on_a_small_computer_with_the_pool_full() {
    // 3885 MiB (a computer sold with 4 GiB), about PAUSE_ROOM held by the
    // system, the pool full and nothing else taken: what is available then.
    let total = 3885;
    let pool = total * POOL_PERCENT / 100;
    let available = total - PAUSE_ROOM / MIB - pool;
    let r = on_disk(total, available, pool);
    let r = Reading { disk: r.disk.map(|d| Disk { limit: d.pool, ..d }), ..r };
    assert!(room(&r, 0.0, false) >= GO_ROOM, "{} MiB", room(&r, 0.0, false) / MIB);
}

#[test]
fn zram_ratio_is_held_and_unknown_while_it_holds_little() {
    let mut r = machine(8, 0, 0);
    r.swap_total = 1000 * MIB;
    r.swap_free = 600 * MIB;
    let at = |orig: u64, used: u64| room(&Reading { zram: Some((orig * MIB, used * MIB)), ..r }, 0.0, false) / MIB;
    assert_eq!(at(63, 1), 250, "too little stored: 2");
    assert_eq!(at(400, 100), 333, "4 is held to 3");
    assert_eq!(at(100, 200), 0, "under 1 is held to 1");
    assert_eq!(at(400, 200), 250);
    r.swap_free = 50 * MIB;
    assert_eq!(room(&r, 0.0, false) / MIB, 0, "under the tenth oomd keeps");
}

#[test]
fn the_limits() {
    assert_eq!(judge(PAUSE_ROOM - 1, Some(0.0), false), Some(Why::Room));
    assert_eq!(judge(PAUSE_ROOM, Some(0.0), false), None);
    assert_eq!(judge(STALL_ROOM - 1, Some(0.26), false), Some(Why::Stall));
    assert_eq!(judge(STALL_ROOM - 1, Some(0.25), false), None);
    assert_eq!(judge(STALL_ROOM, Some(0.9), false), None);
    assert_eq!(judge(PAUSE_ROOM / 2, Some(0.0), true), None);
    assert_eq!(judge(PAUSE_ROOM / 2 - 1, Some(0.0), true), Some(Why::Room));
    assert_eq!(judge(PAUSE_ROOM - 1, Some(0.9), true), Some(Why::Stall));
}

#[test]
fn stall_is_the_share_of_the_last_20_seconds() {
    let s = Duration::from_secs;
    let mut m = Stall::default();
    assert_eq!(m.share(s(0), 0), 0.0);
    // 4 s of stall in the first 4 s: of the window, a fifth.
    assert!((m.share(s(4), 4_000_000) - 0.2).abs() < 1e-9);
    for t in 5..=20 {
        m.share(s(t), 4_000_000);
    }
    for t in 21..24 {
        m.share(s(t), 4_000_000);
    }
    assert_eq!(m.share(s(24), 4_000_000), 0.0, "old stall leaves the window");
    assert_eq!(m.share(s(60), 4_000_000), 0.0);
}

#[test]
fn says_once_and_goes_on_only_when_calm() {
    let s = Duration::from_secs;
    let mut w = Watch::default();
    assert_eq!(w.step(s(0), Some((GO_ROOM, Some(0.0)))), None);
    assert_eq!(w.step(s(1), Some((PAUSE_ROOM - 1, Some(0.0)))), Some(Event::Short(Why::Room)));
    assert_eq!(w.step(s(2), Some((0, Some(0.0)))), None);
    // Just over the pause is not calm.
    assert_eq!(w.step(s(3), Some((PAUSE_ROOM, Some(0.0)))), None);
    assert_eq!(w.step(s(4), Some((GO_ROOM, Some(0.0)))), None);
    assert_eq!(w.step(s(8), Some((GO_ROOM, Some(0.2)))), None, "stalled again");
    assert_eq!(w.step(s(9), Some((GO_ROOM, Some(0.0)))), None);
    assert_eq!(w.step(s(13), Some((GO_ROOM, Some(0.0)))), None);
    assert_eq!(w.step(s(14), Some((GO_ROOM, Some(0.0)))), Some(Event::Over(Over::Room)));
    assert_eq!(w.step(s(15), Some((GO_ROOM, Some(0.0)))), None);
}

#[test]
fn free_swap_that_nothing_can_move_into_is_not_room() {
    // A driver's or the kernel's memory fills the machine, and zram is empty.
    let mut r = machine(8, 50, 0);
    r.anon = 100 * MIB;
    assert_eq!(room(&r, 0.0, false), 100 * MIB);
    assert_eq!(judge(room(&r, 0.0, false), Some(0.0), false), Some(Why::Room));
}

#[test]
fn after_an_order_that_ends_the_pause() {
    let ms = Duration::from_millis;
    let mut j = Judge::default();
    let mut r = machine(8, 1500, 7500);
    for t in 0..25 {
        r.full_us = Some(t * 900_000);
        j.look(ms(t * 1000), Some(&r));
    }
    let stalled = j.look(ms(25_000), Some(&r)).unwrap().1.unwrap();
    assert!(stalled > STALL_SHARE, "{stalled}");
    j.went_on(ms(25_000));
    assert!(!j.due(ms(25_000), false));
    assert!(j.due(ms(25_100), false));
    r.full_us = Some(25_000_000);
    assert_eq!(j.look(ms(25_100), Some(&r)).unwrap().1, Some(0.0), "the stall from before");
    assert_eq!(j.why(ms(25_100), PAUSE_ROOM / 2, Some(0.0)), None);
    assert_eq!(j.why(ms(25_100), PAUSE_ROOM / 2 - 1, Some(0.0)), Some(Why::Room));
    assert_eq!(j.why(ms(25_000) + COOL, PAUSE_ROOM - 1, Some(0.0)), Some(Why::Room));
}

#[test]
fn while_the_trigger_is_not_listened_to_the_looks_are_close() {
    let ms = Duration::from_millis;
    let mut j = Judge::default();
    let far = machine(8, 6000, 0);
    j.look(ms(1000), Some(&far));
    assert_eq!(j.wait(ms(1000)), ms(1000));
    j.fired(ms(2000));
    assert!(!j.listens(ms(3999)));
    j.look(ms(2000), Some(&far));
    assert_eq!(j.wait(ms(2000)), ms(100));
    assert!(j.listens(ms(4000)));
    j.look(ms(4000), Some(&far));
    assert_eq!(j.wait(ms(4000)), ms(1000));
}

#[test]
fn what_goes_in_now_is_priced_apart_from_the_average() {
    let s = Duration::from_secs;
    // Swapped out, and of it incompressible.
    let zram = |out: u64, huge: u64| Some((out * MIB, huge * MIB));
    let mut p = Price::default();
    // zram takes a hundredth for what it holds: the incompressible decides.
    let take = |p: &mut Price, at: u64, out: u64, huge: u64| p.take(s(at), zram(out, huge), zram(out, out / 100));
    assert_eq!(take(&mut p, 1, 1000, 100), 0.0);
    assert_eq!(take(&mut p, 2, 1063, 163), 0.0, "too little to say");
    assert_eq!(take(&mut p, 3, 1128, 228), 1.0, "none of it compresses");
    assert_eq!(take(&mut p, 4, 1256, 260), 0.25);
    assert_eq!(take(&mut p, 5, 900, 200), 0.0, "nothing went in");
    assert_eq!(take(&mut p, 20, 2000, 1300), 0.0, "the looks before are too old");
    assert_eq!(p.take(s(21), None, None), 0.0);
    // The room counts the free swap at the worse of the two.
    let r = Reading { available: 100 * MIB, swap_total: 8000 * MIB, swap_free: 4800 * MIB, zram: zram(3000, 500), anon: u64::MAX, full_us: None, disk: None, swapped: None };
    assert_eq!(room(&r, 0.0, false) / MIB, 100 + 4000 * 2 / 3);
    assert_eq!(room(&r, 0.2, false) / MIB, 100 + 4000 * 2 / 3);
    assert_eq!(room(&r, 0.75, false) / MIB, 1100);
    assert_eq!(room(&r, 1.0, false) / MIB, 100);
}

#[test]
fn what_did_not_compress_is_held_against_the_room_after_go_on_too() {
    let s = Duration::from_secs;
    let r = |orig: u64| Reading {
        available: 100 * MIB,
        swap_total: 8000 * MIB,
        swap_free: 4800 * MIB,
        zram: Some((orig * MIB, (orig / 8 + orig.saturating_sub(1000)) * MIB)),
        // Past 1000 MiB nothing compresses.
        swapped: Some((orig * MIB, orig.saturating_sub(1000) * MIB)),
        anon: u64::MAX,
        full_us: None,
        disk: None,
    };
    let mut j = Judge::default();
    j.look(s(1), Some(&r(1000)));
    assert_eq!(j.look(s(2), Some(&r(1128))).unwrap().0, 100 * MIB, "none of the last compresses");
    j.went_on(s(3));
    assert_eq!(j.look(s(4), Some(&r(1256))).unwrap().0, 100 * MIB);
}

#[test]
fn pages_that_leave_zram_say_nothing_about_the_next_ones() {
    let s = Duration::from_secs;
    // 200 MiB that had compressed tenfold leave, 264 MiB go in at two to
    // one: zram holds 64 MiB more, and takes 112 MiB more for it.
    let r = |orig: u64, used: u64, out: u64| Reading {
        available: 800 * MIB,
        swap_total: 8000 * MIB,
        swap_free: 6000 * MIB,
        zram: Some((orig * MIB, used * MIB)),
        swapped: Some((out * MIB, 0)),
        anon: u64::MAX,
        full_us: Some(0),
        disk: None,
    };
    let mut j = Judge::default();
    j.look(s(1), Some(&r(2000, 500, 3000)));
    let (room, stall) = j.look(s(2), Some(&r(2064, 612, 3264))).unwrap();
    assert_eq!(j.why(s(2), room, stall), None, "{} MiB", room / MIB);
}

#[test]
fn a_stall_that_cannot_be_read_is_not_calm_and_a_gap_starts_anew() {
    let s = Duration::from_secs;
    let mut w = Watch::default();
    assert_eq!(w.step(s(1), Some((0, None))), Some(Event::Short(Why::Room)));
    for t in 2..20 {
        assert_eq!(w.step(s(t), Some((GO_ROOM, None))), None);
    }
    let mut stall = Stall::default();
    assert_eq!(stall.share(s(0), 0), 0.0);
    // Twelve seconds stalled long ago, and nothing read for forty.
    assert_eq!(stall.share(s(40), 12_000_000), 0.0);
}

#[test]
fn after_an_end_a_few_seconds_and_then_the_whole_limits() {
    let s = Duration::from_secs;
    let mut j = Judge::default();
    j.ended(s(10));
    assert!(!j.due(s(12), false) && j.due(s(13), false));
    assert_eq!(j.why(s(13), PAUSE_ROOM - 1, Some(0.0)), Some(Why::Room));
}

#[test]
fn a_failed_look_in_a_shortage_is_soon_tried_again() {
    let s = Duration::from_secs;
    let mut j = Judge::default();
    j.look(s(1), None);
    assert_eq!(j.wait(s(1)), s(10));
    j.look(s(20), Some(&machine(8, 50, 8000)));
    j.look(s(30), None);
    assert_eq!(j.wait(s(30)), s(1));
    j.look(s(200), None);
    assert_eq!(j.wait(s(200)), s(10));
}

#[test]
fn a_reading_that_failed_is_not_calm() {
    let s = Duration::from_secs;
    let mut w = Watch::default();
    assert_eq!(w.step(s(1), Some((0, Some(0.0)))), Some(Event::Short(Why::Room)));
    assert_eq!(w.step(s(2), Some((GO_ROOM, Some(0.0)))), None);
    for t in 3..20 {
        assert_eq!(w.step(s(t), None), None, "nothing is known");
    }
    // The calm starts again with what is read.
    assert_eq!(w.step(s(20), Some((GO_ROOM, Some(0.0)))), None);
    assert_eq!(w.step(s(25), Some((GO_ROOM, Some(0.0)))), Some(Event::Over(Over::Room)));
}

#[test]
fn a_failed_reading_does_not_sleep_past_the_trigger() {
    let ms = Duration::from_millis;
    let mut j = Judge::default();
    j.fired(ms(1000));
    assert_eq!(j.look(ms(1000), None), None);
    assert!(j.wait(ms(1000)) <= DEAF, "{:?}", j.wait(ms(1000)));
}

/// A trial with its counters (rule/swap-*.txt): for each look the time, the
/// room, and the room by the average price alone.
fn rooms(text: &str) -> Vec<(f64, u64, u64)> {
    let mut price = Price::default();
    text.lines()
        .filter(|l| !l.starts_with('#'))
        .map(|l| {
            let f: Vec<f64> = l.split_whitespace().map(|w| w.parse().unwrap()).collect();
            let m = |i: usize| f[i] as u64 * MIB;
            // Not recorded: what did not compress at all.
            let r = Reading {
                zram: Some((m(1), m(2))),
                swapped: Some((m(7), 0)),
                available: m(3),
                swap_free: m(4),
                swap_total: m(5),
                anon: m(6),
                full_us: None,
                disk: None,
            };
            let now = price.take(Duration::from_secs_f64(f[0]), r.swapped, r.zram);
            (f[0], room(&r, now, false), room(&r, 0.0, false))
        })
        .collect()
}

fn first_short(rooms: impl Iterator<Item = (f64, u64)>) -> Option<f64> {
    rooms.filter(|r| r.1 < PAUSE_ROOM).map(|r| r.0).next()
}

#[test]
fn programs_used_in_turn_lose_no_room_to_the_price_of_the_moment() {
    for t in [include_str!("swap-turns-3.txt"), include_str!("swap-turns-5.txt")] {
        let name = t.lines().next().unwrap();
        let r = rooms(t);
        let least = r.iter().map(|x| x.1).min().unwrap();
        let by_average = r.iter().map(|x| x.2).min().unwrap();
        assert!(by_average - least <= 16 * MIB, "{} MiB: {name}", (by_average - least) / MIB);
        assert_eq!(first_short(r.iter().map(|x| (x.0, x.1))), first_short(r.iter().map(|x| (x.0, x.2))), "{name}");
    }
}

#[test]
fn a_runaway_is_priced_at_what_it_costs() {
    // The second: when zram's memory against what it holds would say so, the
    // price this one replaced, and five seconds before the average does.
    for (t, at) in [(include_str!("swap-runaway-slow.txt"), 124.24), (include_str!("swap-runaway-fast.txt"), 64.96)] {
        let name = t.lines().next().unwrap();
        let r = rooms(t);
        assert_eq!(first_short(r.iter().map(|x| (x.0, x.1))), Some(at), "{name}");
        assert!(first_short(r.iter().map(|x| (x.0, x.2))).unwrap() > at + 3.0, "{name}");
    }
}

#[test]
fn what_compresses_badly_but_is_stored_compressed_is_priced() {
    let s = Duration::from_secs;
    let mut p = Price::default();
    // None of it stored whole; zram takes three quarters of what went out.
    let take = |p: &mut Price, at: u64, out: u64| p.take(s(at), Some((out * MIB, 0)), Some((out * MIB, out * 3 / 4 * MIB)));
    assert_eq!(take(&mut p, 1, 1000), 0.0);
    assert_eq!(take(&mut p, 2, 1400), 0.75);
}

#[test]
fn a_computer_too_small_for_the_limits_is_only_watched() {
    assert_eq!(PAUSE_MEMORY, 3072 * MIB);
    assert!(!may_pause(Some(PAUSE_MEMORY - 1)), "just under");
    assert!(may_pause(Some(PAUSE_MEMORY)), "just over");
    assert!(may_pause(None), "not readable: as before");
    // The virtual machines of the trials, as MemTotal showed them: 2048 MiB
    // and 4 GiB.
    assert!(!may_pause(Some(1970 * MIB)));
    assert!(may_pause(Some(3_977_952 * 1024)));
}

/// systemd's limits are left alone by a unit that asks the same size.
#[test]
fn the_unit_for_a_small_computer_asks_the_same_size() {
    let unit = include_str!("../../pausing/system/rouge-memory-small.service");
    let line = format!("ConditionMemory=<{}M", PAUSE_MEMORY / MIB);
    assert!(unit.lines().any(|l| l == line), "{line}");
}
