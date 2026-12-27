//! The speed trial's (T1803, not to land): for every picture drawn, what this thread did: the
//! wall and processor time of each part of the pass, and, in a build with `--features stamps`
//! (over a copy of Smithay that counts its calls, test/stamps), each kind of call to the card
//! inside the pass and between passes. Kept in memory until asked for (`stamps`), so that
//! nothing is written while passes are drawn. Off unless ROUGE_STAMPS is set.

use std::{cell::RefCell, sync::OnceLock};

/// The kinds of call, as test/stamps/probe.rs numbers them.
const KINDS: [&str; 13] = ["flush", "finish", "sync_make", "sync_wait", "draw", "clear", "bind", "current", "upload", "new", "delete", "check", "program"];
const LAPS: [&str; 5] = ["input", "compose", "bind", "render", "export"];
const BLUR: [&str; 5] = ["blurs", "find_us", "behind_us", "elements_us", "filter_us"];
/// Of a row's desktops (T629), in µs: their elements, the wallpaper's, their blurs, their picture made, drawn; and all of it.
const ROW: [&str; 7] = ["row_elements", "row_wallpaper", "row_blurs", "row_texture", "row_drawn", "row_whole", "callbacks"];
pub const INPUT: usize = 0;
pub const COMPOSE: usize = 1;
pub const BIND: usize = 2;
pub const RENDER: usize = 3;
pub const EXPORT: usize = 4;
/// Passes kept at the most: a few minutes' worth.
const MOST: usize = 40_000;

#[derive(Default)]
struct State {
    is_open: bool,
    begun: Mark,
    last: Mark,
    core: i32,
    usage: [i64; 3],
    laps: [(f64, f64); 5],
    blur: [f64; 5],
    row: [f64; 7],
    outside: Counted,
    probed: [f64; 3],
    rows: Vec<Vec<f64>>,
}

#[derive(Default, Clone, Copy)]
struct Mark {
    wall_ns: u64,
    cpu_ns: u64,
}

#[derive(Default, Clone, Copy)]
struct Counted {
    n: [u64; 13],
    ns: [u64; 13],
    cpu_ns: u64,
    passes: u64,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State::default());
}

pub fn is_on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("ROUGE_STAMPS").is_some())
}

/// The trial's: how fast this thread runs at the moment, read by fixed work of its own before and
/// after each pass (ROUGE_SPIN: how many times the work; unset or 0: none). The work takes place
/// outside the pass's own time.
fn spin_times() -> u64 {
    static TIMES: OnceLock<u64> = OnceLock::new();
    *TIMES.get_or_init(|| std::env::var("ROUGE_SPIN").ok().and_then(|v| v.parse().ok()).unwrap_or(0))
}

/// Arithmetic that touches no memory past the registers, each step waiting for the one before: its
/// time goes with the core's clock alone. In µs.
fn spin() -> f64 {
    if spin_times() == 0 {
        return 0.0;
    }
    let from = clock(libc::CLOCK_MONOTONIC);
    let mut x = std::hint::black_box(1u64);
    for _ in 0..20_000 * spin_times() {
        x = x.wrapping_mul(0x5851_f42d_4c95_7f2d).wrapping_add(1);
        x ^= x >> 29;
    }
    std::hint::black_box(x);
    (clock(libc::CLOCK_MONOTONIC) - from) as f64 / 1e3
}

/// The lines of the memory walked, and the words of each.
const LINES: usize = 1024;
const WORDS: usize = 16;

/// Lines that each name the next, all of them once round, in an order no processor guesses.
fn lines() -> Vec<u32> {
    let mut order: Vec<usize> = (0..LINES).collect();
    let mut x = 0x2545_f491_4f6c_dd1du64;
    for i in (1..LINES).rev() {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        order.swap(i, (x % (i as u64 + 1)) as usize);
    }
    let mut lines = vec![0u32; LINES * WORDS];
    for i in 0..LINES {
        lines[order[i] * WORDS] = (order[(i + 1) % LINES] * WORDS) as u32;
    }
    lines
}

/// 64 KB of our own walked once, a line at a time: slow where the caches lost it. In µs.
fn walk() -> f64 {
    thread_local! {
        static MEMORY: Vec<u32> = lines();
    }
    if spin_times() == 0 {
        return 0.0;
    }
    MEMORY.with(|m| {
        let from = clock(libc::CLOCK_MONOTONIC);
        let mut at = 0u32;
        for _ in 0..LINES {
            at = m[at as usize];
        }
        std::hint::black_box(at);
        (clock(libc::CLOCK_MONOTONIC) - from) as f64 / 1e3
    })
}

/// The check's: one flush more in every pass, to see it counted.
pub fn is_planted() -> bool {
    static PLANT: OnceLock<bool> = OnceLock::new();
    *PLANT.get_or_init(|| std::env::var_os("ROUGE_STAMPS_PLANT").is_some())
}

fn clock(which: libc::clockid_t) -> u64 {
    let mut t = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    // SAFETY: `t` is ours and as the call wants it.
    unsafe { libc::clock_gettime(which, &mut t) };
    t.tv_sec as u64 * 1_000_000_000 + t.tv_nsec as u64
}

