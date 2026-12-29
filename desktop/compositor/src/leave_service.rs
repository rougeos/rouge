//! Restart and Shut Down on the sign-in screen (T2455): the leave service does them, and is asked from here, as
//! there is no desktop. Its words are in os/services/leave/README.md, and each once in its examples.jsonl.
//!
//! - **One connection for one order,** made after the person's yes (leave.rs) and read in the event loop
//!   (accounts_line.rs). `Prepare` is asked first. Once that is `ready`, and the screen is still as it was, the call
//!   itself goes out on the same connection.
//! - **Not beside a sign-in.** Whoever signs in has no session before the service's last step, so the leave service
//!   does not see them, and would cut them off. No order is begun while a password is out, and one that is only
//!   prepared is taken back as one goes out (`leave_follow`).
//! - **Once the call is out nobody can take it back.** The screen takes no key and no press then, until the service
//!   says that it does not happen, or `NOBODY_KNOWS` is over: `notYet` and a lost connection say neither. It is never
//!   sent a second time. That time runs on in a sleep, and is over by the clock alone, whatever wakes the loop.
//! - **Anybody who is signed in** stops both. The service says their account names. Those that are in the list on this
//!   screen are passed on to the program that draws it, and the others only as how many there are.
//! - **What is not known here** is no surprise: another state means to wait for the next, `UNKNOWN` times at most, and
//!   another error that it does not happen.

use std::{collections::HashSet, fmt::Display, time::Duration};

use serde_json::json;

use crate::{
    accounts_line::{Holder, TURN},
    leave::{Came, Start},
    lock::since_boot,
    state::Comp,
};

pub const SOCKET: &str = "/run/rouge-leave/socket";
/// The longest answer: three lines of the system's, two texts each of 120 characters.
const LONGEST: usize = 8192;
pub const LEAVE: Holder =
    Holder { line: |state| &mut state.leave_line, longest: LONGEST, end: 0, opened: Comp::leave_prepares, said: Comp::leave_answers, lost: Comp::leave_lost };

/// How long `Prepare` may take. (The service has an end of its own long before that.)
const PREPARES: Duration = Duration::from_secs(120);
/// From the call, and again from `begun`: the 5 s for which programs may delay a restart, and the 30 s that a
/// person's have to end.
const NOBODY_KNOWS: Duration = Duration::from_secs(35);
/// How many answers of one connection may be none that is known here.
const UNKNOWN: u32 = 8;
/// How many people it names at most.
const NAMES: usize = 10;

/// How far it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Prepares,
    /// The call is out.
    Sent,
    Begun,
}

impl Step {
    /// By when the next step is there.
    pub fn limit(self) -> Duration {
        if self == Step::Prepares { PREPARES } else { NOBODY_KNOWS }
    }
}

/// Who is signed in, by the sign-in name, and how many others.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SignedIn {
    pub people: Vec<String>,
    pub others: u32,
}

impl SignedIn {
    /// Each name once, and `NAMES` of them: the others are counted.
    fn of(mut people: Vec<String>, more: u64) -> Self {
        let mut seen = HashSet::new();
        people.retain(|user| seen.insert(user.clone()));
        let rest = people.split_off(people.len().min(NAMES));
        SignedIn { people, others: u32::try_from(more.saturating_add(rest.len() as u64)).unwrap_or(u32::MAX) }
    }

    /// Those that `knows` has, and how many others with the rest.
    pub fn told(&self, knows: impl Fn(&String) -> bool) -> (Vec<&String>, u32) {
        let (here, rest): (Vec<_>, Vec<_>) = self.people.iter().partition(|user| knows(user));
        (here, self.others.saturating_add(rest.len() as u32))
    }
}

#[derive(Debug, Default, serde::Deserialize)]
struct Answer {
    #[serde(default)]
    error: Option<String>,
    #[serde(default)]
    parameters: Parameters,
}

