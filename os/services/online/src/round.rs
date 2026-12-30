// SPDX-License-Identifier: GPL-3.0-only
//! The round of questions: whom to ask when, and what the replies say together.
//!
//! Each server is asked over HTTPS, which a network cannot answer in its place.
//! The plain question goes out beside it when HTTPS is not right, or has not
//! answered soon: a network with a sign-in page often drops HTTPS without a
//! word, and somebody waits for the page. On a slow line HTTPS may only be late,
//! and a page would open by mistake: so once it has a connection, it is waited
//! for. The second address is asked when the first is silent, or has ended
//! without saying anything: the other family may have another way.

use std::net::IpAddr;
use std::sync::mpsc;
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
    /// sign-in page: not longer than the round lasts.
    fn caught(&self, clock: &Clock, end: Instant) -> Option<Instant> {
        let is_late = self.https.is_none() && self.is_https_taken;
        (self.plain == Some(Reply::Caught)).then(|| if is_late { end.min(self.begun + clock.held) } else { self.begun })
    }
}

/// What the replies so far say, whatever else comes. `online` wins, whichever
/// server says it; then the first server that a page was at the place of.
fn certain(asked: &[Asked], clock: &Clock, end: Instant, now: Instant) -> Option<Answer> {
    if asked.iter().any(|a| a.https == Some(Reply::Right)) {
        return Some(Answer::Online);
    }
    if let Some(a) = asked.iter().find(|a| a.caught(clock, end).is_some_and(|until| now >= until)) {
        return Some(Answer::SignIn(Some(a.whom)));
    }
    // Our clock is in doubt, and then the plain reply counts.
    asked.iter().any(|a| a.https == Some(Reply::WrongDate) && a.plain == Some(Reply::Right)).then_some(Answer::Online)
}

/// `there`: the addresses that this network has a way to, one or two. `begin`
/// asks one of them beside the caller; false: it could not.
pub fn ask(there: &[IpAddr], clock: &Clock, begin: impl Fn(IpAddr, Way, Tell) -> bool) -> Answer {
    let (say, hear) = mpsc::channel();
    let start = Instant::now();
    let end = start + clock.end;
    let mut asked: Vec<Asked> = Vec::new();
    loop {
        let now = Instant::now();
        // When something else is to be done if nothing is heard before.
        let mut wake = asked.iter().filter_map(|a| a.caught(clock, end)).fold(end, Instant::min);
        let mut begins = Vec::new();
        if let Some(whom) = there.get(asked.len()).filter(|_| now < end) {
            let is_silent = asked.iter().all(|a| !a.is_taken);
            let is_over = asked.iter().all(Asked::is_over);
            let due = if is_over { now } else { start + clock.second };
            if (is_over || is_silent) && now >= due {
                asked.push(Asked { whom: *whom, begun: now, is_taken: false, is_https_taken: false, https: None, is_plain_asked: false, plain: None });
                begins.push((asked.len() - 1, Way::Https));
            } else if is_silent {
                wake = wake.min(due);
            }
        }
        for (i, a) in asked.iter_mut().enumerate().filter(|(_, a)| !a.is_plain_asked && now < end) {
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
        let first = hear.recv_timeout(wake.saturating_duration_since(Instant::now()));
        // With all that lies there by now: a page is not said, nor the round
        // ended, over a reply that has come.
        for (i, way, heard) in first.into_iter().chain(hear.try_iter()) {
            let a = &mut asked[i];
            match heard {
                Heard::Taken => {
                    a.is_taken = true;
                    a.is_https_taken |= way == Way::Https;
                }
                Heard::Is(reply) => {
                    a.is_taken |= reply != Reply::Silent;
                    *(if way == Way::Https { &mut a.https } else { &mut a.plain }) = Some(reply);
                }
            }
        }
        let now = Instant::now();
        if let Some(answer) = certain(&asked, clock, end, now) {
            return answer;
        }
        let is_silent = asked.iter().all(|a| !a.is_taken);
        let is_all = asked.iter().all(Asked::is_over) && asked.len() == there.len();
        if is_all || now >= end {
            // Silent at every address. Our server is in many places, so it is
            // taken to be the line that is down.
            return if is_silent && asked.len() == there.len() { Answer::NoInternet } else { Answer::Unknown };
        }
    }
}
