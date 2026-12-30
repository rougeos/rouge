//! A connection to the account service (T1516, T2326): how it is opened, read and
//! lost, and how a password is sent on it. What its lines mean is its holder's: the
//! lock's check (check.rs), or the sign-in screen (greet.rs).
//!
//! - **Connecting** is the one step that can wait, so it has a thread of its own,
//!   which ends with it and never sees a password. All else is in the event loop,
//!   and waits for nothing.
//! - **It has a number,** from the moment that it is begun. What is still in the
//!   loop's hands, or its thread's, of one that has gone is told by it.
//! - **One that is lost** can be opened again after a pause, which grows until the
//!   service has said that it answers.
//! - **One request with a password at a time.** It is sent by password.rs, from the
//!   block that was typed into, once the service has said that it answers. It has a
//!   limit, and gets another where the service says that it goes on.

use std::{
    fmt::Display,
    io::{self, Read, Write},
    net::Shutdown,
    os::{fd::AsRawFd, unix::net::UnixStream},
    path::PathBuf,
    time::Duration,
};

use smithay::reexports::calloop::{
    Interest, Mode, PostAction, RegistrationToken,
    channel::{self, Sender},
    generic::Generic,
    timer::{TimeoutAction, Timer},
};

use crate::{
    lock::since_boot,
    password::{For, Password},
    state::Comp,
};

/// The pause before a lost connection is opened again: the first, twice as long
/// each time, and the longest. (A service that starts anew asks each compositor
/// about the screen, and waits for it: docs/proposals/between-people-line.md.)
const PAUSE: Duration = Duration::from_secs(1);
const PAUSE_MAX: Duration = Duration::from_secs(5);
/// How much is read at once.
const CHUNK: usize = 4096;
/// Why a connection ends on which the service says what nobody asked for.
pub const TURN: &str = "the service spoke out of turn";
const NONE: &str = "there is no connection";
const PART: &str = "the request was not taken whole";

/// Whose connection it is: where it is kept, and who is told what comes of it.
#[derive(Clone, Copy)]
pub struct Holder {
    pub line: fn(&mut Comp) -> &mut AccountsLine,
    /// The longest line that the service says on it.
    pub longest: usize,
    /// What a line ends with.
    pub end: u8,
    /// It is made. (The account service says on it that it answers, and nothing is said before that.)
    pub opened: fn(&mut Comp),
    /// One line of the service's. Err: the connection ends, and why.
    pub said: fn(&mut Comp, &[u8]) -> Result<(), &'static str>,
    /// It could not be made, or is to end, or has. Nothing has been done about it
    /// yet, nor about a request that runs.
    pub lost: fn(&mut Comp, &dyn Display),
}

/// What comes of a connection that is made, by its number.
type Opened = (u64, io::Result<UnixStream>);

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

/// The request with a password that runs.
struct Asked {
    /// What its password was typed for.
    what: For,
    /// Its line, up to the password's length. None: it is sent. Until then it waits
    /// for the connection, and the password is still here.
    asks: Option<String>,
    /// When, or when the service said last that it goes on: on the clock that goes
    /// on in a sleep.
    at: Duration,
    limit: Duration,
    clock: Option<RegistrationToken>,
    /// Called once the limit is over, with the request still here.
    late: fn(&mut Comp),
}

impl Asked {
    /// The clock stands still in a sleep, and may come after this.
    fn is_late(&self) -> bool {
        since_boot().saturating_sub(self.at) >= self.limit
    }
}

pub struct AccountsLine {
    /// Where to connect, and the way in for the connections that were opened.
    /// None: there is nobody to ask here.
    service: Option<(PathBuf, Sender<Opened>)>,
    at: At,
    /// The last connection's, made or not.
    number: u64,
    pause: Duration,
    /// The last connection was lost, or could not be made.
    is_lost: bool,
    asked: Option<Asked>,
    /// The thread of the last connection is still at work, whosever that is by now.
    is_connecting: bool,
}

