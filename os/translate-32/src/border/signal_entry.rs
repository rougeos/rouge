//! Where a signal arrives: the kernel's frame is lent to signals.rs, which decides.
use core::sync::atomic::Ordering;

use super::crossing::{self, doing, Doing};
use super::kernel::{self, Arg};
use super::plain::Plain;
use super::processor::{self, CODE_SEGMENT};
use super::thread::Thread;
use crate::errno::{Answer, Errno};
use crate::layouts::signals::{Context64, SignalInfo64};
use crate::numbers as n;
use crate::signals;

/// The state of the units for sums in the kernel's frame, which it loads again when the entry returns.
pub struct FrameState(u64);

impl FrameState {
    /// Its bytes as they were when the signal came, without the end mark. Empty when there is none.
    pub fn bytes(&self) -> &[u8] {
        if self.0 == 0 {
            return &[];
        }
        // SAFETY: the kernel wrote it, as long as it says itself.
        unsafe {
            let length = processor::length_of(&*(self.0 as *const [u8; 512]));
            core::slice::from_raw_parts(self.0 as *const u8, length)
        }
    }

    /// As a program starts with it.
    pub fn clean(&self) {
        // SAFETY: the frame is on this thread's stack until the entry returns.
        unsafe { processor::clean_in_frame(self.0) }
    }
}

/// Called by the crossing. `stack` is an address on the stack it runs on.
pub(super) extern "C" fn signal_arrived(
    signal: i32,
    info: *const SignalInfo64,
    context: *mut Context64,
    stack: usize,
) {
    // SAFETY: the kernel gives both, and the stack is the one in the thread's region.
    let (thread, info, context) = unsafe { (Thread::from_stack(stack), &*info, &mut *context) };
    let state = FrameState(context.registers.state);
    const STEPS: u64 = 0x100;
    if signal == signals::TRAP && info.code > 0 && context.registers.cs != CODE_SEGMENT {
        // The program's flag to stop after each instruction came with it into our own code.
        context.registers.flags &= !STEPS;
        thread.stepped.store(STEPS as u32, Ordering::Relaxed);
        return;
    }
    if signals::is_sent(signal, info) {
        let at = doing(context.registers.rip as usize);
        return signals::arrived_sent(thread, signal, info, context, state, at);
    }
    if context.registers.cs == CODE_SEGMENT {
        return signals::arrived_in_program(thread, signal, info, context, state);
    }
    if signals::is_handed_back(signal, info) {
        // The kernel's own page asked, in 64-bit code (`kernel::read_clock`): ask in its place.
        let r = &mut context.registers;
        let args = [r.rdi, r.rsi, r.rdx, r.r10, r.r8, r.r9].map(Arg);
        r.rax = match kernel::own(r.rax as u16, &args) {
            Ok(value) => value as u64,
            Err(Errno(error)) => -(error as i64) as u64,
        };
        return;
    }
    let at = doing(context.registers.rip as usize);
    if let (Doing::Copying(failed), true) = (&at, signals::is_fault(signal, info)) {
        context.registers.rip = *failed as u64;
        return;
    }
    signals::arrived_in_translator(thread, signal, info, context, state, at);
}

/// Called by the crossing back to the program when a signal waits.
pub(super) extern "C" fn deliver_waiting(thread: &'static Thread) {
    signals::deliver_waiting(thread);
}

/// Has the kernel bring this signal here.
pub fn catch(signal: i32, flags: u64, mask: u64) -> Answer {
    const WITH_INFO: u64 = 4;
    const RESTORER: u64 = 0x0400_0000;
    const ON_OWN_STACK: u64 = 0x0800_0000;
    const MAY_NEST: u64 = 0x4000_0000;
    // The entry touches the program's memory, and a fault there must reach it again, or the kernel ends
    // the program in place of going on where the copy gives up.
    let nests = if signal == signals::SEGV || signal == signals::BUS { MAY_NEST } else { 0 };
    let action = crate::layouts::signals::Action64 {
        handler: crossing::signal() as u64,
        flags: flags | nests | WITH_INFO | RESTORER | ON_OWN_STACK,
        restorer: crossing::signal_return() as u64,
        mask,
    };
    kernel::own(n::RT_SIGACTION, &[signal.into(), (&action).into(), 0u32.into(), 8u32.into()])
}

/// The rest of a request that the program made: the registers in the kernel's frame are changed so that
/// the entry returns into the crossing that answers it.
pub fn go_on_to_answer(thread: &Thread, context: &mut Context64) {
    // Stopping after each instruction, the direction of copies, nesting and alignment checks.
    const NOT_FOR_US: u64 = 0x4_4500;
    let r = &mut context.registers;
    r.cs = LONG_CODE_SEGMENT;
    r.rip = crossing::after_trap() as u64;
    r.r15 = thread.address().address();
    r.flags &= !NOT_FOR_US;
}

/// The program's registers are changed in its `Thread`: put them back from the beginning.
pub fn go_back_again(context: &mut Context64) {
    context.registers.rip = crossing::leave() as u64;
}

const LONG_CODE_SEGMENT: u16 = 0x33;

/// An empty note on a signal.
pub fn no_info() -> SignalInfo64 {
    SignalInfo64::zero()
}
