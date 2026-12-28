// SPDX-License-Identifier: MIT
//! The round of questions: whom to ask when, and what the replies say together.
//!
//! Each server is asked over HTTPS, which a network cannot answer in its place.
//! The plain question goes out beside it when HTTPS is not right, or has not
//! answered soon: a network with a sign-in page often drops HTTPS without a
//! word, and somebody waits for the page. On a slow line HTTPS may only be late,
//! and a page would open by mistake: so once it has a connection, it is waited
//! for. The second server is asked when the first is silent.

use std::net::IpAddr;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::{Duration, Instant};

use crate::Answer;
use crate::question::Reply;

pub struct Clock {
    /// After the HTTPS question, the plain one.
    pub beside: Duration,
    /// After the HTTPS question, the end of the wait for it where the plain one
    /// was caught.
    pub held: Duration,
    /// After the first server, the second.
    pub second: Duration,
    /// Of the whole round.
    pub end: Duration,
}

pub const CLOCK: Clock = Clock {
    beside: Duration::from_millis(700),
    held: Duration::from_secs(3),
    second: Duration::from_secs(2),
    end: Duration::from_secs(5),
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    Https,
    Plain,
}

pub enum Heard {
    /// Somebody took the connection.
    Taken,
    Is(Reply),
}

pub type Tell = Box<dyn Fn(Heard) + Send>;

/// One server, and what has come of it.
struct Asked {
    whom: IpAddr,
    begun: Instant,
    /// Somebody is there, whichever question they took.
    is_taken: bool,
    is_https_taken: bool,
    https: Option<Reply>,
    is_plain_asked: bool,
    plain: Option<Reply>,
}

impl Asked {
    fn is_over(&self) -> bool {
        self.https.is_some() && self.plain.is_some()
    }

    /// Caught, and until when HTTPS may still say that it was not the network's
    /// sign-in page.
    fn caught(&self, clock: &Clock) -> Option<Instant> {
        let is_late = self.https.is_none() && self.is_https_taken;
        (self.plain == Some(Reply::Caught)).then(|| if is_late { self.begun + clock.held } else { self.begun })
    }
}

/// What the replies so far say, whatever else comes.
fn certain(asked: &[Asked], clock: &Clock) -> Option<Answer> {
    if asked.iter().any(|a| a.https == Some(Reply::Right)) {
        return Some(Answer::Online);
    }
    if let Some(a) = asked.iter().find(|a| a.caught(clock).is_some_and(|until| Instant::now() >= until)) {
        return Some(Answer::SignIn(Some(a.whom)));
    }
    // Our clock is in doubt, and then the plain reply counts.
    asked.iter().any(|a| a.https == Some(Reply::WrongDate) && a.plain == Some(Reply::Right)).then_some(Answer::Online)
}

/// `there`: the servers that this network has a way to, two at most. `begin`
/// asks one of them beside the caller; false: it could not.
pub fn ask(there: &[IpAddr], clock: &Clock, begin: impl Fn(IpAddr, Way, Tell) -> bool) -> Answer {
    let (say, hear) = mpsc::channel();
    let start = Instant::now();
    let mut asked: Vec<Asked> = Vec::new();
    loop {
        let now = Instant::now();
        // When something else is to be done if nothing is heard before.
        let mut wake = start + clock.end;
        wake = asked.iter().filter_map(|a| a.caught(clock)).fold(wake, Instant::min);
        let mut begins = Vec::new();
        if let Some(whom) = there.get(asked.len()) {
            // Silence is certain once both its questions have ended in it.
            let is_silent = asked.iter().all(|a| !a.is_taken);
            let due = if asked.iter().all(Asked::is_over) { now } else { start + clock.second };
            if is_silent && now >= due {
                asked.push(Asked { whom: *whom, begun: now, is_taken: false, is_https_taken: false, https: None, is_plain_asked: false, plain: None });
                begins.push((asked.len() - 1, Way::Https));
            } else if is_silent {
                wake = wake.min(due);
            }
        }
        for (i, a) in asked.iter_mut().enumerate().filter(|(_, a)| !a.is_plain_asked) {
            let due = if a.https.is_some() { now } else { a.begun + clock.beside };
            if now >= due {
                a.is_plain_asked = true;
                begins.push((i, Way::Plain));
            } else {
                wake = wake.min(due);
            }
        }
        for (i, way) in begins {
            let tell = say.clone();
            if !begin(asked[i].whom, way, Box::new(move |heard| drop(tell.send((i, way, heard))))) {
                // Not asked is not silent.
                let _ = say.send((i, way, Heard::Is(Reply::Wrong)));
            }
        }
        match hear.recv_timeout(wake.saturating_duration_since(Instant::now())) {
            Ok((i, way, Heard::Taken)) => {
                asked[i].is_taken = true;
                asked[i].is_https_taken |= way == Way::Https;
            }
            Ok((i, way, Heard::Is(reply))) => {
                asked[i].is_taken |= reply != Reply::Silent;
                *(if way == Way::Https { &mut asked[i].https } else { &mut asked[i].plain }) = Some(reply);
            }
            Err(RecvTimeoutError::Timeout | RecvTimeoutError::Disconnected) => {}
        }
        if let Some(answer) = certain(&asked, clock) {
            return answer;
        }
        let is_silent = asked.iter().all(|a| !a.is_taken);
        let is_all = asked.iter().all(Asked::is_over) && (!is_silent || asked.len() == there.len());
        if is_all || Instant::now() >= start + clock.end {
            // One that is silent may be away. Two are not, at the same time.
            return if is_silent && asked.len() == 2 { Answer::NoInternet } else { Answer::Unknown };
        }
    }
}
