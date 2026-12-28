//! Bounded reads and writes of NUL-ended messages (Varlink's framing), and
//! connection slots that only a checked caller can take.

use crate::Caller;
use std::collections::HashMap;
use std::io::{self, Read};
use std::os::fd::AsRawFd;
use std::os::unix::net::UnixStream;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

#[derive(Debug, PartialEq, Eq)]
pub enum ReadError {
    /// More than the bound before the end of the message.
    TooLong,
    /// The whole message did not arrive in time (counted for the whole
    /// message, not per read, so a caller sending one byte at a time does
    /// not hold the connection for ever).
    Timeout,
    /// The caller closed the connection before the end of a message.
    Closed,
    /// [`crate::read_secret`] alone: no locked memory to read into.
    NoMemory(io::ErrorKind),
    Io(io::ErrorKind),
}

/// Read one message ended by a NUL byte, without it: at most `max` bytes,
/// within `time` in all.
///
/// One call per connection: bytes that arrive after the NUL in the same
/// read are dropped. A connection that carries several calls (Varlink's
/// `more`, or a client that sends its next call before the reply) needs a
/// reader that keeps those bytes for the next message; this crate has none.
pub fn read_message(s: &mut UnixStream, max: usize, time: Duration) -> Result<Vec<u8>, ReadError> {
    let deadline = Deadline::new(time);
    let mut msg = Vec::new();
    let mut chunk = [0u8; 4096];
    loop {
        let left = deadline.left().ok_or(ReadError::Timeout)?;
        s.set_read_timeout(Some(left)).map_err(|e| ReadError::Io(e.kind()))?;
        let room = max.saturating_add(1).saturating_sub(msg.len()).min(chunk.len());
        let n = match s.read(&mut chunk[..room]) {
            Ok(0) => return Err(ReadError::Closed),
            Ok(n) => n,
            Err(e) if matches!(e.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut) => return Err(ReadError::Timeout),
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(ReadError::Io(e.kind())),
        };
        if let Some(i) = chunk[..n].iter().position(|b| *b == 0) {
            msg.extend_from_slice(&chunk[..i]);
            return if msg.len() > max { Err(ReadError::TooLong) } else { Ok(msg) };
        }
        msg.extend_from_slice(&chunk[..n]);
        if msg.len() > max {
            return Err(ReadError::TooLong);
        }
    }
}

/// Write one message and its NUL within `time` in all (not per write: a
/// caller that reads a little at a time does not hold the connection for
/// ever). A message not written in time is an error of kind `TimedOut`;
/// nothing is sent after the deadline, but what was sent before it stays
/// sent, so the peer may have part of the message.
///
/// It waits with poll() and sends without blocking: a blocking write() on a
/// Unix socket waits up to its send timeout for each buffer it fills, so a
/// slow reader keeps one write() going however long (seen in T213's test).
pub fn write_message(s: &mut UnixStream, msg: &[u8], time: Duration) -> io::Result<()> {
    write_message_by(s, msg, &Deadline::new(time))
}

pub(crate) fn write_message_by(s: &mut UnixStream, msg: &[u8], deadline: &Deadline) -> io::Result<()> {
    let mut buf = Vec::with_capacity(msg.len() + 1);
    buf.extend_from_slice(msg);
    buf.push(0);
    let fd = s.as_raw_fd();
    let mut done = 0;
    while done < buf.len() {
        let left = deadline.left().ok_or_else(|| io::Error::from(io::ErrorKind::TimedOut))?;
        let ms = left.as_millis().clamp(1, libc::c_int::MAX as u128) as libc::c_int;
        let mut p = libc::pollfd { fd, events: libc::POLLOUT, revents: 0 };
        // SAFETY: one pollfd of ours.
        let r = unsafe { libc::poll(&mut p, 1, ms) };
        if r < 0 {
            let e = io::Error::last_os_error();
            if e.kind() == io::ErrorKind::Interrupted {
                continue;
            }
            return Err(e);
        }
        if r == 0 {
            continue; // the deadline is checked at the top
        }
        // Ready, but perhaps after the end: nothing is sent past it.
        if deadline.left().is_none() {
            return Err(io::ErrorKind::TimedOut.into());
        }
        // SAFETY: a send of our own buffer, without waiting.
        let n = unsafe { libc::send(fd, buf[done..].as_ptr().cast(), buf.len() - done, libc::MSG_DONTWAIT | libc::MSG_NOSIGNAL) };
        if n < 0 {
            let e = io::Error::last_os_error();
            if matches!(e.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted) {
                continue;
            }
            return Err(e);
        }
        done += n as usize;
    }
    Ok(())
}

/// A point in time `time` from now; a time too long to add means no end.
pub(crate) struct Deadline {
    end: Option<Instant>,
    now: fn() -> Instant,
}

impl Deadline {
    pub(crate) fn new(time: Duration) -> Deadline {
        Deadline::by_clock(time, Instant::now)
    }

    /// The same with another clock, for the tests.
    pub(crate) fn by_clock(time: Duration, now: fn() -> Instant) -> Deadline {
        Deadline { end: now().checked_add(time), now }
    }

    /// What is left, or None once it has passed (never zero: a zero
    /// timeout means "none" to the socket calls).
    pub(crate) fn left(&self) -> Option<Duration> {
        match self.end {
            None => Some(Duration::from_secs(u32::MAX as u64)),
            Some(end) => Some(end.saturating_duration_since((self.now)())).filter(|d| !d.is_zero()),
        }
    }
}

/// Connections held at once, per user ID and in all. Root's are counted
/// apart, so that users holding every slot they may cannot lock root out.
#[derive(Clone)]
pub struct Slots {
    held: Arc<Mutex<HashMap<u32, usize>>>,
    per_uid: usize,
    total: usize,
}

/// A held slot; given back when dropped.
pub struct Slot {
    held: Arc<Mutex<HashMap<u32, usize>>>,
    uid: u32,
}

impl Slots {
    pub fn new(per_uid: usize, total: usize) -> Slots {
        Slots { held: Arc::default(), per_uid, total }
    }

    /// The most slots held at once: `total` for everyone but root, and
    /// root's own `per_uid`.
    pub fn most(&self) -> usize {
        self.total.saturating_add(self.per_uid)
    }

    /// A slot for a checked caller, or None if its user or everyone but
    /// root is at the limit. Takes a [`Caller`], which only the check makes:
    /// a refused or unchecked connection cannot hold one.
    pub fn take(&self, c: &Caller) -> Option<Slot> {
        let uid = c.uid();
        let mut m = self.held.lock().unwrap_or_else(|e| e.into_inner());
        let others: usize = m.iter().filter(|(u, _)| **u != 0).map(|(_, n)| *n).sum();
        let mine = m.get(&uid).copied().unwrap_or(0);
        if mine >= self.per_uid || (uid != 0 && others >= self.total) {
            return None;
        }
        m.insert(uid, mine + 1);
        Some(Slot { held: self.held.clone(), uid })
    }
}

impl Drop for Slot {
    fn drop(&mut self) {
        let mut m = self.held.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(n) = m.get_mut(&self.uid) {
            *n -= 1;
            if *n == 0 {
                m.remove(&self.uid);
            }
        }
    }
}
