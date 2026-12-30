//! What the voice's thread does (voice.rs), as a step: what happened and when, and what to do about it. Nothing
//! here touches a socket or waits, so the tests walk it through every order of things.
//!
//! **An order replaces the one before it** at any point. What was under way is over: a sentence whose text has not
//! left does not leave, and the connection is dropped if it was in the middle of being set up. A connection that
//! may hold a sentence is told `CANCEL self` itself, the farewell's too.
//!
//! **The limit** of what an order asks is `LIMIT` from the order, and `COLD` where the voice may have to start
//! first and has not answered: after the voice's target was started, and on the installer's stick on every new
//! connection, as connecting is what starts it there.
//!
//! **Reader off:** the farewell is a sentence like any other. The target and the connection, over which the
//! farewell can still be cancelled, go `GRACE` after the keys, not if the reader is on again by then. So no
//! press after press starts the target more than once in that time.
//!
//! **Events** (7xx: `702 END`, `703 CANCELED`) are asked for by nobody. One that comes all the same is not taken
//! for an answer.
//!
//! **The requests**, each with the one code that takes it: the client's name 208, `CANCEL self` 213, the language
//! 201, `SPEAK` 230, the text 225, and, before the language where it is to change, the priority 202. Anything else
//! ends the connection.
//!
//! **A sentence's text carries its order's number**, and leaves only while that is the last order given
//! (voice.rs). In a person's session the voice's socket unit is asked for once a sentence, at its first try to
//! connect.
//!
//! **A sentence is sent again** once, on a new connection, only where the old one was there from before and
//! failed before the text left. On the installer's stick also where a new one is closed without an answer:
//! the base may end a voice as it is connected to.
//!
//! **A target that lost its voice** (T2675): where nobody is signed in and the reader is on, it is asked for
//! again (`Act::Again`) when a connection is closed by the other end, and when a sentence finds nobody at the
//! socket. The sentence then has `COLD` from its order, and its try on a new connection if its text has not
//! left. Once for a sentence, counting the order that started the target for it, and once for a connection
//! that is closed while nothing is asked. Never with the reader off.

use std::{
    collections::VecDeque,
    io::ErrorKind,
    time::{Duration, Instant},
};

/// From the order to the voice's last answer to it.
pub const LIMIT: Duration = Duration::from_secs(1);
/// The same, until a voice that was just started has answered.
pub const COLD: Duration = Duration::from_secs(5);
/// From the reader turned off to the end of the voice's target and of the connection.
pub const GRACE: Duration = Duration::from_secs(10);
/// Between two tries to connect.
pub const AGAIN: Duration = Duration::from_millis(20);
/// The longest reply that is read.
pub const REPLY_MOST: usize = 4096;

#[derive(Clone, Debug, PartialEq)]
pub struct Said {
    pub text: String,
    pub lang: String,
    /// Said only if nothing else is being said, by anybody who speaks to the same voice.
    pub is_low: bool,
}

/// Where the voice is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Place {
    /// In a person's session (their lock): the socket's unit is asked for.
    Person,
    /// The sign-in screen and first setup: the voice's target follows the reader.
    Screen,
    /// The installer's stick: nothing is ordered; a connection starts the voice, and its end ends it.
    Stick,
}

/// What the compositor asks. Of two that the thread has not taken, the newer one stands, but that the screen was
/// left and that the reader changed are kept (`after`).
#[derive(Clone, Debug)]
pub struct Order {
    /// How many orders had been given with this one: the newer has the larger.
    pub number: u64,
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
    /// A whole reply.
    /// `unsent`: how many of what was to be sent has not wholly left.
    Reply { code: u16, unsent: usize },
    /// The connection is gone, or what came is no reply.
    Broken(ErrorKind),
    /// Time has passed.
    Tick,
}

