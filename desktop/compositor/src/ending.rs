//! `com.rougeos.Session.Ending()` on `$XDG_RUNTIME_DIR/rouge-compositor/session`
//! (T426; specs/34-session.md, section 5): the account service says that the
//! session ends, before it ends the first program, and waits for the answer for a
//! moment. It comes once what is open is on the disk, or cannot be within `ANSWERS`
//! (restore.rs). The word cannot be taken back.
//!
//! - **Varlink:** one JSON object, ended by a zero byte, and one back. Of the
//!   protocol there is what this one call needs: a connection has one call, and is
//!   closed after its answer. Another method is told that there is none.
//! - **Who may call:** the person's own programs, and root's. The folder is theirs
//!   alone (0700), and who is on the other end is looked at too. One of theirs that
//!   calls it stops the record for a while, and no longer (restore.rs, `STAYS`).
//! - **Bounds:** `CALLERS` at once, a call of `LONGEST` bytes, `WITHIN` to make it.
//!   Past any of them the connection is closed.
//! - **Only in a session:** a compositor in a window or without a screen would take
//!   the place of the session's own.

use std::{
    io::{ErrorKind, Read, Write},
    os::{fd::AsRawFd, unix::net::UnixStream},
    path::Path,
    time::Duration,
};

use smithay::reexports::calloop::{
    Interest, LoopHandle, Mode, PostAction,
    generic::Generic,
    timer::{TimeoutAction, Timer},
};

use crate::{
    record,
    socket_file::{self, ControlFile},
    state::Comp,
};

const NAME: &str = "session";
const CALLERS: usize = 8;
const LONGEST: usize = 4096;
const WITHIN: Duration = Duration::from_secs(1);
/// How long the account service waits for the answer (specs/34-session.md).
const ANSWERS: Duration = Duration::from_millis(800);

const DONE: &[u8] = b"{\"parameters\":{}}\0";
const NO_METHOD: &[u8] = b"{\"error\":\"org.varlink.service.MethodNotFound\",\"parameters\":{}}\0";
const NO_CALL: &[u8] = b"{\"error\":\"org.varlink.service.InvalidParameter\",\"parameters\":{\"parameter\":\"method\"}}\0";

/// The connections of now.
#[derive(Default)]
pub struct Callers {
    all: Vec<(u64, UnixStream, Vec<u8>)>,
    last: u64,
}

/// (What else is in a call says nothing here.)
#[derive(serde::Deserialize)]
struct Call {
    method: String,
}

/// The answer to a whole call; None: that the session ends, which takes a moment.
fn refusal(call: &[u8]) -> Option<&'static [u8]> {
    match serde_json::from_slice::<Call>(call) {
        Ok(call) if call.method == "com.rougeos.Session.Ending" => None,
        Ok(_) => Some(NO_METHOD),
        Err(_) => Some(NO_CALL),
    }
}

/// The user on the other end.
fn peer(stream: &UnixStream) -> Option<u32> {
    let mut who = libc::ucred { pid: 0, uid: 0, gid: 0 };
    let mut size = std::mem::size_of::<libc::ucred>() as libc::socklen_t;
    // SAFETY: writes one ucred into a value of its size.
    let r = unsafe { libc::getsockopt(stream.as_raw_fd(), libc::SOL_SOCKET, libc::SO_PEERCRED, (&raw mut who).cast(), &mut size) };
    (r == 0).then_some(who.uid)
}

/// The socket, for as long as what is returned is kept.
pub fn listen(runtime: &Path, handle: &LoopHandle<'static, Comp>) -> std::io::Result<ControlFile> {
    // SAFETY: it cannot fail.
    let person = unsafe { libc::getuid() };
    let dir = record::own(runtime, person).map_err(std::io::Error::other)?;
    let (listener, file) = socket_file::bind(&dir.join(NAME), runtime)?;
    handle
        .insert_source(Generic::new(listener, Interest::READ, Mode::Edge), move |_, listener, state| {
            loop {
                match listener.accept() {
                    Ok((stream, _)) => {
                        let is_theirs = peer(&stream).is_some_and(|uid| uid == person || uid == 0);
                        if is_theirs && let Err(e) = state.caller_comes(stream) {
                            tracing::warn!("the session's socket: {e}");
                        }
                    }
                    Err(e) if e.kind() == ErrorKind::Interrupted => {}
                    // (No descriptor left, say: it is tried again as another comes.)
                    Err(_) => return Ok(PostAction::Continue),
                }
            }
        })
        .map_err(|e| std::io::Error::other(e.to_string()))?;
    Ok(file)
}

