//! One test (or more) per row of the review table in os/docs/service.md,
//! each written against the fault as it was in the parked services (T113,
//! T144) and seen to fail on it before the rule was written (T213's log).

use super::*;
use crate::rule::{cgroup_path, classify, has_flatpak_mark};
use std::cell::RefCell;
use std::collections::HashMap;
use std::io::Write;
use std::os::unix::net::UnixStream;
use std::time::{Duration, Instant};

const APP: &str = "/user.slice/user-1000.slice/user@1000.service/app.slice/app-org.example.Editor-1.scope";
const OTHER: &str = "/user.slice/user-1001.slice/user@1001.service/app.slice/app-org.example.Other-2.scope";

/// Mount lists as the kernel writes them: outside a sandbox, and inside one
/// (Flatpak binds a file of its own over `/.flatpak-info`).
const HOST_MOUNTS: &str = "28 1 0:27 / / ro,relatime shared:1 - overlay composefs ro\n41 28 0:36 / /tmp rw,nosuid shared:19 - tmpfs tmpfs rw\n";
const BOXED_MOUNTS: &str = "600 512 0:71 /newroot / rw,nosuid,nodev,relatime - tmpfs tmpfs rw,uid=1000\n\
    611 600 0:71 /bindfileK2XW02 /.flatpak-info ro,nosuid,nodev,relatime - tmpfs tmpfs rw,uid=1000\n";

/// A fake kernel: what each call answers, and a log of the calls.
struct Fake {
    infos: RefCell<Vec<io::Result<Info>>>,
    cgroup: io::Result<Vec<u8>>,
    ids: HashMap<String, u64>,
    mounts: io::Result<Vec<u8>>,
    info_file: Option<Vec<u8>>,
    calls: RefCell<Vec<String>>,
    max_asked: RefCell<Option<usize>>,
}

fn e(code: i32) -> io::Error {
    io::Error::from_raw_os_error(code)
}

