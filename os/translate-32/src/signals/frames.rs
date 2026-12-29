//! The frame of a program's handler: into it, and back.
use core::mem::{offset_of, size_of};
use core::sync::atomic::{AtomicU32, Ordering};

use super::pending;
use super::segment_load::{load_registers, restore_register, segments};
use super::told::info_for_program;
use super::{
    bit, die_of, set_default, set_mask, Action, DEFAULT, HAS_RESTORER, IGNORE, MAY_NEST, ONCE,
    ON_ALTERNATE_STACK, OPEN, SEGV, WITH_INFO,
};
use crate::border::guest;
use crate::border::plain::{bytes_of, Plain};
use crate::border::processor::{self, CODE_SEGMENT, DATA_SEGMENT, LONG_STATE_END, OLD_PART};
use crate::border::thread::{AlternateStack, Thread};
use crate::errno::{Errno, EFAULT, EINVAL};
use crate::layouts::signals::{
    Context32, Frame32, OldFrame32, OldState32, Registers32, SignalInfo64, Stack32,
};
use crate::segments::Register;
use crate::vdso;

// --- Into a handler, and back --------------------------------------------------------------------------------

/// What a frame tells besides the registers.
#[derive(Clone, Copy)]
pub(super) struct About {
    /// The signals held back until now.
    pub(super) held: u64,
    /// What is held back while the handler runs, when that is not the same: a wait's own set.
    pub(super) during: Option<u64>,
    pub(super) error: u32,
    pub(super) trap: u32,
    pub(super) address: u32,
}

impl About {
    pub(super) const NOTHING: About = About { held: 0, during: None, error: 0, trap: 0, address: 0 };
}

/// Builds the frame of the program's handler on its stack and puts the thread's registers at the
/// handler's beginning. Answers the signals to hold back while it runs.
pub(super) fn enter_handler(
    thread: &Thread,
    signal: i32,
    action: Action,
    info: &SignalInfo64,
    about: About,
    state: &[u8],
) -> u64 {
    if action.handler == IGNORE {
        return about.held;
    }
    if !action.has_handler() {
        die_of(thread, signal);
    }
    if action.flags & ONCE != 0 {
        thread.actions.get().slots[signal as usize].handler.store(DEFAULT, Ordering::Release);
        if bit(signal) & OPEN == 0 {
            let _ = set_default(signal, DEFAULT, 0);
        }
    }
    let held = about.held | thread.believed_held.get();
    if build_frame(thread, signal, action, info, About { held, ..about }, state).is_err() {
        return no_frame(thread, signal, about, state);
    }
    let own_bit = if action.flags & MAY_NEST == 0 { bit(signal) } else { 0 };
    let new = about.during.unwrap_or(held) | action.mask | own_bit;
    thread.believed_held.set(new & OPEN);
    pending::update(thread);
    new & !OPEN
}

/// A frame that cannot be built: the program gets the signal for bad memory in its place, and ends if it
/// cannot take that one either.
fn no_frame(thread: &Thread, signal: i32, about: About, state: &[u8]) -> u64 {
    const FROM_THE_KERNEL: i32 = 0x80;
    let action = thread.actions.get().of(SEGV);
    let held = about.held | thread.believed_held.get();
    if signal == SEGV || !action.has_handler() || held & bit(SEGV) != 0 {
        die_of(thread, SEGV);
    }
    let mut info = SignalInfo64::zero();
    (info.signal, info.code) = (SEGV, FROM_THE_KERNEL);
    enter_handler(thread, SEGV, action, &info, about, state)
}

