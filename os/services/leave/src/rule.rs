//! What may stop a restart, decided from what the login service said. No
//! input or output here.

use crate::messages::{Answer, Line};

/// The lines that keep the computer from stopping. The login service takes
/// the account of each from the bus, not from what the line says.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Blockers {
    /// The system's own, at most LINES of them.
    pub systems: Vec<Line>,
    /// Is there one of a person's program, whoever's? Whose it is and what it
    /// says is not kept.
    pub has_a_persons: bool,
}

/// Someone who is signed in. The name is empty when it was not asked for, or
/// not found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Someone {
    pub uid: u32,
    pub name: String,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Decision {
    No(Answer),
    /// Ask the login service; `past_lines` when a person's line has to be
    /// passed. With no line at all it is false, and the login service then
    /// checks again itself: for a line of mode `block`, not for a weak one.
    Go { past_lines: bool },
}

/// The most of each in one answer, and the longest text: they come from
/// other programs, so the answer has a bound (about 5 KB).
pub const LINES: usize = 3;
const PEOPLE: usize = 10;
const TEXT: usize = 120;

/// Root and the accounts of services: below the first person's number, or in
/// the range systemd gives a service that has no account of its own.
/// (login.defs: people from 1000; systemd: DynamicUser= 61184 to 65519.)
pub fn is_system(uid: u32) -> bool {
    uid < 1000 || (61184..=65519).contains(&uid)
}

/// Another program's words, fit to be shown in a line of ours.
pub fn clean(s: &str) -> String {
    rouge_peer::clean(s, TEXT)
}

/// May the computer stop, asked by `caller`? The system's own lines hold it.
/// So does everyone else who is signed in (D422), but for those whom an
/// administrator said yes to: nothing the caller says goes past them. With one
/// more than those, all of them count again. Lines of people's
/// programs hold nobody; the desktop asks its person about their own before
/// it calls (T858).
pub fn decide(caller: u32, blockers: Blockers, signed_in: &[Someone], said_yes_to: &[u32]) -> Decision {
    if !blockers.systems.is_empty() {
        return Decision::No(Answer::Held { lines: blockers.systems });
    }
    let mut others: Vec<&Someone> = signed_in.iter().filter(|p| p.uid != caller && !is_system(p.uid)).collect();
    others.sort_unstable_by_key(|p| p.uid);
    others.dedup_by_key(|p| p.uid);
    if !others.iter().all(|p| said_yes_to.contains(&p.uid)) {
        // Without a name, the number: never someone nobody can ask about.
        let name = |p: &&Someone| if p.name.is_empty() { p.uid.to_string() } else { p.name.clone() };
        let people = others.iter().take(PEOPLE).map(name).collect();
        return Decision::No(Answer::AdministratorNeeded { people, more: others.len().saturating_sub(PEOPLE), all: others.iter().map(|p| p.uid).collect() });
    }
    Decision::Go { past_lines: blockers.has_a_persons }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(uid: u32, name: &str) -> Someone {
        Someone { uid, name: name.into() }
    }
    fn needed(people: &[&str], all: &[u32]) -> Decision {
        Decision::No(Answer::AdministratorNeeded { people: people.iter().map(|p| p.to_string()).collect(), more: 0, all: all.into() })
    }

    #[test]
    fn root_and_services_are_the_system() {
        for uid in [0, 1, 854, 999, 61184, 65519] {
            assert!(is_system(uid), "{uid}");
        }
        // People, a container's users of a person's, nobody.
        for uid in [1000, 1001, 60000, 61183, 65520, 65534, 0x7000_0000] {
            assert!(!is_system(uid), "{uid}");
        }
    }

    #[test]
    fn the_systems_lines_hold_before_all_else() {
        let line = Line { who: "fwupd".into(), why: "x".into() };
        for has_a_persons in [false, true] {
            for all in [&[at(1000, "paul")][..], &[at(1000, "paul"), at(1001, "marie")]] {
                let d = decide(1000, Blockers { systems: vec![line.clone()], has_a_persons }, all, &[1001]);
                assert_eq!(d, Decision::No(Answer::Held { lines: vec![line.clone()] }));
            }
        }
    }

    #[test]
    fn anyone_else_who_is_signed_in_takes_an_administrator() {
        let all = [at(1002, "jo"), at(0, "root"), at(1000, "paul"), at(1001, "marie"), at(1002, "jo"), at(61184, "a-service")];
        for has_a_persons in [false, true] {
            let b = || Blockers { systems: vec![], has_a_persons };
            assert_eq!(decide(1000, b(), &all, &[]), needed(&["marie", "jo"], &[1001, 1002]));
            assert_eq!(decide(1000, b(), &[at(1000, "paul"), at(1001, "")], &[]), needed(&["1001"], &[1001]));
            assert_eq!(decide(1000, b(), &[at(0, "root"), at(1000, "paul"), at(1000, "paul")], &[]), Decision::Go { past_lines: has_a_persons });
            // An administrator's yes is for whom it was said, or fewer: with one more
            // all of them are named again.
            for yes in [&[1001, 1002][..], &[1001, 1002, 1003]] {
                assert_eq!(decide(1000, b(), &all, yes), Decision::Go { past_lines: has_a_persons });
            }
            for yes in [&[1001][..], &[1000, 1003]] {
                assert_eq!(decide(1000, b(), &all, yes), needed(&["marie", "jo"], &[1001, 1002]));
            }
        }
    }

    #[test]
    fn an_answer_has_a_bound() {
        let all: Vec<_> = (0..50).map(|i| at(2000 + i, &clean(&"\u{1F600}".repeat(5000)))).collect();
        let Decision::No(a) = decide(1000, Blockers::default(), &all, &[]) else { panic!() };
        assert!(a.bytes().len() < 8 << 10, "{}", a.bytes().len());
        // It says how many are not in it.
        let Answer::AdministratorNeeded { people, more, all } = a else { panic!() };
        assert_eq!((people.len(), more, all.len()), (10, 40, 50));
        let eleven: Vec<_> = (0..11).map(|i| at(1000 + i, "x")).collect();
        let Decision::No(Answer::AdministratorNeeded { people, more, .. }) = decide(1000, Blockers::default(), &eleven, &[]) else { panic!() };
        assert_eq!((people.len(), more), (10, 0));
    }

    #[test]
    fn words_of_others_are_cleaned() {
        assert_eq!(clean(" Writing\n214 blocks\u{202E}\u{0007} "), "Writing 214 blocks");
        assert_eq!(clean("Mise à jour — 日本語"), "Mise à jour — 日本語");
        assert_eq!(clean(&format!("{}Files", " \n".repeat(500))), "Files", "trimmed before it is counted");
        assert_eq!(clean(&format!("{} x", "a".repeat(119))), "a".repeat(119));
        assert_eq!(clean(&"b".repeat(500)).len(), 120);
        assert_eq!(clean(" \u{202E}\n"), "");
    }
}
