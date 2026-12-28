//! Who records now, for the sign on the screen, and which app waits for the
//! person's word. Nothing here reads a clock or a socket.

use crate::messages::{Recording, State, Use};
use std::collections::{BTreeMap, VecDeque};
use std::time::{Duration, Instant};

/// How long a refused one is told.
const REFUSED: Duration = Duration::from_secs(10);
/// How long an app wants to record before the person is asked: some try every
/// microphone at their start, for a few milliseconds each.
pub const ASK_AFTER: Duration = Duration::from_millis(300);
/// The longest list.
const MOST: usize = 64;
/// How many lists are kept for a caller of Uses that is behind.
const KEPT: usize = 64;
/// As many recordings at once. The sound server takes 64 programs on each of
/// its two sockets with 64 recordings each, so apps alone cannot reach it, and
/// that many with the longest names fit in the unit's memory.
const RECORDINGS: usize = 1 << 13;

/// A word, and the program that uses it: an app by its id, another one by
/// what it calls itself.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Program {
    pub word: String,
    pub app: Option<String>,
    name: String,
}

struct One {
    state: State,
    came: Instant,
    /// The same moment, as it is told.
    since: i64,
    /// When it is told no more: a refused one.
    until: Option<Instant>,
}

#[derive(Default)]
pub struct Uses {
    /// The number of the caller of Tell.
    teller: Option<u64>,
    tellers: u64,
    /// It has told of all that there is.
    is_known: bool,
    recordings: BTreeMap<i64, (Program, One)>,
    /// Those that tried after a no: they mostly end at once.
    refused: BTreeMap<Program, One>,
    /// Each list that was another than the one before it, with its number.
    lists: VecDeque<(u64, Vec<Use>)>,
    made: u64,
}

impl Uses {
    /// Another caller of Tell, in the place of the old one: nothing is known
    /// until it has told all. The answer is its own number.
    pub fn begin(&mut self) -> u64 {
        *self = Uses { tellers: self.tellers + 1, made: self.made, teller: Some(self.tellers + 1), ..Uses::default() };
        self.tellers
    }

    /// This caller is gone.
    pub fn end(&mut self, teller: u64) {
        if self.teller == Some(teller) {
            *self = Uses { tellers: self.tellers, made: self.made, ..Uses::default() };
        }
    }

    /// What this caller says at this moment, `since` on the clock that is
    /// told. False: it is not the one any more, or says too much.
    pub fn tell(&mut self, teller: u64, recording: Option<Recording>, now: Instant, since: i64) -> bool {
        if self.teller != Some(teller) {
            return false;
        }
        self.look(now);
        match recording {
            None => self.is_known = true,
            Some(Recording { number, state: None, .. }) => drop(self.recordings.remove(&number)),
            Some(Recording { number, state: Some(state), word, app, name }) => {
                let name = if app.is_some() { String::new() } else { clean(&name.unwrap_or_default()) };
                let program = Program { word, app, name };
                let is_same = self.recordings.get(&number).is_some_and(|(p, one)| *p == program && one.state == state);
                if state == State::Refused {
                    self.recordings.remove(&number);
                    let one = self.refused.entry(program).or_insert(One { state, came: now, since, until: None });
                    one.until = Some(now + REFUSED);
                    // As many as can be told.
                    while self.refused.len() > MOST {
                        let oldest = self.refused.iter().min_by_key(|(_, one)| one.came).map(|(p, _)| p.clone());
                        oldest.map(|p| self.refused.remove(&p));
                    }
                } else if !is_same {
                    self.recordings.insert(number, (program, One { state, came: now, since, until: None }));
                }
            }
        }
        self.look(now);
        self.recordings.len() <= RECORDINGS
    }

    /// Takes away what had its time, and makes a new list if it is another.
    fn look(&mut self, now: Instant) {
        self.refused.retain(|_, one| one.until.is_none_or(|until| now < until));
        if !self.is_known {
            return;
        }
        let mut by_program: BTreeMap<&Program, &One> = BTreeMap::new();
        for (program, one) in self.recordings.values().map(|(p, one)| (p, one)).chain(&self.refused) {
            let first = by_program.entry(program).or_insert(one);
            if (one.state, one.came) < (first.state, first.came) {
                *first = one;
            }
        }
        let mut all: Vec<_> = by_program.into_iter().collect();
        all.sort_by_key(|(_, one)| one.came);
        let list = |(p, one): &(&Program, &One)| Use { word: p.word.clone(), state: one.state, app: p.app.clone(), name: p.name.clone(), since: one.since };
        let list: Vec<Use> = all[all.len().saturating_sub(MOST)..].iter().map(list).collect();
        if self.lists.back().is_none_or(|(_, last)| *last != list) {
            self.made += 1;
            self.lists.push_back((self.made, list));
            if self.lists.len() > KEPT {
                self.lists.pop_front();
            }
        }
    }

    /// Whose list it is now, for a caller of Uses. None: it is not known.
    pub fn known(&self) -> Option<u64> {
        self.teller.filter(|_| self.is_known)
    }