fn mark() -> Mark {
    Mark { wall_ns: clock(libc::CLOCK_MONOTONIC), cpu_ns: clock(libc::CLOCK_THREAD_CPUTIME_ID) }
}

/// This thread's times it gave the processor up, was taken off it, and page faults without a read.
fn usage() -> [i64; 3] {
    // SAFETY: a zeroed rusage is one, and the call writes into ours.
    unsafe {
        let mut u: libc::rusage = std::mem::zeroed();
        libc::getrusage(libc::RUSAGE_THREAD, &mut u);
        [u.ru_nvcsw as i64, u.ru_nivcsw as i64, u.ru_minflt as i64]
    }
}

/// What was counted since the last time it was asked.
fn counted() -> Counted {
    #[cfg(feature = "stamps")]
    {
        let s = smithay::probe::take();
        Counted { n: s.n, ns: s.ns, cpu_ns: s.cpu_ns, passes: s.passes }
    }
    #[cfg(not(feature = "stamps"))]
    Counted::default()
}

pub fn begin() {
    if !is_on() {
        return;
    }
    let outside = counted();
    // The walk first, as the pass finds the memory; then again, with it at hand.
    let probed = [walk(), spin(), walk()];
    STATE.with_borrow_mut(|s| {
        s.probed = probed;
        let now = mark();
        // SAFETY: no argument, no memory.
        let core = unsafe { libc::sched_getcpu() };
        (s.is_open, s.begun, s.last, s.core, s.usage) = (true, now, now, core, usage());
        (s.laps, s.blur, s.row, s.outside) = (Default::default(), Default::default(), Default::default(), outside);
    });
}

/// The part `which` of the pass ends here.
pub fn lap(which: usize) {
    if !is_on() {
        return;
    }
    STATE.with_borrow_mut(|s| {
        let now = mark();
        s.laps[which].0 += (now.wall_ns - s.last.wall_ns) as f64 / 1e3;
        s.laps[which].1 += (now.cpu_ns - s.last.cpu_ns) as f64 / 1e3;
        s.last = now;
    });
}

/// Of a blur's own counts (`BLUR`).
pub fn blur(which: usize, by: f64) {
    if is_on() {
        STATE.with_borrow_mut(|s| s.blur[which] += by);
    }
}

/// Of a row's own times (`ROW`), since `from`. Now, for the next.
pub fn row(which: usize, from: std::time::Instant) -> std::time::Instant {
    if is_on() {
        STATE.with_borrow_mut(|s| s.row[which] += from.elapsed().as_secs_f64() * 1e6);
    }
    std::time::Instant::now()
}

pub fn end() {
    if !is_on() {
        return;
    }
    let now = mark();
    // SAFETY: as in `begin`.
    let core = unsafe { libc::sched_getcpu() };
    let used = usage();
    let inside = counted();
    let spun_after = spin();
    STATE.with_borrow_mut(|s| {
        if !std::mem::take(&mut s.is_open) || s.rows.len() >= MOST {
            return;
        }
        let mut row = vec![
            s.begun.wall_ns as f64 / 1e6,
            (now.wall_ns - s.begun.wall_ns) as f64 / 1e3,
            (now.cpu_ns - s.begun.cpu_ns) as f64 / 1e3,
            f64::from(s.core),
            f64::from(core),
        ];
        row.extend((0..3).map(|i| (used[i] - s.usage[i]) as f64));
        row.extend(s.laps.iter().flat_map(|l| [l.0, l.1]));
        row.extend(s.blur);
        row.extend(s.row);
        row.extend((0..KINDS.len()).flat_map(|k| [inside.n[k] as f64, inside.ns[k] as f64 / 1e3]));
        row.extend([inside.passes as f64, inside.cpu_ns as f64 / 1e3]);
        row.extend((0..KINDS.len()).map(|k| s.outside.n[k] as f64));
        row.push(s.outside.passes as f64);
        row.extend(s.probed);
        row.push(spun_after);
        s.rows.push(row);
    });
}

/// The names of a row, and the rows since the last time they were asked for.
pub fn take() -> (Vec<String>, Vec<Vec<f64>>) {
    let mut names: Vec<String> = ["start_ms", "wall_us", "cpu_us", "core_begin", "core_end", "gave_up", "taken_off", "faults"].map(String::from).into();
    names.extend(LAPS.iter().flat_map(|l| [format!("{l}_us"), format!("{l}_cpu_us")]));
    names.extend(BLUR.map(String::from));
    names.extend(ROW.map(String::from));
    names.extend(KINDS.iter().flat_map(|k| [format!("{k}_n"), format!("{k}_us")]));
    names.extend(["passes".to_string(), "card_calls_cpu_us".to_string()]);
    names.extend(KINDS.iter().map(|k| format!("between_{k}_n")));
    names.extend(["between_passes", "walk_us", "spin_us", "walk_again_us", "spin_after_us"].map(String::from));
    (names, STATE.with_borrow_mut(|s| std::mem::take(&mut s.rows)))
}
