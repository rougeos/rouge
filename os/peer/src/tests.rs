//! One test (or more) per row of the review table in os/docs/service.md,
//! each written against the fault as it was in the parked services (T113,
//! T144) and seen to fail on it before the rule was written (T213's log).

use super::*;
use crate::rule::{cgroup_path, classify};
use std::cell::RefCell;
use std::collections::HashMap;
use std::io::Write;
use std::os::unix::net::UnixStream;
use std::time::{Duration, Instant};

const APP: &str = "/user.slice/user-1000.slice/user@1000.service/app.slice/app-org.example.Editor-1.scope";
const OTHER: &str = "/user.slice/user-1001.slice/user@1001.service/app.slice/app-org.example.Other-2.scope";

/// A fake kernel: what each call answers, and a log of the calls.
struct Fake {
    infos: RefCell<Vec<io::Result<Info>>>,
    cgroup: io::Result<Vec<u8>>,
    ids: HashMap<String, u64>,
    calls: RefCell<Vec<String>>,
    max_asked: RefCell<Option<usize>>,
}

fn e(code: i32) -> io::Error {
    io::Error::from_raw_os_error(code)
}

impl Fake {
    fn new(infos: Vec<io::Result<Info>>, cgroup: &str) -> Fake {
        let ids = [(APP, 10u64), (OTHER, 11), ("/system.slice/foo.service", 12)].iter().map(|(p, i)| (p.to_string(), *i)).collect();
        Fake { infos: RefCell::new(infos), cgroup: Ok(format!("0::{cgroup}\n").into_bytes()), ids, calls: RefCell::default(), max_asked: RefCell::default() }
    }
}

impl Kernel for Fake {
    type Pidfd = ();
    fn info(&self, _: &()) -> io::Result<Info> {
        self.calls.borrow_mut().push("info".into());
        let mut v = self.infos.borrow_mut();
        if v.is_empty() {
            return Err(e(libc::ESRCH));
        }
        v.remove(0)
    }
    fn read_cgroup(&self, pid: i32, max: usize) -> io::Result<Vec<u8>> {
        self.calls.borrow_mut().push(format!("read /proc/{pid}/cgroup"));
        *self.max_asked.borrow_mut() = Some(max);
        match &self.cgroup {
            Ok(b) if b.len() > max => Err(io::Error::new(io::ErrorKind::InvalidData, "long")),
            Ok(b) => Ok(b.clone()),
            Err(x) => Err(e(x.raw_os_error().unwrap_or(libc::EIO))),
        }
    }
    fn cgroup_id(&self, path: &str) -> io::Result<u64> {
        self.calls.borrow_mut().push(format!("id {path}"));
        self.ids.get(path).copied().ok_or_else(|| e(libc::ENOENT))
    }
}

fn cred(uid: u32) -> io::Result<Cred> {
    Ok(Cred { uid, pid: 4242 })
}

fn info(pid: i32, euid: u32, id: u64) -> io::Result<Info> {
    Ok(Info { pid, euid, cgroup_id: id })
}

// The baseline: a user's own process is the user.
#[test]
fn a_users_process_is_the_user() {
    let k = Fake::new(vec![info(4242, 1000, 10), info(4242, 1000, 10)], APP);
    let c = decide(&k, cred(1000), Ok(())).unwrap();
    assert_eq!((c.uid(), c.class()), (1000, "user"));
}

// Row 1. A process number reused before it is named (T113, Astra 6.3): the
// parked service read /proc/PID by number and named whatever it found. Here
// the caller has ended and its number now belongs to another user's process:
// the cgroup read by number is that process's.
#[test]
fn row1_a_reused_number_is_refused() {
    let mut k = Fake::new(vec![info(4242, 1000, 10)], APP);
    k.cgroup = Ok(format!("0::{OTHER}\n").into_bytes());
    let r = decide(&k, cred(1000), Ok(()));
    assert!(r.is_err(), "{r:?}");
}

// Row 1, the second guard alone: the group read is the right one, but the
// process ended in between (its pidfd says so).
#[test]
fn row1_a_caller_that_ended_during_the_check_is_refused() {
    let k = Fake::new(vec![info(4242, 1000, 10)], APP);
    assert!(decide(&k, cred(1000), Ok(())).is_err());
}

// Row 2. A check that fell back to the process number (T113, Gemini): when
// the kernel gives no pidfd, the parked service used SO_PEERCRED's PID.
#[test]
fn row2_no_pidfd_means_refused() {
    let k = Fake::new(vec![info(4242, 1000, 10), info(4242, 1000, 10)], APP);
    let r = decide(&k, cred(1000), Err::<(), _>(e(libc::ENOPROTOOPT)));
    assert!(r.is_err(), "{r:?}");
}