impl Fake {
    fn new(infos: Vec<io::Result<Info>>, cgroup: &str) -> Fake {
        let ids = [(APP, 10u64), (OTHER, 11), ("/system.slice/foo.service", 12)].iter().map(|(p, i)| (p.to_string(), *i)).collect();
        Fake { infos: RefCell::new(infos), cgroup: Ok(format!("0::{cgroup}\n").into_bytes()), ids, mounts: Ok(HOST_MOUNTS.into()), info_file: None, calls: RefCell::default(), max_asked: RefCell::default() }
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
    fn read_mounts(&self, pid: i32, max: usize) -> io::Result<Vec<u8>> {
        self.calls.borrow_mut().push(format!("read /proc/{pid}/mountinfo"));
        *self.max_asked.borrow_mut() = Some(max);
        match &self.mounts {
            Ok(b) if b.len() > max => Err(io::Error::new(io::ErrorKind::InvalidData, "long")),
            Ok(b) => Ok(b.clone()),
            Err(x) => Err(e(x.raw_os_error().unwrap_or(libc::EIO))),
        }
    }
    fn read_info(&self, _: i32, _: usize) -> io::Result<Vec<u8>> {
        self.info_file.clone().ok_or_else(|| e(libc::ENOENT))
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

// A process of which only the number is told (polkit's caller): both signs, as
// for one that connected.
#[test]
fn a_process_by_its_number_has_both_signs_checked() {
    let k = |mounts: &str| {
        let mut k = Fake::new((0..6).map(|_| info(4242, 1000, 10)).collect(), APP);
        k.mounts = Ok(mounts.into());
        k
    };
    let c = crate::of_pidfd(&k("22 29 0:21 / /proc rw - proc proc rw\n"), Ok(()), Ok(())).unwrap();
    assert_eq!((c.uid(), c.class()), (1000, "user"));
    // A sandbox's mounts and no app's scope: refused, never "no sandbox".
    let r = crate::of_pidfd(&k("22 29 0:21 / /.flatpak-info rw - tmpfs tmpfs rw\n"), Ok(()), Ok(())).unwrap_err();
    assert_eq!(r.reason(), "in an app's sandbox and in no app's scope");
    // Ended before it was looked at.
    assert!(crate::of_pidfd(&Fake::new(vec![], APP), Ok(()), Ok(())).is_err());
}

// What polkit names for a sandboxed app is its bus proxy: in the app's scope,
// with the app's file in its root and no mount. Taken for a process named by
// number alone, and only where the file names the scope's app.
#[test]
fn an_apps_bus_proxy_is_the_app_when_named_by_number() {
    const SCOPE: &str = "/user.slice/user-1000.slice/user@1000.service/app.slice/app-flatpak-org.example.Editor-7.scope";
    let k = |file: Option<&str>| {
        let mut k = Fake::new((0..8).map(|_| info(4242, 1000, 10)).collect(), SCOPE);
        k.ids.insert(SCOPE.into(), 10);
        k.info_file = file.map(Into::into);
        k
    };
    let its = "[Application]\nname=org.example.Editor\nruntime=x\n\n[Instance]\n";
    let c = crate::of_pidfd(&k(Some(its)), Ok(()), Ok(())).unwrap();
    assert_eq!(c.class(), "sandbox");
    // A socket's caller is judged as before.
    assert!(crate::confirm(&k(Some(its)), Ok(()), &c).is_err());
    for other in [None, Some(""), Some("name=org.example.Editor\n"), Some("[Application]\nname=org.example.Other\n"),
                  Some("[Application]\nruntime=x\n[Instance]\nname=org.example.Editor\n")] {
        let r = crate::of_pidfd(&k(other), Ok(()), Ok(())).unwrap_err();
        assert_eq!(r.reason(), "in an app's scope and in no app's sandbox", "{other:?}");
    }
}

// Row 1. A process number reused before it is named (T113, Astra 6.3): the
// parked service read /proc/PID by number and named whatever it found. Here
// the caller has ended and its number now belongs to another user's process:
// the cgroup read by number is that process's.
#[test]
fn row1_a_reused_number_is_refused() {
    // Only the cgroup read by number differs: the pidfd still answers, and
    // the second answer would match the first.
    let mut k = Fake::new(vec![info(4242, 1000, 10), info(4242, 1000, 10)], APP);
    k.cgroup = Ok(format!("0::{OTHER}\n").into_bytes());
    let r = decide(&k, cred(1000), Ok(()));
    assert_eq!(r.unwrap_err().reason(), "the caller's control group changed while it was read");
}

// Row 1, the second guard alone: the group read is the right one, but the
// process ended in between (its pidfd says so).
#[test]
fn row1_a_caller_that_ended_during_the_check_is_refused() {
    let k = Fake::new(vec![info(4242, 1000, 10), Err(e(libc::ESRCH))], APP);
    let r = decide(&k, cred(1000), Ok(())).unwrap_err();
    assert!(r.reason().starts_with("could not repeat the caller check"), "{r}");
}

// Astra C9: the second query's own error is kept, not replaced by a guess.
#[test]
fn the_second_querys_error_is_kept() {
    let k = Fake::new(vec![info(4242, 1000, 10), Err(e(libc::ENOTTY))], APP);
    let r = decide(&k, cred(1000), Ok(())).unwrap_err();
    assert!(r.reason().contains(&e(libc::ENOTTY).to_string()), "{r}");
}

// Neon D3: the kernel's "no user" is never a user, even in a slice of
// that number. Nor is the overflow user, which a service in a user namespace
// sees in the place of root and of every other account: not as a user, and
// not as a system unit.
#[test]
fn the_overflow_uid_is_refused() {
    for uid in [u32::MAX, 65534] {
        for p in [format!("/user.slice/user-{uid}.slice/user@{uid}.service/app.slice/x.scope"), "/system.slice/foo.service".into()] {
            let mut k = Fake::new(vec![info(4242, uid, 20), info(4242, uid, 20)], &p);
            k.ids.insert(p.clone(), 20);
            assert_eq!(decide(&k, cred(uid), Ok(())).unwrap_err().reason(), "the peer has no user ID", "{uid} {p}");
        }
    }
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
    // The whole sequence, in order: what the fake sees is every call the
    // check makes to the kernel (it cannot see a call made around it).
    assert_eq!(*k.calls.borrow(), vec!["info".to_string(), "read /proc/4242/cgroup".into(), format!("id {fp}"), "info".into()]);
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
    let times_out = |read: &dyn Fn(&mut UnixStream) -> Option<ReadError>| {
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
        assert_eq!(read(&mut b), Some(ReadError::Timeout));
        assert!(t.elapsed() < Duration::from_millis(1000), "{:?}", t.elapsed());
        drop(b);
        w.join().unwrap();
    };
    times_out(&|b| read_message(b, 64 << 10, Duration::from_millis(300)).err());
    times_out(&|b| read_secret(b, 64 << 10, Duration::from_millis(300)).err());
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

fn caller_of(uid: u32) -> Caller {
    Caller { uid, kind: if uid == 0 { Kind::Root } else { Kind::User { sandbox: Sandbox::None } } }
}

// Row 6, the total: users together hold at most `total`; root is not
// counted in it and is held to `per_uid` of its own.
#[test]
fn row6_the_total_and_root() {
    let s = Slots::new(4, 3);
    let held: Vec<_> = [1000, 1001, 1002].iter().map(|u| s.take(&caller_of(*u)).unwrap()).collect();
    assert!(s.take(&caller_of(1003)).is_none(), "a fourth user over the total");
    assert!(s.take(&caller_of(1000)).is_none(), "a user with room of its own, over the total");
    let roots: Vec<_> = (0..4).map(|_| s.take(&caller_of(0)).expect("root is not counted in the total")).collect();
    assert!(s.take(&caller_of(0)).is_none(), "root is held to per_uid");
    drop(held);
    assert!(s.take(&caller_of(1003)).is_some(), "root's slots do not count against users");
    drop(roots);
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
// group, and the answer is about us. Outside a systemd machine the check
// ends in exactly one known refusal, after every call before it answered;
// any other refusal means a call is broken, and fails the test (Neon C8):
// - BuildStream's sandbox has no /sys/fs/cgroup: credentials, pidfd,
//   PIDFD_GET_INFO and /proc answer, and the group's lookup does not;
// - a Linux machine without systemd's groups (a build machine): every call
//   answers, twice for PIDFD_GET_INFO, and no rule knows the group.
#[test]
fn the_real_kernel_answers_for_this_process() {
    use std::os::fd::AsFd;
    let (a, _b) = UnixStream::pair().unwrap();
    let r = caller(a.as_fd());
    let uid = unsafe { libc::geteuid() };
    match r {
        Ok(c) => assert_eq!(c.uid(), uid),
        Err(e) if !std::path::Path::new("/sys/fs/cgroup").exists() => {
            assert!(e.reason().starts_with("the caller's control group could not be looked up"), "real kernel, no /sys/fs/cgroup: {e}")
        }
        Err(e) => assert_eq!(e.reason(), "a control group no rule knows", "real kernel: {e}"),
    }
}

// Neon C2, seen on our image: Flatpak escapes '-' in the id as \x2d.
#[test]
fn a_flatpak_id_with_a_hyphen_as_flatpak_writes_it() {
    let p = r"/user.slice/user-1000.slice/user@1000.service/app.slice/app-flatpak-org.rouge.Test.Hy\x2dPhen-1208778736.scope";
    let Kind::User { sandbox } = classify(p, 1000).unwrap() else { panic!() };
    assert!(sandbox.is_app("org.rouge.Test.Hy-Phen"), "{sandbox:?}");
    // A malformed escape, or one that decodes to what no id may hold, is a
    // refusal (never "not a sandbox").
    for bad in [r"Hy\x2Dphen", r"Hy\x2", r"Hy\x2fPhen", r"Hy\y2dPhen"] {
        let p = format!("/user.slice/user-1000.slice/user@1000.service/app.slice/app-flatpak-org.rouge.{bad}-1.scope");
        assert!(classify(&p, 1000).is_err(), "{p}");
    }
}

// Astra and Neon: one newline is the end of the line; nothing else is
// taken off.
#[test]
fn the_cgroup_line_loses_its_newline_only() {
    assert_eq!(cgroup_path(b"0::/a/b.scope \n"), Some("/a/b.scope "));
    assert_eq!(cgroup_path(b"0::/a/b.scope\n"), Some("/a/b.scope"));
    assert_eq!(cgroup_path(b"0::/a/b.scope"), Some("/a/b.scope"));
}

// Framing, both directions, at the edges.
#[test]
fn framing_edges() {
    let (mut a, mut b) = UnixStream::pair().unwrap();
    write_message(&mut a, b"", Duration::from_secs(1)).unwrap();
    assert_eq!(read_message(&mut b, 4, Duration::from_secs(1)).unwrap(), b"");
    write_message(&mut a, b"abcd", Duration::from_secs(1)).unwrap();
    assert_eq!(read_message(&mut b, 4, Duration::from_secs(1)).unwrap(), b"abcd", "exactly max");
    write_message(&mut a, b"abcde", Duration::from_secs(1)).unwrap();
    assert_eq!(read_message(&mut b, 4, Duration::from_secs(1)), Err(ReadError::TooLong), "max + 1");
    drop(b);
    let (mut a, mut b) = UnixStream::pair().unwrap();
    a.write_all(b"abc").unwrap();
    drop(a);
    assert_eq!(read_message(&mut b, 64, Duration::from_secs(1)), Err(ReadError::Closed));
    // The bytes written are the message and one NUL.
    let (mut a, mut b) = UnixStream::pair().unwrap();
    write_message(&mut a, b"xy", Duration::from_secs(1)).unwrap();
    drop(a);
    let mut got = Vec::new();
    std::io::Read::read_to_end(&mut b, &mut got).unwrap();
    assert_eq!(got, b"xy\0");
}

// Neon C5: no overflow on extreme bounds or times.
#[test]
fn extreme_bounds_and_times_do_not_overflow() {
    let (mut a, mut b) = UnixStream::pair().unwrap();
    a.write_all(b"ab\0cd\0").unwrap();
    assert_eq!(read_message(&mut b, usize::MAX, Duration::from_secs(1)).unwrap(), b"ab");
    let (mut a, mut b) = UnixStream::pair().unwrap();
    a.write_all(b"ab\0").unwrap();
    assert_eq!(read_message(&mut b, 64, Duration::MAX).unwrap(), b"ab");
    write_message(&mut a, b"z", Duration::MAX).unwrap();
}

// Neon S2: a reader that takes a little at a time does not hold a write
// past its time.
#[test]
fn a_slow_reader_times_out_the_write_as_a_whole() {
    let (mut a, mut b) = UnixStream::pair().unwrap();
    let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let st = stop.clone();
    let reader = std::thread::spawn(move || {
        // A little at a time, each before a per-write timeout would expire:
        // a timeout per write never fires, one for the message does.
        let mut some = vec![0u8; 64 << 10];
        while !st.load(std::sync::atomic::Ordering::Relaxed) {
            if std::io::Read::read(&mut b, &mut some).unwrap_or(0) == 0 {
                break;
            }
            std::thread::sleep(Duration::from_millis(150));
        }
    });
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let t = Instant::now();
        let r = write_message(&mut a, &vec![b'a'; 4 << 20], Duration::from_millis(300));
        let _ = tx.send((r.map_err(|e| e.kind()), t.elapsed()));
    });
    let got = rx.recv_timeout(Duration::from_secs(5));
    stop.store(true, std::sync::atomic::Ordering::Relaxed);
    let (r, took) = got.expect("the write was still going after 5 s");
    assert_eq!(r, Err(std::io::ErrorKind::TimedOut));
    assert!(took < Duration::from_millis(1500), "{took:?}");
    // The writer has returned and closed its end: the reader ends too.
    reader.join().unwrap();
}

// Astra F3: the deadline is looked at again once poll says the socket is
// ready; a send after it is not made. The clock here moves past the end
// between the look before poll and the send.
#[test]
fn the_write_deadline_is_checked_after_poll() {
    use std::sync::atomic::{AtomicU32, Ordering};
    static CALLS: AtomicU32 = AtomicU32::new(0);
    static BASE: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
    fn clock() -> Instant {
        let b = *BASE.get_or_init(Instant::now);
        // The deadline's start and the look before poll see the start; every
        // later look is a second on.
        if CALLS.fetch_add(1, Ordering::SeqCst) < 2 { b } else { b + Duration::from_secs(1) }
    }
    let (mut a, mut b) = UnixStream::pair().unwrap();
    let d = crate::wire::Deadline::by_clock(Duration::from_millis(100), clock);
    let r = crate::wire::write_message_by(&mut a, b"late", &d);
    assert_eq!(r.map_err(|e| e.kind()), Err(std::io::ErrorKind::TimedOut));
    b.set_nonblocking(true).unwrap();
    let mut got = [0u8; 8];
    assert!(std::io::Read::read(&mut b, &mut got).is_err(), "nothing was sent");
}

// The accept path (os/docs/service.md, "Who is calling"; Neon S1, S6 and
// the notes on the activated socket).
mod accept {
    use super::*;
    use crate::serve::{on_accept_error, serve_with, take_activated, Counts, Next};
    use std::os::fd::AsRawFd;
    use std::os::unix::net::UnixListener;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{mpsc, Arc, Mutex};

    fn listener() -> (UnixListener, std::path::PathBuf) {
        static N: AtomicUsize = AtomicUsize::new(0);
        let p = std::env::temp_dir().join(format!("rouge-peer-test-{}-{}.sock", std::process::id(), N.fetch_add(1, Ordering::Relaxed)));
        let _ = std::fs::remove_file(&p);
        (UnixListener::bind(&p).unwrap(), p)
    }

    /// Runs the loop on its own thread; the check answers with the next
    /// user ID of `uids` (0 is root, None refuses).
    fn run(uids: Vec<Option<u32>>, slots: Slots, refusal: Vec<u8>, handle: impl Fn(UnixStream, Caller) + Send + Sync + 'static) -> (std::path::PathBuf, Arc<Counts>, Arc<Mutex<Vec<std::thread::ThreadId>>>) {
        let (l, p) = listener();
        let counts = Arc::new(Counts::default());
        let checked_on = Arc::new(Mutex::new(Vec::new()));
        let (c2, k2) = (counts.clone(), checked_on.clone());
        std::thread::spawn(move || {
            let q = Mutex::new(std::collections::VecDeque::from(uids));
            let check = |_: std::os::fd::BorrowedFd<'_>| {
                k2.lock().unwrap().push(std::thread::current().id());
                match q.lock().unwrap().pop_front().flatten() {
                    Some(u) => Ok(caller_of(u)),
                    None => Err(crate::refuse("test")),
                }
            };
            serve_with(&l, &slots, refusal, check, handle, &c2)
        });
        (p, counts, checked_on)
    }

    // S1: fifty connections of one user, held open, then root. The check
    // and the slot come first, on the accepting thread: the user gets
    // per_uid threads, the rest are closed at once, and root is served.
    #[test]
    fn a_flood_of_one_user_does_not_lock_root_out() {
        let mut uids = vec![Some(1000); 50];
        uids.push(Some(0));
        let (tx, rx) = mpsc::channel();
        let tx = Mutex::new(tx);
        let handler_threads = Arc::new(Mutex::new(Vec::new()));
        let ht = handler_threads.clone();
        let (p, counts, checked_on) = run(uids, Slots::new(4, 32), b"no".to_vec(), move |mut s, c| {
            ht.lock().unwrap().push(std::thread::current().id());
            if c.uid() == 0 {
                tx.lock().unwrap().send(()).unwrap();
                return;
            }
            // Held until the client closes.
            let mut sink = Vec::new();
            let _ = std::io::Read::read_to_end(&mut s, &mut sink);
        });
        let mut held = Vec::new();
        let mut closed_at_once = 0;
        for _ in 0..50 {
            let mut c = UnixStream::connect(&p).unwrap();
            c.set_read_timeout(Some(Duration::from_millis(200))).unwrap();
            let mut one = [0u8; 1];
            match std::io::Read::read(&mut c, &mut one) {
                Ok(0) => closed_at_once += 1,
                _ => held.push(c),
            }
        }
        let _root = UnixStream::connect(&p).unwrap();
        rx.recv_timeout(Duration::from_secs(2)).expect("root was not served");
        assert_eq!((held.len(), closed_at_once), (4, 46));
        // Astra F7: what the handlers did is read from the handlers (each
        // one says so before anything else), not from a count the
        // accepting thread makes after the fact.
        let started = |ht: &Mutex<Vec<std::thread::ThreadId>>| ht.lock().unwrap().len();
        let t = Instant::now();
        while started(&handler_threads) < 5 && t.elapsed() < Duration::from_secs(2) {
            std::thread::sleep(Duration::from_millis(10));
        }
        std::thread::sleep(Duration::from_millis(100));
        assert_eq!(started(&handler_threads), 5, "a handler for each slot, none for the others");
        assert!(counts.spawned.load(Ordering::Relaxed) <= 4 + 32, "{}", counts.spawned.load(Ordering::Relaxed));
        // Every check ran on one thread, and no handler ran on it.
        let checked = checked_on.lock().unwrap();
        assert_eq!(checked.len(), 51);
        assert!(checked.iter().all(|t| *t == checked[0]), "a check ran off the accepting thread");
        assert!(handler_threads.lock().unwrap().iter().all(|t| *t != checked[0]));
        drop(held);
        let _ = std::fs::remove_file(&p);
    }

    // Neon 1: connections opened and closed as fast as one user can do it
    // make no new thread: the threads that serve callers are made once, as
    // many as the slots, so the task count has a fixed bound however fast
    // they come and go. Root still gets in.
    #[test]
    fn churn_makes_no_new_threads() {
        let mut uids = vec![Some(1000); 300];
        uids.push(Some(0));
        let (tx, rx) = mpsc::channel();
        let tx = Mutex::new(tx);
        let (p, counts, _) = run(uids, Slots::new(4, 8), b"no".to_vec(), move |_, c| {
            if c.uid() == 0 {
                tx.lock().unwrap().send(()).unwrap();
            }
        });
        for _ in 0..300 {
            drop(UnixStream::connect(&p).unwrap());
        }
        let _root = UnixStream::connect(&p).unwrap();
        rx.recv_timeout(Duration::from_secs(5)).expect("root was not served");
        assert!(counts.spawned.load(Ordering::Relaxed) <= 4 + 8, "{} threads made", counts.spawned.load(Ordering::Relaxed));
        let _ = std::fs::remove_file(&p);
    }

    // Neon 2: the accepting thread does not write a line for every refused
    // caller, or every caller over its limit: a few lines for hundreds.
    #[test]
    fn refusals_are_logged_sparingly() {
        let mut uids = vec![None; 250];
        uids.push(Some(1000));
        uids.extend(vec![Some(1000); 250]);
        uids.push(Some(0));
        let (tx, rx) = mpsc::channel();
        let tx = Mutex::new(tx);
        let (p, counts, _) = run(uids, Slots::new(1, 8), b"no".to_vec(), move |mut s, c| {
            if c.uid() == 0 {
                tx.lock().unwrap().send(()).unwrap();
                return;
            }
            let mut sink = Vec::new();
            let _ = std::io::Read::read_to_end(&mut s, &mut sink);
        });
        let mut keep = Vec::new();
        for _ in 0..501 {
            keep.push(UnixStream::connect(&p).unwrap());
        }
        let _root = UnixStream::connect(&p).unwrap();
        rx.recv_timeout(Duration::from_secs(5)).expect("root was not served");
        let n = counts.logged.load(Ordering::Relaxed);
        assert!(n <= 6, "{n} lines for 500 refused or over the limit");
        let _ = std::fs::remove_file(&p);
    }

    /// The macro takes nothing by a name that means something else where it is used.
    mod with_names_of_its_own {
        mod std {}
        #[test]
        fn a_line_is_written_all_the_same() {
            crate::log!("a line of {}", "the tests");
        }
    }

    // T1988: whoever reads the log can be gone. The line for a refused caller is
    // written on the accepting thread, which serves the next one all the same.
    // In a process of its own, whose log nobody reads.
    #[test]
    fn a_log_that_nobody_reads_does_not_end_the_loop() {
        const CHILD: &str = "ROUGE_PEER_TEST_LOG";
        if std::env::var_os(CHILD).is_none() {
            let (reader, writer) = std::io::pipe().unwrap();
            drop(reader);
            let ended = std::process::Command::new(std::env::current_exe().unwrap())
                .args(["--exact", "--nocapture", "tests::accept::a_log_that_nobody_reads_does_not_end_the_loop"])
                .env(CHILD, "1")
                .stderr(writer)
                .output()
                .unwrap();
            assert!(ended.status.success(), "{}", String::from_utf8_lossy(&ended.stdout));
            return;
        }
        let (tx, rx) = mpsc::channel();
        let tx = Mutex::new(tx);
        let (p, _, _) = run(vec![None, Some(1000)], Slots::new(4, 32), b"no".to_vec(), move |_, _| tx.lock().unwrap().send(()).unwrap());
        let _refused = UnixStream::connect(&p).unwrap();
        let _next = UnixStream::connect(&p).unwrap();
        let served = rx.recv_timeout(Duration::from_secs(5));
        let _ = std::fs::remove_file(&p);
        served.expect("the next caller was not served");
    }

    // A refusal is sent without waiting: a refused caller that never reads
    // does not hold the loop.
    #[test]
    fn a_refusal_never_waits_on_the_caller() {
        let (tx, rx) = mpsc::channel();
        let tx = Mutex::new(tx);
        let (p, _, _) = run(vec![None, Some(1000)], Slots::new(4, 32), vec![b'n'; 8 << 20], move |_, _| {
            tx.lock().unwrap().send(Instant::now()).unwrap();
        });
        let t = Instant::now();
        let _refused = UnixStream::connect(&p).unwrap();
        let _next = UnixStream::connect(&p).unwrap();
        let served = rx.recv_timeout(Duration::from_secs(5)).expect("the next caller was not served");
        assert!(served - t < Duration::from_millis(500), "{:?}", served - t);
        let _ = std::fs::remove_file(&p);
    }

    // S6: an accept that fails for good ends the loop, which returns the
    // error, instead of trying again for ever.
    #[test]
    fn a_failing_accept_ends_the_loop() {
        // A socket that is bound but not listening: accept says EINVAL.
        let fd = unsafe { libc::socket(libc::AF_UNIX, libc::SOCK_STREAM, 0) };
        assert!(fd >= 0);
        let l = unsafe { <UnixListener as std::os::fd::FromRawFd>::from_raw_fd(fd) };
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let e = serve_with(&l, &Slots::new(1, 1), Vec::new(), |_| Err(crate::refuse("x")), |_, _| {}, &Counts::default());
            let _ = tx.send(e.raw_os_error());
        });
        assert_eq!(rx.recv_timeout(Duration::from_secs(2)).expect("the loop went on"), Some(libc::EINVAL));
    }

