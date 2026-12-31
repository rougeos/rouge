//! The way in for the setup screen of a new computer (task T863, spec 26
//! section 6.9): the one account that nobody signed in has to ask for. Its
//! socket answers one user, `rouge-setup`, whose number the kernel gives, and
//! two requests, one to a connection, each after `{"answer":"ready"}`:
//!
//! - `{"op":"state"}`: `new` or `not-new`.
//! - `{"op":"create","user":…,"name":…,"language":…,"layout":…,"variant":…,
//!   "length":N}` and the N bytes of the password, and no other field: the
//!   account is an administrator's and may take the whole partition, whoever
//!   asks. The answer is `{"answer":"key","recovery_key":…}`, and there is no
//!   account yet.
//!
//! `{"op":"confirm"}` on the same connection publishes it: `done`, it is there;
//! `again`, it certainly is not, since something came between; `unavailable`, it
//! cannot be told, and a new connection's `state` says. A closed connection, the
//! end of the calling process, any other line or `HOLD` undoes it.
//!
//! After `done`, once, on the same connection: `{"op":"signin","length":N}`
//! and the password's N bytes signs that account in as for the sign-in screen
//! (greet.rs), with the setup in that screen's place. The setup screen of the
//! installed system ends after it, whatever came of it, and also when `state`
//! finds an account and nothing is under way.
//!
//! While a person reads the key, neither the key nor the password is kept and
//! no lock of the accounts is held, but the service's own turn here is, the
//! whole time, so that a setup started again waits for the undoing. Other
//! answers: `busy` (another creation is under way), `not-new`, and
//! `unavailable` with its reason.

use crate::check;
use crate::form;
use crate::between::Sessions;
use crate::greet::{self, line, send, turn, uid_of, ARRIVE, TURN};
use crate::own;
use crate::record::{self, Privacy, Record};
use crate::signin;
use crate::steps::{self, Created, NewAccount, NotDone, RecoveryKey};
use crate::turns;
use crate::util;
use rouge_peer::session::{Peer, Real, Session};
use serde_json::{json, Value};
use std::io::{self, Write};
use std::os::fd::{AsRawFd, OwnedFd, RawFd};
use std::os::unix::net::UnixStream;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const SOCKET: &str = "/run/rouge/first-account";
/// The installed system's setup screen. The stick's screens share its user and
/// are another unit, which nothing here ends.
const SCREEN: &str = "rouge-setup-first.service";
/// How long the setup has after `done` to begin its `signin`. Instant stops
/// while the computer sleeps, as it does for `HOLD`.
const SIGNIN: Duration = Duration::from_secs(5 * 60);
/// Its connections at once: a creation, the state, and those given up that we
/// have not yet seen closed.
const CONNECTIONS: usize = 4;
/// How long a creation waits for its person.
pub(crate) const HOLD: Duration = Duration::from_secs(30 * 60);
/// The longest request there can be, its end included: every value as long as
/// it may be, and each of its characters written as `\uXXXX`, or as two of them.
const LINE_MAX: usize = 7552;
const FIELDS: [&str; 8] = ["op", "user", "name", "language", "layout", "variant", "length", "privacy"];

fn unavailable(reason: &str) -> Value {
    json!({"answer": "unavailable", "reason": reason})
}

/// What an error of the service is called here. Its text goes to the log.
fn refused(e: &str) -> Value {
    if e == steps::NOT_NEW {
        json!({"answer": "not-new"})
    } else if e == turns::BUSY {
        json!({"answer": "busy"})
    } else if e.starts_with("NoDiskSpace") {
        unavailable("space")
    } else if e == turns::NO_MEMORY {
        unavailable("memory")
    } else {
        unavailable("error")
    }
}

