//! What may stop a restart, decided from what the login service said. No
//! input or output here.

use crate::messages::{Answer, Line, Person};

/// A line of the login service that keeps the computer from stopping, with
/// the account that holds it (from the bus, not from what the line says).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Blocker {
    pub uid: u32,
    pub line: Line,
}

/// Someone signed in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignedIn {
    pub uid: u32,
    pub name: String,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Decision {
    No(Answer),
    /// Ask the login service; `past_lines` when someone's line has to be
    /// passed. With no line at all it is false, and the login service then
    /// checks again itself.
    Go { past_lines: bool },
}

/// The most of each in one answer, and the longest text of a line: they come
/// from other programs, so the answer has a bound (about 30 KB).
const LINES: usize = 3;
const PEOPLE: usize = 10;
const TEXT: usize = 120;

/// Root and the accounts of services: below the first person's number, or in
/// the range systemd gives a service that has no account of its own.
/// (login.defs: people from 1000; systemd: DynamicUser= 61184 to 65519.)
pub fn is_system(uid: u32) -> bool {
    uid < 1000 || (61184..=65519).contains(&uid)
}

/// Another program's words, fit to be shown in a line of ours: no control
/// character, none that turns the direction of writing, and a bound.
pub fn clean(s: &str) -> String {
    let turns = |c: char| matches!(c, '\u{200E}' | '\u{200F}' | '\u{061C}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}' | '\u{2028}' | '\u{2029}');
    let s: String = s.chars().map(|c| if c.is_control() { ' ' } else { c }).filter(|c| !turns(*c)).take(TEXT).collect();
    s.trim().into()
}

/// May the computer stop, asked by `caller`? The system's own lines hold it
/// whatever the caller says; other people only until the caller has said
/// `even_with_others`. The caller's own lines are not in any answer: the
/// desktop has asked about them before (T858).
pub fn decide(caller: u32, even_with_others: bool, blockers: &[Blocker], signed_in: &[SignedIn]) -> Decision {
    let held: Vec<Line> = blockers.iter().filter(|b| is_system(b.uid)).map(|b| b.line.clone()).take(LINES).collect();
    if !held.is_empty() {
        return Decision::No(Answer::Held { lines: held });
    }
    let lines_of = |uid| blockers.iter().filter(|b| b.uid == uid).map(|b| b.line.clone()).take(LINES).collect();
    let others: Vec<Person> = signed_in
        .iter()
        .filter(|p| p.uid != caller && !is_system(p.uid))
        .take(PEOPLE)
        .map(|p| Person { name: p.name.clone(), lines: lines_of(p.uid) })
        .collect();
    if !others.is_empty() && !even_with_others {
        return Decision::No(Answer::OthersSignedIn { people: others });
    }
    Decision::Go { past_lines: !blockers.is_empty() }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(uid: u32, who: &str) -> Blocker {
        Blocker { uid, line: Line { who: who.into(), why: "x".into() } }
    }
    fn at(uid: u32, name: &str) -> SignedIn {
        SignedIn { uid, name: name.into() }
    }

    #[test]
    fn only_the_systems_lines_hold() {
        let me = [at(1000, "paul")];
        assert_eq!(decide(1000, false, &[], &me), Decision::Go { past_lines: false });
        for uid in [0, 1, 854, 999, 61184, 65519] {
            for even in [false, true] {
                let d = decide(1000, even, &[line(1000, "mine"), line(uid, "fwupd")], &me);
                assert_eq!(d, Decision::No(Answer::Held { lines: vec![line(uid, "fwupd").line] }), "{uid}");
            }
        }
        // A person's, a container's of a person's, nobody's.
        for uid in [1000, 1001, 60000, 0x7000_0000, 65534] {
            assert_eq!(decide(1000, false, &[line(uid, "app")], &me), Decision::Go { past_lines: true }, "{uid}");
        }
    }

    #[test]
    fn others_are_named_until_the_person_says_so() {
        let all = [at(0, "root"), at(1000, "paul"), at(1001, "marie"), at(1002, "jo")];
        let lines = [line(1001, "Files"), line(1000, "mine")];
        let people = vec![Person { name: "marie".into(), lines: vec![lines[0].line.clone()] }, Person { name: "jo".into(), lines: vec![] }];
        assert_eq!(decide(1000, false, &lines, &all), Decision::No(Answer::OthersSignedIn { people }));
        assert_eq!(decide(1000, true, &lines, &all), Decision::Go { past_lines: true });
        assert_eq!(decide(1000, true, &[], &all), Decision::Go { past_lines: false });
    }

    #[test]
    fn an_answer_has_a_bound() {
        let lines: Vec<_> = (0..500).map(|i| line(2000 + i % 50, &clean(&"\u{1F600}".repeat(5000)))).collect();
        let all: Vec<_> = (0..50).map(|i| at(2000 + i, "someone-with-a-name-of-31-chars")).collect();
        let Decision::No(a) = decide(1000, false, &lines, &all) else { panic!() };
        assert!(a.bytes().len() < 32 << 10, "{}", a.bytes().len());
        let held: Vec<_> = (0..500).map(|_| line(0, "x")).collect();
        let Decision::No(Answer::Held { lines }) = decide(1000, true, &held, &all) else { panic!() };
        assert_eq!(lines.len(), 3);
    }

    #[test]
    fn words_of_others_are_cleaned() {
        assert_eq!(clean(" Copying\n214 photos\u{202E}\u{0007} "), "Copying 214 photos");
        assert_eq!(clean("Mise à jour — 日本語"), "Mise à jour — 日本語");
    }
}
