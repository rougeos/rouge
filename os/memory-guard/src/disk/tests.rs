use super::*;
use crate::read::Sources;
use crate::rule::MIB;
use std::fs;

/// The most the pool could hold in the recorded trials.
const POOL_MOST: u64 = 635;

/// A recorded trial, look by look: (second, room, floor), in MiB.
fn replay(text: &str) -> Vec<(f64, u64, u64)> {
    let mut files = Files::default();
    text.lines()
        .filter(|l| !l.starts_with('#'))
        .map(|l| {
            let f: Vec<f64> = l.split_whitespace().map(|w| w.parse().unwrap()).collect();
            let mib = |i: usize| f[i] as u64 * MIB;
            let d = Disk { available: mib(1), swap_free: mib(2), swap_total: mib(3), anon: mib(4), pool: mib(5), pool_most: POOL_MOST * MIB, growable: 0 };
            // The recordings start before 0, when the program did.
            let at = Duration::from_secs_f64(f[0] + 60.0);
            (f[0], room(&d) / MIB, files.floor(at, &d) / MIB)
        })
        .collect()
}

fn first_short(text: &str) -> Option<(f64, u64, u64)> {
    replay(text).into_iter().find(|l| l.1 < l.2)
}

#[test]
fn an_ordinary_day_is_never_short() {
    assert_eq!(first_short(include_str!("e.txt")), None);
}

/// G to J: the trial's own limit on the program's swap ended its swapping
/// with a quarter of the swap free, and memory then ran out inside its group.
#[test]
fn a_program_with_a_limit_of_its_own_leaves_the_computer_room() {
    for t in [include_str!("g.txt"), include_str!("h.txt"), include_str!("i.txt"), include_str!("j.txt")] {
        assert_eq!(first_short(t), None, "{}", t.lines().next().unwrap());
    }
}

/// L: systemd-oomd ended the program at 33.7 s.
#[test]
fn a_runaway_is_seen_before_oomd_ends_it() {
    let (at, room, floor) = first_short(include_str!("l.txt")).unwrap();
    assert!((29.0..=31.0).contains(&at), "{at} s, room {room}, floor {floor}");
    assert!(floor > 1400, "the fill raises the floor: {floor}");
}

/// K: the trial froze the program at 30.6 s by a rule with a wider margin;
/// by then this one is within a tenth of a GiB of acting too.
#[test]
fn the_frozen_runaway_was_at_the_edge() {
    let least = replay(include_str!("k.txt")).into_iter().map(|l| l.1 as i64 - l.2 as i64).min().unwrap();
    assert!((0..100).contains(&least), "{least} MiB");
}

fn disk(available: u64, swap_free: u64, growable: u64) -> Disk {
    Disk { available: available * MIB, anon: u64::MAX, swap_total: 10_000 * MIB, swap_free: swap_free * MIB, pool: 0, pool_most: 0, growable: growable * MIB }
}

#[test]
fn room_ends_at_oomds_line_and_counts_what_can_be_added() {
    assert_eq!(room(&disk(100, 300, 0)) / MIB, 100);
    assert_eq!(room(&disk(100, 1300, 0)) / MIB, 1100);
    assert_eq!(room(&disk(100, 300, 4000)) / MIB, 4100);
    // Nothing to move into swap is not room, and the pool's growth is memory.
    assert_eq!(room(&Disk { anon: 50 * MIB, ..disk(100, 5000, 0) }) / MIB, 150);
    assert_eq!(room(&Disk { pool: 100 * MIB, pool_most: 600 * MIB, ..disk(900, 5000, 0) }) / MIB, 900 + 4700 - 500);
}

#[test]
fn short_is_said_once_and_over_after_a_calm_while() {
    let s = Duration::from_secs;
    let mut f = Files::default();
    assert_eq!(f.step(s(1), &disk(900, 300, 0)).0, Some(Event::Short(Why::Room)));
    assert_eq!(f.step(s(2), &disk(900, 300, 0)).0, None);
    assert_eq!(f.step(s(3), &disk(3000, 5000, 0)).0, None);
    assert_eq!(f.step(s(9), &disk(3000, 5000, 0)).0, Some(Event::Over(Over::Room)));
}

#[test]
fn the_floor_rises_with_the_fill_and_not_with_a_new_file() {
    let s = Duration::from_secs;
    let mut f = Files::default();
    assert_eq!(f.floor(s(1), &disk(0, 9000, 0)), PAUSE_ROOM);
    assert_eq!(f.floor(s(2), &disk(0, 8000, 0)), 3000 * MIB);
    // A file added moves room from "can be added" to "free": no fill, and no
    // fill undone.
    let mut f = Files::default();
    f.floor(s(1), &disk(0, 1000, 4000));
    assert_eq!(f.floor(s(2), &disk(0, 5000, 0)), PAUSE_ROOM);
}

/// The line is oomd's own, as the images that pause set it.
#[test]
fn oomds_line_is_the_one_configured() {
    let conf = include_str!("../../pausing/oomd.conf.d/60-rouge-memory.conf");
    let line = format!("SwapUsedLimit={:.0}%", OOMD_SWAP * 100.0);
    assert!(conf.lines().any(|l| l == line), "{line}");
}

#[test]
fn a_reading_where_swap_is_in_files_and_none_elsewhere() {
    let d = crate::cgroups::test_dir("disk");
    let s = Sources { proc: d.join("proc"), sys: d.join("sys") };
    let growable = d.join("growable");
    fs::create_dir_all(&s.proc).unwrap();
    fs::create_dir_all(s.sys.join("module/zswap/parameters")).unwrap();
    fs::write(s.proc.join("meminfo"), "MemTotal: 1000 kB\nMemAvailable: 100 kB\nSwapTotal: 2000 kB\nSwapFree: 1500 kB\nActive(anon): 30 kB\nInactive(anon): 12 kB\nZswap: 8 kB\n").unwrap();
    fs::write(s.sys.join("module/zswap/parameters/enabled"), "Y\n").unwrap();
    fs::write(s.sys.join("module/zswap/parameters/max_pool_percent"), "20\n").unwrap();
    let head = "Filename Type Size Used Priority\n";
    fs::write(s.proc.join("swaps"), format!("{head}/dev/zram0 partition 2000 500 100\n")).unwrap();
    assert_eq!(s.disk(&growable), None, "zram alone: today's rule");
    fs::write(s.proc.join("swaps"), head).unwrap();
    assert_eq!(s.disk(&growable), None, "no swap");
    fs::write(s.proc.join("swaps"), format!("{head}/swap/0 file 2000 500 -2\n")).unwrap();
    let got = s.disk(&growable).unwrap();
    assert_eq!((got.available, got.anon, got.swap_total, got.swap_free), (102_400, 43_008, 2_048_000, 1_536_000));
    assert_eq!((got.pool, got.pool_most, got.growable), (8192, 204_800, 0), "no figure is nothing");
    fs::write(&growable, "4096\n").unwrap();
    assert_eq!(s.disk(&growable).unwrap().growable, 4096);
    let old = std::time::SystemTime::now() - GROWABLE_AGE - Duration::from_secs(1);
    fs::File::options().write(true).open(&growable).unwrap().set_modified(old).unwrap();
    assert_eq!(s.disk(&growable).unwrap().growable, 0, "an old figure is nothing");
}
