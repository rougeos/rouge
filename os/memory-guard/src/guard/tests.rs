use super::*;
use crate::cgroups::fake::{self, file, unit};
use std::sync::atomic::AtomicU64;

/// What was told, the answers to give, the numbers of the words as told,
/// and how far the round had got at each.
#[derive(Default)]
struct Told(Vec<(u32, Verb, Vec<String>)>, Vec<Heard>, Vec<(u32, Vec<u64>)>, Option<Arc<AtomicU64>>, Vec<(Verb, u64)>);

impl Manager for Told {
    fn tell(&mut self, uid: u32, verb: Verb, units: Vec<(u64, String)>) {
        let (words, names): (Vec<u64>, Vec<String>) = units.into_iter().unzip();
        self.0.push((uid, verb, names));
        self.2.push((uid, words));
        if let Some(round) = &self.3 {
            self.4.push((verb, round.load(Ordering::Acquire)));
        }
    }
    fn heard(&mut self) -> Vec<Heard> {
        std::mem::take(&mut self.1)
    }
}

const A: &str = "app.slice/a.scope";
const B: &str = "app.slice/b.service";
const C: &str = "user.slice/c.scope";

fn guard(name: &str) -> Guard<Told> {
    let tree = fake::tree(name);
    unit(&tree, 1000, A, 10);
    unit(&tree, 1000, B, 300);
    unit(&tree, 1001, C, 20);
    let list = crate::cgroups::test_dir(name).join("frozen");
    Guard::new(tree, Told::default(), list)
}

fn frozen(g: &Guard<Told>) -> [String; 3] {
    [(1000, A), (1000, B), (1001, C)].map(|(u, p)| file(&g.tree, u, p, "cgroup.freeze"))
}

/// Every manager answers what it was told since the last time.
fn answer(g: &mut Guard<Told>, answer: Answer) {
    g.manager.0.clear();
    for (uid, words) in std::mem::take(&mut g.manager.2) {
        g.manager.1.extend(words.into_iter().map(|word| Heard { uid, word, answer }));
    }
}

/// The last word told about a unit.
fn word(g: &Guard<Told>, uid: u32, path: &str) -> u64 {
    g.table.values().find(|e| e.unit.uid == uid && e.unit.path == path).unwrap().word
}

fn s(n: u64) -> Duration {
    Duration::from_secs(n)
}

#[test]
fn pauses_everything_largest_first_and_goes_on() {
    let mut g = guard("pause");
    assert!(g.pause(s(1)));
    assert_eq!(frozen(&g), ["1", "1", "1"]);
    let order: Vec<String> = g.units().iter().map(|u| u.path.clone()).collect();
    assert_eq!(order, [B, C, A]);
    assert_eq!(
        g.manager.0,
        [(1000, Verb::Freeze, vec!["b.service".into(), "a.scope".into()]), (1001, Verb::Freeze, vec!["c.scope".into()])]
    );
    g.manager.0.clear();
    g.resume(s(2));
    assert!(!g.paused());
    assert_eq!(frozen(&g), ["0", "0", "0"]);
    assert!(g.manager.0.iter().all(|t| t.1 == Verb::Thaw));
    answer(&mut g, Answer::Done);
    g.tick(s(3));
    assert_eq!(fs::read_to_string(&g.list).unwrap(), "");
}

#[test]
fn a_new_unit_is_frozen_and_a_thawed_one_frozen_again() {
    let mut g = guard("new");
    g.pause(s(1));
    unit(&g.tree, 1000, "app.slice/d.scope", 1);
    fs::write(fake::dir(&g.tree, 1000, A).join("cgroup.freeze"), "0").unwrap();
    g.manager.0.clear();
    g.sweep(s(2));
    assert_eq!(file(&g.tree, 1000, "app.slice/d.scope", "cgroup.freeze"), "1");
    assert_eq!(file(&g.tree, 1000, A, "cgroup.freeze"), "1");
    assert_eq!(g.manager.0, [(1000, Verb::Freeze, vec!["a.scope".into(), "d.scope".into()])]);
}

