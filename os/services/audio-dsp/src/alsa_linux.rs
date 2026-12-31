// SPDX-License-Identifier: GPL-3.0-only
//! Minimal Linux LP64 syscall, clock, signal, and ioctl helpers (included by `src/alsa.rs`).

use std::ffi::{c_int, c_short, c_uint, c_ulong, c_void};
use std::io;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};

use crate::engine::WaitOutcome;

pub(crate) const MAX_CTL_ELEMENTS: u32 = 4096;
pub(crate) const MAX_ENUM_RETRIES: usize = 3;
const MAX_TEARDOWN_EINTR_RETRIES: usize = 8;
const CLOCK_BOOTTIME: c_int = 7;

const SIGINT: c_int = 2;
const SIGTERM: c_int = 15;
pub(crate) const EINTR: i32 = 4;
pub(crate) const EAGAIN: i32 = 11;
pub(crate) const EBUSY: i32 = 16;
pub(crate) const ENODEV: i32 = 19;
pub(crate) const EPIPE: i32 = 32;
pub(crate) const ESTRPIPE: i32 = 86;
pub(crate) const ETIMEDOUT: i32 = 110;

pub(crate) const POLLIN: c_short = 0x0001;
pub(crate) const POLLOUT: c_short = 0x0004;
pub(crate) const POLLERR: c_short = 0x0008;
pub(crate) const POLLHUP: c_short = 0x0010;
pub(crate) const POLLNVAL: c_short = 0x0020;

pub(crate) const O_NONBLOCK_LINUX: i32 = 0o4000;
pub(crate) const O_CLOEXEC_LINUX: i32 = 0o2_000_000;
const EFD_NONBLOCK_LINUX: c_int = O_NONBLOCK_LINUX;
const EFD_CLOEXEC_LINUX: c_int = O_CLOEXEC_LINUX;
#[cfg(target_arch = "x86_64")]
pub(crate) const O_NOFOLLOW_LINUX: i32 = 0o400_000;
#[cfg(target_arch = "aarch64")]
pub(crate) const O_NOFOLLOW_LINUX: i32 = 0o100_000;

