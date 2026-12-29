//! What the voice's thread does (voice.rs), as a step: what happened and when, and what to do about it. Nothing
//! here touches a socket or waits, so the tests walk it through every order of things.
//!
//! **An order replaces the one before it** at any point. What was under way is over: a sentence whose text has not
//! left does not leave, and the connection is dropped if it was in the middle of being set up. A connection that
//! may hold a sentence is told `CANCEL self` itself, the farewell's too.
//!
//! **Events** (7xx: `702-<message>`, `702-<client>`, `702 END`; speech-dispatcher's `REPORT_STATE`) are no
//! answers, wherever they come. A farewell ends at the event that names its own message, by the number that the
//! text's answer gave. Only a farewell's connection is asked for them, and it is not used for anything else after.
//!
//! **The requests**, each with the one code that takes it: the client's name 208, `CANCEL self` 213, the language
//! 201, a notification 220, `SPEAK` 230, the text 225. Anything else ends the connection.
//!
//! **A sentence is sent again** once, on a new connection, only where the old one was there from before and
//! failed before the text left.

use std::{
    collections::VecDeque,
    io::ErrorKind,
    time::{Duration, Instant},
};

/// From the order to the voice's last answer to it.
pub const LIMIT: Duration = Duration::from_secs(1);
/// From the order to the end of a farewell.
pub const FAREWELL: Duration = Duration::from_secs(2);
/// Between two tries to connect.
pub const AGAIN: Duration = Duration::from_millis(20);
/// The longest reply that is read.
pub const REPLY_MOST: usize = 4096;

#[derive(Clone, Debug, PartialEq)]
pub struct Said {
    pub text: String,
    pub lang: String,
}

/// What the compositor asks. Of two that the thread has not taken, the newer one stands, but that the screen was
/// left and that the reader changed are kept (`after`).
#[derive(Clone, Debug)]
pub struct Order {
    /// None: stop what is said.
    pub said: Option<Said>,
    /// The screen that spoke was left: nothing more goes to its connection.
    pub leaves: bool,
    /// Whether the reader is on. A sentence said while it is off is the farewell.
    pub is_on: bool,
    /// The reader was turned on or off.
    pub changed: bool,
    /// Whether it was on before the first change that this order stands for.
    pub was_on: bool,
    /// When the person asked: every limit counts from here.
    pub at: Instant,
}

impl Order {
    /// The newer of two that were not taken yet.
    pub fn after(mut self, older: Order) -> Order {
        self.leaves |= older.leaves;
        if older.changed {
            (self.changed, self.was_on) = (true, older.was_on);
        }
        // On and off again before anything was done: there is nothing to take leave of.
        if self.changed && !self.was_on && !self.is_on {
            self.said = None;
        }
        self
    }
}

#[derive(Debug)]
pub enum Input {
    /// `unsent`: something written for the connection has not left.
    Order { order: Order, unsent: bool },
    Connected,
    NotConnected(ErrorKind),
    /// A whole reply: its code, and the text of its first line if more lines follow it.
    Reply { code: u16, first: String },
    /// The connection is gone, or what came is no reply.
    Broken(ErrorKind),
    /// Time has passed.
    Tick,
}

#[derive(Debug, PartialEq)]
pub enum Act {
    Connect,
    /// `is_text`: the sentence, which leaves only while no newer order was given.
    Send { bytes: Vec<u8>, is_text: bool },
    Drop,
    /// Whether the voice's target is wanted, where nobody is signed in.
    Target(bool),
    /// The voice took a sentence.
    Heard,
    /// It did not.
    Failed(ErrorKind),
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Due {
    Name,
    Cancel,
    Language,
    Notify,
    Speak,
    Text,
}

impl Due {
    fn code(self) -> u16 {
        match self {
            Due::Name => 208,
            Due::Cancel => 213,
            Due::Language => 201,
            Due::Notify => 220,
            Due::Speak => 230,
            Due::Text => 225,
        }
    }
}

/// What a sentence still needs.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
enum Step {
    Cancel,
    Language,
    NotifyEnd,
    NotifyCancel,
    Speak,
    Text,
    /// The text has left, or may have.
    Queued,
    /// A farewell that the voice took: waiting for it to end.
    Ending,
}

struct Job {
    said: Said,
    is_farewell: bool,
    step: Step,
    at: Instant,
    /// The connection was there before it, and it was not tried anew.
    may_retry: bool,
    /// The voice's number for it, and the number it said had ended.
    id: Option<String>,
    ended: Option<String>,
}

#[derive(Default)]
struct Link {
    /// The replies that are still to come, in order.
    due: VecDeque<Due>,
    /// It was asked to say when a sentence ends.
    is_notified: bool,
}

#[derive(Default)]
enum Conn {
    #[default]
    None,
    /// Some: the next try.
    Connecting(Option<Instant>),
    Up(Link),
}

pub struct Machine {
    /// Where nobody is signed in the target follows the reader.
    is_nobodys: bool,
    conn: Conn,
    job: Option<Job>,
    /// By when what the last order asked has to be answered.
    until: Instant,
    is_on: bool,
    target: bool,
}

impl Machine {
    pub fn new(is_nobodys: bool, now: Instant) -> Self {
        Machine { is_nobodys, conn: Conn::None, job: None, until: now, is_on: false, target: false }
    }

