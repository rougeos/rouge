//! The walls a decoder puts around itself before it reads the file, inside the sandbox: limits on
//! memory and time, a list of the system calls it may make, and in a Flatpak, where the helper
//! cannot make a sandbox of its own, Landlock's rules on files.

use std::io::{Error, Result};

/// Address space, and the size of any file it writes, for each process.
const MEMORY: u64 = 1 << 30;
/// Processor time for each process, in seconds.
const CPU_SECONDS: u64 = 20;

/// What a program in the sandbox may do beyond reading files and using memory.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Allow {
    /// Nothing more: no thread, no process, no socket. The decoders of JPEG and PDF.
    Nothing,
    /// Threads, and messages on the socket it was given. The picture library's loaders.
    Threads,
    /// Processes, and sockets between them. What starts the two above and reads what they say; it
    /// decodes nothing itself.
    Processes,
}

/// The limits, for this process and those it starts.
pub fn limit() -> Result<()> {
    for (what, most) in [
        (libc::RLIMIT_AS, MEMORY),
        (libc::RLIMIT_FSIZE, MEMORY),
        (libc::RLIMIT_CPU, CPU_SECONDS),
        (libc::RLIMIT_CORE, 0),
        (libc::RLIMIT_NOFILE, 256),
    ] {
        let limit = libc::rlimit { rlim_cur: most, rlim_max: most };
        check(unsafe { libc::setrlimit(what, &limit) } as i64)?;
    }
    Ok(())
}

fn check(result: i64) -> Result<i64> {
    if result < 0 { Err(Error::last_os_error()) } else { Ok(result) }
}

// The system-call filter: a small program the kernel runs at each call.

const ALWAYS: &[i64] = &[
    libc::SYS_brk, libc::SYS_clock_getres, libc::SYS_clock_gettime, libc::SYS_close, libc::SYS_execve, libc::SYS_exit,
    libc::SYS_exit_group, libc::SYS_faccessat, libc::SYS_faccessat2, libc::SYS_fadvise64, libc::SYS_fcntl, libc::SYS_fstat,
    libc::SYS_fstatfs, libc::SYS_futex, libc::SYS_getcwd, libc::SYS_getdents64, libc::SYS_getegid, libc::SYS_geteuid,
    libc::SYS_getgid, libc::SYS_getpid, libc::SYS_getrandom, libc::SYS_gettid, libc::SYS_gettimeofday, libc::SYS_getuid,
    libc::SYS_lseek, libc::SYS_madvise, libc::SYS_mmap, libc::SYS_mprotect, libc::SYS_mremap, libc::SYS_munmap,
    libc::SYS_newfstatat, libc::SYS_openat, libc::SYS_ppoll, libc::SYS_pread64, libc::SYS_prlimit64, libc::SYS_read,
    libc::SYS_readlinkat, libc::SYS_readv, libc::SYS_restart_syscall, libc::SYS_rseq, libc::SYS_rt_sigaction,
    libc::SYS_rt_sigprocmask, libc::SYS_rt_sigreturn, libc::SYS_sched_getaffinity, libc::SYS_sched_yield,
    libc::SYS_set_robust_list, libc::SYS_set_tid_address, libc::SYS_sigaltstack, libc::SYS_statfs, libc::SYS_statx,
    libc::SYS_sysinfo, libc::SYS_uname, libc::SYS_write, libc::SYS_writev,
];
#[cfg(target_arch = "x86_64")]
const ALWAYS_HERE: &[i64] =
    &[libc::SYS_access, libc::SYS_arch_prctl, libc::SYS_open, libc::SYS_poll, libc::SYS_readlink, libc::SYS_stat, libc::SYS_lstat];
#[cfg(not(target_arch = "x86_64"))]
const ALWAYS_HERE: &[i64] = &[];

const THREADS: &[i64] = &[
    libc::SYS_clock_nanosleep, libc::SYS_dup, libc::SYS_epoll_create1, libc::SYS_epoll_ctl, libc::SYS_epoll_pwait,
    libc::SYS_eventfd2, libc::SYS_ftruncate, libc::SYS_getsockname, libc::SYS_getsockopt, libc::SYS_membarrier,
    libc::SYS_memfd_create, libc::SYS_pipe2, libc::SYS_recvfrom, libc::SYS_recvmsg, libc::SYS_sendmsg, libc::SYS_sendto,
    libc::SYS_setsockopt, libc::SYS_shutdown, libc::SYS_timerfd_create, libc::SYS_timerfd_settime,
];
#[cfg(target_arch = "x86_64")]
const THREADS_HERE: &[i64] = &[libc::SYS_epoll_wait, libc::SYS_pipe];
#[cfg(not(target_arch = "x86_64"))]
const THREADS_HERE: &[i64] = &[];

