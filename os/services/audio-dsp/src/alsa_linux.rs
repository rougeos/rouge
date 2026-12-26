// SPDX-License-Identifier: MIT
//! Minimal Linux LP64 syscall, clock, signal, and ioctl helpers (included by `src/alsa.rs`).

use std::ffi::{c_int, c_short, c_ulong, c_void};
use std::io;
use std::sync::atomic::{AtomicBool, Ordering};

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
struct SigSet {
    val: [c_ulong; 16],
}

#[repr(C)]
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
    fn sigaction(sig: c_int, act: *const SigAction, oldact: *mut SigAction) -> c_int;
    fn clock_gettime(clk_id: c_int, tp: *mut TimeSpec) -> c_int;
}

pub(crate) static STOP_REQUESTED: AtomicBool = AtomicBool::new(false);

extern "C" fn handle_stop_signal(_sig: c_int) {
    STOP_REQUESTED.store(true, Ordering::SeqCst);
}

pub(crate) fn install_signal_handlers() -> Result<(), String> {
    STOP_REQUESTED.store(false, Ordering::SeqCst);
    let act = SigAction {
        sa_handler: handle_stop_signal as *const () as usize,
        sa_mask: SigSet { val: [0; 16] },
        sa_flags: 0,
        _pad: 0,
        sa_restorer: 0,
    };
    // SAFETY: `act` matches glibc LP64 `struct sigaction`; handler only stores an atomic.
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

/// Stop-responsive wait using `poll(NULL, 0, timeout)` anchored to `CLOCK_BOOTTIME` (`R8`).
pub(crate) fn sleep_stoppable_ms(ms: u32) -> Result<WaitOutcome, String> {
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
        // SAFETY: `nfds == 0` requires no `PollFd` storage.
        let rc = unsafe { poll(std::ptr::null_mut(), 0, rem_ms) };
        if STOP_REQUESTED.load(Ordering::SeqCst) {
            return Ok(WaitOutcome::StopRequested);
        }
        if rc < 0 {
            let e = io::Error::last_os_error();
            if e.raw_os_error() != Some(EINTR) {
                return Err(format!("sleep poll: {e}"));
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

    #[test]
    fn test_eintr_plus_stop_aborts_ioctl_retry() {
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
}
