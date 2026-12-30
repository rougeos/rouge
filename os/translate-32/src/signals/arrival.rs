//! Where a signal finds the thread, and what is done then.
use super::frames::{enter_handler, About};
use super::pending::{self, SLOT};
use super::segment_load::{load_segment, lost_segment};
use core::sync::atomic::Ordering;

use super::{
    bit, set_default, set_mask, Action, BUS, CHLD, CONT, DEFAULT, FPE, IGNORE, ILL, MEANWHILE, OPEN, SEGV, SET,
    SYS, TRAP, TSTP, TTIN, TTOU, URG, WINCH,
};
use crate::border::crossing::Doing;
use crate::border::processor::{self, CODE_SEGMENT};
use crate::border::signal_entry::{go_back_again, go_on_to_answer, FrameState};
use crate::border::start::give_up;
use crate::border::thread::{Thread, WaitingSignal, NO_VECTORS};
use crate::layouts::signals::{Context64, SignalInfo64};
use crate::numbers as n;
use crate::own;
use crate::process;

// --- A signal arrives --------------------------------------------------------------------------------------

/// The kernel hands a request back that did not come from the translator's own code.
pub fn is_handed_back(signal: i32, info: &SignalInfo64) -> bool {
    const HANDED_BACK: i32 = 2;
    signal == SYS && info.code == HANDED_BACK
}

/// An address that is not there, or that may not be used so.
pub fn is_fault(signal: i32, info: &SignalInfo64) -> bool {
    const FROM_THE_KERNEL: i32 = 0x80;
    (signal == SEGV || signal == BUS) && (info.code > 0 || info.code == FROM_THE_KERNEL)
}

/// The processor's number for a refused instruction, and what it says when that was `int $0x80` on a
/// kernel whose 32-bit side is off: the number of the entry, times eight, and 2.
const REFUSED_INSTRUCTION: u64 = 13;
const OLD_DOOR_CLOSED: u64 = 0x80 << 3 | 2;
/// The length of `int $0x80`.
const OLD_DOOR: u32 = 2;

/// The kernel holds a signal back while its own entry runs. Before the program's memory is touched, a fault
/// there must come again, or the kernel ends the program in place of going on where the copy gives up.
fn let_faults_through(signal: i32) {
    if signal == SEGV || signal == BUS {
        const UNBLOCK: u32 = 1;
        let _ = own!(n::RT_SIGPROCMASK, UNBLOCK, &(bit(SEGV) | bit(BUS)), 0u32, 8u32);
    }
}

pub fn arrived_in_program(
    thread: &'static Thread,
    signal: i32,
    info: &SignalInfo64,
    context: &mut Context64,
    state: FrameState,
) {
    let r = &mut context.registers;
    let is_refused = signal == SEGV && r.trap == REFUSED_INSTRUCTION;
    let is_closed_door = is_refused && r.error == OLD_DOOR_CLOSED;
    if is_closed_door {
        r.rip += OLD_DOOR as u64;
    }
    if is_closed_door || is_handed_back(signal, info) {
        take_registers(thread, context);
        thread.ask_again_at.set((context.registers.rip as u32).wrapping_sub(OLD_DOOR));
        thread.go_back_whole.set(1);
        go_on_to_answer(thread, context);
        return;
    }
    let_faults_through(signal);
    if is_refused && load_segment(thread, context) || is_fault(signal, info) && lost_segment(thread) {
        return;
    }
    let action = thread.actions.get().of(signal);
    // A fault cannot be held back or ignored.
    let is_forced = info.code > 0 && matches!(signal, SEGV | BUS | ILL | FPE | TRAP);
    if thread.believed_held.get() & bit(signal) != 0 || is_forced && !action.has_handler() {
        die_of(thread, signal);
    }
    if goes_on_without_handler(signal, action) {
        return;
    }
    into_handler(thread, signal, action, info, context, state);
}

/// Changes the kernel's frame so that the entry returns into the program's handler.
fn into_handler(
    thread: &'static Thread,
    signal: i32,
    action: Action,
    info: &SignalInfo64,
    context: &mut Context64,
    state: FrameState,
) {
    take_registers(thread, context);
    let about = About {
        held: context.mask,
        during: None,
        error: context.registers.error as u32,
        trap: context.registers.trap as u32,
        address: context.registers.address as u32,
    };
    context.mask = enter_handler(thread, signal, action, info, about, state.bytes());
    give_registers(thread, context);
    state.clean();
}

pub fn arrived_in_translator(
    thread: &'static Thread,
    signal: i32,
    info: &SignalInfo64,
    context: &mut Context64,
    state: FrameState,
    doing: Doing,
) {
    let is_ours = matches!(signal, SEGV | BUS | SYS | ILL | FPE) && info.code > 0;
    if is_ours {
        give_up("a fault of the translator's own");
    }
    let action = thread.actions.get().of(signal);
    if goes_on_without_handler(signal, action) {
        return;
    }
    if doing == Doing::GoingBack {
        return instead_of_going_back(thread, signal, action, info, context, state);
    }
    thread.waiting_signal.set(WaitingSignal { info: *info, action, mask: context.mask });
    thread.waiting.fetch_or(SLOT, Ordering::Relaxed);
    context.mask = MEANWHILE;
    if let Doing::AboutToAsk(interrupted) = doing {
        context.registers.rip = interrupted as u64;
    }
}

