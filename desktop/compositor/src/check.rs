//! The account service's password check, asked by the lock (T1516;
//! docs/proposals/lock-and-sign-in.md, section 6). The other side is
//! os/accounts/src/check.rs, and the words between them are spec 26, section
//! 18.4.
//!
//! - **The connection** is opened at the start and kept. The service answers the
//!   leader of a login session alone, which is this process, and one connection
//!   of it. Connecting is the one step that can wait, so it has a thread of its
//!   own, which ends with it and never sees a password. All else is in the event
//!   loop, and waits for nothing.
//! - **There is a check** once the service has said so on the connection
//!   (`Answer::Ready`). A caller that it does not answer is closed without a
//!   word. The order to lock is taken only while there is one (lock.rs).
//! - **One request at a time.** It is sent by password.rs, from the block that was
//!   typed into.
//! - **A check that is given up ends its connection:** by Escape, a sleep, another
//!   session in front, or after `LIMIT`. So its answer has nowhere to come in. A
//!   connection has a number, and what is still in the loop's hands of one that
//!   has gone is told by it.
//! - **A connection that is lost** is opened again, after a pause that grows.
//!
//! The log has what was answered, and never what was asked.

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

use crate::{
    lock::{Event, Sign, since_boot},
    state::Comp,
};

/// Where the service listens. The folder is root's, so nobody else can answer
/// there.
pub const SOCKET: &str = "/run/rouge/accounts-check";
/// How long an answer is waited for. The service cannot end a check that has
/// begun, so this is the only limit: its 10 s for a turn, the longest check seen
/// (30 s), and 5 s to spare.
const LIMIT: Duration = Duration::from_secs(45);
/// The pause before a lost connection is opened again: the first, twice as long
/// each time, and the longest.
const PAUSE: Duration = Duration::from_secs(1);
const PAUSE_MAX: Duration = Duration::from_secs(60);
/// The longest line of the service's.
const HEARD_MAX: usize = 256;
/// Why a connection ends on which the service says what nobody asked for.
const TURN: &str = "the service spoke out of turn";

/// What the service says, one line each.
#[derive(Debug, PartialEq, serde::Deserialize)]
#[serde(tag = "answer", rename_all = "lowercase")]
enum Answer {
    /// It answers this connection.
    Ready,
    Right,
    /// `seconds`: until the next try.
    Wrong { seconds: u64 },
    /// Nothing was checked: there are so many seconds left.
    Early { seconds: u64 },
    /// It is checking others, or still the one that was given up.
    Busy,
    Unavailable { reason: String },
}

/// The connection.
#[derive(Default)]
enum Line {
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

/// The check that runs.
struct Asked {
    /// On the clock that goes on in a sleep.
    at: Duration,
    /// False: it waits for the connection, and the password is still here.
    is_sent: bool,
    limit: Option<RegistrationToken>,
}

pub struct Checks {
    /// Where to connect, and the way in for the connections that were opened.
    /// None: there is nobody to ask here.
    service: Option<(PathBuf, Sender<io::Result<UnixStream>>)>,
    line: Line,
    /// The last connection's.
    number: u64,
    asked: Option<Asked>,
    pause: Duration,
    /// The last connection was lost, or could not be made.
    is_lost: bool,
    /// There has been a check since this start.
    was_ready: bool,
    /// `LIMIT`, or the check's (main.rs).
    pub limit: Duration,
}

impl Default for Checks {
    fn default() -> Self {
        Checks { service: None, line: Line::Closed, number: 0, asked: None, pause: PAUSE, is_lost: false, was_ready: false, limit: LIMIT }
    }
}

impl Checks {
    /// Whether a password can be checked now.
    pub fn is_ready(&self) -> bool {
        matches!(&self.line, Line::Open(open) if open.is_ready)
    }

    /// Whether there has been one since this start.
    pub fn was_ready(&self) -> bool {
        self.was_ready
    }

    /// Whether a check runs.
    pub fn runs(&self) -> bool {
        self.asked.is_some()
    }

    /// Whether the last connection was lost, with no other yet.
    pub fn is_lost(&self) -> bool {
        self.is_lost
    }

    /// The connection of that number, if it is still the one.
    fn open(&mut self, number: u64) -> Option<&mut Open> {
        match &mut self.line {
            Line::Open(open) if open.number == number => Some(open),
            _ => None,
        }
    }

    /// The connection ends now: the service reads its end, and the event loop's
    /// own copy of it wakes and goes.
    fn close(&mut self) {
        if let Line::Open(open) = &self.line {
            let _ = open.stream.shutdown(Shutdown::Both);
            self.line = Line::Closed;
        }
    }
}

impl Comp {
    /// Connects to the service at `socket`, at the start.
    pub fn check_start(&mut self, socket: PathBuf) {
        let (sender, opened) = channel::channel();
        let source = self.handle.insert_source(opened, |event, _, state| {
            if let channel::Event::Msg(opened) = event {
                state.check_opened(opened);
            }
        });
        match source {
            Ok(_) => {
                self.check.service = Some((socket, sender));
                self.check_open();
            }
            Err(e) => tracing::warn!("no password can be checked: {e}"),
        }
    }

