//! What a prepared call waits for beside its caller: a change of who is in
//! front, and the end of its time.

use std::ffi::CString;
use std::fs::File;
use std::io::{self, Read};
use std::os::fd::{AsRawFd, FromRawFd, RawFd};
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use std::time::Duration;

/// The folder in which the login service writes a seat's file anew, by a
/// rename, at each change of who is in front. Its library's own monitor
/// (sd_login_monitor_new) watches the same two events. The file is written at
/// a few other moments too, as when a session behind begins or ends. They are
/// not told apart: the kernel makes one event of two alike, so one may be a
/// change away and back, with the same person in front after it.
pub struct Seat(File);

impl Seat {
    pub fn watch(folder: &Path) -> io::Result<Seat> {
        let folder = CString::new(folder.as_os_str().as_bytes())?;
        // SAFETY: the first gives a descriptor that is ours alone, the second
        // reads a path that ends in a NUL.
        unsafe {
            let fd = libc::inotify_init1(libc::IN_NONBLOCK | libc::IN_CLOEXEC);
            if fd < 0 {
                return Err(io::Error::last_os_error());
            }
            let seat = Seat(File::from_raw_fd(fd));
            if libc::inotify_add_watch(fd, folder.as_ptr(), libc::IN_MOVED_TO | libc::IN_DELETE) < 0 {
                return Err(io::Error::last_os_error());
            }
            Ok(seat)
        }
    }

    /// Was it written since `watch`?
    pub fn is_written(&self) -> bool {
        !matches!((&self.0).read(&mut [0; 4096]), Err(e) if e.kind() == io::ErrorKind::WouldBlock)
    }
}

impl AsRawFd for Seat {
    fn as_raw_fd(&self) -> RawFd {
        self.0.as_raw_fd()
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
