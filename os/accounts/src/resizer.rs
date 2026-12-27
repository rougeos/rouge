//! `rouge-accounts resize BYTES`: one resize of the btrfs that standard input
//! (a directory on it) is on, and its cancel (spec 26 section 10, "Stopping a
//! resize"). The service starts one for each resize (`space::resize`), with
//! SIGTERM, SIGINT and SIGHUP blocked: none of them ends a wait in the kernel.
//! They are taken by a thread of their own (`sigwait`), which, for a shrink,
//! cancels it with the kernel's own cancel. So it does the same whether the
//! service asks or systemd does, the service gone. How it ended is its status.

use std::mem::ManuallyDrop;
use std::os::fd::FromRawFd;
use std::sync::atomic::{AtomicBool, Ordering};

pub const DONE: i32 = 0;
pub const CANCELLED: i32 = 10;
pub const NO_ROOM: i32 = 11;
/// The kernel was asked nothing: told to stop before, or something else
/// exclusive is under way.
pub const NOT_STARTED: i32 = 12;
pub const FAILED: i32 = 13;

/// BTRFS_IOC_RESIZE: _IOW(0x94, 3, struct btrfs_ioctl_vol_args), which is
/// 8 bytes and then a name of 4088.
const BTRFS_IOC_RESIZE: libc::c_ulong = 0x5000_9403;

fn stops() -> libc::sigset_t {
    // SAFETY: a zeroed set, emptied and then filled with signals that exist.
    unsafe {
        let mut s: libc::sigset_t = std::mem::zeroed();
        libc::sigemptyset(&mut s);
        for n in [libc::SIGTERM, libc::SIGINT, libc::SIGHUP] {
            libc::sigaddset(&mut s, n);
        }
        s
    }
}

/// Blocks the signals that stop a resize, in this thread and in what it starts
/// or becomes. Async-signal-safe: also run between fork and exec.
pub fn block() -> std::io::Result<()> {
    // SAFETY: a set of this function's own.
    match unsafe { libc::sigprocmask(libc::SIG_BLOCK, &stops(), std::ptr::null_mut()) } {
        0 => Ok(()),
        _ => Err(std::io::Error::last_os_error()),
    }
}

/// Whether one of them waits, not yet taken.
fn pending() -> bool {
    // SAFETY: sigpending fills the set.
    unsafe {
        let mut s: libc::sigset_t = std::mem::zeroed();
        libc::sigpending(&mut s) == 0
            && [libc::SIGTERM, libc::SIGINT, libc::SIGHUP].iter().any(|n| libc::sigismember(&s, *n) == 1)
    }
}

/// The resize ioctl on standard input, with `name` ("1:BYTES" or "cancel").
/// A number above zero is btrfs's own for "another exclusive operation".
fn ioctl(name: &str) -> std::io::Result<i32> {
    // On the stack: nothing in the cancel loop allocates.
    let mut b = [0u8; 4096];
    b[8..8 + name.len()].copy_from_slice(name.as_bytes());
    // SAFETY: the ioctl reads one 4096-byte argument.
    let r = unsafe { libc::ioctl(0, BTRFS_IOC_RESIZE as _, b.as_mut_ptr()) };
    if r < 0 {
        Err(std::io::Error::last_os_error())
    } else {
        Ok(r)
    }
}

/// The status, with why on standard error for the service. It may be gone
/// (the case a resize outlives it for): then nobody holds the other end, and
/// that is let go, where `rouge_peer::log!` would panic and end this program by
/// SIGABRT although the resize ended rightly.
fn ends(status: i32, why: &str) -> i32 {
    use std::io::Write;
    let _ = writeln!(std::io::stderr(), "{why}");
    status
}

/// The test image only: where a test has made `test-slow-resize`, this
/// resize takes it, says `test-slowing` and does nothing until it is told to
/// stop (at most a minute). True if it was told.
#[cfg(feature = "test-hook")]
fn held_by_a_test(told: &AtomicBool) -> bool {
    if std::fs::remove_file("/run/rouge/accounts/test-slow-resize").is_err() {
        return false;
    }
    let _ = std::fs::write("/run/rouge/accounts/test-slowing", "");
    let t0 = std::time::Instant::now();
    while !told.load(Ordering::SeqCst) && t0.elapsed() < std::time::Duration::from_secs(60) {
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    told.load(Ordering::SeqCst)
}

/// The whole program; returns its status.
pub fn main(bytes: Option<&str>) -> i32 {
    let status = resize(bytes);
    // The test image says how each one ended: after the service has died,
    // nobody else can. A process that was ended by a signal leaves no line.
    #[cfg(feature = "test-hook")]
    {
        use std::io::Write;
        if let Ok(mut f) = std::fs::File::options().create(true).append(true).open("/run/rouge/accounts/test-resize-ended") {
            let _ = writeln!(f, "{} {status}", std::process::id());
        }
    }
    status
}

fn resize(bytes: Option<&str>) -> i32 {
    static TOLD: AtomicBool = AtomicBool::new(false);
    let Some(size) = bytes.and_then(|b| b.parse::<u64>().ok()) else {
        return ends(FAILED, "resize: a size in bytes is needed");
    };
    if let Err(e) = block() {
        return ends(NOT_STARTED, &format!("blocking signals: {e}"));
    }
    // SAFETY: standard input, which is not closed here.
    let dir = ManuallyDrop::new(unsafe { std::fs::File::from_raw_fd(0) });
    let shrinks = match crate::space::dev_info(&dir) {
        Ok((now, _)) => size < now,
        Err(e) => return ends(NOT_STARTED, &e),
    };
    let take = move || {
        let mut n = 0;
        // SAFETY: a set of this thread's own and one integer.
        while unsafe { libc::sigwait(&stops(), &mut n) } != 0 {}
        TOLD.store(true, Ordering::SeqCst);
        // A growth moves nothing: it is waited for. A cancel that comes
        // before the resize has begun says that nothing runs: asked again.
        if shrinks {
            loop {
                let _ = ioctl("cancel");
                std::thread::sleep(std::time::Duration::from_millis(200));
            }
        }
    };
    if let Err(e) = std::thread::Builder::new().spawn(take) {
        return ends(NOT_STARTED, &format!("a thread: {e}"));
    }
    #[cfg(feature = "test-hook")]
    if held_by_a_test(&TOLD) {
        return CANCELLED;
    }
    if TOLD.load(Ordering::SeqCst) || pending() {
        return ends(NOT_STARTED, "told to stop before it began");
    }
    match ioctl(&format!("1:{size}")) {
        Ok(0) => DONE,
        Ok(n) => ends(NOT_STARTED, &format!("an exclusive operation is under way on the folder's file system ({n})")),
        Err(e) if e.raw_os_error() == Some(libc::ECANCELED) => CANCELLED,
        Err(e) if e.raw_os_error() == Some(libc::ENOSPC) => ends(NO_ROOM, &e.to_string()),
        Err(e) => ends(FAILED, &format!("unable to resize: {e}")),
    }
}
