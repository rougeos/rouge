//! The sign-in screen's password (task T1306, greet.rs): the bytes as they
//! were typed, read straight into the check's locked block (check.rs) and put
//! into their one form there, so that no string or reader of ours holds them;
//! and the word that says why a sign-in did not happen: `done`, `wrong` or
//! `early` (with `seconds`), `busy`, or `unavailable` with a `reason`: memory,
//! image, repair, account, space, closing, error or request.

use crate::check::{self, Answer, Block};
use crate::form;
use crate::util;
use serde_json::{json, Value};
use std::os::unix::net::UnixStream;
use std::time::{Duration, Instant};

/// How long the password's bytes may take to arrive after their line.
const ARRIVE: Duration = Duration::from_secs(5);

/// A password in its one form, in the locked block.
pub struct Password {
    block: Block,
    len: usize,
}

impl Password {
    /// Made of the first `length` bytes of `block`. None where they are none or
    /// not UTF-8.
    pub(crate) fn formed(mut block: Block, length: usize) -> Option<Password> {
        let (raw, out) = block.parts();
        let text = std::str::from_utf8(&raw[..length]).ok().filter(|t| !t.is_empty())?;
        let len = form::write(text, out)?;
        util::zero_bytes(raw);
        Some(Password { block, len })
    }

    pub fn bytes(&mut self) -> &[u8] {
        &self.block.parts().1[..self.len]
    }
}

/// The `length` bytes of the password from `s`. None for a length out of
/// range, text that is not UTF-8, a caller that does not send them in time, or
/// no memory to lock.
pub fn password(s: &mut UnixStream, length: usize) -> Option<Password> {
    password_by(s, length, Instant::now() + ARRIVE)
}

/// As `password`, all of it there by `end`.
pub(crate) fn password_by(s: &mut UnixStream, length: usize, end: Instant) -> Option<Password> {
    if !(1..=form::MAX).contains(&length) {
        return None;
    }
    let mut block = Block::new().map_err(|e| rouge_peer::log!("signin: the password's memory: {e}")).ok()?;
    check::read_by(s, &mut block.parts().0[..length], end)?;
    Password::formed(block, length)
}

/// A sign-in that did not get as far as its password.
pub fn refused(reason: &'static str, error: &str) -> Value {
    json!({"answer": "unavailable", "reason": reason, "error": error})
}

/// The sign-in's result as the sign-in screen is told it. `kind`: what the
/// password check would call it.
pub fn answered(r: Result<Value, String>, kind: Answer) -> Value {
    let e = match r {
        Ok(mut v) => {
            v["answer"] = json!("done");
            return v;
        }
        Err(e) => e,
    };
    let mut v = match kind {
        // The check says "right" for no error.
        Answer::Right => json!({"answer": "unavailable", "reason": "error"}),
        Answer::Wrong(s) => json!({"answer": "wrong", "seconds": s}),
        Answer::Early(s) => json!({"answer": "early", "seconds": s}),
        Answer::Busy => json!({"answer": "busy"}),
        Answer::Unavailable(why) => {
            // A sign-in writes, so it can also lack room.
            let why = if e.starts_with("NoDiskSpace") { "space" } else { why };
            json!({"answer": "unavailable", "reason": why})
        }
    };
    v["error"] = json!(e);
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn read(length: usize, sent: &[u8]) -> Option<Vec<u8>> {
        let (mut a, mut b) = UnixStream::pair().unwrap();
        a.write_all(sent).unwrap();
        a.shutdown(std::net::Shutdown::Write).unwrap();
        password(&mut b, length).map(|mut p| p.bytes().to_vec())
    }

    #[test]
    fn the_password_is_its_length_in_its_one_form() {
        assert_eq!(read(6, b"secret").unwrap(), b"secret");
        // What follows it is left where it is.
        assert_eq!(read(3, b"secret").unwrap(), b"sec");
        assert_eq!(read(6, "cafe\u{301}".as_bytes()).unwrap(), "caf\u{e9}".as_bytes());
        // A spelling at the limit whose form is longer than it came.
        let long = "\u{958}".repeat(form::MAX / 3);
        assert!(read(long.len(), long.as_bytes()).unwrap().len() > long.len());
    }

    #[test]
    fn a_length_that_does_not_hold_is_refused() {
        assert!(read(0, b"").is_none());
        assert!(read(form::MAX + 1, &[b'x'; 16]).is_none());
        assert!(read(6, b"sec").is_none(), "fewer bytes than said");
        assert!(read(2, b"\xff\xfe").is_none(), "not UTF-8");
    }
}
