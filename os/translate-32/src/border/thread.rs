//! What the translator keeps for each thread of the program, and the stacks it works on.
//!
//! Both lie in one region aligned to its size, so that a signal's entry finds the thread from the stack
//! it runs on:
//!
//! | from | what |
//! | --- | --- |
//! | 0 | `Thread` |
//! | `SIGNAL_STACK` | the stack for signals, with a page below it that nothing may touch |
//! | `WORK_STACK` | the stack for requests, with such a page too |
use core::cell::{Cell, UnsafeCell};
use core::mem::{offset_of, size_of};
use core::sync::atomic::{AtomicI32, AtomicU32, AtomicU8};

use super::kernel::{self, Arg};
use super::plain::Plain;
use super::processor::StateBuffer;
use super::scratch::Scratch;
use crate::errno::{Errno, ENOMEM};
use crate::layouts::signals::SignalInfo64;
use crate::numbers as n;
use crate::segments::Segments;
use crate::signals::{Action, Actions};

pub const REGION: usize = 256 * 1024;
const PAGE: usize = 4096;
const SIGNAL_STACK: usize = 0x5000;
pub const SIGNAL_STACK_SIZE: usize = 0x10000;
const WORK_STACK: usize = SIGNAL_STACK + SIGNAL_STACK_SIZE + PAGE;
/// Where a request's work begins, a multiple of 16.
pub const WORK_STACK_TOP: usize = REGION - 64;

const _: () = assert!(size_of::<Thread>() <= SIGNAL_STACK - PAGE);

/// The program's registers while the translator works. The order is the crossings' (crossing.rs reads the
/// offsets from here), and `eip` and `cs` lie side by side for the jump back.
#[repr(C)]
#[derive(Default)]
pub struct Registers {
    pub eax: Cell<u32>,
    pub ebx: Cell<u32>,
    pub ecx: Cell<u32>,
    pub edx: Cell<u32>,
    pub esi: Cell<u32>,
    pub edi: Cell<u32>,
    pub ebp: Cell<u32>,
    pub esp: Cell<u32>,
    pub eip: Cell<u32>,
    pub cs: Cell<u32>,
    pub eflags: Cell<u32>,
}

impl Registers {
    pub fn copy_from(&self, other: &Registers) {
        self.eax.set(other.eax.get());
        self.ebx.set(other.ebx.get());
        self.ecx.set(other.ecx.get());
        self.edx.set(other.edx.get());
        self.esi.set(other.esi.get());
        self.edi.set(other.edi.get());
        self.ebp.set(other.ebp.get());
        self.esp.set(other.esp.get());
        self.eip.set(other.eip.get());
        self.cs.set(other.cs.get());
        self.eflags.set(other.eflags.get());
    }
}

/// The eight registers for sums that 32-bit code can see. Code of ours uses them, so they are put aside.
#[repr(C, align(16))]
#[derive(Clone, Copy)]
pub struct VectorRegisters(pub [[u64; 2]; 8]);

pub const NO_VECTORS: VectorRegisters = VectorRegisters([[0; 2]; 8]);

/// A signal that came while the translator worked for the program.
#[derive(Clone, Copy)]
pub struct WaitingSignal {
    pub info: SignalInfo64,
    /// The program's handler as it was when the signal came.
    pub action: Action,
    /// The signals the program held back at that moment; the handler's end brings them back.
    pub mask: u64,
}

/// What the program holds back during a wait with a set of its own, when a handler is to run for it.
#[derive(Clone, Copy)]
pub struct HeldInWait {
    /// The wait's set.
    pub during: u64,
    /// Of the signals that are never held back: those the program held back before the wait.
    pub before: u64,
}

/// The program's own stack for handlers (`sigaltstack`).
#[derive(Clone, Copy, Default)]
pub struct AlternateStack {
    pub start: u32,
    pub size: u32,
}

impl AlternateStack {
    pub fn holds(self, esp: u32) -> bool {
        // As the kernel counts it: the highest address is on the stack, the lowest is not.
        esp.wrapping_sub(self.start).wrapping_sub(1) < self.size
    }
}

#[repr(C, align(64))]
pub struct Thread {
    pub registers: Registers,
    /// Not 0: a signal is to be delivered before the program goes on; its bits say which
    /// (`signals/pending.rs`). The signal's entry writes it at any moment.
    pub waiting: AtomicI32,
    /// Where the program asks again, when a signal comes before its request is made.
    pub ask_again_at: Cell<u32>,
    /// Not 0: go back with all registers and flags, not by the short way.
    pub go_back_whole: Cell<u32>,
    pub vectors: Cell<VectorRegisters>,
    pub waiting_signal: Cell<WaitingSignal>,
    /// Signals that were sent and that the translator keeps itself, and what was told of each.
    pub kept: AtomicU8,
    pub kept_info: [Cell<SignalInfo64>; 3],
    pub actions: Cell<&'static Actions>,
    pub segments: Cell<Segments>,
    pub alternate_stack: Cell<AlternateStack>,
    /// The signals the program believes it holds back, of those that never are (`signals::OPEN`).
    pub believed_held: Cell<u64>,
    pub robust_list: Cell<u32>,
    pub held_in_wait: Cell<Option<HeldInWait>>,
    /// The flag that has the processor stop after each instruction, when it was taken away in the
    /// translator's own code; the next request by the page gives it back.
    pub stepped: AtomicU32,
    /// Made by `vfork`: the parent waits, and gives the region back.
    pub parent_frees: Cell<bool>,
    /// What a child that shares the memory could not give back before it became another program.
    pub left_behind: Cell<Option<Scratch>>,
    pub state_buffer: UnsafeCell<StateBuffer>,
    /// The handlers of a child that shares the memory but not the handlers.
    own_actions: Actions,
}

