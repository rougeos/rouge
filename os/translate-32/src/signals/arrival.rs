//! Where a signal finds the thread, and what is done then.
use super::frames::{enter_handler, About};
use super::segment_load::{load_segment, lost_segment};
use core::sync::atomic::Ordering;

use super::{set_default, set_mask, BUS, DEFAULT, FPE, IGNORE, ILL, MEANWHILE, SEGV, SET, SYS};
use crate::border::crossing::Doing;
use crate::border::processor::{self};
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
    if is_refused && load_segment(thread, context) || is_fault(signal, info) && lost_segment(thread) {
        return;
    }
    let action = thread.actions.get().of(signal);
    if !action.has_handler() {
        // Only the three that are always caught come here without a handler.
        die_of(thread, signal);
    }
    take_registers(thread, context);
    let about = About {
        held: context.mask,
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
    const FROM_THE_KERNEL: i32 = 0x80;
    let is_ours =
        matches!(signal, SEGV | BUS | SYS | ILL | FPE) && info.code > 0 && info.code != FROM_THE_KERNEL;
    if is_ours {
        give_up("a fault of the translator's own");
    }
    let action = thread.actions.get().of(signal);
    if doing == Doing::GoingBack {
        // All of the program's registers lie in its `Thread`, and its state is in the units already.
        let about = About { held: context.mask, ..About::NOTHING };
        context.mask = enter_handler(thread, signal, action, info, about, state.bytes());
        state.clean();
        thread.vectors.set(NO_VECTORS);
        go_back_again(context);
        return;
    }
    thread.waiting_signal.set(WaitingSignal { info: *info, action, mask: context.mask });
    thread.waiting.store(signal, Ordering::Relaxed);
    context.mask = MEANWHILE;
    if let Doing::AboutToAsk(interrupted) = doing {
        context.registers.rip = interrupted as u64;
    }
}

/// The program would go on now, and a signal waits.
pub fn deliver_waiting(thread: &'static Thread) {
    let WaitingSignal { info, action, mask } = thread.waiting_signal.get();
    let signal = thread.waiting.swap(0, Ordering::Relaxed);
    if action.handler == IGNORE {
        return set_mask(thread, mask);
    }
    let about = About { held: mask, ..About::NOTHING };
    let state = processor::save_state(thread);
    let mask = enter_handler(thread, signal, action, &info, about, state);
    processor::fresh_state(thread);
    let _ = own!(n::RT_SIGPROCMASK, SET, &mask, 0u32, 8u32);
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