    /// When it wants a `Tick`, if nothing else happens.
    pub fn wake(&self) -> Option<Instant> {
        match (&self.job, &self.conn) {
            (Some(job), _) if job.step == Step::Ending => Some(job.at + FAREWELL),
            (_, Conn::Connecting(Some(again))) => Some((*again).min(self.until)),
            (Some(_), _) => Some(self.until),
            (None, Conn::Up(link)) if !link.due.is_empty() => Some(self.until),
            _ => None,
        }
    }

    pub fn step(&mut self, input: Input, now: Instant) -> Vec<Act> {
        let mut acts = Vec::new();
        let mut changed = false;
        match input {
            Input::Order { order, unsent } => {
                changed = order.changed;
                self.order(order, unsent, &mut acts);
            }
            Input::Connected => {
                if matches!(self.conn, Conn::Connecting(_)) {
                    let mut link = Link::default();
                    send(&mut link, Due::Name, "SET self CLIENT_NAME rouge:screen:main", &mut acts);
                    self.conn = Conn::Up(link);
                }
            }
            Input::NotConnected(kind) => {
                if matches!(self.conn, Conn::Connecting(_)) {
                    if self.job.is_some() && now + AGAIN < self.until {
                        self.conn = Conn::Connecting(Some(now + AGAIN));
                    } else {
                        self.fail(kind, &mut acts);
                    }
                }
            }
            Input::Reply { code, first } => self.reply(code, first, &mut acts),
            Input::Broken(kind) => self.fail(kind, &mut acts),
            Input::Tick => {}
        }
        self.time(now, &mut acts);
        self.advance(now, &mut acts);
        let target = self.is_nobodys && (self.is_on || self.job.as_ref().is_some_and(|job| job.is_farewell));
        if changed || target != self.target {
            self.target = target;
            // (Before anything that waits for it.)
            acts.insert(0, Act::Target(target));
        }
        acts
    }

    fn order(&mut self, order: Order, unsent: bool, acts: &mut Vec<Act>) {
        self.until = order.at + LIMIT;
        self.is_on = order.is_on;
        let is_farewell = !order.is_on;
        self.job = order.said.map(|said| Job { said, is_farewell, step: Step::Cancel, at: order.at, may_retry: false, id: None, ended: None });
        match &mut self.conn {
            Conn::None => {}
            Conn::Connecting(_) => self.drop_link(acts),
            Conn::Up(link) => {
                // Being set up, or with something of ours not yet gone: nothing of it can be playing, as
                // `CANCEL self` went before, and dropping it is what stops the rest.
                if unsent || link.due.iter().any(|due| matches!(due, Due::Name | Due::Language | Due::Notify | Due::Speak)) {
                    self.drop_link(acts);
                } else {
                    if link.due.back() != Some(&Due::Cancel) {
                        send(link, Due::Cancel, "CANCEL self", acts);
                    }
                    // The screen is left, the reader is off and has nothing more to say, or the connection was
                    // a farewell's.
                    if order.leaves || link.is_notified || (!order.is_on && self.job.is_none()) {
                        self.drop_link(acts);
                    } else if let Some(job) = &mut self.job {
                        (job.step, job.may_retry) = (Step::Language, true);
                    }
                }
            }
        }
    }

    fn reply(&mut self, code: u16, first: String, acts: &mut Vec<Act>) {
        let Conn::Up(link) = &mut self.conn else { return };
        // What the voice says by itself.
        if code == 702 || code == 703 {
            if !link.is_notified {
                return self.fail(ErrorKind::InvalidData, acts);
            }
            if let Some(job) = self.job.as_mut().filter(|job| job.is_farewell) {
                if job.step == Step::Ending && job.id.as_ref() == Some(&first) {
                    self.finish(acts);
                } else {
                    job.ended = Some(first);
                }
            }
            return;
        }
        // (A refused request is still due as it fails: something was asked, so it is said.)
        let Some(&due) = link.due.front().filter(|due| due.code() == code) else { return self.fail(ErrorKind::InvalidData, acts) };
        link.due.pop_front();
        if due == Due::Notify {
            link.is_notified = true;
        }
        if due == Due::Text
            && let Some(job) = self.job.as_mut().filter(|job| job.step == Step::Queued)
        {
            acts.push(Act::Heard);
            if !job.is_farewell {
                self.job = None;
            } else if job.ended.as_ref() == Some(&first) {
                self.finish(acts);
            } else {
                (job.step, job.id) = (Step::Ending, Some(first));
            }
        }
    }

