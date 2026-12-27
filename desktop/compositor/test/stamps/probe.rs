//! T1803, the speed trial's build only: counts and times each call that goes to the card. Put
//! into a copy of the Smithay sources by patch.py; nothing of it is in a build of ours.
//!
//! A "pass" here is one the calls themselves show: the first draw or clear into a picture other
//! than the last one drawn into, or the first after work was handed over. A driver may join or
//! split them otherwise.

use std::{cell::RefCell, collections::HashMap, sync::OnceLock};

/// flush, finish, sync_make, sync_wait, draw, clear, bind, current, upload (src/stamps.rs).
const KINDS: usize = 13;

#[derive(Default, Clone, Copy)]
pub struct Sum {
    pub n: [u64; KINDS],
    pub ns: [u64; KINDS],
    /// This thread's processor time in the calls that hand over or wait (the first four kinds).
    pub cpu_ns: u64,
    pub passes: u64,
}

#[derive(Default)]
struct State {
    sum: Sum,
    fbo: u32,
    textures: HashMap<u32, u32>,
    drawn_into: Option<(u32, u32)>,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State::default());
}

fn is_on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("ROUGE_STAMPS").is_some())
}

fn clock(which: libc::clockid_t) -> u64 {
    let mut t = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    // SAFETY: `t` is ours and as the call wants it.
    unsafe { libc::clock_gettime(which, &mut t) };
    t.tv_sec as u64 * 1_000_000_000 + t.tv_nsec as u64
}

pub fn enter(kind: usize) -> (u64, u64) {
    if !is_on() {
        return (0, 0);
    }
    let cpu = if kind < 4 { clock(libc::CLOCK_THREAD_CPUTIME_ID) } else { 0 };
    (clock(libc::CLOCK_MONOTONIC), cpu)
}

pub fn leave(kind: usize, at: (u64, u64)) {
    if !is_on() {
        return;
    }
    let ns = clock(libc::CLOCK_MONOTONIC) - at.0;
    let cpu = if kind < 4 { clock(libc::CLOCK_THREAD_CPUTIME_ID) - at.1 } else { 0 };
    STATE.with_borrow_mut(|s| {
        s.sum.n[kind] += 1;
        s.sum.ns[kind] += ns;
        s.sum.cpu_ns += cpu;
        match kind {
            0..=2 => s.drawn_into = None,
            4 | 5 => {
                let into = (s.fbo, s.textures.get(&s.fbo).copied().unwrap_or(0));
                if s.drawn_into != Some(into) {
                    s.drawn_into = Some(into);
                    s.sum.passes += 1;
                }
            }
            _ => {}
        }
    });
}

pub fn bound(fbo: u32) {
    if is_on() {
        STATE.with_borrow_mut(|s| s.fbo = fbo);
    }
}

pub fn attached(texture: u32) {
    if is_on() {
        STATE.with_borrow_mut(|s| {
            let fbo = s.fbo;
            s.textures.insert(fbo, texture);
        });
    }
}

/// What this thread counted since the last time it was asked.
pub fn take() -> Sum {
    STATE.with_borrow_mut(|s| std::mem::take(&mut s.sum))
}