impl Comp {
    fn caller_comes(&mut self, stream: UnixStream) -> std::io::Result<()> {
        if self.callers.all.len() >= CALLERS {
            return Ok(());
        }
        stream.set_nonblocking(true)?;
        self.callers.last += 1;
        let n = self.callers.last;
        let said = |e: smithay::reexports::calloop::Error| std::io::Error::other(e.to_string());
        let its = Generic::new(stream.try_clone()?, Interest::READ, Mode::Level);
        self.handle.insert_source(its, move |_, _, state| Ok(if state.caller_says(n) { PostAction::Continue } else { PostAction::Remove })).map_err(|e| said(e.error))?;
        self.callers.all.push((n, stream, Vec::new()));
        let late = move |_, _: &mut (), state: &mut Comp| {
            state.caller_goes(n);
            TimeoutAction::Drop
        };
        if let Err(e) = self.handle.insert_source(Timer::from_duration(WITHIN), late) {
            self.caller_goes(n);
            return Err(said(e.error));
        }
        Ok(())
    }

    /// (Its source ends as the socket is shut.)
    fn caller_goes(&mut self, n: u64) -> Option<UnixStream> {
        let at = self.callers.all.iter().position(|(o, ..)| *o == n)?;
        let (_, stream, _) = self.callers.all.remove(at);
        let _ = stream.shutdown(std::net::Shutdown::Read);
        Some(stream)
    }

    /// Whether more of its call is waited for.
    fn caller_says(&mut self, n: u64) -> bool {
        let Some((_, stream, call)) = self.callers.all.iter_mut().find(|(o, ..)| *o == n) else { return false };
        let mut chunk = [0; LONGEST];
        let is_open = match stream.read(&mut chunk) {
            Ok(0) => false,
            Ok(read) => {
                call.extend_from_slice(&chunk[..read]);
                true
            }
            Err(e) => matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::Interrupted),
        };
        let end = call.iter().position(|b| *b == 0);
        if is_open && end.is_none() && call.len() < LONGEST {
            return true;
        }
        let refused = end.map(|end| refusal(&call[..end]));
        let Some(mut stream) = self.caller_goes(n) else { return false };
        // (An answer fits into the socket's empty buffer, or nobody is there.)
        match refused {
            Some(Some(why)) => _ = stream.write_all(why),
            Some(None) => self.end_told("the account service", true, ANSWERS, Box::new(move || _ = stream.write_all(DONE))),
            None => {}
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_method_is_known() {
        assert_eq!(refusal(br#"{"method":"com.rougeos.Session.Ending","parameters":{}}"#), None);
        assert_eq!(refusal(br#"{"method":"com.rougeos.Session.Ending"}"#), None);
        assert_eq!(refusal(br#"{"method":"org.varlink.service.GetInfo"}"#), Some(NO_METHOD));
        for bad in [&b""[..], b"{}", b"[]", b"{\"method\":3}", b"\xff"] {
            assert_eq!(refusal(bad), Some(NO_CALL), "{bad:?}");
        }
        for answer in [DONE, NO_METHOD, NO_CALL] {
            let (end, text) = answer.split_last().unwrap();
            assert!(*end == 0 && serde_json::from_slice::<serde_json::Value>(text).unwrap().is_object());
        }
    }

    #[test]
    fn who_is_on_the_other_end_is_known() {
        let (a, _b) = UnixStream::pair().unwrap();
        assert_eq!(peer(&a), Some(unsafe { libc::getuid() }));
    }
}