/// The account that a request asks for, but for its password, and that one's
/// length; else what is wrong with it.
fn asked(req: &Value) -> Result<(NewAccount<'_>, u64), &'static str> {
    let fields = req.as_object().ok_or("request")?;
    if fields.keys().any(|k| !FIELDS.contains(&k.as_str())) {
        return Err("request");
    }
    let text = |k: &str| fields.get(k).and_then(Value::as_str).ok_or("request");
    let (user, real_name) = (text("user")?, text("name")?);
    let (language, layout, variant) = (text("language")?, text("layout")?, text("variant")?);
    let length = fields.get("length").and_then(Value::as_u64).ok_or("request")?;
    if !record::valid_language(language) || !record::valid_layout(layout) || !record::valid_variant(variant) {
        return Err("request");
    }
    if !util::valid_name(user) || record::system_names_and_ids().0.iter().any(|n| n == user) {
        return Err("user");
    }
    if !record::valid_new_real_name(real_name) {
        return Err("name");
    }
    let privacy = fields.get("privacy").map_or(Some(Privacy::default()), Privacy::first).ok_or("request")?;
    // The ID, the size and the rest of the answer are the service's to give.
    Ok((NewAccount { user, uid: 0, real_name, admin: true, by_another: false, pair: None, language: Some(language), layout: Some(layout), variant: Some(variant),
                     privacy, is_setup_due: true, size: 0, password: b"" }, length))
}

/// What a creation says around its recovery key.
const KEY: [&str; 2] = ["{\"answer\":\"key\",\"recovery_key\":\"", "\"}\n"];

/// The recovery key, sent between the two parts of `around`; gone from memory
/// whether it was or not.
pub(crate) fn send_key(s: &mut impl Write, key: RecoveryKey, around: [&str; 2]) -> bool {
    // Sized up front: nothing is moved and left behind. A key is letters,
    // digits and dashes, which JSON writes as they are.
    let mut text = String::with_capacity(around[0].len() + key.len() + around[1].len());
    text.push_str(around[0]);
    text.push_str(&key);
    text.push_str(around[1]);
    let sent = s.write_all(text.as_bytes()).is_ok();
    util::zero(&mut text);
    sent
}

/// Whether the caller has gone: its end of the connection closed, or its
/// process ended.
fn gone(s: RawFd, leader: RawFd) -> bool {
    turns::hung_up(s) || check::ended(leader)
}

/// The `signin` that may follow `done`: its line begun within `SIGNIN`, then
/// line and password whole within `ARRIVE`. None for anything else, and for a
/// caller that has gone.
fn signin_asked(s: &mut UnixStream, leader: RawFd, wait: Duration) -> Option<signin::Password> {
    check::awaited(s.as_raw_fd(), leader, Some(Instant::now() + wait))?;
    let end = Instant::now() + ARRIVE;
    let req = line::<64>(s, end)?;
    if req.as_object()?.len() != 2 || req["op"] != "signin" {
        return None;
    }
    signin::password_by(s, usize::try_from(req["length"].as_u64()?).ok()?, end)
}

/// What became of a creation that waited for its person.
#[derive(Debug, PartialEq)]
enum Held {
    /// The account is there: its name.
    Made(String),
    /// Whether it is cannot be told.
    Unknown,
    /// It is not.
    Not,
}

/// The creation that waits for its person: `made` becomes the account at
/// their word, and at anything else `undo` leaves nothing of it.
fn held(s: &mut UnixStream, made: Created, hold: Duration, leader: RawFd,
        confirm: impl FnOnce(&Record) -> Result<(), NotDone>, undo: impl FnOnce(&Record)) -> Held {
    let Created { record, recovery_key, .. } = made;
    let end = Instant::now() + hold;
    let confirmed = send_key(s, recovery_key, KEY)
        && check::awaited(s.as_raw_fd(), leader, Some(end)).is_some()
        && line::<64>(s, Instant::now() + ARRIVE) == Some(json!({"op": "confirm"}))
        && !gone(s.as_raw_fd(), leader);
    if !confirmed {
        undo(&record);
        return Held::Not;
    }
    let (answer, became) = match confirm(&record) {
        Ok(()) => (json!({"answer": "done"}), Held::Made(record.user_name)),
        Err(NotDone::Undone(_)) => {
            undo(&record);
            (json!({"answer": "again"}), Held::Not)
        }
        Err(NotDone::Unknown(_)) => (unavailable("error"), Held::Unknown),
    };
    send(s, &answer);
    became
}

fn create(s: &mut UnixStream, leader: RawFd, req: &Value, busy: &Mutex<()>) {
    let refuse = |s: &mut UnixStream, v: Value| {
        send(s, &v);
    };
    let (new, length) = match asked(req) {
        Ok(a) => a,
        Err(why) => return refuse(s, unavailable(why)),
    };
    let length = usize::try_from(length).unwrap_or(usize::MAX);
    let Some(mut password) = signin::password(s, length) else { return refuse(s, unavailable("password")) };
    if own::fit_to_set(password.bytes()).is_err() {
        return refuse(s, unavailable("password"));
    }
    let caller = s.as_raw_fd();
    // One at a time, its undoing included.
    let Some(_one) = turn(busy, TURN, || gone(caller, leader)) else {
        return refuse(s, json!({"answer": "busy"}));
    };
    own::serving(s);
    let made = own::first_make(NewAccount { password: password.bytes(), ..new });
    drop(password);
    match made {
        // Still the one creation until it returns: `state` waits.
        Ok(made) => match held(s, made, HOLD, leader, own::first_confirm, |rec| own::undo_made(rec, Instant::now() + own::CHECK_WAIT)) {
            Held::Made(user) => sign_in(s, leader, &user),
            // As `state` would, without a program that may be gone.
            Held::Unknown => {
                let _ = s.shutdown(std::net::Shutdown::Both);
                if own::first_is_new() == Ok(false) {
                    greet::leave_screen(SCREEN);
                } else {
                    greet::ask_rules();
                }
            }
            // The setup may have been stopped meanwhile, and nothing else
            // would bring a screen.
            Held::Not => greet::ask_rules(),
        },
        Err(e) => refuse(s, refused(&e)),
    }
}

/// The `signin` after `done`, and the end of the setup, whatever came of it.
fn sign_in(s: &mut UnixStream, leader: RawFd, user: &str) {
    if let Some(password) = signin_asked(s, leader, SIGNIN) {
        // The sign-in screen's turn too.
        match turn(&greet::ONE_TRY, TURN, || gone(s.as_raw_fd(), leader)) {
            Some(_one) => {
                if greet::answered(s, leader, SCREEN, Sessions::shared(), user, password) {
                    return greet::close_screen(SCREEN, user);
                }
            }
            None => {
                send(s, &json!({"answer": "busy"}));
            }
        }
    }
    let _ = s.shutdown(std::net::Shutdown::Both);
    greet::leave_screen(SCREEN);
}

fn serve(mut s: UnixStream, leader: OwnedFd, busy: &Mutex<()>) {
    let _ = s.set_write_timeout(Some(Duration::from_secs(5)));
    if !check::ready(&mut s, leader.as_raw_fd()) {
        return;
    }
    let Some(req) = line::<LINE_MAX>(&mut s, Instant::now() + ARRIVE) else { return };
    if req["op"] == "create" {
        return create(&mut s, leader.as_raw_fd(), &req, busy);
    }
    let answer = if req == json!({"op": "state"}) {
        let fd = s.as_raw_fd();
        // No turn in time: closed, and asked again.
        let Some(answer) = state(busy, || gone(fd, leader.as_raw_fd()), own::first_is_new) else { return };
        answer
    } else {
        unavailable("request")
    };
    send(&mut s, &answer);
    // A setup that is still there on a computer with an account lost the end
    // of its creation, and nothing else would end it.
    if answer["answer"] == "not-new" {
        let _ = s.shutdown(std::net::Shutdown::Write);
        greet::end_screen(SCREEN);
    }
}

/// The answer to `state`, looked at once it has its turn after whatever
/// creation or sign-in is under way; None where it had none within `TURN`.
fn state(busy: &Mutex<()>, gone: impl Fn() -> bool, is_new: impl FnOnce() -> Result<bool, String>) -> Option<Value> {
    let _one = turn(busy, TURN, gone)?;
    Some(match is_new() {
        Ok(true) => json!({"answer": "new"}),
        Ok(false) => json!({"answer": "not-new"}),
        Err(e) => refused(&e),
    })
}

/// What the screen rules (`rouge-screen`) ask: `new`; `not-new` with an
/// account; `no-account`, neither new nor with one.
pub(crate) fn computer(is_new: bool, accounts: usize) -> &'static str {
    // An account that is there wins: the two are not looked at at once.
    match (is_new, accounts) {
        (true, 0) => "new",
        (false, 0) => "no-account",
        (_, _) => "not-new",
    }
}

