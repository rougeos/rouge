//! The whole of a call but its first check (the caller's, which is
//! rouge-peer's and needs a real one), with a login service, a `systemctl`
//! and a `busctl` of the test's own.

use super::*;
use messages::Why;
use std::cell::Cell;
use std::os::fd::OwnedFd;
use std::os::unix::fs::MetadataExt;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::UnixListener;
use std::sync::atomic::Ordering;

const PAUL: &str = r#"{"parameters":{"context":{"UID":1000,"Class":"user","Remote":false},"runtime":{"Id":"4","State":"active"}}}"#;
/// The sign-in screen's own session, in front.
const SIGN_IN: &str = r#"{"parameters":{"context":{"UID":849,"Class":"greeter","Remote":false},"runtime":{"Id":"4","State":"active"}}}"#;
const PAUL_USER: &str = r#"{"parameters":{"context":{"UID":1000,"Name":"paul"},"runtime":{}}}"#;

/// What the sign-out's unit is like while its job runs.
const UNDER_WAY: &str = "echo Job=71; echo ActiveState=activating";
/// The clock that stands still in a sleep, from the first look at it on.
static AWAKE: std::sync::LazyLock<Instant> = std::sync::LazyLock::new(Instant::now);
/// In place of a reply: none comes, and the connection stays open.
const HANGS: &str = "hangs";
/// In front of a reply: it comes after 0.7 s.
const SLOW: &str = "slow ";

/// A program of the sign-in screen's user: its number, and the session it runs
/// in, by its PAM service, its leader and its state.
#[derive(Clone, Copy)]
struct Program {
    pid: Option<i32>,
    session: Option<(&'static str, i32, &'static str)>,
}
const COMPOSITOR: Program = Program { pid: Some(7), session: Some(("rouge-greeter", 7, "active")) };
thread_local! {
    /// Which one makes the calls that this thread serves.
    static CALLER: Cell<Program> = const { Cell::new(COMPOSITOR) };
}
/// What `svc` says to `message` of such a program.
fn once_by(program: Program, svc: &Service, message: &[u8]) -> Vec<String> {
    CALLER.set(program);
    let all = once(svc, SIGN_IN_SCREEN, message);
    CALLER.set(COMPOSITOR);
    all
}

impl session::Peer for Program {
    fn uid(&self) -> Option<u32> {
        Some(SIGN_IN_SCREEN)
    }
    fn pid(&self) -> Option<i32> {
        self.pid
    }
    fn session(&self) -> Option<session::Session> {
        self.session.map(|(service, leader, state)| session::Session { id: "4".into(), service: service.into(), uid: SIGN_IN_SCREEN, leader, state: state.into() })
    }
}

/// A folder of the test's own, with the login service's socket in it.
struct Fake {
    dir: PathBuf,
    /// The replies to each method; a list of lists is one a call, the last
    /// for every call after.
    replies: Arc<Mutex<HashMap<&'static str, Vec<Vec<String>>>>>,
    asked: Arc<Mutex<Vec<String>>>,
    /// How many milliseconds the computer has slept.
    slept: Arc<AtomicUsize>,
}

