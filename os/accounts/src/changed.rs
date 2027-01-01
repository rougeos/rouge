//! What wakes the sign-in screen's list (greet.rs, `list`): whoever changes
//! something that the list says rings after the change, and the kernel says
//! when a mount comes or goes.
//!
//! What the list says, and what tells of a change:
//!
//! - which accounts there are, their names, `old_layout`: the records
//!   (store.rs).
//! - `last`, `unsaved`: the notes (store.rs).
//! - open, closed: the folder's mount (the mounts of this process).
//! - closing: a sign-out under way (space.rs, `Moving`) and the mark of a close
//!   (folder.rs).
//! - opening: the volume's mapping (luks.rs).
//! - `active` or `open`: which desktops a change can bring (between.rs).
//!
//! What another program changes of the records or the mappings is told by
//! nothing: the list looks by itself now and then.

use std::fs::File;
use std::io::{self, Read, Write};
use std::os::fd::{AsRawFd, FromRawFd, RawFd};
use std::sync::{Arc, Mutex, MutexGuard, Weak};
use std::time::{Duration, Instant};

#[derive(Default)]
pub struct Bell {
    ears: Mutex<Vec<Weak<File>>>,
}

/// The service's.
pub static LIST: Bell = Bell { ears: Mutex::new(Vec::new()) };

#[cfg(test)]
thread_local!(pub static RUNG: std::cell::Cell<u32> = const { std::cell::Cell::new(0) });

/// The list may read differently from here on. It waits for nobody.
pub fn ring() {
    #[cfg(test)]
    RUNG.with(|r| r.set(r.get() + 1));
    LIST.ring();
}

/// One connection's.
pub struct Ear {
    /// An eventfd: a counter that a ring adds to and one read clears. One that
    /// was not heard yet stays, so that none is lost between a look and a wait.
    rung: Arc<File>,
    mounts: File,
}

/// Of the caller only that it left: what it sends is not looked at.
fn leaving(caller: RawFd, leader: RawFd) -> [libc::pollfd; 2] {
    [(caller, 0), (leader, libc::POLLIN)].map(|(fd, events)| libc::pollfd { fd, events, revents: 0 })
}

/// Until the other end of `caller` closes, the process of `leader` ends, or
/// `end` is there: no bell and no mount ends this.
pub fn wait_for_leaving(caller: RawFd, leader: RawFd, end: Instant) {
    poll_until(&mut leaving(caller, leader), end);
}

/// Until one of `p` has something, or `end` is there. A signal does not end
/// it. Any other failure takes a second, so that nothing turns in circles.
fn poll_until(p: &mut [libc::pollfd], end: Instant) {
    loop {
        let left = end.saturating_duration_since(Instant::now());
        // Up to the next millisecond: poll would end early, again and again.
        let left = left.as_nanos().div_ceil(1_000_000).min(i32::MAX as u128) as libc::c_int;
        // SAFETY: as many pollfds as said, for descriptors that are open.
        if unsafe { libc::poll(p.as_mut_ptr(), p.len() as _, left) } >= 0 {
            return;
        }
        if io::Error::last_os_error().kind() != io::ErrorKind::Interrupted {
            return std::thread::sleep(Duration::from_secs(1));
        }
    }
}

impl Bell {
    fn ears(&self) -> MutexGuard<'_, Vec<Weak<File>>> {
        self.ears.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn ring(&self) {
        // A write fails only where the counter is full, which is rung already.
        self.ears().retain(|ear| ear.upgrade().map(|f| (&*f).write(&1u64.to_ne_bytes())).is_some());
    }

    pub fn listen(&self) -> io::Result<Ear> {
        // Of the mounts, what comes from here on: before the first look.
        let mounts = File::open("/proc/self/mountinfo")?;
        // SAFETY: no pointers; the descriptor it gives is nobody else's.
        let fd = unsafe { libc::eventfd(0, libc::EFD_CLOEXEC | libc::EFD_NONBLOCK) };
        if fd < 0 {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: as above, and it is open.
        let rung = Arc::new(unsafe { File::from_raw_fd(fd) });
        let mut ears = self.ears();
        // Of those that left: with no ring nobody else takes them away.
        ears.retain(|ear| ear.strong_count() > 0);
        ears.push(Arc::downgrade(&rung));
        Ok(Ear { rung, mounts })
    }
}

impl Ear {
    /// Until it is rung, a mount comes or goes, the other end of `caller`
    /// closes, the process of `leader` ends, or `end` is there.
    pub fn wait(&mut self, caller: RawFd, leader: RawFd, end: Instant) {
        let [caller, leader] = leaving(caller, leader);
        let rung = libc::pollfd { fd: self.rung.as_raw_fd(), events: libc::POLLIN, revents: 0 };
        let mounts = libc::pollfd { fd: self.mounts.as_raw_fd(), events: libc::POLLPRI, revents: 0 };
        let mut p = [caller, leader, rung, mounts];
        poll_until(&mut p, end);
        let _ = (&*self.rung).read(&mut [0; 8]);
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// How often `change` rang.
    pub fn rings(change: impl FnOnce()) -> u32 {
        let before = RUNG.with(|r| r.get());
        change();
        RUNG.with(|r| r.get()) - before
    }

    #[test]
    fn a_sign_out_rings_as_it_begins_and_as_it_ends() {
        let mut moving = None;
        assert_eq!(rings(|| moving = Some(crate::space::Moving::begin("ring", true))), 1);
        assert_eq!(rings(|| drop(moving)), 1);
    }

    #[test]
    fn a_signal_does_not_end_a_wait_early() {
        extern "C" fn nothing(_: libc::c_int) {}
        let signal = libc::SIGRTMIN() + 5;
        // SAFETY: a zeroed action with a handler that does nothing, and no
        // SA_RESTART.
        unsafe {
            let mut action: libc::sigaction = std::mem::zeroed();
            action.sa_sigaction = nothing as extern "C" fn(libc::c_int) as usize;
            assert_eq!(libc::sigaction(signal, &action, std::ptr::null_mut()), 0);
        }
        let began = Instant::now();
        let waiting = std::thread::spawn(move || {
            // Descriptors below 0 are passed over: only the time ends it.
            wait_for_leaving(-1, -1, began + Duration::from_secs(1));
            began.elapsed()
        });
        std::thread::sleep(Duration::from_millis(300));
        // SAFETY: a thread that is not joined yet.
        assert_eq!(unsafe { libc::pthread_kill(std::os::unix::thread::JoinHandleExt::as_pthread_t(&waiting), signal) }, 0);
        let took = waiting.join().unwrap();
        assert!((Duration::from_secs(1)..Duration::from_millis(1500)).contains(&took), "{took:?}");
    }

    #[test]
    fn one_that_left_leaves_no_entry() {
        let bell = Bell::default();
        (0..5).for_each(|_| drop(bell.listen().unwrap()));
        let _there = bell.listen().unwrap();
        assert_eq!(bell.ears().len(), 1);
    }
}