// Row 3. A file planted by the caller opened before the caller was checked
// (T113, Gemini: .flatpak-info under the caller's root, as root). Here:
// nothing of the caller's is read before its credentials and pidfd are
// checked, and nothing but its cgroup line and the group's ID ever is.
#[test]
fn row3_nothing_is_read_before_the_check_nor_under_the_callers_root() {
    let k = Fake::new(vec![info(4242, 1000, 10), info(4242, 1000, 10)], APP);
    let _ = decide(&k, cred(1000), Err::<(), _>(e(libc::ENOPROTOOPT)));
    assert!(k.calls.borrow().is_empty(), "{:?}", k.calls.borrow());
    let _ = decide(&k, Err(e(libc::ENOTCONN)), Ok(()));
    assert!(k.calls.borrow().is_empty(), "{:?}", k.calls.borrow());
    let fp = "/user.slice/user-1000.slice/user@1000.service/app.slice/app-flatpak-org.example.Editor-77.scope";
    let mut k = Fake::new(vec![info(4242, 1000, 13), info(4242, 1000, 13)], fp);
    k.ids.insert(fp.into(), 13);
    let c = decide(&k, cred(1000), Ok(())).unwrap();
    assert!(c.kind() == &Kind::User { sandbox: Sandbox::Flatpak { app_id: "org.example.Editor".into() } });
    let calls = k.calls.borrow();
    assert!(calls.iter().all(|c| c == "info" || c == "read /proc/4242/cgroup" || c.starts_with("id /")), "{calls:?}");
}

// Row 4. Unbounded reads (T113 and T144, Gemini).
#[test]
fn row4_a_long_cgroup_is_refused() {
    let mut k = Fake::new(vec![info(4242, 1000, 10), info(4242, 1000, 10)], APP);
    k.cgroup = Ok(vec![b'x'; CGROUP_MAX + 1]);
    assert!(decide(&k, cred(1000), Ok(())).is_err());
    // The read itself is bounded: the kernel side is asked for no more.
    assert_eq!(*k.max_asked.borrow(), Some(CGROUP_MAX));
}

#[test]
fn row4_a_message_over_the_bound_is_refused_without_reading_on() {
    let (mut a, mut b) = UnixStream::pair().unwrap();
    let w = std::thread::spawn(move || {
        let _ = a.write_all(&vec![b'a'; 1 << 20]);
    });
    assert_eq!(read_message(&mut b, 64 << 10, Duration::from_secs(5)), Err(ReadError::TooLong));
    drop(b);
    w.join().unwrap();
}

