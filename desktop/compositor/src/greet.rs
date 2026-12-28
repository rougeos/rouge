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
//!   typed. A choice empties the field.
//! - **Nobody is put in another's place.** Where the chosen person leaves the list,
//!   what was typed goes, and nobody is chosen until the next arrow. So no key that
//!   was meant for one comes into the field of another.
//! - **There is a field** once somebody could sign in (`Greet::has_field`), and then
//!   also while the service is gone, with its sign, as at any lock.
//! - **A sign-in** has a connection of its own, made at Return: the service gives a
//!   request 10 s, and answers one on each. It says the steps before its answer,
//!   each once and in their order, and each has its limit. So every try has an end.
//! - **One that is given up** (Escape, a sleep, the limit) ends its connection. The
//!   service takes back what it did, but not once it has begun to bring the session
//!   to the front: then it goes on to its end. Another session in front is no reason
//!   to give up, as that is what a sign-in is for (lock.rs, `lock_on`).
//!
//! The log has the steps and the answers, and nobody's name.

use std::{fmt::Display, path::PathBuf, time::Duration};

use smithay::input::keyboard::{Keysym, ModifiersState, keysyms};

use crate::{
    accounts_line::{AccountsLine, Holder, TURN},
    check,
    lock::Sign,
    state::Comp,
};

/// Where the service listens. The folder is root's, so nobody else can answer
/// there.
pub const SOCKET: &str = "/run/rouge/greet";
/// The longest list there can be: the service has an ID for 1023 accounts (its
/// subid.rs, SLOTS), and one is at most 1200 bytes here: 1024 of the full name (256
/// characters, record.rs), 31 of the other, and the words around them.
const LONGEST: usize = 1024 * 1200;
const LIST: Holder = Holder { line: |state| &mut state.check.greet.list, longest: LONGEST, said: Comp::greet_listed, lost: Comp::greet_list_lost };
const SIGN_IN: Holder = Holder { line: |state| &mut state.check.greet.sign_in, longest: 256, said: Comp::greet_said, lost: Comp::greet_lost };

/// What the service says of a sign-in, one line each.
#[derive(Debug, PartialEq, serde::Deserialize)]
#[serde(untagged)]
enum Said {
    Step { step: Step },
    Answer(Answer),
}

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
enum Step {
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
    Wrong { seconds: u64 },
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

#[derive(serde::Deserialize)]
struct Account {
    user: String,
    state: String,
}

#[derive(Default)]
pub struct Greet {
    list: AccountsLine,
    sign_in: AccountsLine,
    /// Everyone who has an account, as the service said it last.
    people: Vec<Account>,
    chosen: Option<String>,
    /// The chosen person has left the list, and nobody has been chosen since.
    is_left: bool,
    /// What the service said last of the sign-in that runs.
    step: Option<Step>,
    /// The last answer was that the chosen person is just being signed out.
    waits_for_closing: bool,
}

impl Greet {
    /// Whether there is a field for a password: somebody is chosen, and there is
    /// one at least who is not just being signed out. (While a sign-in runs the
    /// service may close what the one before it had opened.)
    pub fn has_field(&self) -> bool {
        self.sign_in.runs() || self.chosen.is_some() && self.people.iter().any(|p| p.state != "closing")
    }

    /// Whether the chosen person is just being signed out.
    fn is_closing(&self) -> bool {
        self.people.iter().any(|p| Some(&p.user) == self.chosen.as_ref() && p.state == "closing")
    }

    /// Whether a sign-in runs.
    pub fn runs(&self) -> bool {
        self.sign_in.runs()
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
        self.people = list.accounts;
        self.people.retain(|p| is_name(&p.user));
        let has = |name: &String| self.people.iter().any(|p| p.user == *name);
        if self.chosen.as_ref().is_some_and(has) {
            return false;
        }
        self.is_left |= self.chosen.is_some();
        let was = self.chosen.take();
        if !self.is_left {
            self.chosen = list.last.filter(has).or_else(|| self.people.first().map(|p| p.user.clone()));
        }
        was != self.chosen
    }

    /// The person before or after the chosen one, who is chosen now. False: there
    /// is none that way.
    fn choose(&mut self, way: Way) -> bool {
        let at = self.people.iter().position(|p| Some(&p.user) == self.chosen.as_ref());
        let next = match (way, at) {
            (Way::Before, Some(at)) => at.checked_sub(1),
            (Way::After, Some(at)) => Some(at + 1),
            (Way::Before, None) => self.people.len().checked_sub(1),
            (Way::After, None) => Some(0),
        };
        let Some(next) = next.and_then(|n| self.people.get(n)) else { return false };
        (self.chosen, self.is_left) = (Some(next.user.clone()), false);
        true
    }
}

/// Which way the next person is, in the list's order.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Way {
    Before,
    After,
}

/// Whether the service could have an account of this name (os/accounts/src/util.rs,
/// `valid_name`). It goes into the request as it is.
fn is_name(name: &str) -> bool {
    let is_part = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-');
    name.len() <= 31 && name.starts_with(|c: char| c.is_ascii_lowercase() || c == '_') && name.bytes().all(is_part)
}

impl Comp {
    /// Connects to the service at `socket`, at the start.
    pub fn greet_start(&mut self, socket: PathBuf) {
        match self.accounts_start(LIST, socket.clone()).and_then(|()| self.accounts_start(SIGN_IN, socket)) {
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
        } else if greet.waits_for_closing && !greet.is_closing() {
            // The sign to wait was for that.
            greet.waits_for_closing = false;
            self.lock.said = self.lock.said.filter(|s| *s != Sign::Wait);
        }
        self.lock_field();
        Ok(())
    }