impl Default for AccountsLine {
    fn default() -> Self {
        AccountsLine { service: None, at: At::Closed, number: 0, pause: PAUSE, is_lost: false, asked: None, is_connecting: false }
    }
}

impl AccountsLine {
    /// Whether the service answers on it now.
    pub fn is_ready(&self) -> bool {
        matches!(&self.at, At::Open(open) if open.is_ready)
    }

    /// Whether there is anybody to ask, and no thread that still waits for them from before.
    pub fn can_open(&self) -> bool {
        self.service.is_some() && !self.is_connecting
    }

    /// Whether the service has said more than was taken from it by now, or has ended: that is no answer to what is
    /// said to it next.
    pub fn has_more(&self) -> bool {
        matches!(&self.at, At::Open(open) if !open.heard.is_empty() || open.has_more())
    }

    /// Whether there is anybody to ask here at all.
    pub fn has_service(&self) -> bool {
        self.service.is_some()
    }

    /// The number of the last connection, made or not.
    pub fn number(&self) -> u64 {
        self.number
    }

    /// Whether the last connection was lost, with no other yet that is answered.
    pub fn is_lost(&self) -> bool {
        self.is_lost
    }

    /// What the password of the request that runs is for, sent or not. None: no request runs.
    pub fn runs(&self) -> Option<For> {
        self.asked.as_ref().map(|a| a.what)
    }

    /// Whether one runs that is sent.
    pub fn is_asked(&self) -> bool {
        self.asked.as_ref().is_some_and(|a| a.asks.is_none())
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

    /// Says a whole line, with its end, that has no password. Err: the connection is
    /// to end, and why.
    pub fn say(&self, line: &str) -> Result<(), &'static str> {
        let At::Open(open) = &self.at else { return Err(NONE) };
        let is_whole = (&open.stream).write(line.as_bytes()).is_ok_and(|n| n == line.len());
        if is_whole { Ok(()) } else { Err(PART) }
    }