    /// The list after the one with this number, with its own: each in its
    /// turn, and the newest for a caller that has none yet or is far behind.
    pub fn after(&mut self, last: Option<u64>, now: Instant) -> Option<(u64, Vec<Use>)> {
        self.look(now);
        let next = last.and_then(|last| self.lists.iter().find(|(n, _)| *n == last + 1));
        let is_behind = last.is_none_or(|last| last < self.made);
        next.or(self.lists.back().filter(|_| is_behind)).cloned()
    }

    /// When the list changes by itself.
    pub fn next_change(&self) -> Option<Instant> {
        self.refused.values().filter_map(|one| one.until).min()
    }

    /// The apps that want to record and wait for the person's word, each with
    /// when it is time to ask: the one that waits longest first.
    pub fn waiting(&self) -> Vec<(Program, Instant)> {
        let mut all: BTreeMap<&Program, Instant> = BTreeMap::new();
        for (program, one) in self.recordings.values().filter(|(p, one)| one.state == State::Waiting && p.app.is_some()) {
            let first = all.entry(program).or_insert(one.came);
            *first = one.came.min(*first);
        }
        let mut all: Vec<_> = all.into_iter().map(|(p, came)| (p.clone(), came + ASK_AFTER)).collect();
        all.sort_by_key(|(_, at)| *at);
        all
    }

    pub fn is_waiting(&self, program: &Program) -> bool {
        self.recordings.values().any(|(p, one)| p == program && one.state == State::Waiting)
    }
}

