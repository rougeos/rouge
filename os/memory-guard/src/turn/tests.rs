//! The stories worth telling, over files as the kernel shows them; what
//! holds in every order is in explore.rs.

use super::*;
use crate::cgroups::fake::{self, file, unit};
use crate::cgroups::MOST_UNITS;
use crate::rule::MIB;

const A: &str = "app.slice/a.scope";
const B: &str = "app.slice/b.scope";
const C: &str = "app.slice/c.scope";

fn core(name: &str, units: &[&str]) -> Core {
    let tree = fake::tree(name);
    for u in units {
        unit(&tree, 1000, u, 10);
    }
    let mut core = Core::new(Guard::new(Host { tree, list: crate::cgroups::test_dir(name).join("frozen"), apps: Default::default() }));
    core.watching = vec![1000, 1001];
    core
}

fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

fn low(mib: u64) -> Option<Reading> {
    Some(Reading { available: mib * MIB, swap_total: 8000 * MIB, swap_free: 8000 * MIB, ..Reading::default() })
}

fn me(call: Call) -> [(Who, Option<Call>); 1] {
    [(Who::Person { uid: 1000, session: "1".into() }, Some(call))]
}

fn frozen(c: &Core, path: &str) -> String {
    file(&c.guard.kernel.tree, 1000, path, "cgroup.freeze")
}