/// The offsets the crossings use.
pub mod offsets {
    use super::*;
    pub const EAX: usize = offset_of!(Thread, registers.eax);
    pub const EBX: usize = offset_of!(Thread, registers.ebx);
    pub const ECX: usize = offset_of!(Thread, registers.ecx);
    pub const EDX: usize = offset_of!(Thread, registers.edx);
    pub const ESI: usize = offset_of!(Thread, registers.esi);
    pub const EDI: usize = offset_of!(Thread, registers.edi);
    pub const EBP: usize = offset_of!(Thread, registers.ebp);
    pub const ESP: usize = offset_of!(Thread, registers.esp);
    pub const EIP: usize = offset_of!(Thread, registers.eip);
    pub const EFLAGS: usize = offset_of!(Thread, registers.eflags);
    pub const WAITING: usize = offset_of!(Thread, waiting);
    pub const ASK_AGAIN_AT: usize = offset_of!(Thread, ask_again_at);
    pub const GO_BACK_WHOLE: usize = offset_of!(Thread, go_back_whole);
    pub const VECTORS: usize = offset_of!(Thread, vectors);
    pub const STEPPED: usize = offset_of!(Thread, stepped);
    const _: () = assert!(offset_of!(Thread, registers.cs) == EIP + 4);
    const _: () = assert!(VECTORS.is_multiple_of(16));
}

impl Thread {
    /// A region with a new thread in it. It lies above the program's 4 GB.
    pub fn new(actions: &'static Actions) -> Result<&'static Thread, Errno> {
        const READ_WRITE: u32 = 3;
        const PRIVATE_ANONYMOUS: u32 = 0x22;
        let mapped = kernel::own(
            n::MMAP,
            &[0u32.into(), (2 * REGION).into(), READ_WRITE.into(), PRIVATE_ANONYMOUS.into(), (-1i32).into()],
        )? as usize;
        let start = (mapped + REGION - 1) & !(REGION - 1);
        let unmap = |from: usize, size: usize| {
            if size > 0 {
                let _ = kernel::own(n::MUNMAP, &[from.into(), size.into()]);
            }
        };
        unmap(mapped, start - mapped);
        unmap(start + REGION, mapped + REGION - start);
        for below in [SIGNAL_STACK, WORK_STACK] {
            if kernel::own(n::MPROTECT, &[(start + below - PAGE).into(), PAGE.into(), 0u32.into()]).is_err() {
                unmap(start, REGION);
                return Err(ENOMEM);
            }
        }
        let thread = start as *mut Thread;
        // SAFETY: fresh memory, aligned to the region and larger than a thread; written before it is lent.
        unsafe {
            thread.write(Thread {
                registers: Registers::default(),
                waiting: AtomicI32::new(0),
                ask_again_at: Cell::new(0),
                go_back_whole: Cell::new(1),
                vectors: Cell::new(NO_VECTORS),
                waiting_signal: Cell::new(WaitingSignal {
                    info: SignalInfo64::zero(),
                    action: Action::DEFAULT,
                    mask: 0,
                }),
                kept: AtomicU8::new(0),
                kept_info: [(); 3].map(|()| Cell::new(SignalInfo64::zero())),
                actions: Cell::new(actions),
                segments: Cell::new(Segments::NONE),
                alternate_stack: Cell::new(AlternateStack::default()),
                believed_held: Cell::new(0),
                robust_list: Cell::new(0),
                held_in_wait: Cell::new(None),
                stepped: AtomicU32::new(0),
                parent_frees: Cell::new(false),
                left_behind: Cell::new(None),
                state_buffer: UnsafeCell::new(StateBuffer::new()),
                own_actions: Actions::new(),
            });
            Ok(&*thread)
        }
    }

    /// The handlers kept in this thread's own region, for a child that does not share its parent's.
    pub fn use_own_actions(&'static self) -> &'static Actions {
        self.actions.set(&self.own_actions);
        &self.own_actions
    }

    pub fn address(&self) -> Arg {
        (self as *const Thread as usize).into()
    }

    pub fn signal_stack(&self) -> usize {
        self as *const Thread as usize + SIGNAL_STACK
    }

    /// The thread whose stack for signals this address is in.
    ///
    /// # Safety
    /// The address must be in a region that `new` made.
    pub unsafe fn from_stack(address: usize) -> &'static Thread {
        unsafe { &*((address & !(REGION - 1)) as *const Thread) }
    }

    /// Gives a region back that was never run on, or whose thread has ended.
    ///
    /// # Safety
    /// Nobody may use the thread again.
    pub unsafe fn free(&'static self) {
        let _ = kernel::own(n::MUNMAP, &[self.address(), REGION.into()]);
    }
}