#[derive(Debug, Default, serde::Deserialize)]
struct Parameters {
    #[serde(default)]
    state: Option<String>,
    #[serde(default)]
    reason: Option<String>,
    #[serde(default)]
    people: Vec<String>,
    #[serde(default)]
    more: u64,
}

/// What an answer means at that step.
#[derive(Debug, PartialEq, Eq)]
enum Means {
    Calls,
    Begins,
    /// It is none that is known here.
    Waits,
    /// It may still happen, and no more is said.
    NotYet,
    Nothing(Came),
}

impl Answer {
    fn means(&self, at: Step) -> Means {
        let says = &self.parameters;
        match (self.error.as_deref(), says.state.as_deref(), at) {
            // (Somebody it has to be.)
            (Some("com.rougeos.Leave.AdministratorNeeded"), ..) if !says.people.is_empty() || says.more > 0 => Means::Nothing(Came::People),
            (Some("com.rougeos.Leave.Held"), ..) => Means::Nothing(Came::Held),
            (Some("com.rougeos.Leave.Failed"), _, Step::Sent | Step::Begun) if says.reason.as_deref() == Some("notYet") => Means::NotYet,
            (Some(_), ..) => Means::Nothing(Came::Failed),
            (None, Some("ready"), Step::Prepares) => Means::Calls,
            (None, Some("begun"), Step::Sent) => Means::Begins,
            _ => Means::Waits,
        }
    }
}

/// A call, with its end.
fn call(method: &str, parameters: serde_json::Value) -> String {
    format!("{}\0", json!({"method": format!("com.rougeos.Leave.{method}"), "parameters": parameters, "more": true}))
}

impl Comp {
    /// The connection is made.
    fn leave_prepares(&mut self) {
        let Some((what, Step::Prepares)) = self.leave_served() else { return self.leave_line.leave() };
        if let Err(why) = self.leave_line.say(&call("Prepare", json!({"what": what}))) {
            self.leave_lost(&why);
        }
    }

