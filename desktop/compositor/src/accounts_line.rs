//! A connection to the account service that is kept (T1516, T2326): how it is
//! opened, read and lost. What its lines mean is its holder's, check.rs.
//!
//! - **Connecting** is the one step that can wait, so it has a thread of its own,
//!   which ends with it and never sees a password. All else is in the event loop,
//!   and waits for nothing.
//! - **It has a number.** What is still in the loop's hands of one that has gone is
//!   told by it.
//! - **One that is lost** is opened again, after a pause that grows until the
//!   service has said that it answers.

use std::{
    fmt::Display,
    io::{self, Read},
    net::Shutdown,
    os::unix::net::UnixStream,
    path::PathBuf,
    time::Duration,
};

use smithay::reexports::calloop::{
    Interest, Mode, PostAction, RegistrationToken,
    channel::{self, Sender},
    generic::Generic,
    timer::{TimeoutAction, Timer},
};

use crate::{password::Password, state::Comp};

/// The pause before a lost connection is opened again: the first, twice as long
/// each time, and the longest.
const PAUSE: Duration = Duration::from_secs(1);
const PAUSE_MAX: Duration = Duration::from_secs(60);
/// The longest line of the service's.
const HEARD_MAX: usize = 256;
/// Why a connection ends on which the service says what nobody asked for.
pub const TURN: &str = "the service spoke out of turn";

/// Whose connection it is: where it is kept, and who is told what comes of it.
#[derive(Clone, Copy)]
pub struct Holder {
    pub line: fn(&mut Comp) -> &mut AccountsLine,
    /// One line of the service's. Err: the connection ends, and why.
    pub said: fn(&mut Comp, &[u8]) -> Result<(), &'static str>,
    /// It could not be made, or is to end, or has. Nothing has been done about it
    /// (`accounts_lost`).
    pub lost: fn(&mut Comp, &dyn Display),
}

#[derive(Default)]
enum At {
    #[default]
    Closed,
    /// Its thread is at work.
    Opening,
    Open(Open),
    /// Lost, and opened again when this timer ends.
    Lost(RegistrationToken),
}

struct Open {
    number: u64,
    stream: UnixStream,
    /// The service has said that it answers.
    is_ready: bool,
    /// The line not yet whole.
    heard: Vec<u8>,
}

pub struct AccountsLine {
    /// Where to connect, and the way in for the connections that were opened.
    /// None: there is nobody to ask here.
    service: Option<(PathBuf, Sender<io::Result<UnixStream>>)>,
    at: At,
    /// The last connection's.
    number: u64,
    pause: Duration,
    /// The last connection was lost, or could not be made.
    is_lost: bool,
}

impl Default for AccountsLine {
    fn default() -> Self {
        AccountsLine { service: None, at: At::Closed, number: 0, pause: PAUSE, is_lost: false }
    }
}

impl AccountsLine {
    /// Whether there is a service to connect to here.
    pub fn has_service(&self) -> bool {
        self.service.is_some()
    }

    /// Whether the service answers on it now.
    pub fn is_ready(&self) -> bool {
        matches!(&self.at, At::Open(open) if open.is_ready)
    }

    /// Whether the last connection was lost, with no other yet that is answered.
    pub fn is_lost(&self) -> bool {
        self.is_lost
    }

    /// The service has said that it answers. Err: it had said so.
    pub fn answers(&mut self) -> Result<(), &'static str> {
        match &mut self.at {
            At::Open(open) if !open.is_ready => open.is_ready = true,
            _ => return Err(TURN),
        }
        (self.pause, self.is_lost) = (PAUSE, false);
        Ok(())
    }

    /// Asks, with what was typed (password.rs, `send`). Err: the connection is to
    /// end, and why.
    pub fn ask(&self, asks: &str, password: &mut Password) -> Result<(), &'static str> {
        let At::Open(open) = &self.at else { return Err("there is no connection") };
        // What the service has said by now is no answer to this.
        let is_silent = open.heard.is_empty() && (&open.stream).read(&mut [0]).is_err_and(|e| e.kind() == io::ErrorKind::WouldBlock);
        if !is_silent {
            return Err(TURN);
        }
        if password.send(&open.stream, asks) { Ok(()) } else { Err("the request was not taken whole") }
    }

    /// It ends now: the service reads its end, and the event loop's own copy of it
    /// wakes and goes.
    pub fn close(&mut self) {
        if let At::Open(open) = &self.at {
            let _ = open.stream.shutdown(Shutdown::Both);
            self.at = At::Closed;
        }
    }

    /// The connection of that number, if it is still the one.
    fn open(&mut self, number: u64) -> Option<&mut Open> {
        match &mut self.at {
            At::Open(open) if open.number == number => Some(open),
            _ => None,
        }
    }
}

impl Open {
    /// Takes what the service has said by now. Err: that was the connection's end.
    fn hear(&mut self) -> io::Result<()> {
        let mut chunk = [0; HEARD_MAX];
        match (&self.stream).read(&mut chunk) {
            Ok(0) => Err(io::Error::other("the service closed the connection")),
            Ok(n) => {
                self.heard.extend_from_slice(&chunk[..n]);
                Ok(())
            }
            Err(e) if matches!(e.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted) => Ok(()),
            Err(e) => Err(e),
        }
    }

    /// The next line that is whole, with its end.
    fn line(&mut self) -> Result<Option<Vec<u8>>, &'static str> {
        let end = self.heard.iter().position(|b| *b == b'\n');
        if end.unwrap_or(self.heard.len()) > HEARD_MAX {
            return Err("the service said a line that is too long");
        }
        Ok(end.map(|end| self.heard.drain(..=end).collect()))
    }
}