    #[test]
    fn accept_errors_wait_or_stop() {
        let k = |c| on_accept_error(&e(c));
        assert_eq!(k(libc::EMFILE), Next::Wait);
        assert_eq!(k(libc::ENFILE), Next::Wait);
        assert_eq!(k(libc::ENOMEM), Next::Wait);
        assert_eq!(k(libc::ENOBUFS), Next::Wait);
        assert_eq!(k(libc::EAGAIN), Next::Wait);
        assert_eq!(k(libc::ECONNABORTED), Next::Again);
        assert_eq!(k(libc::EINTR), Next::Again);
        assert_eq!(k(libc::EBADF), Next::Stop);
        assert_eq!(k(libc::EINVAL), Next::Stop);
    }

    // The socket from systemd: close-on-exec, and the variables gone. (The
    // only test that touches LISTEN_*.)
    #[test]
    fn the_activated_socket_is_close_on_exec_and_the_variables_go() {
        let (l, p) = listener();
        let fd = l.as_raw_fd();
        unsafe { libc::fcntl(fd, libc::F_SETFD, 0) };
        std::mem::forget(l);
        std::env::set_var("LISTEN_PID", std::process::id().to_string());
        std::env::set_var("LISTEN_FDS", "1");
        std::env::set_var("LISTEN_FDNAMES", "x");
        let l = take_activated(fd).unwrap();
        assert_ne!(unsafe { libc::fcntl(l.as_raw_fd(), libc::F_GETFD) } & libc::FD_CLOEXEC, 0);
        for v in ["LISTEN_PID", "LISTEN_FDS", "LISTEN_FDNAMES"] {
            assert!(std::env::var_os(v).is_none(), "{v}");
        }
        // Without the variables, or for a descriptor that is not a
        // listening socket, it refuses.
        assert!(take_activated(fd).is_err());
        let (a, _b) = UnixStream::pair().unwrap();
        std::env::set_var("LISTEN_PID", std::process::id().to_string());
        std::env::set_var("LISTEN_FDS", "1");
        assert!(take_activated(a.as_raw_fd()).is_err());
        let _ = std::fs::remove_file(&p);
    }
}

// The state helpers (os/docs/service.md, "State and secrets"; Astra C1,
// C2, C4, C10; Neon C3).
mod state {
    use super::*;
    use crate::state::*;
    use std::path::PathBuf;

    fn dir() -> PathBuf {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static N: AtomicUsize = AtomicUsize::new(0);
        let d = std::env::temp_dir().join(format!("rouge-peer-state-{}-{}", std::process::id(), N.fetch_add(1, Ordering::Relaxed)));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir(&d).unwrap();
        d
    }

    fn names(d: &std::path::Path) -> Vec<String> {
        let mut v: Vec<_> = std::fs::read_dir(d).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
        v.sort();
        v
    }

    // C2 / Neon C3: making the secret fails part way (here, getting the
    // random bytes): nothing takes the secret's name, and the next start
    // makes it.
    #[test]
    fn an_interrupted_secret_is_made_again() {
        let d = dir();
        let r = crate::state::secret_with(&d, "secret", 32, |_| Err(e(libc::EIO)), |_| Ok(()));
        assert!(r.is_err());
        assert!(!d.join("secret").exists(), "{:?}", names(&d));
        let k = secret(&d, "secret", 32).unwrap();
        assert_eq!(k.len(), 32);
        assert_eq!(secret(&d, "secret", 32).unwrap(), k, "read back the same");
        assert_eq!(names(&d), vec!["secret"], "no temporary file left");
        // One already there of the wrong length is refused, not replaced.
        std::fs::write(d.join("short"), b"abc").unwrap();
        assert!(secret(&d, "short", 32).is_err());
        assert_eq!(std::fs::read(d.join("short")).unwrap(), b"abc");
    }

