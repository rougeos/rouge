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
use core::mem::{offset_of, size_of};
use core::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};

use crate::border::crossing::Doing;
use crate::border::guest;
use crate::border::lock::Lock;
use crate::border::plain::{bytes_of, Plain};
use crate::border::processor::{self, CODE_SEGMENT, DATA_SEGMENT, LONG_STATE, LONG_STATE_END};
use crate::border::signal_entry::{catch, go_back_again, go_on_to_answer, FrameState};
use crate::border::start::give_up;
use crate::border::thread::{AlternateStack, Thread, WaitingSignal, NO_VECTORS};
use crate::errno::{Answer, Errno, ASK_AGAIN, EFAULT, EINVAL};
use crate::layouts::signals::{
    Action64, Context32, Context64, Frame32, OldFrame32, OldState32, Registers32, SignalInfo32, SignalInfo64,
    Stack32,
};
use crate::numbers as n;
use crate::process;
use crate::vdso;
use crate::{ask, own};

pub const SEGV: i32 = 11;
pub const BUS: i32 = 7;
pub const SYS: i32 = 31;
const ILL: i32 = 4;
const TRAP: i32 = 5;
const FPE: i32 = 8;
const KILL: i32 = 9;
const CHLD: i32 = 17;
const STOP: i32 = 19;
const POLL: i32 = 29;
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
        return Ok(0);
    }
    set_default(signal, action.handler, action.flags & (NO_ZOMBIES | NO_STOPS))
}

fn set_default(signal: i32, handler: u32, flags: u32) -> Answer {
    let action = Action64 { handler: handler as u64, flags: flags as u64, restorer: 0, mask: 0 };
    own!(n::RT_SIGACTION, signal, &action, 0u32, 8u32)
}

/// Before the program's first instruction.
pub fn begin() {
    for signal in [SEGV, BUS, SYS] {
        if catch(signal, 0, MEANWHILE).is_err() {
            give_up("signals cannot be caught");
        }
    }
}

/// The first of a new thread, with every signal still held back: its parent put the mask it shall have
/// into its `Thread`.
pub fn begin_thread(thread: &'static Thread) {
    processor::set_gs(thread.gs_base.get());
    processor::set_fs(thread.fs_base.get());
    let mask = thread.waiting_signal.get().mask;
    let _ = own!(n::RT_SIGPROCMASK, SET, &mask, 0u32, 8u32);
}

// --- Which signals are held back -------------------------------------------------------------------------

/// While a signal waits all others are held back, and what the program wants held back is kept with the
/// one that waits: its handler's end brings it into force.
pub fn set_mask(thread: &Thread, mask: u64) {
    let mask = mask & !OPEN;
    if ask!(thread, n::RT_SIGPROCMASK, SET, &mask, 0u32, 8u32) == Err(ASK_AGAIN) {
        let waiting = thread.waiting_signal.get();
        thread.waiting_signal.set(WaitingSignal { mask, ..waiting });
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
    }
    Ok(before | believed)
}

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

// --- The program's segments --------------------------------------------------------------------------------

/// The numbers under which a 32-bit thread finds its three segments, as it writes them into %gs or %fs.
const FIRST_SEGMENT: u32 = 12;
const SEGMENTS: u32 = 3;

/// Which of the three a value of %gs or %fs means.
fn segment_index(value: u32) -> Option<usize> {
    let index = (value >> 3).wrapping_sub(FIRST_SEGMENT);
    (index < SEGMENTS).then_some(index as usize)
}

/// What a frame says of %gs or %fs: the program's own number when its base is one of the three.
fn segment_value(thread: &Thread, base: u32) -> u32 {
    if base == 0 {
        return 0;
    }
    match thread.segments.get().iter().position(|&it| it == base) {
        Some(i) => (FIRST_SEGMENT + i as u32) << 3 | 3,
        None => DATA_SEGMENT as u32,
    }
}

pub fn set_gs(thread: &Thread, base: u32) {
    thread.gs_base.set(base);
    processor::set_gs(base);
}