// A caller sending a byte at a time: a time per read would never expire.
#[test]
fn row4_a_slow_message_times_out_as_a_whole() {
    let (mut a, mut b) = UnixStream::pair().unwrap();
    let w = std::thread::spawn(move || {
        for _ in 0..40 {
            if a.write_all(b"x").is_err() {
                break;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
    });
    let t = Instant::now();
    assert_eq!(read_message(&mut b, 64 << 10, Duration::from_millis(300)), Err(ReadError::Timeout));
    assert!(t.elapsed() < Duration::from_millis(1000), "{:?}", t.elapsed());
    drop(b);
    w.join().unwrap();
}

#[test]
fn a_message_reads_up_to_its_nul() {
    let (mut a, mut b) = UnixStream::pair().unwrap();
    a.write_all(b"{\"method\":\"x\"}\0").unwrap();
    assert_eq!(read_message(&mut b, 64, Duration::from_secs(1)).unwrap(), b"{\"method\":\"x\"}");
}

// Row 5. A failed lookup reported as "nothing" (T113, both reviewers): an
// error must be a refusal, never an answer.
#[test]
fn row5_a_failed_lookup_is_a_refusal() {
    let mut k = Fake::new(vec![info(4242, 1000, 10), info(4242, 1000, 10)], APP);
    k.cgroup = Err(e(libc::EACCES));
    assert!(decide(&k, cred(1000), Ok(())).is_err());
    let mut k = Fake::new(vec![info(4242, 1000, 10), info(4242, 1000, 10)], APP);
    k.cgroup = Ok(b"1:name=systemd:/\n".to_vec());
    assert!(decide(&k, cred(1000), Ok(())).is_err());
    let k = Fake::new(vec![Err(e(libc::ENOTTY))], APP);
    assert!(decide(&k, cred(1000), Ok(())).is_err());
    assert!(classify("/", 1000).is_err());
    assert!(classify("/something.slice/x.service", 1000).is_err());
}

// Row 6. A slot held before the peer was checked (T144, Gemini): a slot
// needs a Caller, which only the check makes (the compile_fail example on
// Caller); and the caps hold, root apart.
#[test]
fn row6_slots_are_per_checked_caller_and_capped() {
    let k = |uid| Fake::new(vec![info(4242, uid, 10), info(4242, uid, 10)], APP);
    let u = decide(&k(1000), cred(1000), Ok(())).unwrap();
    let s = Slots::new(2, 3);
    let a = s.take(&u).unwrap();
    let _b = s.take(&u).unwrap();
    assert!(s.take(&u).is_none());
    drop(a);
    assert!(s.take(&u).is_some());
}

// Row 7. A suffix match where an exact app id was meant (T144, Gemini).
#[test]
fn row7_app_ids_are_compared_whole() {
    let p = |id: &str| format!("/user.slice/user-1000.slice/user@1000.service/app.slice/app-flatpak-{id}-3.scope");
    let Kind::User { sandbox } = classify(&p("evil.org.rouge.Files"), 1000).unwrap() else { panic!() };
    assert!(!sandbox.is_app("org.rouge.Files"));
    let Kind::User { sandbox } = classify(&p("org.rouge.Files.Evil"), 1000).unwrap() else { panic!() };
    assert!(!sandbox.is_app("org.rouge.Files"));
    let Kind::User { sandbox } = classify(&p("org.rouge.Files"), 1000).unwrap() else { panic!() };
    assert!(sandbox.is_app("org.rouge.Files"));
    assert!(classify(&p("not-an-id"), 1000).is_err());
}

// Row 8, found in T213: any unsandboxed process of a user can move itself
// into session.slice or into a scope named after an app. The parked rule
// gave those "desktop" and "system app" rights. Here they are the user, and
// nothing names them.
#[test]
fn row8_a_forged_scope_or_session_gains_nothing() {
    let base = "/user.slice/user-1000.slice/user@1000.service";
    for p in [
        format!("{base}/session.slice/fake-shell.scope"),
        format!("{base}/app.slice/app-org.rouge.Settings-9.scope"),
        format!("{base}/app.slice/app-rouge-org.rouge.Files-a.scope"),
        "/user.slice/user-1000.slice/session-3.scope".to_string(),
    ] {
        assert_eq!(classify(&p, 1000), Ok(Kind::User { sandbox: Sandbox::None }), "{p}");
    }
    // A Flatpak name only takes away: the caller is then a sandbox.
    let fp = format!("{base}/session.slice/app-flatpak-org.rouge.Settings-1.scope");
    assert!(matches!(classify(&fp, 1000), Ok(Kind::User { sandbox: Sandbox::Flatpak { .. } })));
}

// The other refusals the rule makes.
#[test]
fn other_places_and_mismatches() {
    assert!(classify("/machine.slice/libpod-abc.scope", 0).is_err());
    assert!(classify("/user.slice/user-1000.slice/user@1000.service/app.slice/x/machine.slice/y.scope", 1000).is_err());
    assert!(classify(OTHER, 1000).is_err());
    assert_eq!(classify(OTHER, 0), Ok(Kind::Root));
    assert!(classify("/user.slice/user-1001.slice/user@1001.service/app.slice/app-flatpak-org.a.B-1.scope", 1000).is_err());
    assert_eq!(classify("/system.slice/foo.service", 0), Ok(Kind::Root));
    assert_eq!(classify("/system.slice/x.slice/foo.service", 965), Ok(Kind::System { unit: "foo.service".into() }));
    assert_eq!(classify("/init.scope", 0), Ok(Kind::Root));
    assert!(classify("/init.scope", 1000).is_err());
    assert!(cgroup_path(b"0::/a/../b\n").is_none());
    // The user ID changed after connect; the group changed while read.
    let k = Fake::new(vec![info(4242, 0, 10), info(4242, 0, 10)], APP);
    assert!(decide(&k, cred(1000), Ok(())).is_err());
    let k = Fake::new(vec![info(4242, 1000, 99), info(4242, 1000, 99)], APP);
    assert!(decide(&k, cred(1000), Ok(())).is_err());
    let k = Fake::new(vec![info(4242, 1000, 10), info(4242, 1000, 12)], APP);
    assert!(decide(&k, cred(1000), Ok(())).is_err());
    let k = Fake::new(vec![info(0, 1000, 10), info(0, 1000, 10)], APP);
    assert!(decide(&k, cred(1000), Ok(())).is_err());
}

// The real kernel, on a socket pair in this process: a pidfd, our own
// group, and the answer is about us.
#[test]
fn the_real_kernel_answers_for_this_process() {
    use std::os::fd::AsFd;
    let (a, _b) = UnixStream::pair().unwrap();
    let r = caller(a.as_fd());
    let uid = unsafe { libc::geteuid() };
    match r {
        Ok(c) => assert_eq!(c.uid(), uid),
        // Outside a systemd machine (a build sandbox), the group may be one
        // no rule knows: still a refusal, never an answer.
        Err(e) => eprintln!("real kernel: {e}"),
    }
}