const PROCESSES: &[i64] = &[
    libc::SYS_clone, libc::SYS_close_range, libc::SYS_dup3, libc::SYS_kill, libc::SYS_mkdirat, libc::SYS_pidfd_open,
    libc::SYS_pidfd_send_signal, libc::SYS_prctl, libc::SYS_socketpair, libc::SYS_symlinkat, libc::SYS_wait4, libc::SYS_waitid,
];
#[cfg(target_arch = "x86_64")]
const PROCESSES_HERE: &[i64] = &[libc::SYS_dup2, libc::SYS_fork, libc::SYS_mkdir, libc::SYS_symlink, libc::SYS_vfork];
#[cfg(not(target_arch = "x86_64"))]
const PROCESSES_HERE: &[i64] = &[];

#[cfg(target_arch = "x86_64")]
const ARCH: u32 = 0xc000_003e;
#[cfg(target_arch = "aarch64")]
const ARCH: u32 = 0xc000_00b7;

const LOAD: u32 = libc::BPF_LD | libc::BPF_W | libc::BPF_ABS;
const EQUAL: u32 = libc::BPF_JMP | libc::BPF_JEQ | libc::BPF_K;
const ANY_BIT: u32 = libc::BPF_JMP | libc::BPF_JSET | libc::BPF_K;
const RETURN: u32 = libc::BPF_RET | libc::BPF_K;
// Where the kernel puts the call's number, the machine's kind and the low halves of its arguments.
const NUMBER: u32 = 0;
const MACHINE: u32 = 4;
const ARGUMENT: [u32; 2] = [16, 24];

fn step(code: u32, k: u32, yes: u8, no: u8) -> libc::sock_filter {
    libc::sock_filter { code: code as u16, jt: yes, jf: no, k }
}

fn refuse(errno: i32) -> u32 {
    libc::SECCOMP_RET_ERRNO | errno as u32
}

/// The filter's program. A call that is not listed does not happen, and the caller is told that
/// there is no such call (ENOSYS), which a library that knows a newer one than this list takes as
/// an older kernel.
fn program(allow: Allow) -> Vec<libc::sock_filter> {
    let mut lists = vec![ALWAYS, ALWAYS_HERE];
    if allow != Allow::Nothing {
        lists.extend([THREADS, THREADS_HERE]);
    }
    if allow == Allow::Processes {
        lists.extend([PROCESSES, PROCESSES_HERE]);
    }
    let mut p = vec![
        step(LOAD, MACHINE, 0, 0),
        step(EQUAL, ARCH, 1, 0),
        step(RETURN, libc::SECCOMP_RET_KILL_PROCESS, 0, 0),
        step(LOAD, NUMBER, 0, 0),
    ];
    for call in lists.concat() {
        p.extend([step(EQUAL, call as u32, 0, 1), step(RETURN, libc::SECCOMP_RET_ALLOW, 0, 0)]);
    }
    // "Is this a terminal?": no. Of ioctl, only the switch between waiting and not waiting.
    p.extend([
        step(EQUAL, libc::SYS_ioctl as u32, 0, 4),
        step(LOAD, ARGUMENT[1], 0, 0),
        step(EQUAL, libc::FIONBIO as u32, 0, 1),
        step(RETURN, libc::SECCOMP_RET_ALLOW, 0, 0),
        step(RETURN, refuse(libc::ENOTTY), 0, 0),
    ]);
    if allow == Allow::Threads {
        // A thread of this process, never a new process.
        p.extend([
            step(EQUAL, libc::SYS_clone as u32, 0, 4),
            step(LOAD, ARGUMENT[0], 0, 0),
            step(ANY_BIT, libc::CLONE_THREAD as u32, 0, 1),
            step(RETURN, libc::SECCOMP_RET_ALLOW, 0, 0),
            step(RETURN, refuse(libc::EPERM), 0, 0),
        ]);
    }
    p.push(step(RETURN, refuse(libc::ENOSYS), 0, 0));
    p
}

/// Puts the filter on this process, for good, and on what it starts.
pub fn filter(allow: Allow) -> Result<()> {
    let mut p = program(allow);
    let p = libc::sock_fprog { len: p.len() as u16, filter: p.as_mut_ptr() };
    unsafe {
        check(libc::prctl(libc::PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0) as i64)?;
        check(libc::prctl(libc::PR_SET_SECCOMP, libc::SECCOMP_MODE_FILTER, &p) as i64)?;
    }
    Ok(())
}

// Landlock, by the kernel's own interface (linux/landlock.h).

#[repr(C)]
struct Ruleset {
    files: u64,
    network: u64,
    scoped: u64,
}

#[repr(C, packed)]
struct Beneath {
    allowed: u64,
    parent: i32,
}

/// Run, read a file, read a folder.
const READ: u64 = 1 | 1 << 2 | 1 << 3;
const NOWHERE: &str = "/dev/null";
/// Read a file and write to it.
const READ_WRITE: u64 = 1 << 1 | 1 << 2;
/// Rights on files by the kernel's version of Landlock: 1, 2, 3 and 4, 5 and later.
const FILES: [u64; 5] = [(1 << 13) - 1, (1 << 14) - 1, (1 << 15) - 1, (1 << 15) - 1, (1 << 16) - 1];