pub fn set_fs(thread: &Thread, base: u32) {
    thread.fs_base.set(base);
    processor::set_fs(base);
}

/// The program loads %gs or %fs with the number of a segment it was given. No segment stands there, so
/// the processor refuses; the load is done here, with the flat segment and the base beside it.
fn load_segment(thread: &Thread, context: &mut Context64) -> bool {
    let mut code = [0u8; 12];
    let at = context.registers.rip as u32;
    if guest::read_bytes(at, &mut code).is_err() && guest::read_bytes(at, &mut code[..3]).is_err() {
        return false;
    }
    let r = &context.registers;
    let registers = [r.rax, r.rcx, r.rdx, r.rbx, r.rsp, r.rbp, r.rsi, r.rdi].map(|it| it as u32);
    let Some(load) = decode_segment_load(&code, &registers) else {
        return false;
    };
    let value = match load.from {
        From::Value(value) => value,
        From::Memory(address) => match guest::read::<u16>(address) {
            Ok(value) => value as u32,
            Err(_) => return false,
        },
    };
    let Some(index) = segment_index(value & 0xffff) else {
        return false;
    };
    let base = thread.segments.get()[index];
    match load.into_gs {
        true => set_gs(thread, base),
        false => set_fs(thread, base),
    }
    context.registers.rip += load.length as u64;
    if load.is_pop {
        context.registers.rsp += 4;
    }
    true
}

#[derive(Debug, PartialEq, Eq)]
enum From {
    Value(u32),
    Memory(u32),
}

#[derive(Debug, PartialEq, Eq)]
struct SegmentLoad {
    from: From,
    into_gs: bool,
    is_pop: bool,
    length: usize,
}

/// `mov` or `pop` into %gs or %fs; nothing for any other instruction.
fn decode_segment_load(code: &[u8; 12], registers: &[u32; 8]) -> Option<SegmentLoad> {
    const ESP: usize = 4;
    const EBP: usize = 5;
    const FS: u8 = 4;
    const GS: u8 = 5;
    let prefixes = code.iter().take(4).take_while(|it| matches!(it, 0x66 | 0x2e | 0x3e | 0x26)).count();
    let mut at = prefixes;
    let mut byte = || {
        let byte = code.get(at).copied();
        at += 1;
        byte
    };
    match byte()? {
        0x0f => {
            let into_gs = match byte()? {
                0xa1 => false,
                0xa9 => true,
                _ => return None,
            };
            Some(SegmentLoad { from: From::Memory(registers[ESP]), into_gs, is_pop: true, length: at })
        }
        0x8e => {
            let form = byte()?;
            let (mode, which, register) = (form >> 6, form >> 3 & 7, (form & 7) as usize);
            if which != FS && which != GS {
                return None;
            }
            let from = if mode == 3 {
                From::Value(registers[register])
            } else {
                let mut number = |size: usize| {
                    let mut bytes = [0u8; 4];
                    for it in &mut bytes[..size] {
                        *it = byte()?;
                    }
                    Some(u32::from_le_bytes(bytes))
                };
                let mut address = 0u32;
                if register == ESP {
                    let scaled = number(1)?;
                    let (index, base) = ((scaled >> 3 & 7) as usize, (scaled & 7) as usize);
                    if index != ESP {
                        address = registers[index] << (scaled >> 6);
                    }
                    let part = if base == EBP && mode == 0 { number(4)? } else { registers[base] };
                    address = address.wrapping_add(part);
                } else if register == EBP && mode == 0 {
                    address = number(4)?;
                } else {
                    address = registers[register];
                }
                address = match mode {
                    1 => address.wrapping_add_signed(number(1)? as u8 as i8 as i32),
                    2 => address.wrapping_add(number(4)?),
                    _ => address,
                };
                From::Memory(address)
            };
            Some(SegmentLoad { from, into_gs: which == GS, is_pop: false, length: at })
        }
        _ => None,
    }
}

