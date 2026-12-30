//! Signals: every handler of the program is reached through the translator, because the kernel would
//! build a 64-bit frame for it.
//!
//! A signal finds the thread in one of two places:
//!
//! - in the program's own code: the frame for its handler is built at once;
//! - in the translator: the signal is kept (`Thread::waiting`), all others are held back, and the frame is
//!   built when the program would go on. A request for the program that is not made yet is not made.
//!
//! What a handler finds on its stack is what the kernel puts there for a 32-bit program.
#![forbid(unsafe_code)]
use core::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};

use crate::border::lock::Lock;
use crate::border::plain::Plain;
use crate::border::signal_entry::catch;
use crate::border::start::give_up;
use crate::border::thread::{HeldInWait, Thread, WaitingSignal};
use crate::errno::{Answer, Errno, EINTR, EINVAL};
use crate::layouts::signals::Action64;
use crate::numbers as n;
use crate::{ask, own, process};

mod arrival;
mod frames;
mod pending;
mod segment_load;
#[cfg(test)]
mod tests;
mod told;

pub use arrival::{
    arrived_in_program, arrived_in_translator, arrived_sent, deliver_waiting, die_of, is_fault,
    is_handed_back, is_sent,
};
pub use frames::{leave_handler, set_alternate_stack, stack_for_program};
pub use pending::{forget_kept, kept_set, take_kept};
pub use segment_load::{load_registers, segments};
pub use told::{info_for_program, info_from_program};

pub const SEGV: i32 = 11;
pub const BUS: i32 = 7;
pub const SYS: i32 = 31;
const ILL: i32 = 4;
pub const TRAP: i32 = 5;
const FPE: i32 = 8;
const KILL: i32 = 9;
const CHLD: i32 = 17;
const STOP: i32 = 19;
const POLL: i32 = 29;
/// Those that do nothing, and those that stop the program, when it has no handler.
const CONT: i32 = 18;
const TSTP: i32 = 20;
const TTIN: i32 = 21;
const TTOU: i32 = 22;
const URG: i32 = 23;
const WINCH: i32 = 28;
pub const LAST: i32 = 64;

pub const fn bit(signal: i32) -> u64 {
    1 << (signal - 1)
}

pub const ALL: u64 = u64::MAX;
/// Never held back, because the translator needs them itself: the program's bad addresses and the
/// requests that the kernel hands back both come as signals.
pub const OPEN: u64 = bit(SEGV) | bit(BUS) | bit(SYS);
/// Held back while the translator deals with a signal.
const MEANWHILE: u64 = ALL & !OPEN;

const DEFAULT: u32 = 0;
const IGNORE: u32 = 1;

const NO_ZOMBIES: u32 = 1;
const NO_STOPS: u32 = 2;
const WITH_INFO: u32 = 4;
const HAS_RESTORER: u32 = 0x0400_0000;
const ON_ALTERNATE_STACK: u32 = 0x0800_0000;
const ASK_AGAIN_AFTER: u32 = 0x1000_0000;
const MAY_NEST: u32 = 0x4000_0000;
const ONCE: u32 = 0x8000_0000;

// --- What the program wants done -----------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Action {
    pub handler: u32,
    pub flags: u32,
    pub restorer: u32,
    pub mask: u64,
}

impl Action {
    pub const DEFAULT: Action = Action { handler: DEFAULT, flags: 0, restorer: 0, mask: 0 };

    fn has_handler(self) -> bool {
        self.handler > IGNORE
    }
}

/// One signal's action. A signal's entry reads it at any moment and may not wait for a lock, so a change
/// makes `version` odd while it lasts, and a reader that saw one reads again.
struct Slot {
    version: AtomicU32,
    is_known: AtomicBool,
    handler: AtomicU32,
    flags: AtomicU32,
    restorer: AtomicU32,
    mask: AtomicU64,
}

impl Slot {
    const fn new() -> Slot {
        Slot {
            version: AtomicU32::new(0),
            is_known: AtomicBool::new(false),
            handler: AtomicU32::new(DEFAULT),
            flags: AtomicU32::new(0),
            restorer: AtomicU32::new(0),
            mask: AtomicU64::new(0),
        }
    }

    fn read(&self) -> Action {
        loop {
            let before = self.version.load(Ordering::Acquire);
            let action = Action {
                handler: self.handler.load(Ordering::Acquire),
                flags: self.flags.load(Ordering::Acquire),
                restorer: self.restorer.load(Ordering::Acquire),
                mask: self.mask.load(Ordering::Acquire),
            };
            if before.is_multiple_of(2) && self.version.load(Ordering::Acquire) == before {
                return action;
            }
        }
    }

