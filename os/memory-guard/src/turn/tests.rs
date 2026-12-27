use super::*;
use crate::cgroups::fake::{self, file, unit};
use crate::guard::Verb;
use crate::rule::MIB;

struct Quiet;

impl Manager for Quiet {
    fn tell(&mut self, _: u32, _: Verb, _: Vec<(u64, String)>) {}
    fn heard(&mut self) -> Vec<crate::guard::Heard> {
        Vec::new()
    }
}

const A: &str = "app.slice/a.scope";
const B: &str = "app.slice/b.scope";
const C: &str = "app.slice/c.scope";

fn core(name: &str, units: &[&str]) -> Core<Quiet> {
    let tree = fake::tree(name);
    for u in units {
        unit(&tree, 1000, u, 10);
    }
    Core::new(Guard::new(tree, Quiet, crate::cgroups::test_dir(name).join("frozen")))
}

fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

fn low(mib: u64) -> Option<Reading> {
    Some(Reading { available: mib * MIB, ..Reading::default() })
}

fn me(call: Call) -> [(Who, Option<Call>); 1] {
    [(Who::Person { uid: 1000, session: "1".into() }, Some(call))]
}

fn frozen(c: &Core<Quiet>, path: &str) -> String {
    file(&c.guard.tree, 1000, path, "cgroup.freeze")
}

#[test]
fn ending_the_last_unit_does_not_freeze_it_again() {
    let mut c = core("end-last", &[A]);
    assert!(c.turn(ms(1000), false, &[], || low(400)).reclaim.is_some());
    let id = c.guard.units()[0].id;
    let t = c.turn(ms(2000), true, &me(Call::End(id)), || panic!("old figures, or new ones in the same turn"));
    assert!(!c.guard.paused());
    assert!(t.stop_reclaim && t.reclaim.is_none());
    assert!(t.wait <= ms(1000), "the manager has a second to thaw it in");
    // The dying unit still has its processes, and room is not back yet.
    assert!(c.turn(ms(2100), false, &[], || low(400)).reclaim.is_none());
    assert!(!c.guard.paused());
    // Ended when its manager had its time, and not paused again.
    assert!(c.turn(ms(3100), false, &[], || low(400)).reclaim.is_none());
    assert_eq!((file(&c.guard.tree, 1000, A, "cgroup.kill").as_str(), frozen(&c, A).as_str()), ("1", "0"));
}

#[test]
fn going_on_pauses_again_only_on_a_new_reading_under_half_the_limit() {
    let mut c = core("go-on", &[A, B]);
    c.turn(ms(1000), false, &[], || low(800));
    assert!(c.guard.paused());
    let t = c.turn(ms(1200), true, &me(Call::Resume), || panic!("no look in the turn of an order"));
    assert!(t.stop_reclaim && !c.guard.paused());
    // A trigger or a connection in between judges nothing old.
    c.turn(ms(1250), false, &me(Call::Watch { more: false }), || panic!("not due"));
    c.turn(ms(1300), false, &[], || low(800));
    assert!(!c.guard.paused(), "halved for a minute");
    c.turn(ms(1500), false, &[], || low(511));
    assert!(c.guard.paused());
}

#[test]
fn an_end_that_leaves_others_paused_does_not_refreeze_the_ended_one() {
    let mut c = core("end-one", &[A, B]);
    c.turn(ms(1000), false, &[], || low(400));
    let id = c.guard.units().iter().find(|u| u.path == A).unwrap().id;
    c.turn(ms(1100), false, &me(Call::End(id)), || None);
    c.turn(ms(2200), false, &[], || low(400));
    assert_eq!((frozen(&c, A), frozen(&c, B)), ("0".into(), "1".into()));
}

/// Person 1000 with A and B, person 1001 with C, all paused.
fn two_people(name: &str) -> Core<Quiet> {
    let mut c = core(name, &[A, B]);
    unit(&c.guard.tree, 1001, C, 10);
    c.turn(ms(1000), false, &[], || low(400));
    c
}

