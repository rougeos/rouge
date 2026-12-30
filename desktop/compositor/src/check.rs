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
//! - **The sign-in screen** has nothing of this: what the lock asks here goes on to
//!   greet.rs there.
//! - **The service's words of a change between two people** come on this connection too,
//!   at any moment, and are between.rs's. So do those of a question for an administrator
//!   (administrator.rs), whose answers have its number: no such answer opens the lock.
//!
//! The log has what was answered, and never what was asked, nor anybody's name.

use std::{
    fmt::{self, Display},
    path::PathBuf,
    time::Duration,
};

use crate::{
    accounts_line::{AccountsLine, Holder},
    administrator,
    between::{Step, Word},
    greet::Greet,
    lock::{Event, Sign, since_boot},
    password::For,
    state::Comp,
};

/// Where the service listens. The folder is root's, so nobody else can answer
/// there.
pub const SOCKET: &str = "/run/rouge/accounts-check";
/// How long an answer is waited for. The service cannot end a check that has
/// begun, so this is the only limit: its 10 s for a turn, the longest check seen
/// (30 s), and 5 s to spare. A sign-in has it until its first step, which comes after
/// 5 s for the try before it, and then a limit for each (greet.rs, `Step::limit`).
pub const LIMIT: Duration = Duration::from_secs(45);
/// The longest line of the service's, without its end: a question's, with all its names.
pub const LONGEST: usize = 8 * 1024 - 1;
pub const HOLDER: Holder = Holder { line: |state| &mut state.check.line, longest: LONGEST, end: b'\n', opened: |_| {}, said: Comp::check_said, lost: Comp::check_lost };

pub const ELSE: &str = "the service said something else";

/// What the service says, one line each.
#[derive(Debug, PartialEq, serde::Deserialize)]
#[serde(untagged)]
pub enum Said {
    Word(Word),
    Question(administrator::Word),
    Step(Step),
    Answer(Answered),
}

/// An answer, and the number of the question that the password was for: none for the lock's check
/// and for a change.
#[derive(Debug, PartialEq, serde::Deserialize)]
pub struct Answered {
    #[serde(default)]
    pub question: Option<u64>,
    #[serde(flatten)]
    pub answer: Answer,
}

#[derive(Debug, PartialEq, serde::Deserialize)]
#[serde(tag = "answer", rename_all = "lowercase")]
pub enum Answer {
    /// It answers this connection. `people`: the version of between.rs's words that it
    /// knows, 0 for none; and `others`: it can bring another person forward.
    Ready {
        #[serde(default)]
        people: u32,
        #[serde(default)]
        others: bool,
    },
    Right,
    /// `seconds`: until the next try.
    Wrong {
        seconds: u64,
        #[serde(default, deserialize_with = "readable")]
        password_set: Option<PasswordSet>,
    },
    /// Nothing was checked: there are so many seconds left.
    Early { seconds: u64 },
    /// It is checking others, or still the one that was given up.
    Busy,
    Unavailable { reason: String },
    /// Of a change to another person, by its number: they are there, or this one is
    /// again (between.rs).
    Done { change: u64 },
    Back { change: u64, reason: String },
}

/// How the password that counts now was set, said beside a wrong one to somebody who may still type the
/// one before (specs/34-session.md, section 2.1). It goes on to the program that draws the screen, as it
/// is, and nowhere else.
#[derive(Clone, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct PasswordSet {
    /// The service's word for the way; there may be others than are known here.
    what: String,
    /// In seconds since 1970, by the clock of that moment.
    time: u64,
    /// The administrator who did it, as they were called then.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    by: Option<By>,
}

#[derive(Clone, PartialEq, serde::Deserialize, serde::Serialize)]
struct By {
    name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    display_name: Option<String>,
}

/// For the log, which has every answer: with nobody's name.
impl fmt::Debug for PasswordSet {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("(how it was set)")
    }
}

/// None for one that cannot be read: the password was wrong all the same.
pub fn readable<'de, D: serde::Deserializer<'de>>(from: D) -> Result<Option<PasswordSet>, D::Error> {
    let said: serde_json::Value = serde::Deserialize::deserialize(from)?;
    Ok(serde_json::from_value(said).ok())
}

#[derive(Default)]
pub struct Checks {
    line: AccountsLine,
    /// What the last answer said beside a wrong password, here or at the sign-in screen: told while the
    /// sign of that stands (lock_program.rs).
    pub password_set: Option<PasswordSet>,
    /// The sign-in screen's.
    pub greet: Greet,
    /// For the check: in the place of every limit (main.rs).
    pub test_limit: Option<Duration>,
}

impl Checks {
    /// The lock's connection (reader_kept.rs says a word on it too).
    pub fn line(&self) -> &AccountsLine {
        &self.line
    }

