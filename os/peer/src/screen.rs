//! What a service watches beside its caller, where something is meant for the
//! person at the screen and for now: a change of who is in front, a lock, a
//! sleep, and the end of its time (the leave service, the account service).

use std::cell::Cell;
use std::ffi::{CString, OsStr, OsString};
use std::fs::File;
use std::io::{self, Read};
use std::os::fd::{AsRawFd, FromRawFd, RawFd};
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use std::time::Duration;

/// Where the login service keeps a file for each seat, and for each session.
pub const SEATS: &str = "/run/systemd/seats";
pub const SESSIONS: &str = "/run/systemd/sessions";

/// The login service writes a seat's file anew, by a rename, at each change of
/// who is in front, and a session's at each lock and unlock, though the word is
/// not in it (tried with systemd 259: `SetLockedHint`, each way). Its library's own
/// monitor (sd_login_monitor_new) watches the same two events. Both files are
/// written at a few other moments too, as when a session behind begins or ends,
/// or a mouse is plugged in. They are not told apart: the kernel makes one event
/// of two alike, so one may be a change away and back, with the same person in
/// front after it.
pub struct Written {
    events: File,
    /// The number of each folder that is watched, and the file that counts there.
    files: Vec<(i32, Option<OsString>)>,
    /// The kernel took a watch away, or the events cannot be read.
    is_lost: Cell<bool>,
}

impl Written {
    /// From now on: in each folder the one file, or every file where none is named.
    pub fn watch(places: &[(&Path, Option<&str>)]) -> io::Result<Written> {
        // SAFETY: it gives a descriptor that is ours alone.
        let events = unsafe {
            let fd = libc::inotify_init1(libc::IN_NONBLOCK | libc::IN_CLOEXEC);
            if fd < 0 {
                return Err(io::Error::last_os_error());
            }
            File::from_raw_fd(fd)
        };
        let mut files = Vec::new();
        for (folder, file) in places {
            let folder = CString::new(folder.as_os_str().as_bytes())?;
            // SAFETY: it reads a path that ends in a NUL.
            let number = unsafe { libc::inotify_add_watch(events.as_raw_fd(), folder.as_ptr(), libc::IN_MOVED_TO | libc::IN_DELETE) };
            if number < 0 {
                return Err(io::Error::last_os_error());
            }
            files.push((number, file.map(OsString::from)));
        }
        Ok(Written { events, files, is_lost: Cell::new(false) })
    }

    /// Was one of them written or removed since this was last asked, or since
    /// `watch`? Yes too where that cannot be told.
    pub fn is_written(&self) -> bool {
        let (mut events, mut is_one) = ([0; 4096], false);
        loop {
            match (&self.events).read(&mut events) {
                Ok(n) if n > 0 => is_one |= self.has_ours(&events[..n]),
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => return is_one || self.is_lost.get(),
                Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
                _ => {
                    self.is_lost.set(true);
                    return true;
                }
            }
        }
    }

    /// Did `is_written` find that nothing more can be told here? Then no event comes
    /// any more either: whoever waits for one has to end.
    pub fn is_lost(&self) -> bool {
        self.is_lost.get()
    }

    /// `struct inotify_event`, one after the other: the folder's number, what
    /// happened, a cookie, the length of the name, and the name, filled up with
    /// NULs.
    fn has_ours(&self, mut events: &[u8]) -> bool {
        let mut is_one = false;
        while let Some((head, rest)) = events.split_at_checked(16) {
            let field = |i: usize| u32::from_ne_bytes([head[i], head[i + 1], head[i + 2], head[i + 3]]);
            let Some((name, rest)) = rest.split_at_checked(field(12) as usize) else { return true };
            events = rest;
            // Anything else, as events that were lost or a folder that is gone.
            is_one |= field(4) & !(libc::IN_MOVED_TO | libc::IN_DELETE) != 0;
            if field(4) & libc::IN_IGNORED != 0 {
                self.is_lost.set(true);
            }
            let name = OsStr::from_bytes(name.split(|b| *b == 0).next().unwrap_or_default());
            is_one |= self.files.iter().any(|(number, file)| *number == field(0) as i32 && file.as_deref().is_none_or(|f| f == name));
        }
        is_one
    }
}

impl AsRawFd for Written {
    fn as_raw_fd(&self) -> RawFd {
        self.events.as_raw_fd()
    }
}

/// Can be read once `time` is over, the time the computer slept included.
pub fn timer(time: Duration) -> io::Result<File> {
    let zero = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    let end = libc::itimerspec { it_interval: zero, it_value: libc::timespec { tv_sec: time.as_secs() as _, tv_nsec: time.subsec_nanos() as _ } };
    // SAFETY: the first gives a descriptor that is ours alone, the second
    // reads one struct of ours.
    unsafe {
        let fd = libc::timerfd_create(libc::CLOCK_BOOTTIME, libc::TFD_CLOEXEC);
        if fd < 0 {
            return Err(io::Error::last_os_error());
        }
        let timer = File::from_raw_fd(fd);
        if libc::timerfd_settime(fd, 0, &end, std::ptr::null_mut()) < 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(timer)
    }
}

/// A moment, by the two clocks that nobody sets: one runs on while the computer
/// sleeps, the other does not.
#[derive(Clone, Copy, Debug)]
pub struct Moment {
    /// Since the computer's start, its sleep included.
    pub since_start: Duration,
    /// How long it has slept since then: at least, and at most.
    slept: (Duration, Duration),
}

impl Moment {
    pub fn now() -> Moment {
        let clock = |which| {
            let mut t = libc::timespec { tv_sec: 0, tv_nsec: 0 };
            // SAFETY: one struct of ours to fill.
            unsafe { libc::clock_gettime(which, &mut t) };
            Duration::new(t.tv_sec as u64, t.tv_nsec as u32)
        };
        Moment::of(clock(libc::CLOCK_MONOTONIC), clock(libc::CLOCK_BOOTTIME), clock(libc::CLOCK_MONOTONIC))
    }

    /// The clock that stands still in a sleep, read before and after the one that
    /// does not: any time may pass between two readings, and that is no sleep.
    pub fn of(before: Duration, since_start: Duration, after: Duration) -> Moment {
        Moment { since_start, slept: (since_start.saturating_sub(after), since_start.saturating_sub(before)) }
    }

    /// Has the computer slept between `then` and this moment?
    pub fn has_slept_since(&self, then: &Moment) -> bool {
        self.slept.0 > then.slept.1
    }
}
