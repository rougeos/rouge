//! Where the time of a request goes (task T1117). What a request can wait for
//! is wrapped in `timed`, under a name. Every request's steps are in its `end`
//! line in ops.log; one that took longer than the limit of its kind also gets
//! a line in the journal, which names each that took long enough to matter.
//!
//! Each request has a thread of its own, so the steps are kept by thread, and
//! nothing here is shared, waits or fails.

use crate::util;
use serde_json::{json, Map, Value};
use std::cell::{Cell, RefCell};
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

/// The most seconds a request of each kind may take, as the accounts tests
/// judge it: the rows of os/tests/request_times.py that name no condition.
/// test_request_times.py there fails when the two differ.
const LIMITS: &[(&str, u64)] = &[
    ("create", 7),
    ("confirm", 3),
    ("signin", 5),
    ("passwd", 8),
    ("repair", 10),
    ("signout", 5),
    ("signout-all", 10),
    ("update", 3),
    ("change", 3),
    ("set-password", 8),
    ("new-recovery-key", 3),
    ("reset-password", 8),
    ("protect", 3),
    ("unprotect", 5),
    ("remove-own", 3),
    ("remove", 3),
    ("set-administrator", 3),
    ("set-app-data-changes", 3),
    ("set-dev-mode", 3),
    ("wipe", 3),
    ("room", 10),
    ("admin", 2),
    ("list", 2),
    ("status", 2),
    ("space", 2),
    ("computer-state", 2),
    ("ping", 2),
    ("reconcile", 2),
    ("check", 5),
];

/// The same for a sign-out that moves what its folder holds, for whoever wants
/// the room (T617): the row `GIVEN` there.
const GIVEN: u64 = 15;

