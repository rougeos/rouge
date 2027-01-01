//! The sign-in screen's side of the account service (T2326;
//! docs/proposals/lock-and-sign-in.md, sections 3, 4 and 9). The other side is
//! os/accounts/src/greet.rs, which has the words between them.
//!
//! In a session of class `greeter` the lock asks this and not check.rs. **Nothing
//! here opens the lock:** a person who signs in gets a session of their own, which
//! the service brings forward, and then it ends this one.
//!
//! - **The list** is a connection that is kept (accounts_line.rs). It has a line now
//!   and one at each change.
//! - **Who is chosen** is known here and nowhere else: whoever signed in last, or
//!   else the first of the list. Left and Right choose another while nothing is
//!   typed, and Escape the one that it began with. A choice empties the field.
//! - **One who goes gives way to the next** (T2472). Where the chosen person leaves the
//!   list, what was typed goes, and the next in its order is chosen, or else the one
//!   before: a screen with nobody chosen does not say what to press. Nobody is chosen
//!   while there is nobody, and where the one who was picked on the screen before this
//!   is not in the list: that is waited for as long as for who it was (`TOLD`), and then
//!   somebody is chosen as at the start.
//! - **There is a field** once somebody could sign in (`Greet::has_field`), and then
//!   also while the service is gone, with its sign, as at any lock. And not before it is
//!   known who was picked on the screen before this one (between.rs), nor for somebody who
//!   is signed in, where the service can bring their own locked screen: Return does that.
//! - **A sign-in** has a connection of its own, made at Return: the service gives a
//!   request 10 s, and answers one on each. It says the steps before its answer,
//!   each once and in their order, and each has its limit. So every try has an end.
//! - **One that is given up** (Escape, a sleep, the limit) ends its connection. The
//!   service takes back what it did, but not once it has begun to bring the session
//!   to the front: then it goes on to its end. Another session in front is no reason
//!   to give up, as that is what a sign-in is for (lock.rs, `lock_on`).
//!
//! The program that draws the locked screen is told all of this but the password
//! (`Greet::who`), and may choose somebody after a press on it (lock_program.rs).
//!
//! The log has the steps and the answers, and nobody's name.

use std::{fmt::Display, path::PathBuf, rc::Rc, time::Duration};

use serde_json::json;
use smithay::{
    input::keyboard::{Keysym, ModifiersState, keysyms},
    reexports::calloop::RegistrationToken,
};

use crate::{
    accounts_line::{AccountsLine, Holder, TURN},
    between::{TOLD, WORDS},
    check::{self, PasswordSet},
    lock::Sign,
    password::For,
    state::Comp,
};

/// Where the service listens. The folder is root's, so nobody else can answer
/// there.
pub const SOCKET: &str = "/run/rouge/greet";
/// The longest list there can be: the service has an ID for 1023 accounts (its
/// subid.rs, SLOTS), and one is at most 1200 bytes here: 1024 of the full name (256
/// characters, record.rs), 31 of the other, and the words around them.
const LONGEST: usize = 1024 * 1200;
const LIST: Holder = Holder { line: |state| &mut state.check.greet.list, longest: LONGEST, end: b'\n', opened: |_| {}, said: Comp::greet_listed, lost: Comp::greet_list_lost };
/// The longest answer to a sign-in is a wrong password's, with who set the one that counts: a full name (256
/// characters of 4 bytes; the two that JSON writes longer than they are have 2, and no control character is
/// in one), a sign-in name, and 512 for the words and the numbers around them.
const LONGEST_ANSWER: usize = 1024 + 31 + 512;
const SIGN_IN: Holder = Holder { line: |state| &mut state.check.greet.sign_in, longest: LONGEST_ANSWER, end: b'\n', opened: |_| {}, said: Comp::greet_said, lost: Comp::greet_lost };

/// What the service says of a sign-in, one line each.
#[derive(Debug, PartialEq, serde::Deserialize)]
#[serde(untagged)]
enum Said {
    Step { step: Step },
    Answer(Answer),
}

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Step {
    Checking,
    /// The password is right: the session starts behind this one.
    Starting,
    /// It is in front.
    Showing,
}

impl Step {
    /// How long until the service says the next thing: its own limits on the longest
    /// way there, one after the other, and 10 s for what has none. (os/accounts/src
    /// has the names.) Only a service that stands still comes to the end of it.
    fn limit(self) -> Duration {
        // A session that did not come is taken back before that is said: this screen
        // forward again (BACK), its stop, the account's lock (CHECK_WAIT), and the end
        // of its programs (procs.rs).
        const TAKES_BACK: u64 = 5 + 10 + 10 + 15;
        Duration::from_secs(match self {
            // A turn (LONGEST_WAIT), the longest check seen, the folder and then the
            // disk's space (FOLDER_WAIT for each).
            Step::Checking => 30 + 30 + 30 + 30 + 10,
            // One that still ends (ENDING), the account's lock, the start (READY).
            Step::Starting => 20 + 10 + 20 + TAKES_BACK + 10,
            // A frame (FRAME), the account's lock.
            Step::Showing => 3 + 10 + TAKES_BACK + 10,
        })
    }
}