#[test]
fn a_unit_that_cannot_be_looked_at_stays_listed() {
    let mut g = guard("unreadable");
    g.pause(s(1));
    let f = fake::dir(&g.tree, 1000, A).join("cgroup.freeze");
    fs::remove_file(&f).unwrap();
    // Not "gone": a folder where the file was cannot be read.
    fs::create_dir(&f).unwrap();
    g.sweep(s(2));
    assert_eq!(g.units().len(), 3);
    fs::remove_dir_all(fake::dir(&g.tree, 1000, A)).unwrap();
    g.sweep(s(3));
    assert_eq!(g.units().len(), 2);
}

#[test]
fn what_someone_else_froze_is_not_thawed() {
    let mut g = guard("theirs");
    fs::write(fake::dir(&g.tree, 1000, A).join("cgroup.freeze"), "1").unwrap();
    g.pause(s(1));
    assert_eq!(g.units().len(), 2);
    g.resume(s(2));
    assert_eq!(frozen(&g), ["1", "0", "0"]);
}

#[test]
fn ends_only_the_callers_own() {
    let mut g = guard("end");
    g.pause(s(1));
    let id = |g: &Guard<Told>, path: &str| g.units().iter().find(|u| u.path == path).unwrap().id;
    let (a, c) = (id(&g, A), id(&g, C));
    assert_eq!(g.end(1000, c, s(2)), Err(Refusal::NotYours));
    assert_eq!(g.end(1000, 1, s(2)), Err(Refusal::Unknown));
    assert_eq!(file(&g.tree, 1001, C, "cgroup.kill"), "");
    g.manager.0.clear();
    assert_eq!(g.end(1000, a, s(2)), Ok(()));
    // The manager thaws it first: one that dies while its manager holds it
    // frozen cannot be started again.
    assert_eq!(g.manager.0, [(1000, Verb::Thaw, vec!["a.scope".into()])]);
    assert_eq!(file(&g.tree, 1000, A, "cgroup.kill"), "");
    assert!(g.deadline() == Some(s(3)) && fs::read_to_string(&g.list).unwrap().contains(A));
    g.tick(s(2));
    assert_eq!(file(&g.tree, 1000, A, "cgroup.kill"), "", "no answer yet");
    answer(&mut g, Answer::Done);
    g.tick(s(2) + Duration::from_millis(50));
    assert_eq!(file(&g.tree, 1000, A, "cgroup.kill"), "1");
    assert_eq!(file(&g.tree, 1000, A, "cgroup.freeze"), "0");
    // Listed, and never frozen again, for as long as the group is there.
    g.sweep(s(10));
    assert_eq!(file(&g.tree, 1000, A, "cgroup.freeze"), "0");
    assert_eq!(file(&g.tree, 1000, B, "cgroup.kill"), "");
    assert_eq!(g.units().len(), 2);
    assert!(g.paused());
}

#[test]
fn a_sign_out_is_thawed_and_left_alone_for_a_while() {
    let mut g = guard("leave");
    g.pause(s(1));
    g.release(1000, s(2));
    assert_eq!(frozen(&g), ["0", "0", "1"]);
    g.sweep(s(3));
    assert_eq!(frozen(&g), ["0", "0", "1"]);
    assert!(g.paused());
    g.release(1001, s(4));
    assert!(!g.paused());
    g.pause(s(100));
    assert_eq!(frozen(&g), ["1", "1", "1"]);
}

#[test]
fn the_mark_of_a_sign_out_ends_with_the_persons_slice() {
    let mut g = guard("gone");
    g.release(1000, s(1));
    fs::remove_dir_all(g.tree.root.join("user.slice/user-1000.slice")).unwrap();
    g.tick(s(2));
    // Signed in again, within the minute.
    unit(&g.tree, 1000, A, 10);
    g.pause(s(3));
    assert_eq!(file(&g.tree, 1000, A, "cgroup.freeze"), "1");
}

#[test]
fn nothing_to_pause_is_no_pause() {
    let tree = fake::tree("none");
    let mut g = Guard::new(tree, Told::default(), crate::cgroups::test_dir("none").join("frozen"));
    assert!(!g.pause(s(1)));
}

#[test]
fn nothing_is_frozen_that_cannot_be_listed() {
    let mut g = guard("unlisted");
    g.list = "/nonexistent/frozen".into();
    assert!(!g.pause(s(1)));
    assert_eq!(frozen(&g), ["0", "0", "0"]);
}

