//! What a system-call filter is put together from: a small program that the kernel runs at each call. The
//! decoders' is in confine.rs. The desktop's compositor takes this file too, for the limits of the typing
//! method's program (desktop/compositor/src/engine_limits.rs).

use libc::sock_filter;

#[cfg(target_arch = "x86_64")]
const ARCH: u32 = 0xc000_003e;
#[cfg(target_arch = "aarch64")]
const ARCH: u32 = 0xc000_00b7;

pub const LOAD: u32 = libc::BPF_LD | libc::BPF_W | libc::BPF_ABS;
pub const EQUAL: u32 = libc::BPF_JMP | libc::BPF_JEQ | libc::BPF_K;
pub const ANY_BIT: u32 = libc::BPF_JMP | libc::BPF_JSET | libc::BPF_K;
pub const RETURN: u32 = libc::BPF_RET | libc::BPF_K;
// Where the kernel puts the call's number, the machine's kind and the low halves of its arguments.
const NUMBER: u32 = 0;
const MACHINE: u32 = 4;
pub const ARGUMENT: [u32; 2] = [16, 24];

pub fn step(code: u32, k: u32, yes: u8, no: u8) -> sock_filter {
    sock_filter { code: code as u16, jt: yes, jf: no, k }
}

pub fn refuse(errno: i32) -> u32 {
    libc::SECCOMP_RET_ERRNO | errno as u32
}

/// Every filter's first steps: a call in another machine's way ends the program, and the call's number is
/// what the next steps look at.
pub fn begins() -> Vec<sock_filter> {
    vec![
        step(LOAD, MACHINE, 0, 0),
        step(EQUAL, ARCH, 1, 0),
        step(RETURN, libc::SECCOMP_RET_KILL_PROCESS, 0, 0),
        step(LOAD, NUMBER, 0, 0),
    ]
}