/// The caller, if it is the setup screen's user: by the kernel's word, and
/// nothing else is asked of it. Its connections are counted as one session's.
fn setup(peer: &dyn Peer, uid: u32) -> Option<Session> {
    (peer.uid() == Some(uid)).then(|| Session { id: String::new(), service: String::new(), uid, leader: 0, state: String::new() })
}

/// Make the socket and answer on it, on threads of their own. Nothing where
/// the image has no user for the setup screen.
pub fn start() -> io::Result<()> {
    let Some(uid) = uid_of(c"rouge-setup") else { return Ok(()) };
    let listener = check::listen(SOCKET, check::Open::User(uid))?;
    std::thread::Builder::new().name("first account".into()).spawn(move || {
        // Started again in the middle: a setup that still runs on a computer
        // with an account would hear from nobody.
        if own::first_is_new() == Ok(false) {
            greet::end_screen(SCREEN);
        }
        let busy = Arc::new(Mutex::new(()));
        let admit = |peer: &Real| setup(peer, uid).map(|s| ((), s));
        check::accept(&listener, "first account", CONNECTIONS, &admit, Arc::new(move |(), stream, leader| serve(stream, leader, &busy)));
    })?;
    Ok(())
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::io::Read;

    fn request() -> Value {
        json!({"op": "create", "user": "ann", "name": "Ann B.", "language": "fr_CH.UTF-8", "layout": "ch", "variant": "fr", "length": 8})
    }

    fn with(k: &str, v: Value) -> Value {
        let mut r = request();
        r[k] = v;
        r
    }

    #[test]
    fn a_request_names_the_account_and_nothing_else() {
        let req = request();
        let (a, length) = asked(&req).ok().unwrap();
        assert_eq!((a.user, a.real_name, a.admin, length), ("ann", "Ann B.", true, 8));
        assert_eq!((a.language, a.layout, a.variant), (Some("fr_CH.UTF-8"), Some("ch"), Some("fr")));
        for (k, v) in [("admin", json!(true)), ("admin", json!(false)), ("size", json!("1G")), ("uid", json!(1000)), ("password", json!("x"))] {
            assert_eq!(asked(&with(k, v)).err(), Some("request"), "{k}");
        }
        for k in FIELDS.iter().filter(|k| !["op", "privacy"].contains(k)) {
            let mut r = request();
            r.as_object_mut().unwrap().remove(*k);
            assert_eq!(asked(&r).err(), Some("request"), "no {k}");
        }
        for (k, v, why) in [("user", json!("../x"), "user"), ("user", json!(7), "request"), ("name", json!("a:b"), "name"), ("name", json!("a\"b"), "name"),
                            ("length", json!("8"), "request"), ("length", json!(-1), "request"), ("length", json!(8.5), "request"),
                            ("language", json!("fr\nX=1"), "request"), ("layout", json!(""), "request"), ("variant", Value::Null, "request")] {
            assert_eq!(asked(&with(k, v.clone())).err(), Some(why), "{k} {v}");
        }
        assert_eq!(asked(&json!([])).err(), Some("request"));
        // The names of the machine that this runs on, if it has any.
        for name in record::system_names_and_ids().0.iter().filter(|n| util::valid_name(n)) {
            assert_eq!(asked(&with("user", json!(name))).err(), Some("user"), "{name}");
        }
    }

    #[test]
    fn a_request_may_bring_privacy_answers() {
        let of = |privacy: Value| with("privacy", privacy);
        let (a, _) = asked(&request()).ok().map(|(a, n)| ((a.privacy, a.is_setup_due), n)).unwrap();
        assert_eq!(a, (Privacy::default(), true));
        let sent = lines("request").into_iter().find(|r| r.0 == "create-with-privacy").unwrap().1;
        let got = asked(&sent).ok().unwrap().0;
        let place = got.privacy.place.clone().unwrap();
        assert_eq!((got.privacy.location, got.privacy.usage, got.privacy.errors, got.is_setup_due), (Some(false), Some(true), Some(false), true));
        assert_eq!((place.name.as_str(), place.latitude, place.longitude), ("Zürich", 47.37, 8.55));
        for good in [json!({}), json!({"location": true}), json!({"place": {"city": 1, "name": "A", "latitude": 1.005, "longitude": 2}})] {
            assert!(asked(&of(good.clone())).is_ok(), "{good}");
        }
        let city = |k: &str, v: Value| {
            let mut p = sent["privacy"]["place"].clone();
            p[k] = v;
            json!({"place": p})
        };
        for bad in [Value::Null, json!([]), json!("x"), json!({"location": null}), json!({"usage": 1}), json!({"telemetry": true}),
                    json!({"location": true, "place": sent["privacy"]["place"]}), json!({"place": null}), json!({"place": [1, "A", 0, 0]}),
                    json!({"place": {"city": 0, "name": "", "latitude": 0, "longitude": 0}}), city("city", json!(0)), city("name", json!("a\"b")),
                    city("name", json!("é".repeat(129))), city("latitude", json!(91)), city("country", json!("x"))] {
            assert_eq!(asked(&of(bad.clone())).err(), Some("request"), "{bad}");
        }
    }

    struct Is(Option<u32>);

    impl Peer for Is {
        fn uid(&self) -> Option<u32> {
            self.0
        }
        fn pid(&self) -> Option<i32> {
            None
        }
        fn session(&self) -> Option<Session> {
            None
        }
    }

    #[test]
    fn only_the_setup_user_is_answered_not_even_root() {
        assert_eq!(setup(&Is(Some(4242)), 4242).unwrap().uid, 4242);
        for other in [Some(0), Some(1000), Some(4243), None] {
            assert!(setup(&Is(other), 4242).is_none(), "{other:?}");
        }
    }

    #[test]
    fn a_user_is_found_by_name_or_not_at_all() {
        assert_eq!(uid_of(c"no-such-user-here"), None);
        // As the machine that this runs on has them, if it has any.
        for line in std::fs::read_to_string("/etc/passwd").unwrap_or_default().lines().take(3) {
            let p: Vec<&str> = line.split(':').collect();
            assert_eq!(uid_of(&std::ffi::CString::new(p[0]).unwrap()), p[2].parse().ok(), "{line}");
        }
    }

    #[test]
    fn an_error_is_named_and_its_text_kept_back() {
        assert_eq!(refused(steps::NOT_NEW), json!({"answer": "not-new"}));
        assert_eq!(refused(turns::BUSY), json!({"answer": "busy"}));
        assert_eq!(refused("NoDiskSpace: x"), unavailable("space"));
        assert_eq!(refused(turns::NO_MEMORY), unavailable("memory"));
        assert_eq!(refused("/var/lib/x: Permission denied"), unavailable("error"));
    }

    /// What the setup screen does once it has the key.
    enum Then {
        Says(&'static str),
        Closes,
        /// Its process ends, and another still holds the connection.
        Ends,
        /// Nothing: the time it has is over.
        Waits,
    }

    const LONG: Duration = Duration::from_secs(600);

    /// Task T1757: `state` waits its turn.
    #[test]
    fn state_waits_its_turn() {
        let busy = Mutex::new(());
        let published = std::sync::atomic::AtomicBool::new(false);
        let (acting, is_acting) = std::sync::mpsc::channel();
        let (go, may_go) = std::sync::mpsc::channel::<()>();
        std::thread::scope(|sc| {
            let (busy_there, published_there) = (&busy, &published);
            sc.spawn(move || {
                let (mut screen, mut s) = UnixStream::pair().unwrap();
                let (_process, leader) = UnixStream::pair().unwrap();
                let made = Created { record: record::sample("ann"), recovery_key: steps::key_for_tests("abcd-efgh"), root: Vec::new() };
                screen.write_all(b"{\"op\":\"confirm\"}\n").unwrap();
                let _one = turn(busy_there, TURN, || false).unwrap();
                held(&mut s, made, LONG, leader.as_raw_fd(), |_| {
                    acting.send(()).unwrap();
                    may_go.recv().unwrap();
                    published_there.store(true, std::sync::atomic::Ordering::SeqCst);
                    Ok(())
                }, |_| panic!("undone"));
            });
            is_acting.recv().unwrap();
            let asked = sc.spawn(|| state(&busy, || false, || Ok(!published.load(std::sync::atomic::Ordering::SeqCst))));
            std::thread::sleep(Duration::from_millis(200));
            go.send(()).unwrap();
            assert_eq!(asked.join().unwrap(), Some(json!({"answer": "not-new"})));
        });
    }

    /// first-account.jsonl, every line this socket can say, which the setup
    /// program's tests read too: its requests or its answers, by name. `lock-` is the
    /// lock's, which says what a sign-in does (check.rs).
    pub(crate) fn lines(side: &str) -> Vec<(String, Value)> {
        include_str!("../first-account.jsonl").lines().filter_map(|l| {
            let row: Value = serde_json::from_str(l).unwrap();
            let line = row.get(side)?.clone();
            Some((row["name"].as_str().unwrap().to_string(), line))
        }).collect()
    }

    fn sorted(values: impl IntoIterator<Item = Value>) -> std::collections::BTreeSet<String> {
        values.into_iter().map(|v| v.to_string()).collect()
    }

    #[test]
    fn the_file_of_lines_is_what_this_code_takes_and_says() {
        let requests = lines("request");
        assert_eq!(requests.iter().map(|r| r.0.as_str()).collect::<Vec<_>>(), ["state", "create-with-privacy", "create", "confirm", "signin"]);
        assert_eq!(requests[0].1, json!({"op": "state"}));
        assert!(asked(&requests[1].1).is_ok() && asked(&requests[2].1).is_ok());
        assert_eq!(requests[3].1, json!({"op": "confirm"}));
        let (mut screen, mut s) = UnixStream::pair().unwrap();
        let (_process, leader) = UnixStream::pair().unwrap();
        screen.write_all(format!("{}\nsecret12", requests[4].1).as_bytes()).unwrap();
        assert!(signin_asked(&mut s, leader.as_raw_fd(), LONG).is_some());

        let busy = Mutex::new(());
        let said = |is_new: Result<bool, String>| state(&busy, || false, || is_new).unwrap();
        let mut out = vec![said(Ok(true)), said(Ok(false)), said(Err("x".into()))];
        for e in [steps::NOT_NEW, turns::BUSY, "NoDiskSpace", turns::NO_MEMORY, "x"] {
            out.push(refused(e));
        }
        for why in ["request", "user", "name", "password"] {
            out.push(unavailable(why));
        }
        let (mut screen, mut s) = UnixStream::pair().unwrap();
        assert!(check::ready(&mut s, leader.as_raw_fd()));
        assert!(send_key(&mut s, steps::key_for_tests("abcd-efgh"), KEY));
        drop(s);
        let mut text = String::new();
        screen.read_to_string(&mut text).unwrap();
        out.extend(text.lines().map(|l| serde_json::from_str(l).unwrap()));
        for confirms in [Ok(()), Err(NotDone::Undone(String::new())), Err(NotDone::Unknown(String::new()))] {
            let (after, _) = hold(Then::Says("{\"op\":\"confirm\"}\n"), confirms);
            out.push(serde_json::from_str(after.trim()).unwrap());
        }
        let file = lines("answer").into_iter().filter(|(name, _)| !name.starts_with("signin-") && !name.starts_with("lock-")).map(|(_, v)| v);
        assert_eq!(sorted(out), sorted(file));
    }

    #[test]
    fn after_done_only_one_signin_line_with_its_password_is_taken() {
        let asked = |sent: &str| {
            let (mut screen, mut s) = UnixStream::pair().unwrap();
            let (_process, leader) = UnixStream::pair().unwrap();
            screen.write_all(sent.as_bytes()).unwrap();
            screen.shutdown(std::net::Shutdown::Write).unwrap();
            signin_asked(&mut s, leader.as_raw_fd(), LONG).map(|mut p| p.bytes().to_vec())
        };
        assert_eq!(asked("{\"op\":\"signin\",\"length\":6}\nsecret"), Some(b"secret".to_vec()));
        for other in ["", "{\"op\":\"state\"}\n", "{\"op\":\"signin\",\"length\":6,\"user\":\"bo\"}\nsecret",
                      "{\"op\":\"signin\",\"length\":0}\n", "{\"op\":\"signin\",\"length\":9}\nsecret",
                      "{\"op\":\"signin\"}\n", "yes\n"] {
            assert_eq!(asked(other), None, "{other}");
        }
        let (_screen, mut s) = UnixStream::pair().unwrap();
        let (_process, leader) = UnixStream::pair().unwrap();
        assert!(signin_asked(&mut s, leader.as_raw_fd(), Duration::ZERO).is_none());
    }

    #[test]
    fn the_screen_rules_are_told_new_an_account_or_neither() {
        assert_eq!([computer(true, 0), computer(true, 1), computer(false, 0), computer(false, 2)], ["new", "not-new", "no-account", "not-new"]);
    }

    /// A creation held for `then`: what the screen read after the key, and what
    /// was done, in order. No outcome hangs on how fast this runs.
    fn hold(then: Then, confirms: Result<(), NotDone>) -> (String, Vec<String>) {
        let (mut screen, mut s) = UnixStream::pair().unwrap();
        // Readable once its other end is closed, as a pidfd is once its
        // process has ended.
        let (process, leader) = UnixStream::pair().unwrap();
        let mut process = Some(process);
        let did = Mutex::new(Vec::new());
        let made = Created { record: record::sample("ann"), recovery_key: steps::key_for_tests("abcd-efgh"), root: Vec::new() };
        let mut after = String::new();
        let time = if matches!(then, Then::Waits) { Duration::ZERO } else { LONG };
        std::thread::scope(|sc| {
            sc.spawn(|| {
                held(&mut s, made, time, leader.as_raw_fd(), |r| {
                    did.lock().unwrap().push(format!("confirm {}", r.user_name));
                    confirms
                }, |r| did.lock().unwrap().push(format!("undo {}", r.user_name)));
                s.shutdown(std::net::Shutdown::Both).unwrap();
            });
            let told = b"{\"answer\":\"key\",\"recovery_key\":\"abcd-efgh\"}\n";
            let mut key = vec![0; told.len()];
            screen.read_exact(&mut key).unwrap();
            assert_eq!(key, told);
            if !matches!(then, Then::Waits) {
                assert!(did.lock().unwrap().is_empty(), "something was done before the person's word");
            }
            match then {
                Then::Says(line) => screen.write_all(line.as_bytes()).unwrap(),
                Then::Closes => screen.shutdown(std::net::Shutdown::Both).unwrap(),
                Then::Ends => drop(process.take()),
                Then::Waits => {}
            }
            let _ = screen.read_to_string(&mut after);
        });
        (after, did.into_inner().unwrap())
    }

    #[test]
    fn only_the_persons_word_makes_the_account() {
        let yes = "{\"op\":\"confirm\"}\n";
        let confirmed = |answer: &str| (format!("{answer}\n"), vec!["confirm ann".to_string()]);
        let undone = (String::new(), vec!["undo ann".to_string()]);
        // Its three outcomes. Nothing more is done where it is, or may be, there.
        assert_eq!(hold(Then::Says(yes), Ok(())), confirmed("{\"answer\":\"done\"}"));
        let (answer, did) = hold(Then::Says(yes), Err(NotDone::Undone("disturbed".into())));
        assert_eq!((answer.as_str(), did), ("{\"answer\":\"again\"}\n", vec!["confirm ann".to_string(), "undo ann".into()]));
        assert_eq!(hold(Then::Says(yes), Err(NotDone::Unknown("a disk's error".into()))),
                   confirmed("{\"answer\":\"unavailable\",\"reason\":\"error\"}"));
        for other in ["{\"op\":\"state\"}\n", "{\"op\":\"confirm\",\"admin\":true}\n", "yes\n",
                      "more than the longest line that is read, with no end, and so no word of anyone's"] {
            assert_eq!(hold(Then::Says(other), Ok(())), undone, "{other}");
        }
        assert_eq!(hold(Then::Closes, Ok(())), undone);
        assert_eq!(hold(Then::Ends, Ok(())), undone);
        assert_eq!(hold(Then::Waits, Ok(())), undone);
    }

    #[test]
    fn the_longest_request_fits_its_line() {
        let list = |n: usize| "a".repeat(n);
        let mut r = request();
        for (k, v) in [("user", list(31)), ("name", "\u{1f600}".repeat(256)), ("language", list(record::LOCALE_MAX)),
                       ("layout", list(record::LOCALE_MAX)), ("variant", list(record::LOCALE_MAX))] {
            r[k] = json!(v);
        }
        r["length"] = json!(form::MAX);
        r["privacy"] = json!({"location": false, "usage": false, "errors": false,
                              "place": {"city": (1u64 << 53) - 1, "name": "\u{1f600}".repeat(128), "latitude": -89.99999999999999, "longitude": -179.99999999999997}});
        let (a, _) = asked(&r).ok().unwrap();
        assert_eq!(a.real_name.chars().count(), 256);
        // One character more of any is refused.
        for k in ["user", "name", "language", "layout", "variant"] {
            let longer = with(k, json!(format!("{}a", r[k].as_str().unwrap())));
            assert!(asked(&longer).is_err(), "{k}");
        }
        // Every character of every value written the longest way.
        fn longest(v: &Value) -> String {
            match v {
                Value::String(t) => format!("\"{}\"", t.encode_utf16().map(|u| format!("\\u{u:04x}")).collect::<String>()),
                Value::Object(all) => format!("{{{}}}", all.iter().map(|(k, v)| format!("\"{k}\":{}", longest(v))).collect::<Vec<_>>().join(",")),
                other => other.to_string(),
            }
        }
        let text = format!("{}\n", longest(&r));
        assert!(text.len() <= LINE_MAX && text.len() + 256 > LINE_MAX, "{} bytes, and {LINE_MAX} are read", text.len());
        let (mut screen, mut s) = UnixStream::pair().unwrap();
        screen.write_all(text.as_bytes()).unwrap();
        assert_eq!(line::<LINE_MAX>(&mut s, Instant::now() + LONG), Some(r));
    }
}