/// From here on: these paths can be read, `/dev/null` written to, `/tmp` used if `temporary`, and
/// no other file, no TCP port and, where the kernel knows how, no process or socket outside.
pub fn landlock(readable: &[&str], temporary: bool) -> Result<()> {
    let none = std::ptr::null::<Ruleset>();
    let version = check(unsafe { libc::syscall(libc::SYS_landlock_create_ruleset, none, 0, 1) })? as usize;
    let files = FILES[version.min(FILES.len()) - 1];
    let rules = Ruleset { files, network: 3, scoped: 3 };
    // An older kernel takes the first parts of it only.
    let size = if version >= 6 { 24 } else if version >= 4 { 16 } else { 8 };
    unsafe {
        let set = check(libc::syscall(libc::SYS_landlock_create_ruleset, &rules, size, 0))? as i32;
        let mut paths: Vec<(&str, u64)> = readable.iter().map(|path| (*path, READ)).collect();
        paths.push((NOWHERE, READ_WRITE));
        if temporary {
            paths.push(("/tmp", files & !1));
        }
        for (path, allowed) in paths {
            let name = std::ffi::CString::new(path)?;
            let parent = libc::open(name.as_ptr(), libc::O_PATH | libc::O_CLOEXEC);
            if parent < 0 {
                continue; // Not there, so there is nothing to allow.
            }
            let mut about: libc::stat = std::mem::zeroed();
            check(libc::fstat(parent, &mut about) as i64)?;
            let folder = about.st_mode & libc::S_IFMT == libc::S_IFDIR;
            let rule = Beneath { allowed: if folder { allowed } else { allowed & !(1 << 3) }, parent };
            check(libc::syscall(libc::SYS_landlock_add_rule, set, 1, &rule, 0))?;
            libc::close(parent);
        }
        check(libc::prctl(libc::PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0) as i64)?;
        check(libc::syscall(libc::SYS_landlock_restrict_self, set, 0))?;
        libc::close(set);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Runs `body` in a process of its own under the filter; its exit status, or the signal's
    /// number plus 128.
    fn under(allow: Allow, body: fn() -> bool) -> i32 {
        unsafe {
            let child = libc::fork();
            if child == 0 {
                let ok = filter(allow).is_ok() && body();
                libc::_exit(if ok { 0 } else { 1 });
            }
            let mut status = 0;
            assert_eq!(libc::waitpid(child, &mut status, 0), child);
            if libc::WIFEXITED(status) { libc::WEXITSTATUS(status) } else { 128 + libc::WTERMSIG(status) }
        }
    }

    fn refused(result: i64, errno: i32) -> bool {
        result == -1 && Error::last_os_error().raw_os_error() == Some(errno)
    }

    fn new_process() -> i64 {
        unsafe {
            let pid = libc::syscall(libc::SYS_clone, libc::SIGCHLD, 0, 0, 0, 0);
            if pid == 0 {
                libc::_exit(0);
            }
            pid
        }
    }

    fn socket(family: i32) -> i64 {
        unsafe { libc::socket(family, libc::SOCK_STREAM, 0) as i64 }
    }

    #[test]
    fn a_decoder_starts_nothing_and_opens_no_socket() {
        let body = || unsafe {
            let mut pair = [0; 2];
            refused(new_process(), libc::ENOSYS)
                && refused(socket(libc::AF_UNIX), libc::ENOSYS)
                && refused(libc::socketpair(libc::AF_UNIX, libc::SOCK_STREAM, 0, pair.as_mut_ptr()) as i64, libc::ENOSYS)
                && refused(libc::kill(libc::getpid(), 0) as i64, libc::ENOSYS)
                && refused(libc::ptrace(libc::PTRACE_TRACEME, 0, 0, 0), libc::ENOSYS)
                && refused(libc::unshare(libc::CLONE_NEWUSER) as i64, libc::ENOSYS)
                && refused(libc::prctl(libc::PR_SET_NAME, c"x".as_ptr()) as i64, libc::ENOSYS)
                && refused(libc::ioctl(1, libc::TIOCSTI, c"x".as_ptr()) as i64, libc::ENOTTY)
                && libc::write(1, [].as_ptr(), 0) == 0
        };
        assert_eq!(under(Allow::Nothing, body), 0);
    }

    #[test]
    fn a_loader_has_threads_and_no_process() {
        let body = || {
            let thread = std::thread::spawn(|| 7).join().is_ok_and(|n| n == 7);
            thread && refused(new_process(), libc::EPERM) && refused(socket(libc::AF_UNIX), libc::ENOSYS)
        };
        assert_eq!(under(Allow::Threads, body), 0);
    }

    #[test]
    fn what_starts_them_has_processes_and_no_network() {
        let body = || {
            new_process() > 0
                && refused(socket(libc::AF_INET), libc::ENOSYS)
                && refused(socket(libc::AF_UNIX), libc::ENOSYS)
                && filter(Allow::Nothing).is_ok()
                && refused(new_process(), libc::ENOSYS)
        };
        assert_eq!(under(Allow::Processes, body), 0);
    }
}
