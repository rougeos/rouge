//! The way in for the setup screen of a new computer (task T863, spec 26
//! section 6.9): the one account that nobody signed in has to ask for. Its
//! socket answers one user, `rouge-setup`, whose number the kernel gives, and
//! two requests, one to a connection, each after `{"answer":"ready"}`:
//!
//! - `{"op":"state"}`: `new` or `not-new`.
//! - `{"op":"create","user":…,"name":…,"language":…,"layout":…,"length":N}` and
//!   the N bytes of the password, and no other field: the account is an
//!   administrator's and may take the whole partition, whoever asks. The answer is
//!   `{"answer":"key","recovery_key":…}`, and there is no account yet. It is
//!   published by `{"op":"confirm"}` on the same connection: `done`, or `again` if
//!   anything came between. A closed connection, any other line or `HOLD` undoes it.
//!
//! While a person reads the key, no lock is held and neither the key nor the
//! password is kept. Other answers: `busy` (another creation is under way),
//! `not-new`, and `unavailable` with its reason.

use crate::check;
use crate::form;
use crate::greet::{line, send, turn, uid_of, ARRIVE, TURN};
use crate::own;
use crate::record::{self, Record};
use crate::signin;
use crate::steps::{self, Created, NewAccount, Res};
use crate::turns;
use crate::util;
use rouge_peer::session::{Peer, Real, Session};
use serde_json::{json, Value};
use std::io::{self, Write};
use std::os::fd::{AsRawFd, OwnedFd};
use std::os::unix::net::UnixStream;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const SOCKET: &str = "/run/rouge/first-account";
/// Its connections at once: a creation, the state, and those given up that we
/// have not yet seen closed.
const CONNECTIONS: usize = 4;
/// How long a creation waits for its person.
const HOLD: Duration = Duration::from_secs(30 * 60);
/// A display name may be 256 characters, each written as `\uXXXX\uXXXX`.
const LINE_MAX: usize = 4096;
const FIELDS: [&str; 6] = ["op", "user", "name", "language", "layout", "length"];

fn unavailable(reason: &str) -> Value {
    json!({"answer": "unavailable", "reason": reason})
}

/// What an error of the service is called here. Its text goes to the log.
fn refused(e: &str) -> Value {
    if e == steps::NOT_NEW {
        json!({"answer": "not-new"})
    } else if e.starts_with("NoDiskSpace") {
        unavailable("space")
    } else if e == turns::NO_MEMORY {
        unavailable("memory")
    } else {
        unavailable("error")
    }
}

/// The account that a request asks for, but for its password; else what is
/// wrong with it.
fn asked(req: &Value) -> Result<NewAccount<'_>, &'static str> {
    let fields = req.as_object().ok_or("request")?;
    if fields.keys().any(|k| !FIELDS.contains(&k.as_str())) {
        return Err("request");
    }
    let text = |k: &str| fields.get(k).and_then(Value::as_str).ok_or("request");
    let (user, real_name, language, layout) = (text("user")?, text("name")?, text("language")?, text("layout")?);
    if !record::valid_locale_name(language) || !record::valid_locale_name(layout) {
        return Err("request");
    }
    if !util::valid_name(user) || record::system_names_and_ids().0.iter().any(|n| n == user) {
        return Err("user");
    }
    if !record::valid_real_name(real_name) {
        return Err("name");
    }
    // The ID, the size and the rest of the answer are the service's to give.
    Ok(NewAccount { user, uid: 0, real_name, admin: true, language: Some(language), layout: Some(layout), size: 0, password: b"" })
}

/// The recovery key, sent; gone from memory whether it was or not.
fn send_key(s: &mut impl Write, mut key: String) -> bool {
    // Sized up front: nothing is moved and left behind. A key is letters,
    // digits and dashes, which JSON writes as they are.
    let mut text = String::with_capacity(64 + key.len());
    text.push_str("{\"answer\":\"key\",\"recovery_key\":\"");
    text.push_str(&key);
    text.push_str("\"}\n");
    util::zero(&mut key);
    let sent = s.write_all(text.as_bytes()).is_ok();
    util::zero(&mut text);
    sent
}

