//! How the program closes itself before it reads a byte of the caller's:
//! Landlock with no path at all, then a list of the system calls it may make.
//! Both are inherited by every thread made after, so by the decoder's; neither
//! can be undone. What the kernel does not offer is an error.
//!
//! What stays open: the descriptors it has (the connection, the journal, its
//! own shared memory and the files of its caller's share), memory that is not
//! executable, threads, time and its own end. The place for video or sound
//! that it takes cannot be closed or unlocked again: it goes back when the
//! process ends. A call that is not listed fails
//! with EPERM (`clone3` with ENOSYS, so that the C library makes its threads by
//! `clone`, whose flags can be looked at).
#![allow(unsafe_code)]

use std::io::{Error, Result};
use std::mem::size_of;
use std::os::fd::RawFd;

/// The first version of Landlock with all that is forbidden here, signals and
/// abstract sockets among it (Linux 6.12).
pub const LANDLOCK_ABI: i64 = 6;

/// `struct landlock_ruleset_attr`: what is forbidden unless a rule allows it.
/// No rule is ever added.
#[repr(C)]
struct Ruleset {
    files: u64,
    network: u64,
    scoped: u64,
}

/// Every access to files that the version knows, starting one among them.
const FILES: u64 = (1 << 16) - 1;
/// TCP: binding and connecting.
const NETWORK: u64 = 3;
/// Abstract sockets of others, and signals to them.
const SCOPED: u64 = 3;

fn check(result: libc::c_long) -> Result<libc::c_long> {
    if result < 0 {
        return Err(Error::last_os_error());
    }
    Ok(result)
}

fn version() -> Result<i64> {
    // SAFETY: with no rules and this flag, it only tells the version.
    check(unsafe { libc::syscall(libc::SYS_landlock_create_ruleset, std::ptr::null::<Ruleset>(), 0usize, 1u32) })
}

/// Whether this kernel has what [`shut_in`] asks for.
pub fn kernel_can() -> bool {
    version().is_ok_and(|v| v >= LANDLOCK_ABI)
}

fn no_new_privileges() -> Result<()> {
    let zero = 0 as libc::c_ulong;
    // SAFETY: a flag of this thread.
    check(unsafe { libc::prctl(libc::PR_SET_NO_NEW_PRIVS, 1 as libc::c_ulong, zero, zero, zero) }.into()).map(drop)
}

/// The Landlock half, for the calling thread and those it makes.
pub fn landlock() -> Result<()> {
    let version = version()?;
    if version < LANDLOCK_ABI {
        return Err(Error::other(format!("Landlock's version is {version}, and {LANDLOCK_ABI} is needed")));
    }
    no_new_privileges()?;
    let rules = Ruleset { files: FILES, network: NETWORK, scoped: SCOPED };
    // SAFETY: the structure lives through the call that reads it; the new
    // descriptor is closed once.
    unsafe {
        let set = check(libc::syscall(libc::SYS_landlock_create_ruleset, &rules, size_of::<Ruleset>(), 0u32))?;
        let done = check(libc::syscall(libc::SYS_landlock_restrict_self, set, 0u32));
        libc::close(set as libc::c_int);
        done.map(drop)
    }
}

#[cfg(target_arch = "x86_64")]
const ARCH: u32 = 0xc000_003e;
#[cfg(target_arch = "aarch64")]
const ARCH: u32 = 0xc000_00b7;

/// Allowed with any arguments.
const CALLS: &[libc::c_long] = &[
    // The connection, the journal and the files of the share.
    libc::SYS_read,
    libc::SYS_write,
    // The C library's last words before it ends the program.
    libc::SYS_writev,
    libc::SYS_recvfrom,
    libc::SYS_sendto,
    libc::SYS_sendmsg,
    libc::SYS_ppoll,
    #[cfg(target_arch = "x86_64")]
    libc::SYS_poll,
    // Memory (what makes it executable is looked at below).
    libc::SYS_ftruncate,
    libc::SYS_munmap,
    libc::SYS_mremap,
    libc::SYS_madvise,
    libc::SYS_brk,
    // Threads, time, chance and the end.
    libc::SYS_futex,
    libc::SYS_set_robust_list,
    libc::SYS_rseq,
    libc::SYS_sched_yield,
    libc::SYS_gettid,
    libc::SYS_getpid,
    libc::SYS_nanosleep,
    // What the C library asks of the kernel where it cannot tell by itself.
    libc::SYS_gettimeofday,
    libc::SYS_getcpu,
    #[cfg(target_arch = "x86_64")]
    libc::SYS_time,
    libc::SYS_restart_syscall,
    libc::SYS_getrandom,
    libc::SYS_rt_sigaction,
    libc::SYS_rt_sigprocmask,
    libc::SYS_rt_sigreturn,
    libc::SYS_sigaltstack,
    libc::SYS_exit,
    libc::SYS_exit_group,
];