impl Comp {
    /// The service is at `socket`. Nothing is opened yet.
    pub fn accounts_start(&mut self, holder: Holder, socket: PathBuf) -> Result<(), String> {
        let (sender, opened) = channel::channel();
        self.handle
            .insert_source(opened, move |event, _, state| {
                if let channel::Event::Msg(opened) = event {
                    state.accounts_opened(holder, opened);
                }
            })
            .map_err(|e| e.to_string())?;
        (holder.line)(self).service = Some((socket, sender));
        Ok(())
    }

    /// Opens a connection, unless that is under way or done.
    pub fn accounts_open(&mut self, holder: Holder) {
        let line = (holder.line)(self);
        let Some((socket, sender)) = line.service.clone() else { return };
        match std::mem::replace(&mut line.at, At::Opening) {
            At::Closed => {}
            At::Lost(timer) => self.handle.remove(timer),
            at @ (At::Opening | At::Open(_)) => {
                line.at = at;
                return;
            }
        }
        let thread = std::thread::Builder::new().name("accounts".into()).spawn(move || {
            let _ = sender.send(UnixStream::connect(socket));
        });
        if let Err(e) = thread {
            (holder.lost)(self, &e);
        }
    }

    /// What came of it.
    fn accounts_opened(&mut self, holder: Holder, opened: io::Result<UnixStream>) {
        let line = (holder.line)(self);
        line.number += 1;
        let number = line.number;
        let open = opened.and_then(|stream| {
            stream.set_nonblocking(true)?;
            let ear = Generic::new(stream.try_clone()?, Interest::READ, Mode::Level);
            self.handle
                // It ends itself, once its connection is not the one any more.
                .insert_source(ear, move |_, _, state| Ok(if state.accounts_hear(holder, number) { PostAction::Continue } else { PostAction::Remove }))
                .map_err(|e| io::Error::other(e.to_string()))?;
            Ok(Open { number, stream, is_ready: false, heard: Vec::new() })
        });
        match open {
            Ok(open) => (holder.line)(self).at = At::Open(open),
            Err(e) => (holder.lost)(self, &e),
        }
    }

    /// Reads what the service said on that connection; whether it is read
    /// further.
    fn accounts_hear(&mut self, holder: Holder, number: u64) -> bool {
        let Some(open) = (holder.line)(self).open(number) else { return false };
        if let Err(e) = open.hear() {
            (holder.lost)(self, &e);
            return false;
        }
        // What a line does may end the connection, and what came after it with
        // that.
        while let Some(open) = (holder.line)(self).open(number) {
            let said = match open.line() {
                Ok(None) => return true,
                Ok(Some(line)) => (holder.said)(self, &line),
                Err(why) => Err(why),
            };
            if let Err(why) = said {
                (holder.lost)(self, &why);
            }
        }
        false
    }

    /// There is no connection, or none any more. It is opened again after a pause.
    /// Whether that is new: false where the one before it was lost as well.
    pub fn accounts_lost(&mut self, holder: Holder) -> bool {
        let line = (holder.line)(self);
        line.close();
        let is_new = !std::mem::replace(&mut line.is_lost, true);
        let pause = line.pause;
        line.pause = (pause * 2).min(PAUSE_MAX);
        let timer = self.handle.insert_source(Timer::from_duration(pause), move |_, _, state| {
            (holder.line)(state).at = At::Closed;
            state.accounts_open(holder);
            TimeoutAction::Drop
        });
        (holder.line)(self).at = match timer {
            Ok(t) => At::Lost(t),
            // The next request opens it.
            Err(e) => {
                tracing::warn!("the account service is not asked again by itself: {e}");
                At::Closed
            }
        };
        is_new
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn open() -> (Open, UnixStream) {
        let (stream, theirs) = UnixStream::pair().unwrap();
        stream.set_nonblocking(true).unwrap();
        (Open { number: 2, stream, is_ready: false, heard: Vec::new() }, theirs)
    }

    /// What the loop still has of a connection that has gone is not taken for the
    /// next one's.
    #[test]
    fn a_connection_is_known_by_its_number() {
        let (open, _theirs) = open();
        let mut line = AccountsLine { at: At::Open(open), ..Default::default() };
        assert!(line.open(2).is_some() && line.open(1).is_none());
        line.close();
        assert!(line.open(2).is_none());
    }

    #[test]
    fn a_line_is_taken_once_it_is_whole() {
        let (mut open, mut theirs) = open();
        open.hear().unwrap();
        assert_eq!(open.line(), Ok(None));
        theirs.write_all(b"on").unwrap();
        open.hear().unwrap();
        assert_eq!(open.line(), Ok(None));
        theirs.write_all(b"e\ntwo\nth").unwrap();
        open.hear().unwrap();
        assert_eq!(open.line(), Ok(Some(b"one\n".to_vec())));
        assert_eq!(open.line(), Ok(Some(b"two\n".to_vec())));
        assert_eq!((open.line(), open.heard.as_slice()), (Ok(None), b"th".as_slice()));
        drop(theirs);
        assert!(open.hear().is_err());
    }

    #[test]
    fn a_line_that_is_too_long_is_none() {
        for (n, end, is_line) in [(HEARD_MAX, "\n", true), (HEARD_MAX, "", true), (HEARD_MAX + 1, "\n", false), (HEARD_MAX + 1, "", false)] {
            let (mut open, _theirs) = open();
            open.heard = ("a".repeat(n) + end).into();
            assert_eq!(open.line().is_ok(), is_line, "{n} and {end:?}");
        }
    }
}