/// Steps by name, with the time of each.
pub type Steps = Vec<(&'static str, Duration)>;

thread_local! {
    static STEPS: RefCell<Steps> = const { RefCell::new(Vec::new()) };
    /// What the steps inside the one under way have taken.
    static INSIDE: Cell<Duration> = const { Cell::new(Duration::ZERO) };
}

/// `f`, its time counted under `step`, less that of the steps inside it: all
/// steps together are never more than the request. The name is one written in
/// the code, never something a request or a folder says: it is logged.
pub fn timed<T>(step: &'static str, f: impl FnOnce() -> T) -> T {
    let before = INSIDE.replace(Duration::ZERO);
    let t = Instant::now();
    let r = f();
    let all = t.elapsed();
    count(step, all.saturating_sub(INSIDE.replace(before + all)));
    r
}

fn count(step: &'static str, time: Duration) {
    STEPS.with_borrow_mut(|v| match v.iter_mut().find(|(s, _)| *s == step) {
        Some((_, t)) => *t += time,
        None => v.push((step, time)),
    });
}

/// `m`, the wait for it counted under `step`.
pub fn lock<'a, T>(step: &'static str, m: &'a Mutex<T>) -> MutexGuard<'a, T> {
    timed(step, || m.lock().unwrap_or_else(|e| e.into_inner()))
}

/// This thread's steps since the last call, the longest first, without those
/// under a millisecond.
pub fn taken() -> Steps {
    let mut v = STEPS.take();
    v.retain(|(_, t)| *t >= Duration::from_millis(1));
    v.sort_by_key(|(_, t)| std::cmp::Reverse(*t));
    v
}

/// Every step since the last call, however short.
#[cfg(all(test, feature = "test-hook"))]
pub fn every() -> Steps {
    STEPS.take()
}

/// Of threads that ran side by side and were waited for, each with the time it
/// took, the steps of the one that took longest are this thread's.
pub fn waited(threads: Vec<(Duration, Steps)>) {
    let longest = threads.into_iter().max_by_key(|(took, _)| *took);
    longest.into_iter().flat_map(|(_, steps)| steps).for_each(|(s, t)| count(s, t));
}

/// The steps for ops.log, in seconds.
pub fn logged(steps: &Steps) -> Value {
    Value::Object(steps.iter().map(|(s, t)| (s.to_string(), json!(t.as_millis() as f64 / 1000.0))).collect::<Map<_, _>>())
}

/// The most seconds this request may take; `moved`: a sign-out that has the
/// limit `GIVEN`. None: not a kind of request, so refused at once.
pub fn limit(op: &str, moved: bool) -> Option<u64> {
    let plain = LIMITS.iter().find(|(o, _)| *o == op)?.1;
    Some(if moved { GIVEN } else { plain })
}

/// A line in the journal if the request took longer than `limit`, refused or
/// not, as a warning (`<4>`, sd-daemon(3)).
pub fn report(op: &str, user: &str, took: Duration, steps: &Steps, limit: Option<u64>) {
    if let Some(l) = line(op, user, took, steps, limit) {
        util::write_line(&mut std::io::stderr(), &format!("<4>{l}"));
    }
}

fn line(op: &str, user: &str, took: Duration, steps: &Steps, limit: Option<u64>) -> Option<String> {
    let most = limit.filter(|l| took > Duration::from_secs(*l))?;
    // One that would read as 0.0 s says nothing alone. What has no name at all is
    // apart from those: only that asks for another name.
    let (long, short): (Vec<_>, Vec<_>) = steps.iter().partition(|(_, t)| *t >= Duration::from_millis(50));
    let short: Duration = short.iter().map(|(_, t)| *t).sum();
    let other = took.saturating_sub(steps.iter().map(|(_, t)| *t).sum());
    let mut parts: String = long.iter().map(|(s, t)| format!("{s} {:.1} s, ", t.as_secs_f64())).collect();
    if short >= Duration::from_millis(50) {
        parts += &format!("short steps {:.1} s, ", short.as_secs_f64());
    }
    // Quoted: a name typed at a sign-in prompt cannot forge a line.
    Some(format!("{op:?} {user:?}: slow, {:.1} s (limit {most} s): {parts}other {:.1} s", took.as_secs_f64(), other.as_secs_f64()))
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn s(tenths: u64) -> Duration {
        Duration::from_millis(tenths * 100)
    }

    // Nothing here depends on how soon a thread runs: the image's build runs
    // these tests beside others.
    #[test]
    fn steps_inside_a_step_count_once_and_all_of_them_are_never_more_than_the_request() {
        let nap = |ms| std::thread::sleep(Duration::from_millis(ms));
        let t = Instant::now();
        let r = timed("outer", || {
            nap(5);
            timed("inner", || nap(10));
            timed("inner", || timed("innermost", || nap(20)));
            7
        });
        let (took, mut steps) = (t.elapsed(), taken());
        assert_eq!(r, 7);
        assert!(steps.is_sorted_by(|a, b| a.1 >= b.1), "{steps:?}");
        assert!(steps.iter().map(|(_, t)| *t).sum::<Duration>() <= took, "{steps:?} of {took:?}");
        steps.sort();
        assert_eq!(steps.iter().map(|(s, _)| *s).collect::<Vec<_>>(), ["inner", "innermost", "outer"]);
        assert!(steps.iter().zip([10, 20, 5]).all(|((_, t), ms)| *t >= Duration::from_millis(ms)), "{steps:?}");
        count("an instant", Duration::from_micros(999));
        assert!(taken().is_empty());
    }

    #[test]
    fn the_error_of_a_call_inside_a_step_is_its_own() {
        let e = std::thread::spawn(|| crate::sys::syncfs(-1)).join().unwrap().unwrap_err();
        assert_eq!(e.raw_os_error(), Some(libc::EBADF));
    }

    #[test]
    fn a_wait_for_a_lock_is_a_step_and_a_poisoned_one_is_taken_over() {
        let m = Mutex::new(7);
        assert!(std::thread::scope(|sc| sc.spawn(|| { let _g = m.lock().unwrap(); panic!("poisons it") }).join()).is_err());
        assert!(m.is_poisoned());
        assert_eq!(*lock("waiting", &m), 7);
        assert_eq!(STEPS.take()[0].0, "waiting");
    }

    #[test]
    fn of_threads_side_by_side_the_longest_counts() {
        // By the clock: the first has more time under a name.
        waited(vec![(s(9), vec![("a", s(9))]), (s(20), vec![("a", s(3)), ("b", s(4))]), (s(1), vec![])]);
        assert_eq!(taken(), [("b", s(4)), ("a", s(3))]);
        waited(vec![]);
        assert!(taken().is_empty());
    }

    #[test]
    fn a_slow_request_of_each_kind_is_named_with_its_step() {
        for (op, most) in LIMITS {
            assert_eq!(line(op, "ann", Duration::from_secs(*most), &vec![], limit(op, false)), None);
            let took = Duration::from_secs(*most) + s(1);
            let l = line(op, "ann", took, &vec![("committing", took)], limit(op, false)).unwrap();
            assert_eq!(l, format!("\"{op}\" \"ann\": slow, {most}.1 s (limit {most} s): committing {most}.1 s, other 0.0 s"));
        }
        assert_eq!(line("no such op", "ann", s(9999), &vec![], limit("no such op", false)), None);
    }

    #[test]
    fn each_step_that_matters_is_named_and_other_is_what_has_no_name() {
        let mut steps = vec![("waiting for the space lock", s(306)), ("writing a key slot", s(21)), ("mkfs.btrfs", s(4)), ("sync", s(3))];
        assert_eq!(line("create", "ann", s(341), &steps, Some(7)).unwrap(),
                   "\"create\" \"ann\": slow, 34.1 s (limit 7 s): waiting for the space lock 30.6 s, writing a key slot 2.1 s, mkfs.btrfs 0.4 s, sync 0.3 s, other 0.7 s");
        assert_eq!(logged(&steps), json!({"waiting for the space lock": 30.6, "writing a key slot": 2.1, "mkfs.btrfs": 0.4, "sync": 0.3}));
        steps[1].1 = Duration::from_millis(49);
        assert_eq!(line("create", "ann", s(341), &steps, Some(7)).unwrap(),
                   "\"create\" \"ann\": slow, 34.1 s (limit 7 s): waiting for the space lock 30.6 s, mkfs.btrfs 0.4 s, sync 0.3 s, other 2.8 s");
        steps[3].1 = Duration::from_millis(31);
        assert_eq!(line("create", "ann", s(341), &steps, Some(7)).unwrap(),
                   "\"create\" \"ann\": slow, 34.1 s (limit 7 s): waiting for the space lock 30.6 s, mkfs.btrfs 0.4 s, short steps 0.1 s, other 3.0 s");
    }

    #[test]
    fn a_sign_out_that_moves_the_folder_has_a_limit_of_its_own() {
        assert_eq!((limit("signout", false), limit("signout", true)), (Some(5), Some(GIVEN)));
    }

    #[test]
    fn a_name_cannot_forge_a_line() {
        let l = line("signin", "x\n<4>\"wipe\" \"ann\": slow\r\u{1b}[2J", s(60), &vec![], Some(5)).unwrap();
        assert!(!l.chars().any(char::is_control), "{l}");
        assert!(l.starts_with(r#""signin" "x\n<4>\"wipe\""#), "{l}");
    }
}