/// What an argument of a call must be.
enum Rule {
    /// None of these bits.
    Without(u32),
    /// Any of these bits.
    With(u32),
    OneOf(Vec<u32>),
    NoneOf(Vec<u32>),
}

fn step(code: u32, k: u32, jt: u8, jf: u8) -> libc::sock_filter {
    libc::sock_filter { code: code as u16, jt, jf, k }
}

/// The filter of system calls, for every thread of the process (`flags` with
/// `SECCOMP_FILTER_FLAG_TSYNC`) or the calling one and those it makes.
fn filter_with(flags: libc::c_ulong, keep: &[RawFd]) -> Result<()> {
    use libc::{BPF_ABS, BPF_JEQ, BPF_JMP, BPF_JSET, BPF_K, BPF_LD, BPF_RET, BPF_W};
    let (load, equal, any, answer) = (BPF_LD | BPF_W | BPF_ABS, BPF_JMP | BPF_JEQ | BPF_K, BPF_JMP | BPF_JSET | BPF_K, BPF_RET | BPF_K);
    let allow = step(answer, libc::SECCOMP_RET_ALLOW, 0, 0);
    let refuse = |error: libc::c_int| step(answer, libc::SECCOMP_RET_ERRNO | error as u32, 0, 0);
    // struct seccomp_data: the call's number at 0, the machine's kind at 4,
    // six arguments of 8 bytes from 16, the low half first on both machines.
    // Another kind's calls have other numbers and end the program; x86-64's x32
    // calls have this kind and none of the numbers listed.
    let mut program =
        vec![step(load, 4, 0, 0), step(equal, ARCH, 1, 0), step(answer, libc::SECCOMP_RET_KILL_PROCESS, 0, 0), step(load, 0, 0, 0)];
    for &call in CALLS {
        program.extend([step(equal, call as u32, 0, 1), allow]);
    }
    program.extend([step(equal, libc::SYS_clone3 as u32, 0, 1), refuse(libc::ENOSYS)]);
    // SAFETY: reads a number of this process.
    let own = unsafe { libc::getpid() } as u32;
    let executable = libc::PROT_EXEC as u32;
    // The clocks of other processes' running have numbers below zero.
    let fixed_clock = || Rule::Without(1 << 31);
    let looked_at: [(libc::c_long, u32, Rule); 13] = [
        // Not the places of the share: the program that took one holds it.
        (libc::SYS_close, 0, Rule::NoneOf(keep.iter().map(|&fd| fd as u32).collect())),
        (libc::SYS_flock, 1, Rule::OneOf(vec![(libc::LOCK_EX | libc::LOCK_NB) as u32])),
        // Itself, never another process.
        (libc::SYS_sched_getaffinity, 0, Rule::OneOf(vec![0, own])),
        (libc::SYS_clock_gettime, 0, fixed_clock()),
        (libc::SYS_clock_getres, 0, fixed_clock()),
        (libc::SYS_clock_nanosleep, 0, fixed_clock()),
        // No huge pages, which are not counted in the unit's memory.
        (libc::SYS_memfd_create, 1, Rule::Without(libc::MFD_HUGETLB)),
        (libc::SYS_mmap, 2, Rule::Without(executable)),
        (libc::SYS_mprotect, 2, Rule::Without(executable)),
        // A thread of this process, never another process.
        (libc::SYS_clone, 0, Rule::With(libc::CLONE_THREAD as u32)),
        // To end itself, after a fault.
        (libc::SYS_tgkill, 0, Rule::OneOf(vec![own])),
        // Names of threads and of their stacks.
        (libc::SYS_prctl, 0, Rule::OneOf(vec![libc::PR_SET_NAME as u32, libc::PR_SET_VMA as u32])),
        // The seals of the pool.
        (libc::SYS_fcntl, 1, Rule::OneOf(vec![libc::F_ADD_SEALS as u32, libc::F_GETFD as u32])),
    ];
    for (call, argument, rule) in looked_at {
        let mut body = vec![step(load, 16 + 8 * argument, 0, 0)];
        match rule {
            Rule::Without(bits) => body.extend([step(any, bits, 0, 1), refuse(libc::EPERM), allow]),
            Rule::With(bits) => body.extend([step(any, bits, 0, 1), allow, refuse(libc::EPERM)]),
            Rule::OneOf(values) => {
                for value in values {
                    body.extend([step(equal, value, 0, 1), allow]);
                }
                body.push(refuse(libc::EPERM));
            }
            Rule::NoneOf(values) => {
                for value in values {
                    body.extend([step(equal, value, 0, 1), refuse(libc::EPERM)]);
                }
                body.push(allow);
            }
        }
        // Past the body, the call's number is still loaded.
        program.push(step(equal, call as u32, 0, body.len() as u8));
        program.extend(body);
    }
    // The socket's time limits, and no other option.
    let body = [
        step(load, 16 + 8, 0, 0),
        step(equal, libc::SOL_SOCKET as u32, 0, 4),
        step(load, 16 + 16, 0, 0),
        step(equal, libc::SO_RCVTIMEO as u32, 1, 0),
        step(equal, libc::SO_SNDTIMEO as u32, 0, 1),
        allow,
        refuse(libc::EPERM),
    ];
    program.push(step(equal, libc::SYS_setsockopt as u32, 0, body.len() as u8));
    program.extend(body);
    program.push(refuse(libc::EPERM));

    no_new_privileges()?;
    let program = libc::sock_fprog { len: program.len() as u16, filter: program.as_mut_ptr() };
    // SAFETY: the filter and its program live through the call that reads them.
    let result = check(unsafe { libc::syscall(libc::SYS_seccomp, libc::SECCOMP_SET_MODE_FILTER, flags, &program) })?;
    // With TSYNC, a number is a thread that could not be given the filter.
    if result != 0 {
        return Err(Error::other(format!("thread {result} did not take the filter")));
    }
    Ok(())
}