    /// Sends the request that waits, with what was typed. Err: as `say`.
    fn send(&mut self, password: &mut Password) -> Result<(), &'static str> {
        // What the service has said by now is read first: the request still waits then, and
        // goes out after it (`accounts_hear`).
        if self.has_more() {
            return Ok(());
        }
        let At::Open(open) = &self.at else { return Err(NONE) };
        let Some((what, asks)) = self.asked.as_mut().and_then(|a| Some((a.what, a.asks.take()?))) else { return Ok(()) };
        if password.send(what, &open.stream, &asks) { Ok(()) } else { Err(PART) }
    }

    /// It ends now: the service reads its end, and the event loop's own copy of it
    /// wakes and goes.
    pub fn close(&mut self) {
        if let At::Open(open) = &self.at {
            let _ = open.stream.shutdown(Shutdown::Both);
            self.at = At::Closed;
        }
    }

    /// As `close`; and one that is still being made is let go, so that what comes of
    /// it is nobody's.
    pub fn leave(&mut self) {
        match self.at {
            At::Opening => self.at = At::Closed,
            _ => self.close(),
        }
    }

    /// Whether the connection of that number is still being made.
    fn awaits(&self, number: u64) -> bool {
        matches!(self.at, At::Opening) && self.number == number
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
    /// Whether there is something of the service's to read, or its end.
    fn has_more(&self) -> bool {
        let mut byte = 0u8;
        // SAFETY: a valid descriptor, and room for the one byte. It stays there to be read.
        let n = unsafe { libc::recv(self.stream.as_raw_fd(), (&raw mut byte).cast(), 1, libc::MSG_PEEK | libc::MSG_DONTWAIT) };
        n >= 0 || io::Error::last_os_error().kind() != io::ErrorKind::WouldBlock
    }

    /// Takes what the service has said by now. Err: that was the connection's end.
    fn hear(&mut self) -> io::Result<()> {
        let mut chunk = [0; CHUNK];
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

    /// The next line that is whole, with its `end`; `longest`: without it.
    fn line(&mut self, longest: usize, end: u8) -> Result<Option<Vec<u8>>, &'static str> {
        let end = self.heard.iter().position(|b| *b == end);
        if end.unwrap_or(self.heard.len()) > longest {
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
                if let channel::Event::Msg((number, opened)) = event {
                    state.accounts_opened(holder, number, opened);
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
        let line = (holder.line)(self);
        line.number += 1;
        let number = line.number;
        let thread = std::thread::Builder::new().name("accounts".into()).spawn(move || {
            let _ = sender.send((number, UnixStream::connect(socket)));
        });
        let line = (holder.line)(self);
        line.is_connecting = thread.is_ok();
        if let Err(e) = thread {
            line.at = At::Closed;
            (holder.lost)(self, &e);
        }
    }

    /// What came of it.
    fn accounts_opened(&mut self, holder: Holder, number: u64, opened: io::Result<UnixStream>) {
        let line = (holder.line)(self);
        line.is_connecting &= line.number != number;
        if !line.awaits(number) {
            return; // nobody's: it ends here
        }
        line.at = At::Closed;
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
            Ok(open) => {
                (holder.line)(self).at = At::Open(open);
                (holder.opened)(self);
            }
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
            let said = match open.line(holder.longest, holder.end) {
                Ok(None) => {
                    self.accounts_send(holder);
                    return (holder.line)(self).open(number).is_some();
                }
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
            // (The next check opens it. The sign-in screen's list has nothing that would.)
            Err(e) => {
                tracing::warn!("the account service is not asked again by itself: {e}");
                At::Closed
            }
        };
        is_new
    }

    /// Asks with what was typed for `what`: now, or as soon as the service answers on a
    /// connection. `asks`: the request's line up to the password's length
    /// (password.rs, `send`). `late`: what is done where no answer comes in `limit`.
    /// False: it cannot be asked, also as another request runs, and nothing is left of
    /// what was typed.
    pub fn accounts_ask(&mut self, holder: Holder, what: For, asks: String, limit: Duration, late: fn(&mut Comp)) -> bool {
        let line = (holder.line)(self);
        let can_ask = line.service.is_some() && line.asked.is_none();
        let clock = if can_ask { self.accounts_clock(holder, limit) } else { None };
        if clock.is_none() {
            self.password.wipe();
            return false;
        }
        (holder.line)(self).asked = Some(Asked { what, asks: Some(asks), at: since_boot(), limit, clock, late });
        self.accounts_open(holder);
        self.accounts_send(holder);
        true
    }

    /// Sends what was typed, if a request waits for that and there is one to ask.
    pub fn accounts_send(&mut self, holder: Holder) {
        let line = (holder.line)(self);
        let Some(asked) = line.asked.as_ref().filter(|a| a.asks.is_some() && line.is_ready()) else { return };
        if asked.is_late() {
            let late = asked.late;
            return late(self);
        }
        // (The holder finds its connection through the whole of us, so what was
        // typed is beside us for that moment. Its block does not move.)
        let mut password = std::mem::take(&mut self.password);
        let sent = (holder.line)(self).send(&mut password);
        self.password = password;
        if let Err(why) = sent {
            (holder.lost)(self, &why);
        }
    }

    /// The service goes on with the request that runs, which has `limit` from now.
    /// Whether it does run on: false where the limit before was over by then. Err: it
    /// was asked nothing.
    pub fn accounts_go_on(&mut self, holder: Holder, limit: Duration) -> Result<bool, &'static str> {
        let Some(asked) = (holder.line)(self).asked.as_ref().filter(|a| a.asks.is_none()) else { return Err(TURN) };
        if asked.is_late() {
            let late = asked.late;
            late(self);
            return Ok(false);
        }
        let clock = self.accounts_clock(holder, limit);
        // (With no other clock the one that runs is the limit still.)
        if let (Some(clock), Some(asked)) = (clock, (holder.line)(self).asked.as_mut()) {
            (asked.at, asked.limit) = (since_boot(), limit);
            if let Some(was) = asked.clock.replace(clock) {
                self.handle.remove(was);
            }
        }
        Ok(true)
    }

    /// The service has answered: of the question of that number, or, with none, of what
    /// was typed for the lock. How long that took, and whether it was in time.
    /// Err: it was not asked that.
    pub fn accounts_answered(&mut self, holder: Holder, question: Option<u64>) -> Result<(Duration, bool), &'static str> {
        let is_asked = |a: &mut Asked| a.asks.is_none() && a.what.question() == question;
        let Some(asked) = (holder.line)(self).asked.take_if(is_asked) else { return Err(TURN) };
        if let Some(t) = asked.clock {
            self.handle.remove(t);
        }
        Ok((since_boot().saturating_sub(asked.at), !asked.is_late()))
    }

    /// No request runs any more, and nothing is left of its password. What it was for,
    /// if one ran. (Of one that is sent the service hears only by the connection's end.)
    pub fn accounts_over(&mut self, holder: Holder) -> Option<For> {
        let asked = (holder.line)(self).asked.take()?;
        if let Some(t) = asked.clock {
            self.handle.remove(t);
        }
        self.password.wipe();
        Some(asked.what)
    }

    fn accounts_clock(&self, holder: Holder, limit: Duration) -> Option<RegistrationToken> {
        let timer = self.handle.insert_source(Timer::from_duration(limit), move |_, _, state| {
            if let Some(asked) = &mut (holder.line)(state).asked {
                asked.clock = None;
                let late = asked.late;
                late(state);
            }
            TimeoutAction::Drop
        });
        timer.inspect_err(|e| tracing::warn!("no password is sent without a limit to its answer: {e}")).ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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

    /// Nor is what comes of one that was left while it was being made.
    #[test]
    fn one_that_was_left_is_not_awaited() {
        let mut line = AccountsLine { at: At::Opening, number: 3, ..Default::default() };
        assert!(line.awaits(3) && !line.awaits(2));
        // (A check's goes on being made: the next one has it.)
        line.close();
        assert!(line.awaits(3));
        line.leave();
        assert!(!line.awaits(3));
        let (open, _theirs) = open();
        line.at = At::Open(open);
        assert!(!line.awaits(3));
        line.leave();
        assert!(line.open(2).is_none());
    }

    #[test]
    fn what_there_is_to_read_is_seen_and_stays() {
        let (mut open, mut theirs) = open();
        assert!(!open.has_more());
        theirs.write_all(b"one\n").unwrap();
        assert!(open.has_more() && open.has_more());
        open.hear().unwrap();
        assert_eq!(open.line(256, b'\n'), Ok(Some(b"one\n".to_vec())));
        assert!(!open.has_more());
        drop(theirs);
        assert!(open.has_more(), "its end is something too");
    }

    #[test]
    fn a_line_is_taken_once_it_is_whole() {
        let (mut open, mut theirs) = open();
        open.hear().unwrap();
        assert_eq!(open.line(256, b'\n'), Ok(None));
        theirs.write_all(b"on").unwrap();
        open.hear().unwrap();
        assert_eq!(open.line(256, b'\n'), Ok(None));
        theirs.write_all(b"e\ntwo\nth").unwrap();
        open.hear().unwrap();
        assert_eq!(open.line(256, b'\n'), Ok(Some(b"one\n".to_vec())));
        assert_eq!(open.line(256, b'\n'), Ok(Some(b"two\n".to_vec())));
        assert_eq!((open.line(256, b'\n'), open.heard.as_slice()), (Ok(None), b"th".as_slice()));
        drop(theirs);
        assert!(open.hear().is_err());
    }

    #[test]
    fn a_line_that_is_too_long_is_none() {
        for (n, end, is_line) in [(256, "\n", true), (256, "", true), (257, "\n", false), (257, "", false)] {
            let (mut open, _theirs) = open();
            open.heard = ("a".repeat(n) + end).into();
            assert_eq!(open.line(256, b'\n').is_ok(), is_line, "{n} and {end:?}");
        }
    }
}
