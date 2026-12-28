//! The question that wants an administrator's password (T2380): a restart while somebody else is signed in,
//! another person's network or device forgotten, one's own app data shown. Here is what the account service and
//! the compositor in front say of one, and what follows from each word.
//!
//! The words go over the connection for password checks (check.rs), beside those of a change between two people
//! (between.rs), and are version 2 of those. test/administrator-lines.jsonl has each of them, and whole
//! conversations. **Nothing can show a question yet:** the service is still told version 1, with which it puts
//! none, and one that comes all the same is declined.
//!
//! - **`ask`** puts a question, by a number that every other word of it has. The next one never comes before the
//!   service has said `ended`, which it does once for each, however it went.
//! - **`asked`** says that it is on a lit screen and has the keys.
//! - **`approve`** sends a password, for the administrator at a place in the question's list. Its answer names the
//!   question, so that none is ever taken for the lock's (`check::Answered`).
//! - **`confirm`** makes the yes, and is said at once after `right`. `decline` says why there is none.
//! - **Once it has gone from here** nothing more is said of it, and what the service still says of it is dropped.
//! - **While a password is out** it is given up by the connection's end, as a check is. A question goes with its
//!   connection, and the next one hears nothing of it.
//! - **Its names are other people's text.** None is in the log.

use crate::{
    accounts_line::TURN,
    check::{Answer, HOLDER},
    state::Comp,
};

/// What the service says of a question at any moment.
#[derive(Debug, PartialEq, Eq, serde::Deserialize)]
#[serde(tag = "say", rename_all = "snake_case")]
pub enum Word {
    Ask(Ask),
    Ended { question: u64, how: String },
}

#[derive(Debug, PartialEq, Eq, serde::Deserialize)]
pub struct Ask {
    question: u64,
    what: What,
    /// Who else is signed in, or who saved the network or paired the device; and how many more there are.
    #[serde(default)]
    people: Vec<Person>,
    #[serde(default)]
    more_people: u32,
    /// The network's or the device's name.
    #[serde(default)]
    thing: Option<String>,
    /// The administrators who can say yes, and how many more there are.
    #[serde(default)]
    by: Vec<Person>,
    #[serde(default)]
    more_by: u32,
    /// Until the first try.
    #[serde(default)]
    seconds: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
enum What {
    Restart,
    ShutDown,
    ForgetNetwork,
    ForgetDevice,
    AppData,
    /// Something that is not known here.
    #[serde(other)]
    Else,
}

#[derive(Debug, PartialEq, Eq, serde::Deserialize)]
struct Person {
    name: String,
    /// The sign-in name.
    user: String,
    /// It is the person in front.
    #[serde(default)]
    own: bool,
}

/// What happens to a question.
// (What shows one says the others, with T2380's next pieces.)
#[allow(dead_code)]
#[derive(Debug)]
enum Event {
    Said(Word),
    /// The answer to a password that was sent for the question of that number.
    Answered(u64, Answer),
    /// It is on a lit screen, and has the keys.
    Shown,
    /// What was typed is sent, for the administrator at that place.
    Return { by: usize },
    /// It goes, without a yes.
    Goes(Why),
}

#[allow(dead_code)]
#[derive(Debug, Clone, Copy)]
enum Why {
    /// The person said no.
    Person,
    /// The screen locks, or the computer goes to sleep.
    Locked,
    /// It cannot be shown, or no longer.
    Cannot,
}

impl Why {
    fn name(self) -> &'static str {
        match self {
            Why::Person => "person",
            Why::Locked => "locked",
            Why::Cannot => "cannot",
        }
    }
}

