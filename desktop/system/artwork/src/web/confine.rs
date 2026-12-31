//! What the web client closes itself in with, before it reads its request or a byte from the
//! connection: Landlock (no file, no connection, no socket by path or abstract, no signal outside)
//! and a system-call filter that lists what is allowed, anything else ending the process.
use std::mem::offset_of;

/// The Landlock version below which there is no picture, not a weaker client.
pub const LANDLOCK_NEEDED: i64 = 10;

/// Both, or `None` if either cannot be put on. `needed` is [`LANDLOCK_NEEDED`] in the shipped
/// program.
pub fn confine(needed: i64) -> Option<()> {
    (unsafe { libc::prctl(libc::PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0) } == 0).then_some(())?;
    landlock(needed)?;
    filter()
}

/// The kernel's version of Landlock; 0 or less for none.
pub fn landlock_version() -> i64 {
    let version: libc::c_uint = 1;
    unsafe { libc::syscall(libc::SYS_landlock_create_ruleset, std::ptr::null::<u8>(), 0usize, version) as i64 }
}

#[repr(C)]
struct Ruleset {
    files: u64,
    network: u64,
    scoped: u64,
}

/// A ruleset that handles everything this kernel's version knows and allows nothing.
pub fn landlock(needed: i64) -> Option<()> {
    let version = landlock_version();
    if version < needed.max(1) {
        return None;
    }
    // Execute to make a symbolic link (13 rights); then moving between folders, truncating,
    // controlling a device, and connecting to a socket by its path.
    let mut files: u64 = (1 << 13) - 1;
    for (from, bit) in [(2, 13), (3, 14), (5, 15), (9, 16)] {
        if version >= from {
            files |= 1 << bit;
        }
    }
    // TCP's bind and connect; then UDP's.
    let network = if version >= 10 { 0b1111 } else if version >= 4 { 0b11 } else { 0 };
    // Abstract sockets and signals.
    let scoped = if version >= 6 { 0b11 } else { 0 };
    let ruleset = Ruleset { files, network, scoped };
    let size: usize = if version >= 6 { 24 } else if version >= 4 { 16 } else { 8 };
    unsafe {
        let fd = libc::syscall(libc::SYS_landlock_create_ruleset, &raw const ruleset, size, 0 as libc::c_uint);
        let fd = libc::c_int::try_from(fd).ok().filter(|fd| *fd >= 0)?;
        let done = libc::syscall(libc::SYS_landlock_restrict_self, fd, 0 as libc::c_uint);
        libc::close(fd);
        (done == 0).then_some(())
    }
}

#[cfg(target_arch = "x86_64")]
const ARCH: u32 = 0xC000_003E;
#[cfg(target_arch = "aarch64")]
const ARCH: u32 = 0xC000_00B7;

/// Reading, writing and waiting on what is open; memory that cannot be executed; clocks, random
/// numbers, thread synchronization and its own end. So not: a socket or a connection, io_uring, a
/// new program, process or thread, a file opened, another process traced or signaled, keys,
/// namespaces, a file's mode, owner or times.
const ALLOWED: &[libc::c_long] = &[
    libc::SYS_read,
    libc::SYS_write,
    libc::SYS_readv,
    libc::SYS_writev,
    libc::SYS_recvfrom,
    libc::SYS_sendto,
    libc::SYS_recvmsg,
    libc::SYS_sendmsg,
    libc::SYS_ppoll,
    libc::SYS_pselect6,
    libc::SYS_close,
    libc::SYS_fstat,
    libc::SYS_lseek,
    libc::SYS_getsockopt,
    libc::SYS_setsockopt,
    libc::SYS_getsockname,
    libc::SYS_getpeername,
    libc::SYS_shutdown,
    libc::SYS_brk,
    libc::SYS_munmap,
    libc::SYS_mremap,
    libc::SYS_madvise,
    libc::SYS_futex,
    libc::SYS_rt_sigaction,
    libc::SYS_rt_sigprocmask,
    libc::SYS_rt_sigreturn,
    libc::SYS_sigaltstack,
    libc::SYS_nanosleep,
    libc::SYS_clock_nanosleep,
    libc::SYS_clock_gettime,
    libc::SYS_gettimeofday,
    libc::SYS_getrandom,
    libc::SYS_getpid,
    libc::SYS_gettid,
    libc::SYS_sched_yield,
    libc::SYS_restart_syscall,
    libc::SYS_exit,
    libc::SYS_exit_group,
    #[cfg(target_arch = "x86_64")]
    libc::SYS_poll,
    #[cfg(target_arch = "x86_64")]
    libc::SYS_select,
];

