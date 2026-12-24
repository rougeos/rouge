use super::*;
use crate::cgroups::fake::{self, file, unit};
use crate::guard::Verb;
use crate::rule::MIB;

struct Quiet;

impl Manager for Quiet {
    fn tell(&mut self, _: u32, _: Verb, _: Vec<String>) {}
}

const A: &str = "app.slice/a.scope";
const B: &str = "app.slice/b.scope";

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
    assert_eq!(t.wait, ms(100));
    // The dying unit still has its processes, and room is not back yet.
    assert!(c.turn(ms(2100), false, &[], || low(400)).reclaim.is_none());
    assert!(!c.guard.paused());
    assert_eq!(frozen(&c, A), "0");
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
    c.turn(ms(2000), false, &[], || low(400));
    assert_eq!((frozen(&c, A), frozen(&c, B)), ("0".into(), "1".into()));
}