/// The program read %gs and wrote it back. It reads the flat segment's number there, and loading that
/// takes the base away. The base is put back, and the instruction that failed runs again.
fn lost_segment(thread: &Thread) -> bool {
    let (gs, fs) = (thread.gs_base.get(), thread.fs_base.get());
    let is_lost =
        gs != 0 && processor::gs_base() != gs as u64 || fs != 0 && processor::fs_base() != fs as u64;
    if is_lost {
        processor::set_gs(gs);
        processor::set_fs(fs);
    }
    is_lost
}

// --- Into a handler, and back --------------------------------------------------------------------------------

/// What a frame tells besides the registers.
#[derive(Clone, Copy)]
struct About {
    /// The signals held back until now.
    held: u64,
    error: u32,
    trap: u32,
    address: u32,
}

impl About {
    const NOTHING: About = About { held: 0, error: 0, trap: 0, address: 0 };
}

/// Ends the program as this signal does when nobody handles it.
pub fn die_of(thread: &Thread, signal: i32) -> ! {
    process::let_go_of_locks(thread);
    let _ = set_default(signal, DEFAULT, 0);
    let _ = own!(n::RT_SIGPROCMASK, SET, &0u64, 0u32, 8u32);
    let _ = own!(n::TGKILL, process::process_id(), process::thread_id(), signal);
    give_up("still here after a deadly signal")
}