#[derive(Debug, PartialEq, serde::Deserialize)]
#[serde(tag = "answer", rename_all = "lowercase")]
enum Answer {
    /// It answers this connection.
    Ready,
    /// The session has shown a frame.
    Done,
    /// `seconds`: until the next try.
    Wrong {
        seconds: u64,
        #[serde(default, deserialize_with = "check::readable")]
        password_set: Option<PasswordSet>,
    },
    /// Nothing was checked: there are so many seconds left.
    Early { seconds: u64 },
    /// It has another's try, or still the one that was given up.
    Busy,
    Unavailable { reason: String },
    /// The password was right, and the desktop did not come.
    Failed { at: String },
}

#[derive(serde::Deserialize)]
struct List {
    accounts: Vec<Account>,
    /// Who signed in last.
    last: Option<String>,
}

/// One of the people, as the service says it and as the program is told.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
pub struct Account {
    /// The sign-in name.
    user: String,
    /// The full name.
    #[serde(default)]
    name: Option<String>,
    /// `inactive`, `active` (signed in), `closing` (being signed out), and others.
    state: String,
    /// Their last sign-out could not save everything.
    #[serde(default)]
    unsaved: bool,
    /// Why they cannot sign in at all, known before anything is typed: `OLD_LAYOUT`. The field that
    /// the service says it in is named here and nowhere else (a stand-in until the service has it);
    /// without it, or with a word not known, an account is as today.
    #[serde(default, rename(deserialize = "why"), skip_serializing_if = "Option::is_none")]
    cannot: Option<String>,
}

/// The service's word for an account that an earlier version of the system made, with its old
/// layout: in a person's row, and as the reason of a sign-in that is tried all the same.
const OLD_LAYOUT: &str = "old_layout";

/// What the program that draws the locked screen is told of the sign-in screen.
#[derive(Debug, Clone, PartialEq)]
pub struct Who {
    people: Rc<Vec<Account>>,
    pub chosen: Option<String>,
    /// What the service said last of the sign-in that runs.
    step: Option<Step>,
    /// Why the last try came to nothing: the service's reason, or `desktop` for one
    /// that did not come. None with a sign too, where no reason was given.
    why: Option<String>,
}

impl Who {
    /// Its fields, into a state's line.
    pub fn add_to(&self, line: &mut serde_json::Value) {
        line["people"] = json!(*self.people);
        line["chosen"] = json!(self.chosen);
        line["step"] = json!(self.step);
        line["why"] = json!(self.why);
    }
}

#[derive(Default)]
pub struct Greet {
    list: AccountsLine,
    sign_in: AccountsLine,
    /// Everyone who has an account, and who signed in last, as the service said it last.
    people: Rc<Vec<Account>>,
    last: Option<String>,
    chosen: Option<String>,
    /// Who was chosen first, by the list or on the screen before this one.
    began: Option<String>,
    /// Who was picked there, until a list has them. Nobody is chosen meanwhile.
    told: Option<String>,
    /// The end of that wait.
    clock: Option<RegistrationToken>,
    /// What the service said last of the sign-in that runs.
    step: Option<Step>,
    /// Why the last one came to nothing (`Who::why`), whether its sign still stands or not; and on
    /// every screen, why the last change to another person did (between.rs).
    pub why: Option<String>,
}

impl Greet {
    /// Whether there is a field for a password: somebody is chosen, and there is
    /// one at least who is not just being signed out. (While a sign-in runs the
    /// service may close what the one before it had opened.)
    pub fn has_field(&self) -> bool {
        self.runs() || self.chosen.is_some() && self.people.iter().any(|p| p.state != "closing")
    }

    /// Whether the list has that person.
    fn has(&self, user: Option<&String>) -> bool {
        self.people.iter().any(|p| Some(&p.user) == user)
    }

    /// Whether this screen shows that person.
    pub fn knows(&self, user: &String) -> bool {
        self.has(Some(user))
    }

    /// Whom the screen begins with, where nobody has picked anybody.
    fn first(&self) -> Option<String> {
        self.last.clone().filter(|user| self.has(Some(user))).or_else(|| self.people.first().map(|p| p.user.clone()))
    }

    /// Whether the chosen person is just being signed out.
    fn is_closing(&self) -> bool {
        self.people.iter().any(|p| Some(&p.user) == self.chosen.as_ref() && p.state == "closing")
    }

    /// Whether the chosen person is signed in, with a desktop that can be brought forward. (Not while this screen
    /// signs them in.) That word alone says so: with any other, one that is not known too, the password is asked for.
    fn is_in(&self) -> bool {
        !self.runs() && self.people.iter().any(|p| Some(&p.user) == self.chosen.as_ref() && p.state == "active")
    }

