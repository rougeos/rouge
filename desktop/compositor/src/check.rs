//! The account service's password check, asked by the lock (T1516;
//! docs/proposals/lock-and-sign-in.md, section 6). The other side is
//! os/accounts/src/check.rs, and the words between them are spec 26, section
//! 18.4.
//!
//! - **The connection** is opened at the start and kept (accounts_line.rs). The
//!   service answers the leader of a login session alone, which is this process,
//!   and one connection of it.
//! - **There is a check** once the service has said so on the connection
//!   (`Answer::Ready`). A caller that it does not answer is closed without a
//!   word. The order to lock is taken only while there is one (lock.rs).
//! - **One request at a time.** It is sent by password.rs, from the block that was
//!   typed into.
//! - **A check that is given up ends its connection:** by Escape, a sleep, another
//!   session in front, or after `LIMIT`. So its answer has nowhere to come in.
//!
//! The log has what was answered, and never what was asked.

use std::{fmt::Display, path::PathBuf, time::Duration};

use smithay::reexports::calloop::{
    RegistrationToken,
    timer::{TimeoutAction, Timer},
};

use crate::{
    accounts_line::{AccountsLine, Holder, TURN},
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
const HOLDER: Holder = Holder { line: |state| &mut state.check.line, said: Comp::check_said, lost: Comp::check_lost };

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

/// The check that runs.
struct Asked {
    /// On the clock that goes on in a sleep.
    at: Duration,
    /// False: it waits for the connection, and the password is still here.
    is_sent: bool,
    limit: Option<RegistrationToken>,
}

pub struct Checks {
    line: AccountsLine,
    asked: Option<Asked>,
    /// There has been a check since this start.
    was_ready: bool,
    /// `LIMIT`, or the check's (main.rs).
    pub limit: Duration,
}

impl Default for Checks {
    fn default() -> Self {
        Checks { line: AccountsLine::default(), asked: None, was_ready: false, limit: LIMIT }
    }
}

impl Checks {
    /// Whether a password can be checked now.
    pub fn is_ready(&self) -> bool {
        self.line.is_ready()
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
        self.line.is_lost()
    }
}

impl Comp {
    /// Connects to the service at `socket`, at the start.
    pub fn check_start(&mut self, socket: PathBuf) {
        match self.accounts_start(HOLDER, socket) {
            Ok(()) => self.accounts_open(HOLDER),
            Err(e) => tracing::warn!("no password can be checked: {e}"),
        }
    }

    /// One line of the service's. Err: it is none of these, or not its turn for it.
    fn check_said(&mut self, line: &[u8]) -> Result<(), &'static str> {
        let answer: Answer = serde_json::from_slice(line).map_err(|_| "the service said something else")?;
        if answer == Answer::Ready {
            self.check.line.answers()?;
            self.check.was_ready = true;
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
        if !self.check.line.has_service() {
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
        self.accounts_open(HOLDER);
        self.check_send();
    }

    /// Sends what was typed, if a check waits for that and there is one to ask.
    fn check_send(&mut self) {
        let is_ready = self.check.is_ready();
        let Some(asked) = self.check.asked.as_mut().filter(|a| !a.is_sent && is_ready) else { return };
        // The limit's own timer stands still in a sleep, and may come after this.
        if since_boot().saturating_sub(asked.at) >= self.check.limit {
            self.check_over();
            return self.lock_says(Sign::Cannot);
        }
        match self.check.line.ask("{\"op\":\"check\"", &mut self.password) {
            Ok(()) => asked.is_sent = true,
            Err(why) => self.check_lost(&why),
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
        self.check.line.close();
        self.accounts_open(HOLDER);
        self.feed_can_lock();
    }

    /// There is no connection, or none any more. It is tried again.
    fn check_lost(&mut self, why: &dyn Display) {
        if self.accounts_lost(HOLDER) {
            tracing::warn!("the password cannot be checked now, and the screen is not locked by hand meanwhile: {why}");
        }
        let was_asked = self.check_over();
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