/// The creation that waits for its person: `made` becomes the account at
/// their word, and at anything else `undo` leaves nothing of it.
fn held(s: &mut UnixStream, made: Created, hold: Duration, gone: &dyn Fn() -> bool,
        confirm: impl FnOnce(&Record) -> Res<()>, undo: impl FnOnce(&str)) {
    let Created { record, recovery_key, .. } = made;
    let end = Instant::now() + hold;
    let confirmed = send_key(s, recovery_key) && line::<64>(s, end) == Some(json!({"op": "confirm"})) && !gone();
    if !confirmed {
        return undo(&record.user_name);
    }
    let answer = match confirm(&record) {
        Ok(()) => "done",
        Err(_) => {
            undo(&record.user_name);
            "again"
        }
    };
    send(s, &json!({"answer": answer}));
}

fn create(s: &mut UnixStream, leader: &OwnedFd, req: &Value, busy: &Mutex<()>) {
    let refuse = |s: &mut UnixStream, v: Value| {
        send(s, &v);
    };
    let new = match asked(req) {
        Ok(n) => n,
        Err(why) => return refuse(s, unavailable(why)),
    };
    let length = req["length"].as_u64().and_then(|l| usize::try_from(l).ok()).unwrap_or(0);
    let Some(mut password) = signin::password(s, length) else { return refuse(s, unavailable("password")) };
    if password.bytes().len() > form::NEW_MAX {
        return refuse(s, unavailable("password"));
    }
    let caller = s.as_raw_fd();
    let gone = || turns::hung_up(caller) || check::ended(leader.as_raw_fd());
    // One at a time, its undoing included.
    let Some(_one) = turn(busy, TURN, gone) else {
        return refuse(s, json!({"answer": "busy"}));
    };
    turns::serving(s);
    let made = own::first_make(NewAccount { password: password.bytes(), ..new });
    drop(password);
    match made {
        Ok(made) => held(s, made, HOLD, &gone, own::first_confirm, own::first_undo),
        Err(e) => refuse(s, refused(&e)),
    }
}