#[test]
fn ending_the_last_unit_does_not_freeze_it_again() {
    let mut c = core("end-last", &[A]);
    assert!(c.turn(ms(1000), false, &[], || low(400)).reclaim.is_some());
    let id = c.guard.units()[0].id;
    let t = c.turn(ms(2000), true, &me(Call::End(id)), || panic!("old figures, or new ones in the same turn"));
    assert!(!c.guard.paused());
    assert!(t.stop_reclaim && t.reclaim.is_none());
    // Thawed, then killed, in the turn of the order.
    assert_eq!((file(&c.guard.kernel.tree, 1000, A, "cgroup.kill").as_str(), frozen(&c, A).as_str()), ("1", "0"));
    // The dying unit still has its processes, and room is not back yet.
    assert!(c.turn(ms(2100), false, &[], || low(400)).reclaim.is_none());
    assert!(!c.guard.paused());
    assert!(c.turn(ms(3100), false, &[], || low(400)).reclaim.is_none());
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

/// Person 1000 with A and B, person 1001 with C, all paused.
fn two_people(name: &str) -> Core {
    let mut c = core(name, &[A, B]);
    unit(&c.guard.kernel.tree, 1001, C, 10);
    c.turn(ms(1000), false, &[], || low(400));
    c
}

fn others(c: &Core) -> String {
    file(&c.guard.kernel.tree, 1001, C, "cgroup.freeze")
}

#[test]
fn only_the_account_service_releases_and_it_does_nothing_else() {
    let mut c = two_people("release-who");
    let t = c.turn(ms(1100), false, &me(Call::Release(1001)), || None);
    assert_eq!(t.replies[0], Some(server::error("NotAllowed")));
    assert!(t.signed_out.is_empty() && !t.stop_reclaim);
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
    assert_eq!(t.signed_out, [1000]);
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
fn memory_is_pushed_out_again_while_short_unless_that_just_gave_nothing() {
    let mut c = core("again", &[A]);
    let units = c.turn(ms(1000), false, &[], || low(400)).reclaim.unwrap();
    assert!(c.turn(ms(2000), true, &[], || low(400)).reclaim.is_none(), "not at once");
    c.walk.busy = true;
    assert!(c.turn(ms(7000), true, &[], || low(400)).reclaim.is_none(), "a walk is under way");
    c.walk.busy = false;
    assert!(c.turn(ms(8000), true, &[], || low(400)).reclaim.is_some());
    c.walk.found = Some((vec![units[0].id], ms(9000)));
    let t = c.turn(ms(20_000), true, &me(Call::Watch { more: false }), || low(400));
    assert_eq!((t.enough, &t.replies[0].as_ref().unwrap()["parameters"]["enough"]), (false, &json!(false)));
    assert!(c.turn(ms(20_100), true, &[], || low(400)).reclaim.is_none());
    // Believed for half a minute only.
    let t = c.turn(ms(39_100), true, &[], || low(400));
    assert!(t.enough && t.reclaim.is_some());
}

#[test]
fn what_gave_nothing_stays_so_for_fewer_units_but_not_for_the_next_pause() {
    let mut c = core("fewer", &[A, B]);
    let ids: Vec<u64> = c.turn(ms(1000), false, &[], || low(400)).reclaim.unwrap().iter().map(|u| u.id).collect();
    let mut both = ids.clone();
    both.sort_unstable();
    c.walk.found = Some((both.clone(), ms(1500)));
    assert!(!c.turn(ms(2000), false, &me(Call::End(ids[0])), || None).enough);
    c.turn(ms(3000), false, &me(Call::Resume), || None);
    // Both are paused again, soon after.
    c.turn(ms(3200), false, &[], || low(100));
    assert!(c.guard.paused() && c.turn(ms(3300), false, &[], || low(100)).enough);
}

#[test]
fn enough_is_worked_out_from_the_reading_at_hand() {
    let mut c = core("enough", &[A]);
    let reading = |available, swap_free| Some(Reading { available: available * MIB, swap_total: 1000 * MIB, swap_free: swap_free * MIB, ..Reading::default() });
    assert!(c.turn(ms(1000), false, &[], || reading(400, 1000)).enough);
    assert!(!c.turn(ms(2000), true, &[], || reading(400, 0)).enough, "no swap to spare");
    assert!(c.turn(ms(3000), true, &[], || reading(2000, 0)).enough);
    assert!(c.turn(ms(4000), true, &[], || None).enough, "not known");
}

#[test]
fn nothing_is_paused_within_seconds_of_the_last_end_whatever_happens() {
    let mut c = core("hold", &[A, B]);
    c.turn(ms(1000), false, &[], || low(400));
    let ids: Vec<u64> = c.guard.units().iter().map(|u| u.id).collect();
    c.turn(ms(1100), false, &me(Call::End(ids[0])), || None);
    c.turn(ms(1200), false, &me(Call::End(ids[1])), || None);
    // Ended both: "go on" ends them at once.
    c.turn(ms(1300), false, &me(Call::Resume), || None);
    assert_eq!([A, B].map(|p| file(&c.guard.kernel.tree, 1000, p, "cgroup.kill")), ["1", "1"]);
    unit(&c.guard.kernel.tree, 1000, C, 10);
    assert!(!c.listens(ms(3000)), "not the trigger either");
    c.turn(ms(4100), true, &[], || panic!("not looked at yet"));
    c.turn(ms(4300), true, &[], || low(400));
    assert!(c.guard.paused());
}

#[test]
fn a_person_has_so_many_paused_and_no_more() {
    let mut c = core("most", &[]);
    for i in 0..MOST_UNITS + 10 {
        unit(&c.guard.kernel.tree, 1000, &format!("app.slice/a{i}.scope"), 1);
    }
    c.turn(ms(1000), false, &[], || low(400));
    c.turn(ms(2000), false, &[], || low(400));
    assert_eq!(c.guard.units().len(), MOST_UNITS);
}

#[test]
fn a_list_left_behind_is_thawed_and_a_damaged_one_kept_aside() {
    let mut c = core("recover", &[A]);
    c.turn(ms(1000), false, &[], || low(400));
    let (tree, list) = (c.guard.kernel.tree.root.clone(), c.guard.kernel.list.clone());
    let text = std::fs::read_to_string(&list).unwrap() + "not a line\n";
    std::fs::write(&list, &text).unwrap();
    let mut next = Guard::new(Host { tree: crate::cgroups::Tree::at(tree), list: list.clone(), apps: Default::default() });
    next.recover(ms(2000)).unwrap();
    assert_eq!(frozen(&c, A), "0");
    assert_eq!(std::fs::read_to_string(list.with_extension("bad")).unwrap(), text);
    // One that is there and cannot be read is not written over.
    assert!(!list.exists(), "all of it is thawed");
    std::fs::create_dir(&list).unwrap();
    assert!(next.recover(ms(3000)).is_err());
}

#[test]
fn a_stop_tries_a_thaw_that_failed_once_more() {
    let mut c = core("settle", &[A]);
    c.turn(ms(1000), false, &[], || low(400));
    let file_of = fake::dir(&c.guard.kernel.tree, 1000, A).join("cgroup.freeze");
    std::fs::remove_file(&file_of).unwrap();
    std::fs::create_dir(&file_of).unwrap();
    c.turn(ms(1100), false, &me(Call::Resume), || None);
    std::fs::remove_dir(&file_of).unwrap();
    std::fs::write(&file_of, "1\n").unwrap();
    c.guard.settle(ms(1200));
    assert_eq!(frozen(&c, A), "0");
    assert!(!c.guard.kernel.list.exists(), "nothing is left to thaw");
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

/// The process `pid` of the unit at A, a child of the person's manager; before
/// its program while it has the kernel's flag and the manager's memory.
fn child(c: &Core, pid: u32, flags: u64) {
    fake::process(&c.guard.kernel.tree, pid, 1000, flags, 900);
    holds(c, A, &[pid]);
}

fn holds(c: &Core, path: &str, pids: &[u32]) {
    let list: String = pids.iter().map(|p| format!("{p}\n")).collect();
    std::fs::write(fake::dir(&c.guard.kernel.tree, 1000, path).join("cgroup.procs"), list).unwrap();
}

#[test]
fn a_unit_being_started_is_thawed_at_once_and_frozen_again_later() {
    let mut c = core("starting", &[A, B]);
    child(&c, 7, 0x40);
    let t = c.turn(ms(1000), false, &[], || low(400));
    assert_eq!((frozen(&c, A), frozen(&c, B)), ("0".into(), "1".into()));
    assert_eq!(t.reclaim.unwrap().len(), 1, "only what is frozen is pushed out");
    assert_eq!(c.guard.units().len(), 2, "it stays in the list");
    // It has its program now.
    child(&c, 7, 0);
    c.turn(ms(1500), false, &[], || low(400));
    assert_eq!(frozen(&c, A), "0", "not at the next look");
    c.turn(ms(2000), false, &[], || low(400));
    assert_eq!(frozen(&c, A), "1", "but at the one after");
}

#[test]
fn a_child_in_a_group_below_is_seen_too() {
    let mut c = core("below", &[A]);
    unit(&c.guard.kernel.tree, 1000, &format!("{A}/inner"), 1);
    fake::process(&c.guard.kernel.tree, 7, 1000, 0x40, 900);
    holds(&c, &format!("{A}/inner"), &[7]);
    c.turn(ms(1000), false, &[], || low(400));
    assert_eq!(frozen(&c, A), "0");
}

#[test]
fn a_unit_whose_processes_change_is_thawed_and_frozen_again_later() {
    for (name, then) in [("fewer", &[][..]), ("more", &[7, 8][..]), ("others", &[8][..])] {
        let mut c = core(name, &[A]);
        child(&c, 7, 0);
        c.turn(ms(1000), false, &[], || low(400));
        c.turn(ms(1500), false, &[], || low(400));
        assert_eq!(frozen(&c, A), "1", "the same ones");
        holds(&c, A, then);
        let t = c.turn(ms(2000), false, &[], || low(400));
        assert_eq!(frozen(&c, A), "0", "{name}");
        assert!(t.stop_reclaim);
        c.turn(ms(2500), false, &[], || low(400));
        assert_eq!(frozen(&c, A), "0", "{name}");
        c.turn(ms(3000), false, &[], || low(400));
        c.turn(ms(3500), false, &[], || low(400));
        assert_eq!(frozen(&c, A), "1", "{name}");
    }
}

#[test]
fn nothing_of_a_person_is_frozen_while_their_manager_cannot_be_read() {
    let mut c = core("no-manager", &[A]);
    std::fs::remove_file(c.guard.kernel.tree.proc.join("1000/stat")).unwrap();
    c.turn(ms(1000), false, &[], || low(400));
    c.turn(ms(1500), false, &[], || low(400));
    assert_eq!(frozen(&c, A), "0");
    assert!(c.guard.units().is_empty());
    fake::process(&c.guard.kernel.tree, 1000, 1, 0, 900);
    c.turn(ms(2000), false, &[], || low(400));
    assert_eq!(frozen(&c, A), "1");
}

#[test]
fn nobody_is_paused_who_cannot_be_asked() {
    let mut c = core("unasked", &[A]);
    unit(&c.guard.kernel.tree, 1001, C, 10);
    c.watching = vec![1001];
    c.turn(ms(1000), false, &[], || low(400));
    assert_eq!((frozen(&c, A), others(&c)), ("0".into(), "1".into()));
}

#[test]
fn a_desktop_that_goes_and_does_not_come_back_lets_its_person_go() {
    let mut c = two_people("desktop-gone");
    c.watching = vec![1001];
    let t = c.turn(ms(2000), false, &[], || low(400));
    assert!(t.wait <= ms(500));
    c.turn(ms(11_900), false, &[], || low(400));
    assert_eq!(frozen(&c, A), "1", "a compositor has ten seconds to come back");
    c.turn(ms(12_000), false, &[], || low(400));
    assert_eq!((frozen(&c, A), others(&c)), ("0".into(), "1".into()));
    c.turn(ms(15_000), true, &[], || low(400));
    assert_eq!(frozen(&c, A), "0", "and is not paused again");
    // One that is back within them keeps its pause.
    c.watching = vec![];
    c.turn(ms(16_000), false, &[], || low(400));
    c.watching = vec![1001];
    c.turn(ms(20_000), false, &[], || low(400));
    c.turn(ms(40_000), false, &[], || low(400));
    assert_eq!(others(&c), "1");
}

/// A's file cannot be written from here on; the second call undoes it.
fn unwritable(c: &Core, name: &str, is: bool) {
    let file_of = fake::dir(&c.guard.kernel.tree, 1000, A).join(name);
    if is {
        std::fs::remove_file(&file_of).unwrap();
        std::fs::create_dir(&file_of).unwrap();
    } else {
        std::fs::remove_dir(&file_of).unwrap();
        std::fs::write(&file_of, "1\n").unwrap();
    }
}

#[test]
fn a_stop_that_cannot_thaw_all_ends_with_an_error() {
    let mut c = core("stop-fails", &[A]);
    c.turn(ms(1000), false, &[], || low(400));
    let next = |c: &Core| Guard::new(Host { tree: crate::cgroups::Tree::at(c.guard.kernel.tree.root.clone()), list: c.guard.kernel.list.clone(), apps: Default::default() });
    unwritable(&c, "cgroup.freeze", true);
    assert!(crate::service::thaw_all(&mut next(&c), ms(1)).is_err());
    assert!(c.guard.kernel.list.exists(), "for the next try");
    unwritable(&c, "cgroup.freeze", false);
    crate::service::thaw_all(&mut next(&c), ms(1)).unwrap();
    assert_eq!(frozen(&c, A), "0");
}

#[test]
fn what_was_ended_is_listed_until_it_is_gone_and_forgotten_then() {
    let mut c = core("until-gone", &[A]);
    c.turn(ms(1000), false, &[], || low(400));
    let id = c.guard.units()[0].id;
    let t = c.turn(ms(1100), false, &me(Call::End(id)), || None);
    assert_eq!(t.replies[0], Some(json!({"parameters": {}})));
    assert!(t.wait <= ms(500), "it is looked at again soon");
    assert_eq!(c.guard.units().len(), 1, "it still has its processes");
    assert_eq!(server::state(c.guard.paused(), &c.guard.units(), 1000, true)["paused"], json!(true));
    let dir = fake::dir(&c.guard.kernel.tree, 1000, A);
    std::fs::write(dir.join("cgroup.events"), "populated 0\n").unwrap();
    c.turn(ms(1700), false, &[], || low(4000));
    assert!(c.guard.units().is_empty());
    assert_eq!(c.guard.remembers(), 1, "its group is still there");
    std::fs::remove_dir_all(dir).unwrap();
    c.turn(ms(2300), false, &[], || low(4000));
    assert_eq!(c.guard.remembers(), 0);
}

#[test]
fn what_starts_again_after_its_end_is_not_told_of_for_good() {
    let mut c = core("starts-again", &[A]);
    c.turn(ms(1000), false, &[], || low(400));
    let id = c.guard.units()[0].id;
    c.turn(ms(1100), false, &me(Call::End(id)), || None);
    // In the same group, before it was seen empty.
    c.turn(ms(11_050), false, &[], || low(4000));
    assert_eq!(c.guard.units().len(), 1);
    c.turn(ms(11_600), false, &[], || low(4000));
    assert!(c.guard.units().is_empty() && c.guard.idle());
    assert_eq!(server::state(c.guard.paused(), &c.guard.units(), 1000, true)["paused"], json!(false));
}

#[test]
fn a_unit_with_more_groups_than_are_looked_at_is_not_left_frozen() {
    let mut c = core("many-groups", &[A, B]);
    for i in 0..513 {
        let below = fake::dir(&c.guard.kernel.tree, 1000, A).join(format!("g{i}"));
        std::fs::create_dir(&below).unwrap();
        std::fs::write(below.join("cgroup.procs"), "").unwrap();
    }
    c.turn(ms(1000), false, &[], || low(400));
    assert_eq!((frozen(&c, A), frozen(&c, B)), ("0".into(), "1".into()));
}

#[test]
fn an_end_that_fails_is_said_and_the_unit_is_not_lost_sight_of() {
    let mut c = core("end-fails", &[A]);
    c.turn(ms(1000), false, &[], || low(400));
    let id = c.guard.units()[0].id;
    unwritable(&c, "cgroup.kill", true);
    let t = c.turn(ms(1100), false, &me(Call::End(id)), || None);
    assert_eq!(t.replies[0], Some(server::error("Failed")));
    assert_eq!(frozen(&c, A), "0", "it goes on");
    // It is paused again while memory is short, and can be ended then.
    c.turn(ms(4200), true, &[], || low(400));
    assert_eq!((c.guard.units().len(), frozen(&c, A)), (1, "1".into()));
}

#[test]
fn a_thaw_that_is_still_tried_stays_in_the_list_and_a_sign_out_hears_of_it() {
    let mut c = core("still-tried", &[A]);
    c.turn(ms(1000), false, &[], || low(400));
    unwritable(&c, "cgroup.freeze", true);
    let t = c.turn(ms(1100), false, &[(Who::Accounts, Some(Call::Release(1000)))], || None);
    assert_eq!(t.replies[0], Some(server::error("Failed")));
    assert_eq!(c.guard.units().len(), 1);
    assert_eq!(server::state(c.guard.paused(), &c.guard.units(), 1000, true)["paused"], json!(true));
    unwritable(&c, "cgroup.freeze", false);
    let t = c.turn(ms(7000), false, &[(Who::Accounts, Some(Call::Release(1000)))], || None);
    assert_eq!(t.replies[0], Some(json!({"parameters": {}})));
    assert!(c.guard.units().is_empty());
}

#[test]
fn where_it_only_watches_nothing_is_paused() {
    let mut c = core("small", &[A, B]);
    c.only_watches = Some(Default::default());
    let t = c.turn(ms(1000), false, &[], || low(400));
    assert!(!c.guard.paused() && t.reclaim.is_none());
    assert_ne!(frozen(&c, A), "1");
    let t = c.turn(ms(2000), false, &me(Call::Watch { more: false }), || low(400));
    assert_eq!(t.replies[0], Some(json!({"parameters": server::state(false, &[], 1000, true)})));
    assert!(!c.guard.paused());
}

// What has no window goes first (D225, point 3).

use crate::apps::{Apps, Signal};
use std::cell::RefCell;
use std::io::{Read as _, Write as _};

thread_local!(static ASKED: RefCell<Vec<u32>> = const { RefCell::new(Vec::new()) });

fn asked() -> Vec<u32> {
    ASKED.with(|a| a.borrow().clone())
}

const FILES: &str = "app.slice/app-com.rougeos.Files.service";
const NAME: &str = "app-com.rougeos.Files.service";
/// Files' main program, a child of the manager, and a helper of it.
const MAIN: u32 = 70;
const HELPER: u32 = 71;

/// A login service that says `reply` to each caller.
fn login(name: &str, reply: &'static str) -> std::path::PathBuf {
    let socket = crate::cgroups::test_dir(name).join("login");
    let listener = std::os::unix::net::UnixListener::bind(&socket).unwrap();
    std::thread::spawn(move || {
        for s in listener.incoming() {
            let mut s = s.unwrap();
            let mut call = [0; 256];
            let _ = s.read(&mut call);
            let _ = s.write_all(reply.as_bytes());
        }
    });
    socket
}

const NO_WORK: &str = "{\"error\":\"io.systemd.Login.NoSuchInhibitor\"}\0";

/// A person with Files, and one app of somebody else's; the desktop says that
/// Files has no window.
fn with_files(name: &str, work: &'static str) -> Core {
    let mut c = core(name, &[A]);
    let tree = &c.guard.kernel.tree;
    let files = unit(tree, 1000, FILES, 80);
    std::fs::write(files.join("cgroup.procs"), format!("{MAIN}\n{HELPER}\n")).unwrap();
    fake::process(tree, MAIN, 1000, 0, 5);
    fake::process(tree, HELPER, MAIN, 0, 5);
    let record: Signal = |pid, is_still_its| {
        assert!(is_still_its());
        ASKED.with(|a| a.borrow_mut().push(pid));
        Ok(())
    };
    c.guard.kernel.apps = Apps { units: vec![NAME.into()], login: login(name, work), signal: record };
    c.watching = vec![1000];
    c.windowless = vec![(1000, vec![NAME.into()])];
    c
}

fn ends(c: &Core) {
    let events = fake::dir(&c.guard.kernel.tree, 1000, FILES).join("cgroup.events");
    std::fs::write(events, "populated 0\nfrozen 0\n").unwrap();
}

#[test]
fn an_app_without_a_window_is_asked_to_end_and_nothing_is_paused_if_that_is_enough() {
    let mut c = with_files("wl-enough", NO_WORK);
    let t = c.turn(ms(1000), false, &[], || low(1000));
    assert_eq!(asked(), [MAIN], "its main program alone");
    assert!(!c.guard.paused() && t.reclaim.is_none() && t.wait <= END_LOOK);
    assert_eq!((frozen(&c, A).as_str(), frozen(&c, FILES).as_str()), ("0", "0"));
    // Still there: looked at again, still nothing paused, not asked twice.
    c.turn(ms(1100), false, &[], || low(990));
    assert!(!c.guard.paused() && asked() == [MAIN]);
    ends(&c);
    c.turn(ms(1200), false, &[], || low(1100));
    c.turn(ms(3000), false, &[], || low(1100));
    assert!(!c.guard.paused() && frozen(&c, A) == "0");
    assert_eq!(file(&c.guard.kernel.tree, 1000, FILES, "cgroup.kill"), "", "asked, not killed");
}

#[test]
fn where_ending_it_is_not_enough_the_pause_follows_at_once() {
    let mut c = with_files("wl-short", NO_WORK);
    c.turn(ms(1000), false, &[], || low(1000));
    assert!(!c.guard.paused());
    ends(&c);
    c.turn(ms(1050), false, &[], || low(1000));
    assert!(c.guard.paused() && frozen(&c, A) == "1");
}

#[test]
fn one_that_does_not_end_in_time_is_paused_with_the_rest_and_not_asked_again() {
    let mut c = with_files("wl-slow", NO_WORK);
    c.turn(ms(1000), false, &[], || low(1000));
    c.turn(ms(1999), false, &[], || low(1000));
    assert!(!c.guard.paused());
    c.turn(ms(2000), false, &[], || low(1000));
    assert!(c.guard.paused() && frozen(&c, A) == "1" && frozen(&c, FILES) == "1");
    c.turn(ms(2100), true, &me(Call::Resume), || None);
    c.turn(ms(2300), false, &[], || low(400));
    assert!(c.guard.paused(), "no second wait for it");
    assert_eq!(asked(), [MAIN]);
}

#[test]
fn room_that_falls_fast_is_not_waited_over() {
    let mut c = with_files("wl-fast", NO_WORK);
    c.turn(ms(1000), false, &[], || low(1000));
    assert!(!c.guard.paused());
    c.turn(ms(1020), false, &[], || low(1000 - 129));
    assert!(c.guard.paused());
}

#[test]
fn with_hardly_any_room_left_nothing_is_asked() {
    let mut c = with_files("wl-none", NO_WORK);
    c.turn(ms(1000), false, &[], || low(255));
    assert!(c.guard.paused() && asked().is_empty() && frozen(&c, FILES) == "1");
}

/// Pauses at once and asks nobody: what every case below must do.
fn pauses_and_asks_nothing(mut c: Core) {
    c.turn(ms(1000), false, &[], || low(1000));
    assert!(c.guard.paused() && asked().is_empty());
    assert_eq!(frozen(&c, FILES), "1");
}

#[test]
fn what_the_desktop_does_not_say_has_a_window() {
    let mut c = with_files("wl-window", NO_WORK);
    c.windowless = vec![(1000, Vec::new())];
    pauses_and_asks_nothing(c);
    let mut c = with_files("wl-silent", NO_WORK);
    c.windowless = Vec::new();
    pauses_and_asks_nothing(c);
    // One watching connection of two says nothing of it.
    let mut c = with_files("wl-two", NO_WORK);
    c.windowless.push((1000, Vec::new()));
    pauses_and_asks_nothing(c);
    // Another person's desktop has no say.
    let mut c = with_files("wl-other", NO_WORK);
    c.windowless = vec![(1001, vec![NAME.into()]), (1000, Vec::new())];
    pauses_and_asks_nothing(c);
}

#[test]
fn only_an_app_on_the_images_list_is_asked() {
    let mut c = with_files("wl-theirs", NO_WORK);
    c.guard.kernel.apps.units = vec!["app-com.rougeos.Settings.service".into()];
    pauses_and_asks_nothing(c);
}

#[test]
fn an_app_with_a_line_of_work_under_way_is_passed_over() {
    pauses_and_asks_nothing(with_files("wl-work", "{\"parameters\":{\"context\":{\"What\":[\"shutdown\"]},\"runtime\":{\"PID\":{\"pid\":71}}}}\0"));
    pauses_and_asks_nothing(with_files("wl-unread", "{\"error\":\"io.systemd.Login.Other\"}\0"));
    pauses_and_asks_nothing(with_files("wl-mute", ""));
    pauses_and_asks_nothing(with_files("wl-nopid", "{\"parameters\":{\"context\":{\"What\":[\"shutdown\"]},\"runtime\":{}}}\0"));
}

#[test]
fn another_programs_line_does_not_hold_it() {
    let mut c = with_files("wl-elsewhere", "{\"parameters\":{\"context\":{},\"runtime\":{\"PID\":{\"pid\":5}}},\"continues\":true}\0{\"parameters\":{\"context\":{},\"runtime\":{\"PID\":{\"pid\":6}}}}\0");
    c.turn(ms(1000), false, &[], || low(1000));
    assert!(!c.guard.paused() && asked() == [MAIN]);
}

#[test]
fn under_the_halved_limit_after_go_on_it_is_still_asked_first() {
    let mut c = with_files("wl-halved", NO_WORK);
    c.windowless = vec![(1000, Vec::new())];
    c.turn(ms(1000), false, &[], || low(400));
    assert!(c.guard.paused());
    c.turn(ms(1100), true, &me(Call::Resume), || None);
    c.windowless = vec![(1000, vec![NAME.into()])];
    c.turn(ms(1300), false, &[], || low(500));
    assert!(!c.guard.paused() && asked() == [MAIN]);
}