    /// Only with `Actions::changes` held and every signal held back: a reader on this thread would wait
    /// for ever.
    fn write(&self, action: Action) {
        self.version.fetch_add(1, Ordering::AcqRel);
        self.handler.store(action.handler, Ordering::Release);
        self.flags.store(action.flags, Ordering::Release);
        self.restorer.store(action.restorer, Ordering::Release);
        self.mask.store(action.mask, Ordering::Release);
        self.version.fetch_add(1, Ordering::AcqRel);
    }
}

/// The program's actions, shared by its threads.
pub struct Actions {
    slots: [Slot; LAST as usize + 1],
    changes: Lock<()>,
}

pub static PROGRAM_ACTIONS: Actions = Actions::new();

impl Actions {
    pub const fn new() -> Actions {
        Actions { slots: [const { Slot::new() }; LAST as usize + 1], changes: Lock::new(()) }
    }

    pub fn of(&self, signal: i32) -> Action {
        self.slots[signal as usize].read()
    }

    /// For a child that has its own from now on.
    pub fn copy_from(&self, other: &Actions) {
        for (to, from) in self.slots.iter().zip(&other.slots) {
            to.write(from.read());
            to.is_known.store(from.is_known.load(Ordering::Relaxed), Ordering::Relaxed);
        }
    }

    /// Held while a copy of the program is made, so that the copy does not find it taken for ever.
    pub fn hold_changes(&self) -> impl Drop + '_ {
        self.changes.take()
    }
}

impl Default for Actions {
    fn default() -> Self {
        Actions::new()
    }
}

/// Holds every signal back while `work` runs.
pub fn uninterrupted<T>(work: impl FnOnce() -> T) -> T {
    let mut before = 0u64;
    let _ = own!(n::RT_SIGPROCMASK, SET, &ALL, &mut before, 8u32);
    let result = work();
    let _ = own!(n::RT_SIGPROCMASK, SET, &before, 0u32, 8u32);
    result
}

/// `rt_sigprocmask`'s ways: add, take away, set.
const ADD: u32 = 0;
const TAKE_AWAY: u32 = 1;
const SET: u32 = 2;

/// Changes what is done with a signal; answers what was done until now.
pub fn change_action(thread: &'static Thread, signal: i32, new: Option<Action>) -> Result<Action, Errno> {
    if !(1..=LAST).contains(&signal) || (new.is_some() && (signal == KILL || signal == STOP)) {
        return Err(EINVAL);
    }
    let actions = thread.actions.get();
    uninterrupted(|| {
        let _changes = actions.changes.take();
        let slot = &actions.slots[signal as usize];
        if !slot.is_known.load(Ordering::Relaxed) {
            // A program can be started with a signal ignored.
            let mut now = Action64::zero();
            own!(n::RT_SIGACTION, signal, 0u32, &mut now, 8u32)?;
            if now.handler == IGNORE as u64 {
                slot.write(Action { handler: IGNORE, ..Action::DEFAULT });
            }
            slot.is_known.store(true, Ordering::Relaxed);
        }
        let before = slot.read();
        if let Some(new) = new {
            slot.write(new);
            tell_kernel(signal, new)?;
        }
        Ok(before)
    })
}

fn tell_kernel(signal: i32, action: Action) -> Answer {
    if action.has_handler() {
        // These two change what the kernel does by itself.
        let flags = action.flags & (NO_ZOMBIES | NO_STOPS | ASK_AGAIN_AFTER);
        return catch(signal, flags as u64, MEANWHILE);
    }
    if bit(signal) & OPEN != 0 {
        // Caught all the same. A request that one of these breaks off starts again: the program
        // may never hear of it.
        return catch(signal, ASK_AGAIN_AFTER as u64, MEANWHILE);
    }
    set_default(signal, action.handler, action.flags & (NO_ZOMBIES | NO_STOPS))
}

fn set_default(signal: i32, handler: u32, flags: u32) -> Answer {
    let action = Action64 { handler: handler as u64, flags: flags as u64, restorer: 0, mask: 0 };
    own!(n::RT_SIGACTION, signal, &action, 0u32, 8u32)
}

/// Before the program's first instruction, on the thread that is armed. What the program was started
/// with of the three, ignored or held back, is kept in the translator: the kernel must have them caught
/// and open.
pub fn begin(thread: &'static Thread) {
    for signal in [SEGV, BUS, SYS] {
        let mut now = Action64::zero();
        let was_read = own!(n::RT_SIGACTION, signal, 0u32, &mut now, 8u32).is_ok();
        let slot = &thread.actions.get().slots[signal as usize];
        if was_read && now.handler == IGNORE as u64 {
            slot.write(Action { handler: IGNORE, ..Action::DEFAULT });
        }
        slot.is_known.store(true, Ordering::Relaxed);
        if catch(signal, ASK_AGAIN_AFTER as u64, MEANWHILE).is_err() {
            give_up("signals cannot be caught");
        }
    }
    let mut held = 0u64;
    let _ = own!(n::RT_SIGPROCMASK, ADD, 0u32, &mut held, 8u32);
    // Before they are opened: one that waits arrives at once, and is to be kept.
    thread.believed_held.set(held & OPEN);
    let _ = own!(n::RT_SIGPROCMASK, TAKE_AWAY, &OPEN, 0u32, 8u32);
}