/// A stranger's name as one short line. What is not seen, or turns the text
/// around it, is taken out.
fn clean(name: &str) -> String {
    let is_out = |c: &char| matches!(c, '\u{200b}' | '\u{200e}' | '\u{200f}' | '\u{061c}' | '\u{202a}'..='\u{202e}' | '\u{2060}' | '\u{2066}'..='\u{2069}' | '\u{feff}');
    let seen: String = name.chars().filter(|c| !is_out(c)).map(|c| if c.is_control() || c.is_whitespace() { ' ' } else { c }).collect();
    seen.split(' ').filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ").chars().take(128).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const S: Duration = Duration::from_secs(1);
    const MS: Duration = Duration::from_millis(1);

    struct T(Uses, Instant, u64);

    impl T {
        /// One that knows that nobody records.
        fn new() -> T {
            let mut uses = Uses::default();
            let teller = uses.begin();
            let mut t = T(uses, Instant::now(), teller);
            assert!(t.say(None, 0));
            t
        }
        fn say(&mut self, recording: Option<Recording>, s: u32) -> bool {
            self.0.tell(self.2, recording, self.1 + s * S, 1000 + s as i64)
        }
        fn app(&mut self, number: i64, state: Option<State>, app: &str, s: u32) {
            assert!(self.say(Some(Recording { number, word: "microphone".into(), state, app: Some(app.into()), name: Some("x".into()) }), s));
        }
        fn other(&mut self, number: i64, name: &str, s: u32) {
            assert!(self.say(Some(Recording { number, word: "microphone".into(), state: Some(State::Open), app: None, name: Some(name.into()) }), s));
        }
        /// State, program and since of the newest list.
        fn list(&mut self, s: u32) -> Vec<(State, String, i64)> {
            let list = self.0.after(None, self.1 + s * S).map(|(_, list)| list).unwrap_or_default();
            list.into_iter().map(|u| (u.state, u.app.unwrap_or(format!("({})", u.name)), u.since)).collect()
        }
    }

    use State::{Open, Refused, Waiting};

    #[test]
    fn nothing_is_known_before_all_was_told() {
        let mut uses = Uses::default();
        let now = Instant::now();
        assert_eq!((uses.known(), uses.after(None, now)), (None, None));
        let a = uses.begin();
        let one = Recording { number: 7, word: "microphone".into(), state: Some(Open), app: Some("a.b.C".into()), name: None };
        assert!(uses.tell(a, Some(one.clone()), now, 5));
        assert_eq!((uses.known(), uses.after(None, now)), (None, None));
        assert!(uses.tell(a, None, now, 5));
        let (n, list) = uses.after(None, now).unwrap();
        assert_eq!((uses.known(), list.len(), uses.after(Some(n), now)), (Some(a), 1, None));
        // Another one takes its place, and has told nothing yet.
        let b = uses.begin();
        assert_eq!((uses.known(), uses.after(None, now)), (None, None));
        assert!(!uses.tell(a, Some(one), now, 5));
        assert!(uses.tell(b, None, now, 5));
        // An empty list is a list.
        assert_eq!((uses.known(), uses.after(None, now)), (Some(b), Some((n + 1, vec![]))));
        uses.end(a);
        assert_eq!(uses.known(), Some(b));
        uses.end(b);
        assert_eq!((uses.known(), uses.after(None, now)), (None, None));
    }

    #[test]
    fn since_is_the_oldest_that_still_runs() {
        let mut t = T::new();
        t.app(1, Some(Open), "a.b.C", 1);
        t.app(2, Some(Open), "a.b.C", 3);
        assert_eq!(t.list(3), [(Open, "a.b.C".into(), 1001)]);
        t.app(2, None, "a.b.C", 4);
        assert_eq!(t.list(4), [(Open, "a.b.C".into(), 1001)]);
        t.app(3, Some(Open), "a.b.C", 5);
        // Said again, it began when it began.
        t.app(1, Some(Open), "a.b.C", 6);
        assert_eq!(t.list(6), [(Open, "a.b.C".into(), 1001)]);
        t.app(1, None, "a.b.C", 7);
        assert_eq!(t.list(7), [(Open, "a.b.C".into(), 1005)]);
        t.app(3, None, "a.b.C", 8);
        assert_eq!(t.list(8), []);
    }

    #[test]
    fn an_app_has_its_strongest_state() {
        let mut t = T::new();
        t.app(1, Some(Waiting), "a.b.C", 1);
        t.app(2, Some(Waiting), "x.y.Z", 2);
        assert_eq!(t.list(2), [(Waiting, "a.b.C".into(), 1001), (Waiting, "x.y.Z".into(), 1002)]);
        // With the yes it is open since the yes.
        t.app(1, Some(Open), "a.b.C", 3);
        t.app(3, Some(Refused), "a.b.C", 4);
        assert_eq!(t.list(4), [(Waiting, "x.y.Z".into(), 1002), (Open, "a.b.C".into(), 1003)]);
        t.app(1, None, "a.b.C", 5);
        assert_eq!(t.list(5), [(Waiting, "x.y.Z".into(), 1002), (Refused, "a.b.C".into(), 1004)]);
    }

    #[test]
    fn a_refused_one_is_told_for_a_while() {
        let mut t = T::new();
        t.app(1, Some(Open), "a.b.C", 0);
        t.app(1, Some(Refused), "a.b.C", 1);
        t.app(1, None, "a.b.C", 1);
        assert_eq!((t.list(10), t.0.next_change()), (vec![(Refused, "a.b.C".into(), 1001)], Some(t.1 + 11 * S)));
        assert_eq!((t.list(11), t.0.next_change()), (vec![], None));
        // One that tries again and again stays, and goes after the last time.
        t.app(2, Some(Refused), "a.b.C", 20);
        t.app(3, Some(Refused), "a.b.C", 28);
        assert_eq!((t.list(37), t.list(38)), (vec![(Refused, "a.b.C".into(), 1020)], vec![]));
        for i in 0..200 {
            t.app(i, Some(Refused), &format!("a.b.C{i}"), 40);
        }
        assert_eq!((t.list(40).len(), t.0.refused.len()), (64, 64));
    }

    #[test]
    fn each_change_is_told_in_its_turn() {
        let mut t = T::new();
        let now = t.1;
        let (first, _) = t.0.after(None, now).unwrap();
        for i in 0..3 {
            t.app(i, Some(Open), "a.b.C", 1);
            t.app(i, None, "a.b.C", 1);
        }
        let lists: Vec<usize> = (first..).map_while(|n| t.0.after(Some(n), now)).map(|(_, list)| list.len()).collect();
        assert_eq!(lists, [1, 0, 1, 0, 1, 0]);
        // One that is far behind goes on with the newest.
        for i in 0..100 {
            t.app(i, Some(Open), &format!("a.b.C{i}"), 2);
        }
        let (n, list) = t.0.after(Some(first), now).unwrap();
        assert_eq!((list.len(), t.0.after(Some(n), now)), (64, None));
        assert_eq!(list.last().unwrap().app.as_deref(), Some("a.b.C99"), "the newest are kept");
    }

    #[test]
    fn a_name_is_one_short_line() {
        let mut t = T::new();
        t.other(1, " My\u{202e}\n Recorder\u{7}\u{200b} ", 1);
        t.other(2, "My Recorder", 2);
        t.other(3, "", 3);
        assert_eq!(t.list(3), [(Open, "(My Recorder)".into(), 1001), (Open, "()".into(), 1003)]);
        assert_eq!(clean(&"\u{e9}".repeat(500)).chars().count(), 128);
        assert_eq!(clean("\u{2067}\u{feff}\t"), "");
        // Nobody asks about a program that has no name of its own.
        t.0.tell(t.2, Some(Recording { number: 9, word: "microphone".into(), state: Some(Waiting), app: None, name: None }), t.1, 0);
        assert_eq!(t.0.waiting(), []);
    }

    #[test]
    fn a_question_is_due_after_a_while() {
        let mut t = T::new();
        t.app(1, Some(Waiting), "x.y.Z", 2);
        t.app(2, Some(Waiting), "a.b.C", 1);
        t.app(3, Some(Waiting), "a.b.C", 3);
        let waiting = t.0.waiting();
        let of = |i: usize| (waiting[i].0.app.clone().unwrap(), waiting[i].1);
        assert_eq!((waiting.len(), of(0), of(1)), (2, ("a.b.C".into(), t.1 + S + 300 * MS), ("x.y.Z".into(), t.1 + 2 * S + 300 * MS)));
        let program = waiting[0].0.clone();
        t.app(2, None, "a.b.C", 4);
        assert!(t.0.is_waiting(&program));
        t.app(3, Some(Open), "a.b.C", 5);
        assert!(!t.0.is_waiting(&program));
    }
}
