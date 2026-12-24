//! `signin` in its framed form on the root socket (task T1306), for the
//! sign-in screen's helper: one line, `{"op":"signin","user":U,"length":N}`,
//! then N bytes, the password as it was typed. They are read into the check's
//! locked block (check.rs), so that no string or reader of ours holds them,
//! and the answer says in one word why a sign-in did not happen:
//! `done`, `wrong` or `early` (with `seconds`), `busy`, or `unavailable` with
//! a `reason`: memory, image, repair, account, space, closing, error or
//! request.

use crate::check::{self, Answer, Block};
use crate::form;
use crate::util;
use serde_json::{json, Value};
use std::os::unix::net::UnixStream;
use std::time::{Duration, Instant};

/// How long the password's bytes may take to arrive after their line.
const ARRIVE: Duration = Duration::from_secs(5);

/// The length a framed request's line gives; None for any other request, the
/// sign-in with the password in the line included.
pub fn length(req: &Value) -> Option<usize> {
    if req["op"] != "signin" || req.get("password").is_some() {
        return None;
    }
    // A length out of range is this form all the same, and is refused.
    req.get("length").map(|l| l.as_u64().and_then(|l| usize::try_from(l).ok()).unwrap_or(0))
}

/// What of the password was read with the line, zeroed when dropped.
pub struct Early(Vec<u8>);

impl Early {
    pub fn new(bytes: &[u8]) -> Early {
        Early(bytes.to_vec())
    }

    pub fn bytes(&mut self) -> &mut [u8] {
        &mut self.0
    }
}

impl Drop for Early {
    fn drop(&mut self) {
        util::zero_bytes(&mut self.0);
    }
}

/// A password in its one form, in the locked block.
pub struct Password {
    block: Block,
    len: usize,
}

impl Password {
    pub fn bytes(&mut self) -> &[u8] {
        &self.block.parts().1[..self.len]
    }
}

/// The `length` bytes of the password: `early` (zeroed here), and the rest
/// from `s`. None for a length out of range, bytes past it, text that is not
/// UTF-8, a caller that does not send them in time, or no memory to lock.
pub fn password(s: &mut UnixStream, length: usize, early: &mut [u8]) -> Option<Password> {
    let got = take(s, length, early);
    util::zero_bytes(early);
    got
}

fn take(s: &mut UnixStream, length: usize, early: &[u8]) -> Option<Password> {
    if !(1..=form::MAX).contains(&length) || early.len() > length {
        return None;
    }
    let mut block = Block::new().map_err(|e| eprintln!("signin: the password's memory: {e}")).ok()?;
    let (raw, out) = block.parts();
    raw[..early.len()].copy_from_slice(early);
    check::read_by(s, &mut raw[early.len()..length], Instant::now() + ARRIVE)?;
    let len = form::write(std::str::from_utf8(&raw[..length]).ok()?, out)?;
    util::zero_bytes(raw);
    Some(Password { block, len })
}

/// A sign-in that did not get as far as its password.
pub fn refused(reason: &'static str, error: &str) -> Value {
    json!({"answer": "unavailable", "reason": reason, "error": error})
}

/// The sign-in's result as the framed form answers it. `kind`: what the
/// password check would call it.
pub fn answered(r: Result<Value, String>, kind: Answer) -> Result<Value, Value> {
    let e = match r {
        Ok(mut v) => {
            v["answer"] = json!("done");
            return Ok(v);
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
    Err(v)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn read(length: usize, early: &[u8], rest: &[u8]) -> Option<Vec<u8>> {
        let (mut a, mut b) = UnixStream::pair().unwrap();
        a.write_all(rest).unwrap();
        a.shutdown(std::net::Shutdown::Write).unwrap();
        let mut early = early.to_vec();
        let got = password(&mut b, length, &mut early).map(|mut p| p.bytes().to_vec());
        assert!(early.iter().all(|&c| c == 0), "the early bytes are zeroed");
        got
    }

    #[test]
    fn the_password_is_its_length_from_the_line_and_the_socket() {
        assert_eq!(read(6, b"", b"secret").unwrap(), b"secret");
        assert_eq!(read(6, b"sec", b"ret").unwrap(), b"secret");
        assert_eq!(read(6, b"secret", b"").unwrap(), b"secret");
        // In its one form.
        assert_eq!(read(6, b"", "cafe\u{301}".as_bytes()).unwrap(), "caf\u{e9}".as_bytes());
    }

    #[test]
    fn a_length_that_does_not_hold_is_refused() {
        assert!(read(0, b"", b"").is_none());
        assert!(read(form::MAX + 1, b"", b"x").is_none());
        assert!(read(3, b"secret", b"").is_none(), "bytes past the length");
        assert!(read(7, b"", b"secret").is_none(), "cut short");
        assert!(read(2, b"", &[0xff, 0xfe]).is_none(), "not UTF-8");
    }

    #[test]
    fn only_a_signin_with_a_length_and_no_password_is_framed() {
        let of = |t: &str| length(&serde_json::from_str(t).unwrap());
        assert_eq!(of(r#"{"op":"signin","user":"u","length":6}"#), Some(6));
        assert_eq!(of(r#"{"op":"signin","user":"u","length":-1}"#), Some(0));
        assert_eq!(of(r#"{"op":"signin","user":"u","password":"p","length":6}"#), None);
        assert_eq!(of(r#"{"op":"signin","user":"u","password":"p"}"#), None);
        assert_eq!(of(r#"{"op":"passwd","length":6}"#), None);
    }

    #[test]
    fn the_answer_names_the_reason() {
        let no = |e: &str, k| answered(Err(e.to_string()), k).unwrap_err();
        assert_eq!(no("BadPassword: x", Answer::Wrong(0))["answer"], "wrong");
        assert_eq!(no("NoDiskSpace: x", Answer::Unavailable("error"))["reason"], "space");
        assert_eq!(no("u: no such account", Answer::Unavailable("account"))["reason"], "account");
        assert_eq!(answered(Ok(json!({})), Answer::Right).unwrap()["answer"], "done");
    }
}
