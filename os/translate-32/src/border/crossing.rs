//! The crossings between the program's 32-bit code and ours, and the requests that need their exact
//! instructions known. This is all the assembly there is, with the processor's few in processor.rs.
//!
//! While the program runs, %r15 holds its `Thread`: 32-bit code can neither read nor change it.
//!
//! Three stretches have names, because a signal's entry must know whether it broke into one
//! (signal_entry.rs):
//!
//! - `go_back` .. `go_back_end`: the program's registers all lie in its `Thread`, and are being put back;
//! - `ask_check` .. `ask_syscall`: the request on the program's behalf is not made yet;
//! - `copy` .. `copy_failed`: the program's memory is touched, at an address it chose.
use core::arch::global_asm;

use super::signal_entry::{deliver_waiting, signal_arrived};
use super::thread::{offsets::*, Thread, REGION, WORK_STACK_TOP};
use crate::border::kernel::Arg;
use crate::errno::{Errno, ASK_AGAIN, EFAULT};
use crate::numbers as n;

extern "C" {
    fn translate32_from_program();
    fn translate32_after_trap();
    fn translate32_leave();
    fn translate32_go_back();
    fn translate32_go_back_end();
    fn translate32_ask(request: *const [u64; 7], thread: u64) -> i64;
    fn translate32_ask_check();
    fn translate32_ask_syscall();
    fn translate32_ask_interrupted();
    fn translate32_copy(to: u64, from: u64, count: u64) -> u32;
    fn translate32_copy_failed();
    fn translate32_exchange(word: u64, old: u32, new: u32, seen: *mut u32) -> u32;
    fn translate32_signal();
    fn translate32_signal_return();
    fn translate32_clone(flags: u64, child: u64, parent_id: u64, child_id: u64) -> i64;
    fn translate32_end_thread(region: u64, code: u64, size: u64) -> !;
}

extern "C" {
    /// Given by the linker: where the program begins, and where its code ends.
    static __executable_start: u8;
    static _etext: u8;
}

/// Where the crossings lie.
pub fn from_program() -> usize {
    translate32_from_program as *const () as usize
}
pub fn after_trap() -> usize {
    translate32_after_trap as *const () as usize
}
pub fn leave() -> usize {
    translate32_leave as *const () as usize
}
pub fn signal() -> usize {
    translate32_signal as *const () as usize
}
pub fn signal_return() -> usize {
    translate32_signal_return as *const () as usize
}

/// What the instruction at this address was doing.
#[derive(Debug, PartialEq, Eq)]
pub enum Doing {
    GoingBack,
    /// A request for the program that is not made yet: go on here instead, and it answers `ASK_AGAIN`.
    AboutToAsk(usize),
    /// Touching the program's memory: go on here instead, and it answers `EFAULT`.
    Copying(usize),
    Other,
}

pub fn doing(at: usize) -> Doing {
    let address = |f: unsafe extern "C" fn()| f as *const () as usize;
    if (address(translate32_go_back)..address(translate32_go_back_end)).contains(&at) {
        Doing::GoingBack
    } else if (address(translate32_ask_check)..=address(translate32_ask_syscall)).contains(&at) {
        Doing::AboutToAsk(address(translate32_ask_interrupted))
    } else if (translate32_copy as *const () as usize..address(translate32_copy_failed)).contains(&at) {
        Doing::Copying(address(translate32_copy_failed))
    } else {
        Doing::Other
    }
}

/// A request on the program's behalf. A signal that comes before it is made stops it (`ASK_AGAIN`);
/// one that comes later breaks it off as it would the program's own.
pub fn ask(thread: &Thread, request: &[u64; 7]) -> i64 {
    // SAFETY: what the kernel may write to is the caller's matter (kernel.rs, `Arg`).
    unsafe { translate32_ask(request, thread.address().address()) }
}

pub const INTERRUPTED: i64 = -(ASK_AGAIN.0 as i64);