fn others(c: &Core<Quiet>) -> String {
    file(&c.guard.tree, 1001, C, "cgroup.freeze")
}

#[test]
fn only_the_account_service_releases_and_it_does_nothing_else() {
    let mut c = two_people("release-who");
    let t = c.turn(ms(1100), false, &me(Call::Release(1001)), || None);
    assert_eq!(t.replies[0], Some(server::error("NotAllowed")));
    assert!(t.released.is_empty() && !t.stop_reclaim);
    assert_eq!(others(&c), "1");
    for call in [Call::Resume, Call::End(1), Call::Watch { more: false }] {
        let t = c.turn(ms(1200), false, &[(Who::Accounts, Some(call))], || None);
        assert_eq!(t.replies[0], Some(server::error("NotAllowed")));
    }
    assert_eq!(frozen(&c, A), "1");
}

#[test]
fn a_release_thaws_that_person_only_and_the_last_one_ends_the_pause() {
    let mut c = two_people("release");
    let release = |uid| [(Who::Accounts, Some(Call::Release(uid)))];
    let t = c.turn(ms(1100), false, &release(1000), || None);
    assert_eq!(t.released, [(0, 1000)]);
    assert_eq!((frozen(&c, A), frozen(&c, B), others(&c)), ("0".into(), "0".into(), "1".into()));
    assert!(c.guard.paused());
    // What is pushed out begins again, with the rest only.
    assert!(t.stop_reclaim);
    assert_eq!(t.reclaim.unwrap().iter().map(|u| u.uid).collect::<Vec<_>>(), [1001]);
    let t = c.turn(ms(1200), false, &release(1001), || None);
    assert_eq!(others(&c), "0");
    assert!(!c.guard.paused());
    assert!(t.stop_reclaim && t.reclaim.is_none());
}

#[test]
fn memory_is_pushed_out_again_while_short_unless_that_frees_nothing() {
    let mut c = core("again", &[A]);
    assert!(c.turn(ms(1000), false, &[], || low(400)).reclaim.is_some());
    assert!(c.turn(ms(2000), true, &[], || low(400)).reclaim.is_none(), "not at once");
    c.pushing = true;
    assert!(c.turn(ms(7000), true, &[], || low(400)).reclaim.is_none(), "a walk is under way");
    c.pushing = false;
    assert!(c.turn(ms(8000), true, &[], || low(400)).reclaim.is_some());
    c.useless = true;
    assert!(c.turn(ms(20_000), true, &[], || low(400)).reclaim.is_none());
    let t = c.turn(ms(20_100), false, &me(Call::Watch { more: false }), || None);
    assert_eq!(t.replies[0].as_ref().unwrap()["parameters"]["enough"], false);
}

#[test]
fn what_is_pushed_out_stops_before_anything_is_thawed() {
    let mut c = core("halt", &[A, B]);
    c.turn(ms(1000), false, &[], || low(400));
    let round = c.guard.round.clone();
    let now = || round.load(std::sync::atomic::Ordering::Acquire);
    let id = c.guard.units()[0].id;
    let before = now();
    c.turn(ms(1100), false, &me(Call::End(id)), || None);
    assert!(now() > before);
    let before = now();
    c.turn(ms(1200), false, &[(Who::Accounts, Some(Call::Release(1000)))], || None);
    assert!(now() > before);
}

#[test]
fn an_end_that_leaves_others_pushes_the_rest_out_again() {
    let mut c = core("rest", &[A, B]);
    c.turn(ms(1000), false, &[], || low(400));
    let id = c.guard.units()[0].id;
    let t = c.turn(ms(1100), false, &me(Call::End(id)), || None);
    assert!(t.stop_reclaim);
    assert_eq!(t.reclaim.unwrap().len(), 1);
    // Soon enough for what is owed, without a reading or a caller.
    assert!(t.wait <= ms(500));
}