    fn greet_list_lost(&mut self, why: &dyn Display) {
        if self.accounts_lost(LIST) {
            tracing::warn!("nobody can sign in now: {why}");
        }
        self.lock_field();
    }

    /// What a key says to choose, if it does: an arrow, while nothing is typed and
    /// no sign-in runs.
    pub fn greet_key(&self, syms: &[Keysym], held: &ModifiersState) -> Option<Way> {
        let way = match syms {
            [one] if one.raw() == keysyms::KEY_Left => Way::Before,
            [one] if one.raw() == keysyms::KEY_Right => Way::After,
            _ => return None,
        };
        let is_free = !(held.ctrl || held.alt || held.logo) && !self.check.greet.runs() && self.password.dots() == 0;
        is_free.then_some(way)
    }

    /// The person that way is chosen.
    pub fn greet_choose(&mut self, way: Way) {
        if self.check.greet.choose(way) {
            self.greet_other();
        }
        self.lock_field();
    }

    /// Another person is chosen, or nobody: nothing that was typed, said or to be
    /// waited for is theirs.
    fn greet_other(&mut self) {
        self.password.wipe();
        self.lock.said = None;
        self.lock.until = None;
    }

    /// Return was pressed: the chosen person signs in with what was typed. False: it
    /// cannot be asked.
    pub fn greet_ask(&mut self) -> bool {
        let Some(user) = &self.check.greet.chosen else {
            self.password.wipe();
            return false;
        };
        let asks = format!("{{\"op\":\"signin\",\"user\":\"{user}\"");
        (self.check.greet.step, self.check.greet.waits_for_closing) = (None, false);
        self.accounts_ask(SIGN_IN, asks, self.check.limit(check::LIMIT), |state| {
            state.greet_ends("there was no answer in time");
            state.lock_says(Sign::Cannot);
        })
    }

    /// One line on a sign-in's connection. Err: it is none of these, or not its turn
    /// for it.
    fn greet_said(&mut self, line: &[u8]) -> Result<(), &'static str> {
        let said: Said = serde_json::from_slice(line).map_err(|_| "the service said something else")?;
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
        let (took, is_in_time) = self.accounts_answered(SIGN_IN)?;
        tracing::info!("the sign-in: {answer:?} after {:.1} s", took.as_secs_f64());
        // It answers one request on each.
        self.check.greet.sign_in.leave();
        self.check.greet.waits_for_closing = matches!(&answer, Answer::Unavailable { reason } if reason == "closing");
        self.lock.until = match answer {
            Answer::Wrong { seconds } | Answer::Early { seconds } => check::until(seconds),
            _ => None,
        };
        self.lock.said = match answer {
            _ if !is_in_time => Some(Sign::Cannot),
            Answer::Done | Answer::Ready => None,
            Answer::Wrong { .. } => Some(Sign::Wrong),
            Answer::Early { .. } | Answer::Busy => Some(Sign::Wait),
            // They are being signed out: a try after that is taken.
            Answer::Unavailable { reason } if reason == "closing" => Some(Sign::Wait),
            Answer::Unavailable { .. } | Answer::Failed { .. } => Some(Sign::Cannot),
        };
        self.lock_field();
        Ok(())
    }

    /// The sign-in that runs is given up, if one does: its connection ends, made or
    /// not, and the service takes back what it did, if the session is not on its way to
    /// the front yet. Nothing is left of the password, sent or not.
    pub fn greet_ends(&mut self, why: &str) {
        if self.accounts_over(SIGN_IN) {
            tracing::info!("the sign-in is given up: {why}");
            self.check.greet.sign_in.leave();
        }
    }

    /// There is no connection for it, or none any more. The next Return makes one.
    fn greet_lost(&mut self, why: &dyn Display) {
        self.check.greet.sign_in.leave();
        if self.accounts_over(SIGN_IN) {
            tracing::warn!("the sign-in has no answer: {why}");
            self.lock_says(Sign::Cannot);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list(users: &[&str], last: Option<&str>) -> List {
        let accounts = users.iter().map(|u| Account { user: u.to_string(), state: "inactive".into() }).collect();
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
    fn nobody_is_put_in_the_place_of_one_who_goes() {
        let mut g = Greet::default();
        g.list_is(list(&["ann", "mei", "tom"], Some("mei")));
        assert!(g.list_is(list(&["ann", "tom"], Some("tom"))));
        assert_eq!((chosen(&g), g.has_field()), (None, false));
        // Also not at the lists after that, with the person back in one.
        for users in [&["ann", "tom"][..], &[], &["ann", "mei", "tom"]] {
            assert!(!g.list_is(list(users, Some("tom"))));
            assert_eq!((chosen(&g), g.has_field()), (None, false));
        }
        assert!(g.choose(Way::After) && g.has_field());
        assert_eq!(chosen(&g), Some("ann"));
        // Once somebody is chosen it is as before.
        assert!(g.list_is(list(&["tom"], None)));
        assert!(g.choose(Way::Before));
        assert_eq!(chosen(&g), Some("tom"));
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
            ("{\"answer\":\"wrong\",\"seconds\":0}\n", Answer::Wrong { seconds: 0 }),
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
        let list: List = serde_json::from_str("{\"accounts\":[{\"user\":\"tom\",\"name\":\"Tom\",\"state\":\"active\",\"unsaved\":false}],\"last\":null}\n").unwrap();
        assert_eq!((list.accounts[0].user.as_str(), list.accounts[0].state.as_str(), list.last), ("tom", "active", None));
    }
}