    // Astra F2, Neon 5: a start that finds the secret there (made by another
    // start a moment before, or by one whose folder sync failed) syncs the
    // folder itself before it uses it, and says so if that fails.
    #[test]
    fn a_start_that_finds_the_secret_syncs_the_folder() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        let d = dir();
        secret(&d, "secret", 32).unwrap();
        let synced = AtomicUsize::new(0);
        let k = crate::state::secret_with(&d, "secret", 32, |_| unreachable!(), |_| { synced.fetch_add(1, Ordering::Relaxed); Ok(()) }).unwrap();
        assert_eq!(k.len(), 32);
        assert_eq!(synced.load(Ordering::Relaxed), 1, "found, then synced");
        let r = crate::state::secret_with(&d, "secret", 32, |_| unreachable!(), |_| Err(e(libc::EIO)));
        assert!(r.is_err(), "a failed sync is not a secret");
        // The other start links its secret between this one's look and its
        // own link (the winner paused after its link): this one gets
        // AlreadyExists, and must sync too.
        let d = dir();
        let theirs = d.clone();
        let r = crate::state::secret_with(&d, "secret", 32, move |k| {
            k.fill(1);
            std::fs::write(theirs.join("secret"), [2u8; 32])
        }, |_| Err(e(libc::EIO)));
        assert!(r.is_err(), "took theirs without a sync: {r:?}");
        let r = crate::state::secret_with(&d, "secret", 32, |_| unreachable!(), |_| Ok(())).unwrap();
        assert_eq!(r, vec![2u8; 32], "theirs is the secret");
    }

    // Neon doubt 4: a name is one plain file name, nothing that leaves the
    // folder.
    #[test]
    fn a_name_is_one_file_in_the_folder() {
        let d = dir();
        for bad in ["", ".", "..", "a/b", "/etc/passwd", "../x", "a\0b"] {
            assert_eq!(secret(&d, &bad, 32).unwrap_err().kind(), std::io::ErrorKind::InvalidInput, "secret {bad:?}");
            assert_eq!(load(&d, &bad, 32).unwrap_err().kind(), std::io::ErrorKind::InvalidInput, "load {bad:?}");
            match save(&d, &bad, b"x", 32) {
                Err(SaveError::NotSaved(e)) if e.kind() == std::io::ErrorKind::InvalidInput => {}
                r => panic!("save {bad:?}: {r:?}"),
            }
        }
        assert!(names(&d).is_empty(), "{:?}", names(&d));
    }

    // Two starts at once: both end with the same secret.
    #[test]
    fn two_starts_at_once_share_one_secret() {
        for _ in 0..20 {
            let d = dir();
            let b = std::sync::Arc::new(std::sync::Barrier::new(4));
            let ts: Vec<_> = (0..4).map(|_| {
                let (d, b) = (d.clone(), b.clone());
                std::thread::spawn(move || { b.wait(); secret(&d, "secret", 32) })
            }).collect();
            let ks: Vec<_> = ts.into_iter().map(|t| t.join().unwrap().unwrap()).collect();
            assert!(ks.iter().all(|k| *k == ks[0]));
        }
    }

    // Two writers at once never share a temporary file.
    #[test]
    fn saves_at_once_do_not_collide() {
        let d = dir();
        let ts: Vec<_> = (0..4).map(|i| {
            let d = d.clone();
            std::thread::spawn(move || (0..100).map(|_| save(&d, "f", format!("{i}").as_bytes(), 16).map_err(|e| e.to_string())).collect::<Result<Vec<_>, _>>())
        }).collect();
        for t in ts {
            t.join().unwrap().unwrap();
        }
        assert_eq!(names(&d), vec!["f"]);
    }

    // C1: a failure after the new file took the name says so (Unsure), and
    // the file holds the new contents; a failure before leaves the old.
    #[test]
    fn a_save_says_whether_it_failed_before_or_after_the_rename() {
        let d = dir();
        save(&d, "f", b"old", 16).unwrap();
        let r = crate::state::save_with(&d, "f", b"new", 16, |_| Err(e(libc::EIO)));
        assert!(matches!(r, Err(SaveError::Unsure(_))), "{r:?}");
        assert_eq!(std::fs::read(d.join("f")).unwrap(), b"new");
        let r = save(&d.join("missing"), "f", b"x", 16);
        assert!(matches!(r, Err(SaveError::NotSaved(_))), "{r:?}");
    }

    // C4: one limit for the writer and the reader.
    #[test]
    fn the_writer_and_the_reader_share_one_limit() {
        let d = dir();
        save(&d, "f", b"0123456789", 10).unwrap();
        assert_eq!(load(&d, "f", 10).unwrap().unwrap(), b"0123456789");
        let r = save(&d, "f", b"0123456789a", 10);
        assert!(matches!(r, Err(SaveError::NotSaved(_))), "{r:?}");
        assert_eq!(std::fs::read(d.join("f")).unwrap(), b"0123456789", "nothing written");
        std::fs::write(d.join("g"), b"0123456789a").unwrap();
        assert_eq!(load(&d, "g", 10).unwrap_err().kind(), std::io::ErrorKind::InvalidData);
        assert!(load(&d, "none", 10).unwrap().is_none());
        std::os::unix::fs::symlink(d.join("f"), d.join("link")).unwrap();
        assert!(load(&d, "link", 10).is_err(), "no link followed");
    }

    // C10: one folder, absolute.
    #[test]
    fn the_state_folder_is_one_absolute_path() {
        use crate::state::state_dir_from as f;
        assert_eq!(f(Some("/var/lib/x".into())).unwrap(), PathBuf::from("/var/lib/x"));
        for bad in [None, Some(""), Some("var/lib/x"), Some("/var/lib/a:/var/lib/b")] {
            assert!(f(bad.map(Into::into)).is_err(), "{bad:?}");
        }
    }
}

// The second sign (T807). A caller is an app when its control group and its
// mounts both say so, the person's when neither does, and refused otherwise.
mod second_sign {
    use super::*;

    fn boxed() -> Caller {
        Caller { uid: 1000, kind: Kind::User { sandbox: Sandbox::Flatpak { app_id: "org.example.Editor".into() } } }
    }

    fn kernel(mounts: &str) -> Fake {
        let mut k = Fake::new(vec![info(4242, 1000, 10), info(4242, 1000, 10)], APP);
        k.mounts = Ok(mounts.into());
        k
    }

    #[test]
    fn both_signs_or_neither() {
        assert_eq!(confirm(&kernel(HOST_MOUNTS), Ok(()), &caller_of(1000)), Ok(()));
        assert_eq!(confirm(&kernel(BOXED_MOUNTS), Ok(()), &boxed()), Ok(()));
        let r = confirm(&kernel(BOXED_MOUNTS), Ok(()), &caller_of(1000)).unwrap_err();
        assert_eq!(r.reason(), "in an app's sandbox and in no app's scope");
        let r = confirm(&kernel(HOST_MOUNTS), Ok(()), &boxed()).unwrap_err();
        assert_eq!(r.reason(), "in an app's scope and in no app's sandbox");
        // Whoever it runs as.
        let system = Caller { uid: 850, kind: Kind::System { unit: "x.service".into() } };
        for c in [caller_of(0), system] {
            let k = |mounts: &str| {
                let mut k = Fake::new(vec![info(4242, c.uid, 10), info(4242, c.uid, 10)], APP);
                k.mounts = Ok(mounts.into());
                k
            };
            assert_eq!(confirm(&k(HOST_MOUNTS), Ok(()), &c), Ok(()));
            assert!(confirm(&k(BOXED_MOUNTS), Ok(()), &c).is_err());
        }
    }

    // As in the first check: no answer is a refusal, and so is a caller that
    // ended or changed while its mounts were read (its number may by then be
    // another process's).
    #[test]
    fn what_cannot_be_read_is_refused() {
        let me = caller_of(1000);
        assert!(confirm(&kernel(HOST_MOUNTS), Err::<(), _>(e(libc::ENOPROTOOPT)), &me).is_err());
        let mut k = kernel(HOST_MOUNTS);
        k.mounts = Err(e(libc::EACCES));
        assert!(confirm(&k, Ok(()), &me).is_err());
        assert!(confirm(&kernel(""), Ok(()), &me).is_err(), "a process with no mounts has ended");
        let mut k = kernel(HOST_MOUNTS);
        k.infos = RefCell::new(vec![info(4242, 1000, 10), Err(e(libc::ESRCH))]);
        assert!(confirm(&k, Ok(()), &me).is_err());
        let mut k = kernel(HOST_MOUNTS);
        k.infos = RefCell::new(vec![info(4242, 1000, 10), info(4242, 0, 10)]);
        assert!(confirm(&k, Ok(()), &me).is_err());
        let mut k = kernel(HOST_MOUNTS);
        k.infos = RefCell::new(vec![info(4242, 1001, 10), info(4242, 1001, 10)]);
        assert!(confirm(&k, Ok(()), &me).is_err(), "not the user the first check found");
        let mut k = kernel(HOST_MOUNTS);
        k.infos = RefCell::new(vec![info(0, 1000, 10), info(0, 1000, 10)]);
        assert!(confirm(&k, Ok(()), &me).is_err());
        // Bounded, and asked for no more than the bound.
        let k = kernel(&HOST_MOUNTS.repeat(MOUNTS_MAX / HOST_MOUNTS.len() + 1));
        assert!(confirm(&k, Ok(()), &me).is_err());
        assert_eq!(*k.max_asked.borrow(), Some(MOUNTS_MAX));
    }