/// All of the program's registers lie in its `Thread`, and its state is in the units already.
fn instead_of_going_back(
    thread: &'static Thread,
    signal: i32,
    action: Action,
    info: &SignalInfo64,
    context: &mut Context64,
    state: FrameState,
) {
    let about = About { held: context.mask, ..About::NOTHING };
    context.mask = enter_handler(thread, signal, action, info, about, state.bytes());
    state.clean();
    thread.vectors.set(NO_VECTORS);
    go_back_again(context);
}

/// One of the three that are never held back, and that somebody sent: not a fault, and no request
/// handed back.
pub fn is_sent(signal: i32, info: &SignalInfo64) -> bool {
    bit(signal) & OPEN != 0 && info.code <= 0
}

/// Such a one, wherever it finds the thread. What the kernel would do with it is done here.
pub fn arrived_sent(
    thread: &'static Thread,
    signal: i32,
    info: &SignalInfo64,
    context: &mut Context64,
    state: FrameState,
    doing: Doing,
) {
    let action = thread.actions.get().of(signal);
    if thread.believed_held.get() & bit(signal) == 0 {
        if goes_on_without_handler(signal, action) {
            return;
        }
        // In the translator it waits, whatever is done with it: the program's end needs locks that this
        // thread may hold just now.
        if context.registers.cs == CODE_SEGMENT {
            let_faults_through(signal);
            return into_handler(thread, signal, action, info, context, state);
        }
        // With one of the kernel's waiting, the mask here is not the program's: this one waits too.
        if doing == Doing::GoingBack && thread.waiting.load(Ordering::Relaxed) & SLOT == 0 {
            let_faults_through(signal);
            return instead_of_going_back(thread, signal, action, info, context, state);
        }
    }
    pending::keep(thread, info);
    if let (Doing::AboutToAsk(interrupted), true) = (doing, thread.waiting.load(Ordering::Relaxed) != 0) {
        context.registers.rip = interrupted as u64;
    }
}

/// The program would go on now, and a signal waits. One is delivered; the crossing asks again.
pub fn deliver_waiting(thread: &'static Thread) {
    let mut before = 0u64;
    let _ = own!(n::RT_SIGPROCMASK, SET, &MEANWHILE, &mut before, 8u32);
    let has_slot = thread.waiting.load(Ordering::Relaxed) & SLOT != 0;
    let slot = thread.waiting_signal.get();
    let held = if has_slot { slot.mask } else { before };
    let kept = pending::take(thread);
    // After a wait with its own set: that set holds while the handler runs, and what was held back before
    // is what its end brings back.
    let during = thread.held_in_wait.take().map(|wait| {
        thread.believed_held.set(wait.before);
        wait.during
    });
    let mask = match kept {
        Some(info) => {
            let action = thread.actions.get().of(info.signal);
            deliver(thread, action, &info, held, during)
        }
        None if has_slot => {
            thread.waiting.fetch_and(!SLOT, Ordering::Relaxed);
            deliver(thread, slot.action, &slot.info, held, during)
        }
        None => held,
    };
    pending::update(thread);
    set_mask(thread, mask);
}

/// Into the handler from the translator; answers what is to be held back from now on.
fn deliver(
    thread: &'static Thread,
    action: Action,
    info: &SignalInfo64,
    held: u64,
    during: Option<u64>,
) -> u64 {
    if goes_on_without_handler(info.signal, action) {
        return held;
    }
    let about = About { held, during, ..About::NOTHING };
    let state = processor::save_state(thread);
    let mask = enter_handler(thread, info.signal, action, info, about, state);
    processor::fresh_state(thread);
    mask
}

/// A signal can arrive for a handler that another thread has just taken away: what the kernel would do
/// with it then. True when the program goes on.
fn goes_on_without_handler(signal: i32, action: Action) -> bool {
    match (action.handler, signal) {
        (IGNORE, _) | (DEFAULT, CHLD | CONT | URG | WINCH) => true,
        // The kernel stops the program as soon as the signal is let through again.
        (DEFAULT, TSTP | TTIN | TTOU) => {
            let _ = own!(n::TGKILL, process::process_id(), process::thread_id(), signal);
            true
        }
        _ => false,
    }
}

fn take_registers(thread: &Thread, context: &Context64) {
    let (to, from) = (&thread.registers, &context.registers);
    to.eax.set(from.rax as u32);
    to.ebx.set(from.rbx as u32);
    to.ecx.set(from.rcx as u32);
    to.edx.set(from.rdx as u32);
    to.esi.set(from.rsi as u32);
    to.edi.set(from.rdi as u32);
    to.ebp.set(from.rbp as u32);
    to.esp.set(from.rsp as u32);
    to.eip.set(from.rip as u32);
    to.eflags.set(from.flags as u32);
}

/// Those that a handler starts with.
fn give_registers(thread: &Thread, context: &mut Context64) {
    let (from, to) = (&thread.registers, &mut context.registers);
    to.rax = from.eax.get() as u64;
    to.rcx = from.ecx.get() as u64;
    to.rdx = from.edx.get() as u64;
    to.rsp = from.esp.get() as u64;
    to.rip = from.eip.get() as u64;
    to.flags = from.eflags.get() as u64;
}

/// Ends the program as this signal does when nobody handles it.
pub fn die_of(thread: &Thread, signal: i32) -> ! {
    process::let_go_of_locks(thread);
    let _ = set_default(signal, DEFAULT, 0);
    let _ = own!(n::RT_SIGPROCMASK, SET, &0u64, 0u32, 8u32);
    let _ = own!(n::TGKILL, process::process_id(), process::thread_id(), signal);
    give_up("still here after a deadly signal")
}
