use super::*;
use crate::cgroups::fake::{self, file, unit};

#[derive(Default)]
struct Told(Vec<(u32, Verb, Vec<String>)>, Vec<Heard>);

impl Manager for Told {
    fn tell(&mut self, uid: u32, verb: Verb, units: Vec<String>) {
        self.0.push((uid, verb, units));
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

/// Every manager answers what it was last told.
fn answer(g: &mut Guard<Told>, answer: Answer) {
    let told = std::mem::take(&mut g.manager.0);
    for (uid, verb, units) in told {
        g.manager.1.extend(units.into_iter().map(|unit| Heard { uid, unit, verb, answer }));
    }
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
    assert_eq!(g.manager.0, [(1000, Verb::Freeze, vec!["a.scope".into()]), (1000, Verb::Freeze, vec!["d.scope".into()])]);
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
    assert!(g.ending() && fs::read_to_string(&g.list).unwrap().contains(A));
    g.tick(s(2));
    assert_eq!(file(&g.tree, 1000, A, "cgroup.kill"), "", "no answer yet");
    answer(&mut g, Answer::Done);
    g.tick(s(2) + Duration::from_millis(50));
    assert_eq!(file(&g.tree, 1000, A, "cgroup.kill"), "1");
    assert_eq!(file(&g.tree, 1000, A, "cgroup.freeze"), "0");
    assert!(!g.ending() && !fs::read_to_string(&g.list).unwrap().contains(A));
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
    g.paused = true;
    g.sweep(s(100));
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
    let list = g.list.clone();
    let tree = Tree { root: g.tree.root.clone() };
    let mut told = Told::default();
    let owed = recover(&tree, &mut told, &list).unwrap();
    assert_eq!(frozen(&g), ["0", "0", "0"]);
    assert_eq!(told.0.iter().map(|t| (t.0, t.1, t.2.len())).collect::<Vec<_>>(), [(1000, Verb::Thaw, 2), (1001, Verb::Thaw, 1)]);
    // Kept until the managers have answered.
    let heard = [Heard { uid: 1000, unit: "a.scope".into(), verb: Verb::Thaw, answer: Answer::Done }];
    let left = unanswered(&tree, owed, &heard);
    assert_eq!(left.len(), 2);
    keep(&list, &left).unwrap();
    assert_eq!(fs::read_to_string(&list).unwrap().lines().count(), 2);
    keep(&list, &[]).unwrap();
    assert!(!list.exists());
    assert!(recover(&tree, &mut told, &list).unwrap().is_empty());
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
    // A stop of the service leaves it in the list for the next.
    let tree = Tree { root: g.tree.root.clone() };
    // Each is owed until its manager has answered, the two thawed included.
    let left = recover(&tree, &mut Told::default(), &g.list).unwrap();
    assert_eq!(left.len(), 3);
    assert!(fs::read_to_string(&g.list).unwrap().contains(A));
    fs::remove_dir(&f).unwrap();
    fs::write(&f, "1").unwrap();
    g.manager.0.clear();
    g.tick(s(20));
    assert_eq!(file(&g.tree, 1000, A, "cgroup.freeze"), "0");
    assert_eq!(g.manager.0, [(1000, Verb::Thaw, vec!["a.scope".into(), "b.service".into()]), (1001, Verb::Thaw, vec!["c.scope".into()])]);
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
    g.manager.0.clear();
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
    let no = |g: &mut Guard<Told>| g.manager.1.push(Heard { uid: 1000, unit: "a.scope".into(), verb: Verb::Freeze, answer: Answer::Gone });
    no(&mut g);
    g.sweep(s(2));
    assert_eq!(frozen(&g), ["0", "1", "1"]);
    g.sweep(s(4));
    assert_eq!(frozen(&g), ["0", "1", "1"]);
    g.sweep(s(7));
    assert_eq!(frozen(&g), ["1", "1", "1"]);
    // Not for ever: after half a minute it stays paused by its file.
    no(&mut g);
    g.sweep(s(40));
    assert_eq!(frozen(&g), ["1", "1", "1"]);
}

#[test]
fn a_list_that_cannot_be_read_is_not_written_over() {
    let g = guard("unreadable-list");
    fs::create_dir(&g.list).unwrap();
    assert!(recover(&g.tree, &mut Told::default(), &g.list).is_err());
    assert!(g.list.is_dir());
}