    // The mark is the mount point itself, whole, and nothing that only
    // looks like it: a mount's root and its source can hold any text, and a
    // person can have a file of that name.
    #[test]
    fn the_mark_is_the_mount_point_alone() {
        let line = |root: &str, at: &str, source: &str| format!("28 1 0:27 / / ro - overlay o ro\n30 28 0:5 {root} {at} rw shared:2 - tmpfs {source} rw\n");
        assert_eq!(has_flatpak_mark(line("/x", "/.flatpak-info", "x").as_bytes()), Some(true));
        // As the kernel would write it, were a character of it escaped.
        assert_eq!(has_flatpak_mark(line("/x", r"/\056flatpak-info", "x").as_bytes()), Some(true));
        assert_eq!(has_flatpak_mark(line("/x", "/x", "/.flatpak-info").as_bytes()), Some(false), "the source alone");
        assert_eq!(has_flatpak_mark(line("/.flatpak-info", "/x", "x").as_bytes()), Some(false), "the root alone");
        for at in ["/home/a/user/.flatpak-info", "/.flatpak-info/x", r"/.flatpak-info\040x", r"/x\040/.flatpak-info", "/.flatpak-infos", r"/\134056flatpak-info"] {
            assert_eq!(has_flatpak_mark(line("/.flatpak-info", at, "/.flatpak-info").as_bytes()), Some(false), "{at}");
        }
        // Not text elsewhere (a file system's own name): still read.
        assert_eq!(has_flatpak_mark(b"28 1 0:27 / /\xff ro - x x x\n"), Some(false));
    }

    // A list that is not a whole one tells nothing, wherever it is cut.
    #[test]
    fn a_list_that_is_not_whole_tells_nothing() {
        for bad in ["", "\n", "28 1 0:27 /\n", "28 1 0:27 / /\n", "28 1 0:27 / / ro\n", "28 1 0:27 / / ro shared:1\n",
                    "28 1 0:27 / / ro - x x x\n\n30 28 0:5 / /x rw - x x x\n", "28 1 0:27 / /x\\04 ro - x x x\n", "28 1 0:27 / /x\\09a ro - x x x\n",
                    "28 1 0:27 / /x\\777 ro - x x x\n"] {
            assert_eq!(has_flatpak_mark(bad.as_bytes()), None, "{bad:?}");
        }
        assert_eq!(has_flatpak_mark(BOXED_MOUNTS.trim_end().as_bytes()), None, "cut in its last line");
        assert!(confirm(&kernel(BOXED_MOUNTS.trim_end()), Ok(()), &boxed()).is_err());
        assert!(confirm(&kernel(HOST_MOUNTS.trim_end()), Ok(()), &caller_of(1000)).is_err());
    }

    // The service's own loop: a caller whose second sign fails is sent the
    // refusal, and the handler never sees it.
    #[test]
    fn a_refused_second_sign_never_reaches_the_handler() {
        use std::io::Read;
        use std::sync::atomic::{AtomicUsize, Ordering};
        let handled = std::sync::Arc::new(AtomicUsize::new(0));
        let h = handled.clone();
        let handler = crate::serve::confirmed(
            b"no".to_vec(),
            |_, c| if c.uid() == 1000 { Err(refuse("x")) } else { Ok(()) },
            move |_, _| {
                h.fetch_add(1, Ordering::SeqCst);
            },
        );
        let (a, mut b) = UnixStream::pair().unwrap();
        handler(a, caller_of(1000));
        let mut got = Vec::new();
        b.read_to_end(&mut got).unwrap();
        assert_eq!((got.as_slice(), handled.load(Ordering::SeqCst)), (&b"no\0"[..], 0));
        let (a, _b) = UnixStream::pair().unwrap();
        handler(a, caller_of(1001));
        assert_eq!(handled.load(Ordering::SeqCst), 1);
    }

    // The real kernel, about this process: no app's sandbox.
    #[test]
    fn the_real_kernel_lists_this_process_mounts() {
        use std::os::fd::AsFd;
        let (a, _b) = UnixStream::pair().unwrap();
        let me = caller_of(unsafe { libc::geteuid() });
        assert_eq!(confirm(&sys::Real, sys::peer_pidfd(a.as_fd()), &me), Ok(()));
    }
}

pub(crate) mod secret {
    use super::*;
    use std::cell::Cell;
    use std::os::unix::fs::FileExt;

    const SOON: Duration = Duration::from_millis(50);

    /// A connection on which `parts` were sent; closed after them, or not.
    fn sent(parts: &[&[u8]], closed: bool) -> (Option<UnixStream>, UnixStream) {
        let (mut a, b) = UnixStream::pair().unwrap();
        parts.iter().for_each(|p| a.write_all(p).unwrap());
        (Some(a).filter(|_| !closed), b)
    }

    #[test]
    fn it_is_read_as_any_other_message() {
        for (parts, closed) in [
            (&[&b"\0"[..]][..], false),
            (&[b"abcd\0"], false),
            (&[b"ab", b"cd\0"], false),
            (&[b"ab\0cd\0"], true),
            (&[b"abcde\0"], false),
            (&[b"abcdefgh"], false),
            (&[b"abcd"], true),
            (&[b"abc"], false),
            (&[], true),
        ] {
            let of = |r: &dyn Fn(&mut UnixStream) -> Result<Vec<u8>, ReadError>| {
                let (_open, mut b) = sent(parts, closed);
                r(&mut b)
            };
            let plain = of(&|b| read_message(b, 4, SOON));
            assert_eq!(of(&|b| read_secret(b, 4, SOON).map(|s| s.to_vec())), plain, "{parts:?}, closed: {closed}");
        }
        let (_open, mut b) = sent(&[b"ab\0"], false);
        assert!(matches!(read_secret(&mut b, usize::MAX, SOON), Err(ReadError::NoMemory(_))));
        assert_eq!(read_message(&mut b, 4, SOON).unwrap(), b"ab", "nothing was read");
    }

    /// Eight bytes that a secret here repeats, never held in one piece but where
    /// they are sent.
    fn eight(mask: u8) -> [u8; 8] {
        std::array::from_fn(|i| (0xa1 + 11 * i as u8) ^ mask)
    }

    /// Whether 24 bytes or more of it are anywhere in this process's memory.
    fn is_in_memory() -> bool {
        const MASK: u8 = 0x5c;
        let masked = eight(MASK);
        let mem = std::fs::File::open("/proc/self/mem").unwrap();
        // Which leaves nothing of what it finds.
        let mut some = SecretMemory::new(1 << 16).unwrap();
        for line in std::fs::read_to_string("/proc/self/maps").unwrap().lines().filter(|l| l.contains(" rw")) {
            let (from, to) = line.split(' ').next().unwrap().split_once('-').unwrap();
            let (from, to) = (u64::from_str_radix(from, 16).unwrap(), u64::from_str_radix(to, 16).unwrap());
            for at in (from..to).step_by(some.len()) {
                let size = some.len().min((to - at) as usize);
                // A part of it may be gone by now, another test's: what is there still
                // is looked at.
                if mem.read_exact_at(&mut some[..size], at).is_err() {
                    some.wipe();
                    for (page, at) in some[..size].chunks_mut(4096).zip((at..).step_by(4096)) {
                        let _ = mem.read_exact_at(page, at);
                    }
                }
                // Nothing but one byte, as in a stack that was never used: a build
                // that is not optimized took minutes for those of the other tests.
                if some[1..size] == some[..size - 1] {
                    continue;
                }
                let is_it = |w: &[u8]| (0..8).any(|turn| (0..8).all(|i| w[i] ^ MASK == masked[(i + turn) % 8]));
                if (0..size - 8).step_by(8).any(|i| some[i..i + 8] == some[i + 8..i + 16] && is_it(&some[i..i + 8])) {
                    return true;
                }
            }
        }
        false
    }

    thread_local! {
        /// Bytes that were not zero when their memory was given back.
        static LEFT: Cell<usize> = const { Cell::new(0) };
    }

    pub(crate) fn given_back(memory: &[u8]) {
        LEFT.set(LEFT.get() + memory.iter().filter(|b| **b != 0).count());
    }

    #[test]
    fn nothing_of_it_is_left() {
        let send = |a: &mut UnixStream, times: usize| (0..times).for_each(|_| a.write_all(&eight(0)).unwrap());
        // A message, with more after its end; one too long; one cut off; one
        // that does not end in time.
        for (first, end, then, closed) in [(100, "\0", 50, false), (200, "", 0, false), (100, "", 0, true), (100, "", 0, false)] {
            let (mut a, mut b) = UnixStream::pair().unwrap();
            send(&mut a, first);
            a.write_all(end.as_bytes()).unwrap();
            send(&mut a, then);
            let _open = Some(a).filter(|_| !closed);
            let r = read_secret(&mut b, 1000, SOON);
            let what = r.as_ref().map(|s| s.len()).map_err(|e| format!("{e:?}"));
            assert_eq!(r.is_ok(), is_in_memory(), "while it is held: {what:?}");
            drop(r);
            assert!(!is_in_memory(), "{what:?}");
            assert_eq!(LEFT.get(), 0, "{what:?}");
        }
    }

    #[test]
    fn its_memory_is_locked_in_no_dump_and_empty_in_a_child() {
        let memory = SecretMemory::new(5000).unwrap();
        let at = memory.as_ptr() as usize;
        // The mapping it lies in: the kernel joins two side by side into one, and
        // another test may have its own beside this.
        let holds = |line: &str| {
            let (from, to) = line.split(' ').next()?.split_once('-')?;
            Some((usize::from_str_radix(from, 16).ok()?..usize::from_str_radix(to, 16).ok()?).contains(&at))
        };
        let maps = std::fs::read_to_string("/proc/self/smaps").unwrap();
        let flags = maps.lines().skip_while(|l| holds(l) != Some(true)).find(|l| l.starts_with("VmFlags:")).unwrap();
        let flags: Vec<_> = flags.split_whitespace().collect();
        for f in ["lo", "dd", "wf"] {
            assert!(flags.contains(&f), "{f} in {flags:?}");
        }
    }

    // In a child, since the limit is the whole process's. It makes system calls
    // alone: another thread may hold any lock at the fork.
    #[test]
    fn memory_that_cannot_be_locked_is_an_error() {
        let (_open, mut b) = sent(&[b"ab\0"], false);
        // SAFETY: the child ends in _exit, and calls nothing that allocates.
        let pid = unsafe { libc::fork() };
        assert!(pid >= 0);
        if pid == 0 {
            // SAFETY: as above.
            unsafe {
                // Root is not held by the limit.
                libc::setresuid(65534, 65534, 65534);
                let mut l: libc::rlimit = std::mem::zeroed();
                libc::getrlimit(libc::RLIMIT_MEMLOCK, &mut l);
                let mut refused = 0;
                // Some is allowed, but not so much; none is.
                for most in [4096, 0] {
                    l.rlim_cur = most;
                    libc::setrlimit(libc::RLIMIT_MEMLOCK, &l);
                    refused += i32::from(matches!(read_secret(&mut b, 100_000, SOON), Err(ReadError::NoMemory(_))));
                }
                libc::_exit(refused);
            }
        }
        let mut status = 0;
        // SAFETY: our own child.
        assert_eq!(unsafe { libc::waitpid(pid, &mut status, 0) }, pid);
        assert!(libc::WIFEXITED(status) && libc::WEXITSTATUS(status) == 2, "{status:#x}");
    }
}