#[derive(Debug, PartialEq)]
pub enum Act {
    Connect,
    /// The voice's socket unit, in a person's session.
    Socket,
    /// `text_of`: this is a sentence's text, of the order with that number.
    Send { bytes: Vec<u8>, text_of: Option<u64> },
    Drop,
    /// Whether the voice's target is wanted, where nobody is signed in.
    Target(bool),
    /// The target that is wanted is to be ordered once more: its voice is gone.
    Again,
    /// The voice took a sentence.
    Heard,
    /// It did not.
    Failed(ErrorKind),
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Due {
    Name,
    Cancel,
    Priority,
    Language,
    Speak,
    Text,
}

impl Due {
    fn code(self) -> u16 {
        match self {
            Due::Name => 208,
            Due::Cancel => 213,
            Due::Priority => 202,
            Due::Language => 201,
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
    Speak,
    Text,
    /// The text has left, or may have.
    Queued,
}

struct Job {
    said: Said,
    /// Of the order that asked for it, and when that was.
    number: u64,
    at: Instant,
    step: Step,
    /// The connection was there before it, and it was not tried anew.
    may_retry: bool,
    /// It was tried anew.
    is_retried: bool,
    /// The target was ordered for it.
    has_ordered: bool,
}

#[derive(Default)]
struct Link {
    /// The replies that are still to come, in order.
    due: VecDeque<Due>,
    /// The priority that was asked for is the lowest.
    is_low: bool,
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
    place: Place,
    conn: Conn,
    job: Option<Job>,
    /// By when what the last order asked has to be answered.
    until: Instant,
    is_on: bool,
    target: bool,
    /// The target stays once it was wanted (the setup of a computer): another orders it too, on a connection
    /// of its own, so a stop of ours could arrive after that one's start.
    keeps_target: bool,
    /// Where the reader was turned off: when the target and the connection go.
    stop_at: Option<Instant>,
    /// The target was started, and the voice has not answered since.
    is_cold: bool,
}

impl Machine {
    pub fn new(place: Place, now: Instant) -> Self {
        Machine { place, conn: Conn::None, job: None, until: now, is_on: false, target: false, stop_at: None, is_cold: false, keeps_target: false }
    }

    /// `keeps`: a target that was wanted stays.
    pub fn keeping_target(mut self, keeps: bool) -> Self {
        self.keeps_target = keeps;
        self
    }

    /// When it wants a `Tick`, if nothing else happens.
    pub fn wake(&self) -> Option<Instant> {
        let asked = match (&self.job, &self.conn) {
            (_, Conn::Connecting(Some(again))) => Some((*again).min(self.until)),
            (Some(_), _) => Some(self.until),
            (None, Conn::Up(link)) if !link.due.is_empty() => Some(self.until),
            _ => None,
        };
        asked.into_iter().chain(self.stop_at).min()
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
                    if self.job.is_some() && matches!(kind, ErrorKind::ConnectionRefused | ErrorKind::NotFound) {
                        self.orders_again(&mut acts);
                    }
                    if self.job.is_some() && now + AGAIN < self.until {
                        self.conn = Conn::Connecting(Some(now + AGAIN));
                    } else {
                        self.fail(kind, false, &mut acts);
                    }
                }
            }
            Input::Reply { code, unsent } => self.reply(code, unsent, &mut acts),
            // (What came and is no reply is we ending it, not the other end.)
            Input::Broken(kind) => self.fail(kind, kind != ErrorKind::InvalidData, &mut acts),
            Input::Tick => {}
        }
        self.time(now, &mut acts);
        self.advance(now, &mut acts);
        let is_screen = self.place == Place::Screen;
        let target = is_screen && (self.is_on || (self.target && (self.keeps_target || self.stop_at.is_some())));
        // (Nothing is waiting for a voice whose target goes.)
        self.is_cold &= target;
        if is_screen && (changed || target != self.target) {
            self.target = target;
            // (Before anything that waits for it.)
            acts.insert(0, Act::Target(target));
        }
        acts
    }

    fn order(&mut self, order: Order, unsent: bool, acts: &mut Vec<Act>) {
        let starts = self.place == Place::Screen && !self.target;
        if order.is_on {
            // (A target that is not up is started by this order.)
            self.is_cold |= self.place == Place::Screen && !self.target;
            self.stop_at = None;
        } else if order.changed {
            self.stop_at = Some(order.at + GRACE);
        }
        self.is_on = order.is_on;
        let number = order.number;
        self.job = order.said.map(|said| Job { said, number, at: order.at, step: Step::Cancel, may_retry: false, is_retried: false, has_ordered: starts });
        match &mut self.conn {
            Conn::None => {}
            Conn::Connecting(_) => self.drop_link(acts),
            Conn::Up(link) => {
                // Being set up, or with something of ours not yet gone: nothing of it can be playing, as
                // `CANCEL self` went before, and dropping it is what stops the rest.
                if unsent || link.due.iter().any(|due| matches!(due, Due::Name | Due::Priority | Due::Language | Due::Speak)) {
                    self.drop_link(acts);
                } else {
                    if link.due.back() != Some(&Due::Cancel) {
                        send(link, Due::Cancel, "CANCEL self", acts);
                    }
                    // The screen is left, or the reader is off and has nothing more to say.
                    if order.leaves || (!order.is_on && self.job.is_none()) {
                        self.drop_link(acts);
                    } else if let Some(job) = &mut self.job {
                        (job.step, job.may_retry) = (Step::Language, true);
                    }
                }
            }
        }
        // (Here, before the clock is looked at: an order may be taken late. On the stick a connection that
        // does not stand has the voice to start.)
        let has_to_start = self.is_cold || (self.place == Place::Stick && matches!(self.conn, Conn::None));
        self.until = order.at + if has_to_start { COLD } else { LIMIT };
    }

    fn reply(&mut self, code: u16, unsent: usize, acts: &mut Vec<Act>) {
        let Conn::Up(link) = &mut self.conn else { return };
        // An event: no answer to anything. Where nothing is asked, nothing has to be said at all.
        if (700..800).contains(&code) {
            if link.due.is_empty() {
                self.drop_link(acts);
            }
            return;
        }
        // (A refused request is still due as it fails: something was asked, so it is said.)
        // (The requests that have not left are the last of those due: where they are all of them, this answers one.)
        let answered = link.due.front().filter(|due| due.code() == code && link.due.len() > unsent);
        let Some(&due) = answered else { return self.fail(ErrorKind::InvalidData, false, acts) };
        link.due.pop_front();
        self.is_cold = false;
        if due == Due::Text && self.job.as_ref().is_some_and(|job| job.step == Step::Queued) {
            self.job = None;
            acts.push(Act::Heard);
        }
    }