/// What is to be done about it.
#[derive(Debug, PartialEq)]
enum Does {
    Nothing,
    /// It is a new one, and is to be shown.
    Shows,
    /// This line is said.
    Says(String),
    /// The password is sent, with this start of its line (password.rs, `send`).
    Sends(String),
    /// There is no yes yet: this is shown, and the person may try again.
    Tells(Answer),
    /// The connection ends.
    Ends,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum At {
    /// It is not on a screen yet.
    Sent,
    Shown,
    /// A password is out.
    Checked,
    /// It has gone from here, and the service has not said `ended` yet.
    Over,
}

/// The question that the service has put, until it has ended.
#[derive(Default)]
pub struct Asking {
    question: Option<(Ask, At)>,
}

impl Asking {
    /// Err: the connection is to end, and why.
    fn on(&mut self, event: Event) -> Result<Does, &'static str> {
        let Some((ask, at)) = &mut self.question else {
            return match event {
                Event::Said(Word::Ask(ask)) => {
                    self.question = Some((ask, At::Sent));
                    Ok(Does::Shows)
                }
                Event::Said(Word::Ended { .. }) => Err(TURN),
                // The question ended while its password was out.
                Event::Answered(..) | Event::Shown | Event::Return { .. } | Event::Goes(_) => Ok(Does::Nothing),
            };
        };
        let n = ask.question;
        let (next, does) = match (*at, event) {
            (_, Event::Said(Word::Ended { question, .. })) if question == n => {
                self.question = None;
                return Ok(Does::Nothing);
            }
            (_, Event::Said(_)) => return Err(TURN),
            // Of the one before, whose password was out as it ended.
            (at, Event::Answered(question, _)) if question != n => (at, Does::Nothing),
            (At::Checked, Event::Answered(_, answer)) => match answer {
                Answer::Right => (At::Over, Does::Says(line("confirm", n))),
                Answer::Unavailable { reason } if reason == "over" => (At::Over, Does::Nothing),
                Answer::Wrong { .. } | Answer::Early { .. } | Answer::Busy | Answer::Unavailable { .. } => (At::Shown, Does::Tells(answer)),
                Answer::Ready { .. } | Answer::Done { .. } | Answer::Back { .. } => return Err(TURN),
            },
            (_, Event::Answered(..)) => return Err(TURN),
            (At::Sent, Event::Shown) => (At::Shown, Does::Says(line("asked", n))),
            (At::Shown, Event::Return { by }) => (At::Checked, Does::Sends(format!("{{\"op\":\"approve\",\"question\":{n},\"by\":{by}"))),
            (At::Checked, Event::Goes(_)) => {
                self.question = None;
                return Ok(Does::Ends);
            }
            (At::Sent | At::Shown, Event::Goes(why)) => {
                (At::Over, Does::Says(format!("{{\"op\":\"decline\",\"question\":{n},\"why\":\"{}\"}}\n", why.name())))
            }
            (at, Event::Shown | Event::Return { .. } | Event::Goes(_)) => (at, Does::Nothing),
        };
        *at = next;
        Ok(does)
    }
}

fn line(op: &str, question: u64) -> String {
    format!("{{\"op\":\"{op}\",\"question\":{question}}}\n")
}