/// Copies between the program's memory and ours.
///
/// # Safety
/// The side that is ours must be valid for `count` bytes.
pub unsafe fn copy(to: u64, from: u64, count: usize) -> Result<(), Errno> {
    match unsafe { translate32_copy(to, from, count as u64) } {
        0 => Ok(()),
        _ => Err(EFAULT),
    }
}

/// Changes a word of the program's from `old` to `new` in one step; answers what stood there.
pub fn exchange(word: u32, old: u32, new: u32) -> Result<u32, Errno> {
    let mut seen = 0;
    // SAFETY: the word is in the program's memory, and a fault there is caught.
    match unsafe { translate32_exchange(word as u64, old, new, &mut seen) } {
        0 => Ok(seen),
        _ => Err(EFAULT),
    }
}

/// The parent goes on only when the child has ended or become another program.
pub const PARENT_WAITS: u32 = 0x4000;

/// Starts a thread, or a child that shares the memory: it goes to the program with `child`'s registers.
/// Answers its number, or an error below 0. The child gives its region back itself, but for one that the
/// parent waits for.
pub fn clone(flags: u32, child: &'static Thread, parent_id: u32, child_id: u32) -> i64 {
    // SAFETY: the child runs on stacks of its own, in `child`'s region.
    let id = unsafe {
        translate32_clone(flags as u64, child.address().address(), parent_id as u64, child_id as u64)
    };
    if id < 0 || flags & PARENT_WAITS != 0 {
        drop(child.left_behind.take());
        // SAFETY: it never ran, or it runs no more: nobody uses it.
        unsafe { child.free() };
    }
    id
}

/// Gives the thread's region back, the stack it stands on included, and ends the thread.
pub fn end_thread(thread: &'static Thread, code: u32) -> ! {
    // SAFETY: nothing runs on the region after this, and signals are shut out by the caller.
    unsafe { translate32_end_thread(thread as *const Thread as u64, code as u64, REGION as u64) }
}

/// Has the kernel hand every request back that is not made by an instruction of the translator's own: it
/// comes as a signal, and is never carried out. A thread and a child do not inherit it.
pub fn catch_requests() -> Result<(), Errno> {
    const PR_SET_SYSCALL_USER_DISPATCH: u32 = 59;
    const EXCLUDE_THIS_RANGE: u32 = 1;
    let start = &raw const __executable_start as usize;
    let end = &raw const _etext as usize;
    super::kernel::own(
        n::PRCTL,
        &[
            Arg::from(PR_SET_SYSCALL_USER_DISPATCH),
            EXCLUDE_THIS_RANGE.into(),
            start.into(),
            (end - start).into(),
            0u32.into(),
        ],
    )
    .map(|_| ())
}

/// Called with the program's registers in its `Thread`; what it leaves there is what the program goes on
/// with.
extern "C" fn answer_request(thread: &'static Thread) {
    crate::requests::answer(thread);
}

/// The first of a new thread: what it did not inherit.
extern "C" fn begin_thread(thread: &'static Thread) {
    super::start::arm(thread);
    crate::signals::begin_thread(thread);
}

/// The flags that the short way back would not give the program: stopping after each instruction, the
/// direction of copies, nesting, alignment checks, and the one that tells the processor's kind.
const FLAGS_TO_GIVE_BACK: u32 = 0x24_4500;