/// The system calls' half, for the calling thread and those it makes.
pub fn filter() -> Result<()> {
    filter_with(0, &[])
}

/// Both halves for the calling thread and those it makes: for the tests, which
/// serve a stream in a thread.
pub fn shut_in_this_thread() -> Result<()> {
    landlock()?;
    filter()
}

/// Overwrites every string the process was started with: the person's manager
/// gives each unit its whole environment, and none of it is the decoder's to
/// have. Call it while there is one thread.
pub fn forget_environment() {
    extern "C" {
        static mut environ: *mut *mut libc::c_char;
    }
    // SAFETY: the C library's list, ending in null, of zero-terminated strings
    // that are this process's own; no other thread reads it. The list is left
    // empty.
    unsafe {
        let list = environ;
        if list.is_null() {
            return;
        }
        let mut at = list;
        while !(*at).is_null() {
            std::ptr::write_bytes(*at, 0, libc::strlen(*at));
            at = at.add(1);
        }
        *list = std::ptr::null_mut();
    }
}

/// Closes the whole program. `keep`: the places of the caller's share
/// ([`crate::Shares::places`]), of which the one taken stays taken. There must be one thread: Landlock closes only
/// the calling one and what it makes after.
pub fn shut_in(keep: &[RawFd]) -> Result<()> {
    let threads = std::fs::read_dir("/proc/self/task")?.count();
    if threads != 1 {
        return Err(Error::other(format!("{threads} threads, of which one would be closed")));
    }
    landlock()?;
    filter_with(libc::SECCOMP_FILTER_FLAG_TSYNC, keep)
}