#[test]
fn after_a_crash_the_list_is_thawed() {
    let mut g = guard("crash");
    g.pause(s(1));
    // The service is gone; its list and the frozen units are not.
    let next = |g: &Guard<Told>| Guard::new(Tree { root: g.tree.root.clone() }, Told::default(), g.list.clone());
    let mut n = next(&g);
    n.recover(s(1)).unwrap();
    assert_eq!(frozen(&g), ["0", "0", "0"]);
    assert_eq!(n.manager.0.iter().map(|t| (t.0, t.1, t.2.len())).collect::<Vec<_>>(), [(1000, Verb::Thaw, 2), (1001, Verb::Thaw, 1)]);
    // Kept until the managers have answered.
    let word = word(&n, 1000, A);
    n.manager.1.push(Heard { uid: 1000, word, answer: Answer::Done });
    n.settle(s(2)).unwrap();
    assert_eq!(fs::read_to_string(&n.list).unwrap().lines().count(), 2);
    let mut n = next(&g);
    n.recover(s(3)).unwrap();
    answer(&mut n, Answer::Done);
    n.settle(s(4)).unwrap();
    assert!(!n.list.exists());
    n.recover(s(5)).unwrap();
    assert!(n.manager.0.is_empty());
}

#[test]
fn a_thaw_that_failed_stays_listed_and_is_tried_again() {
    let mut g = guard("owed");
    g.pause(s(1));
    let f = fake::dir(&g.tree, 1000, A).join("cgroup.freeze");
    fs::remove_file(&f).unwrap();
    // Not "gone": a folder where the file was cannot be written.
    fs::create_dir(&f).unwrap();
    g.resume(s(2));
    assert!(fs::read_to_string(&g.list).unwrap().contains(A));
    g.tick(s(2));
    assert!(fs::read_to_string(&g.list).unwrap().contains(A));
    // The manager has thawed it, and the file cannot be read: not known.
    answer(&mut g, Answer::Done);
    g.tick(s(3));
    assert!(fs::read_to_string(&g.list).unwrap().contains(A));
    fs::remove_dir(&f).unwrap();
    fs::write(&f, "1").unwrap();
    g.manager.0.clear();
    g.manager.2.clear();
    g.tick(s(20));
    assert_eq!(file(&g.tree, 1000, A, "cgroup.freeze"), "0");
    // The others are finished.
    assert_eq!(g.manager.0, [(1000, Verb::Thaw, vec!["a.scope".into()])]);
    answer(&mut g, Answer::Done);
    g.tick(s(21));
    assert_eq!(fs::read_to_string(&g.list).unwrap(), "");
}

#[test]
fn the_manager_is_not_asked_to_thaw_a_unit_that_is_another_now() {
    let mut g = guard("another");
    g.pause(s(1));
    let dir = fake::dir(&g.tree, 1000, A);
    fs::rename(&dir, dir.with_extension("gone")).unwrap();
    unit(&g.tree, 1000, A, 10);
    g.manager.0.clear();
    g.resume(s(2));
    assert!(g.manager.0.iter().all(|t| !t.2.contains(&"a.scope".to_string())), "{:?}", g.manager.0);
}

#[test]
fn a_thaw_is_owed_until_the_manager_has_answered() {
    let mut g = guard("unanswered");
    g.pause(s(1));
    answer(&mut g, Answer::Done);
    g.resume(s(2));
    answer(&mut g, Answer::Lost);
    g.tick(s(3));
    assert_eq!(fs::read_to_string(&g.list).unwrap().lines().count(), 3);
    assert!(g.manager.0.is_empty(), "not at once");
    g.tick(s(7));
    assert_eq!(g.manager.0.len(), 2, "said again");
    // A freeze that the manager came to late.
    fs::write(fake::dir(&g.tree, 1000, A).join("cgroup.freeze"), "1").unwrap();
    answer(&mut g, Answer::Done);
    g.tick(s(8));
    assert_eq!(fs::read_to_string(&g.list).unwrap().lines().count(), 1);
    g.tick(s(12));
    assert_eq!(file(&g.tree, 1000, A, "cgroup.freeze"), "0");
    answer(&mut g, Answer::Done);
    g.tick(s(13));
    assert_eq!(fs::read_to_string(&g.list).unwrap(), "");
}

