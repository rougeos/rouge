//! What one connection says, one call after the other: a caller may send the
//! next before the last was read. rouge_peer reads only the first.

use crate::messages::CALL_MAX;
use rouge_peer::ReadError;
use std::io::{ErrorKind, Read};
use std::os::unix::net::UnixStream;
use std::time::{Duration, Instant};

pub struct Calls<'a> {
    pub s: &'a mut UnixStream,
    /// What came after the last call.
    rest: Vec<u8>,
    time: Duration,
}

impl Calls<'_> {
    /// `time` for a call to come whole.
    pub fn new(s: &mut UnixStream, time: Duration) -> Calls<'_> {
        Calls { s, rest: Vec::new(), time }
    }

    /// The first call, which has its time from now on.
    pub fn first(&mut self) -> Result<Vec<u8>, ReadError> {
        self.read(Some(Instant::now() + self.time))
    }

    /// One more, however long it is until it begins.
    pub fn next(&mut self) -> Result<Vec<u8>, ReadError> {
        self.read((!self.rest.is_empty()).then(|| Instant::now() + self.time))
    }

    fn read(&mut self, mut end: Option<Instant>) -> Result<Vec<u8>, ReadError> {
        let mut piece = [0; CALL_MAX];
        loop {
            if let Some(at) = self.rest.iter().position(|b| *b == 0) {
                let rest = self.rest.split_off(at + 1);
                let mut call = std::mem::replace(&mut self.rest, rest);
                call.pop();
                return if call.len() > CALL_MAX { Err(ReadError::TooLong) } else { Ok(call) };
            }
            if self.rest.len() > CALL_MAX {
                return Err(ReadError::TooLong);
            }
            let left = end.map(|end| end.saturating_duration_since(Instant::now()));
            if left.is_some_and(|left| left.is_zero()) {
                return Err(ReadError::Timeout);
            }
            self.s.set_read_timeout(left).map_err(|e| ReadError::Io(e.kind()))?;
            match self.s.read(&mut piece) {
                Ok(0) => return Err(ReadError::Closed),
                Ok(n) => self.rest.extend_from_slice(&piece[..n]),
                Err(e) if e.kind() == ErrorKind::Interrupted => continue,
                Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => return Err(ReadError::Timeout),
                Err(e) => return Err(ReadError::Io(e.kind())),
            }
            end.get_or_insert_with(|| Instant::now() + self.time);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn calls_come_one_after_the_other() {
        let (mut ours, mut its) = UnixStream::pair().unwrap();
        let mut calls = Calls::new(&mut its, Duration::from_millis(200));
        ours.write_all(b"one\0two\0\0thr").unwrap();
        assert_eq!((calls.first(), calls.next(), calls.next()), (Ok(b"one".to_vec()), Ok(b"two".to_vec()), Ok(vec![])));
        let more = std::thread::spawn(move || {
            ours.write_all(b"ee\0").unwrap();
            // Longer than a call has: it did not begin.
            std::thread::sleep(Duration::from_millis(400));
            ours.write_all(b"four\0fi").unwrap();
            ours
        });
        assert_eq!((calls.next(), calls.next()), (Ok(b"three".to_vec()), Ok(b"four".to_vec())));
        let mut ours = more.join().unwrap();
        assert_eq!(calls.next(), Err(ReadError::Timeout));
        ours.write_all(&[b'x'; 2 * CALL_MAX]).unwrap();
        assert_eq!(calls.next(), Err(ReadError::TooLong));
        drop(ours);
        let (ours, mut its) = UnixStream::pair().unwrap();
        assert_eq!(Calls::new(&mut its, Duration::from_millis(50)).first(), Err(ReadError::Timeout));
        drop(ours);
        assert_eq!(Calls::new(&mut its, Duration::from_millis(50)).first(), Err(ReadError::Closed));
    }
}