/// Builds the frame of the program's handler on its stack and puts the thread's registers at the
/// handler's beginning. Answers the signals to hold back while it runs.
fn enter_handler(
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
        die_of(thread, SEGV);
    }
    let own_bit = if action.flags & MAY_NEST == 0 { bit(signal) } else { 0 };
    let new = held | action.mask | own_bit;
    thread.believed_held.set(new & OPEN);
    new & !OPEN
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
    let top = if action.flags & ON_ALTERNATE_STACK != 0 && alternate.size != 0 && !is_on_alternate {
        alternate.start.wrapping_add(alternate.size)
    } else {
        r.esp.get()
    };
    let state_at = write_state(top, state)?;
    let registers = Registers32 {
        gs: segment_value(thread, thread.gs_base.get()),
        fs: segment_value(thread, thread.fs_base.get()),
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
    // So that the handler starts as a called function does: 4 below a multiple of 16.
    let place = |size: usize| (state_at.wrapping_sub(size as u32).wrapping_add(4) & !15).wrapping_sub(4);
    let at;
    if action.flags & WITH_INFO != 0 {
        at = place(size_of::<Frame32>());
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
        at = place(size_of::<OldFrame32>());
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

/// The part of `OldState32` before the state as the processor writes it.
const OLD_PART: usize = offset_of!(OldState32, state);

/// Writes the state of the units for sums below `top`, with the oldest unit's in its first form before
/// it; answers where that begins.
fn write_state(top: u32, state: &[u8]) -> Result<u32, Errno> {
    let is_long = state.len() > 512;
    let end_mark = if is_long { size_of::<u32>() } else { 0 };
    let place = top.wrapping_sub((state.len() + end_mark) as u32) & !63;
    let start = place.wrapping_sub(OLD_PART as u32);
    let mut old = [0u8; OLD_PART];
    old.copy_from_slice(&bytes_of(&old_form(state))[..OLD_PART]);
    guest::write_bytes(start, &old)?;
    guest::write_bytes(place, state)?;
    if is_long {
        guest::write(place + state.len() as u32, &LONG_STATE_END)?;
    }
    Ok(start)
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
    old.last = [word(8), half(12) | half(6) << 16, word(16), ONES_ABOVE | half(20)];
    for (i, register) in old.registers.iter_mut().enumerate() {
        register.copy_from_slice(&state[32 + 16 * i..][..10]);
    }
    old.status_again = half(2) as u16;
    // 0: what follows is the later form.
    old.magic = 0;
    old
}

/// Two bits on what a register of the oldest unit holds: a number, zero, something special, nothing.
fn tag_of(is_used: bool, register: &[u8]) -> u32 {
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
            let state = state.wrapping_add(OLD_PART as u32);
            let read = |offset: usize, into: &mut [u8]| {
                guest::read_bytes(state.wrapping_add(offset as u32), into).is_ok()
            };
            if state % 64 != 0 || !processor::load_state(thread, read) {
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
    r.eflags.set(from.eflags & MAY_CHANGE | ALWAYS);
    thread.go_back_whole.set(1);
    if let Some(index) = segment_index(from.gs) {
        set_gs(thread, thread.segments.get()[index]);
    }
    if let Some(index) = segment_index(from.fs) {
        set_fs(thread, thread.segments.get()[index]);
    }
    thread.believed_held.set(mask & OPEN);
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

// --- What is told of a signal ---------------------------------------------------------------------------------

/// Which fields follow the first three, as the kernel decides it.
#[derive(Debug, PartialEq, Eq)]
enum Kind {
    /// Who sent it, and with a value.
    Queued,
    Timer,
    Child,
    /// An address.
    Fault,
    /// A file.
    File,
    /// A request that a filter refused.
    Request,
}

fn kind(signal: i32, code: i32) -> Kind {
    const TIMER: i32 = -2;
    const FILE: i32 = -5;
    const FROM_THE_KERNEL: i32 = 0x80;
    match (code, signal) {
        (TIMER, _) => Kind::Timer,
        (FILE, _) => Kind::File,
        (1..FROM_THE_KERNEL, CHLD) => Kind::Child,
        (1..FROM_THE_KERNEL, ILL | FPE | SEGV | BUS | TRAP) => Kind::Fault,
        (1..FROM_THE_KERNEL, SYS) => Kind::Request,
        (1..FROM_THE_KERNEL, POLL) => Kind::File,
        _ => Kind::Queued,
    }
}

/// In both forms the fields are words here; the 64-bit form has eight bytes for each address and each
/// long number, on a multiple of eight.
pub fn info_for_program(info: &SignalInfo64) -> SignalInfo32 {
    let from = &info.rest;
    let mut rest = [0u32; 29];
    let words: &[u32] = match kind(info.signal, info.code) {
        // Sender, account, value; or timer, missed, value.
        Kind::Queued | Kind::Timer => &[from[0], from[1], from[2]],
        // Child, account, result, and the two times it used.
        Kind::Child => &[from[0], from[1], from[2], from[4], from[6]],
        // Address, how much of it, and the lock on that memory.
        Kind::Fault => &[from[0], from[2], from[4]],
        Kind::File => &[from[0], from[2]],
        Kind::Request => &[from[0], from[2], from[3]],
    };
    rest[..words.len()].copy_from_slice(words);
    SignalInfo32 { signal: info.signal, error: info.error, code: info.code, rest }
}

/// For a signal that the program sends with a value.
pub fn info_from_program(info: &SignalInfo32) -> SignalInfo64 {
    let mut rest = [0u32; 28];
    rest[..3].copy_from_slice(&info.rest[..3]);
    SignalInfo64 { signal: info.signal, error: info.error, code: info.code, gap: 0, rest }
}

/// The state's mark, for the tests.
pub const fn long_state_mark() -> u32 {
    LONG_STATE
}

#[cfg(test)]
mod tests {
    use super::*;

    const REGISTERS: [u32; 8] = [0x10, 0x20, 0x30, 0x40, 0x50, 0x60, 0x70, 0x80];

    fn decoded(code: &[u8]) -> Option<(From, bool, bool, usize)> {
        let mut bytes = [0x90; 12];
        bytes[..code.len()].copy_from_slice(code);
        decode_segment_load(&bytes, &REGISTERS).map(|it| (it.from, it.into_gs, it.is_pop, it.length))
    }

    #[test]
    fn decodes_each_way_to_load_a_segment() {
        // mov %eax, %gs
        assert_eq!(decoded(&[0x8e, 0xe8]), Some((From::Value(0x10), true, false, 2)));
        // mov %bx, %fs, with the prefix for 16 bits
        assert_eq!(decoded(&[0x66, 0x8e, 0xe3]), Some((From::Value(0x40), false, false, 3)));
        // mov (%ecx), %gs
        assert_eq!(decoded(&[0x8e, 0x29]), Some((From::Memory(0x20), true, false, 2)));
        // mov -4(%ebp), %fs
        assert_eq!(decoded(&[0x8e, 0x65, 0xfc]), Some((From::Memory(0x5c), false, false, 3)));
        // mov 0x100(%esp), %gs
        assert_eq!(decoded(&[0x8e, 0xac, 0x24, 0, 1, 0, 0]), Some((From::Memory(0x150), true, false, 7)));
        // mov 8(%eax,%ecx,4), %gs
        assert_eq!(decoded(&[0x8e, 0x6c, 0x88, 8]), Some((From::Memory(0x98), true, false, 4)));
        // mov 0x1234, %gs
        assert_eq!(decoded(&[0x8e, 0x2d, 0x34, 0x12, 0, 0]), Some((From::Memory(0x1234), true, false, 6)));
        // mov 0x10(,%edx,2), %fs
        assert_eq!(decoded(&[0x8e, 0x24, 0x55, 0x10, 0, 0, 0]), Some((From::Memory(0x70), false, false, 7)));
        // pop %gs, pop %fs
        assert_eq!(decoded(&[0x0f, 0xa9]), Some((From::Memory(0x50), true, true, 2)));
        assert_eq!(decoded(&[0x0f, 0xa1]), Some((From::Memory(0x50), false, true, 2)));
    }

    #[test]
    fn leaves_every_other_instruction_alone() {
        assert_eq!(decoded(&[0x8e, 0xd8]), None, "mov %eax, %ds");
        assert_eq!(decoded(&[0xf4]), None, "hlt");
        assert_eq!(decoded(&[0x0f, 0xa2]), None, "cpuid");
        assert_eq!(decoded(&[0x66; 12]), None, "nothing but prefixes");
    }

    #[test]
    fn a_segment_goes_by_its_number() {
        assert_eq!(segment_index(0x63), Some(0));
        assert_eq!(segment_index(0x73), Some(2));
        assert_eq!(segment_index(0x2b), None);
        assert_eq!(segment_index(0), None);
        assert_eq!(segment_index(0x7b), None);
    }

    #[test]
    fn a_signals_fields_depend_on_who_sent_it() {
        assert_eq!(kind(SEGV, 1), Kind::Fault);
        assert_eq!(kind(SEGV, 0), Kind::Queued);
        assert_eq!(kind(SEGV, 0x80), Kind::Queued);
        assert_eq!(kind(CHLD, 1), Kind::Child);
        assert_eq!(kind(10, -2), Kind::Timer);
        assert_eq!(kind(10, -1), Kind::Queued);
    }

    #[test]
    fn a_child_is_told_of_with_its_times() {
        let mut info = SignalInfo64::zero();
        (info.signal, info.code) = (CHLD, 1);
        info.rest[..7].copy_from_slice(&[100, 1000, 5, 0, 7, 0, 9]);
        assert_eq!(info_for_program(&info).rest[..6], [100, 1000, 5, 7, 9, 0]);
    }

    #[test]
    fn the_oldest_unit_tells_what_its_registers_hold() {
        let one = [0, 0, 0, 0, 0, 0, 0, 0x80, 0xff, 0x3f];
        assert_eq!(tag_of(true, &one), 0);
        assert_eq!(tag_of(true, &[0; 10]), 1);
        assert_eq!(tag_of(false, &one), 3);
        let infinite = [0, 0, 0, 0, 0, 0, 0, 0x80, 0xff, 0x7f];
        assert_eq!(tag_of(true, &infinite), 2);
    }

    #[test]
    fn a_change_is_seen_whole() {
        let actions = Actions::new();
        let action = Action { handler: 5, flags: 6, restorer: 7, mask: 8 };
        actions.slots[10].write(action);
        assert_eq!(actions.of(10), action);
        assert_eq!(actions.of(11), Action::DEFAULT);
    }
}