    /// Opens a connection, unless that is under way or done.
    fn check_open(&mut self) {
        let Some((socket, sender)) = self.check.service.clone() else { return };
        match std::mem::replace(&mut self.check.line, Line::Opening) {
            Line::Closed => {}
            Line::Lost(timer) => self.handle.remove(timer),
            line @ (Line::Opening | Line::Open(_)) => {
                self.check.line = line;
                return;
            }
        }
        let thread = std::thread::Builder::new().name("check".into()).spawn(move || {
            let _ = sender.send(UnixStream::connect(socket));
        });
        if let Err(e) = thread {
            self.check_lost(&e);
        }
    }

    /// What came of it.
    fn check_opened(&mut self, opened: io::Result<UnixStream>) {
        self.check.number += 1;
        let number = self.check.number;
        let open = opened.and_then(|stream| {
            stream.set_nonblocking(true)?;
            let ear = Generic::new(stream.try_clone()?, Interest::READ, Mode::Level);
            self.handle
                // It ends itself, once its connection is not the one any more.
                .insert_source(ear, move |_, _, state| Ok(if state.check_hear(number) { PostAction::Continue } else { PostAction::Remove }))
                .map_err(|e| io::Error::other(e.to_string()))?;
            Ok(Open { number, stream, is_ready: false, heard: Vec::new() })
        });
        match open {
            Ok(open) => self.check.line = Line::Open(open),
            Err(e) => self.check_lost(&e),
        }
    }

    /// Reads what the service said on that connection; whether it is read
    /// further.
    fn check_hear(&mut self, number: u64) -> bool {
        let Some(open) = self.check.open(number) else { return false };
        let mut chunk = [0; HEARD_MAX];
        match (&open.stream).read(&mut chunk) {
            Ok(0) => {
                self.check_lost(&"the service closed the connection");
                return false;
            }
            Ok(n) => open.heard.extend_from_slice(&chunk[..n]),
            Err(e) if matches!(e.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted) => return true,
            Err(e) => {
                self.check_lost(&e);
                return false;
            }
        }
        // What a line does may end the connection, and what came after it with
        // that.
        while let Some(open) = self.check.open(number) {
            let end = open.heard.iter().position(|b| *b == b'\n');
            if end.unwrap_or(open.heard.len()) > HEARD_MAX {
                self.check_lost(&"the service said a line that is too long");
                return false;
            }
            let Some(end) = end else { return true };
            let line: Vec<u8> = open.heard.drain(..=end).collect();
            let said = serde_json::from_slice(&line).map_err(|_| "the service said something else").and_then(|a| self.check_said(a));
            if let Err(why) = said {
                self.check_lost(&why);
            }
        }
        false
    }

    /// One line of the service's. Err: it is not its turn for that.
    fn check_said(&mut self, answer: Answer) -> Result<(), &'static str> {
        if answer == Answer::Ready {
            match &mut self.check.line {
                Line::Open(open) if !open.is_ready => open.is_ready = true,
                _ => return Err(TURN),
            }
            self.check.was_ready = true;
            (self.check.pause, self.check.is_lost) = (PAUSE, false);
            tracing::info!("the password can be checked");
            self.check_send();
            self.feed_can_lock();
            self.lock_field();
            return Ok(());
        }
        let Some(asked) = self.check.asked.take_if(|a| a.is_sent) else { return Err(TURN) };
        if let Some(t) = asked.limit {
            self.handle.remove(t);
        }
        let took = since_boot().saturating_sub(asked.at);
        tracing::info!("the password check: {answer:?} after {:.1} s", took.as_secs_f64());
        // (In whole seconds, and never too early.)
        let next = |seconds: u64| (seconds > 0).then(|| since_boot().as_secs().saturating_add(seconds).saturating_add(1));
        self.lock.until = match answer {
            Answer::Wrong { seconds } | Answer::Early { seconds } => next(seconds),
            _ => None,
        };
        let sign = match answer {
            // The limit's own timer stands still in a sleep.
            _ if took >= self.check.limit => Sign::Cannot,
            Answer::Right => {
                self.lock_on(Event::Right, "the right password");
                return Ok(());
            }
            Answer::Wrong { .. } => Sign::Wrong,
            Answer::Early { .. } | Answer::Busy => Sign::Wait,
            Answer::Ready | Answer::Unavailable { .. } => Sign::Cannot,
        };
        self.lock_says(sign);
        Ok(())
    }