/// Who is an administrator is asked of the computer as it is, each time.
mod administrators {
    use super::*;
    use crate::administrator::{account_in, is_member, Questions, MOST};
    use std::collections::BTreeMap;
    use std::sync::{mpsc, Arc, Mutex};
    use std::time::{Duration, Instant};

    const LONG: Duration = Duration::from_secs(60);

    #[test]
    fn it_is_the_right_of_the_moment_and_no_wherever_it_is_not_known() {
        static QUESTIONS: Questions = Questions::new();
        let accounts = Arc::new(Mutex::new(BTreeMap::from([(0, true), (850, true), (1000, true), (1001, false), (1002, true)])));
        let is = |c: &Caller| {
            let accounts = accounts.clone();
            c.is_administrator_by(&QUESTIONS, LONG, move |uid| accounts.lock().unwrap().get(&uid).copied().ok_or("no such account".into()))
        };
        let set = |uid, to: Option<bool>| match to {
            Some(on) => accounts.lock().unwrap().insert(uid, on),
            None => accounts.lock().unwrap().remove(&uid),
        };
        let [ann, ben, cat] = [1000, 1001, 1002].map(caller_of);
        assert_eq!([is(&ann), is(&ben), is(&cat)], [true, false, true]);
        // Given, taken and gone since they connected.
        set(1001, Some(true));
        set(1000, Some(false));
        set(1002, None);
        assert_eq!([is(&ann), is(&ben), is(&cat)], [false, true, false]);
        assert!(!is(&caller_of(1003)), "never had an account");
        // Not a person's program, or in a sandbox: whatever the accounts say.
        set(1000, Some(true));
        let sandboxed = Kind::User { sandbox: Sandbox::Flatpak { app_id: "org.example.Editor".into() } };
        assert!(!is(&caller_of(0)) && !is(&Caller { uid: 850, kind: Kind::System { unit: "x.service".into() } }));
        assert!(!is(&Caller { uid: 1000, kind: Kind::System { unit: "x.service".into() } }) && !is(&Caller { uid: 1000, kind: sandboxed }));
    }

    /// Nobody answers for one person: their questions are no after the time, and
    /// everybody else's are answered meanwhile.
    #[test]
    fn a_question_that_nobody_answers_ends_and_holds_nobody_else() {
        static QUESTIONS: Questions = Questions::new();
        let short = Duration::from_millis(200);
        let (go, wait) = mpsc::channel::<()>();
        let t = Instant::now();
        let first = caller_of(1000).is_administrator_by(&QUESTIONS, short, move |_| {
            let _ = wait.recv();
            Ok(true)
        });
        assert!(!first && t.elapsed() >= short);
        // Not a second thread for the same person while the first one waits.
        let t = Instant::now();
        assert!(!caller_of(1000).is_administrator_by(&QUESTIONS, short, |_| panic!("asked beside the first")));
        assert!(t.elapsed() >= short);
        assert!(caller_of(1001).is_administrator_by(&QUESTIONS, LONG, |_| Ok(true)));
        // It ends at last, and its late answer is nobody's.
        go.send(()).unwrap();
        assert!(!caller_of(1000).is_administrator_by(&QUESTIONS, LONG, |_| Ok(false)));
        assert!(caller_of(1000).is_administrator_by(&QUESTIONS, LONG, |_| Ok(true)));
    }