impl Comp {
    /// One of the service's two words. Err: the connection is to end, and why.
    pub fn asking_word(&mut self, word: Word) -> Result<(), &'static str> {
        // As between.rs's own: only a service that was told `people` says any.
        if !self.between.is_open() {
            return Err(TURN);
        }
        match &word {
            Word::Ask(ask) => tracing::info!("the account service: ask, question {}: {:?}", ask.question, ask.what),
            Word::Ended { question, how } => tracing::info!("the account service: ended, question {question}: {how:?}"),
        }
        let does = self.asking.on(Event::Said(word))?;
        self.asking_does(does)
    }

    /// The answer to a password that was sent for the question of that number.
    pub fn asking_answered(&mut self, question: u64, answer: Answer) -> Result<(), &'static str> {
        let (took, is_in_time) = self.accounts_answered(HOLDER, Some(question))?;
        tracing::info!("the password for question {question}: {answer:?} after {:.1} s", took.as_secs_f64());
        // (The computer slept meanwhile. A yes from before that is none.)
        if !is_in_time {
            return Err("the answer for a question came too late");
        }
        let does = self.asking.on(Event::Answered(question, answer))?;
        self.asking_does(does)
    }

    fn asking_does(&mut self, does: Does) -> Result<(), &'static str> {
        match does {
            Does::Shows => {
                let does = self.asking.on(Event::Goes(Why::Cannot))?;
                self.asking_does(does)
            }
            Does::Says(line) => (self.between_holder().line)(self).say(&line),
            _ => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::Value;

    use super::*;
    use crate::check::{Answered, Said};

    /// The base system's own (test/administrator-lines.jsonl), and so the same for its half.
    fn examples() -> Vec<Value> {
        include_str!("../test/administrator-lines.jsonl").lines().map(|l| serde_json::from_str(l).unwrap()).collect()
    }

    /// What is said, as the service has it: a line, or the connection's end.
    fn said(does: Result<Does, &'static str>) -> Option<Value> {
        match does.unwrap() {
            Does::Says(line) => Some(serde_json::from_str(&line).unwrap()),
            // (The password's length is password.rs's part.)
            Does::Sends(start) => Some(serde_json::from_str(&format!("{start},\"length\":12}}")).unwrap()),
            Does::Ends => Some("ends the connection".into()),
            Does::Nothing | Does::Shows | Does::Tells(_) => None,
        }
    }

    #[test]
    fn every_line_of_the_service_is_known() {
        let mut heard = Vec::new();
        for example in examples() {
            let Some(line) = example.get("to_compositor") else { continue };
            let name = example["name"].as_str().unwrap();
            match serde_json::from_value(line.clone()).unwrap_or_else(|e| panic!("{name}: {e}")) {
                Said::Question(Word::Ask(ask)) => {
                    assert_eq!(ask.what == What::Else, name == "ask-a-setting-of-the-computer", "{name}");
                    assert_eq!(ask.by.len(), line["by"].as_array().unwrap().len(), "{name}");
                    assert_eq!(ask.by.iter().any(|p| p.own), name.ends_with("an-administrator-is-in-front"), "{name}");
                    assert_eq!((ask.more_people > 0, ask.more_by > 0), (line.get("more_people").is_some(), line.get("more_by").is_some()), "{name}");
                    assert_eq!((ask.seconds, ask.thing.as_deref()), (line["seconds"].as_u64().unwrap_or(0), line["thing"].as_str()), "{name}");
                    assert_eq!(ask.people.first().map(|p| p.user.as_str()), line["people"][0]["user"].as_str(), "{name}");
                    heard.push("ask");
                }
                Said::Question(Word::Ended { question, how }) => {
                    assert_eq!((question, how.as_str()), (8123456789, line["how"].as_str().unwrap()), "{name}");
                    heard.push("ended");
                }
                Said::Answer(Answered { question: Some(8123456789), .. }) => heard.push("answer"),
                Said::Answer(Answered { question: None, answer: Answer::Ready { people: 2, others: true } }) => {}
                other => panic!("{name}: {other:?}"),
            }
        }
        let count = |what| heard.iter().filter(|h| **h == what).count();
        assert_eq!((count("ask"), count("ended"), count("answer")), (11, 9, 13));
    }

    #[test]
    fn every_conversation() {
        let mut played = 0;
        for example in examples() {
            let Some(talk) = example["talk"].as_array() else { continue };
            let name = example["name"].as_str().unwrap();
            // In this one the person says no after `right`. Here `confirm` has been said by then.
            if name == "no-after-right" {
                continue;
            }
            // (What the program that asked says and hears is the service's part.)
            let mut steps: Vec<_> = talk.iter().filter(|s| s.get("asker").is_none() && s.get("to_asker").is_none()).collect();
            // What the service hears of a question after its `ended` was said before that was read here.
            for i in 1..steps.len() {
                if steps[i - 1]["to_compositor"]["say"] == "ended" && steps[i]["to_service"]["question"].is_u64() {
                    steps.swap(i - 1, i);
                }
            }
            let (mut asking, mut owed) = (Asking::default(), None);
            for step in steps {
                if let Some(line) = step.get("to_compositor") {
                    // (In the one it is said too late, for the service.)
                    assert!(owed.is_none() || name == "right-and-no-confirm-within-2-seconds", "{name}: {owed:?} is not in it");
                    owed = match serde_json::from_value(line.clone()).unwrap() {
                        Said::Question(word) => said(asking.on(Event::Said(word))),
                        Said::Answer(Answered { question: Some(n), answer }) => said(asking.on(Event::Answered(n, answer))),
                        // The next connection, and a change between two people.
                        _ => {
                            assert!(asking.question.is_none(), "{name}");
                            None
                        }
                    };
                    continue;
                }
                let line = &step["to_service"];
                let event = match (line["op"].as_str(), line["why"].as_str()) {
                    (Some("people" | "locked"), _) => continue,
                    (Some("asked"), _) => Some(Event::Shown),
                    (Some("approve"), _) => Some(Event::Return { by: line["by"].as_u64().unwrap() as usize }),
                    (Some("decline"), Some("person")) | (None, _) => Some(Event::Goes(Why::Person)),
                    (Some("decline"), Some("locked")) => Some(Event::Goes(Why::Locked)),
                    (Some("decline"), Some("cannot")) => Some(Event::Goes(Why::Cannot)),
                    // Nobody has to do anything for it.
                    (Some("confirm"), _) => None,
                    other => panic!("{name}: {other:?}"),
                };
                let ours = match event {
                    Some(event) => said(asking.on(event)),
                    None => owed.take(),
                };
                assert_eq!(ours.as_ref(), Some(line), "{name}");
            }
            assert_eq!(asking.question.is_some(), name == "a-second-question", "{name}");
            played += 1;
        }
        assert_eq!(played, 14);
    }

    #[test]
    fn every_cell_of_the_table() {
        let word = |line: String| Event::Said(serde_json::from_str(&line).unwrap());
        let ask = |n: u64| word(format!(r#"{{"say":"ask","question":{n},"what":"app_data"}}"#));
        let ended = |n: u64| word(format!(r#"{{"say":"ended","question":{n},"how":"time"}}"#));
        let wrong = || Event::Answered(7, Answer::Wrong { seconds: 60 });
        let over = || Event::Answered(7, Answer::Unavailable { reason: "over".into() });
        // Each of these happens to question 7 where it stands, or where there is none.
        let begin = |at: &str| match at {
            "none" => vec![],
            "sent" => vec![ask(7)],
            "shown" => vec![ask(7), Event::Shown],
            "checked" => vec![ask(7), Event::Shown, Event::Return { by: 1 }],
            _ => vec![ask(7), Event::Goes(Why::Cannot)],
        };
        let events: [(&str, &dyn Fn() -> Event); 10] = [
            ("another ask", &|| ask(8)),
            ("ended", &|| ended(7)),
            ("ended, of another", &|| ended(8)),
            ("right", &|| Event::Answered(7, Answer::Right)),
            ("wrong", &wrong),
            ("over", &over),
            ("right, of another", &|| Event::Answered(6, Answer::Right)),
            ("it is shown", &|| Event::Shown),
            ("return", &|| Event::Return { by: 2 }),
            ("it goes", &|| Event::Goes(Why::Locked)),
        ];
        // What is done, and where it is then; "-" for nothing, and "fault" where the connection ends for it.
        for (at, wants) in [
            ("none", ["shows sent", "fault none", "fault none", "- none", "- none", "- none", "- none", "- none", "- none", "- none"]),
            ("sent", ["fault sent", "- none", "fault sent", "fault sent", "fault sent", "fault sent", "- sent", "asked shown", "- sent", "decline over"]),
            ("shown", ["fault shown", "- none", "fault shown", "fault shown", "fault shown", "fault shown", "- shown", "- shown", "approve checked", "decline over"]),
            ("checked", ["fault checked", "- none", "fault checked", "confirm over", "tells shown", "- over", "- checked", "- checked", "- checked", "ends none"]),
            ("over", ["fault over", "- none", "fault over", "fault over", "fault over", "fault over", "- over", "- over", "- over", "- over"]),
        ] {
            for ((what, event), want) in events.iter().zip(wants) {
                let mut asking = Asking::default();
                for event in begin(at) {
                    asking.on(event).unwrap();
                }
                let op = |line: &str| line.split('"').nth(3).unwrap().to_owned();
                let does = match asking.on(event()) {
                    Ok(Does::Nothing) => "-".into(),
                    Ok(Does::Shows) => "shows".into(),
                    Ok(Does::Says(line) | Does::Sends(line)) => op(&line),
                    Ok(Does::Tells(_)) => "tells".into(),
                    Ok(Does::Ends) => "ends".into(),
                    Err(_) => "fault".into(),
                };
                let is = asking.question.map_or("none".into(), |(_, at)| format!("{at:?}").to_lowercase());
                assert_eq!(format!("{does} {is}"), want, "{at}: {what}");
            }
        }
    }

    #[test]
    fn a_line_has_room() {
        // What the service reads at once, and what password.rs has room for before a password.
        for op in ["asked", "confirm"] {
            assert!(line(op, u64::MAX).len() <= 256);
        }
        let mut asking = Asking { question: Some((serde_json::from_value(serde_json::json!({"question": u64::MAX, "what": "restart"})).unwrap(), At::Shown)) };
        let Ok(Does::Sends(start)) = asking.on(Event::Return { by: 9 }) else { panic!("it is not sent") };
        assert!(format!("{start},\"length\":1024}}\n").len() <= crate::password::LINE);
    }
}