    /// Return was pressed: what was typed is checked. It is sent now, or as soon
    /// as there is a connection.
    pub fn check_ask(&mut self) {
        if self.check.service.is_none() {
            self.password.wipe();
            return self.lock_says(Sign::Cannot);
        }
        let limit = self.handle.insert_source(Timer::from_duration(self.check.limit), |_, _, state| {
            if let Some(asked) = &mut state.check.asked {
                asked.limit = None;
            }
            state.check_ends("there was no answer in time");
            state.lock_says(Sign::Cannot);
            TimeoutAction::Drop
        });
        let limit = match limit {
            Ok(t) => Some(t),
            Err(e) => {
                tracing::warn!("no password check without a limit to it: {e}");
                self.password.wipe();
                return self.lock_says(Sign::Cannot);
            }
        };
        self.check.asked = Some(Asked { at: since_boot(), is_sent: false, limit });
        self.check_open();
        self.check_send();
    }

    /// Sends what was typed, if a check waits for that and there is one to ask.
    fn check_send(&mut self) {
        let Line::Open(open) = &self.check.line else { return };
        let Some(asked) = self.check.asked.as_mut().filter(|a| !a.is_sent && open.is_ready) else { return };
        // The limit's own timer stands still in a sleep, and may come after this.
        if since_boot().saturating_sub(asked.at) >= self.check.limit {
            self.check_over();
            return self.lock_says(Sign::Cannot);
        }
        // What the service has said by now is no answer to this.
        let is_silent = open.heard.is_empty() && (&open.stream).read(&mut [0]).is_err_and(|e| e.kind() == io::ErrorKind::WouldBlock);
        if !is_silent {
            return self.check_lost(&TURN);
        }
        asked.is_sent = self.password.send(&open.stream);
        if !asked.is_sent {
            self.check_lost(&"the request was not taken whole");
        }
    }

    /// No check runs any more, and nothing is left of its password. Whether one
    /// ran.
    fn check_over(&mut self) -> bool {
        let Some(asked) = self.check.asked.take() else { return false };
        if let Some(t) = asked.limit {
            self.handle.remove(t);
        }
        self.password.wipe();
        true
    }

    /// The check that runs is given up, if one does, and what it would say with
    /// it: its connection ends, and the next is opened. Nothing is left of the
    /// password, sent or not.
    pub fn check_ends(&mut self, why: &str) {
        if !self.check_over() {
            return;
        }
        tracing::info!("the password check is given up: {why}");
        self.check.close();
        self.check_open();
        self.feed_can_lock();
    }

    /// There is no connection, or none any more. It is tried again.
    fn check_lost(&mut self, why: &dyn Display) {
        self.check.close();
        if !std::mem::replace(&mut self.check.is_lost, true) {
            tracing::warn!("the password cannot be checked now, and the screen is not locked by hand meanwhile: {why}");
        }
        let was_asked = self.check_over();
        let pause = self.check.pause;
        self.check.pause = (pause * 2).min(PAUSE_MAX);
        let timer = self.handle.insert_source(Timer::from_duration(pause), |_, _, state| {
            state.check.line = Line::Closed;
            state.check_open();
            TimeoutAction::Drop
        });
        self.check.line = match timer {
            Ok(t) => Line::Lost(t),
            // The next Return opens it.
            Err(e) => {
                tracing::warn!("the account service is not asked again by itself: {e}");
                Line::Closed
            }
        };
        self.feed_can_lock();
        // The person sees what came of the try, also once there is another connection.
        if was_asked {
            self.lock_says(Sign::Cannot);
        } else {
            self.lock_field();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What the loop still has of a connection that has gone is not taken for the
    /// next one's.
    #[test]
    fn a_connection_is_known_by_its_number() {
        let (stream, _theirs) = UnixStream::pair().unwrap();
        let mut checks = Checks { line: Line::Open(Open { number: 2, stream, is_ready: false, heard: Vec::new() }), ..Default::default() };
        assert!(checks.open(2).is_some() && checks.open(1).is_none());
        checks.close();
        assert!(checks.open(2).is_none());
    }

    #[test]
    fn the_words_of_the_contract() {
        let read = |line: &str| serde_json::from_str::<Answer>(line);
        // As os/accounts/src/check.rs writes them.
        assert_eq!(read("{\"answer\":\"ready\"}\n").unwrap(), Answer::Ready);
        assert_eq!(read("{\"answer\":\"right\"}\n").unwrap(), Answer::Right);
        assert_eq!(read("{\"answer\":\"wrong\",\"seconds\":0}\n").unwrap(), Answer::Wrong { seconds: 0 });
        assert_eq!(read("{\"answer\":\"early\",\"seconds\":30}\n").unwrap(), Answer::Early { seconds: 30 });
        assert_eq!(read("{\"answer\":\"busy\"}\n").unwrap(), Answer::Busy);
        assert_eq!(read("{\"answer\":\"unavailable\",\"reason\":\"memory\"}\n").unwrap(), Answer::Unavailable { reason: "memory".into() });
        for other in ["", "right", "\"right\"", "{}", "{\"answer\":\"Right\"}", "{\"answer\":\"yes\"}", "{\"answer\":\"wrong\"}", "{\"answer\":true}"] {
            assert!(read(other).is_err(), "{other}");
        }
    }
}