fn serve(mut s: UnixStream, leader: OwnedFd, busy: &Mutex<()>) {
    let _ = s.set_write_timeout(Some(Duration::from_secs(5)));
    if !check::ready(&mut s, leader.as_raw_fd()) {
        return;
    }
    let Some(req) = line::<LINE_MAX>(&mut s, Instant::now() + ARRIVE) else { return };
    if req["op"] == "create" {
        return create(&mut s, &leader, &req, busy);
    }
    let answer = if req == json!({"op": "state"}) {
        match own::first_is_new() {
            Ok(true) => json!({"answer": "new"}),
            Ok(false) => json!({"answer": "not-new"}),
            Err(e) => {
                eprintln!("first account: whether this computer is new: {e}");
                unavailable("error")
            }
        }
    } else {
        unavailable("request")
    };
    send(&mut s, &answer);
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
    let listener = check::listen(SOCKET, Some(uid))?;
    std::thread::Builder::new().name("first account".into()).spawn(move || {
        let busy = Arc::new(Mutex::new(()));
        let admit = |peer: &Real| setup(peer, uid).map(|s| ((), s));
        check::accept(&listener, "first account", CONNECTIONS, &admit, Arc::new(move |(), stream, leader| serve(stream, leader, &busy)));
    })?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;

    fn request() -> Value {
        json!({"op": "create", "user": "ann", "name": "Ann B.", "language": "fr_CH.UTF-8", "layout": "ch(fr)", "length": 8})
    }

    #[test]
    fn a_request_names_the_account_and_nothing_else() {
        let req = request();
        let a = asked(&req).ok().unwrap();
        assert_eq!((a.user, a.real_name, a.admin, a.language, a.layout), ("ann", "Ann B.", true, Some("fr_CH.UTF-8"), Some("ch(fr)")));
        for (k, v) in [("admin", json!(true)), ("admin", json!(false)), ("size", json!("1G")), ("uid", json!(1000)), ("password", json!("x"))] {
            let mut r = request();
            r[k] = v;
            assert_eq!(asked(&r).err(), Some("request"), "{k}");
        }
        for (k, v, why) in [("user", json!("../x"), "user"), ("user", json!(7), "request"),
                            ("name", json!("a:b"), "name"), ("language", json!("fr\nX=1"), "request"), ("layout", json!(""), "request"),
                            ("layout", Value::Null, "request")] {
            let mut r = request();
            r[k] = v;
            assert_eq!(asked(&r).err(), Some(why), "{k}");
        }
        assert_eq!(asked(&json!([])).err(), Some("request"));
        // The names of the machine that this runs on, if it has any.
        for name in record::system_names_and_ids().0.iter().filter(|n| util::valid_name(n)) {
            let mut r = request();
            r["user"] = json!(name);
            assert_eq!(asked(&r).err(), Some("user"), "{name}");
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
    fn an_error_is_named_and_its_text_kept_back() {
        assert_eq!(refused(steps::NOT_NEW), json!({"answer": "not-new"}));
        assert_eq!(refused("NoDiskSpace: x"), unavailable("space"));
        assert_eq!(refused(turns::NO_MEMORY), unavailable("memory"));
        assert_eq!(refused("/var/lib/x: Permission denied"), unavailable("error"));
    }

    /// A creation held for `says`, sent once the key has come: what the setup
    /// screen read after it, and what was done, in order.
    fn hold(says: Option<&str>, hold: Duration, gone: bool, confirms: bool) -> (String, Vec<String>) {
        let (mut screen, mut s) = UnixStream::pair().unwrap();
        let did = Mutex::new(Vec::new());
        let made = Created { record: record::sample("ann"), recovery_key: "abcd-efgh".into(), root: Vec::new() };
        let mut after = String::new();
        std::thread::scope(|sc| {
            sc.spawn(|| {
                held(&mut s, made, hold, &|| gone, |r| {
                    did.lock().unwrap().push(format!("confirm {}", r.user_name));
                    if confirms { Ok(()) } else { Err("disturbed".into()) }
                }, |u| did.lock().unwrap().push(format!("undo {u}")));
                s.shutdown(std::net::Shutdown::Both).unwrap();
            });
            let told = b"{\"answer\":\"key\",\"recovery_key\":\"abcd-efgh\"}\n";
            let mut key = vec![0; told.len()];
            screen.read_exact(&mut key).unwrap();
            assert_eq!(key, told);
            assert!(did.lock().unwrap().is_empty(), "something was done before the person's word");
            match says {
                Some("") => screen.shutdown(std::net::Shutdown::Both).unwrap(),
                Some(line) => screen.write_all(line.as_bytes()).unwrap(),
                None => {}
            }
            let _ = screen.read_to_string(&mut after);
        });
        (after, did.into_inner().unwrap())
    }

    #[test]
    fn only_the_persons_word_makes_the_account() {
        let long = Duration::from_secs(60);
        let yes = "{\"op\":\"confirm\"}\n";
        let undone = (String::new(), vec!["undo ann".to_string()]);
        assert_eq!(hold(Some(yes), long, false, true), ("{\"answer\":\"done\"}\n".into(), vec!["confirm ann".into()]));
        assert_eq!(hold(Some(yes), long, false, false), ("{\"answer\":\"again\"}\n".into(), vec!["confirm ann".into(), "undo ann".into()]));
        // Closed, said otherwise, ended before it was read, or never said.
        assert_eq!(hold(Some(""), long, false, true), undone);
        for other in ["{\"op\":\"state\"}\n", "{\"op\":\"confirm\",\"admin\":true}\n", "yes\n", &"x".repeat(80)] {
            assert_eq!(hold(Some(other), long, false, true), undone, "{other}");
        }
        assert_eq!(hold(Some(yes), long, true, true), undone);
        assert_eq!(hold(None, Duration::from_millis(50), false, true), undone);
    }

    #[test]
    fn the_longest_request_fits_its_line() {
        // As the longest a client may write it: every character escaped.
        let mut r = request();
        for (k, n) in [("user", 31), ("language", 64), ("layout", 64)] {
            r[k] = json!("a".repeat(n));
        }
        r["name"] = json!("");
        assert!(r.to_string().len() + 256 * 12 < LINE_MAX);
        assert!(record::valid_real_name(&"\u{1f600}".repeat(256)) && !record::valid_real_name(&"a".repeat(257)));
    }
}
