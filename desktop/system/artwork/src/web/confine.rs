//! What the web client closes itself in with, before it reads its request or a byte from the
//! connection: Landlock (no file, no connection, no socket by path or abstract, no signal outside)
//! and a system-call filter that lists what is allowed, anything else ending the process.
use std::mem::offset_of;

/// The Landlock version below which there is no picture, not a weaker client.
pub const LANDLOCK_NEEDED: i64 = 10;

/// Both, or `None` if either cannot be put on. `needed` is [`LANDLOCK_NEEDED`] in the shipped
/// program.
pub fn confine(needed: i64) -> Option<()> {
    leave_no_trace()?;
    // Landlock holds the thread that asks, and no other: so there must be no other.
    is_one_thread().then_some(())?;
    no_new_privileges()?;
    landlock(needed)?;
    filter()
}

/// A process that dies after this leaves no core and no entry of a crash, whatever its unit says and
/// wherever the kernel sends cores: it holds a song's words, or an address. Set again by each program
/// for itself, since starting one clears it.
pub fn leave_no_trace() -> Option<()> {
    let none: libc::c_ulong = 0;
    let limit = libc::rlimit { rlim_cur: 0, rlim_max: 0 };
    // The limit alone does not hold where cores go to a program: not being dumpable does.
    let is_set = unsafe { libc::setrlimit(libc::RLIMIT_CORE, &limit) == 0 && libc::prctl(libc::PR_SET_DUMPABLE, none, none, none, none) == 0 };
    is_set.then_some(())
}

fn is_one_thread() -> bool {
    std::fs::read_to_string("/proc/self/status").is_ok_and(|status| status.lines().any(|line| line == "Threads:\t1"))
}

/// What both layers need first.
pub fn no_new_privileges() -> Option<()> {
    let (yes, none): (libc::c_ulong, libc::c_ulong) = (1, 0);
    (unsafe { libc::prctl(libc::PR_SET_NO_NEW_PRIVS, yes, none, none, none) } == 0).then_some(())
}

/// The kernel's version of Landlock; 0 or less for none.
pub fn landlock_version() -> i64 {
    let version: libc::c_uint = 1;
    unsafe { libc::syscall(libc::SYS_landlock_create_ruleset, std::ptr::null::<u8>(), 0usize, version) as i64 }
}

/// `struct landlock_ruleset_attr` of the kernel's header (include/uapi/linux/landlock.h, v7.4, the
/// image's). The `quiet` fields say what is left out of the audit's log, and stay empty.
#[repr(C)]
#[derive(Debug, Default, PartialEq)]
struct Ruleset {
    files: u64,
    network: u64,
    scoped: u64,
    quiet: [u64; 3],
    permissions: u64,
}

/// Every right of the header that a kernel of this version knows, and how much of the structure that
/// kernel reads. Nothing is allowed by a rule, so each of them is refused.
fn ruleset(version: i64) -> (Ruleset, usize) {
    // LANDLOCK_ACCESS_FS_*: execute to make a symbolic link (13 rights); then REFER (version 2),
    // TRUNCATE (3), IOCTL_DEV (5) and RESOLVE_UNIX (9), a socket by its path.
    let mut files: u64 = (1 << 13) - 1;
    for (from, bit) in [(2, 13), (3, 14), (5, 15), (9, 16)] {
        if version >= from {
            files |= 1 << bit;
        }
    }
    // LANDLOCK_ACCESS_NET_*: TCP's bind, TCP's connect (version 4); UDP's bind, and UDP's connect and
    // send, which are one right (10).
    let network = if version >= 10 { 0b1111 } else if version >= 4 { 0b11 } else { 0 };
    // LANDLOCK_SCOPE_*: abstract sockets and signals (version 6).
    let scoped = if version >= 6 { 0b11 } else { 0 };
    // LANDLOCK_PERMISSION_*: the use of namespaces and of capabilities (version 12).
    let permissions = if version >= 12 { 0b11 } else { 0 };
    let size = match version {
        12.. => size_of::<Ruleset>(),
        6.. => 24,
        4.. => 16,
        _ => 8,
    };
    (Ruleset { files, network, scoped, permissions, ..Ruleset::default() }, size)
}

/// A ruleset that handles everything this kernel's version knows, up to 12, and allows nothing.
pub fn landlock(needed: i64) -> Option<()> {
    let version = landlock_version();
    if version < needed.max(1) {
        return None;
    }
    let (ruleset, size) = ruleset(version);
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

/// The socket's options that may be set and read, by level and name: those the library was seen to
/// use on its one connection, on both processors (it reads none). Any other is answered "not
/// permitted", which ends nothing.
const SET: &[(libc::c_int, libc::c_int)] = &[(libc::IPPROTO_TCP, libc::TCP_NODELAY)];
const READ: &[(libc::c_int, libc::c_int)] = &[];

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
    let denied = step(RETURN, libc::SECCOMP_RET_ERRNO | libc::EPERM as u32, 0, 0);
    for (call, options) in [(libc::SYS_setsockopt, SET), (libc::SYS_getsockopt, READ)] {
        out.push(step(IS, call as u32, 0, 5 * options.len() as u8 + 1));
        for (level, name) in options {
            out.extend([argument(1), step(IS, *level as u32, 0, 3), argument(2), step(IS, *name as u32, 0, 1), allow]);
        }
        out.push(denied);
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
    // On every thread of the process, or on none.
    let flags = libc::SECCOMP_FILTER_FLAG_TSYNC as libc::c_uint;
    let done = unsafe { libc::syscall(libc::SYS_seccomp, mode, flags, &raw const filter) };
    (done == 0).then_some(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_right_of_the_header_by_version() {
        let is = |version: i64, files: u64, network: u64, scoped: u64, permissions: u64, size: usize| {
            let expected = Ruleset { files, network, scoped, permissions, ..Ruleset::default() };
            assert_eq!(ruleset(version), (expected, size), "version {version}");
        };
        is(1, 0x1fff, 0, 0, 0, 8);
        is(4, 0x7fff, 0b11, 0, 0, 16);
        is(8, 0xffff, 0b11, 0b11, 0, 24);
        is(9, 0x1_ffff, 0b11, 0b11, 0, 24);
        is(10, 0x1_ffff, 0b1111, 0b11, 0, 24);
        is(11, 0x1_ffff, 0b1111, 0b11, 0, 24);
        is(12, 0x1_ffff, 0b1111, 0b11, 0b11, 56);
    }
}