    /// Whether the chosen person's account cannot be opened by this system: no field for them.
    pub fn is_old(&self) -> bool {
        self.people.iter().any(|p| Some(&p.user) == self.chosen.as_ref() && p.cannot.as_deref() == Some(OLD_LAYOUT))
    }

    /// The service refused the chosen person's sign-in with that word: their row says it from now.
    fn refused_as_old(&mut self) {
        let chosen = self.chosen.clone();
        if let Some(person) = Rc::make_mut(&mut self.people).iter_mut().find(|p| Some(&p.user) == chosen.as_ref()) {
            person.cannot = Some(OLD_LAYOUT.into());
        }
    }

    /// `has_sign`: the last try still has one.
    fn who(&self, has_sign: bool) -> Who {
        let why = self.why.clone().filter(|_| has_sign);
        Who { people: self.people.clone(), chosen: self.chosen.clone(), step: self.step.filter(|_| self.runs()), why }
    }

    /// Somebody is chosen by name. False: nobody has it, or they are chosen already.
    fn pick(&mut self, user: &str) -> bool {
        let is_other = self.chosen.as_deref() != Some(user) && self.people.iter().any(|p| p.user == user);
        if is_other {
            (self.chosen, self.told) = (Some(user.into()), None);
        }
        is_other
    }

    /// Who was picked on the screen before this one, if anybody. Whether another person is chosen by that,
    /// or nobody.
    fn tells(&mut self, user: Option<String>) -> bool {
        let is_nobody = user.is_none();
        if is_nobody && self.chosen.is_some() {
            return false;
        }
        let was = self.chosen.take();
        // (With nobody picked, one who had not come is waited for no more.)
        (self.chosen, self.told) = if is_nobody { (self.first(), None) } else if self.has(user.as_ref()) { (user, None) } else { (None, user) };
        self.began = self.chosen.clone();
        was != self.chosen
    }

    /// What stands over the field on the plain screen (letters.rs): the chosen
    /// person's sign-in name, with a mark on each side where Left and Right choose
    /// somebody. None: there is nobody at all.
    pub fn shows(&self) -> Option<String> {
        let at = self.people.iter().position(|p| Some(&p.user) == self.chosen.as_ref());
        let last = self.people.len().checked_sub(1)?;
        let mark = |is_there: bool, mark: char| if is_there { mark } else { ' ' };
        // (A mark that is not there keeps its place, so that the name keeps its.)
        Some(format!("{} {} {}", mark(at != Some(0), '<'), self.chosen.as_deref().unwrap_or(""), mark(at != Some(last), '>')))
    }

    /// Whether a sign-in runs.
    pub fn runs(&self) -> bool {
        self.sign_in.runs().is_some()
    }

    /// Whether the service has been asked to sign somebody in, and has not answered.
    pub fn is_asked(&self) -> bool {
        self.sign_in.is_asked()
    }

    /// Whether the service has gone, and is not back.
    pub fn is_lost(&self) -> bool {
        self.list.is_lost()
    }

    /// The list is this now. Whether another person is chosen by that, or nobody.
    fn list_is(&mut self, list: List) -> bool {
        let people = list.accounts.into_iter().filter(|p| is_name(&p.user)).collect();
        let before = std::mem::replace(&mut self.people, Rc::new(people));
        self.last = list.last;
        // Nobody stands in for who was picked.
        if let Some(told) = self.told.take() {
            return self.tells(Some(told));
        }
        if self.has(self.chosen.as_ref()) {
            return false;
        }
        // The next in the order that they were in, or else the one before.
        let gone = self.chosen.take();
        let at = before.iter().position(|p| Some(&p.user) == gone.as_ref()).unwrap_or(0);
        let next = before[at..].iter().chain(before[..at].iter().rev()).find(|p| self.has(Some(&p.user)));
        self.chosen = next.map(|p| p.user.clone()).or_else(|| self.first());
        if !self.has(self.began.as_ref()) {
            self.began = self.chosen.clone();
        }
        gone != self.chosen
    }

    /// Whether another is chosen than the one that the screen began with, who is
    /// there. (Where one is waited for, only an arrow or a press chooses.)
    fn can_go_back(&self) -> bool {
        self.chosen.is_some() && self.chosen != self.began && self.has(self.began.as_ref())
    }

    /// Another person is chosen that way. False: there is none.
    fn choose(&mut self, way: Way) -> bool {
        let at = self.people.iter().position(|p| Some(&p.user) == self.chosen.as_ref());
        let next = match (way, at) {
            (Way::Before, Some(at)) => at.checked_sub(1),
            (Way::After, Some(at)) => Some(at + 1),
            (Way::Before, None) => self.people.len().checked_sub(1),
            (Way::After, None) => Some(0),
            (Way::Back, _) => self.people.iter().position(|p| Some(&p.user) == self.began.as_ref()),
        };
        let Some(next) = next.and_then(|n| self.people.get(n)) else { return false };
        (self.chosen, self.told) = (Some(next.user.clone()), None);
        true
    }
}

