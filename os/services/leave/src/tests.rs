//! The whole of a call but its first check (the caller's, which is
//! rouge-peer's and needs a real one), with a login service, a `systemctl`
//! and a `busctl` of the test's own.

use super::*;
use std::collections::HashMap;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::UnixListener;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

const PAUL: &str = r#"{"parameters":{"context":{"UID":1000,"Class":"user","Remote":false},"runtime":{"Id":"4","State":"active"}}}"#;
const PAUL_USER: &str = r#"{"parameters":{"context":{"UID":1000,"Name":"paul"},"runtime":{}}}"#;

/// A folder of the test's own, with the login service's socket in it.
struct Fake {
    dir: PathBuf,
    /// The replies to each method; a list of lists is one a call, the last
    /// for every call after.
    replies: Arc<Mutex<HashMap<&'static str, Vec<Vec<String>>>>>,
    asked: Arc<Mutex<Vec<String>>>,
}

impl Fake {
    /// Paul (1000) is at the screen, alone, and nothing holds the computer.
    fn new() -> Fake {
        static N: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!("rouge-leave-{}-{}", std::process::id(), N.fetch_add(1, Ordering::Relaxed)));
        std::fs::create_dir(&dir).unwrap();
        let l = UnixListener::bind(dir.join("login")).unwrap();
        let f = Fake { dir, replies: Arc::default(), asked: Arc::default() };
        let (replies, asked) = (f.replies.clone(), f.asked.clone());
        std::thread::spawn(move || {
            for s in l.incoming() {
                let mut s = s.unwrap();
                let Ok(b) = read_message(&mut s, 4096, Duration::from_secs(5)) else { continue };
                let call: serde_json::Value = serde_json::from_slice(&b).unwrap();
                asked.lock().unwrap().push(String::from_utf8(b).unwrap());
                let mut m = replies.lock().unwrap();
                let all = m.get_mut(call["method"].as_str().unwrap()).unwrap();
                let now = if all.len() > 1 { all.remove(0) } else { all[0].clone() };
                drop(m);
                for r in now {
                    let _ = write_message(&mut s, r.as_bytes(), Duration::from_secs(5));
                }
            }
        });
        f.says("io.systemd.Login.ListSeats", &[&[r#"{"parameters":{"context":{"Id":"seat0"},"runtime":{"ActiveSession":"4","CanTTY":true}}}"#]]);
        f.says("io.systemd.Login.ListSessions", &[&[PAUL]]);
        f.says("io.systemd.Login.ListUsers", &[&[PAUL_USER]]);
        // As systemd 261.5 answers.
        for m in ["io.systemd.Login.ListInhibitors", "io.systemd.Shutdown.Reboot", "io.systemd.Shutdown.PowerOff"] {
            f.says(m, &[&["{}"]]);
        }
        f.program("systemctl", "echo \"$@\" > $0.args; exec sleep 60");
        f.program("busctl", "echo b true");
        f
    }

    fn says(&self, method: &'static str, replies: &[&[&str]]) {
        self.replies.lock().unwrap().insert(method, replies.iter().map(|r| r.iter().map(|s| s.to_string()).collect()).collect());
    }

    fn program(&self, name: &str, text: &str) {
        let p = self.dir.join(name);
        std::fs::write(&p, format!("#!/bin/sh\n{text}\n")).unwrap();
        std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
    }

    /// Marie is signed in too, from afar, beside things that are nobody's.
    fn with_marie(self) -> Fake {
        self.says(
            "io.systemd.Login.ListSessions",
            &[
                &[PAUL],
                &[
                    r#"{"parameters":{"context":{"UID":1000,"Class":"user"},"runtime":{"State":"active"}},"continues":true}"#,
                    r#"{"parameters":{"context":{"UID":1001,"Class":"user"},"runtime":{"State":"online"}},"continues":true}"#,
                    r#"{"parameters":{"context":{"UID":1001,"Class":"manager"},"runtime":{"State":"active"}},"continues":true}"#,
                    r#"{"parameters":{"context":{"UID":1002,"Class":"manager"},"runtime":{"State":"active"}},"continues":true}"#,
                    r#"{"parameters":{"context":{"UID":1003,"Class":"user"},"runtime":{"State":"closing"}},"continues":true}"#,
                    r#"{"parameters":{"context":{"UID":0,"Class":"user_early"},"runtime":{"State":"active"}},"continues":true}"#,
                    r#"{"parameters":{"context":{"UID":120,"Class":"greeter"},"runtime":{"State":"online"}}}"#,
                ],
            ],
        );
        self.says("io.systemd.Login.ListUsers", &[&[r#"{"parameters":{"context":{"UID":1000,"Name":"paul"}},"continues":true}"#, r#"{"parameters":{"context":{"UID":1001,"Name":"marie"}}}"#]]);
        self
    }

    /// Make `call` as `uid`; what came back, and after how long the last.
    fn call(&self, uid: u32, call: Call) -> (Vec<String>, Duration) {
        let (mut mine, mut its) = UnixStream::pair().unwrap();
        let svc = Service {
            login: Login { socket: self.dir.join("login") },
            systemctl: self.dir.join("systemctl"),
            busctl: self.dir.join("busctl"),
            sign_out_time: Duration::from_secs(3),
            stop_time: Duration::from_secs(3),
        };
        let t = Instant::now();
        let a = svc.call(&mut its, uid, &call);
        let took = t.elapsed();
        drop(its);
        let mut all = String::new();
        std::io::Read::read_to_string(&mut mine, &mut all).unwrap();
        let mut out: Vec<String> = all.split_terminator('\0').map(Into::into).collect();
        out.extend(a.map(|a| String::from_utf8(a.bytes()).unwrap()));
        (out, took)
    }

    fn orders(&self) -> Vec<String> {
        self.asked.lock().unwrap().iter().filter(|a| a.contains("Shutdown")).cloned().collect()
    }
}

impl Drop for Fake {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn failed(why: &str) -> String {
    format!(r#"{{"error":"org.rouge.Leave.Failed","parameters":{{"reason":"{why}"}}}}"#)
}
fn begun() -> String {
    String::from_utf8(BEGUN.to_vec()).unwrap()
}
fn restart(even_with_others: bool) -> Call {
    Call::Stop { how: How::Restart, even_with_others }
}
fn line(uid: u32, what: &str, mode: &str) -> String {
    format!(r#"{{"parameters":{{"context":{{"What":[{what}],"Who":"W","Why":"Y","Mode":"{mode}","UID":{uid}}},"runtime":{{}}}}}}"#)
}
const NOT_ALLOWED: &str = r#"{"error":"org.rouge.Leave.NotAllowed","parameters":{}}"#;
const LINES: &str = "io.systemd.Login.ListInhibitors";

#[test]
fn only_the_person_at_the_screen() {
    let f = Fake::new();
    for uid in [0, 1001, 854] {
        for c in [Call::SignOut, restart(true)] {
            assert_eq!(f.call(uid, c).0, [NOT_ALLOWED]);
        }
    }
    for (session, seat) in [
        (r#"{"parameters":{"context":{"UID":1000,"Class":"greeter"},"runtime":{"State":"active"}}}"#, r#""4""#),
        (r#"{"parameters":{"context":{"UID":1000,"Class":"user"},"runtime":{"State":"closing"}}}"#, r#""4""#),
        (r#"{"parameters":{"context":{"UID":1000,"Class":"user"},"runtime":{"State":"online"}}}"#, r#""4""#),
        (r#"{"error":"io.systemd.Login.NoSuchSession","parameters":{}}"#, r#""4""#),
        (PAUL, "null"),
    ] {
        f.says("io.systemd.Login.ListSessions", &[&[session]]);
        f.says("io.systemd.Login.ListSeats", &[&[&format!(r#"{{"parameters":{{"runtime":{{"ActiveSession":{seat}}}}}}}"#)]]);
        assert_eq!(f.call(1000, restart(true)).0, [NOT_ALLOWED], "{session}");
    }
    assert!(f.orders().is_empty() && !Path::new(&f.dir.join("systemctl.args")).exists());
}

#[test]
fn what_cannot_be_read_is_never_begun() {
    for method in ["io.systemd.Login.ListSeats", "io.systemd.Login.ListSessions", "io.systemd.Login.ListUsers", LINES] {
        for bad in [&[][..], &["nonsense"], &[r#"{"continues":true}"#, "{}"], &[r#"{"error":"org.varlink.service.PermissionDenied","parameters":{}}"#], &[r#"{"parameters":{}}"#], &[r#"{"parameters":{"context":{"UID":"0"}},"continues":true}"#]] {
            let f = Fake::new();
            f.says(method, &[bad]);
            assert_eq!(f.call(1000, restart(true)).0, [failed("unknown")], "{method} {bad:?}");
            assert!(f.orders().is_empty());
        }
    }
    // Nobody is signed in, says the login service, but someone calls.
    let f = Fake::new();
    f.says("io.systemd.Login.ListSessions", &[&[PAUL], &["{}"]]);
    assert_eq!(f.call(1000, restart(false)).0, [failed("unknown")]);
    assert!(f.orders().is_empty());
    // A list that ends in the middle, or with an error after its first part.
    let first = line(1001, r#""sleep""#, "block").replace("}}}", r#"}},"continues":true}"#).replace(r#""runtime":{}}},"#, r#""runtime":{}},"#);
    assert!(serde_json::from_str::<serde_json::Value>(&first).is_ok(), "{first}");
    for rest in [&[][..], &[r#"{"error":"io.systemd.TimedOut","parameters":{}}"#]] {
        let f = Fake::new();
        f.says(LINES, &[&[&[first.as_str()], rest].concat()]);
        assert_eq!(f.call(1000, restart(true)).0, [failed("unknown")]);
    }
    let f = Fake::new();
    f.says(LINES, &[&[&line(0, r#""shutdown""#, "block").replace(r#""Y""#, &format!("{:?}", "y".repeat(3 << 20)))]]);
    assert_eq!(f.call(1000, restart(true)).0, [failed("unknown")], "over the bound");
}

#[test]
fn the_systems_line_holds_and_a_persons_does_not() {
    let f = Fake::new();
    for mode in ["block", "block_weak", "a-mode-of-the-future"] {
        f.says(LINES, &[&[&line(0, r#""sleep","shutdown""#, mode)]]);
        assert_eq!(f.call(1000, restart(true)).0, [r#"{"error":"org.rouge.Leave.Held","parameters":{"lines":[{"who":"W","why":"Y"}]}}"#], "{mode}");
    }
    assert!(f.orders().is_empty());
    let mut n = 0;
    for (l, skip) in [(line(0, r#""shutdown""#, "delay"), false), (line(0, r#""sleep","idle""#, "block"), false), (line(1000, r#""shutdown""#, "block"), true), (line(1001, r#""shutdown""#, "block"), true)] {
        f.says(LINES, &[&[&l]]);
        assert_eq!(f.call(1000, restart(false)).0[0], begun(), "{l}");
        n += 1;
        assert_eq!(f.orders().len(), n);
        assert!(f.orders()[n - 1].contains(&format!(r#""skipInhibitors":{skip}"#)), "{l}");
    }
}

#[test]
fn others_are_named_and_passed_only_when_said() {
    let f = Fake::new().with_marie();
    f.says(LINES, &[&[&line(1001, r#""shutdown""#, "block")]]);
    assert_eq!(f.call(1000, restart(false)).0, [r#"{"error":"org.rouge.Leave.OthersSignedIn","parameters":{"people":[{"name":"marie","lines":[{"who":"W","why":"Y"}]}]}}"#]);
    assert!(f.orders().is_empty());
    let f = Fake::new().with_marie();
    assert_eq!(f.call(1000, Call::Stop { how: How::ShutDown, even_with_others: true }).0[0], begun());
    assert_eq!(f.orders(), [r#"{"method":"io.systemd.Shutdown.PowerOff","parameters":{"skipInhibitors":false},"more":false}"#]);
}

#[test]
fn a_line_that_comes_between_is_named() {
    let f = Fake::new();
    let none = r#"{"error":"io.systemd.Login.NoSuchInhibitor","parameters":{}}"#; // the other way to say so
    f.says(LINES, &[&[none], &[&line(0, r#""shutdown""#, "block")]]);
    f.says("io.systemd.Shutdown.Reboot", &[&[r#"{"error":"io.systemd.Shutdown.BlockedByInhibitor","parameters":{"who":"W","why":"Y"}}"#]]);
    assert_eq!(f.call(1000, restart(true)).0, [r#"{"error":"org.rouge.Leave.Held","parameters":{"lines":[{"who":"W","why":"Y"}]}}"#]);
    assert_eq!(f.orders().len(), 1);
    f.says(LINES, &[&[none]]);
    assert_eq!(f.call(1000, restart(true)).0, [failed("refused")], "refused twice for a line nobody sees");
    assert_eq!(f.orders().len(), 3);
}

#[test]
fn a_restart_that_does_not_happen_is_said() {
    let f = Fake::new();
    // It prepares for a second, then the login service takes it back.
    f.program("busctl", "n=$(cat $0.n 2>/dev/null || echo 0); echo $((n + 1)) > $0.n; [ $n -lt 2 ] && echo b true || echo b false");
    let (r, t) = f.call(1000, restart(false));
    assert_eq!(r, [begun(), failed("takenBack")]);
    assert!(t < Duration::from_millis(2900), "{t:?}");
    // No word, no bus, or a login service that started again: the time.
    for busctl in ["echo b false", "exit 1", "exec sleep 60", "echo b true"] {
        f.program("busctl", busctl);
        let (r, t) = f.call(1000, restart(false));
        assert_eq!(r, [begun(), failed("notYet")], "{busctl}");
        assert!((3000..5700).contains(&t.as_millis()), "{busctl}: {t:?}");
    }
    f.says("io.systemd.Shutdown.Reboot", &[&[r#"{"error":"io.systemd.System","parameters":{"errno":13}}"#]]);
    assert_eq!(f.call(1000, restart(false)).0, [failed("refused")]);
    for maybe in [&[][..], &[r#"{"error":"io.systemd.Shutdown.AlreadyInProgress","parameters":{}}"#]] {
        f.says("io.systemd.Shutdown.Reboot", &[maybe]);
        assert_eq!(f.call(1000, restart(false)).0, [failed("notYet")]);
    }
}

#[test]
fn a_sign_out_that_does_not_happen_is_said() {
    let f = Fake::new();
    f.program("systemctl", "echo \"$@\" > $0.args; exit 1");
    let (r, t) = f.call(1000, Call::SignOut);
    assert_eq!(r, [begun(), failed("signOutFailed")]);
    assert!(t < Duration::from_secs(1), "{t:?}");
    assert_eq!(std::fs::read_to_string(f.dir.join("systemctl.args")).unwrap(), "--no-ask-password start rouge-leave-signout@paul.service\n");
    f.program("systemctl", "exit 0");
    let (r, t) = f.call(1000, Call::SignOut);
    assert_eq!(r, [begun(), failed("stillSignedIn")]);
    assert!((1000..2000).contains(&t.as_millis()), "{t:?}");
    f.program("systemctl", "exec sleep 60");
    let (r, t) = f.call(1000, Call::SignOut);
    assert_eq!(r, [begun(), failed("notYet")]);
    assert!((3000..4000).contains(&t.as_millis()), "{t:?}");
    std::fs::remove_file(f.dir.join("systemctl")).unwrap();
    assert_eq!(f.call(1000, Call::SignOut).0, [failed("refused")]);
}

#[test]
fn a_name_that_is_not_an_accounts_goes_into_no_unit() {
    for name in ["", "Paul", "../x", "a b", "a@b", "a.service", "-a", "%i", "a\\\\x2d", &"a".repeat(32)] {
        let f = Fake::new();
        f.says("io.systemd.Login.ListUsers", &[&[&PAUL_USER.replace("paul", name)]]);
        assert_eq!(f.call(1000, Call::SignOut).0, [failed("unknown")], "{name}");
        assert!(!f.dir.join("systemctl.args").exists());
    }
    assert!(is_account_name("_a-1") && is_account_name(&"a".repeat(31)));
}

#[test]
fn a_caller_that_is_gone_frees_its_place() {
    let f = Fake::new();
    for call in [Call::SignOut, restart(false)] {
        let (mine, mut its) = UnixStream::pair().unwrap();
        let svc = Service {
            login: Login { socket: f.dir.join("login") },
            systemctl: f.dir.join("systemctl"),
            busctl: f.dir.join("busctl"),
            sign_out_time: Duration::from_secs(30),
            stop_time: Duration::from_secs(30),
        };
        let t = Instant::now();
        let gone = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(400));
            drop(mine);
        });
        assert_eq!(svc.call(&mut its, 1000, &call), None);
        assert!((400..2500).contains(&t.elapsed().as_millis()), "{:?}", t.elapsed());
        gone.join().unwrap();
    }
}