#[test]
fn a_unit_that_is_starting_is_let_get_on() {
    let mut g = guard("starting");
    g.pause(s(1));
    let no = |g: &mut Guard<Told>| {
        let word = word(g, 1000, A);
        g.manager.1.push(Heard { uid: 1000, word, answer: Answer::Gone });
    };
    no(&mut g);
    g.sweep(s(2));
    assert_eq!(frozen(&g), ["0", "1", "1"]);
    g.sweep(s(6));
    assert_eq!(frozen(&g), ["0", "1", "1"]);
    g.sweep(s(7));
    assert_eq!(frozen(&g), ["1", "1", "1"]);
    // Half a minute in all from the first time, not from the last.
    no(&mut g);
    g.sweep(s(30));
    assert_eq!(frozen(&g), ["0", "1", "1"]);
    g.sweep(s(32));
    assert_eq!(frozen(&g), ["1", "1", "1"], "half a minute after it was first refused");
    no(&mut g);
    g.sweep(s(33));
    assert_eq!(frozen(&g), ["1", "1", "1"], "not for ever");
}

#[test]
fn the_pause_does_not_end_because_its_only_unit_is_starting() {
    let tree = fake::tree("only");
    unit(&tree, 1000, A, 10);
    let mut g = Guard::new(tree, Told::default(), crate::cgroups::test_dir("only").join("frozen"));
    g.pause(s(1));
    let word = word(&g, 1000, A);
    g.manager.1.push(Heard { uid: 1000, word, answer: Answer::Gone });
    g.sweep(s(2));
    assert!(g.paused() && g.frozen().is_empty() && g.units().len() == 1);
    g.sweep(s(7));
    assert_eq!(g.frozen().len(), 1);
}

#[test]
fn a_list_that_cannot_be_read_is_not_written_over() {
    let mut g = guard("unreadable-list");
    fs::create_dir(&g.list).unwrap();
    assert!(g.recover(s(1)).is_err());
    assert!(g.list.is_dir());
}

#[test]
fn a_persons_units_are_bounded_also_as_groups_come_and_go() {
    let tree = fake::tree("bound");
    let mut g = Guard::new(tree, Told::default(), crate::cgroups::test_dir("bound").join("frozen"));
    let name = |round: u32, i: usize| format!("app.slice/{round}-{i}.scope");
    for i in 0..MOST_UNITS {
        unit(&g.tree, 1000, &name(0, i), 1);
    }
    g.pause(s(1));
    // Half are left as empty folders, and as many new ones appear twice over.
    for i in 0..MOST_UNITS / 2 {
        fs::write(fake::dir(&g.tree, 1000, &name(0, i)).join("cgroup.events"), "populated 0\n").unwrap();
    }
    for i in 0..MOST_UNITS {
        unit(&g.tree, 1000, &name(1, i), 1);
    }
    g.sweep(s(2));
    g.sweep(s(3));
    assert_eq!(g.table.len(), MOST_UNITS);
}

#[test]
fn the_round_is_up_before_anything_is_told_thawed() {
    let mut g = guard("order");
    g.manager.3 = Some(g.round.clone());
    g.pause(s(1));
    let id = g.units()[0].id;
    let owner = g.units()[0].uid;
    g.end(owner, id, s(2)).unwrap();
    g.release(1001, s(3));
    g.resume(s(4));
    let mut thaws: Vec<u64> = g.manager.4.iter().filter(|t| t.0 == Verb::Thaw).map(|t| t.1).collect();
    // One up for the end, one for the sign-out, one for "go on".
    thaws.dedup();
    assert_eq!(thaws, [1, 2, 3]);
    assert!(g.manager.4.iter().filter(|t| t.0 == Verb::Freeze).all(|t| t.1 == 0));
}

// The table: every state against everything that can happen to it.

#[derive(Debug, Clone, Copy, PartialEq)]
enum Now {
    Gone,
    Starting,
    Frozen,
    Thawing,
    Answered,
    /// Ending: killed, answered.
    E00,
    E01,
    E10,
    E11,
}

#[derive(Debug, Clone, Copy)]
enum Happens {
    Time,
    Done,
    Refused,
    Lost,
    OldDone,
    GroupGone,
    GroupEmpty,
    Resume,
    Release,
    End,
    Pause,
}