    fn time(&mut self, now: Instant, acts: &mut Vec<Act>) {
        if self.stop_at.is_some_and(|at| at <= now) {
            self.stop_at = None;
            self.drop_link(acts);
            self.job = None;
        }
        let is_due = matches!(&self.conn, Conn::Up(link) if !link.due.is_empty());
        if now >= self.until && (self.job.is_some() || is_due) {
            self.fail(ErrorKind::TimedOut, false, acts);
        } else if matches!(self.conn, Conn::Connecting(Some(again)) if again <= now) {
            self.conn = Conn::Connecting(None);
            acts.push(Act::Connect);
        }
    }

    /// The next request of the sentence, when every reply is in.
    fn advance(&mut self, now: Instant, acts: &mut Vec<Act>) {
        let Some(job) = &mut self.job else { return };
        if job.step == Step::Queued {
            return;
        }
        if now >= self.until {
            return self.fail(ErrorKind::TimedOut, false, acts);
        }
        let link = match &mut self.conn {
            Conn::None => {
                job.step = Step::Cancel;
                self.conn = Conn::Connecting(None);
                if self.place == Place::Stick {
                    self.until = job.at + COLD;
                }
                // (Here alone: a later try of the same connection asks for nothing.)
                if self.place == Place::Person {
                    acts.push(Act::Socket);
                }
                return acts.push(Act::Connect);
            }
            Conn::Up(link) if link.due.is_empty() => link,
            _ => return,
        };
        if job.step == Step::Language && job.said.is_low != link.is_low {
            link.is_low = job.said.is_low;
            let priority = if link.is_low { "notification" } else { "text" };
            return send(link, Due::Priority, &format!("SET self PRIORITY {priority}"), acts);
        }
        let (due, line, next) = match job.step {
            Step::Cancel => (Due::Cancel, "CANCEL self".to_owned(), Step::Language),
            Step::Language => (Due::Language, format!("SET self LANGUAGE {}", job.said.lang), Step::Speak),
            Step::Speak => (Due::Speak, "SPEAK".to_owned(), Step::Text),
            Step::Text | Step::Queued => {
                job.step = Step::Queued;
                link.due.push_back(Due::Text);
                return acts.push(Act::Send { bytes: format!("{}\r\n.\r\n", job.said.text).into_bytes(), text_of: Some(job.number) });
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

    /// The voice is not there where the target should have it: the target is ordered once more, if the
    /// sentence, where there is one, has had no order yet. It then has as long as for a voice just started.
    fn orders_again(&mut self, acts: &mut Vec<Act>) -> bool {
        // (A target is wanted only where nobody is signed in and there is a manager: `Place::Screen`.)
        if !self.is_on || !self.target {
            return false;
        }
        if let Some(job) = &mut self.job {
            if std::mem::replace(&mut job.has_ordered, true) {
                return false;
            }
            self.until = job.at + COLD;
        }
        self.is_cold = true;
        acts.push(Act::Again);
        true
    }

    /// `is_closed`: the other end closed the connection.
    fn fail(&mut self, kind: ErrorKind, is_closed: bool, acts: &mut Vec<Act>) {
        let is_asked = self.job.is_some() || matches!(&self.conn, Conn::Up(link) if !link.due.is_empty());
        // (A text that has left and has no answer may be playing: its connection does not go without `CANCEL`.)
        if let Conn::Up(link) = &mut self.conn
            && link.due.contains(&Due::Text)
            && !link.due.contains(&Due::Cancel)
        {
            send(link, Due::Cancel, "CANCEL self", acts);
        }
        self.drop_link(acts);
        let is_ordered = is_closed && self.orders_again(acts);
        let is_stick = self.place == Place::Stick;
        match &mut self.job {
            // (Its text has not left: certain that it was not taken.)
            Some(job) if job.step < Step::Queued && (job.may_retry || !job.is_retried && (is_ordered || is_stick && is_closed)) => {
                (job.may_retry, job.is_retried, job.step) = (false, true, Step::Cancel)
            }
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
    acts.push(Act::Send { bytes: format!("{line}\r\n").into_bytes(), text_of: None });
}

/// The first whole reply in `bytes`: its code and its length. A reply is lines of one code, `-` after it on each
/// but the last, which has a space. None: not whole.
pub fn reply(bytes: &[u8]) -> Result<Option<(u16, usize)>, ()> {
    let (mut end, mut code) = (0, None);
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
            b'-' => {}
            b' ' => return Ok(Some((this, end))),
            _ => return Err(()),
        }
    }
    Ok(None)
}

#[cfg(test)]
mod tests;