    /// Where nobody answers for many people, one more is no at once, and is asked
    /// again once one of them has ended.
    #[test]
    fn there_are_only_so_many_questions_at_once() {
        static QUESTIONS: Questions = Questions::new();
        let (short, uids) = (Duration::from_millis(200), 1000..1000 + MOST as u32);
        let go = Arc::new(Mutex::new(()));
        let held = go.lock().unwrap();
        std::thread::scope(|s| {
            for uid in uids.clone() {
                let go = go.clone();
                s.spawn(move || {
                    let is = caller_of(uid).is_administrator_by(&QUESTIONS, short, move |_| {
                        drop(go.lock());
                        Ok(true)
                    });
                    assert!(!is, "{uid}");
                });
            }
        });
        // Each caller has its answer, and each question is under way still.
        let t = Instant::now();
        assert!(!caller_of(uids.end).is_administrator_by(&QUESTIONS, LONG, |_| Ok(true)), "asked beside so many");
        assert!(t.elapsed() < LONG / 2);
        drop(held);
        let end = Instant::now() + LONG;
        while !caller_of(uids.end).is_administrator_by(&QUESTIONS, LONG, |_| Ok(true)) {
            assert!(Instant::now() < end);
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    #[test]
    fn an_account_with_no_name_or_another_users_is_no_answer() {
        // SAFETY: all of it may be zero.
        let mut p: libc::passwd = unsafe { std::mem::zeroed() };
        (p.pw_uid, p.pw_gid) = (1000, 1001);
        // SAFETY: the name is null, and then a text of the C library's kind.
        let of = |p: &libc::passwd, uid| unsafe { account_in(p, uid) };
        assert!(of(&p, 1000).is_err());
        p.pw_name = c"ann".as_ptr().cast_mut();
        assert_eq!(of(&p, 1000), Ok((c"ann".to_owned(), 1001)));
        assert!(of(&p, 0).is_err());
    }

    /// The C library's own answers, for each account that the computer's own files
    /// have. The sandbox that an image is built in has no root in them.
    #[test]
    fn a_member_is_told_from_the_computers_accounts() {
        let lines = |file| std::fs::read_to_string(file).unwrap_or_default().lines().map(|l| l.split(':').map(String::from).collect()).collect::<Vec<Vec<String>>>();
        let (people, groups) = (lines("/etc/passwd"), lines("/etc/group"));
        for p in people.iter().filter(|p| p.len() == 7) {
            let uid = p[2].parse().unwrap();
            // Two of one user ID: the first is the one that is found.
            if people.iter().find(|o| o.get(2) == p.get(2)) != Some(p) {
                continue;
            }
            assert!(is_member(uid, c"rouge-no-such-group").unwrap_err().contains("group"), "{p:?}");
            if let Some(own) = groups.iter().find(|g| g.get(2) == p.get(3)) {
                let own = std::ffi::CString::new(own[0].as_str()).unwrap();
                assert_eq!(is_member(uid, &own), Ok(true), "{p:?} {own:?}");
            }
            // One that names it, and one that does not and is not its own.
            for g in groups.iter().filter(|g| g.len() == 4 && g.get(2) != p.get(3)) {
                let named = groups.iter().any(|o| o.get(2) == g.get(2) && o.len() == 4 && o[3].split(',').any(|n| n == p[0]));
                let group = std::ffi::CString::new(g[0].as_str()).unwrap();
                assert_eq!(is_member(uid, &group), Ok(named), "{p:?} {g:?}");
            }
        }
        assert!(is_member(3_999_999_999, c"root").is_err());
        assert!(!caller_of(3_999_999_999).is_administrator());
    }
}

mod at_the_screen {
    use super::*;
    use crate::screen::{Moment, Written};
    use std::path::{Path, PathBuf};

    /// A folder of its own for each test, as the login service writes in one.
    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str) -> Folder {
            let dir = std::env::temp_dir().join(format!("rouge-peer-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            Folder(dir)
        }
        fn writes(&self, file: &str) {
            std::fs::write(self.0.join(".#new"), "x").unwrap();
            std::fs::rename(self.0.join(".#new"), self.0.join(file)).unwrap();
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn the_seats_and_the_sessions_own_file_are_seen_and_no_others() {
        let (seats, sessions) = (Folder::new("seats"), Folder::new("sessions"));
        let ours = Written::watch(&[(&seats.0, Some("seat0")), (&sessions.0, Some("4"))]).unwrap();
        let any = Written::watch(&[(&seats.0, None)]).unwrap();
        assert!(!ours.is_written() && !any.is_written());
        // A name is not its beginning, and each folder has its own.
        for (folder, file) in [(&sessions, "40"), (&sessions, "seat0"), (&seats, "seat1"), (&seats, "4")] {
            folder.writes(file);
            assert!(!ours.is_written(), "{file}");
        }
        assert!(any.is_written());
        for (folder, file) in [(&seats, "seat0"), (&sessions, "4")] {
            folder.writes(file);
            // Among others too, and once.
            folder.writes("other");
            assert!(ours.is_written() && !ours.is_written(), "{file}");
            std::fs::remove_file(folder.0.join(file)).unwrap();
            assert!(ours.is_written(), "{file} is gone");
        }
        // Not known is yes, and from then on: the folder is there again, and is not
        // watched. (Though the first event read is of a file of ours.)
        assert!(!ours.is_lost());
        sessions.writes("4");
        std::fs::remove_dir_all(&sessions.0).unwrap();
        std::fs::create_dir(&sessions.0).unwrap();
        assert!(ours.is_written() && ours.is_lost() && ours.is_written() && ours.is_written());
        assert!(Written::watch(&[(Path::new("/no-such-folder"), None)]).is_err());
    }

    #[test]
    fn more_events_than_one_reading_holds_hide_none() {
        let seats = Folder::new("many");
        let ours = Written::watch(&[(&seats.0, Some("seat0"))]).unwrap();
        for i in 0..400 {
            seats.writes(&format!("a-session-with-a-name-{i}"));
        }
        seats.writes("seat0");
        assert!(ours.is_written() && !ours.is_written());
    }

    #[test]
    fn a_sleep_is_told_from_time_that_passes_between_two_readings() {
        let s = Duration::from_secs;
        // Awake for 100 s, asleep for 50 of the computer's 150.
        let then = Moment::of(s(100), s(150), s(100));
        for (before, since_start, after, slept) in [
            (100, 150, 100, false),
            (900, 950, 900, false),
            // The reader was held up for 7 s, on either side.
            (100, 157, 107, false),
            (100, 150, 107, false),
            (100, 151, 100, true),
            (100, 158, 107, true),
        ] {
            assert_eq!(Moment::of(s(before), s(since_start), s(after)).has_slept_since(&then), slept, "{before} {since_start} {after}");
        }
        // One that was held up at the first reading takes nothing for a sleep.
        assert!(!Moment::of(s(110), s(160), s(110)).has_slept_since(&Moment::of(s(93), s(150), s(100))));
        let now = Moment::now();
        assert!(!Moment::now().has_slept_since(&now) && Moment::now().since_start >= now.since_start);
    }
}

mod who_may_call {
    use super::*;
    use crate::{may_call, person_at, Who, SETUP};

    #[test]
    fn who_a_caller_is() {
        let of = |uid, kind| Who::of(&Caller { uid, kind });
        let unit = || Kind::System { unit: "x.service".into() };
        let sandbox = || Kind::User { sandbox: Sandbox::Flatpak { app_id: "org.example.Editor".into() } };
        assert_eq!(of(0, Kind::Root), Who::Root);
        assert_eq!(of(1000, Kind::User { sandbox: Sandbox::None }), Who::Program(1000));
        assert_eq!(of(SETUP, unit()), Who::Program(SETUP), "the setup's screens");
        assert_eq!(of(860, unit()), Who::Another, "another system service");
        assert_eq!(of(1000, sandbox()), Who::Another, "a sandbox");
        assert_eq!(of(SETUP, sandbox()), Who::Another, "a sandbox of the setup's");
    }

    #[test]
    fn each_condition() {
        let may = |uid, screen| may_call(Who::Program(uid), screen);
        assert!(may_call(Who::Root, None), "root, whoever is at the screen");
        assert!(may(1000, Some((1000, "user"))), "the person at the screen");
        assert!(may(60000, Some((60000, "user-early"))), "the last person, in another class of a person's");
        assert!(may(SETUP, Some((SETUP, "greeter"))), "the setup");
        assert!(!may_call(Who::Another, Some((1000, "user"))), "a sandbox or a service");
        assert!(!may(1000, None), "the screen is not known");
        assert!(!may(1001, Some((1000, "user"))), "somebody behind");
        assert!(!may(1000, Some((1000, "manager"))), "not a session at a screen");
        assert!(!may(999, Some((999, "user"))), "below the people");
        assert!(!may(60001, Some((60001, "user"))), "above the people");
        assert!(!may(1000, Some((1000, "greeter"))), "a person at a sign-in screen");
        assert!(!may(860, Some((860, "greeter"))), "the sign-in screen");
        assert!(!may(SETUP, Some((SETUP, "user"))), "the setup's user in no sign-in class");
    }

    #[test]
    fn whose_it_is() {
        assert_eq!(Who::Program(1000).person(), Some(1000));
        assert_eq!(Who::Program(SETUP).person(), None);
        assert_eq!(Who::Root.person(), None);
        assert_eq!(Who::Another.person(), None);
        assert_eq!(person_at(1000, "user"), Some(1000));
        assert_eq!(person_at(1000, "greeter"), None);
        assert_eq!(person_at(SETUP, "user"), None);
    }
}

mod has_left {
    use crate::{has_left, has_left_within};
    use std::net::Shutdown;
    use std::os::unix::net::UnixStream;
    use std::time::{Duration, Instant};

    #[test]
    fn closed_and_not_only_done_sending() {
        let (ours, theirs) = UnixStream::pair().unwrap();
        assert!(!has_left(&ours));
        theirs.shutdown(Shutdown::Write).unwrap();
        assert!(!has_left(&ours), "they still listen");
        let from = Instant::now();
        assert!(!has_left_within(&ours, Duration::from_millis(30)));
        assert!(from.elapsed() >= Duration::from_millis(30), "it waits");
        drop(theirs);
        // A test beside this one may have forked, and its child holds that end until it execs.
        assert!(has_left_within(&ours, Duration::from_secs(5)));
        assert!(has_left(&ours));
    }
}

mod published {
    use crate::state::{publish, remove};
    use std::os::unix::fs::PermissionsExt;

    #[test]
    fn whole_with_its_rights_and_nothing_beside_it() {
        let dir = std::env::temp_dir().join(format!("rouge-peer-publish-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (path, new) = (dir.join("state.json"), dir.join(".state.json.new"));
        std::fs::write(&new, "half of one").unwrap();
        for text in ["first", "2"] {
            publish(&path, &new, text.as_bytes(), 0o644).unwrap();
            assert_eq!(std::fs::read_to_string(&path).unwrap(), format!("{text}\n"));
            assert_eq!(std::fs::metadata(&path).unwrap().permissions().mode() & 0o777, 0o644);
            assert!(!new.exists());
        }
        remove(&path).unwrap();
        remove(&path).unwrap();
        assert!(!path.exists());
        assert!(remove(&dir).is_err(), "what is not a file is an error");
        std::fs::remove_dir_all(dir).unwrap();
    }
}

mod user_unit {
    use crate::user_unit::judge;
    use crate::{is_in_user_unit, Info, Kernel};
    use std::cell::Cell;
    use std::io;
    use std::os::fd::{AsFd, FromRawFd, OwnedFd};

    const UNIT: &str = "reader.service";
    const PATH: &str = "/user.slice/user-1000.slice/user@1000.service/session.slice/reader.service";

    /// One process; `then` is what the second look finds.
    struct Fake {
        line: String,
        now: Option<Info>,
        then: Option<Info>,
        group: u64,
        looks: Cell<u32>,
    }

    impl Kernel for Fake {
        type Pidfd = ();
        fn info(&self, _: &()) -> io::Result<Info> {
            let n = self.looks.replace(self.looks.get() + 1);
            if n == 0 { self.now } else { self.then }.ok_or_else(|| io::ErrorKind::NotFound.into())
        }
        fn read_cgroup(&self, pid: i32, _: usize) -> io::Result<Vec<u8>> {
            assert_eq!(pid, 42);
            Ok(self.line.clone().into_bytes())
        }
        fn read_mounts(&self, _: i32, _: usize) -> io::Result<Vec<u8>> {
            unreachable!()
        }
        fn cgroup_id(&self, _: &str) -> io::Result<u64> {
            Ok(self.group)
        }
    }

    const SAME: Info = Info { pid: 42, euid: 1000, cgroup_id: 7 };

    fn at(path: &str) -> Fake {
        Fake { line: format!("0::{path}\n"), now: Some(SAME), then: Some(SAME), group: 7, looks: Cell::new(0) }
    }

    fn is(f: Fake) -> bool {
        judge(&f, &(), 1000, UNIT, || true)
    }

    #[test]
    fn the_service_itself() {
        assert!(is(at(PATH)));
    }

    #[test]
    fn no_other_place() {
        let manager = "/user.slice/user-1000.slice/user@1000.service";
        for (what, path) in [
            ("another person's manager", PATH.replace("1000", "1001")),
            ("another slice", format!("{manager}/app.slice/{UNIT}")),
            ("a name that only ends the same", format!("{manager}/session.slice/my{UNIT}")),
            ("a name that only begins the same", format!("{PATH}-2.service")),
            ("a group below it", format!("{PATH}/child")),
            ("an app's scope", format!("{manager}/app.slice/app-flatpak-org.example.Reader-1.scope")),
            ("a system unit of the same name", format!("/system.slice/{UNIT}")),
            ("a way up", format!("{manager}/session.slice/../session.slice/{UNIT}")),
        ] {
            assert!(!is(at(&path)), "{what}: {path}");
        }
    }

    #[test]
    fn only_a_services_one_name() {
        for unit in ["reader.scope", "below/reader.service"] {
            let f = at(&PATH.replace(UNIT, unit));
            assert!(!judge(&f, &(), 1000, unit, || true), "{unit}");
        }
    }

    #[test]
    fn what_cannot_be_judged() {
        assert!(!is(Fake { now: None, ..at(PATH) }), "no such process");
        assert!(!is(Fake { now: Some(Info { pid: 0, ..SAME }), then: Some(Info { pid: 0, ..SAME }), ..at(PATH) }) , "not in our numbers");
        assert!(!is(Fake { now: Some(Info { euid: 1001, ..SAME }), then: Some(Info { euid: 1001, ..SAME }), ..at(PATH) }), "another user's process");
        assert!(!is(Fake { group: 8, ..at(PATH) }), "not the group the process is in");
        assert!(!is(Fake { then: None, ..at(PATH) }), "gone during the reading");
        assert!(!is(Fake { then: Some(Info { pid: 43, ..SAME }), ..at(PATH) }), "another number after the reading");
        assert!(!judge(&at(PATH), &(), 1000, UNIT, || false), "ended");
    }

    /// Needs a person's service manager: `cargo test -- --ignored`.
    #[test]
    #[ignore]
    fn a_real_service() {
        let run = |args: &[&str]| {
            let out = std::process::Command::new(args[0]).args(&args[1..]).output().unwrap();
            assert!(out.status.success(), "{args:?}: {}", String::from_utf8_lossy(&out.stderr));
            String::from_utf8(out.stdout).unwrap().trim().to_string()
        };
        // SAFETY: it only gives a number.
        let me = unsafe { libc::geteuid() };
        let unit = format!("rouge-peer-test-{}.service", std::process::id());
        run(&["systemd-run", "--user", "--collect", "--slice=session.slice", &format!("--unit={unit}"), "sleep", "60"]);
        let pid: i32 = run(&["systemctl", "--user", "show", "-P", "MainPID", &unit]).parse().unwrap();
        // SAFETY: a new descriptor that we own, or an error.
        let pidfd = unsafe {
            let fd = libc::syscall(libc::SYS_pidfd_open, pid, 0);
            assert!(fd >= 0);
            OwnedFd::from_raw_fd(fd as i32)
        };
        let is = |uid, unit: &str| is_in_user_unit(pidfd.as_fd(), uid, unit);
        let (yes, other_unit, other_user) = (is(me, &unit), is(me, "other.service"), is(me + 1, &unit));
        run(&["systemctl", "--user", "stop", &unit]);
        assert!(yes, "the service itself");
        assert!(!other_unit && !other_user);
        assert!(!is(me, &unit), "ended");
    }
}

// Task T309: a socket with no peer recorded (not connected, or not a Unix
// socket) has no user ID, though the kernel answers with "no user".
#[test]
fn a_socket_without_a_peer_has_no_user_id() {
    use std::os::fd::AsFd;
    let unconnected = std::os::unix::net::UnixDatagram::unbound().unwrap();
    assert_eq!(crate::peer_uid(unconnected.as_fd()), None);
    let network = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
    assert_eq!(crate::peer_uid(network.as_fd()), None);
}

// Task T309: the one call that reads the user ID alone.
#[test]
fn the_user_id_alone_is_the_one_that_connected() {
    use std::os::fd::AsFd;
    let (a, _b) = UnixStream::pair().unwrap();
    // SAFETY: no arguments.
    assert_eq!(crate::peer_uid(a.as_fd()).map(crate::UncheckedUid::number), Some(unsafe { libc::geteuid() }));
    let no_socket = std::fs::File::open("/dev/null").unwrap();
    assert_eq!(crate::peer_uid(no_socket.as_fd()), None);
}

#[test]
fn the_type_of_the_mount_is_that_of_its_own_line() {
    assert_eq!(crate::rule::mount_of(b"pos:\t0\nflags:\t012000000\nmnt_id:\t611\nino:\t2\n"), Some(&b"611"[..]));
    let of = |id: &str| crate::rule::mount_type(BOXED_MOUNTS.as_bytes(), id.as_bytes());
    assert_eq!((of("600"), of("61"), of("512")), (Some(&b"tmpfs"[..]), None, None));
    assert_eq!(crate::rule::mount_type(HOST_MOUNTS.as_bytes(), b"28"), Some(&b"overlay"[..]));
}

/// The mark of an app's bus proxy, read from the root of a real process in
/// namespaces of its own, as the person who runs the test.
mod a_root_of_its_own {
    use crate::{sys::Real, Kernel};
    use std::ffi::CString;
    use std::os::unix::ffi::OsStrExt;
    use std::path::{Path, PathBuf};
    use std::time::{Duration, Instant};

    const MARK: &[u8] = b"[Application]\nname=org.example.Editor\n";

    /// One thing that the process does to its root before it goes into it.
    enum Step {
        Mount(CString, CString, &'static std::ffi::CStr, libc::c_ulong, CString),
        File(CString, &'static [u8]),
        Link(CString, CString),
        Fifo(CString),
    }

    fn c(p: impl AsRef<Path>) -> CString {
        CString::new(p.as_ref().as_os_str().as_bytes()).unwrap()
    }

    /// Ends the process and takes the folder away.
    struct Boxed(libc::pid_t, PathBuf);

    impl Drop for Boxed {
        fn drop(&mut self) {
            // SAFETY: our own child, not yet waited for.
            unsafe {
                libc::kill(self.0, libc::SIGKILL);
                libc::waitpid(self.0, std::ptr::null_mut(), 0);
            }
            let _ = std::fs::remove_dir_all(&self.1);
        }
    }

    /// Writes one of the process's own files of `/proc`; only calls that a child
    /// of a fork may make.
    unsafe fn put(path: &std::ffi::CStr, text: &[u8]) -> bool {
        let fd = libc::open(path.as_ptr(), libc::O_WRONLY | libc::O_CREAT, 0o644 as libc::c_uint);
        let is_written = fd >= 0 && libc::write(fd, text.as_ptr().cast(), text.len()) == text.len() as isize;
        libc::close(fd);
        is_written
    }

    /// A process whose root is `DIR/root`, made by `steps`. None: this computer
    /// makes no user namespace for us (a build's sandbox).
    fn boxed(dir: PathBuf, steps: &[Step]) -> Option<Boxed> {
        // SAFETY: two numbers.
        let (uid, gid) = unsafe { (libc::getuid(), libc::getgid()) };
        let (uids, gids) = (format!("0 {uid} 1"), format!("0 {gid} 1"));
        let root = c(dir.join("root"));
        let mut pipe = [0; 2];
        // SAFETY: room for two descriptors.
        assert_eq!(unsafe { libc::pipe2(pipe.as_mut_ptr(), libc::O_CLOEXEC) }, 0);
        // SAFETY: the child makes system calls alone, on what was made before, and
        // ends without returning.
        let pid = unsafe { libc::fork() };
        assert!(pid >= 0);
        if pid == 0 {
            // SAFETY: as above.
            unsafe {
                let say = |what: u8| libc::write(pipe[1], [what].as_ptr().cast(), 1);
                let ours = libc::unshare(libc::CLONE_NEWUSER | libc::CLONE_NEWNS) == 0
                    && put(c"/proc/self/setgroups", b"deny")
                    && put(c"/proc/self/uid_map", uids.as_bytes())
                    && put(c"/proc/self/gid_map", gids.as_bytes())
                    && libc::mount(c"none".as_ptr(), c"/".as_ptr(), std::ptr::null(), libc::MS_REC | libc::MS_PRIVATE, std::ptr::null()) == 0;
                if !ours {
                    say(b'n');
                    libc::_exit(0);
                }
                for step in steps {
                    let is_done = match step {
                        Step::Mount(from, to, kind, flags, data) => libc::mount(from.as_ptr(), to.as_ptr(), kind.as_ptr(), *flags, data.as_ptr().cast()) == 0,
                        Step::File(path, text) => put(path, text),
                        Step::Link(to, path) => libc::symlink(to.as_ptr(), path.as_ptr()) == 0,
                        Step::Fifo(path) => libc::mkfifo(path.as_ptr(), 0o644) == 0,
                    };
                    if !is_done {
                        say(b'f');
                        libc::_exit(1);
                    }
                }
                if libc::chroot(root.as_ptr()) != 0 {
                    say(b'f');
                    libc::_exit(1);
                }
                say(b'y');
                loop {
                    libc::pause();
                }
            }
        }
        let mut said = [0u8];
        // SAFETY: one byte of room; our own descriptors.
        unsafe {
            libc::close(pipe[1]);
            libc::read(pipe[0], said.as_mut_ptr().cast(), 1);
            libc::close(pipe[0]);
        }
        let it = Boxed(pid, dir);
        match said[0] {
            b'y' => Some(it),
            b'n' => None,
            _ => panic!("the process's root could not be made"),
        }
    }

    /// Whether anything has been opened at `path` since this was made.
    struct Opens(libc::c_int);

    impl Opens {
        fn of(path: &Path) -> Opens {
            // SAFETY: a new descriptor, and a valid path.
            unsafe {
                let fd = libc::inotify_init1(libc::IN_NONBLOCK | libc::IN_CLOEXEC);
                assert!(fd >= 0 && libc::inotify_add_watch(fd, c(path).as_ptr(), libc::IN_OPEN) >= 0);
                Opens(fd)
            }
        }
        fn any(&self) -> bool {
            let mut buf = [0u8; 256];
            // SAFETY: room for the size given.
            unsafe { libc::read(self.0, buf.as_mut_ptr().cast(), buf.len()) > 0 }
        }
    }

    fn folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("rouge-peer-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        for d in ["root", "lower", "empty"] {
            std::fs::create_dir_all(dir.join(d)).unwrap();
        }
        dir
    }

    fn in_memory(dir: &Path) -> Step {
        Step::Mount(c("t"), c(dir.join("root")), c"tmpfs", 0, c(""))
    }

    fn over(from: &Path, dir: &Path) -> Step {
        Step::Mount(c(from), c(dir.join("root/.flatpak-info")), c"none", libc::MS_BIND, c(""))
    }

    fn mark(dir: &Path) -> Step {
        Step::File(c(dir.join("root/.flatpak-info")), MARK)
    }

    fn read(it: &Boxed) -> std::io::Result<Vec<u8>> {
        Real.read_info(it.0, 4096)
    }

    macro_rules! boxed_or_skip {
        ($dir:expr, $steps:expr) => {
            match boxed($dir.clone(), &$steps) {
                Some(it) => it,
                None => return crate::log!("not run: no user namespace here"),
            }
        };
    }

    #[test]
    fn a_plain_file_of_a_root_in_memory_is_read() {
        let dir = folder("plain");
        let it = boxed_or_skip!(dir, [in_memory(&dir), mark(&dir)]);
        assert_eq!(read(&it).unwrap(), MARK);
    }

    #[test]
    fn what_is_mounted_over_the_name_is_not_opened() {
        for is_fifo in [true, false] {
            let dir = folder(if is_fifo { "over-fifo" } else { "over-file" });
            let other = dir.join("other");
            if is_fifo {
                // SAFETY: a valid path.
                assert_eq!(unsafe { libc::mkfifo(c(&other).as_ptr(), 0o644) }, 0);
            } else {
                std::fs::write(&other, MARK).unwrap();
            }
            let opens = Opens::of(&other);
            let it = boxed_or_skip!(dir, [in_memory(&dir), mark(&dir), over(&other, &dir)]);
            let said = read(&it);
            assert!(!opens.any(), "it was opened");
            assert_eq!(said.map_err(|e| e.raw_os_error()), Err(Some(libc::EXDEV)));
        }
    }

    #[test]
    fn a_link_and_a_fifo_are_refused_at_once() {
        for is_link in [true, false] {
            let dir = folder(if is_link { "link" } else { "fifo" });
            let name = c(dir.join("root/.flatpak-info"));
            let steps = if is_link {
                vec![in_memory(&dir), Step::File(c(dir.join("root/other")), MARK), Step::Link(c("other"), name)]
            } else {
                vec![in_memory(&dir), Step::Fifo(name)]
            };
            let it = boxed_or_skip!(dir, steps);
            let began = Instant::now();
            assert!(read(&it).is_err());
            assert!(began.elapsed() < Duration::from_secs(1));
        }
    }

    /// An overlay stands for every filesystem that is not in memory.
    #[test]
    fn a_root_that_is_not_in_memory_is_not_read() {
        let dir = folder("overlay");
        std::fs::write(dir.join("lower/.flatpak-info"), MARK).unwrap();
        let opens = Opens::of(&dir.join("lower/.flatpak-info"));
        let layers = format!("lowerdir={}:{}", dir.join("lower").display(), dir.join("empty").display());
        let it = boxed_or_skip!(dir, [Step::Mount(c("o"), c(dir.join("root")), c"overlay", 0, c(layers))]);
        let said = read(&it);
        assert!(!opens.any(), "it was opened");
        assert!(said.is_err());
    }
}
