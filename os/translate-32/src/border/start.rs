//! The translator's own beginning and end: what the kernel left on the stack, the first crossing into
//! the program, and giving up.
use core::arch::asm;
use core::ffi::{c_char, CStr};
use core::mem::size_of;

use super::crossing;
use super::kernel::{self, Clock};
use super::processor;
use super::thread::{Thread, SIGNAL_STACK_SIZE};
use crate::layouts::elf::{Dynamic64, FileHead64, FileSegment64, Symbol64};
use crate::layouts::signals::Stack64;
use crate::numbers as n;
use crate::process::{Program, PROGRAM};

/// The texts of a list that the kernel put on the stack; they stay as long as the program runs.
#[derive(Clone, Copy)]
pub struct Texts {
    first: *const *const c_char,
    count: usize,
}

impl Texts {
    pub fn len(self) -> usize {
        self.count
    }

    pub fn is_empty(self) -> bool {
        self.count == 0
    }

    pub fn get(self, index: usize) -> Option<&'static CStr> {
        // SAFETY: the kernel wrote so many, each a text with its end.
        (index < self.count).then(|| unsafe { CStr::from_ptr(*self.first.add(index)) })
    }

    pub fn iter(self) -> impl Iterator<Item = &'static CStr> {
        (0..self.count).filter_map(move |index| self.get(index))
    }

    /// Without the first ones.
    pub fn after(self, count: usize) -> Texts {
        let count = count.min(self.count);
        // SAFETY: still inside the list, or just behind it.
        Texts { first: unsafe { self.first.add(count) }, count: self.count - count }
    }
}

/// What the kernel told this program at its start.
pub struct Start {
    pub arguments: Texts,
    pub environment: Texts,
    told: [Option<u64>; Start::KINDS],
}

impl Start {
    const KINDS: usize = 64;

    /// One of the numbers it tells a program (the kernel's `AT_…`). 0 is told too: the program's own file
    /// has that number when it was started with its standard input closed.
    pub fn told(&self, kind: usize) -> Option<u64> {
        self.told[kind]
    }
}

/// Called by `_start` with the stack as the kernel left it.
///
/// # Safety
/// Only there.
pub unsafe extern "C" fn begin(stack: *const u64) -> ! {
    // SAFETY: a number, so many texts, 0, the environment's texts, 0, pairs of numbers up to a 0.
    let start = unsafe {
        let count = *stack as usize;
        let arguments = Texts { first: stack.add(1).cast(), count };
        let mut end = stack.add(1 + count + 1);
        let first = end.cast();
        while *end != 0 {
            end = end.add(1);
        }
        let environment = Texts { first, count: end.offset_from(first.cast()) as usize };
        let mut told = [None; Start::KINDS];
        let mut pair = end.add(1);
        while *pair != 0 {
            if (*pair as usize) < Start::KINDS {
                told[*pair as usize] = Some(*pair.add(1));
            }
            pair = pair.add(2);
        }
        Start { arguments, environment, told }
    };
    crate::program::run(start)
}

/// Fills in what stays the same from now on. Only while there is one thread.
pub fn settle(start: &Start, path: [u8; 4096]) {
    const KERNELS_PAGE: usize = 33;
    // SAFETY: the page is the kernel's, and this is before the program's first instruction.
    unsafe { PROGRAM.set(Program { path, clock: find_clock(start.told(KERNELS_PAGE).unwrap_or(0)) }) };
}

/// What a new thread, a child and the first thread must ask for: a stack for signals, and requests handed
/// back.
pub fn arm(thread: &Thread) {
    let stack =
        Stack64 { start: thread.signal_stack() as u64, flags: 0, gap: 0, size: SIGNAL_STACK_SIZE as u64 };
    if kernel::own(n::SIGALTSTACK, &[(&stack).into()]).is_err() {
        give_up("no stack for signals");
    }
    if crossing::catch_requests().is_err() {
        give_up("this kernel cannot hand requests back (Syscall User Dispatch)");
    }
}

/// Into the program, with the registers in its `Thread`.
pub fn go(thread: &'static Thread) -> ! {
    processor::set_data_segments();
    processor::set_gs(0, None);
    // SAFETY: the crossing takes everything from the thread, whose stack it changes to.
    unsafe {
        asm!("mov {thread}, %r15", "jmp *{leave}", thread = in(reg) thread, leave = in(reg) crossing::leave(),
            options(att_syntax, noreturn))
    }
}

/// Says why on the standard error output, and ends the program.
pub fn give_up(why: &str) -> ! {
    const ERRORS: u32 = 2;
    const NOT_STARTED: u32 = 127;
    for part in ["rouge-translate-32: ", why, "\n"] {
        let _ = kernel::own(n::WRITE, &[ERRORS.into(), part.as_bytes().into(), part.len().into()]);
    }
    loop {
        let _ = kernel::own(n::EXIT_GROUP, &[NOT_STARTED.into()]);
    }
}