    /// Whether a password can be checked now.
    pub fn is_ready(&self) -> bool {
        self.line.is_ready()
    }

    /// Whether a check runs, or a sign-in. (Not a password for a question.)
    pub fn runs(&self) -> bool {
        self.line.runs() == Some(For::Lock) || self.greet.runs()
    }

    /// Whether any request with a password runs, a question's too.
    pub fn is_busy(&self) -> bool {
        self.line.runs().is_some() || self.greet.runs()
    }

    pub fn limit(&self, of: Duration) -> Duration {
        self.test_limit.unwrap_or(of)
    }

    /// Whether the last connection was lost, with no other yet.
    pub fn is_lost(&self) -> bool {
        self.line.is_lost() || self.greet.is_lost()
    }
}

/// When the next try can be, `seconds` from now: in whole seconds, and never too
/// early.
pub fn until(seconds: u64) -> Option<u64> {
    (seconds > 0).then(|| since_boot().as_secs().saturating_add(seconds).saturating_add(1))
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
        // (The screen reader's word, asked before whatever else waits: reader_kept.rs.)
        if self.reader_kept_answers(line) {
            return Ok(());
        }
        let answer = match serde_json::from_slice(line).map_err(|_| ELSE)? {
            Said::Word(word) => return self.between_word(word),
            Said::Question(word) => return self.asking_word(word),
            Said::Step(step) => return self.between_step(step),
            Said::Answer(Answered { question: None, answer }) => answer,
            Said::Answer(Answered { question: Some(question), answer }) => return self.asking_answered(question, answer),
        };
        if let Answer::Ready { people, others } = answer {
            self.check.line.answers()?;
            tracing::info!("the password can be checked");
            self.between_ready(people, others)?;
            self.accounts_send(HOLDER);
            self.feed_can_lock();
            self.lock_field();
            return Ok(());
        }
        // One thing is asked at a time, a check or a change.
        if self.between.changes() || matches!(answer, Answer::Done { .. } | Answer::Back { .. }) {
            return self.between_answered(answer);
        }
        let (took, is_in_time) = self.accounts_answered(HOLDER, None)?;
        tracing::info!("the password check: {answer:?} after {:.1} s", took.as_secs_f64());
        self.lock.until = match answer {
            Answer::Wrong { seconds, .. } | Answer::Early { seconds } => until(seconds),
            _ => None,
        };
        self.check.password_set = match &answer {
            Answer::Wrong { password_set, .. } => password_set.clone(),
            _ => None,
        };
        let sign = match answer {
            _ if !is_in_time => Sign::Cannot,
            Answer::Right => {
                self.lock_on(Event::Right, "the right password");
                return Ok(());
            }
            Answer::Wrong { .. } => Sign::Wrong,
            Answer::Early { .. } | Answer::Busy => Sign::Wait,
            Answer::Ready { .. } | Answer::Unavailable { .. } | Answer::Done { .. } | Answer::Back { .. } => Sign::Cannot,
        };
        self.lock_says(sign);
        Ok(())
    }

    /// Return was pressed: what was typed is checked. It is sent now, or as soon
    /// as there is a connection.
    pub fn check_ask(&mut self) {
        // At the sign-in screen, for somebody who is signed in: their own locked screen asks.
        if let Some(user) = self.greet_signed_in() {
            return self.between_asks(Some(&user));
        }
        self.check.greet.why = None;
        let late = |state: &mut Comp| {
            state.check_ends("there was no answer in time");
            state.lock_says(Sign::Cannot);
        };
        let is_asked = if self.lock.is_greeter { self.greet_ask() } else { self.accounts_ask(HOLDER, For::Lock, "{\"op\":\"check\"".into(), self.check.limit(LIMIT), late) };
        if !is_asked {
            self.lock_says(Sign::Cannot);
        }
    }

    /// The check that runs is given up, if one does, and what it would say with
    /// it: its connection ends, and the next is opened. Nothing is left of the
    /// password, sent or not.
    pub fn check_ends(&mut self, why: &str) {
        if self.lock.is_greeter {
            return self.greet_ends(why);
        }
        if self.accounts_over(HOLDER).is_some() {
            self.check_closes(why);
        }
    }

    /// The connection ends, and with it whatever it would still say. The next is opened.
    pub fn check_closes(&mut self, why: &str) {
        tracing::info!("the password check is given up: {why}");
        self.check.line.close();
        self.between_line_ends();
        self.accounts_open(HOLDER);
        self.feed_can_lock();
    }

    /// There is no connection, or none any more. It is tried again.
    fn check_lost(&mut self, why: &dyn Display) {
        if self.accounts_lost(HOLDER) {
            tracing::warn!("the password cannot be checked now, and the screen is not locked by hand meanwhile: {why}");
        }
        let was_asked = self.accounts_over(HOLDER) == Some(For::Lock);
        self.between_line_ends();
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
        assert_eq!(read("{\"answer\":\"ready\"}\n").unwrap(), Answer::Ready { people: 0, others: false });
        assert_eq!(read("{\"answer\":\"ready\",\"people\":1,\"later\":true}\n").unwrap(), Answer::Ready { people: 1, others: false });
        assert_eq!(read("{\"answer\":\"ready\",\"people\":1,\"others\":true}\n").unwrap(), Answer::Ready { people: 1, others: true });
        assert_eq!(read("{\"answer\":\"done\",\"change\":41}\n").unwrap(), Answer::Done { change: 41 });
        assert_eq!(read("{\"answer\":\"back\",\"change\":41,\"reason\":\"silent\"}\n").unwrap(), Answer::Back { change: 41, reason: "silent".into() });
        assert_eq!(read("{\"answer\":\"right\"}\n").unwrap(), Answer::Right);
        assert_eq!(read("{\"answer\":\"wrong\",\"seconds\":0}\n").unwrap(), Answer::Wrong { seconds: 0, password_set: None });
        assert_eq!(read("{\"answer\":\"early\",\"seconds\":30}\n").unwrap(), Answer::Early { seconds: 30 });
        assert_eq!(read("{\"answer\":\"busy\"}\n").unwrap(), Answer::Busy);
        assert_eq!(read("{\"answer\":\"unavailable\",\"reason\":\"memory\"}\n").unwrap(), Answer::Unavailable { reason: "memory".into() });
        for other in ["", "right", "\"right\"", "{}", "{\"answer\":\"Right\"}", "{\"answer\":\"yes\"}", "{\"answer\":\"wrong\"}", "{\"answer\":true}"] {
            assert!(read(other).is_err(), "{other}");
        }
    }

    /// The base's own example (os/accounts/first-account.jsonl), said on the lock's connection too.
    #[test]
    fn a_wrong_password_says_how_the_one_that_counts_was_set() {
        let example = include_str!("../../../os/accounts/first-account.jsonl").lines().find(|l| l.contains("\"signin-wrong-new-password\"")).unwrap();
        let answer = serde_json::from_str::<serde_json::Value>(example).unwrap()["answer"].take();
        let said: Said = serde_json::from_str(&answer.to_string()).unwrap();
        let Said::Answer(Answered { question: None, answer: read @ Answer::Wrong { seconds: 0, password_set: Some(set) } }) = &said else { panic!("{said:?}") };
        assert_eq!(serde_json::to_value(set).unwrap(), answer["password_set"], "it goes on as it came");
        let log = format!("{read:?}");
        assert!(!log.contains("Eve") && !log.contains("eve") && log.contains("Wrong"), "{log}");
    }

    #[test]
    fn a_wrong_password_is_one_whatever_is_said_beside_it() {
        let read = |set: &str| match serde_json::from_str(&format!(r#"{{"answer":"wrong","seconds":7,"password_set":{set}}}"#)) {
            Ok(Said::Answer(Answered { question: None, answer: Answer::Wrong { seconds: 7, password_set } })) => password_set,
            other => panic!("{set}: {other:?}"),
        };
        for set in [r#"{"what":"password_by_repair","time":0}"#, r#"{"what":"by_the_moon","time":18446744073709551615,"more":[1]}"#, r#"{"what":"password_by_administrator","time":5,"by":{"name":"eve"}}"#] {
            assert!(read(set).is_some(), "{set}");
        }
        for set in ["null", "7", "\"eve\"", "[]", "{}", r#"{"what":"password_by_repair"}"#, r#"{"what":"password_by_repair","time":-1}"#, r#"{"what":7,"time":5}"#, r#"{"what":"password_by_administrator","time":5,"by":"eve"}"#] {
            assert_eq!(read(set), None, "{set}");
        }
    }

    #[test]
    fn an_answer_to_a_question_is_no_check() {
        let question = |line: &str| match serde_json::from_str(line) {
            Ok(Said::Answer(Answered { question, answer: Answer::Right })) => Some(question),
            Ok(other) => panic!("{line}: {other:?}"),
            Err(_) => None,
        };
        assert_eq!(question(r#"{"answer":"right"}"#), Some(None));
        assert_eq!(question(r#"{"answer":"right","question":18446744073709551615}"#), Some(Some(u64::MAX)));
        // Nor is one whose number cannot be read.
        for other in [r#"{"answer":"right","question":"7"}"#, r#"{"answer":"right","question":-7}"#, r#"{"question":7.5,"answer":"right"}"#, r#"{"answer":"right","question":{}}"#] {
            assert_eq!(question(other), None, "{other}");
        }
    }
}