    /// One of its answers. Err: it is none.
    fn leave_answers(&mut self, line: &[u8]) -> Result<(), &'static str> {
        // (It may lie here since before its time was over: then it is over first.)
        self.leave_ends_late();
        let Some((what, at)) = self.leave_served() else { return Err("nothing was asked") };
        let answer: Answer = serde_json::from_slice(line.strip_suffix(&[0]).unwrap_or(line)).map_err(|_| "the service said what is no answer")?;
        let means = answer.means(at);
        let unknown = if means == Means::Waits { self.leave_unknown() } else { 0 };
        // (Of those that are not known, the first alone.)
        if unknown < 2 {
            tracing::info!("the leave service at {at:?}: {means:?}");
        }
        match means {
            // (`leave_follow` looks at the end of each turn, and a password may have gone out in this one.)
            Means::Calls if !self.lock_program_is_free() => self.leave_over(),
            // What it has said by now, or its end, would be taken for the answer to the call.
            Means::Calls if self.leave_line.has_more() => return Err(TURN),
            Means::Calls => {
                let since = since_boot();
                self.leave_line.say(&call(if what == Start::Restart { "Restart" } else { "ShutDown" }, json!({})))?;
                self.leave_goes_on(Step::Sent, since);
                self.password.wipe();
                self.lock_field();
            }
            Means::Begins => self.leave_goes_on(Step::Begun, since_boot()),
            // (With no more time for it: nobody is to be kept waiting by what is said.)
            Means::Waits if unknown > UNKNOWN => return Err("too much of what the service says is not known"),
            Means::Waits => {}
            // (As where the connection is lost: nobody is to sign in yet.)
            Means::NotYet => return Err("it has not happened, and still may"),
            Means::Nothing(why) => {
                let Parameters { people, more, .. } = answer.parameters;
                self.leave_refused(why, (why == Came::People).then(|| SignedIn::of(people, more)));
            }
        }
        Ok(())
    }

    /// There is no connection, or none any more. Before the call is out nothing was begun; after it nobody knows.
    fn leave_lost(&mut self, why: &dyn Display) {
        self.leave_line.leave();
        let Some((_, at)) = self.leave_served() else { return };
        tracing::warn!("the leave service at {at:?}: {why}");
        if at == Step::Prepares {
            self.leave_refused(Came::Failed, None);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn means(line: &str, at: Step) -> Means {
        serde_json::from_str::<Answer>(line).unwrap().means(at)
    }

    /// Every answer that the sign-in screen can get, by the service's own list of them.
    #[test]
    fn each_answer_of_the_service_is_known() {
        const STATE: [(&str, Step, Means); 2] = [("ready", Step::Prepares, Means::Calls), ("begun", Step::Sent, Means::Begins)];
        for (state, at, want) in STATE {
            for step in [Step::Prepares, Step::Sent, Step::Begun] {
                let line = format!(r#"{{"parameters":{{"state":"{state}"}},"continues":true}}"#);
                assert_eq!(means(&line, step) == want, step == at, "{state} at {step:?}");
            }
        }
        for (error, want) in [
            ("com.rougeos.Leave.AdministratorNeeded", Came::Failed),
            ("com.rougeos.Leave.Held", Came::Held),
            ("com.rougeos.Leave.NotAllowed", Came::Failed),
            ("com.rougeos.Leave.BadRequest", Came::Failed),
            ("com.rougeos.Leave.Failed", Came::Failed),
            ("org.varlink.service.MethodNotFound", Came::Failed),
            ("com.rougeos.Leave.OfTomorrow", Came::Failed),
        ] {
            for step in [Step::Prepares, Step::Sent, Step::Begun] {
                assert_eq!(means(&format!(r#"{{"error":"{error}","parameters":{{}}}}"#), step), Means::Nothing(want), "{error} at {step:?}");
            }
        }
        const NOT_YET: &str = r#"{"error":"com.rougeos.Leave.Failed","parameters":{"reason":"notYet"}}"#;
        assert_eq!([Step::Prepares, Step::Sent, Step::Begun].map(|at| means(NOT_YET, at)), [Means::Nothing(Came::Failed), Means::NotYet, Means::NotYet]);
        for (who, want) in [(r#""people":["a"],"more":0"#, Came::People), (r#""people":[],"more":1"#, Came::People), (r#""people":[],"more":0"#, Came::Failed)] {
            let line = format!(r#"{{"error":"com.rougeos.Leave.AdministratorNeeded","parameters":{{{who}}}}}"#);
            assert_eq!(means(&line, Step::Prepares), Means::Nothing(want), "{who}");
        }
        assert_eq!(means(r#"{"parameters":{"state":"asking"},"continues":true}"#, Step::Prepares), Means::Waits);
        assert_eq!(means("{}", Step::Sent), Means::Waits);
    }

    #[test]
    fn everybody_is_named_or_counted_once() {
        let of = |names: &[&str], more| SignedIn::of(names.iter().map(|n| n.to_string()).collect(), more);
        let who = |names: &[&str], others| SignedIn { people: names.iter().map(|n| n.to_string()).collect(), others };
        assert_eq!(of(&["b", "a", "b", "b"], 2), who(&["b", "a"], 2));
        const TWELVE: [&str; 12] = ["a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l"];
        assert_eq!(of(&TWELVE, 1), who(&TWELVE[..NAMES], 3));
        assert_eq!(of(&["a"], u64::MAX), who(&["a"], u32::MAX));
        assert_eq!(of(&["a"], u64::MAX).told(|_| false), (vec![], u32::MAX));
    }

    #[test]
    fn a_call_is_one_message_with_its_end() {
        assert_eq!(call("Prepare", json!({"what": Start::ShutDown})), "{\"method\":\"com.rougeos.Leave.Prepare\",\"more\":true,\"parameters\":{\"what\":\"shutDown\"}}\0");
    }
}