    fn time(&mut self, now: Instant, acts: &mut Vec<Act>) {
        let is_due = matches!(&self.conn, Conn::Up(link) if !link.due.is_empty());
        match &self.job {
            Some(job) if job.step == Step::Ending => {
                if now >= job.at + FAREWELL {
                    self.finish(acts);
                }
            }
            job => {
                if now >= self.until && (job.is_some() || is_due) {
                    self.fail(ErrorKind::TimedOut, acts);
                } else if matches!(self.conn, Conn::Connecting(Some(again)) if again <= now) {
                    self.conn = Conn::Connecting(None);
                    acts.push(Act::Connect);
                }
            }
        }
    }

    /// The next request of the sentence, when every reply is in.
    fn advance(&mut self, now: Instant, acts: &mut Vec<Act>) {
        let Some(job) = &mut self.job else { return };
        if job.step >= Step::Queued {
            return;
        }
        if now >= self.until {
            return self.fail(ErrorKind::TimedOut, acts);
        }
        let link = match &mut self.conn {
            Conn::None => {
                job.step = Step::Cancel;
                self.conn = Conn::Connecting(None);
                return acts.push(Act::Connect);
            }
            Conn::Up(link) if link.due.is_empty() => link,
            _ => return,
        };
        let (due, line, next) = match job.step {
            Step::Cancel => (Due::Cancel, "CANCEL self".to_owned(), Step::Language),
            Step::Language => (Due::Language, format!("SET self LANGUAGE {}", job.said.lang), if job.is_farewell { Step::NotifyEnd } else { Step::Speak }),
            Step::NotifyEnd => (Due::Notify, "SET self NOTIFICATION END on".to_owned(), Step::NotifyCancel),
            Step::NotifyCancel => (Due::Notify, "SET self NOTIFICATION CANCEL on".to_owned(), Step::Speak),
            Step::Speak => (Due::Speak, "SPEAK".to_owned(), Step::Text),
            Step::Text | Step::Queued | Step::Ending => {
                job.step = Step::Queued;
                link.due.push_back(Due::Text);
                return acts.push(Act::Send { bytes: format!("{}\r\n.\r\n", job.said.text).into_bytes(), is_text: true });
            }
        };
        job.step = next;
        send(link, due, &line, acts);
    }

    fn drop_link(&mut self, acts: &mut Vec<Act>) {
        if !matches!(self.conn, Conn::None) {
            self.conn = Conn::None;
            acts.push(Act::Drop);
        }
    }

    /// The sentence is over; after a farewell there is no connection while the reader is off.
    fn finish(&mut self, acts: &mut Vec<Act>) {
        if self.job.take().is_some_and(|job| job.is_farewell) {
            self.drop_link(acts);
        }
    }

    fn fail(&mut self, kind: ErrorKind, acts: &mut Vec<Act>) {
        let is_asked = self.job.as_ref().is_some_and(|job| job.step < Step::Ending) || matches!(&self.conn, Conn::Up(link) if !link.due.is_empty());
        self.drop_link(acts);
        match &mut self.job {
            // (Its text has not left: certain that it was not taken.)
            Some(job) if job.may_retry && job.step < Step::Queued => (job.may_retry, job.step) = (false, Step::Cancel),
            _ => {
                self.job = None;
                // (An idle connection that ends is no failure.)
                if is_asked {
                    acts.push(Act::Failed(kind));
                }
            }
        }
    }
}

fn send(link: &mut Link, due: Due, line: &str, acts: &mut Vec<Act>) {
    link.due.push_back(due);
    acts.push(Act::Send { bytes: format!("{line}\r\n").into_bytes(), is_text: false });
}

/// The first whole reply in `bytes`: its code, the text of its first line if it has more than one, and its
/// length. A reply is lines of one code, `-` after it on each but the last, which has a space. None: not whole.
pub fn reply(bytes: &[u8]) -> Result<Option<(u16, String, usize)>, ()> {
    let (mut end, mut code, mut first) = (0, None, String::new());
    for line in bytes.split_inclusive(|b| *b == b'\n') {
        let Some(line) = line.strip_suffix(b"\n") else { break };
        end += line.len() + 1;
        let line = line.strip_suffix(b"\r").ok_or(())?;
        if line.len() < 4 || !line[..3].iter().all(u8::is_ascii_digit) {
            return Err(());
        }
        let this = line[..3].iter().fold(0, |code, digit| code * 10 + u16::from(digit - b'0'));
        if *code.get_or_insert(this) != this {
            return Err(());
        }
        match line[3] {
            b'-' if first.is_empty() => first = String::from_utf8_lossy(&line[4..]).into_owned(),
            b'-' => {}
            b' ' => return Ok(Some((this, first, end))),
            _ => return Err(()),
        }
    }
    Ok(None)
}

#[cfg(test)]
mod tests;