const LOAD: u16 = (libc::BPF_LD | libc::BPF_W | libc::BPF_ABS) as u16;
const IS: u16 = (libc::BPF_JMP | libc::BPF_JEQ | libc::BPF_K) as u16;
const AT_LEAST: u16 = (libc::BPF_JMP | libc::BPF_JGE | libc::BPF_K) as u16;
const HAS: u16 = (libc::BPF_JMP | libc::BPF_JSET | libc::BPF_K) as u16;
const RETURN: u16 = (libc::BPF_RET | libc::BPF_K) as u16;

fn step(code: u16, k: u32, yes: u8, no: u8) -> libc::sock_filter {
    libc::sock_filter { code, jt: yes, jf: no, k }
}

fn program() -> Vec<libc::sock_filter> {
    let kill = step(RETURN, libc::SECCOMP_RET_KILL_PROCESS, 0, 0);
    let allow = step(RETURN, libc::SECCOMP_RET_ALLOW, 0, 0);
    // The low half of an argument: the machines of ours are little-endian.
    let argument = |n: usize| step(LOAD, (offset_of!(libc::seccomp_data, args) + 8 * n) as u32, 0, 0);
    let mut out = vec![
        step(LOAD, offset_of!(libc::seccomp_data, arch) as u32, 0, 0),
        step(IS, ARCH, 1, 0),
        kill,
        step(LOAD, offset_of!(libc::seccomp_data, nr) as u32, 0, 0),
    ];
    // The other table of an x86_64 kernel.
    if cfg!(target_arch = "x86_64") {
        out.extend([step(AT_LEAST, 0x4000_0000, 0, 1), kill]);
    }
    for call in ALLOWED {
        out.extend([step(IS, *call as u32, 0, 1), allow]);
    }
    for call in [libc::SYS_mmap, libc::SYS_mprotect] {
        out.extend([step(IS, call as u32, 0, 4), argument(2), step(HAS, libc::PROT_EXEC as u32, 0, 1), kill, allow]);
    }
    // Whether a file is there is answered "no" and ends nothing: a TLS library that looks for a
    // system's settings at the handshake then goes on without them. Nothing is learned by it.
    let absent = step(RETURN, libc::SECCOMP_RET_ERRNO | libc::ENOENT as u32, 0, 0);
    for call in [libc::SYS_faccessat, libc::SYS_faccessat2] {
        out.extend([step(IS, call as u32, 0, 1), absent]);
    }
    #[cfg(target_arch = "x86_64")]
    out.extend([step(IS, libc::SYS_access as u32, 0, 1), absent]);
    // A descriptor's flags only: nothing that makes a new one, or names an owner of its signals.
    let flags = [libc::F_GETFD, libc::F_SETFD, libc::F_GETFL, libc::F_SETFL];
    out.push(step(IS, libc::SYS_fcntl as u32, 0, 1 + 2 * flags.len() as u8 + 1));
    out.push(argument(1));
    for flag in flags {
        out.extend([step(IS, flag as u32, 0, 1), allow]);
    }
    out.extend([kill, kill]);
    out
}

fn filter() -> Option<()> {
    let mut program = program();
    let filter = libc::sock_fprog { len: u16::try_from(program.len()).ok()?, filter: program.as_mut_ptr() };
    let mode: libc::c_uint = libc::SECCOMP_SET_MODE_FILTER;
    let done = unsafe { libc::syscall(libc::SYS_seccomp, mode, 0 as libc::c_uint, &raw const filter) };
    (done == 0).then_some(())
}