/// Around a request that makes another program of this one, which inherits which signals are held back
/// and ignored: the kernel is told of the three for that long, and takes over those that were kept.
pub fn while_becoming_another(thread: &Thread, become_it: impl FnOnce() -> Answer) -> Answer {
    let actions = thread.actions.get();
    let held = thread.believed_held.get();
    let ignored = |signal: &i32| actions.of(*signal).handler == IGNORE;
    for signal in [SEGV, BUS, SYS].into_iter().filter(ignored) {
        let _ = set_default(signal, IGNORE, 0);
    }
    let _ = own!(n::RT_SIGPROCMASK, ADD, &held, 0u32, 8u32);
    while let Some(info) = take_kept(thread, held) {
        let (process, id) = (process::process_id(), process::thread_id());
        let _ = own!(n::RT_TGSIGQUEUEINFO, process, id, info.signal, &info);
    }
    let answer = become_it();
    for signal in [SEGV, BUS, SYS].into_iter().filter(ignored) {
        let _ = tell_kernel(signal, actions.of(signal));
    }
    let _ = own!(n::RT_SIGPROCMASK, TAKE_AWAY, &held, 0u32, 8u32);
    answer
}

// --- A wait with its own set ----------------------------------------------------------------------------

/// A wait during which the program holds back `mask` in place of what it holds back otherwise. The
/// kernel is never told to hold the three back; the translator does that itself.
///
/// `wait` makes the request with the set for the kernel. `may_repeat` says that it may be made again with
/// the same values: a signal that the program does not see has then not ended it.
pub fn wait_with(
    thread: &Thread,
    mask: u64,
    may_repeat: bool,
    mut wait: impl FnMut(&u64) -> Answer,
) -> Answer {
    let before = thread.believed_held.get();
    thread.believed_held.set(mask & OPEN);
    pending::update(thread);
    let kernels = mask & !OPEN;
    let answer = loop {
        // One that was kept and may come now ends the wait before it begins.
        if thread.waiting.load(Ordering::Relaxed) & !pending::SLOT != 0 {
            break Err(EINTR);
        }
        let answer = wait(&kernels);
        if !(may_repeat && answer == Err(EINTR) && thread.waiting.load(Ordering::Relaxed) == 0) {
            break answer;
        }
    };
    if answer == Err(EINTR) && thread.waiting.load(Ordering::Relaxed) != 0 {
        // The handler runs with the wait's set, and its end brings back the one from before.
        thread.held_in_wait.set(Some(HeldInWait { during: mask, before }));
    } else {
        thread.believed_held.set(before);
        pending::update(thread);
    }
    answer
}

/// The first of a new thread, with every signal still held back: its parent put the mask it shall have
/// into its `Thread`.
pub fn begin_thread(thread: &'static Thread) {
    load_registers(thread);
    let mask = thread.waiting_signal.get().mask;
    let _ = own!(n::RT_SIGPROCMASK, SET, &mask, 0u32, 8u32);
}

// --- Which signals are held back -------------------------------------------------------------------------

/// While a signal of the kernel's waits, all others are held back, and what the program wants held back
/// is kept with the one that waits: its handler's end brings it into force.
pub fn set_mask(thread: &Thread, mask: u64) {
    let mask = mask & !OPEN;
    // From here on none of them can come to wait.
    let _ = own!(n::RT_SIGPROCMASK, SET, &MEANWHILE, 0u32, 8u32);
    if thread.waiting.load(Ordering::Relaxed) & pending::SLOT != 0 {
        let waiting = thread.waiting_signal.get();
        thread.waiting_signal.set(WaitingSignal { mask, ..waiting });
    } else {
        let _ = own!(n::RT_SIGPROCMASK, SET, &mask, 0u32, 8u32);
    }
}

/// `sigprocmask`: answers what was held back until now.
pub fn change_mask(thread: &Thread, how: u32, set: Option<u64>) -> Result<u64, Errno> {
    let believed = thread.believed_held.get();
    let mut before = 0u64;
    let wanted = set.map(|set| set & !OPEN);
    ask!(thread, n::RT_SIGPROCMASK, how, wanted.as_ref(), &mut before, 8u32)?;
    if let Some(set) = set {
        thread.believed_held.set(match how {
            ADD => believed | set & OPEN,
            TAKE_AWAY => believed & !set,
            _ => set & OPEN,
        });
        pending::update(thread);
    }
    Ok(before | believed)
}
