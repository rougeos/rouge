//! A condition variable that a caller who stays can wait on too: it wakes for
//! a change, or when the caller leaves, and for nothing else. A condition
//! variable alone cannot see the second, and would have to look by the clock.

use std::fs::File;
use std::io::{Read, Write};
use std::os::fd::{AsRawFd, FromRawFd};
use std::os::unix::net::UnixStream;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, Weak};
use std::time::{Duration, Instant};

#[derive(Default)]
pub struct Bell {
    /// For those that hold no connection, or look at theirs by the clock.
    pub condvar: Condvar,
    ears: Mutex<Vec<Weak<File>>>,
}

/// One caller's. A ring stays in it until it is heard, so that one between the
/// look and the wait is not lost.
pub struct Ear {
    /// An eventfd: a counter that a ring adds to and one read clears.
    rung: Arc<File>,
}

impl Bell {
    fn ears(&self) -> MutexGuard<'_, Vec<Weak<File>>> {
        self.ears.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn notify_all(&self) {
        self.condvar.notify_all();
        // A write fails only where the counter is full, which is rung already.
        self.ears().retain(|ear| ear.upgrade().map(|f| (&*f).write(&1u64.to_ne_bytes())).is_some());
    }

    pub fn listen(&self) -> std::io::Result<Ear> {
        // SAFETY: no pointers; the descriptor it gives is nobody else's.
        let fd = unsafe { libc::eventfd(0, libc::EFD_CLOEXEC | libc::EFD_NONBLOCK) };
        if fd < 0 {
            return Err(std::io::Error::last_os_error());
        }
        // SAFETY: as above, and it is open.
        let rung = Arc::new(unsafe { File::from_raw_fd(fd) });
        let mut ears = self.ears();
        // Of those that left: with no ring nobody else takes them away.
        ears.retain(|ear| ear.strong_count() > 0);
        ears.push(Arc::downgrade(&rung));
        Ok(Ear { rung })
    }

    #[cfg(test)]
    pub fn entries(&self) -> usize {
        self.ears().len()
    }
}

impl Ear {
    /// Until it is rung, `caller` leaves, or `end` is there, if there is one.
    pub fn wait(&mut self, caller: &UnixStream, end: Option<Instant>) {
        let time = end.map(|end| end.saturating_duration_since(Instant::now()));
        // Up to the next millisecond: poll would end early, again and again.
        let time = time.map_or(-1, |t| t.as_nanos().div_ceil(1_000_000).min(i32::MAX as u128) as libc::c_int);
        // Of the caller, only that it left: what it sends is not looked at.
        let mut p = [(caller.as_raw_fd(), 0), (self.rung.as_raw_fd(), libc::POLLIN)].map(|(fd, events)| libc::pollfd { fd, events, revents: 0 });
        // SAFETY: two pollfds, for descriptors that are open.
        if unsafe { libc::poll(p.as_mut_ptr(), 2, time) } < 0 {
            std::thread::sleep(Duration::from_millis(100)); // not a reason to turn in circles
        }
        let _ = (&*self.rung).read(&mut [0; 8]);
    }
}
