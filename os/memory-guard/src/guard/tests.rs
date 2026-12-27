use super::*;
use crate::cgroups::fake::{self, file, unit};

#[derive(Default)]
struct Told(Vec<(u32, Verb, Vec<String>)>);

impl Manager for Told {
    fn tell(&mut self, uid: u32, verb: Verb, units: Vec<String>) {
        self.0.push((uid, verb, units));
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
    g.resume();
    assert!(!g.paused());
    assert_eq!(frozen(&g), ["0", "0", "0"]);
    assert!(g.manager.0.iter().all(|t| t.1 == Verb::Thaw));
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
    g.resume();
    assert_eq!(frozen(&g), ["1", "0", "0"]);
}

#[test]
fn ends_only_the_callers_own() {
    let mut g = guard("end");
    g.pause(s(1));
    let id = |g: &Guard<Told>, path: &str| g.units().iter().find(|u| u.path == path).unwrap().id;
    let (a, c) = (id(&g, A), id(&g, C));
    assert_eq!(g.end(1000, c), Err(Refusal::NotYours));
    assert_eq!(g.end(1000, 1), Err(Refusal::Unknown));
    assert_eq!(file(&g.tree, 1001, C, "cgroup.kill"), "");
    assert_eq!(g.end(1000, a), Ok(()));
    assert_eq!(file(&g.tree, 1000, A, "cgroup.kill"), "1");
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
    recover(&tree, &mut told, &list);
    assert_eq!(frozen(&g), ["0", "0", "0"]);
    assert_eq!(told.0.iter().map(|t| (t.0, t.1, t.2.len())).collect::<Vec<_>>(), [(1000, Verb::Thaw, 2), (1001, Verb::Thaw, 1)]);
    assert!(!list.exists());
    recover(&tree, &mut told, &list);
}

#[test]
fn a_thaw_that_failed_stays_listed_and_is_tried_again() {
    let mut g = guard("owed");
    g.pause(s(1));
    let f = fake::dir(&g.tree, 1000, A).join("cgroup.freeze");
    fs::remove_file(&f).unwrap();
    // Not "gone": a folder where the file was cannot be written.
    fs::create_dir(&f).unwrap();
    g.resume();
    assert!(fs::read_to_string(&g.list).unwrap().contains(A));
    g.tick(s(2));
    assert!(fs::read_to_string(&g.list).unwrap().contains(A));
    // A stop of the service leaves it in the list for the next.
    let tree = Tree { root: g.tree.root.clone() };
    let left = recover(&tree, &mut Told::default(), &g.list);
    assert_eq!(left.len(), 1);
    assert!(fs::read_to_string(&g.list).unwrap().contains(A));
    fs::remove_dir(&f).unwrap();
    fs::write(&f, "1").unwrap();
    g.manager.0.clear();
    g.tick(s(3));
    assert_eq!(file(&g.tree, 1000, A, "cgroup.freeze"), "0");
    assert_eq!(g.manager.0, [(1000, Verb::Thaw, vec!["a.scope".into()])]);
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
    g.resume();
    assert!(g.manager.0.iter().all(|t| !t.2.contains(&"a.scope".to_string())), "{:?}", g.manager.0);
}