/// The kernel's page for 64-bit programs is a small library; its clock reads the time without entering the
/// kernel.
///
/// # Safety
/// `page` must be 0 or where the kernel says that page lies.
unsafe fn find_clock(page: u64) -> Option<Clock> {
    const LOAD: u32 = 1;
    const DYNAMIC: u32 = 2;
    const NAMES: u64 = 5;
    const SYMBOLS: u64 = 6;
    if page == 0 {
        return None;
    }
    // SAFETY: the kernel built the page by the rules of such files.
    unsafe {
        let head = &*(page as *const FileHead64);
        let segments = (page + head.segments_at) as *const FileSegment64;
        let segments = core::slice::from_raw_parts(segments, head.segment_count as usize);
        let load = segments.iter().find(|it| it.kind == LOAD)?;
        let moved = page.wrapping_add(load.in_file).wrapping_sub(load.address);
        let dynamic = segments.iter().find(|it| it.kind == DYNAMIC)?;
        let count = dynamic.memory_size as usize / size_of::<Dynamic64>();
        let entries = core::slice::from_raw_parts((page + dynamic.in_file) as *const Dynamic64, count);
        let place = |tag| entries.iter().find(|it| it.tag == tag).map(|it| moved.wrapping_add(it.value));
        let (names, symbols) = (place(NAMES)?, place(SYMBOLS)?);
        // The names follow the symbols, as the linker lays them.
        let count = names.checked_sub(symbols)? as usize / size_of::<Symbol64>();
        let symbols = core::slice::from_raw_parts(symbols as *const Symbol64, count);
        let is_clock = |it: &&Symbol64| {
            it.value != 0
                && CStr::from_ptr((names + it.name as u64) as *const c_char) == c"__vdso_clock_gettime"
        };
        let clock = symbols.iter().find(is_clock)?;
        Some(core::mem::transmute::<usize, Clock>(moved.wrapping_add(clock.value) as usize))
    }
}

/// What only the program itself defines, not its tests: the first instruction, which also puts the
/// addresses right that depend on where the kernel laid the program, and the few functions that the
/// compiler takes for granted.
#[macro_export]
macro_rules! program_start {
    () => {
        core::arch::global_asm!(
            r#"
    .text
    .weak _DYNAMIC
    .hidden _DYNAMIC
    .hidden __ehdr_start
.globl _start
_start:
    xor %ebp, %ebp
    mov %rsp, %rdi
    lea __ehdr_start(%rip), %rsi
    lea _DYNAMIC(%rip), %rdx
    xor %r8d, %r8d
    xor %r9d, %r9d
1:  mov (%rdx), %rax
    test %rax, %rax
    jz 4f
    cmp $7, %rax            # where the list of addresses begins
    jne 2f
    mov 8(%rdx), %r8
    add %rsi, %r8
2:  cmp $8, %rax            # how long it is
    jne 3f
    mov 8(%rdx), %r9
3:  add $16, %rdx
    jmp 1b
4:  add %r8, %r9
5:  cmp %r9, %r8
    jae 6f
    cmpl $8, 8(%r8)         # the one kind there may be: our place added
    jne 7f
    mov (%r8), %rax
    mov 16(%r8), %rcx
    add %rsi, %rcx
    mov %rcx, (%rsi, %rax)
    add $24, %r8
    jmp 5b
6:  and $-16, %rsp
    call {begin}
7:  ud2

# Named by the library for unwinding, which this program does not do.
.globl rust_eh_personality
rust_eh_personality:
    ud2

.globl memcpy
memcpy:
    mov %rdi, %rax
    mov %rdx, %rcx
    rep movsb
    ret
.globl memmove
memmove:
    mov %rdi, %rax
    mov %rdx, %rcx
    mov %rdi, %r8
    sub %rsi, %r8
    cmp %rdx, %r8
    jb 1f
    rep movsb
    ret
1:  lea -1(%rdi, %rdx), %rdi
    lea -1(%rsi, %rdx), %rsi
    std
    rep movsb
    cld
    ret
.globl memset
memset:
    mov %rdi, %r8
    mov %esi, %eax
    mov %rdx, %rcx
    rep stosb
    mov %r8, %rax
    ret
.globl strlen
strlen:
    mov %rdi, %rax
1:  cmpb $0, (%rax)
    je 2f
    inc %rax
    jmp 1b
2:  sub %rdi, %rax
    ret
.globl bcmp
bcmp:
.globl memcmp
memcmp:
    mov %rdx, %rcx
    xor %eax, %eax
    cmp %rcx, %rcx
    repe cmpsb
    je 1f
    movzbl -1(%rdi), %eax
    movzbl -1(%rsi), %ecx
    sub %ecx, %eax
1:  ret
    "#,
            begin = sym $crate::border::start::begin,
            options(att_syntax)
        );
    };
}
