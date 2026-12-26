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

/// In place of a reply: none comes, and the connection stays open.
const HANGS: &str = "hangs";
/// In front of a reply: it comes after 0.7 s.
const SLOW: &str = "slow ";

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
            let mut open = Vec::new();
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
                    if r == HANGS {
                        open.push(s.try_clone().unwrap());
                        break;
                    }
                    let r = r.strip_prefix(SLOW).map_or(r.as_str(), |r| {
                        std::thread::sleep(Duration::from_millis(700));
                        r
                    });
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

    fn service(&self, seconds: u64) -> Service {
        Service {
            login: Login { socket: self.dir.join("login") },
            systemctl: self.dir.join("systemctl"),
            busctl: self.dir.join("busctl"),
            ask_time: ASK_TIME,
            sign_out_time: Duration::from_secs(seconds),
            stop_time: Duration::from_secs(seconds),
        }
    }

    /// Make `call` as `uid`; what came back, and after how long the last.
    fn call(&self, uid: u32, call: Call) -> (Vec<String>, Duration) {
        let (mut mine, mut its) = UnixStream::pair().unwrap();
        write_message(&mut mine, &message(&call), WRITE_TIME).unwrap();
        let t = Instant::now();
        let a = self.service(3).serve(&mut its, uid);
        let took = t.elapsed();
        drop(its);
        // Turned away before its message was read, a caller gets the answer,
        // then a reset: what came before the error counts.
        let mut all = Vec::new();
        let _ = std::io::Read::read_to_end(&mut mine, &mut all);
        let all = String::from_utf8(all).unwrap();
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

fn message(call: &Call) -> Vec<u8> {
    let method = match call {
        Call::SignOut => "SignOut",
        Call::Stop(How::Restart) => "Restart",
        Call::Stop(How::ShutDown) => "ShutDown",
    };
    format!(r#"{{"method":"com.rougeos.Leave.{method}","more":true}}"#).into_bytes()
}
fn failed(why: &str) -> String {
    format!(r#"{{"error":"com.rougeos.Leave.Failed","parameters":{{"reason":"{why}"}}}}"#)
}
fn begun() -> String {
    String::from_utf8(BEGUN.to_vec()).unwrap()
}
fn needed(people: &[&str]) -> String {
    format!(r#"{{"error":"com.rougeos.Leave.AdministratorNeeded","parameters":{{"people":{people:?},"more":0}}}}"#)
}
fn line(uid: u32, what: &str, mode: &str) -> String {
    format!(r#"{{"parameters":{{"context":{{"What":[{what}],"Who":"W","Why":"Y","Mode":"{mode}","UID":{uid}}},"runtime":{{}}}}}}"#)
}
const NOT_ALLOWED: &str = r#"{"error":"com.rougeos.Leave.NotAllowed","parameters":{}}"#;
const RESTART: Call = Call::Stop(How::Restart);
const HELD: &str = r#"{"error":"com.rougeos.Leave.Held","parameters":{"lines":[{"who":"W","why":"Y"}]}}"#;
const LINES: &str = "io.systemd.Login.ListInhibitors";

#[test]
fn only_the_person_at_the_screen() {
    let f = Fake::new();
    for uid in [0, 1001, 854] {
        for c in [Call::SignOut, RESTART, Call::Stop(How::ShutDown)] {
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
        assert_eq!(f.call(1000, RESTART).0, [NOT_ALLOWED], "{session}");
    }
    assert!(f.orders().is_empty() && !Path::new(&f.dir.join("systemctl.args")).exists());
}

#[test]
fn what_cannot_be_read_is_never_begun() {
    for method in ["io.systemd.Login.ListSeats", "io.systemd.Login.ListSessions", "io.systemd.Login.ListUsers", LINES] {
        // The names are asked for only with someone else there.
        let fake = || if method.ends_with("ListUsers") { Fake::new().with_marie() } else { Fake::new() };
        for bad in [&[][..], &["nonsense"], &[r#"{"continues":true}"#, "{}"], &[r#"{"error":"org.varlink.service.PermissionDenied","parameters":{}}"#], &[r#"{"parameters":{}}"#], &[r#"{"parameters":{"context":{"UID":"0"}},"continues":true}"#]] {
            let f = fake();
            f.says(method, &[bad]);
            assert_eq!(f.call(1000, RESTART).0, [failed("unknown")], "{method} {bad:?}");
            assert!(f.orders().is_empty());
        }
    }
    // Nobody is signed in, says the login service, but someone calls.
    let f = Fake::new();
    f.says("io.systemd.Login.ListSessions", &[&[PAUL], &[PAUL], &["{}"]]);
    assert_eq!(f.call(1000, RESTART).0, [failed("unknown")]);
    assert!(f.orders().is_empty());
    // A list that ends in the middle, or with an error after its first part.
    let first = line(1001, r#""sleep""#, "block").replace("}}}", r#"}},"continues":true}"#).replace(r#""runtime":{}}},"#, r#""runtime":{}},"#);
    assert!(serde_json::from_str::<serde_json::Value>(&first).is_ok(), "{first}");
    for rest in [&[][..], &[r#"{"error":"io.systemd.TimedOut","parameters":{}}"#]] {
        let f = Fake::new();
        f.says(LINES, &[&[&[first.as_str()], rest].concat()]);
        assert_eq!(f.call(1000, RESTART).0, [failed("unknown")]);
    }
}

#[test]
fn the_systems_line_holds_and_a_persons_does_not() {
    let f = Fake::new();
    for mode in ["block", "block_weak", "a-mode-of-the-future"] {
        f.says(LINES, &[&[&line(0, r#""sleep","shutdown""#, mode)]]);
        assert_eq!(f.call(1000, RESTART).0, [HELD], "{mode}");
    }
    assert!(f.orders().is_empty());
    let mut n = 0;
    for (l, skip) in [(line(0, r#""shutdown""#, "delay"), false), (line(0, r#""sleep","idle""#, "block"), false), (line(1000, r#""shutdown""#, "block"), true), (line(1001, r#""shutdown""#, "block"), true)] {
        f.says(LINES, &[&[&l]]);
        assert_eq!(f.call(1000, RESTART).0[0], begun(), "{l}");
        n += 1;
        assert_eq!(f.orders().len(), n);
        assert!(f.orders()[n - 1].contains(&format!(r#""skipInhibitors":{skip}"#)), "{l}");
    }
}

/// `l` as one of a list that goes on.
fn more(l: &str) -> String {
    format!(r#"{},"continues":true}}"#, l.strip_suffix('}').unwrap())
}

/// A line over the bound is what it is, without its texts: the system's
/// holds, a person's is passed, wherever it stands in the list, and what comes
/// after it is read.
#[test]
fn a_line_too_long_to_keep_is_still_somebodys() {
    // Its text looks like the end of a reply, and like a list that goes on.
    let texts = ["y".repeat(3 << 19), r#""}},"continues":true}"#.repeat(60_000), "\\".repeat(1 << 20), "é".repeat((1 << 20) + 7)];
    for text in texts {
        let long = |uid| line(uid, r#""shutdown""#, "block").replace(r#""Y""#, &serde_json::to_string(&text).unwrap());
        assert!(serde_json::from_str::<serde_json::Value>(&more(&long(1001))).is_ok());
        let f = Fake::new();
        let sleep = more(&line(1000, r#""sleep""#, "block"));
        for lines in [&[long(1000)][..], &[sleep, long(1001)], &[more(&long(1000)), line(1000, r#""sleep""#, "block")]] {
            let lines: Vec<&str> = lines.iter().map(|l| l.as_str()).collect();
            f.says(LINES, &[&lines]);
            assert_eq!(f.call(1000, RESTART).0[0], begun());
            assert!(f.orders().last().unwrap().contains(r#""skipInhibitors":true"#));
        }
        f.says(LINES, &[&[&long(0)]]);
        assert_eq!(f.call(1000, RESTART).0, [r#"{"error":"com.rougeos.Leave.Held","parameters":{"lines":[{"who":"","why":""}]}}"#]);
        f.says(LINES, &[&[&more(&long(1001)), &line(0, r#""shutdown""#, "block")]]);
        assert_eq!(f.call(1000, RESTART).0, [HELD]);
        assert_eq!(f.orders().len(), 3);
    }
    // Exactly at the bound, one less and one more, the NUL counted.
    for n in [-1i64, 0, 1] {
        let one = line(0, r#""shutdown""#, "block");
        let l = one.replace(r#""Y""#, &format!("{:?}", "y".repeat(((1i64 << 20) + n) as usize - one.len())));
        assert_eq!(l.len() as i64, (1 << 20) - 1 + n);
        let f = Fake::new();
        f.says(LINES, &[&[&l]]);
        let first = &f.call(1000, RESTART).0[0];
        assert!(first.contains(if n <= 0 { r#"[{"who":"W","why":"yyy"# } else { r#"[{"who":"","why":""}]"# }), "{n}: {}", &first[..90]);
    }
    // One that ends with the connection: not known. Nor a session's reply
    // that long: it has no business being so.
    let f = Fake::new();
    let mut cut = line(1001, r#""shutdown""#, "block").replace(r#""Y""#, &format!("{:?}", "y".repeat(2 << 20)));
    cut.truncate(2 << 20);
    f.says(LINES, &[&[&cut]]);
    assert_eq!(f.call(1000, RESTART).0, [failed("unknown")]);
    let f = Fake::new();
    f.says("io.systemd.Login.ListSessions", &[&[PAUL], &[PAUL], &[&PAUL.replace(r#""user""#, &format!("{:?}", "user".repeat(1 << 19)))]]);
    assert_eq!(f.call(1000, RESTART).0, [failed("unknown")]);
}

/// Thousands of lines of people's do not hide the system's, which comes last.
#[test]
fn thousands_of_lines_hide_none() {
    let f = Fake::new();
    let lines = vec![more(&line(1000, r#""shutdown""#, "block")); 3000];
    let all = |last: &str| lines.iter().map(|l| l.as_str()).chain([last]).map(String::from).collect::<Vec<_>>();
    let says = |v: Vec<String>| f.says(LINES, &[&v.iter().map(|l| l.as_str()).collect::<Vec<_>>()]);
    says(all(&line(0, r#""shutdown""#, "block")));
    assert_eq!(f.call(1000, RESTART).0, [HELD]);
    assert!(f.orders().is_empty());
    says(all(&line(1000, r#""sleep""#, "block")));
    assert_eq!(f.call(1000, RESTART).0[0], begun());
}

/// Two people who are not signed in any more, one of whom only programs are
/// left and one whose session is closing: the computer may stop, with a line
/// of theirs or without.
#[test]
fn who_is_not_signed_in_any_more_holds_nobody() {
    let f = Fake::new();
    let sessions = [
        more(PAUL),
        more(&PAUL.replace("1000", "1002").replace(r#""user""#, r#""manager""#)),
        PAUL.replace("1000", "1003").replace(r#""active""#, r#""closing""#),
    ];
    let sessions: Vec<&str> = sessions.iter().map(|s| s.as_str()).collect();
    for (lines, skip) in [("{}".into(), false), (line(1002, r#""shutdown""#, "block"), true), (line(1003, r#""shutdown""#, "block"), true)] {
        f.says("io.systemd.Login.ListSessions", &[&[PAUL], &[PAUL], &sessions]);
        f.says(LINES, &[&[&lines]]);
        assert_eq!(f.call(1000, RESTART).0[0], begun(), "{lines}");
        assert!(f.orders().last().unwrap().contains(&format!(r#""skipInhibitors":{skip}"#)), "{lines}");
    }
}

/// Another's connection that says nothing is answered without waiting for it
/// to speak. This shows the order of the two and no more: that its place is
/// then free, and the person at the screen served, is seen on the image (LV2,
/// `silent`), since a place is held by a checked caller, which no test here
/// can make.
#[test]
fn another_is_answered_before_anything_is_read() {
    let f = Fake::new();
    let (_silent, mut its) = UnixStream::pair().unwrap();
    let t = Instant::now();
    assert_eq!(f.service(3).serve(&mut its, 1001), Some(Answer::NotAllowed {}));
    assert!(t.elapsed() < READ_TIME / 2, "{:?}", t.elapsed());
}

/// A call over the bound is answered, whether or not it ever ends; one that
/// is cut short is closed without a word.
#[test]
fn a_call_too_long_is_told_so() {
    let f = Fake::new();
    let long = |n: usize| [&message(&RESTART)[..], &b" ".repeat(n - message(&RESTART).len())].concat();
    for (sent, answer) in [
        ([long(CALL_MAX + 1), vec![0]].concat(), Some(Answer::BadRequest {})),
        (long(3 * CALL_MAX), Some(Answer::BadRequest {})),
        (long(CALL_MAX), None),
    ] {
        let (mut mine, mut its) = UnixStream::pair().unwrap();
        std::io::Write::write_all(&mut mine, &sent).unwrap();
        mine.shutdown(std::net::Shutdown::Write).unwrap();
        assert_eq!(f.service(3).serve(&mut its, 1000), answer, "{}", sent.len());
    }
    assert!(f.orders().is_empty());
    // The longest there may be is a call like any other.
    let (mut mine, mut its) = UnixStream::pair().unwrap();
    write_message(&mut mine, &long(CALL_MAX), WRITE_TIME).unwrap();
    f.service(1).serve(&mut its, 1000);
    assert_eq!(f.orders().len(), 1);
}

/// With nobody else signed in, no name is asked for: nothing stands between
/// the look at who is there and the order.
#[test]
fn the_order_follows_the_look_at_once() {
    let f = Fake::new();
    // Root and the sign-in screen are nobody to ask about.
    f.says("io.systemd.Login.ListSessions", &[&[PAUL], &[PAUL], &[&more(PAUL), &more(&PAUL.replace("1000", "0")), &PAUL.replace("1000", "120").replace(r#""user""#, r#""greeter""#)]]);
    assert_eq!(f.call(1000, RESTART).0[0], begun());
    let asked = f.asked.lock().unwrap().iter().map(|a| serde_json::from_str::<serde_json::Value>(a).unwrap()["method"].as_str().unwrap().rsplit('.').next().unwrap().to_string()).collect::<Vec<_>>();
    assert_eq!(asked[asked.len() - 3..], ["ListInhibitors", "ListSessions", "Reboot"]);
    assert!(!asked.contains(&"ListUsers".to_string()));
}

/// A login service that does not answer: one time for all the questions, and
/// for a connection that is not even taken.
#[test]
fn the_questions_have_one_end() {
    for method in ["io.systemd.Login.ListSeats", "io.systemd.Login.ListSessions", LINES, "io.systemd.Login.ListUsers"] {
        // The names are asked for only with someone else there.
        let f = if method.ends_with("ListUsers") { Fake::new().with_marie() } else { Fake::new() };
        f.says(method, &[&[HANGS]]);
        let svc = Service { ask_time: Duration::from_secs(2), ..f.service(3) };
        let (mut mine, mut its) = UnixStream::pair().unwrap();
        write_message(&mut mine, &message(&RESTART), WRITE_TIME).unwrap();
        let t = Instant::now();
        assert_eq!(svc.serve(&mut its, 1000), Some(Answer::Failed { reason: Reason::Unknown }), "{method}");
        assert!((1900..9000).contains(&t.elapsed().as_millis()), "{method}: {:?}", t.elapsed());
        assert!(f.orders().is_empty());
    }
    // Each is slow, none is too slow, and together they are.
    let f = Fake::new();
    f.says("io.systemd.Login.ListSessions", &[&[&format!("{SLOW}{PAUL}")]]);
    f.says(LINES, &[&[&format!("{SLOW}{{}}")]]);
    assert_eq!(f.call(1000, RESTART).0[0], begun());
    let svc = Service { ask_time: Duration::from_secs(2), ..f.service(3) };
    let (mut mine, mut its) = UnixStream::pair().unwrap();
    write_message(&mut mine, &message(&RESTART), WRITE_TIME).unwrap();
    assert_eq!(svc.serve(&mut its, 1000), Some(Answer::Failed { reason: Reason::Unknown }));
    assert_eq!(f.orders().len(), 1);
    // Its queue is full: nobody takes the connection.
    let f = Fake::new();
    let l = UnixListener::bind(f.dir.join("full")).unwrap();
    // SAFETY: a listening socket of ours; its queue is made as short as can be.
    assert_eq!(unsafe { libc::listen(l.as_raw_fd(), 0) }, 0);
    let _first = UnixStream::connect(f.dir.join("full")).unwrap();
    let t = Instant::now();
    let e = Login { socket: f.dir.join("full") }.at_the_screen(t + Duration::from_millis(400)).unwrap_err();
    assert!(e.is_unsent && (350..9000).contains(&t.elapsed().as_millis()), "{e:?} {:?}", t.elapsed());
    // An order that was never sent was not taken; one without a reply may be.
    let nobody = Login { socket: f.dir.join("nobody") };
    assert!(matches!(nobody.stop(How::Restart, false), Err(NotTaken::Refused(_))));
}

/// With Marie signed in too, no call of Paul's restarts or shuts down, and
/// what she is doing is in no answer.
#[test]
fn others_take_an_administrator() {
    for how in [How::Restart, How::ShutDown] {
        for lines in ["{}", &line(1001, r#""shutdown""#, "block"), &line(1000, r#""shutdown""#, "block")] {
            let f = Fake::new().with_marie();
            f.says(LINES, &[&[lines]]);
            assert_eq!(f.call(1000, Call::Stop(how)).0, [needed(&["marie"])], "{how:?} {lines}");
            assert!(f.orders().is_empty());
        }
    }
    // The system's line is said first: an administrator would not help.
    let f = Fake::new().with_marie();
    f.says(LINES, &[&[&line(0, r#""shutdown""#, "block")]]);
    assert_eq!(f.call(1000, RESTART).0, [HELD]);
    // Signed out between the two lists: known by the number.
    let f = Fake::new().with_marie();
    f.says("io.systemd.Login.ListUsers", &[&[PAUL_USER]]);
    assert_eq!(f.call(1000, RESTART).0, [needed(&["1001"])]);
    // The one that once went past the others is no call any more.
    let f = Fake::new().with_marie();
    let (mut mine, mut its) = UnixStream::pair().unwrap();
    write_message(&mut mine, br#"{"method":"com.rougeos.Leave.Restart","parameters":{"evenWithOthers":true},"more":true}"#, WRITE_TIME).unwrap();
    assert_eq!(f.service(3).serve(&mut its, 1000), Some(Answer::BadRequest {}));
    // Alone, each is the login service's own order.
    let f = Fake::new();
    assert_eq!(f.call(1000, Call::Stop(How::ShutDown)).0[0], begun());
    assert_eq!(f.orders(), [r#"{"method":"io.systemd.Shutdown.PowerOff","parameters":{"skipInhibitors":false},"more":false}"#]);
    // Someone who signs in while the order is refused for a line is seen at
    // the second look.
    let f = Fake::new().with_marie();
    f.says("io.systemd.Login.ListSessions", &[&[PAUL], &[PAUL], &[PAUL], &[&more(PAUL), &PAUL.replace("1000", "1001")]]);
    f.says("io.systemd.Shutdown.Reboot", &[&[r#"{"error":"io.systemd.Shutdown.BlockedByInhibitor","parameters":{}}"#]]);
    assert_eq!(f.call(1000, RESTART).0, [needed(&["marie"])]);
    assert_eq!(f.orders().len(), 1);
}

#[test]
fn a_line_that_comes_between_is_named() {
    let f = Fake::new();
    let none = r#"{"error":"io.systemd.Login.NoSuchInhibitor","parameters":{}}"#; // the other way to say so
    f.says(LINES, &[&[none], &[&line(0, r#""shutdown""#, "block")]]);
    f.says("io.systemd.Shutdown.Reboot", &[&[r#"{"error":"io.systemd.Shutdown.BlockedByInhibitor","parameters":{"who":"W","why":"Y"}}"#]]);
    assert_eq!(f.call(1000, RESTART).0, [HELD]);
    assert_eq!(f.orders().len(), 1);
    f.says(LINES, &[&[none]]);
    assert_eq!(f.call(1000, RESTART).0, [failed("refused")], "refused twice for a line nobody sees");
    assert_eq!(f.orders().len(), 3);
}

#[test]
fn a_restart_that_does_not_happen_is_said() {
    let f = Fake::new();
    // It prepares for a second, then the login service takes it back.
    f.program("busctl", "n=$(cat $0.n 2>/dev/null || echo 0); echo $((n + 1)) > $0.n; [ $n -lt 2 ] && echo b true || echo b false");
    let (r, t) = f.call(1000, RESTART);
    assert_eq!(r, [begun(), failed("takenBack")]);
    assert!(t < Duration::from_secs(9), "{t:?}");
    // No word, no bus, or a login service that started again: the time.
    for busctl in ["echo b false", "exit 1", "exec sleep 60", "echo b true"] {
        f.program("busctl", busctl);
        let (r, t) = f.call(1000, RESTART);
        assert_eq!(r, [begun(), failed("notYet")], "{busctl}");
        assert!((3000..9000).contains(&t.as_millis()), "{busctl}: {t:?}");
    }
    f.says("io.systemd.Shutdown.Reboot", &[&[r#"{"error":"io.systemd.System","parameters":{"errno":13}}"#]]);
    assert_eq!(f.call(1000, RESTART).0, [failed("refused")]);
    for maybe in [&[][..], &[r#"{"error":"io.systemd.Shutdown.AlreadyInProgress","parameters":{}}"#]] {
        f.says("io.systemd.Shutdown.Reboot", &[maybe]);
        assert_eq!(f.call(1000, RESTART).0, [failed("notYet")]);
    }
}

#[test]
fn a_sign_out_that_does_not_happen_is_said() {
    let f = Fake::new();
    f.program("systemctl", "echo \"$@\" > $0.args; exit 1");
    let (r, t) = f.call(1000, Call::SignOut);
    assert_eq!(r, [begun(), failed("signOutFailed")]);
    assert!(t < Duration::from_secs(5), "{t:?}");
    assert_eq!(std::fs::read_to_string(f.dir.join("systemctl.args")).unwrap(), "--no-ask-password start rouge-leave-signout@paul.service\n");
    f.program("systemctl", "exit 0");
    let (r, t) = f.call(1000, Call::SignOut);
    assert_eq!(r, [begun(), failed("stillSignedIn")]);
    assert!((1000..9000).contains(&t.as_millis()), "{t:?}");
    f.program("systemctl", "exec sleep 60");
    let (r, t) = f.call(1000, Call::SignOut);
    assert_eq!(r, [begun(), failed("notYet")]);
    assert!((3000..9000).contains(&t.as_millis()), "{t:?}");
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
    for call in [Call::SignOut, RESTART] {
        let (mut mine, mut its) = UnixStream::pair().unwrap();
        write_message(&mut mine, &message(&call), WRITE_TIME).unwrap();
        let t = Instant::now();
        let gone = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(400));
            drop(mine);
        });
        assert_eq!(f.service(30).serve(&mut its, 1000), None);
        assert!((400..9000).contains(&t.elapsed().as_millis()), "{:?}", t.elapsed());
        gone.join().unwrap();
    }
}
