//! Bounded reads and writes of NUL-ended messages (Varlink's framing), and
//! connection slots that only a checked caller can take.

use crate::Caller;
use std::collections::HashMap;
use std::io::{self, Read, Write};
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
    Io(io::ErrorKind),
}

/// Read one message ended by a NUL byte, without it: at most `max` bytes,
/// within `time` in all. Bytes after the NUL in the same read are dropped
/// (one call per connection is the pattern of the skeleton).
pub fn read_message(s: &mut UnixStream, max: usize, time: Duration) -> Result<Vec<u8>, ReadError> {
    let end = Instant::now() + time;
    let mut msg = Vec::new();
    let mut chunk = [0u8; 4096];
    loop {
        let left = end.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(ReadError::Timeout);
        }
        s.set_read_timeout(Some(left)).map_err(|e| ReadError::Io(e.kind()))?;
        let room = (max + 1 - msg.len()).min(chunk.len());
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

/// Write one message and its NUL within `time`.
pub fn write_message(s: &mut UnixStream, msg: &[u8], time: Duration) -> io::Result<()> {
    s.set_write_timeout(Some(time))?;
    s.write_all(msg)?;
    s.write_all(&[0])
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
