//! The speed trial's (T1803, not to land): for every picture drawn, what this thread did: the
//! wall and processor time of each part of the pass, and, in a build with `--features stamps`
//! (over a copy of Smithay that counts its calls, test/stamps), each kind of call to the card
//! inside the pass and between passes. Kept in memory until asked for (`stamps`), so that
//! nothing is written while passes are drawn. Off unless ROUGE_STAMPS is set.

use std::{cell::RefCell, sync::OnceLock};

/// The kinds of call, as test/stamps/probe.rs numbers them.
const KINDS: [&str; 9] = ["flush", "finish", "sync_make", "sync_wait", "draw", "clear", "bind", "current", "upload"];
const LAPS: [&str; 5] = ["input", "compose", "bind", "render", "export"];
const BLUR: [&str; 5] = ["blurs", "find_us", "behind_us", "elements_us", "filter_us"];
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
    outside: Counted,
    rows: Vec<Vec<f64>>,
}

#[derive(Default, Clone, Copy)]
struct Mark {
    wall_ns: u64,
    cpu_ns: u64,
}

#[derive(Default, Clone, Copy)]
struct Counted {
    n: [u64; 9],
    ns: [u64; 9],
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

/// The trial's: what is called once a pass is over, where nothing waits for it (ROUGE_SPARE):
/// "flush", or "handover", a fence made and let go of again, which gives the driver something
/// to hand over.
pub fn spare() -> Option<&'static str> {
    static SPARE: OnceLock<Option<String>> = OnceLock::new();
    SPARE.get_or_init(|| std::env::var("ROUGE_SPARE").ok()).as_deref()
}

/// How long that call took, kept with the pass before it.
pub fn spare_took(us: f64) {
    if is_on() {
        STATE.with_borrow_mut(|s| {
            if let Some(last) = s.rows.last_mut().and_then(|r| r.last_mut()) {
                *last = us;
            }
        });
    }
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
    STATE.with_borrow_mut(|s| {
        let now = mark();
        // SAFETY: no argument, no memory.
        let core = unsafe { libc::sched_getcpu() };
        (s.is_open, s.begun, s.last, s.core, s.usage) = (true, now, now, core, usage());
        (s.laps, s.blur, s.outside) = (Default::default(), Default::default(), outside);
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

pub fn end() {
    if !is_on() {
        return;
    }
    let now = mark();
    // SAFETY: as in `begin`.
    let core = unsafe { libc::sched_getcpu() };
    let used = usage();
    let inside = counted();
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
        row.extend((0..KINDS.len()).flat_map(|k| [inside.n[k] as f64, inside.ns[k] as f64 / 1e3]));
        row.extend([inside.passes as f64, inside.cpu_ns as f64 / 1e3]);
        row.extend((0..KINDS.len()).map(|k| s.outside.n[k] as f64));
        row.push(s.outside.passes as f64);
        // What a spare call after this pass took (`spare_took`).
        row.push(0.0);
        s.rows.push(row);
    });
}

/// The names of a row, and the rows since the last time they were asked for.
pub fn take() -> (Vec<String>, Vec<Vec<f64>>) {
    let mut names: Vec<String> = ["start_ms", "wall_us", "cpu_us", "core_begin", "core_end", "gave_up", "taken_off", "faults"].map(String::from).into();
    names.extend(LAPS.iter().flat_map(|l| [format!("{l}_us"), format!("{l}_cpu_us")]));
    names.extend(BLUR.map(String::from));
    names.extend(KINDS.iter().flat_map(|k| [format!("{k}_n"), format!("{k}_us")]));
    names.extend(["passes".to_string(), "card_calls_cpu_us".to_string()]);
    names.extend(KINDS.iter().map(|k| format!("between_{k}_n")));
    names.extend(["between_passes", "spare_us"].map(String::from));
    (names, STATE.with_borrow_mut(|s| std::mem::take(&mut s.rows)))
}