/// Which way the next person is: in the list's order, or whom the screen began with.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Way {
    Before,
    After,
    Back,
}

/// Whether the service could have an account of this name (os/accounts/src/util.rs,
/// `valid_name`). It goes into the request as it is.
pub fn is_name(name: &str) -> bool {
    let is_part = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-');
    name.len() <= 31 && name.starts_with(|c: char| c.is_ascii_lowercase() || c == '_') && name.bytes().all(is_part)
}

impl Comp {
    /// Connects to the service at `socket`, at the start.
    pub fn greet_start(&mut self, socket: PathBuf) {
        let all = [LIST, SIGN_IN, WORDS].into_iter().try_for_each(|holder| self.accounts_start(holder, socket.clone()));
        match all {
            Ok(()) => self.accounts_open(LIST),
            Err(e) => tracing::warn!("nobody can sign in: {e}"),
        }
    }

    /// One line on the list's connection. Err: it is no list.
    fn greet_listed(&mut self, line: &[u8]) -> Result<(), &'static str> {
        const ELSE: &str = "the service said something else than the accounts";
        let greet = &mut self.check.greet;
        if !greet.list.is_ready() {
            if serde_json::from_slice(line).ok() != Some(Answer::Ready) {
                return Err(ELSE);
            }
            greet.list.answers()?;
            greet.list.say("{\"op\":\"list\"}\n")?;
            // (Also after a start of the service's, which may know more words than the one before.)
            self.accounts_open(WORDS);
            self.lock_field();
            return Ok(());
        }
        let list: List = serde_json::from_slice(line).map_err(|_| ELSE)?;
        let is_other = greet.list_is(list);
        tracing::info!("the accounts: {}", greet.people.len());
        if is_other {
            self.greet_ends("the chosen person has no account any more");
            self.greet_other();
        } else if !greet.has_field() {
            self.password.wipe();
            self.lock.said = None;
        } else if greet.why.as_deref() == Some("closing") && !greet.is_closing() {
            // The sign to wait was for that.
            greet.why = None;
            self.lock.said = self.lock.said.filter(|s| *s != Sign::Wait);
        }
        if self.greet_signed_in().is_some() || self.check.greet.is_old() {
            self.password.wipe();
        }
        self.greet_waits();
        self.between_waits();
        self.lock_field();
        Ok(())
    }

    fn greet_list_lost(&mut self, why: &dyn Display) {
        if self.accounts_lost(LIST) {
            tracing::warn!("nobody can sign in now: {why}");
        }
        self.lock_field();
    }

    /// What a key says to choose, if it does: an arrow, or Escape where it is not
    /// for the sign alone, while nothing is typed and no sign-in runs.
    pub fn greet_key(&self, syms: &[Keysym], held: &ModifiersState) -> Option<Way> {
        let way = match syms {
            [one] if one.raw() == keysyms::KEY_Left => Way::Before,
            [one] if one.raw() == keysyms::KEY_Right => Way::After,
            [one] if one.raw() == keysyms::KEY_Escape && self.check.greet.can_go_back() => Way::Back,
            _ => return None,
        };
        let is_free = !(held.ctrl || held.alt || held.logo) && !self.check.greet.runs() && self.password.dots(For::Lock) == 0;
        is_free.then_some(way)
    }

    /// The person that way is chosen.
    pub fn greet_choose(&mut self, way: Way) {
        if self.check.greet.choose(way) {
            self.greet_other();
            self.greet_waits();
        }
        self.lock_field();
    }

    /// A press on the program that draws the locked screen chose somebody.
    pub fn greet_pick(&mut self, user: &str) {
        if self.check.greet.pick(user) {
            self.greet_ends("another person is chosen");
            self.greet_other();
            self.greet_waits();
            self.lock_field();
        }
    }

    /// Somebody was picked on the screen before this one, or nobody was: then who is chosen stays so.
    pub fn greet_told(&mut self, user: Option<String>) {
        if self.check.greet.tells(user) {
            self.greet_ends("somebody was picked on the screen before");
            self.greet_other();
            self.lock_field();
        }
        self.greet_waits();
    }

    /// One who was picked and is not in the list is waited for `TOLD` at most, from when there is a list.
    fn greet_waits(&mut self) {
        let greet = &mut self.check.greet;
        let is_waiting = greet.told.is_some() && !greet.people.is_empty();
        if !is_waiting && let Some(t) = greet.clock.take() {
            self.handle.remove(t);
        } else if is_waiting && greet.clock.is_none() {
            self.check.greet.clock = self.after(self.check.limit(TOLD), |state| {
                state.check.greet.clock = None;
                tracing::info!("who was picked is not in the list: somebody is chosen as at the start");
                state.greet_told(None);
            });
        }
    }

    /// Whom Return brings forward, with no password here: the chosen person is signed in, and the
    /// service can change to them (between.rs).
    pub fn greet_signed_in(&self) -> Option<String> {
        let greet = &self.check.greet;
        greet.chosen.clone().filter(|_| self.lock.is_greeter && self.between.offers() && greet.is_in())
    }

    /// Whether the service has said who there is.
    pub fn greet_has_list(&self) -> bool {
        !self.check.greet.people.is_empty()
    }

    /// What that program is told of this. None: this is no sign-in screen.
    pub fn greet_who(&self) -> Option<Who> {
        self.lock.is_greeter.then(|| self.check.greet.who(self.lock.said.is_some()))
    }

    /// Another person is chosen, or nobody: nothing that was typed, said or to be
    /// waited for is theirs.
    fn greet_other(&mut self) {
        self.spoken_hushes();
        self.voice_hush();
        self.password.wipe();
        self.lock.said = None;
        self.lock.until = None;
    }

    /// Return was pressed: the chosen person signs in with what was typed. False: it
    /// cannot be asked.
    pub fn greet_ask(&mut self) -> bool {
        let Some(user) = self.check.greet.chosen.clone() else {
            self.password.wipe();
            return false;
        };
        (self.check.greet.step, self.check.greet.why) = (None, None);
        let asks = format!("{{\"op\":\"signin\",\"user\":\"{user}\"");
        self.accounts_ask(SIGN_IN, For::Lock, asks, self.check.limit(check::LIMIT), |state| {
            state.greet_ends("there was no answer in time");
            state.lock_says(Sign::Cannot);
        })
    }

    /// One line on a sign-in's connection. Err: it is none of these, or not its turn
    /// for it.
    fn greet_said(&mut self, line: &[u8]) -> Result<(), &'static str> {
        let said: Said = serde_json::from_slice(line).map_err(|_| check::ELSE)?;
        let answer = match said {
            Said::Step { step } => {
                if self.check.greet.step >= Some(step) {
                    return Err(TURN);
                }
                if self.accounts_go_on(SIGN_IN, self.check.limit(step.limit()))? {
                    tracing::info!("the sign-in: {step:?}");
                    self.check.greet.step = Some(step);
                }
                return Ok(());
            }
            Said::Answer(Answer::Ready) => {
                self.check.greet.sign_in.answers()?;
                self.accounts_send(SIGN_IN);
                return Ok(());
            }
            Said::Answer(answer) => answer,
        };
        let (took, is_in_time) = self.accounts_answered(SIGN_IN, None)?;
        tracing::info!("the sign-in: {answer:?} after {:.1} s", took.as_secs_f64());
        // It answers one request on each.
        self.check.greet.sign_in.leave();
        self.lock.until = match answer {
            Answer::Wrong { seconds, .. } | Answer::Early { seconds } => check::until(seconds),
            _ => None,
        };
        self.check.password_set = match &answer {
            Answer::Wrong { password_set, .. } => password_set.clone(),
            _ => None,
        };
        self.check.greet.why = match &answer {
            Answer::Unavailable { reason } => Some(reason.clone()),
            Answer::Failed { .. } => Some("desktop".into()),
            _ => None,
        };
        if matches!(&answer, Answer::Unavailable { reason } if reason == OLD_LAYOUT) {
            self.check.greet.refused_as_old();
        }
        self.lock.said = match answer {
            _ if !is_in_time => Some(Sign::Cannot),
            Answer::Done | Answer::Ready => None,
            Answer::Wrong { .. } => Some(Sign::Wrong),
            Answer::Early { .. } | Answer::Busy => Some(Sign::Wait),
            // They are being signed out: a try after that is taken.
            Answer::Unavailable { reason } if reason == "closing" => Some(Sign::Wait),
            // No sign: the screen says it of them, as it does where the list did.
            Answer::Unavailable { reason } if reason == OLD_LAYOUT => None,
            Answer::Unavailable { .. } | Answer::Failed { .. } => Some(Sign::Cannot),
        };
        self.lock_field();
        Ok(())
    }

    /// The sign-in that runs is given up, if one does: its connection ends, made or
    /// not, and the service takes back what it did, if the session is not on its way to
    /// the front yet. Nothing is left of the password, sent or not.
    pub fn greet_ends(&mut self, why: &str) {
        if self.accounts_over(SIGN_IN).is_some() {
            tracing::info!("the sign-in is given up: {why}");
            self.check.greet.sign_in.leave();
        }
    }

    /// There is no connection for it, or none any more. The next Return makes one.
    fn greet_lost(&mut self, why: &dyn Display) {
        self.check.greet.sign_in.leave();
        if self.accounts_over(SIGN_IN).is_some() {
            tracing::warn!("the sign-in has no answer: {why}");
            self.lock_says(Sign::Cannot);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list(users: &[&str], last: Option<&str>) -> List {
        let accounts = users.iter().map(|u| Account { user: u.to_string(), state: "inactive".into(), ..Default::default() }).collect();
        List { accounts, last: last.map(Into::into) }
    }

    fn chosen(g: &Greet) -> Option<&str> {
        g.chosen.as_deref()
    }

    #[test]
    fn whoever_signed_in_last_is_chosen_or_else_the_first() {
        for (last, is) in [(Some("tom"), "tom"), (None, "ann"), (Some("gone"), "ann")] {
            let mut g = Greet::default();
            assert!(!g.has_field());
            assert!(g.list_is(list(&["ann", "mei", "tom"], last)) && g.has_field());
            assert_eq!(chosen(&g), Some(is), "{last:?}");
            // Whom the list says later was the last does not matter to a choice.
            assert!(!g.list_is(list(&["ann", "mei", "tom"], Some("mei"))));
            assert_eq!(chosen(&g), Some(is));
        }
    }

    #[test]
    fn one_who_goes_gives_way_to_the_next() {
        let all = ["ann", "mei", "tom"];
        for (goes, left, is) in [
            ("ann", &["mei", "tom"][..], Some("mei")),
            ("mei", &["ann", "tom"], Some("tom")),
            // The last of the list: the one before.
            ("tom", &["ann", "mei"], Some("mei")),
            // Others go with them, and others come.
            ("mei", &["ann"], Some("ann")),
            ("ann", &["bob", "tom"], Some("tom")),
            // Nobody of that list is left: as at the start.
            ("mei", &["bob", "eve"], Some("eve")),
            ("mei", &[], None),
        ] {
            let mut g = Greet::default();
            g.list_is(list(&all, Some(goes)));
            assert!(g.list_is(list(left, Some("eve"))), "{goes}");
            assert_eq!((chosen(&g), g.has_field(), g.can_go_back()), (is, is.is_some(), false), "{goes}, {left:?}");
            // And stays, with the person back in the list. Nobody left: as at the start again.
            assert_eq!(g.list_is(list(&all, Some("tom"))), is.is_none_or(|is| !all.contains(&is)));
            assert_eq!(chosen(&g), is.filter(|is| all.contains(is)).or(Some("tom")), "{goes}, {left:?}");
            assert!(g.has_field());
        }
    }

    #[test]
    fn the_arrows_go_through_the_list_and_stop_at_its_ends() {
        let mut g = Greet::default();
        assert!(!g.choose(Way::After) && !g.choose(Way::Before));
        g.list_is(list(&["ann", "mei", "tom"], None));
        for (way, is_other, is) in [
            (Way::Before, false, "ann"),
            (Way::After, true, "mei"),
            (Way::After, true, "tom"),
            (Way::After, false, "tom"),
            (Way::Before, true, "mei"),
        ] {
            assert_eq!((g.choose(way), chosen(&g)), (is_other, Some(is)));
        }
    }

    #[test]
    fn the_name_has_a_mark_where_there_is_somebody_else() {
        let mut g = Greet::default();
        assert_eq!(g.shows(), None);
        g.list_is(list(&["ann"], None));
        assert_eq!(g.shows().as_deref(), Some("  ann  "));
        g.list_is(list(&["ann", "mei", "tom"], None));
        for shows in ["  ann >", "< mei >", "< tom  "] {
            assert_eq!(g.shows().as_deref(), Some(shows));
            g.choose(Way::After);
        }
        // Nobody is chosen: an arrow either way chooses.
        g.tells(Some("eve".into()));
        assert_eq!(g.shows().as_deref(), Some("<  >"));
    }

    #[test]
    fn back_is_to_whom_the_screen_began_with() {
        let mut g = Greet::default();
        assert!(!g.can_go_back());
        g.list_is(list(&["ann", "mei", "tom"], Some("mei")));
        assert!(!g.can_go_back(), "they are chosen");
        g.choose(Way::After);
        assert!(g.can_go_back() && g.choose(Way::Back));
        assert_eq!(chosen(&g), Some("mei"));
        // They go while another is chosen, and are there again.
        g.choose(Way::After);
        g.list_is(list(&["ann", "tom"], Some("tom")));
        assert!(!g.can_go_back() && chosen(&g) == Some("tom"));
        g.list_is(list(&["ann", "mei", "tom"], Some("tom")));
        assert!(g.can_go_back() && g.choose(Way::Back));
        assert_eq!(chosen(&g), Some("mei"));
        // Whoever takes their place is the one that it begins with from then on.
        g.list_is(list(&["ann", "tom"], None));
        assert!(!g.can_go_back() && chosen(&g) == Some("tom"));
        assert!(g.choose(Way::Before) && g.can_go_back() && g.choose(Way::Back));
        assert_eq!(chosen(&g), Some("tom"));
        // One who was chosen since goes: another is, and the way back is as it was.
        g.list_is(list(&["ann", "mei", "tom"], None));
        assert!(g.choose(Way::Before) && g.choose(Way::Before));
        g.list_is(list(&["mei", "tom"], None));
        assert_eq!((chosen(&g), g.can_go_back()), (Some("mei"), true));
    }

    #[test]
    fn whether_the_chosen_person_is_signed_in() {
        let mut g = Greet::default();
        assert!(!g.is_in());
        let mut l = list(&["ann", "mei"], Some("mei"));
        l.accounts[0].state = "active".into();
        g.list_is(l);
        assert!(!g.is_in());
        assert!(g.choose(Way::Before) && g.is_in());
    }

    #[test]
    fn any_state_but_active_is_one_with_a_password() {
        // `open`: their folder is open, and there is no desktop to bring forward (T2507). The rest no service says.
        for state in ["inactive", "open", "moon", "Active", "active ", ""] {
            let mut l = list(&["ann"], None);
            l.accounts[0].state = state.into();
            let mut g = Greet::default();
            g.list_is(l);
            assert_eq!((g.is_in(), g.has_field(), g.is_closing()), (false, true, false), "{state:?}");
        }
    }

    #[test]
    fn nobody_stands_in_for_who_was_picked_before() {
        let (all, others) = (|| list(&["ann", "mei", "tom"], Some("tom")), || list(&["ann", "tom"], Some("tom")));
        let mei = || Some("mei".to_string());
        let is_mei = |g: &Greet| assert_eq!((chosen(g), g.has_field(), g.can_go_back(), &g.told), (Some("mei"), true, false, &None));
        // Before the first list, that has them or not, or has nobody at all.
        for before in [vec![], vec![others()], vec![list(&[], None)], vec![list(&[], None), others(), others()]] {
            let mut g = Greet::default();
            assert!(!g.tells(mei()));
            for l in before {
                assert!(!g.list_is(l));
                assert_eq!((chosen(&g), g.has_field()), (None, false));
            }
            assert!(g.list_is(all()));
            is_mei(&g);
        }
        // With somebody chosen.
        let mut g = Greet::default();
        g.list_is(others());
        assert!(g.tells(mei()));
        assert_eq!((chosen(&g), g.has_field(), g.can_go_back()), (None, false, false));
        assert!(!g.list_is(others()) && chosen(&g).is_none());
        assert!(g.list_is(all()));
        is_mei(&g);
        assert!(!g.tells(mei()) && g.tells(Some("ann".into())));
        assert_eq!((chosen(&g), g.can_go_back()), (Some("ann"), false));
        // Over, and somebody is chosen as at the start; or the person chooses. A list that has them later
        // changes nothing.
        for (by_the_person, is) in [(false, "tom"), (true, "ann")] {
            let mut g = Greet::default();
            g.list_is(others());
            g.tells(mei());
            assert!(if by_the_person { g.choose(Way::After) } else { g.tells(None) } && g.has_field());
            assert!(!g.list_is(all()) && !g.tells(None));
            assert_eq!(chosen(&g), Some(is));
        }
        // Over before there was a list: as if nobody had been picked.
        let mut g = Greet::default();
        g.tells(mei());
        g.tells(None);
        assert!(g.list_is(all()));
        assert_eq!(chosen(&g), Some("tom"));
    }

    #[test]
    fn an_account_of_an_earlier_version_is_said_by_its_row_or_by_the_refusal() {
        let row = |more: &str| format!("{{\"accounts\":[{{\"user\":\"tom\",\"state\":\"inactive\"{more}}},{{\"user\":\"ann\",\"state\":\"inactive\"}}],\"last\":\"tom\"}}");
        let greet = |more: &str| {
            let mut g = Greet::default();
            g.list_is(serde_json::from_str(&row(more)).unwrap());
            g.pick("tom");
            g
        };
        // Unknown or missing: as today's.
        for more in ["", ",\"why\":\"moon\"", ",\"why\":null", ",\"other\":\"old_layout\""] {
            assert!(!greet(more).is_old(), "{more}");
        }
        let mut g = greet(",\"why\":\"old_layout\"");
        assert!(g.is_old() && g.has_field(), "theirs alone: the others sign in as ever");
        assert_eq!(json!(*g.people)[0]["cannot"], "old_layout", "and the program is told");
        assert!(json!(*g.people)[1].get("cannot").is_none());
        assert!(g.pick("ann") && !g.is_old());

        // The refusal of a try says the same of whoever was tried.
        let mut g = greet("");
        g.refused_as_old();
        assert!(g.is_old() && json!(*g.people)[0]["cannot"] == "old_layout" && g.pick("ann") && !g.is_old());
    }

    #[test]
    fn there_is_a_field_only_where_somebody_can_sign_in() {
        let mut g = Greet::default();
        assert!(!g.list_is(list(&[], None)) && !g.has_field());
        let mut some = list(&["ann", "tom"], None);
        some.accounts[0].state = "closing".into();
        g.list_is(some);
        assert_eq!((chosen(&g), g.has_field()), (Some("ann"), true));
        let mut none = list(&["ann", "tom"], None);
        none.accounts.iter_mut().for_each(|p| p.state = "closing".into());
        assert!(!g.list_is(none) && !g.has_field());
    }

    #[test]
    fn only_a_name_that_an_account_can_have_is_taken() {
        let (longest, longer) = ("a".repeat(31), "a".repeat(32));
        for (name, is) in [("tom", true), ("_t-0", true), (longest.as_str(), true), (longer.as_str(), false), ("", false), ("0a", false), ("-a", false), ("Tom", false), ("a\"", false), ("a b", false), ("é", false)] {
            assert_eq!(is_name(name), is, "{name:?}");
        }
        let mut g = Greet::default();
        g.list_is(list(&["a\",\"x\":\"", "tom"], Some("a\",\"x\":\"")));
        assert_eq!((g.people.len(), chosen(&g)), (1, Some("tom")));
    }

    #[test]
    fn the_words_of_the_contract() {
        let read = |line: &str| serde_json::from_str::<Said>(line);
        // As os/accounts/src/greet.rs writes them.
        for (step, is) in [("checking", Step::Checking), ("starting", Step::Starting), ("showing", Step::Showing)] {
            assert_eq!(read(&format!("{{\"step\":\"{step}\"}}\n")).unwrap(), Said::Step { step: is });
        }
        for (line, is) in [
            ("{\"answer\":\"ready\"}\n", Answer::Ready),
            ("{\"answer\":\"done\"}\n", Answer::Done),
            ("{\"answer\":\"wrong\",\"seconds\":0}\n", Answer::Wrong { seconds: 0, password_set: None }),
            ("{\"answer\":\"early\",\"seconds\":30}\n", Answer::Early { seconds: 30 }),
            ("{\"answer\":\"busy\"}\n", Answer::Busy),
            ("{\"answer\":\"unavailable\",\"reason\":\"space\"}\n", Answer::Unavailable { reason: "space".into() }),
            ("{\"answer\":\"failed\",\"at\":\"frame\"}\n", Answer::Failed { at: "frame".into() }),
        ] {
            assert_eq!(read(line).unwrap(), Said::Answer(is));
        }
        // The lock's own word for a right password is none here.
        for other in ["", "{}", "{\"answer\":\"right\"}", "{\"step\":\"done\"}", "{\"answer\":\"failed\"}", "{\"accounts\":[]}"] {
            assert!(read(other).is_err(), "{other}");
        }
        let list: List = serde_json::from_str("{\"accounts\":[{\"user\":\"tom\",\"name\":\"Tom B\",\"state\":\"active\",\"unsaved\":true}],\"last\":null}\n").unwrap();
        assert_eq!(list.last, None);
        assert_eq!(list.accounts, [Account { user: "tom".into(), name: Some("Tom B".into()), state: "active".into(), unsaved: true, cannot: None }]);
    }

    /// As the service writes it (its record.rs has the names' limits), also at the lock.
    #[test]
    fn the_longest_answer_there_can_be_is_read() {
        for letter in ["\u{10ffff}", "\\", "\""] {
            let by = json!({"name": "a".repeat(31), "display_name": letter.repeat(256)});
            let line = json!({"answer": "wrong", "seconds": u64::MAX, "password_set": {"what": "password_by_administrator", "time": u64::MAX, "by": by}}).to_string();
            assert!(line.len() <= SIGN_IN.longest && line.len() <= check::LONGEST, "{letter}: {}", line.len());
            let said = serde_json::from_str(&line).unwrap();
            assert!(matches!(said, Said::Answer(Answer::Wrong { seconds: u64::MAX, password_set: Some(_) })), "{letter}: {said:?}");
        }
    }

    #[test]
    fn the_program_is_told_who_and_a_reason_only_beside_a_sign() {
        let mut g = Greet::default();
        g.list_is(list(&["ann", "tom"], None));
        (g.step, g.why) = (Some(Step::Starting), Some("space".into()));
        let one = |user| json!({"user": user, "name": null, "state": "inactive", "unsaved": false});
        // (No sign-in runs, so the step is over.)
        for (has_sign, why) in [(true, Some("space")), (false, None)] {
            let mut line = json!({"n": 1});
            g.who(has_sign).add_to(&mut line);
            assert_eq!(line, json!({"n": 1, "people": [one("ann"), one("tom")], "chosen": "ann", "step": null, "why": why}));
        }
    }

    #[test]
    fn only_one_of_the_list_is_picked() {
        let mut g = Greet::default();
        g.list_is(list(&["ann", "tom"], None));
        assert!(!g.pick("ann") && !g.pick("mei") && !g.pick(""));
        assert_eq!(chosen(&g), Some("ann"));
        assert!(g.pick("tom"));
        // Nobody is chosen, and then somebody is.
        g.tells(Some("mei".into()));
        assert!(chosen(&g).is_none() && g.pick("ann") && g.has_field());
    }
}
