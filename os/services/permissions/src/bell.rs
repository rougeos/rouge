//! A condition variable that a caller who stays can wait on too: it wakes for
//! a change, or when the caller leaves, and for nothing else. A condition
//! variable alone cannot see the second, and would have to look by the clock.

use std::io::{Read, Write};
use std::os::fd::AsRawFd;
use std::os::unix::net::UnixStream;
use std::sync::{Arc, Condvar, Mutex, Weak};
use std::time::Duration;

#[derive(Default)]
pub struct Bell {
    /// For those that hold no connection, or look at theirs by the clock.
    pub condvar: Condvar,
    ears: Mutex<Vec<Weak<UnixStream>>>,
}

/// One caller's. A ring stays in it until it is heard, so that one between the
/// look and the wait is not lost.
pub struct Ear {
    rung: UnixStream,
    _rings: Arc<UnixStream>,
}

impl Bell {
    pub fn notify_all(&self) {
        self.condvar.notify_all();
        // A full one has been rung already.
        self.ears.lock().unwrap_or_else(|e| e.into_inner()).retain(|ear| ear.upgrade().map(|s| (&*s).write(&[0])).is_some());
    }

    pub fn listen(&self) -> std::io::Result<Ear> {
        let (rings, rung) = UnixStream::pair()?;
        rings.set_nonblocking(true)?;
        rung.set_nonblocking(true)?;
        let rings = Arc::new(rings);
        self.ears.lock().unwrap_or_else(|e| e.into_inner()).push(Arc::downgrade(&rings));
        Ok(Ear { rung, _rings: rings })
    }
}

impl Ear {
    /// Until it is rung, `caller` leaves, or `time` is over, if there is one.
    pub fn wait(&mut self, caller: &UnixStream, time: Option<Duration>) {
        // Up to the next millisecond: poll would end early, again and again.
        let time = time.map_or(-1, |t| t.as_nanos().div_ceil(1_000_000).min(i32::MAX as u128) as libc::c_int);
        // Of the caller, only that it left: what it sends is not looked at.
        let mut p = [(caller.as_raw_fd(), 0), (self.rung.as_raw_fd(), libc::POLLIN)].map(|(fd, events)| libc::pollfd { fd, events, revents: 0 });
        // SAFETY: two pollfds, for descriptors that are open.
        if unsafe { libc::poll(p.as_mut_ptr(), 2, time) } < 0 {
            std::thread::sleep(Duration::from_millis(100)); // not a reason to turn in circles
        }
        while self.rung.read(&mut [0; 64]).is_ok_and(|n| n > 0) {}
    }
}