impl Fake {
    /// Paul (1000) is at the screen, alone, and nothing holds the computer.
    fn new() -> Fake {
        static N: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!("rouge-leave-{}-{}", std::process::id(), N.fetch_add(1, Ordering::Relaxed)));
        std::fs::create_dir_all(dir.join("seats")).unwrap();
        std::fs::create_dir(dir.join("sessions")).unwrap();
        let l = UnixListener::bind(dir.join("login")).unwrap();
        let f = Fake { dir, replies: Arc::default(), asked: Arc::default(), slept: Arc::default() };
        let (replies, asked) = (f.replies.clone(), f.asked.clone());
        std::thread::spawn(move || {
            let mut open = Vec::new();
            for s in l.incoming() {
                let mut s = s.unwrap();
                let Ok(b) = read_message(&mut s, 4096, Duration::from_secs(60)) else { continue };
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
                    let _ = write_message(&mut s, r.as_bytes(), Duration::from_secs(60));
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
        f.signs_out("exit 0", UNDER_WAY);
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

    /// A `systemctl` that does `start` when it is told to start the unit, and
    /// `show` when it is asked about it.
    fn signs_out(&self, start: &str, show: &str) {
        self.program("systemctl", &format!("if [ \"$1\" = show ]; then {show}; else echo \"$@\" > $0.args; {start}; fi"));
    }

    /// The sign-in screen is in front, and nobody is signed in.
    fn at_sign_in() -> Fake {
        let f = Fake::new();
        f.says(SESSIONS, &[&[SIGN_IN]]);
        f.says("io.systemd.Login.ListUsers", &[&["{}"]]);
        f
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
                    r#"{"parameters":{"context":{"UID":1002,"Class":"manager"},"runtime":{"State":"closing"}},"continues":true}"#,
                    r#"{"parameters":{"context":{"UID":1003,"Class":"user"},"runtime":{"State":"closing"}},"continues":true}"#,
                    r#"{"parameters":{"context":{"UID":0,"Class":"user_early"},"runtime":{"State":"active"}},"continues":true}"#,
                    r#"{"parameters":{"context":{"UID":120,"Class":"greeter"},"runtime":{"State":"online"}}}"#,
                ],
            ],
        );
        self.says("io.systemd.Login.ListUsers", &[&[r#"{"parameters":{"context":{"UID":1000,"Name":"paul"}},"continues":true}"#, r#"{"parameters":{"context":{"UID":1001,"Name":"marie"}}}"#]]);
        self
    }

    /// It gives a sign-out and a stop `seconds`. These tests run where images
    /// are built, on machines that may stand still for seconds: so what ends
    /// by itself gets thirty, and no limit is there but to end what hangs.
    fn service(&self, seconds: u64) -> Service {
        let slept = self.slept.clone();
        Service {
            login: Login { socket: self.dir.join("login") },
            systemctl: self.dir.join("systemctl"),
            busctl: self.dir.join("busctl"),
            ask_time: Duration::from_secs(60),
            sign_out_time: Duration::from_secs(seconds),
            stop_time: Duration::from_secs(seconds),
            prepared_time: Duration::from_secs(600),
            question_time: Duration::from_secs(600),
            seats: self.dir.join("seats"),
            sessions: self.dir.join("sessions"),
            // Nobody listens there, but in the tests of the question.
            question: self.dir.join("question"),
            now: Box::new(move || {
                let (awake, slept) = (AWAKE.elapsed(), Duration::from_millis(slept.load(Ordering::SeqCst) as u64));
                Moment::of(awake, awake + slept, awake)
            }),
            is_theirs: |_, _| true,
            peer: |_| Box::new(CALLER.get()),
            prepared: Mutex::default(),
        }
    }

    /// As the login service writes a seat's file, or a session's.
    fn writes_the_seat(&self) {
        self.writes("seats/seat0");
    }
    fn writes(&self, file: &str) {
        std::fs::write(self.dir.join("new"), "").unwrap();
        std::fs::rename(self.dir.join("new"), self.dir.join(file)).unwrap();
    }

    /// What is begun fails soon after: a stop is taken back, a sign-out ends
    /// with an error.
    fn ends_soon(self) -> Fake {
        self.program("busctl", "if [ -e $0.2 ]; then echo b false; else : > $0.2; echo b true; fi");
        self.signs_out("exit 0", "echo ActiveState=failed");
        self
    }

    fn has_asked(&self, method: &str) -> bool {
        self.asked.lock().unwrap().iter().any(|a| a.contains(method))
    }

    /// Make `call` as `uid`; what came back, and after how long the last.
    fn call(&self, uid: u32, call: Call) -> (Vec<String>, Duration) {
        replies(&self.service(3), uid, true, sent(&message(&call)))
    }

    /// The same for Paul's call that ends by itself, long before its time.
    fn call_that_ends(&self, call: Call) -> (Vec<String>, Duration) {
        replies(&self.service(30), 1000, true, sent(&message(&call)))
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

/// A connection, the caller's end first, on which `message` has been sent.
fn sent(message: &[u8]) -> (UnixStream, UnixStream) {
    let (mut mine, its) = UnixStream::pair().unwrap();
    write_message(&mut mine, message, WRITE_TIME).unwrap();
    (mine, its)
}

/// What the caller reads from its end until the other is closed, reply by
/// reply, each with its NUL there, and after how long it is closed.
fn replies(svc: &Service, uid: u32, is_user_unsandboxed: bool, (mut mine, mut its): (UnixStream, UnixStream)) -> (Vec<String>, Duration) {
    let t = Instant::now();
    svc.attend(&mut its, uid, is_user_unsandboxed);
    let took = t.elapsed();
    drop(its);
    // Turned away before its message was read, a caller gets the answer,
    // then a reset: what came before the error counts.
    let mut all = Vec::new();
    let _ = mine.read_to_end(&mut all);
    let all = String::from_utf8(all).unwrap();
    assert!(all.is_empty() || all.ends_with('\0'), "a reply without its end: {all}");
    (all.split_terminator('\0').map(Into::into).collect(), took)
}

fn message(call: &Call) -> Vec<u8> {
    let method = match call {
        Call::SignOut => "SignOut",
        Call::Stop(How::Restart) => "Restart",
        Call::Stop(How::ShutDown) => "ShutDown",
    };
    format!(r#"{{"method":"com.rougeos.Leave.{method}","more":true}}"#).into_bytes()
}
/// The same call, to be prepared.
fn preparing(call: &Call) -> Vec<u8> {
    let what = match call {
        Call::SignOut => "signOut",
        Call::Stop(How::Restart) => "restart",
        Call::Stop(How::ShutDown) => "shutDown",
    };
    format!(r#"{{"method":"com.rougeos.Leave.Prepare","parameters":{{"what":"{what}"}},"more":true}}"#).into_bytes()
}
/// A connection of Paul's on which `call` is prepared: his end.
fn prepared(svc: &Arc<Service>, call: &Call) -> UnixStream {
    prepared_by(1000, svc, call)
}
fn prepared_by(uid: u32, svc: &Arc<Service>, call: &Call) -> UnixStream {
    let (mut mine, mut its) = sent(&preparing(call));
    let svc = svc.clone();
    std::thread::spawn(move || svc.attend(&mut its, uid, true));
    assert_eq!(read_message(&mut mine, 4096, Duration::from_secs(60)).unwrap(), READY);
    mine
}
/// What he hears from there on, until it is closed.
fn rest(mut mine: UnixStream) -> Vec<String> {
    mine.set_read_timeout(Some(Duration::from_secs(60))).unwrap();
    let mut all = String::new();
    if let Err(e) = mine.read_to_string(&mut all) {
        assert_eq!(e.kind(), std::io::ErrorKind::ConnectionReset, "it stays open");
    }
    all.split_terminator('\0').map(Into::into).collect()
}
/// The same, once he has sent `message`.
fn then(mut mine: UnixStream, message: &[u8]) -> Vec<String> {
    write_message(&mut mine, message, WRITE_TIME).unwrap();
    rest(mine)
}
fn failed(why: &str) -> String {
    format!(r#"{{"error":"com.rougeos.Leave.Failed","parameters":{{"reason":"{why}"}}}}"#)
}
fn begun() -> String {
    String::from_utf8(BEGUN.to_vec()).unwrap()
}
fn needed(people: &[&str]) -> String {
    let people = serde_json::to_string(people).unwrap();
    format!(r#"{{"error":"com.rougeos.Leave.AdministratorNeeded","parameters":{{"people":{people},"more":0}}}}"#)
}
fn line(uid: u32, what: &str, mode: &str) -> String {
    format!(r#"{{"parameters":{{"context":{{"What":[{what}],"Who":"W","Why":"Y","Mode":"{mode}","UID":{uid}}},"runtime":{{}}}}}}"#)
}
const NOT_ALLOWED: &str = r#"{"error":"com.rougeos.Leave.NotAllowed","parameters":{}}"#;
const BAD_REQUEST: &str = r#"{"error":"com.rougeos.Leave.BadRequest","parameters":{}}"#;
const RESTART: Call = Call::Stop(How::Restart);
const HELD: &str = r#"{"error":"com.rougeos.Leave.Held","parameters":{"lines":[{"who":"W","why":"Y"}]}}"#;
const LINES: &str = "io.systemd.Login.ListInhibitors";
const SESSIONS: &str = "io.systemd.Login.ListSessions";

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
    // An app of theirs in a sandbox: nothing is even asked.
    let f = Fake::new();
    assert_eq!(replies(&f.service(3), 1000, false, sent(&message(&RESTART))).0, [NOT_ALLOWED]);
    assert!(f.asked.lock().unwrap().is_empty());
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

/// Two people who are signing out, one whose service manager is ending and one
/// whose session is: the computer may stop, with a line of theirs or without.
#[test]
fn who_is_not_signed_in_any_more_holds_nobody() {
    let f = Fake::new();
    let sessions = [
        more(PAUL),
        more(&PAUL.replace("1000", "1002").replace(r#""user""#, r#""manager""#).replace(r#""active""#, r#""closing""#)),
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

/// Marie's desktop has crashed and is started again: for some seconds she has
/// no session but her service manager's, with her programs under it.
#[test]
fn whose_desktop_starts_again_is_signed_in() {
    for class in ["manager", "manager-early"] {
        for state in ["active", "online", "opening"] {
            let f = Fake::new().with_marie();
            let hers = |class: &str, state: &str| PAUL.replace("1000", "1001").replace(r#""user""#, &format!("{class:?}")).replace(r#""active""#, &format!("{state:?}"));
            f.says("io.systemd.Login.ListSessions", &[&[PAUL], &[PAUL], &[&more(PAUL), &more(&hers("user", "closing")), &hers(class, state)]]);
            assert_eq!(f.call(1000, RESTART).0, [needed(&["marie"])], "{class} {state}");
            assert!(f.orders().is_empty());
        }
    }
    // It puts nobody at the screen.
    let f = Fake::new();
    f.says("io.systemd.Login.ListSessions", &[&[&PAUL.replace(r#""user""#, r#""manager""#)]]);
    assert_eq!(f.call(1000, RESTART).0, [NOT_ALLOWED]);
}

/// Another's connection that says nothing is answered without waiting for it
/// to speak. This shows the order of the two and no more: that its place is
/// then free, and the person at the screen served, is seen on the image (LV2,
/// `silent`), since a place is held by a checked caller, which no test here
/// can make.
#[test]
fn another_is_answered_before_anything_is_read() {
    let f = Fake::new();
    // Read first, it would be closed without a word.
    assert_eq!(replies(&f.service(3), 1001, true, UnixStream::pair().unwrap()).0, [NOT_ALLOWED]);
}

/// A call over the bound is answered, whether or not it ever ends; one that
/// is cut short is closed without a word.
#[test]
fn a_call_too_long_is_told_so() {
    let f = Fake::new();
    let long = |n: usize| [&message(&RESTART)[..], &b" ".repeat(n - message(&RESTART).len())].concat();
    for (sent, answer) in [
        ([long(CALL_MAX + 1), vec![0]].concat(), &[BAD_REQUEST][..]),
        (long(3 * CALL_MAX), &[BAD_REQUEST]),
        (long(CALL_MAX), &[]),
    ] {
        let (mut mine, its) = UnixStream::pair().unwrap();
        std::io::Write::write_all(&mut mine, &sent).unwrap();
        mine.shutdown(std::net::Shutdown::Write).unwrap();
        assert_eq!(replies(&f.service(3), 1000, true, (mine, its)).0, answer, "{}", sent.len());
    }
    assert!(f.orders().is_empty());
    // The longest there may be is a call like any other.
    assert_eq!(replies(&f.service(1), 1000, true, sent(&long(CALL_MAX))).0[0], begun());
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
        let (r, t) = replies(&svc, 1000, true, sent(&message(&RESTART)));
        assert_eq!(r, [failed("unknown")], "{method}");
        assert!((1900..50_000).contains(&t.as_millis()), "{method}: {t:?}");
        assert!(f.orders().is_empty());
    }
    // Each is slow, none is too slow, and together they are.
    let f = Fake::new();
    f.says("io.systemd.Login.ListSessions", &[&[&format!("{SLOW}{PAUL}")]]);
    f.says(LINES, &[&[&format!("{SLOW}{{}}")]]);
    assert_eq!(f.call(1000, RESTART).0[0], begun());
    let svc = Service { ask_time: Duration::from_secs(2), ..f.service(3) };
    assert_eq!(replies(&svc, 1000, true, sent(&message(&RESTART))).0, [failed("unknown")]);
    assert_eq!(f.orders().len(), 1);
    // Its queue is full: nobody takes the connection.
    let f = Fake::new();
    let l = UnixListener::bind(f.dir.join("full")).unwrap();
    // SAFETY: a listening socket of ours; its queue is made as short as can be.
    assert_eq!(unsafe { libc::listen(l.as_raw_fd(), 0) }, 0);
    let _first = UnixStream::connect(f.dir.join("full")).unwrap();
    let t = Instant::now();
    let e = Login { socket: f.dir.join("full") }.at_the_screen(t + Duration::from_millis(400)).unwrap_err();
    assert!(e.is_unsent && (350..50_000).contains(&t.elapsed().as_millis()), "{e:?} {:?}", t.elapsed());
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
    let past = sent(br#"{"method":"com.rougeos.Leave.Restart","parameters":{"evenWithOthers":true},"more":true}"#);
    assert_eq!(replies(&f.service(3), 1000, true, past).0, [BAD_REQUEST]);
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

/// The order took its time, was refused for a line, and is not simply given again.
#[test]
fn before_a_second_order_all_is_looked_at_as_before_the_first() {
    let blocked = r#"{"error":"io.systemd.Shutdown.BlockedByInhibitor","parameters":{}}"#;
    // Somebody else is in front, and the caller's session is still there.
    for (caller, session, behind) in [(1000, PAUL, session(1000, "user", "online")), (SIGN_IN_SCREEN, SIGN_IN, session(849, "greeter", "online"))] {
        let f = Fake::new();
        f.says("io.systemd.Shutdown.Reboot", &[&[blocked], &["{}"]]);
        f.says(SESSIONS, &[&[session], &[session], &[session], &[&behind]]);
        assert_eq!(f.call(caller, RESTART).0, [NOT_ALLOWED], "{caller}");
        assert_eq!(f.orders().len(), 1);
    }
    // The first one's time is not taken from the looks after it.
    assert!(once_in_five(|| {
        let f = Fake::new();
        f.says("io.systemd.Shutdown.Reboot", &[&[&format!("{SLOW}{blocked}")]]);
        f.says(LINES, &[&["{}"], &[&line(0, r#""shutdown""#, "block")]]);
        let svc = Service { ask_time: Duration::from_millis(600), ..f.service(3) };
        replies(&svc, 1000, true, sent(&message(&RESTART))).0 == [HELD]
    }));
}

#[test]
fn a_restart_that_does_not_happen_is_said() {
    let f = Fake::new();
    // It prepares for two seconds, then the login service takes it back.
    f.program("busctl", "n=$(cat $0.n 2>/dev/null || echo 0); echo $((n + 1)) > $0.n; [ $n -lt 4 ] && echo b true || echo b false");
    assert_eq!(f.call_that_ends(RESTART).0, [begun(), failed("takenBack")]);
    // No word, no bus, or a login service that started again: the time.
    // The right words from one that failed are none.
    let failing = "n=$(cat $0.m 2>/dev/null || echo 0); echo $((n + 1)) > $0.m; [ $n -lt 2 ] && echo b true || { echo b false; exit 1; }";
    for busctl in ["echo b false", "exit 1", "exec sleep 60", "echo b true", failing] {
        f.program("busctl", busctl);
        let (r, t) = f.call(1000, RESTART);
        assert_eq!(r, [begun(), failed("notYet")], "{busctl}");
        assert!((3000..50_000).contains(&t.as_millis()), "{busctl}: {t:?}");
    }
    f.says("io.systemd.Shutdown.Reboot", &[&[r#"{"error":"io.systemd.System","parameters":{"errno":13}}"#]]);
    assert_eq!(f.call(1000, RESTART).0, [failed("refused")]);
    let busy = r#"{"error":"io.systemd.Shutdown.AlreadyInProgress","parameters":{}}"#;
    for maybe in [&[][..], &[busy]] {
        f.says("io.systemd.Shutdown.Reboot", &[maybe]);
        assert_eq!(f.call(1000, RESTART).0, [failed("notYet")]);
    }
    // What it is busy with is a sleep: no restart will come of it.
    f.program("busctl", "echo b false");
    assert_eq!(f.call(1000, RESTART).0, [failed("unknown")]);
}

#[test]
fn a_sign_out_that_does_not_happen_is_said() {
    let f = Fake::new();
    // With and without the line for "no job", which systemctl may leave out.
    for no_job in ["echo Job=0", "echo Job=", "true"] {
        // It fails after a second: the failure before it, from an earlier
        // sign-out, is not read as this one's.
        f.signs_out("rm -f $0.n", &format!("if [ -e $0.n ]; then {no_job}; else echo Job=71; touch $0.n; fi; echo ActiveState=failed"));
        let (r, t) = f.call_that_ends(Call::SignOut);
        assert_eq!(r, [begun(), failed("signOutFailed")]);
        assert!(t.as_millis() >= 500, "{t:?}");
        assert_eq!(std::fs::read_to_string(f.dir.join("systemctl.args")).unwrap(), "--no-ask-password --no-block start rouge-leave-signout@paul.service\n");
        f.signs_out("exit 0", &format!("{no_job}; echo ActiveState=inactive"));
        let (r, t) = f.call_that_ends(Call::SignOut);
        assert_eq!(r, [begun(), failed("stillSignedIn")]);
        assert!(t >= LAST_MOMENT, "{t:?}");
    }
    // It takes long, or the service manager does not say how it is.
    for show in [UNDER_WAY, "exit 1", "echo Job=0; echo ActiveState=failed; exit 1", "echo Job=0", "echo ActiveState=deactivating", "exec sleep 60"] {
        f.signs_out("exit 0", show);
        let (r, t) = f.call(1000, Call::SignOut);
        assert_eq!(r, [begun(), failed("notYet")], "{show}");
        assert!((3000..50_000).contains(&t.as_millis()), "{show}: {t:?}");
    }
}

/// "Begun" waits for the service manager to take the job: a start that is
/// refused, or never answered, was none.
#[test]
fn a_sign_out_that_is_not_taken_has_not_begun() {
    let f = Fake::new();
    f.signs_out("echo 'Failed to start rouge-leave-signout@paul.service: Access denied' >&2; exit 4", "echo ActiveState=inactive");
    assert_eq!(f.call_that_ends(Call::SignOut).0, [failed("refused")]);
    f.signs_out("exec sleep 60", "echo ActiveState=inactive");
    let (r, t) = f.call(1000, Call::SignOut);
    assert_eq!(r, [failed("notYet")]);
    assert!((3000..50_000).contains(&t.as_millis()), "{t:?}");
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
        let (mine, mut its) = sent(&message(&call));
        let t = Instant::now();
        let gone = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(400));
            drop(mine);
        });
        assert_eq!(f.service(30).serve(&mut its, 1000, &mut None, None), None);
        assert!((400..25_000).contains(&t.elapsed().as_millis()), "{:?}", t.elapsed());
        gone.join().unwrap();
    }
}

const CALLS: [Call; 3] = [Call::SignOut, RESTART, Call::Stop(How::ShutDown)];

/// The same questions in the same order, and the same answers, but nothing
/// is begun.
#[test]
fn prepared_is_looked_at_as_the_call_itself() {
    let says = |method, reply: &str| {
        let f = Fake::new();
        f.says(method, &[&[reply]]);
        f
    };
    let fakes: [&dyn Fn() -> Fake; 7] = [
        &Fake::new,
        &|| Fake::new().with_marie(),
        &|| says(LINES, &line(0, r#""shutdown""#, "block")),
        &|| says(LINES, "nonsense"),
        &|| says("io.systemd.Login.ListUsers", &PAUL_USER.replace("paul", "../x")),
        &|| says("io.systemd.Login.ListSessions", &PAUL.replace("active", "closing")),
        &|| says("io.systemd.Login.ListSeats", "{}"),
    ];
    let mut n = 0;
    for fake in fakes {
        for call in CALLS {
            let (one, two) = (fake().ends_soon(), fake());
            let its = one.call_that_ends(call).0;
            // The caller is gone after its message: nothing is left of it.
            let svc = two.service(30);
            let ends = sent(&preparing(&call));
            ends.0.shutdown(std::net::Shutdown::Write).unwrap();
            let first = replies(&svc, 1000, true, ends).0;
            let (asked, by_itself) = (two.asked.lock().unwrap().clone(), one.asked.lock().unwrap().clone());
            if its[0] == begun() {
                n += 1;
                assert_eq!(first, [std::str::from_utf8(READY).unwrap()]);
            } else {
                assert_eq!(first, its);
                assert_eq!(asked.len(), by_itself.len(), "{call:?}: {asked:?} {by_itself:?}");
            }
            assert!(asked.iter().zip(&by_itself).take(by_itself.len() - one.orders().len()).all(|(a, b)| a == b), "{call:?}: {asked:?} {by_itself:?}");
            assert!(two.orders().is_empty() && !two.dir.join("systemctl.args").exists());
            assert!(svc.prepared.lock().unwrap().is_empty());
        }
    }
    assert_eq!(n, 3 + 1 + 1 + 1 + 2, "ready was said");
}

#[test]
fn what_was_prepared_is_then_done() {
    for call in CALLS {
        let f = Fake::new().ends_soon();
        let mine = prepared(&Arc::new(f.service(30)), &call);
        assert!(f.orders().is_empty() && !f.dir.join("systemctl.args").exists());
        assert_eq!(then(mine, &message(&call)), [begun(), failed(if call == Call::SignOut { "signOutFailed" } else { "takenBack" })]);
        assert_eq!((f.orders().len(), f.dir.join("systemctl.args").exists()), if call == Call::SignOut { (0, true) } else { (1, false) });
    }
}

#[test]
fn what_came_since_it_was_prepared_stops_it() {
    let f = Fake::new();
    let svc = Arc::new(f.service(30));
    let mine = prepared(&svc, &RESTART);
    f.says(LINES, &[&[&line(0, r#""shutdown""#, "block")]]);
    assert_eq!(then(mine, &message(&RESTART)), [HELD]);
    f.says(LINES, &[&["{}"]]);
    // Somebody else in front, and no file written that says so.
    for call in CALLS {
        let mine = prepared(&svc, &call);
        f.says("io.systemd.Login.ListSessions", &[&[&PAUL.replace("1000", "1001")]]);
        assert_eq!(then(mine, &message(&call)), [NOT_ALLOWED]);
        f.says("io.systemd.Login.ListSessions", &[&[PAUL]]);
    }
    let mine = prepared(&svc, &RESTART);
    let f = f.with_marie();
    assert_eq!(then(mine, &message(&RESTART)), [needed(&["marie"])]);
    // The program that connected is not the one it was.
    let g = Fake::new();
    let mine = prepared(&Arc::new(Service { is_theirs: |_, _| false, ..g.service(30) }), &RESTART);
    assert_eq!(then(mine, &message(&RESTART)), [NOT_ALLOWED]);
    assert!(f.orders().is_empty() && g.orders().is_empty() && !f.dir.join("systemctl.args").exists());
}

/// One message more, and only the call that was prepared.
#[test]
fn nothing_else_follows_what_was_prepared() {
    let f = Fake::new();
    let svc = Arc::new(f.service(30));
    for call in CALLS {
        for other in CALLS.iter().filter(|c| **c != call).map(message).chain([preparing(&call), b"{}".to_vec(), vec![b' '; 5000]]) {
            assert_eq!(then(prepared(&svc, &call), &other), [BAD_REQUEST], "{call:?} {:?}", String::from_utf8_lossy(&other));
        }
    }
    assert!(f.orders().is_empty() && !f.dir.join("systemctl.args").exists());
}

/// A cancel costs the login service no question.
#[test]
fn a_prepared_caller_that_is_gone_is_the_end_of_it() {
    let f = Fake::new();
    let svc = Arc::new(f.service(30));
    let (mut mine, mut its) = sent(&preparing(&RESTART));
    let serving = {
        let svc = svc.clone();
        std::thread::spawn(move || svc.attend(&mut its, 1000, true))
    };
    assert_eq!(read_message(&mut mine, 4096, Duration::from_secs(60)).unwrap(), READY);
    f.asked.lock().unwrap().clear();
    drop(mine);
    serving.join().unwrap();
    assert!(f.asked.lock().unwrap().is_empty() && svc.prepared.lock().unwrap().is_empty());
    // So is one that sent its call and closed at once.
    let (seat, timer) = (Written::watch(&[(&svc.seats, None)]).unwrap(), timer(Duration::from_secs(600)).unwrap());
    let it = Prepared { what: RESTART, seat, yes: None };
    let (mine, its) = sent(&message(&RESTART));
    drop(mine);
    // A program that another test starts holds a copy of it until it runs.
    while !is_gone(&its, Duration::from_millis(5)) {}
    assert!(!svc.wait(&its, &it, &timer));
    // What has arrived is for serve() to answer, whatever else happened.
    let seat = Written::watch(&[(&svc.seats, None)]).unwrap();
    let (_mine, its) = sent(&message(&RESTART));
    f.writes_the_seat();
    assert!(svc.wait(&its, &Prepared { what: RESTART, seat, yes: None }, &timer));
    // One that only sends no more is there, and hears its answer.
    let mut mine = prepared(&svc, &RESTART);
    write_message(&mut mine, &message(&Call::SignOut), WRITE_TIME).unwrap();
    mine.shutdown(std::net::Shutdown::Write).unwrap();
    assert_eq!(rest(mine), [BAD_REQUEST]);
}

/// Away and back counts too: the login service says Paul each time.
#[test]
fn a_change_of_who_is_in_front_ends_what_was_prepared() {
    let f = Fake::new();
    let svc = Arc::new(f.service(30));
    // At once, and not after the ten seconds that a message may take.
    assert!(once_in_five(|| {
        let mine = prepared(&svc, &RESTART);
        let t = Instant::now();
        f.writes_the_seat();
        assert!(rest(mine).is_empty());
        t.elapsed() < Duration::from_secs(5)
    }));
    // While the second message comes, piece by piece.
    let mut mine = prepared(&svc, &RESTART);
    f.asked.lock().unwrap().clear();
    std::io::Write::write_all(&mut mine, b" ").unwrap();
    while !f.has_asked("ListSessions") {
        std::thread::sleep(Duration::from_millis(5));
    }
    f.writes_the_seat();
    assert_eq!(then(mine, &message(&RESTART)), [failed("unknown")]);
    // While the login service is asked, before anything is ready.
    f.says(LINES, &[&[&format!("{SLOW}{{}}")]]);
    f.asked.lock().unwrap().clear();
    std::thread::scope(|t| {
        t.spawn(|| {
            while !f.has_asked("ListInhibitors") {
                std::thread::sleep(Duration::from_millis(5));
            }
            f.writes_the_seat();
        });
        assert!(replies(&svc, 1000, true, sent(&preparing(&RESTART))).0.is_empty());
    });
    assert!(f.orders().is_empty() && svc.prepared.lock().unwrap().is_empty());
    // The folder is made anew: nothing would be told any more.
    let mine = prepared(&svc, &RESTART);
    std::fs::remove_dir_all(f.dir.join("seats")).unwrap();
    std::fs::create_dir(f.dir.join("seats")).unwrap();
    assert!(rest(mine).is_empty());
    // Where the folder cannot be watched nothing is ready.
    std::fs::remove_dir_all(f.dir.join("seats")).unwrap();
    assert_eq!(replies(&svc, 1000, true, sent(&preparing(&RESTART))).0, [failed("unknown")]);
}

#[test]
fn what_was_prepared_ends_by_itself() {
    let f = Fake::new();
    let svc = Arc::new(Service { prepared_time: Duration::from_millis(1500), ..f.service(30) });
    assert!(once_in_five(|| {
        let t = Instant::now();
        assert!(rest(prepared(&svc, &RESTART)).is_empty());
        assert!(t.elapsed() >= svc.prepared_time);
        t.elapsed() < Duration::from_secs(6)
    }));
    assert!(f.orders().is_empty() && svc.prepared.lock().unwrap().is_empty());
}

#[test]
fn one_is_prepared_for_a_person() {
    let f = Fake::new();
    let svc = Arc::new(f.service(30));
    let old = prepared(&svc, &RESTART);
    let new = prepared(&svc, &Call::SignOut);
    assert!(rest(old).is_empty());
    assert_eq!(svc.prepared.lock().unwrap().len(), 1);
    // Marie's, were she in front, would not end Paul's.
    f.says("io.systemd.Login.ListSessions", &[&[&PAUL.replace("1000", "1001")]]);
    let (hers, its) = sent(&preparing(&RESTART));
    hers.shutdown(std::net::Shutdown::Write).unwrap();
    assert_eq!(replies(&svc, 1001, true, (hers, its)).0, [std::str::from_utf8(READY).unwrap()]);
    f.says("io.systemd.Login.ListSessions", &[&[PAUL]]);
    assert_eq!(then(new, &message(&RESTART)), [BAD_REQUEST]);
    assert!(f.orders().is_empty());
}

const YES: &str = r#"{"parameters":{}}"#;
/// A no of the account service's.
fn no(name: &str, field: &str, word: &str) -> String {
    format!(r#"{{"error":"com.rougeos.Question.{name}","parameters":{{"{field}":"{word}"}}}}"#)
}
fn declined(how: &str) -> String {
    format!(r#"{{"error":"com.rougeos.Leave.Declined","parameters":{{"how":"{how}"}}}}"#)
}

/// The account service, for the questions of one test.
struct Accounts(UnixListener);

impl Accounts {
    fn of(f: &Fake) -> Accounts {
        let l = UnixListener::bind(f.dir.join("question")).unwrap();
        l.set_nonblocking(true).unwrap();
        Accounts(l)
    }
    /// The question that waits, if there is one.
    fn next(&self) -> Option<UnixStream> {
        let (s, _) = self.0.accept().ok()?;
        s.set_nonblocking(false).unwrap();
        Some(s)
    }
    fn waits(&self) -> UnixStream {
        let end = Instant::now() + Duration::from_secs(60);
        loop {
            if let Some(question) = self.next() {
                return question;
            }
            assert!(Instant::now() < end, "nobody is asked");
            std::thread::sleep(Duration::from_millis(5));
        }
    }
    /// Paul prepares `call` with Marie signed in: his end, and the question's.
    fn asked(&self, svc: &Arc<Service>, call: &Call) -> (UnixStream, UnixStream) {
        let (mut mine, mut its) = sent(&preparing(call));
        let svc = svc.clone();
        std::thread::spawn(move || svc.attend(&mut its, 1000, true));
        assert_eq!(read_message(&mut mine, 4096, Duration::from_secs(60)).unwrap(), ASKING);
        let mut question = self.waits();
        let said: serde_json::Value = serde_json::from_slice(&read_message(&mut question, 4096, Duration::from_secs(60)).unwrap()).unwrap();
        let what = if *call == RESTART { "restart" } else { "shut_down" };
        assert_eq!(said, serde_json::json!({"method": "com.rougeos.Question.Ask", "parameters": {"what": what, "uid": 1000, "people": [1001]}}));
        (mine, question)
    }
    /// The same, and an administrator says yes: Paul's end, after "ready".
    fn said_yes(&self, svc: &Arc<Service>, call: &Call) -> UnixStream {
        let (mut mine, question) = self.asked(svc, call);
        says(question, YES);
        assert_eq!(read_message(&mut mine, 4096, Duration::from_secs(60)).unwrap(), READY);
        mine
    }
}
fn says(mut question: UnixStream, reply: &str) {
    write_message(&mut question, reply.as_bytes(), WRITE_TIME).unwrap();
}
/// The service took the question back.
fn is_taken_back(mut question: UnixStream) {
    question.set_read_timeout(Some(Duration::from_secs(60))).unwrap();
    assert_eq!(question.read(&mut [0]).unwrap(), 0);
}

#[test]
fn with_an_administrators_yes_it_is_done_past_the_others() {
    for call in [RESTART, Call::Stop(How::ShutDown)] {
        let f = Fake::new().with_marie().ends_soon();
        let (accounts, svc) = (Accounts::of(&f), Arc::new(f.service(30)));
        let mine = accounts.said_yes(&svc, &call);
        assert!(f.orders().is_empty(), "nothing is begun by it");
        // Other sessions are written all the time.
        f.writes("sessions/c7");
        assert_eq!(then(mine, &message(&call)), [begun(), failed("takenBack")]);
        assert_eq!(f.orders().len(), 1);
        // It was for that one: nothing is left of it, and a call that was not
        // prepared asks nobody.
        assert_eq!(once(&svc, 1000, &message(&call)), [needed(&["marie"])]);
        assert!(accounts.next().is_none() && f.orders().len() == 1);
    }
}

#[test]
fn without_a_yes_nothing_happens_and_the_caller_hears_why() {
    let mut all: Vec<(String, String)> = ["declined", "locked", "sleep", "behind", "time", "failed"].map(|how| (no("Declined", "how", how), declined(how))).into();
    all.extend([("screen", needed(&["marie"])), ("no_administrator", needed(&["marie"])), ("busy", failed("busy")), ("failed", failed("unknown"))].map(|(r, a)| (no("NotAsked", "reason", r), a)));
    // What is not a yes, letter for letter, is none.
    for other in [no("Declined", "how", "yes"), no("NotAsked", "reason", "x"), r#"{"error":"com.rougeos.Question.NotAllowed","parameters":{}}"#.into(), r#"{"error":"","parameters":{}}"#.into(),
                  "{}".into(), "x".into(), r#"{"parameters":{"x":1}}"#.into(), r#"{"parameters":{},"continues":true}"#.into(), " ".repeat(5000)] {
        all.push((other, failed("unknown")));
    }
    let f = Fake::new().with_marie();
    let (accounts, svc) = (Accounts::of(&f), Arc::new(f.service(30)));
    for (reply, answer) in all {
        let (mine, question) = accounts.asked(&svc, &RESTART);
        says(question, &reply);
        assert_eq!(rest(mine), [answer], "{}", &reply[..reply.len().min(200)]);
    }
    // The account service ends in the middle of it.
    let (mine, question) = accounts.asked(&svc, &RESTART);
    drop(question);
    assert_eq!(rest(mine), [failed("unknown")]);
    assert!(f.orders().is_empty() && svc.prepared.lock().unwrap().is_empty());
}

/// At the sign-in screen that is not built, and a sign-out takes none.
#[test]
fn nobody_is_asked_where_no_yes_is_needed_or_none_can_come() {
    let f = Fake::at_sign_in();
    f.says(SESSIONS, &[&[SIGN_IN], &[SIGN_IN], &[&more(SIGN_IN), &session(1001, "user", "online")]]);
    f.says("io.systemd.Login.ListUsers", &[&[r#"{"parameters":{"context":{"UID":1001,"Name":"marie"}}}"#]]);
    let accounts = Accounts::of(&f);
    let svc = Service { question_time: Duration::from_millis(300), ..f.service(3) };
    assert_eq!(once(&svc, SIGN_IN_SCREEN, &preparing(&RESTART)), [needed(&["marie"])]);
    assert!(accounts.next().is_none());
    let ready = std::str::from_utf8(READY).unwrap();
    for (f, call, answer) in [(Fake::new(), RESTART, ready), (Fake::new().with_marie(), Call::SignOut, ready), (Fake::new().with_marie(), RESTART, HELD)] {
        if answer == HELD {
            f.says(LINES, &[&[&line(0, r#""shutdown""#, "block")]]);
        }
        let accounts = Accounts::of(&f);
        assert_eq!(once(&f.service(3), 1000, &preparing(&call)), [answer]);
        assert!(accounts.next().is_none(), "{call:?}");
    }
}

/// Of Marie the administrator knew. Jo came before the yes was read, or after it.
#[test]
fn a_yes_is_for_those_it_was_said_for() {
    let jo = session(1002, "user", "online");
    let names = [more(PAUL_USER), more(&PAUL_USER.replace("1000", "1001").replace("paul", "marie")), PAUL_USER.replace("1000", "1002").replace("paul", "jo")];
    let names: Vec<&str> = names.iter().map(|n| n.as_str()).collect();
    let marie = more(&session(1001, "user", "online"));
    for is_before in [true, false] {
        let f = Fake::new().with_marie();
        let (accounts, svc) = (Accounts::of(&f), Arc::new(f.service(30)));
        let comes = || {
            f.says(SESSIONS, &[&[&more(PAUL), &marie, &jo]]);
            f.says("io.systemd.Login.ListUsers", &[&names]);
        };
        let heard = if is_before {
            let (mine, question) = accounts.asked(&svc, &RESTART);
            comes();
            says(question, YES);
            rest(mine)
        } else {
            let mine = accounts.said_yes(&svc, &RESTART);
            comes();
            then(mine, &message(&RESTART))
        };
        assert_eq!(heard, [needed(&["marie", "jo"])]);
        assert!(f.orders().is_empty());
    }
    // Marie has gone: it holds. So does a line of the system's that came.
    let f = Fake::new().with_marie();
    let (accounts, svc) = (Accounts::of(&f), Arc::new(f.service(3)));
    let mine = accounts.said_yes(&svc, &RESTART);
    f.says(SESSIONS, &[&[PAUL]]);
    assert_eq!(then(mine, &message(&RESTART))[0], begun());
    let f = Fake::new().with_marie();
    let (accounts, svc) = (Accounts::of(&f), Arc::new(f.service(3)));
    let (mine, question) = accounts.asked(&svc, &RESTART);
    f.says(LINES, &[&[&line(0, r#""shutdown""#, "block")]]);
    says(question, YES);
    assert_eq!(rest(mine), [HELD]);
}

/// Each of them is over again at once: the login service says Paul each time.
#[test]
fn a_yes_ends_with_a_lock_a_sleep_a_change_in_front_and_its_time() {
    let changes: [fn(&Fake); 3] = [|f| f.writes("sessions/4"), |f| f.writes_the_seat(), |f| _ = f.slept.fetch_add(2, Ordering::SeqCst)];
    for (i, change) in changes.into_iter().enumerate() {
        let f = Fake::new().with_marie();
        let (accounts, svc) = (Accounts::of(&f), Arc::new(f.service(30)));
        // While it waits for the call: nobody has to send one.
        let mine = accounts.said_yes(&svc, &RESTART);
        change(&f);
        assert!(rest(mine).is_empty(), "{i}");
        // Before the yes: whether that came before or after it is not known here.
        let (mine, question) = accounts.asked(&svc, &RESTART);
        change(&f);
        says(question, YES);
        assert!(rest(mine).is_empty(), "{i}");
        // While the last looks go on, right before the order.
        let mine = accounts.said_yes(&svc, &RESTART);
        f.asked.lock().unwrap().clear();
        f.says(LINES, &[&[&format!("{SLOW}{{}}")]]);
        let heard = std::thread::spawn(move || then(mine, &message(&RESTART)));
        while !f.has_asked("ListInhibitors") {
            std::thread::sleep(Duration::from_millis(5));
        }
        change(&f);
        assert_eq!(heard.join().unwrap(), [failed("unknown")], "{i}");
        assert!(f.orders().is_empty() && svc.prepared.lock().unwrap().is_empty());
    }
    // The ten minutes begin at the yes.
    let f = Fake::new().with_marie();
    let (accounts, svc) = (Accounts::of(&f), Arc::new(Service { prepared_time: Duration::from_millis(1500), ..f.service(30) }));
    assert!(once_in_five(|| {
        let (mut mine, question) = accounts.asked(&svc, &RESTART);
        std::thread::sleep(Duration::from_millis(1600));
        says(question, YES);
        let is_ready = read_message(&mut mine, 4096, Duration::from_secs(60)).is_ok_and(|m| m == READY);
        // "Ready" alone says nothing: it is written before the wait.
        let ready = Instant::now();
        assert!(rest(mine).is_empty());
        is_ready && ready.elapsed() >= Duration::from_secs(1)
    }));
}

#[test]
fn a_question_is_taken_back_when_nobody_waits_for_it() {
    let f = Fake::new().with_marie();
    let (accounts, svc) = (Accounts::of(&f), Arc::new(f.service(30)));
    // Whoever asked goes.
    let (mine, question) = accounts.asked(&svc, &RESTART);
    drop(mine);
    is_taken_back(question);
    // Another program of the person's prepares.
    let (old, question) = accounts.asked(&svc, &RESTART);
    let (new, second) = accounts.asked(&svc, &Call::Stop(How::ShutDown));
    is_taken_back(question);
    assert!(rest(old).is_empty());
    says(second, &no("NotAsked", "reason", "busy"));
    assert_eq!(rest(new), [failed("busy")]);
    // No word comes at all.
    let svc = Arc::new(Service { question_time: Duration::from_millis(300), ..f.service(30) });
    let (mine, question) = accounts.asked(&svc, &RESTART);
    is_taken_back(question);
    assert_eq!(rest(mine), [failed("unknown")]);
    assert!(f.orders().is_empty() && svc.prepared.lock().unwrap().is_empty());
}

/// The looks after the yes have their own time, not what the question left of
/// theirs, and without an answer nothing is ready.
#[test]
fn a_login_service_that_says_nothing_after_the_yes_is_not_ready() {
    let f = Fake::new().with_marie();
    let (accounts, svc) = (Accounts::of(&f), Arc::new(Service { ask_time: Duration::from_secs(2), ..f.service(30) }));
    assert!(once_in_five(|| {
        let (mut mine, question) = accounts.asked(&svc, &RESTART);
        std::thread::sleep(svc.ask_time + Duration::from_millis(100));
        says(question, YES);
        read_message(&mut mine, 4096, Duration::from_secs(60)).is_ok_and(|m| m == READY)
    }));
    let (mine, question) = accounts.asked(&svc, &RESTART);
    f.says(LINES, &[&[HANGS]]);
    says(question, YES);
    assert_eq!(rest(mine), [failed("unknown")]);
    assert!(f.orders().is_empty() && svc.prepared.lock().unwrap().is_empty());
}

/// Nothing would tell of a lock any more: the yes is over.
#[test]
fn a_yes_ends_when_its_session_cannot_be_watched_any_more() {
    let f = Fake::new().with_marie();
    let (accounts, svc) = (Accounts::of(&f), Arc::new(f.service(30)));
    let sessions = f.dir.join("sessions");
    // While it waits for the call.
    let mine = accounts.said_yes(&svc, &RESTART);
    std::fs::remove_dir(&sessions).unwrap();
    assert!(rest(mine).is_empty());
    // While the question stands.
    std::fs::create_dir(&sessions).unwrap();
    let (mine, question) = accounts.asked(&svc, &RESTART);
    std::fs::remove_dir(&sessions).unwrap();
    says(question, YES);
    assert!(rest(mine).is_empty());
    // Where it cannot be watched from the start, no question is put: the
    // connection is closed with nothing on it.
    assert_eq!(replies(&svc, 1000, true, sent(&preparing(&RESTART))).0, [failed("unknown")]);
    is_taken_back(accounts.waits());
    assert!(f.orders().is_empty() && svc.prepared.lock().unwrap().is_empty());
}

/// Has the service read everything that happened in `folder`? Waits until it has,
/// by the descriptors of this process that watch it.
fn is_read(folder: &Path) {
    let watches = format!("ino:{:x} ", std::fs::metadata(folder).unwrap().ino());
    let waiting = |fd: RawFd| {
        let mut bytes: libc::c_int = 0;
        // SAFETY: one int of ours to fill.
        unsafe { libc::ioctl(fd, libc::FIONREAD, &mut bytes) };
        bytes
    };
    let end = Instant::now() + Duration::from_secs(30);
    loop {
        let all: Vec<RawFd> = std::fs::read_dir("/proc/self/fdinfo")
            .unwrap()
            .filter_map(|e| {
                let e = e.unwrap();
                std::fs::read_to_string(e.path()).ok()?.contains(&watches).then(|| e.file_name().to_str().unwrap().parse().unwrap())
            })
            .collect();
        assert!(!all.is_empty(), "nothing watches it");
        if all.iter().all(|fd| waiting(*fd) == 0) {
            return;
        }
        assert!(Instant::now() < end, "events wait there: {:?}", all.iter().map(|fd| waiting(*fd)).collect::<Vec<_>>());
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// Two other sessions, in turns, as no two alike events become one.
fn others_are_written(f: &Fake) {
    for file in ["sessions/c7", "sessions/c8"].iter().cycle().take(40) {
        f.writes(file);
    }
}

/// Unread they would fill the queue in time, and a full one reads as a change of ours.
#[test]
fn what_others_write_is_read_while_a_yes_is_waited_for_and_kept() {
    let f = Fake::new().with_marie().ends_soon();
    let (accounts, svc) = (Accounts::of(&f), Arc::new(f.service(30)));
    let (mut mine, question) = accounts.asked(&svc, &RESTART);
    others_are_written(&f);
    is_read(&svc.sessions);
    says(question, YES);
    assert_eq!(read_message(&mut mine, 4096, Duration::from_secs(60)).unwrap(), READY);
    others_are_written(&f);
    is_read(&svc.sessions);
    assert_eq!(then(mine, &message(&RESTART)), [begun(), failed("takenBack")]);
}

/// Seen once it stays seen, though what is read after it is all of others.
#[test]
fn a_change_of_ours_that_was_read_during_the_question_ends_the_yes() {
    for ours in ["sessions/4", "seats/seat0"] {
        let f = Fake::new().with_marie();
        let (accounts, svc) = (Accounts::of(&f), Arc::new(f.service(30)));
        let (mine, question) = accounts.asked(&svc, &RESTART);
        f.writes(ours);
        is_read(&svc.sessions);
        others_are_written(&f);
        says(question, YES);
        assert!(rest(mine).is_empty(), "{ours}");
        assert!(f.orders().is_empty());
    }
}

/// Jo came too, and somebody else was in front: who is signed in is not told.
#[test]
fn a_change_in_front_at_the_yes_tells_no_names() {
    let f = Fake::new().with_marie();
    let (accounts, svc) = (Accounts::of(&f), Arc::new(f.service(30)));
    let (mine, question) = accounts.asked(&svc, &RESTART);
    f.says(SESSIONS, &[&[&more(PAUL), &more(&session(1001, "user", "online")), &session(1002, "user", "online")]]);
    let marie = more(&PAUL_USER.replace("1000", "1001").replace("paul", "marie"));
    f.says("io.systemd.Login.ListUsers", &[&[&more(PAUL_USER), &marie, &PAUL_USER.replace("1000", "1002").replace("paul", "jo")]]);
    f.writes_the_seat();
    says(question, YES);
    assert!(rest(mine).is_empty());
}

/// A watch that is gone while the question stands: the thread does not turn in circles.
#[test]
fn a_lost_watch_makes_no_loop_that_spins() {
    let f = Fake::new().with_marie();
    let (accounts, svc) = (Accounts::of(&f), Arc::new(f.service(30)));
    let (mut mine, mut its) = sent(&preparing(&RESTART));
    let serving = {
        let svc = svc.clone();
        std::thread::spawn(move || {
            svc.attend(&mut its, 1000, true);
            let mut t = libc::timespec { tv_sec: 0, tv_nsec: 0 };
            // SAFETY: one struct of ours to fill.
            unsafe { libc::clock_gettime(libc::CLOCK_THREAD_CPUTIME_ID, &mut t) };
            Duration::new(t.tv_sec as u64, t.tv_nsec as u32)
        })
    };
    assert_eq!(read_message(&mut mine, 4096, Duration::from_secs(60)).unwrap(), ASKING);
    let question = accounts.waits();
    std::fs::remove_dir(&svc.sessions).unwrap();
    // The time in which it would spin.
    std::thread::sleep(Duration::from_secs(1));
    says(question, YES);
    assert!(rest(mine).is_empty());
    let busy = serving.join().unwrap();
    assert!(busy < Duration::from_millis(300), "{busy:?}");
}

/// Once the call has arrived, what another program prepares does not end it.
#[test]
fn a_second_prepare_after_the_call_does_not_end_the_yes() {
    let f = Fake::new().with_marie().ends_soon();
    let (accounts, svc) = (Accounts::of(&f), Arc::new(f.service(30)));
    let mine = accounts.said_yes(&svc, &RESTART);
    f.asked.lock().unwrap().clear();
    f.says(LINES, &[&[&format!("{SLOW}{{}}")]]);
    let heard = std::thread::spawn(move || then(mine, &message(&RESTART)));
    while !f.has_asked("ListInhibitors") {
        std::thread::sleep(Duration::from_millis(5));
    }
    let _other = prepared(&svc, &Call::SignOut);
    assert_eq!(heard.join().unwrap(), [begun(), failed("takenBack")]);
}

/// The question is nothing to wait for: it goes with the service.
#[test]
fn told_to_stop_while_a_question_stands_it_ends_at_once() {
    let f = Fake::new().with_marie();
    let accounts = Accounts::of(&f);
    let call = [&preparing(&RESTART)[..], b"\0"].concat();
    assert!(once_in_five(|| {
        let question = std::cell::RefCell::new(None);
        let (r, t) = told_to_stop(&f, &call, |s| {
            assert_eq!(read_message(s, 4096, Duration::from_secs(60)).unwrap(), ASKING);
            let mut asked = accounts.waits();
            read_message(&mut asked, 4096, Duration::from_secs(60)).unwrap();
            *question.borrow_mut() = Some(asked);
            true
        });
        assert!(r.is_empty(), "{r:?}");
        is_taken_back(question.into_inner().unwrap());
        t < Duration::from_secs(1)
    }));
    assert!(f.orders().is_empty());
}

/// No test by itself: the service of the tests of the stop, in a process of its own
/// because it ends. Its one caller is on its standard input.
#[test]
#[ignore = "started by the tests of the stop"]
fn a_service_that_is_told_to_stop() {
    let dir = PathBuf::from(std::env::var_os("ROUGE_LEAVE_TEST").unwrap());
    // Not dropped: the folder is the other process's.
    let f = std::mem::ManuallyDrop::new(Fake { dir, replies: Arc::default(), asked: Arc::default(), slept: Arc::default() });
    listen_for_the_stop();
    let mut s = UnixStream::from(std::io::stdin().as_fd().try_clone_to_owned().unwrap());
    f.service(30).attend(&mut s, 1000, true);
}

/// Paul's call to such a service, which is told to stop once `is_time`: what
/// he hears from then on, and how long it goes on.
fn told_to_stop(f: &Fake, call: &[u8], is_time: impl Fn(&mut UnixStream) -> bool) -> (Vec<String>, Duration) {
    f.asked.lock().unwrap().clear();
    let (mut mine, its) = UnixStream::pair().unwrap();
    let mut service = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "tests::a_service_that_is_told_to_stop", "--ignored"])
        .env("ROUGE_LEAVE_TEST", &f.dir)
        .stdin(OwnedFd::from(its))
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    std::io::Write::write_all(&mut mine, call).unwrap();
    while !is_time(&mut mine) {
        assert!(service.try_wait().unwrap().is_none(), "it ended before it was time");
        std::thread::sleep(Duration::from_millis(5));
    }
    let t = Instant::now();
    // SAFETY: a child of ours that nobody has waited for.
    assert_eq!(unsafe { libc::kill(service.id() as libc::pid_t, libc::SIGTERM) }, 0);
    let mut all = String::new();
    let _ = mine.read_to_string(&mut all);
    let took = t.elapsed();
    assert_eq!(service.wait().unwrap().code(), Some(0), "it did not end by itself");
    assert!(all.is_empty() || all.ends_with('\0'), "a reply without its end: {all}");
    (all.split_terminator('\0').map(Into::into).collect(), took)
}

/// The machine may stand still for longer than the two seconds that such a
/// service has. So one good try of five is enough; the others heard nothing.
fn once_in_five(mut is_good: impl FnMut() -> bool) -> bool {
    (0..5).any(|_| is_good())
}

#[test]
fn told_to_stop_it_ends_at_once() {
    let f = Fake::new();
    // It waits for the call, which does not come.
    assert!(once_in_five(|| {
        let (r, t) = told_to_stop(&f, b"", |_| f.has_asked("ListSeats"));
        assert!(r.is_empty(), "{r:?}");
        t < Duration::from_secs(1)
    }));
    // Or for the one that was prepared.
    assert!(once_in_five(|| {
        let (r, t) = told_to_stop(&f, &[&preparing(&RESTART)[..], b"\0"].concat(), |s| read_message(s, 4096, Duration::from_secs(60)).unwrap() == READY);
        assert!(r.is_empty(), "{r:?}");
        t < Duration::from_secs(1)
    }));
}

#[test]
fn told_to_stop_it_still_says_what_became_of_an_order() {
    let f = Fake::new();
    let call = [&message(&RESTART)[..], b"\0"].concat();
    for (reply, answer) in [("{}", begun()), (r#"{"error":"io.systemd.System","parameters":{"errno":13}}"#, failed("refused"))] {
        f.says("io.systemd.Shutdown.Reboot", &[&[&format!("{SLOW}{reply}")]]);
        assert!(once_in_five(|| {
            let (r, _) = told_to_stop(&f, &call, |_| f.has_asked("Shutdown.Reboot"));
            assert!(r.is_empty() || r == [answer.clone()], "{r:?}");
            !r.is_empty()
        }), "{answer}");
    }
}

#[test]
fn told_to_stop_it_waits_two_seconds_at_most() {
    let f = Fake::new();
    f.says("io.systemd.Shutdown.Reboot", &[&[HANGS]]);
    let (r, t) = told_to_stop(&f, &[&message(&RESTART)[..], b"\0"].concat(), |_| f.has_asked("Shutdown.Reboot"));
    assert!(r.is_empty(), "{r:?}");
    assert!((1900..50_000).contains(&t.as_millis()), "{t:?}");
}

/// What `uid` hears that sends `message` and no more: so what is prepared ends.
fn once(svc: &Service, uid: u32, message: &[u8]) -> Vec<String> {
    let ends = sent(message);
    ends.0.shutdown(std::net::Shutdown::Write).unwrap();
    replies(svc, uid, true, ends).0
}

/// `PAUL`, with another user, class or state.
fn session(uid: u32, class: &str, state: &str) -> String {
    PAUL.replace("1000", &uid.to_string()).replace(r#""user""#, &format!("{class:?}")).replace(r#""active""#, &format!("{state:?}"))
}

#[test]
fn the_sign_in_screen_restarts_and_shuts_down_while_nobody_is_signed_in() {
    for call in [RESTART, Call::Stop(How::ShutDown)] {
        // Alone; with its service manager, root from afar and somebody who has
        // signed out; and past a line of a program whose person is gone.
        let around = [more(SIGN_IN), more(&session(849, "manager-early", "active")), more(&session(0, "user-early", "active")), session(1001, "user", "closing")];
        for (sessions, line, skip) in [
            (&[SIGN_IN][..], "{}", false),
            (&around.iter().map(|s| s.as_str()).collect::<Vec<_>>(), "{}", false),
            (&[SIGN_IN], &line(1001, r#""shutdown""#, "block"), true),
        ] {
            let f = Fake::at_sign_in();
            f.says(SESSIONS, &[&[SIGN_IN], &[SIGN_IN], sessions]);
            f.says(LINES, &[&[line]]);
            assert_eq!(f.call(SIGN_IN_SCREEN, call).0[0], begun(), "{sessions:?}");
            assert_eq!(f.orders().len(), 1);
            assert!(f.orders()[0].contains(&format!(r#""skipInhibitors":{skip}"#)), "{line}");
        }
        // The same, prepared first: nothing is begun before the call itself.
        let f = Fake::at_sign_in().ends_soon();
        let mine = prepared_by(SIGN_IN_SCREEN, &Arc::new(f.service(30)), &call);
        assert!(f.orders().is_empty());
        assert_eq!(then(mine, &message(&call)), [begun(), failed("takenBack")]);
        assert_eq!(f.orders().len(), 1);
    }
}

/// Its user and its class, both, and in front.
#[test]
fn nobody_else_passes_for_the_sign_in_screen() {
    for (uid, sessions) in [
        // Its user in a session of another class.
        (849, vec![session(849, "user", "active")]),
        (849, vec![session(849, "manager-early", "active")]),
        (849, vec![session(849, "background", "active")]),
        // Its class with another user: the setup of a new computer, a person.
        (855, vec![session(855, "greeter", "active")]),
        (1000, vec![session(1000, "greeter", "active")]),
        // Behind somebody's desktop, or ending.
        (849, vec![PAUL.into()]),
        (849, vec![session(849, "greeter", "online")]),
        (849, vec![session(849, "greeter", "closing")]),
        // Somebody else, while it is in front.
        (1000, vec![SIGN_IN.into()]),
        (855, vec![SIGN_IN.into()]),
        (0, vec![SIGN_IN.into()]),
    ] {
        for call in CALLS {
            let f = Fake::at_sign_in();
            f.says(SESSIONS, &[&sessions.iter().map(|s| s.as_str()).collect::<Vec<_>>()]);
            for message in [message(&call), preparing(&call)] {
                assert_eq!(once(&f.service(3), uid, &message), [NOT_ALLOWED], "{uid} {sessions:?}");
            }
            assert!(f.orders().is_empty() && !f.dir.join("systemctl.args").exists());
            // Nor is anything else asked than who is in front.
            assert!(!f.has_asked("ListInhibitors") && !f.has_asked("ListUsers"));
        }
    }
}

/// The sign-in screen's compositor leads its session. Another program of that
/// user's, in that session too, hears no name, and nothing is asked for it.
#[test]
fn at_the_sign_in_screen_only_the_leader_of_its_session_is_answered() {
    let fake = || {
        let f = Fake::at_sign_in();
        f.says(SESSIONS, &[&[SIGN_IN], &[SIGN_IN], &[&more(SIGN_IN), &session(1001, "user", "online")]]);
        f.says("io.systemd.Login.ListUsers", &[&[r#"{"parameters":{"context":{"UID":1001,"Name":"marie"}}}"#]]);
        f
    };
    let messages = [message(&RESTART), preparing(&RESTART), message(&Call::Stop(How::ShutDown)), preparing(&Call::Stop(How::ShutDown))];
    for message in &messages {
        assert_eq!(once_by(COMPOSITOR, &fake().service(3), message), [needed(&["marie"])]);
    }
    for program in [
        // In the same session, beside the compositor.
        Program { pid: Some(8), ..COMPOSITOR },
        // It leads a session that is not the sign-in screen's, or is ending.
        Program { session: Some(("rouge-signin", 7, "active")), ..COMPOSITOR },
        Program { session: Some(("rouge-greeter", 7, "closing")), ..COMPOSITOR },
        // In none, or it has ended.
        Program { session: None, ..COMPOSITOR },
        Program { pid: None, ..COMPOSITOR },
    ] {
        for message in &messages {
            let f = fake();
            assert_eq!(once_by(program, &f.service(3), message), [NOT_ALLOWED]);
            assert!(f.asked.lock().unwrap().is_empty());
        }
    }
    // A person's programs lead nothing, and are answered.
    CALLER.set(Program { session: None, ..COMPOSITOR });
    assert_eq!(Fake::new().call(1000, RESTART).0[0], begun());
    CALLER.set(COMPOSITOR);
}

#[test]
fn another_program_at_the_sign_in_screen_ends_nothing_that_was_prepared() {
    let f = Fake::at_sign_in().ends_soon();
    let svc = Arc::new(f.service(30));
    let mine = prepared_by(SIGN_IN_SCREEN, &svc, &RESTART);
    for call in [RESTART, Call::Stop(How::ShutDown)] {
        assert_eq!(once_by(Program { pid: Some(8), ..COMPOSITOR }, &svc, &preparing(&call)), [NOT_ALLOWED]);
    }
    assert_eq!(then(mine, &message(&RESTART)), [begun(), failed("takenBack")]);
    assert_eq!(f.orders().len(), 1);
}

#[test]
fn the_sign_in_screen_signs_nobody_out() {
    let f = Fake::at_sign_in();
    let svc = f.service(3);
    for message in [message(&Call::SignOut), preparing(&Call::SignOut)] {
        assert_eq!(once(&svc, SIGN_IN_SCREEN, &message), [NOT_ALLOWED]);
    }
    assert!(!f.dir.join("systemctl.args").exists() && !f.has_asked("ListUsers"));
}

/// One person is enough: at the screen behind it, from afar, or with no session
/// but their service manager's.
#[test]
fn at_the_sign_in_screen_anybody_who_is_signed_in_takes_an_administrator() {
    for theirs in [session(1001, "user", "online"), session(1001, "user", "active"), session(1001, "manager", "active")] {
        let f = Fake::at_sign_in();
        f.says(SESSIONS, &[&[SIGN_IN], &[SIGN_IN], &[&more(SIGN_IN), &theirs]]);
        f.says("io.systemd.Login.ListUsers", &[&[r#"{"parameters":{"context":{"UID":1001,"Name":"marie"}}}"#]]);
        assert_eq!(f.call(SIGN_IN_SCREEN, RESTART).0, [needed(&["marie"])], "{theirs}");
        assert!(f.orders().is_empty());
    }
    // A list without the screen itself is not one to read "nobody" from.
    // Nor is one that has its service manager alone.
    for sessions in ["{}".into(), session(0, "user-early", "active"), session(849, "greeter", "closing"), session(849, "manager-early", "active")] {
        let f = Fake::at_sign_in();
        f.says(SESSIONS, &[&[SIGN_IN], &[SIGN_IN], &[&sessions]]);
        assert_eq!(f.call(SIGN_IN_SCREEN, RESTART).0, [failed("unknown")], "{sessions}");
        assert!(f.orders().is_empty());
    }
}

/// What it has prepared is over once somebody's desktop is in front: whether the
/// seat's file says so, or only the look at the call.
#[test]
fn what_the_sign_in_screen_prepared_ends_when_it_goes_behind() {
    let f = Fake::at_sign_in();
    let svc = Arc::new(f.service(30));
    let mine = prepared_by(SIGN_IN_SCREEN, &svc, &RESTART);
    f.says(SESSIONS, &[&[PAUL]]);
    assert_eq!(then(mine, &message(&RESTART)), [NOT_ALLOWED]);
    f.says(SESSIONS, &[&[SIGN_IN]]);
    let mine = prepared_by(SIGN_IN_SCREEN, &svc, &RESTART);
    f.writes_the_seat();
    assert!(rest(mine).is_empty());
    // Signed in since, and not in front yet.
    let mine = prepared_by(SIGN_IN_SCREEN, &svc, &RESTART);
    f.says(SESSIONS, &[&[SIGN_IN], &[SIGN_IN], &[&more(SIGN_IN), &session(1001, "user", "online")]]);
    f.says("io.systemd.Login.ListUsers", &[&[r#"{"parameters":{"context":{"UID":1001,"Name":"marie"}}}"#]]);
    assert_eq!(then(mine, &message(&RESTART)), [needed(&["marie"])]);
    assert!(f.orders().is_empty());
}

/// examples.jsonl, which the desktop's own checks read: each of its lines is
/// brought about here, for each caller that it names.
#[test]
fn every_example_is_what_the_service_says() {
    let examples: Vec<serde_json::Value> = include_str!("../examples.jsonl").lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    let ready = String::from_utf8(READY.to_vec()).unwrap();
    let people = ["marie", "jo", "sam", "ada", "ben", "eve", "kim", "lea", "max", "noa", "pia", "tom"];
    let mut said = std::collections::HashSet::new();
    for e in &examples {
        let (name, is_last) = (e["name"].as_str().unwrap(), e["answer"]["continues"].is_null());
        for (caller, uid, own) in [("person", 1000, PAUL), ("sign_in_screen", SIGN_IN_SCREEN, SIGN_IN)] {
            let is_named = e["callers"].as_array().unwrap().iter().any(|c| c == caller);
            let f = if uid == 1000 { Fake::new() } else { Fake::at_sign_in() }.ends_soon();
            let svc = f.service(if name == "failed-not-yet-after-begun" { 1 } else { 30 });
            if let Some(request) = e.get("request") {
                let first = once(&svc, uid, request.to_string().as_bytes()).swap_remove(0);
                let good = if request["method"] == "com.rougeos.Leave.Prepare" { ready.clone() } else { begun() };
                assert_eq!(first, if is_named { good } else { NOT_ALLOWED.into() }, "{name} {caller}");
                continue;
            }
            if !is_named {
                continue;
            }
            let with = |n: usize| {
                let all: Vec<_> = (0..n).map(|i| more(&session(1001 + i as u32, "user", "online"))).chain([own.into()]).collect();
                let names: Vec<_> = (0..n).map(|i| format!(r#"{{"parameters":{{"context":{{"UID":{},"Name":"{}"}}}},"continues":{}}}"#, 1001 + i, people[i], i + 1 < n)).collect();
                f.says(SESSIONS, &[&[own], &[own], &all.iter().map(|s| s.as_str()).collect::<Vec<_>>()]);
                f.says("io.systemd.Login.ListUsers", &[&names.iter().map(|s| s.as_str()).collect::<Vec<_>>()]);
            };
            let held = |all: &[(&str, &str)]| {
                let line = |(who, why): &(&str, &str)| line(0, r#""shutdown""#, "block").replace(r#""W""#, &format!("{who:?}")).replace(r#""Y""#, &format!("{why:?}"));
                let lines: Vec<_> = all.iter().enumerate().map(|(i, l)| if i + 1 < all.len() { more(&line(l)) } else { line(l) }).collect();
                f.says(LINES, &[&lines.iter().map(|s| s.as_str()).collect::<Vec<_>>()]);
            };
            // An administrator is asked, and the account service says this.
            let asks = |reply: String| {
                with(1);
                let accounts = Accounts::of(&f);
                std::thread::spawn(move || {
                    let mut question = accounts.waits();
                    read_message(&mut question, 4096, Duration::from_secs(60)).unwrap();
                    says(question, &reply);
                });
                preparing(&RESTART)
            };
            let mut call = message(&RESTART);
            match name {
                "asking" | "ready-after-asking" => call = asks(YES.into()),
                "administrator-needed-after-asking" => call = asks(no("NotAsked", "reason", "screen")),
                "failed-busy" => call = asks(no("NotAsked", "reason", "busy")),
                "declined-by-the-person" => call = asks(no("Declined", "how", "declined")),
                _ if name.starts_with("declined-") => call = asks(no("Declined", "how", &name["declined-".len()..])),
                "ready" => call = preparing(&RESTART),
                "begun" | "failed-taken-back" => {}
                "administrator-needed-one" => with(1),
                "administrator-needed-several" => with(3),
                "administrator-needed-more-than-ten" => with(12),
                "held" => held(&[("fwupd", "Writing the firmware")]),
                "held-by-several" => held(&[("fwupd", "Writing the firmware"), ("", "")]),
                "not-allowed" => f.says(SESSIONS, &[&[&session(1009, "user", "active")]]),
                "bad-request" => call = b"{}".to_vec(),
                "failed-unknown" => f.says(LINES, &[&["nonsense"]]),
                "failed-refused" => f.says("io.systemd.Shutdown.Reboot", &[&[r#"{"error":"io.systemd.System","parameters":{"errno":13}}"#]]),
                "failed-not-yet" => f.says("io.systemd.Shutdown.Reboot", &[&[]]),
                "failed-not-yet-after-begun" => f.program("busctl", "echo b true"),
                "failed-sign-out-failed" => call = message(&Call::SignOut),
                "failed-still-signed-in" => {
                    f.signs_out("exit 0", "echo ActiveState=inactive");
                    call = message(&Call::SignOut);
                }
                "no-such-method" => call = br#"{"method":"com.rougeos.Leave.Sleep","more":true}"#.to_vec(),
                "expected-more" => call = br#"{"method":"com.rougeos.Leave.Restart"}"#.to_vec(),
                _ => panic!("nothing here brings about {name}"),
            }
            let all: Vec<serde_json::Value> = once(&svc, uid, &call).iter().map(|r| serde_json::from_str(r).unwrap()).collect();
            let is_after = e.get("after").is_some();
            assert_eq!(all.len(), 1 + usize::from(is_after || !is_last), "{name} {caller}: {all:?}");
            assert_eq!(all[usize::from(is_after)], e["answer"], "{name} {caller}");
            assert!(!is_after || all[0]["parameters"]["state"] == e["after"], "{name} {caller}");
        }
        said.insert(e["answer"]["parameters"]["reason"].as_str().or(e["answer"]["parameters"]["how"].as_str()).or(e["answer"]["error"].as_str()).unwrap_or(name).to_string());
    }
    // None is missing: a new reason or error does not compile here.
    let reason = |r: Reason| match r {
        Reason::Unknown | Reason::Refused | Reason::SignOutFailed | Reason::StillSignedIn | Reason::TakenBack | Reason::NotYet | Reason::Busy => Answer::Failed { reason: r },
    };
    let all = [Reason::Unknown, Reason::Refused, Reason::SignOutFailed, Reason::StillSignedIn, Reason::TakenBack, Reason::NotYet, Reason::Busy].map(reason);
    let how = |h: Why| match h {
        Why::Declined | Why::Locked | Why::Sleep | Why::Behind | Why::Time | Why::Failed => Answer::Declined { how: h },
    };
    let hows = [Why::Declined, Why::Locked, Why::Sleep, Why::Behind, Why::Time, Why::Failed].map(how);
    for a in all.iter().chain(&hows).map(|a| serde_json::from_slice::<serde_json::Value>(&a.bytes()).unwrap()) {
        let word = a["parameters"]["reason"].as_str().or(a["parameters"]["how"].as_str()).unwrap();
        assert!(examples.iter().any(|e| e["answer"] == a) && said.contains(word), "{a}");
    }
}