fn build_frame(
    thread: &Thread,
    signal: i32,
    action: Action,
    info: &SignalInfo64,
    about: About,
    state: &[u8],
) -> Result<(), Errno> {
    let r = &thread.registers;
    let alternate = thread.alternate_stack.get();
    let is_on_alternate = alternate.holds(r.esp.get());
    let is_entering = action.flags & ON_ALTERNATE_STACK != 0 && alternate.size != 0 && !is_on_alternate;
    let top = if is_entering { alternate.start.wrapping_add(alternate.size) } else { r.esp.get() };
    let state_at = place_of_state(top, state.len());
    let size = match action.flags & WITH_INFO {
        0 => size_of::<OldFrame32>(),
        _ => size_of::<Frame32>(),
    };
    // So that the handler starts as a called function does: 4 below a multiple of 16.
    let at = (state_at.wrapping_sub(size as u32).wrapping_add(4) & !15).wrapping_sub(4);
    // Nothing is written below the program's own stack for handlers.
    if (is_entering || is_on_alternate) && !alternate.holds(at) {
        return Err(EFAULT);
    }
    write_state(state_at, state)?;
    let segments = segments(thread);
    let registers = Registers32 {
        gs: segments.value(Register::Gs),
        fs: segments.value(Register::Fs),
        es: DATA_SEGMENT as u32,
        ds: DATA_SEGMENT as u32,
        edi: r.edi.get(),
        esi: r.esi.get(),
        ebp: r.ebp.get(),
        esp: r.esp.get(),
        ebx: r.ebx.get(),
        edx: r.edx.get(),
        ecx: r.ecx.get(),
        eax: r.eax.get(),
        trap: about.trap,
        error: about.error,
        eip: r.eip.get(),
        cs: CODE_SEGMENT as u32,
        eflags: r.eflags.get(),
        esp_at_signal: r.esp.get(),
        ss: DATA_SEGMENT as u32,
        state: state_at,
        old_mask: about.held as u32,
        address: about.address,
    };
    let return_to = |usual: &AtomicU32| match action.flags & HAS_RESTORER {
        0 => usual.load(Ordering::Relaxed),
        _ => action.restorer,
    };
    if action.flags & WITH_INFO != 0 {
        let info_at = at.wrapping_add(offset_of!(Frame32, info) as u32);
        let context_at = at.wrapping_add(offset_of!(Frame32, context) as u32);
        let has_long_state = state.len() > size_of::<[u8; 512]>();
        guest::write(
            at,
            &Frame32 {
                return_to: return_to(&vdso::HANDLER_RETURN_WITH_INFO),
                signal,
                info_at,
                context_at,
                info: info_for_program(info),
                context: Context32 {
                    flags: has_long_state as u32,
                    link: 0,
                    stack: stack_for_program(alternate, is_on_alternate),
                    registers,
                    mask: [about.held as u32, (about.held >> 32) as u32],
                },
                // Debuggers know a frame by these bytes; nobody runs them.
                return_code: [0xb8, 173, 0, 0, 0, 0xcd, 0x80, 0],
            },
        )?;
        r.edx.set(info_at);
        r.ecx.set(context_at);
    } else {
        guest::write(
            at,
            &OldFrame32 {
                return_to: return_to(&vdso::HANDLER_RETURN),
                signal,
                registers,
                unused_state: [0; 624],
                upper_mask: (about.held >> 32) as u32,
                return_code: [0x58, 0xb8, 119, 0, 0, 0, 0xcd, 0x80],
                gap: 0,
            },
        )?;
        r.edx.set(0);
        r.ecx.set(0);
    }
    const TRAP_DIRECTION_RESUME: u32 = 0x1_0500;
    r.eax.set(signal as u32);
    r.esp.set(at);
    r.eip.set(action.handler);
    r.eflags.set(r.eflags.get() & !TRAP_DIRECTION_RESUME);
    thread.go_back_whole.set(1);
    Ok(())
}

pub fn stack_for_program(stack: AlternateStack, is_on_it: bool) -> Stack32 {
    const ON_IT: u32 = 1;
    const NONE: u32 = 2;
    let flags = match (stack.size, is_on_it) {
        (0, _) => NONE,
        (_, true) => ON_IT,
        (_, false) => 0,
    };
    Stack32 { start: stack.start, flags, size: stack.size }
}

const _: () = assert!(offset_of!(OldState32, state) == OLD_PART);

fn end_mark_of(length: usize) -> usize {
    if length > 512 {
        size_of::<u32>()
    } else {
        0
    }
}

/// Where the state of the units for sums begins below `top`, with the oldest unit's in its first form
/// before it.
fn place_of_state(top: u32, length: usize) -> u32 {
    let place = top.wrapping_sub((length + end_mark_of(length)) as u32) & !63;
    place.wrapping_sub(OLD_PART as u32)
}

fn write_state(start: u32, state: &[u8]) -> Result<(), Errno> {
    let is_long = end_mark_of(state.len()) != 0;
    let place = start.wrapping_add(OLD_PART as u32);
    let mut old = [0u8; OLD_PART];
    old.copy_from_slice(&bytes_of(&old_form(state))[..OLD_PART]);
    guest::write_bytes(start, &old)?;
    guest::write_bytes(place, state)?;
    if is_long {
        // The kernel's word on the whole length counts the oldest unit's form for a 32-bit program.
        const WHOLE_AT: u32 = 468;
        guest::write(place + WHOLE_AT, &((state.len() + end_mark_of(state.len()) + OLD_PART) as u32))?;
        guest::write(place + state.len() as u32, &LONG_STATE_END)?;
    }
    Ok(())
}