fn after(from: Now, happens: Happens) -> Now {
    let ending = |killed, answered| State::Ending { killed, answered };
    let state = match from {
        Now::Starting => State::Starting,
        Now::Frozen => State::Frozen,
        Now::Thawing => State::Thawing { answered: false },
        Now::Answered => State::Thawing { answered: true },
        Now::E00 => ending(false, false),
        Now::E01 => ending(false, true),
        Now::E10 => ending(true, false),
        Now::E11 => ending(true, true),
        Now::Gone => unreachable!(),
    };
    let tree = fake::tree("table");
    unit(&tree, 1000, A, 10);
    let mut g = Guard::new(tree, Told::default(), crate::cgroups::test_dir("table").join("frozen"));
    g.pause(s(1));
    let dir = fake::dir(&g.tree, 1000, A);
    let id = g.units()[0].id;
    let e = g.table.get_mut(&(1000, id)).unwrap();
    (e.state, e.next, e.word) = (state, s(10), 70);
    if matches!(state, State::Starting | State::Thawing { .. }) {
        fs::write(dir.join("cgroup.freeze"), "0").unwrap();
    }
    g.manager = Told::default();
    let say = |g: &mut Guard<Told>, word, answer| g.manager.1.push(Heard { uid: 1000, word, answer });
    match happens {
        Happens::Time => {}
        Happens::Done => say(&mut g, 70, Answer::Done),
        Happens::Refused => say(&mut g, 70, Answer::Gone),
        Happens::Lost => say(&mut g, 70, Answer::Lost),
        Happens::OldDone => say(&mut g, 69, Answer::Done),
        Happens::GroupGone => fs::remove_dir_all(&dir).unwrap(),
        Happens::GroupEmpty => fs::write(dir.join("cgroup.events"), "populated 0\n").unwrap(),
        Happens::Resume => g.resume(s(10)),
        Happens::Release => g.release(1000, s(10)),
        Happens::End => {
            let _ = g.end(1000, id, s(10));
        }
        Happens::Pause => {
            g.pause(s(10));
        }
    }
    g.sweep(s(10));
    match g.table.get(&(1000, id)).map(|e| e.state) {
        None => Now::Gone,
        Some(State::Starting) => Now::Starting,
        Some(State::Frozen) => Now::Frozen,
        Some(State::Thawing { answered: false }) => Now::Thawing,
        Some(State::Thawing { answered: true }) => Now::Answered,
        Some(State::Ending { killed: false, answered: false }) => Now::E00,
        Some(State::Ending { killed: false, answered: true }) => Now::E01,
        Some(State::Ending { killed: true, answered: false }) => Now::E10,
        Some(State::Ending { killed: true, answered: true }) => Now::E11,
    }
}

#[test]
fn every_state_against_everything_that_can_happen() {
    use Happens::*;
    use Now::{Answered as T1, Frozen as F, Gone as X, Starting as S, Thawing as T0, E00, E01, E10, E11};
    let from = [S, F, T0, T1, E00, E01, E10, E11];
    #[rustfmt::skip]
    let table: [(Happens, [Now; 8]); 11] = [
        //             S    F    T0   T1   E00  E01  E10  E11
        (Time,       [F,   F,   T0,  X,   E10, E11, E10, E11]),
        (Done,       [F,   F,   X,   X,   E11, E11, E11, E11]),
        // Of a freeze this says it is starting; of a thaw, that it is done.
        (Refused,    [F,   S,   X,   X,   E11, E11, E11, E11]),
        (Lost,       [F,   F,   T0,  X,   E10, E11, E10, E11]),
        (OldDone,    [F,   F,   T0,  X,   E10, E11, E10, E11]),
        (GroupGone,  [X,   X,   X,   X,   X,   X,   X,   X]),
        (GroupEmpty, [X,   X,   X,   X,   E10, E11, X,   X]),
        (Resume,     [X,   T0,  T0,  X,   E10, E11, E10, E11]),
        (Release,    [X,   T0,  T0,  X,   E10, E11, E10, E11]),
        (End,        [E00, E00, T0,  X,   E10, E11, E10, E11]),
        (Pause,      [F,   F,   F,   F,   E10, E11, E10, E11]),
    ];
    let mut wrong = String::new();
    for (happens, row) in table {
        for (from, expected) in from.into_iter().zip(row) {
            let got = after(from, happens);
            if got != expected {
                wrong += &format!("{from:?} then {happens:?}: {got:?}, not {expected:?}\n");
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong}");
}