global_asm!(
    r#"
    .text
    .balign 16

# From the page that stands in for the kernel's, already in 64-bit mode (vdso.rs).
.globl translate32_from_program
translate32_from_program:
    mov %eax, {eax}(%r15)
    mov %ebx, {ebx}(%r15)
    mov %ecx, {ecx}(%r15)
    mov %edx, {edx}(%r15)
    mov %esi, {esi}(%r15)
    mov %edi, {edi}(%r15)
    mov %ebp, {ebp}(%r15)
    mov %esp, {esp}(%r15)
# The program's flags are kept, and our own code starts with clean ones: it would otherwise stop after
# each instruction, or fault at its first address that is not aligned.
    lea {work_stack_top}(%r15), %rsp
    pushfq
    pop %rax
    or {stepped}(%r15), %eax
    movl $0, {stepped}(%r15)
    mov %eax, {eflags}(%r15)
    pushq $0x202
    popfq
    and ${flags_to_give_back}, %eax
    mov %eax, {go_back_whole}(%r15)
    mov {vdso_return}(%rip), %eax
    mov %eax, {eip}(%r15)
    mov {vdso_start}(%rip), %eax
    mov %eax, {ask_again_at}(%r15)

# From the entry of a signal that handed a request back: the registers lie in the thread already.
.globl translate32_after_trap
translate32_after_trap:
    lea {work_stack_top}(%r15), %rsp
    cld
    movaps %xmm0, {vectors}(%r15)
    movaps %xmm1, {vectors}+0x10(%r15)
    movaps %xmm2, {vectors}+0x20(%r15)
    movaps %xmm3, {vectors}+0x30(%r15)
    movaps %xmm4, {vectors}+0x40(%r15)
    movaps %xmm5, {vectors}+0x50(%r15)
    movaps %xmm6, {vectors}+0x60(%r15)
    movaps %xmm7, {vectors}+0x70(%r15)
    mov %r15, %rdi
    call {answer_request}

# Back to the program, with what its thread holds.
.globl translate32_leave
translate32_leave:
    lea {work_stack_top}(%r15), %rsp
    movaps {vectors}(%r15), %xmm0
    movaps {vectors}+0x10(%r15), %xmm1
    movaps {vectors}+0x20(%r15), %xmm2
    movaps {vectors}+0x30(%r15), %xmm3
    movaps {vectors}+0x40(%r15), %xmm4
    movaps {vectors}+0x50(%r15), %xmm5
    movaps {vectors}+0x60(%r15), %xmm6
    movaps {vectors}+0x70(%r15), %xmm7
.globl translate32_go_back
translate32_go_back:
    cmpl $0, {waiting}(%r15)
    jne 9f
    cmpl $0, {go_back_whole}(%r15)
    jne 2f
# The comparisons above changed the program's flags; a request leaves them as they were.
# Overflow comes back by an addition, the other five by `sahf`; `popfq` would cost much more.
    mov {eflags}(%r15), %eax
    mov %eax, %ecx
    shr $11, %eax
    and $1, %al
    mov %cl, %ah
    add $0x7f, %al
    sahf
    mov {ebx}(%r15), %ebx
    mov {ecx}(%r15), %ecx
    mov {edx}(%r15), %edx
    mov {esi}(%r15), %esi
    mov {edi}(%r15), %edi
    mov {ebp}(%r15), %ebp
    mov {eax}(%r15), %eax
    mov {esp}(%r15), %esp
    ljmpl *{eip}(%r15)
2:  mov {ebx}(%r15), %ebx
    mov {ecx}(%r15), %ecx
    mov {edx}(%r15), %edx
    mov {esi}(%r15), %esi
    mov {edi}(%r15), %edi
    mov {ebp}(%r15), %ebp
    pushq ${data_segment}
    mov {esp}(%r15), %eax
    push %rax
    mov {eflags}(%r15), %eax
    push %rax
    pushq ${code_segment}
    mov {eip}(%r15), %eax
    push %rax
    mov {eax}(%r15), %eax
    iretq
.globl translate32_go_back_end
translate32_go_back_end:
9:  mov %r15, %rdi
    call {deliver_waiting}
    jmp translate32_leave

# (request: seven numbers, thread) -> answer
.globl translate32_ask
translate32_ask:
.globl translate32_ask_check
translate32_ask_check:
    cmpl $0, {waiting}(%rsi)
    jne translate32_ask_interrupted
    mov (%rdi), %rax
    mov 16(%rdi), %rsi
    mov 24(%rdi), %rdx
    mov 32(%rdi), %r10
    mov 40(%rdi), %r8
    mov 48(%rdi), %r9
    mov 8(%rdi), %rdi
.globl translate32_ask_syscall
translate32_ask_syscall:
    syscall
    ret
.globl translate32_ask_interrupted
translate32_ask_interrupted:
    mov ${interrupted}, %rax
    ret

# (to, from, count) -> 0, or 1 when an address is bad. Uses no stack, so that it can be left anywhere.
.globl translate32_copy
translate32_copy:
    cmp $64, %rdx
    jae 5f
    mov %edx, %ecx
    shr $2, %ecx
    jz 2f
1:  mov (%rsi), %eax
    mov %eax, (%rdi)
    add $4, %rsi
    add $4, %rdi
    dec %ecx
    jnz 1b
2:  and $3, %edx
    jz 4f
3:  mov (%rsi), %al
    mov %al, (%rdi)
    inc %rsi
    inc %rdi
    dec %edx
    jnz 3b
4:  xor %eax, %eax
    ret
5:  mov %rdx, %rcx
    rep movsb
    xor %eax, %eax
    ret
# (word, old, new, seen) -> 0, or 1
.globl translate32_exchange
translate32_exchange:
    mov %esi, %eax
    lock cmpxchg %edx, (%rdi)
    mov %eax, (%rcx)
    xor %eax, %eax
    ret
.globl translate32_copy_failed
translate32_copy_failed:
    mov $1, %eax
    ret

# Where every signal arrives, on the thread's own stack for them.
.globl translate32_signal
translate32_signal:
    pushq $0x202
    popfq
    sub $8, %rsp
    mov %rsp, %rcx
    call {signal_arrived}
    add $8, %rsp
    ret
.globl translate32_signal_return
translate32_signal_return:
    mov ${rt_sigreturn}, %eax
    syscall
    ud2

# (flags, child, parent's word for the number, child's word) -> the child's number; the child does not return
.globl translate32_clone
translate32_clone:
    push %r12
    mov %rsi, %r12
    lea {work_stack_top}(%rsi), %rsi
    mov %rcx, %r10
    xor %r8d, %r8d
    mov ${clone}, %eax
    syscall
    test %rax, %rax
    jz 1f
    pop %r12
    ret
1:  mov %r12, %r15
    mov %r15, %rdi
    call {begin_thread}
    jmp translate32_leave

# (region, code, size)
.globl translate32_end_thread
translate32_end_thread:
    mov %rsi, %r12
    mov %rdx, %rsi
    mov ${munmap}, %eax
    syscall
    mov %r12, %rdi
    mov ${exit}, %eax
    syscall
    ud2
    "#,
    eax = const EAX,
    ebx = const EBX,
    ecx = const ECX,
    edx = const EDX,
    esi = const ESI,
    edi = const EDI,
    ebp = const EBP,
    esp = const ESP,
    eip = const EIP,
    eflags = const EFLAGS,
    waiting = const WAITING,
    ask_again_at = const ASK_AGAIN_AT,
    go_back_whole = const GO_BACK_WHOLE,
    vectors = const VECTORS,
    stepped = const STEPPED,
    flags_to_give_back = const FLAGS_TO_GIVE_BACK,
    work_stack_top = const WORK_STACK_TOP,
    data_segment = const super::processor::DATA_SEGMENT,
    code_segment = const super::processor::CODE_SEGMENT,
    interrupted = const INTERRUPTED,
    rt_sigreturn = const n::RT_SIGRETURN,
    clone = const n::CLONE,
    munmap = const n::MUNMAP,
    exit = const n::EXIT,
    vdso_return = sym crate::vdso::RETURN,
    vdso_start = sym crate::vdso::START,
    answer_request = sym answer_request,
    begin_thread = sym begin_thread,
    deliver_waiting = sym deliver_waiting,
    signal_arrived = sym signal_arrived,
    options(att_syntax)
);