/// The oldest unit's registers as its own instruction writes them, from the later form.
fn old_form(state: &[u8]) -> OldState32 {
    let half = |at: usize| u16::from_le_bytes([state[at], state[at + 1]]) as u32;
    let word = |at: usize| half(at) | half(at + 2) << 16;
    const ONES_ABOVE: u32 = 0xffff_0000;
    let mut old = OldState32::zero();
    old.control = ONES_ABOVE | half(0);
    old.status = ONES_ABOVE | half(2);
    let top = half(2) >> 11 & 7;
    let mut tags = 0;
    for register in 0..8 {
        // The later form has one bit for each register in its place, and the registers in their order.
        let from = 32 + 16 * ((register + 8 - top) % 8) as usize;
        let is_used = state[4] as u32 >> register & 1 != 0;
        tags |= tag_of(is_used, &state[from..from + 10]) << (2 * register);
    }
    old.tags = ONES_ABOVE | tags;
    // The later form, written by a 64-bit instruction, has no segments: the kernel names the flat ones.
    old.last = [word(8), CODE_SEGMENT as u32, word(16), ONES_ABOVE | DATA_SEGMENT as u32];
    for (i, register) in old.registers.iter_mut().enumerate() {
        register.copy_from_slice(&state[32 + 16 * i..][..10]);
    }
    old.status_again = half(2) as u16;
    // 0: what follows is the later form.
    old.magic = 0;
    old
}

/// Two bits on what a register of the oldest unit holds: a number, zero, something special, nothing.
pub(super) fn tag_of(is_used: bool, register: &[u8]) -> u32 {
    let exponent = u16::from_le_bytes([register[8], register[9]]) & 0x7fff;
    let is_zero = register[..8].iter().all(|&byte| byte == 0);
    let has_whole_part = register[7] & 0x80 != 0;
    match (is_used, exponent) {
        (false, _) => 3,
        (true, 0x7fff) => 2,
        (true, 0) if is_zero => 1,
        (true, 0) => 2,
        (true, _) if has_whole_part => 0,
        (true, _) => 2,
    }
}

/// A handler is done (`sigreturn`, and `rt_sigreturn` for one with info): everything is as its frame
/// says, which the handler may have changed.
pub fn leave_handler(thread: &'static Thread, has_info: bool) {
    if read_frame(thread, has_info).is_err() {
        die_of(thread, SEGV);
    }
}

fn read_frame(thread: &Thread, has_info: bool) -> Result<(), Errno> {
    let r = &thread.registers;
    let (from, mask) = if has_info {
        // The handler's return took the first word off the stack.
        let at = r.esp.get().wrapping_sub(offset_of!(Frame32, signal) as u32);
        let context: Context32 = guest::read(at.wrapping_add(offset_of!(Frame32, context) as u32))?;
        let _ = set_alternate_stack(thread, context.stack, context.registers.esp);
        (context.registers, context.mask[0] as u64 | (context.mask[1] as u64) << 32)
    } else {
        // And the way back took the signal's number off too.
        let at = r.esp.get().wrapping_sub(offset_of!(OldFrame32, registers) as u32);
        let registers: Registers32 = guest::read(at.wrapping_add(offset_of!(OldFrame32, registers) as u32))?;
        let upper: u32 = guest::read(at.wrapping_add(offset_of!(OldFrame32, upper_mask) as u32))?;
        (registers, registers.old_mask as u64 | (upper as u64) << 32)
    };
    match from.state {
        0 => processor::fresh_state(thread),
        state => {
            let read = |offset: usize, into: &mut [u8]| {
                guest::read_bytes(state.wrapping_add(offset as u32), into).is_ok()
            };
            if !processor::load_state(thread, read) {
                return Err(EFAULT);
            }
        }
    }
    const MAY_CHANGE: u32 = 0x5_0dd5;
    const ALWAYS: u32 = 0x202;
    r.eax.set(from.eax);
    r.ebx.set(from.ebx);
    r.ecx.set(from.ecx);
    r.edx.set(from.edx);
    r.esi.set(from.esi);
    r.edi.set(from.edi);
    r.ebp.set(from.ebp);
    r.esp.set(from.esp);
    r.eip.set(from.eip);
    // The two that a handler's return leaves as they are.
    const NESTED_AND_ID: u32 = 0x20_4000;
    r.eflags.set(from.eflags & MAY_CHANGE | r.eflags.get() & NESTED_AND_ID | ALWAYS);
    thread.go_back_whole.set(1);
    let mut segments = segments(thread);
    restore_register(&mut segments, Register::Gs, from.gs);
    restore_register(&mut segments, Register::Fs, from.fs);
    thread.segments.set(segments);
    load_registers(thread);
    thread.believed_held.set(mask & OPEN);
    pending::update(thread);
    set_mask(thread, mask);
    Ok(())
}

/// `sigaltstack`'s second half.
pub fn set_alternate_stack(thread: &Thread, stack: Stack32, esp: u32) -> Result<(), Errno> {
    const ON_IT: u32 = 1;
    const NONE: u32 = 2;
    const SMALLEST: u32 = 2048;
    if thread.alternate_stack.get().holds(esp) {
        return Err(crate::errno::EPERM);
    }
    let new = match stack.flags {
        NONE => AlternateStack::default(),
        0 | ON_IT if stack.size < SMALLEST => return Err(crate::errno::ENOMEM),
        0 | ON_IT => AlternateStack { start: stack.start, size: stack.size },
        _ => return Err(EINVAL),
    };
    thread.alternate_stack.set(new);
    Ok(())
}