#[repr(C)]
pub(crate) struct PollFd {
    pub(crate) fd: c_int,
    pub(crate) events: c_short,
    pub(crate) revents: c_short,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct TimeSpec {
    tv_sec: i64,
    tv_nsec: i64,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct SigSet {
    val: [c_ulong; 16],
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct SigAction {
    sa_handler: usize,
    sa_mask: SigSet,
    sa_flags: c_int,
    _pad: c_int,
    sa_restorer: usize,
}

const _: () = {
    assert!(std::mem::size_of::<TimeSpec>() == 16 && std::mem::offset_of!(TimeSpec, tv_nsec) == 8);
    assert!(
        std::mem::size_of::<SigAction>() == 152
            && std::mem::offset_of!(SigAction, sa_mask) == 8
            && std::mem::offset_of!(SigAction, sa_flags) == 136
            && std::mem::offset_of!(SigAction, sa_restorer) == 144
    );
};

extern "C" {
    pub(crate) fn ioctl(fd: c_int, request: c_ulong, ...) -> c_int;
    pub(crate) fn poll(fds: *mut PollFd, nfds: c_ulong, timeout: c_int) -> c_int;
    pub(crate) fn read(fd: c_int, buf: *mut c_void, count: usize) -> isize;
    pub(crate) fn write(fd: c_int, buf: *const c_void, count: usize) -> isize;
    pub(crate) fn close(fd: c_int) -> c_int;
    fn eventfd(initval: c_uint, flags: c_int) -> c_int;
    fn __errno_location() -> *mut c_int;
    fn sigaction(sig: c_int, act: *const SigAction, oldact: *mut SigAction) -> c_int;
    fn clock_gettime(clk_id: c_int, tp: *mut TimeSpec) -> c_int;
}

pub(crate) static STOP_REQUESTED: AtomicBool = AtomicBool::new(false);
static STOP_EVENT_FD: AtomicI32 = AtomicI32::new(-1);

/// Create a non-blocking, close-on-exec `eventfd(2)` (allowed by `@io-event` / `@system-service`).
pub(crate) fn create_stop_event_fd() -> Result<c_int, String> {
    // SAFETY: `eventfd` takes plain integer flags (`EFD_NONBLOCK | EFD_CLOEXEC`).
    let fd = unsafe { eventfd(0, EFD_NONBLOCK_LINUX | EFD_CLOEXEC_LINUX) };
    if fd < 0 {
        return Err(format!("eventfd: {}", io::Error::last_os_error()));
    }
    Ok(fd)
}

/// Return the process-lifetime `eventfd` signaled by `handle_stop_signal`.
/// Kept open for the lifetime of the process so the signal handler can never race with `close(2)`.
pub(crate) fn ensure_stop_event_fd() -> Result<c_int, String> {
    let existing = STOP_EVENT_FD.load(Ordering::Acquire);
    if existing >= 0 {
        return Ok(existing);
    }
    let fd = create_stop_event_fd()?;
    match STOP_EVENT_FD.compare_exchange(-1, fd, Ordering::AcqRel, Ordering::Acquire) {
        Ok(_) => Ok(fd),
        Err(winner) => {
            // SAFETY: `fd` is our newly created descriptor that lost the init race.
            unsafe {
                close(fd);
            }
            Ok(winner)
        }
    }
}

/// Async-signal-safe wakeup write (`1u64`) to an `EFD_NONBLOCK` eventfd, preserving `errno`.
pub(crate) fn write_eventfd_one(fd: c_int) {
    // SAFETY: `__errno_location` returns the calling thread's errno slot; saving and restoring
    // it ensures a signal-handler `write(2)` never clobbers an interrupted syscall's errno.
    let saved_errno = unsafe { *__errno_location() };
    let one: u64 = 1;
    // SAFETY: `fd` is a valid non-blocking eventfd and `write(2)` is async-signal-safe.
    let _ = unsafe {
        write(
            fd,
            (&one as *const u64).cast::<c_void>(),
            std::mem::size_of::<u64>(),
        )
    };
    unsafe {
        *__errno_location() = saved_errno;
    }
}

/// Drain any pending counter from a non-blocking `eventfd`.
pub(crate) fn drain_stop_event_fd(fd: c_int) {
    let mut val: u64 = 0;
    loop {
        // SAFETY: `fd` is an `EFD_NONBLOCK` eventfd and `val` holds one 8-byte counter.
        let rc = unsafe {
            read(
                fd,
                (&mut val as *mut u64).cast::<c_void>(),
                std::mem::size_of::<u64>(),
            )
        };
        if rc < 0 && io::Error::last_os_error().raw_os_error() == Some(EINTR) {
            continue;
        }
        break;
    }
}

extern "C" fn handle_stop_signal(_sig: c_int) {
    STOP_REQUESTED.store(true, Ordering::SeqCst);
    let fd = STOP_EVENT_FD.load(Ordering::Acquire);
    if fd >= 0 {
        write_eventfd_one(fd);
    }
}

pub(crate) fn install_signal_handlers() -> Result<(), String> {
    let stop_fd = ensure_stop_event_fd()?;
    STOP_REQUESTED.store(false, Ordering::SeqCst);
    drain_stop_event_fd(stop_fd);
    let act = SigAction {
        sa_handler: handle_stop_signal as *const () as usize,
        sa_mask: SigSet { val: [0; 16] },
        sa_flags: 0,
        _pad: 0,
        sa_restorer: 0,
    };
    // SAFETY: `act` matches glibc LP64 `struct sigaction`; handler only updates atomics and writes to eventfd.
    for sig in [SIGINT, SIGTERM] {
        if unsafe { sigaction(sig, &act, std::ptr::null_mut()) } < 0 {
            return Err(format!("sigaction({sig}): {}", io::Error::last_os_error()));
        }
    }
    Ok(())
}

/// Linux `CLOCK_BOOTTIME` in nanoseconds (clamped to `u64::MAX`).
pub(crate) fn boottime_ns() -> Result<u64, String> {
    let mut ts = TimeSpec::default();
    // SAFETY: `ts` matches Linux LP64 `struct timespec`.
    if unsafe { clock_gettime(CLOCK_BOOTTIME, &mut ts) } < 0 {
        return Err(format!(
            "clock_gettime(CLOCK_BOOTTIME): {}",
            io::Error::last_os_error()
        ));
    }
    if ts.tv_sec < 0 || ts.tv_nsec < 0 || ts.tv_nsec >= 1_000_000_000 {
        return Err("invalid CLOCK_BOOTTIME".into());
    }
    let ns = u128::from(ts.tv_sec as u64) * 1_000_000_000 + u128::from(ts.tv_nsec as u64);
    Ok(ns.min(u128::from(u64::MAX)) as u64)
}

/// Stop-responsive wait using `poll` on the stop `eventfd` anchored to `CLOCK_BOOTTIME` (`R8`).
pub(crate) fn sleep_stoppable_ms(ms: u32) -> Result<WaitOutcome, String> {
    let stop_fd = ensure_stop_event_fd()?;
    let deadline_ns = boottime_ns()?.saturating_add(u64::from(ms).saturating_mul(1_000_000));
    loop {
        if STOP_REQUESTED.load(Ordering::SeqCst) {
            return Ok(WaitOutcome::StopRequested);
        }
        let rem_ns = deadline_ns.saturating_sub(boottime_ns()?);
        if rem_ns == 0 {
            return Ok(WaitOutcome::Wakeup);
        }
        let rem_ms = rem_ns.div_ceil(1_000_000).min(i32::MAX as u64) as c_int;
        let mut pfd = PollFd {
            fd: stop_fd,
            events: POLLIN,
            revents: 0,
        };
        // SAFETY: `pfd` is a valid single `PollFd`.
        let rc = unsafe { poll(&mut pfd, 1, rem_ms) };
        if STOP_REQUESTED.load(Ordering::SeqCst) {
            return Ok(WaitOutcome::StopRequested);
        }
        if rc < 0 {
            let e = io::Error::last_os_error();
            if e.raw_os_error() != Some(EINTR) {
                return Err(format!("sleep poll: {e}"));
            }
        } else if rc > 0 {
            if (pfd.revents & (POLLHUP | POLLNVAL | POLLERR)) != 0 {
                return Err(format!("stop eventfd poll error 0x{:x}", pfd.revents));
            }
            if (pfd.revents & POLLIN) != 0 {
                drain_stop_event_fd(stop_fd);
            }
        }
    }
}

/// Stop-aware ioctl retry loop: never retries `EINTR` when `stop_requested()` is true (`F8`).
pub(crate) fn retry_unlock_ioctl<F, S>(mut do_ioctl: F, mut stop_requested: S) -> io::Result<()>
where
    F: FnMut() -> io::Result<()>,
    S: FnMut() -> bool,
{
    if stop_requested() {
        return Err(io::Error::from_raw_os_error(EINTR));
    }
    loop {
        match do_ioctl() {
            Ok(()) => return Ok(()),
            Err(e) if e.raw_os_error() == Some(EINTR) => {
                if stop_requested() {
                    return Err(e);
                }
            }
            Err(e) => return Err(e),
        }
    }
}

pub(crate) fn ioctl_once<T>(fd: c_int, req: u32, arg: *mut T) -> io::Result<()> {
    // SAFETY: `fd` is an open ALSA descriptor and `arg` matches `req`.
    if unsafe { ioctl(fd, c_ulong::from(req), arg as *mut c_void) } < 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}

/// Retry `ioctl` on `EINTR` only while `STOP_REQUESTED` is false (`F8`).
pub(crate) fn ioctl_retry_stoppable<T>(fd: c_int, req: u32, arg: *mut T) -> io::Result<()> {
    retry_unlock_ioctl(
        || ioctl_once(fd, req, arg),
        || STOP_REQUESTED.load(Ordering::SeqCst),
    )
}

/// Bounded `EINTR` retry for safe teardown ioctls (revoke / drop / unlock) that MUST complete
/// even after `STOP_REQUESTED` is set.
pub(crate) fn ioctl_retry_teardown<T>(fd: c_int, req: u32, arg: *mut T) -> io::Result<()> {
    for _ in 0..MAX_TEARDOWN_EINTR_RETRIES {
        match ioctl_once(fd, req, arg) {
            Err(e) if e.raw_os_error() == Some(EINTR) => continue,
            other => return other,
        }
    }
    Err(io::Error::from_raw_os_error(EINTR))
}

/// R9: Explicit null argument for argumentless ioctls (no variadic UB).
pub(crate) fn ioctl_noarg_once(fd: c_int, req: u32) -> io::Result<()> {
    // SAFETY: `fd` is an open ALSA PCM descriptor and `req` takes no argument.
    if unsafe { ioctl(fd, c_ulong::from(req), std::ptr::null_mut::<c_void>()) } < 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}

pub(crate) fn ioctl_noarg_retry_stoppable(fd: c_int, req: u32) -> io::Result<()> {
    retry_unlock_ioctl(
        || ioctl_noarg_once(fd, req),
        || STOP_REQUESTED.load(Ordering::SeqCst),
    )
}

pub(crate) fn ioctl_noarg_retry_teardown(fd: c_int, req: u32) -> io::Result<()> {
    for _ in 0..MAX_TEARDOWN_EINTR_RETRIES {
        match ioctl_noarg_once(fd, req) {
            Err(e) if e.raw_os_error() == Some(EINTR) => continue,
            other => return other,
        }
    }
    Err(io::Error::from_raw_os_error(EINTR))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicU32;
    use std::sync::{Arc, Mutex};
    use std::time::{Duration, Instant};

    extern "C" {
        fn raise(sig: c_int) -> c_int;
    }

    static TEST_STOP_LOCK: Mutex<()> = Mutex::new(());

    struct StopStateGuard {
        stop_fd: c_int,
        old_sigint: SigAction,
        old_sigterm: SigAction,
    }
    impl Drop for StopStateGuard {
        fn drop(&mut self) {
            // Restore prior signal dispositions before clearing global stop state.
            // SAFETY: `old_sigint` and `old_sigterm` were populated by `sigaction(2)`.
            unsafe {
                let _ = sigaction(SIGINT, &self.old_sigint, std::ptr::null_mut());
                let _ = sigaction(SIGTERM, &self.old_sigterm, std::ptr::null_mut());
            }
            STOP_REQUESTED.store(false, Ordering::SeqCst);
            drain_stop_event_fd(self.stop_fd);
        }
    }

    #[test]
    fn test_eintr_plus_stop_aborts_ioctl_retry() {
        let _lock = TEST_STOP_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let calls = AtomicU32::new(0);
        let res = retry_unlock_ioctl(
            || {
                calls.fetch_add(1, Ordering::SeqCst);
                Err(io::Error::from_raw_os_error(EINTR))
            },
            || calls.load(Ordering::SeqCst) >= 1,
        );
        assert_eq!(calls.load(Ordering::SeqCst), 1);
        assert_eq!(res.unwrap_err().raw_os_error(), Some(EINTR));
    }

    #[test]
    fn test_sigterm_sets_flag_wakes_eventfd_preserves_errno_and_wakes_sleep() {
        let _lock = TEST_STOP_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let stop_fd = ensure_stop_event_fd().expect("stop_fd");

        let mut old_sigint = SigAction::default();
        let mut old_sigterm = SigAction::default();
        // SAFETY: `old_sigint`/`old_sigterm` match glibc LP64 `struct sigaction`.
        assert_eq!(
            unsafe { sigaction(SIGINT, std::ptr::null(), &mut old_sigint) },
            0
        );
        assert_eq!(
            unsafe { sigaction(SIGTERM, std::ptr::null(), &mut old_sigterm) },
            0
        );
        let _guard = StopStateGuard {
            stop_fd,
            old_sigint,
            old_sigterm,
        };
        install_signal_handlers().expect("install_signal_handlers");

        // 1. Saturate `stop_fd` to `u64::MAX - 1` so `handle_stop_signal`'s `write(stop_fd, 1)`
        // genuinely fails with `EAGAIN`; verify thread-local `errno` (`EBUSY`) is preserved.
        let sat: u64 = u64::MAX - 1;
        let wr = unsafe {
            write(
                stop_fd,
                (&sat as *const u64).cast::<c_void>(),
                std::mem::size_of::<u64>(),
            )
        };
        assert_eq!(wr, std::mem::size_of::<u64>() as isize);
        // SAFETY: `__errno_location` returns the calling thread's errno slot.
        unsafe {
            *__errno_location() = EBUSY;
        }
        assert_eq!(unsafe { raise(SIGTERM) }, 0);
        let after_errno = unsafe { *__errno_location() };
        assert_eq!(
            after_errno, EBUSY,
            "signal handler clobbered errno on saturated eventfd EAGAIN"
        );
        assert!(STOP_REQUESTED.load(Ordering::SeqCst));

        // 2. Drain `stop_fd`, clear flag, and verify normal `raise(SIGTERM)` makes `stop_fd` POLLIN.
        STOP_REQUESTED.store(false, Ordering::SeqCst);
        drain_stop_event_fd(stop_fd);
        assert_eq!(unsafe { raise(SIGTERM) }, 0);
        assert!(STOP_REQUESTED.load(Ordering::SeqCst));

        let mut pfd = PollFd {
            fd: stop_fd,
            events: POLLIN,
            revents: 0,
        };
        let rc = unsafe { poll(&mut pfd, 1, 0) };
        assert_eq!(rc, 1);
        assert_ne!(pfd.revents & POLLIN, 0);

        // 3. Reset and verify `sleep_stoppable_ms` wakes promptly (well below the 5 s deadline) when signaled mid-wait.
        STOP_REQUESTED.store(false, Ordering::SeqCst);
        drain_stop_event_fd(stop_fd);
        let ready = Arc::new(AtomicBool::new(false));
        let ready_bg = Arc::clone(&ready);
        let signaler = std::thread::spawn(move || {
            while !ready_bg.load(Ordering::Acquire) {
                std::thread::yield_now();
            }
            std::thread::sleep(Duration::from_millis(15));
            let sent = Instant::now();
            handle_stop_signal(SIGTERM);
            sent
        });
        ready.store(true, Ordering::Release);
        let outcome = sleep_stoppable_ms(5_000).expect("sleep_stoppable_ms");
        let woke = Instant::now();
        let sent = signaler.join().expect("signaler thread");
        assert_eq!(outcome, WaitOutcome::StopRequested);
        assert!(
            woke.saturating_duration_since(sent) < Duration::from_secs(2),
            "sleep_stoppable_ms took {:?} after stop signal (expected < 2 s)",
            woke.saturating_duration_since(sent)
        );
    }
}
