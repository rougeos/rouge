// SPDX-License-Identifier: GPL-3.0-only
//! The calls against a hub whose one thread is the test, and every line of
//! examples.jsonl, which the desktop's tests read as well.

use std::collections::BTreeMap;
use std::io::Read;
use std::os::unix::fs::PermissionsExt;
use std::sync::Mutex;
use std::sync::atomic::AtomicBool;

use rouge_peer::read_message as read_reply;
use serde_json::Value;

use super::*;
use hub::Order;
use messages::*;
use screen::AtScreen;

const LONG: Duration = Duration::from_secs(5);

fn examples() -> BTreeMap<String, Value> {
    let lines = include_str!("../examples.jsonl").lines();
    lines.map(|l| serde_json::from_str::<Value>(l).unwrap()).map(|v| (v["name"].as_str().unwrap().to_string(), v)).collect()
}

fn request(name: &str) -> String {
    examples()[name]["request"].to_string()
}

fn secret(text: &str) -> Secret {
    let call = format!(r#"{{"method":"{INTERFACE}.JoinSaved","parameters":{{"network":"a","password":"{}"}}}}"#, to_base64(text.as_bytes()));
    match parse(call.as_bytes()) {
        Ok(Call::Do(Wish::JoinSaved { password: Some(p), .. })) => p,
        other => panic!("{other:?}"),
    }
}

fn seen(name: &str, security: Security, bars: u8, network: Option<&str>) -> Seen {
    Seen { name: Name::new(name.as_bytes()), security, bars, network: network.map(String::from), wrong_password: None }
}

/// Everything the service says and reads, by the name of its line. A line that
/// is not here, or not in the file, fails.
#[test]
fn every_example() {
    let home = || seen("Home", Security::Password, 3, Some("7f3a90c2"));
    let cafe = || seen("Cafe", Security::Open, 2, None);
    let work = || seen("Work", Security::Password, 1, Some("c41d07be"));
    let addresses = || ["192.0.2.23", "2001:db8::23"].map(String::from).to_vec();
    let joined = |s: Seen| Some(Joined { name: s.name, security: s.security, bars: s.bars, network: s.network, addresses: addresses() });
    let joining = |s: Seen, asked| Some(Joining { name: s.name, security: s.security, network: s.network, asked });
    let wifi = |on, joined, joining| Some(Wifi { on, held_off_by: None, joined, joining });
    let state = |internet, cable, wifi| {
        State { version: 1, kept: true, saved: 41, internet, internet_checked: None, sign_in_open: None, metered: None, cable, wifi }
    };
    let on = |internet, joined| state(internet, Cable::Unplugged, wifi(true, joined, None));
    let checked = |internet, network| State { internet_checked: Some(5025), ..on(internet, joined(network)) };
    let phone = seen("Ann's phone", Security::Password, 3, Some("02be55a1"));
    let odd = Joined { name: Name::new(b"Caf\xe9"), security: Security::Open, bars: 1, network: Some("90ab12cd".into()), addresses: addresses() };
    let held = Some(Wifi { on: false, held_off_by: Some(HeldBy::Switch), joined: None, joining: None });
    use Internet::{NoInternet, Offline, Online, SignIn, Unknown};
    let states = [
        ("no-devices", state(Offline, Cable::None, None)),
        ("cable-unplugged", state(Offline, Cable::Unplugged, None)),
        ("cable-joining", state(Offline, Cable::Joining, None)),
        ("cable-joined", state(Unknown, Cable::Joined, None)),
        ("wifi-off", state(Offline, Cable::Unplugged, wifi(false, None, None))),
        ("wifi-held-off", state(Offline, Cable::Unplugged, held)),
        ("wifi-on", on(Offline, None)),
        ("wifi-joining-asked", state(Offline, Cable::Unplugged, wifi(true, None, joining(cafe(), true)))),
        ("wifi-joining-by-itself", state(Offline, Cable::Unplugged, wifi(true, None, joining(home(), false)))),
        ("wifi-joined", on(Unknown, joined(home()))),
        ("wifi-joined-not-saved", on(Unknown, joined(cafe()))),
        ("wifi-joined-joining-another", state(Unknown, Cable::Unplugged, wifi(true, joined(home()).map(|j| Joined { addresses: Vec::new(), ..j }), joining(work(), true)))),
        ("wifi-and-cable-joined", state(Unknown, Cable::Joined, wifi(true, joined(home()), None))),
        ("metered", State { metered: Some(true), ..on(Unknown, joined(phone)) }),
        ("not-metered", State { metered: Some(false), ..on(Unknown, joined(home())) }),
        ("not-kept", State { kept: false, saved: 3, ..on(Unknown, joined(home())) }),
        ("name-not-text", on(Unknown, Some(odd))),
        ("checked-unknown", checked(Unknown, home())),
        ("sign-in", checked(SignIn, cafe())),
        ("sign-in-open", State { sign_in_open: Some("http://203.0.113.7/".into()), ..checked(SignIn, cafe()) }),
        ("sign-in-open-ipv6", State { sign_in_open: Some("http://[2001:db8::7]/".into()), ..checked(SignIn, cafe()) }),
        ("no-internet", checked(NoInternet, home())),
        ("online", checked(Online, home())),
    ];
    let near = |networks, is_looking, is_complete| Near { networks, is_looking, is_complete };
    let all = vec![
        home(),
        cafe(),
        Seen { wrong_password: Some(true), ..work() },
        seen("School", Security::Enterprise, 1, None),
        seen("Old printer", Security::Other, 1, None),
    ];
    let lists = [
        ("look-first", near(vec![home()], true, true)),
        ("look-first-nothing-known", near(vec![], true, true)),
        ("look-next", near(all, false, true)),
        ("look-nothing-near", near(vec![], false, true)),
        ("look-not-complete", near(vec![home(), cafe()], false, false)),
    ];
    let password = || Some(secret("correct horse battery staple"));
    let calls = [
        ("look", Call::Look),
        ("join-password", Call::Do(Wish::Join { name: b"Home".into(), is_open: false, password: password() })),
        ("join-open", Call::Do(Wish::Join { name: b"Cafe".into(), is_open: true, password: None })),
        ("join-saved", Call::Do(Wish::JoinSaved { network: "7f3a90c2".into(), password: None })),
        ("join-saved-new-password", Call::Do(Wish::JoinSaved { network: "c41d07be".into(), password: password() })),
        ("leave", Call::Do(Wish::Leave)),
        ("set-wifi-on", Call::Do(Wish::SetWifi(true))),
        ("set-wifi-off", Call::Do(Wish::SetWifi(false))),
        ("check-internet", Call::Do(Wish::CheckInternet)),
        ("list-saved", Call::Do(Wish::ListSaved { by_administrator: false })),
        ("change", Call::Do(Wish::Change { network: "7f3a90c2".into(), revision: 12, join_by_itself: Some(false) })),
        ("forget", Call::Do(Wish::Forget { network: "7f3a90c2".into(), revision: 42, by_administrator: false })),
    ];
    use May::{Change, Forget, Password};
    let kept = |s: Seen, revision, address: &str, saved_by, may: &[May]| Saved {
        network: s.network.unwrap(),
        revision,
        name: s.name,
        security: s.security,
        join_by_itself: true,
        wrong_password: false,
        address: Some(address.into()).filter(|a: &String| !a.is_empty()),
        saved_by,
        may: may.into(),
    };
    let kept_home = || kept(home(), 12, "5e:1b:20:c4:9a:07", SavedBy::Me, &[Change, Forget, Password]);
    let kept_work = |may| Saved { join_by_itself: false, wrong_password: true, ..kept(work(), 41, "d2:70:0f:3e:81:b5", SavedBy::Another, may) };
    let kept_school = kept(seen("School", Security::Enterprise, 1, Some("5e0c9a17")), 9, "", SavedBy::Unknown, &[]);
    let saved = |password_saved| Reply::Joined { network: Some("7f3a90c2".into()), password_saved };
    let mut replies = vec![
        ("join-done", saved(true)),
        ("join-done-saved-already-password-not-saved", saved(false)),
        ("join-done-not-saved", Reply::Joined { network: None, password_saved: false }),
        ("join-done-open-not-saved", Reply::Joined { network: None, password_saved: true }),
        ("join-saved-done", Reply::JoinedSaved { password_saved: true }),
        ("join-saved-done-password-not-saved", Reply::JoinedSaved { password_saved: false }),
        ("leave-done", Reply::Done),
        ("set-wifi-done", Reply::Done),
        ("check-internet-done", Reply::Internet(Online)),
        ("check-internet-sign-in", Reply::Internet(SignIn)),
        ("check-internet-unknown", Reply::Internet(Unknown)),
        ("check-internet-offline", Reply::Internet(Offline)),
        ("list-saved-done", Reply::Saved { networks: vec![kept_home(), kept_work(&[Change, Forget, Password]), kept_school], revision: 41 }),
        ("list-saved-not-administrator", Reply::Saved { networks: vec![kept_home(), kept_work(&[Change, Password])], revision: 41 }),
        ("list-saved-none", Reply::Saved { networks: vec![], revision: 41 }),
        ("change-done", Reply::Changed { revision: 42 }),
        ("forget-done", Reply::Done),
    ];
    let ends = [
        ("refused-not-allowed", End::Refused(Refused::NotAllowed)),
        ("refused-not-administrator", End::Refused(Refused::NotAdministrator)),
        ("refused-changed", End::Refused(Refused::Changed)),
        ("refused-unsupported", End::Refused(Refused::Unsupported)),
        ("refused-full", End::Refused(Refused::Full)),
        ("refused-value", End::Refused(Refused::Value("password"))),
        ("unavailable-no-device", End::Unavailable(Unavailable::NoDevice)),
        ("unavailable-off", End::Unavailable(Unavailable::Off)),
        ("unavailable-held-off", End::Unavailable(Unavailable::HeldOff)),
        ("unavailable-not-running", End::Unavailable(Unavailable::NotRunning)),
        ("unavailable-busy", End::Unavailable(Unavailable::Busy)),
        ("unavailable-failed", End::Unavailable(Unavailable::Failed)),
        ("not-joined-wrong-password", End::NotJoined(NotJoined::WrongPassword)),
        ("not-joined-out-of-reach", End::NotJoined(NotJoined::OutOfReach)),
        ("not-joined-refused", End::NotJoined(NotJoined::Refused)),
        ("not-joined-no-address", End::NotJoined(NotJoined::NoAddress)),
        ("not-joined-timed-out", End::NotJoined(NotJoined::TimedOut)),
        ("not-joined-replaced", End::NotJoined(NotJoined::Replaced)),
        ("not-joined-interrupted", End::NotJoined(NotJoined::Interrupted)),
        ("not-known", End::NotKnown),
        ("bad-request", End::BadRequest),
    ];
    replies.extend(ends.map(|(name, end)| (name, Reply::End(end))));

    let mut left = examples();
    let mut take = |name: &str, what: &str| left.remove(name).unwrap_or_else(|| panic!("no line {name}"))[what].take();
    let value = |text: String| serde_json::from_str::<Value>(&text).unwrap();
    for (name, state) in states {
        assert_eq!(value(state.text()), take(&format!("state-{name}"), "state"), "{name}");
    }
    for (name, list) in lists {
        assert_eq!(value(list.text()), take(name, "answer"), "{name}");
    }
    for (name, call) in calls {
        assert_eq!(parse(take(name, "request").to_string().as_bytes()), Ok(call), "{name}");
    }
    for (name, reply) in replies {
        assert_eq!(value(reply.text()), take(name, "answer"), "{name}");
    }
    assert!(left.is_empty(), "lines that no code says or reads: {:?}", left.keys());
}

#[test]
fn what_is_not_a_call() {
    let join = |p: &str| format!(r#"{{"method":"{INTERFACE}.Join","parameters":{p}}}"#);
    let bad = [
        "".into(),
        "null".into(),
        "[]".into(),
        "{}".into(),
        r#"["com.rougeos.Network.Leave",{}]"#.into(),
        r#"{"method":"com.rougeos.Network"}"#.into(),
        r#"{"method":"com.rougeos.NetworkLeave"}"#.into(),
        r#"{"method":"org.example.Leave"}"#.into(),
        r#"{"method":"com.rougeos.Network.Leave","oneway":true}"#.into(),
        r#"{"method":"com.rougeos.Network.Leave","more":true}"#.into(),
        r#"{"method":"com.rougeos.Network.Look"}"#.into(),
        r#"{"method":"com.rougeos.Network.Leave","parameters":[]}"#.into(),
        r#"{"method":"com.rougeos.Network.Leave","parameters":{"x":1}}"#.into(),
        r#"{"method":"com.rougeos.Network.SetWifi"}"#.into(),
        r#"{"method":"com.rougeos.Network.SetWifi","parameters":{"on":1}}"#.into(),
        r#"{"method":"com.rougeos.Network.SetWifi","parameters":{"on":true,"on":true}}"#.into(),
        r#"{"method":"com.rougeos.Network.ListSaved","parameters":{"network":"a"}}"#.into(),
        r#"{"method":"com.rougeos.Network.Change","parameters":{"network":"a"}}"#.into(),
        r#"{"method":"com.rougeos.Network.Change","parameters":{"network":"a","revision":1,"name":"b"}}"#.into(),
        r#"{"method":"com.rougeos.Network.Forget","parameters":{"network":"a"}}"#.into(),
        r#"{"method":"com.rougeos.Network.Forget","parameters":{"network":"a","revision":-1}}"#.into(),
        join("{}"),
        join(r#"["SG9tZQ==","open"]"#),
        join(r#"{"name":"SG9tZQ==","security":"wep"}"#),
        join(r#"{"name":"SG9tZQ==","security":"password","password":7}"#),
        join(r#"{"name":"SG9tZQ==","security":"open","extra":true}"#),
    ];
    for call in bad {
        assert_eq!(parse(call.as_bytes()), Err(End::BadRequest), "{call}");
    }
    assert_eq!(parse(b"{\"method\":\"\xff\"}"), Err(End::BadRequest));

    let value = |field| Err(End::Refused(Refused::Value(field)));
    let named = |name: &str| parse(join(&format!(r#"{{"name":"{name}","security":"open"}}"#)).as_bytes());
    for name in ["", "SG9t=", "SG9tZQ", "SG9tZQ=", "SG9tZR==", "SG9t ZQ==", "S===", "====", "SG==ZQ==", &to_base64(&[7; 33])] {
        assert_eq!(named(name), value("name"), "{name}");
    }
    assert!(named(&to_base64(&[0; 32])).is_ok());
    let with = |bytes: &[u8]| parse(join(&format!(r#"{{"name":"SG9tZQ==","security":"password","password":"{}"}}"#, to_base64(bytes))).as_bytes());
    for no in [&b""[..], &[b'x'; 64], &[b'a'; 65], b"with\0nul", b"\xff\xfe no text"] {
        assert_eq!(with(no), value("password"), "{no:?}");
    }
    for yes in [&b"x"[..], &[b'x'; 63], &[b'a'; 64], "vélo électrique".as_bytes()] {
        assert!(with(yes).is_ok(), "{yes:?}");
    }
    let open = parse(join(r#"{"name":"SG9tZQ==","security":"open","password":"eHh4eHh4eHg="}"#).as_bytes());
    assert_eq!(open, value("password"));
    for later in ["enterprise", "other"] {
        let call = join(&format!(r#"{{"name":"SG9tZQ==","security":"{later}"}}"#));
        assert_eq!(parse(call.as_bytes()), Err(End::Refused(Refused::Unsupported)));
    }
    for network in ["", "../x", "a b", &"a".repeat(65)] {
        for (method, more) in [("JoinSaved", ""), ("Change", r#","revision":1"#), ("Forget", r#","revision":1"#)] {
            let call = format!(r#"{{"method":"{INTERFACE}.{method}","parameters":{{"network":"{network}"{more}}}}}"#);
            assert_eq!(parse(call.as_bytes()), value("network"), "{method} {network}");
        }
    }
}

#[test]
fn a_password_is_read_whole_and_never_shown() {
    for text in ["a", "ab", "abc", "correct horse battery staple", "????>>>>"] {
        assert_eq!(secret(text), secret(text));
        assert_eq!(format!("{:?}", secret(text)), "a password");
    }
    // `/` may come escaped, and nothing else.
    let call = |p: &str| parse(format!(r#"{{"method":"{INTERFACE}.JoinSaved","parameters":{{"network":"a","password":"{p}"}}}}"#).as_bytes());
    assert_eq!(call(r"Pz8\/Pz8\/"), call("Pz8/Pz8/"));
    assert!(call("Pz8/Pz8/").is_ok());
    assert_eq!(call(r"Pz8\u002f"), Err(End::Refused(Refused::Value("password"))));
}

#[test]
fn what_wpa2_takes_as_a_password() {
    for (text, yes) in [("8 to 63.", true), ("short", false), ("vélo électrique", false), ("tab\tin it", false), (&"a".repeat(64), true)] {
        assert_eq!(secret(text).is_for_wpa2(), yes, "{text}");
    }
}

#[test]
fn a_name_is_shown_without_what_cannot_be_seen() {
    let text = |bytes: &[u8]| serde_json::to_value(Name::new(bytes)).unwrap()["text"].as_str().unwrap().to_string();
    assert_eq!(text("Café ☕ 家".as_bytes()), "Café ☕ 家");
    assert_eq!(text("a\u{202E}b\nc\u{200B}d".as_bytes()), "a\u{FFFD}b\u{FFFD}c\u{FFFD}d");
    assert_eq!(text(b"\0"), "\u{FFFD}");
    // Nor what hides in it: a soft hyphen, joiners, old controls, tags.
    for c in "\u{AD}\u{200C}\u{200D}\u{206A}\u{206F}\u{3164}\u{E0001}\u{E0041}\u{E007F}".chars() {
        assert_eq!(text(format!("Ho{c}me").as_bytes()), "Ho\u{FFFD}me", "{c:?}");
    }
    // An emoji keeps the mark that gives it its colors.
    assert_eq!(text("Café ☕\u{FE0F}".as_bytes()), "Café ☕\u{FE0F}");
}

#[test]
fn the_longest_list_fits() {
    let worst = Seen {
        name: Name::new(&[b'"'; 32]),
        security: Security::Enterprise,
        bars: 3,
        network: Some("a".repeat(64)),
        wrong_password: Some(true),
    };
    let near = Near { networks: vec![worst; SHOWN_MAX], is_looking: false, is_complete: false };
    assert!(near.text().len() <= REPLY_MAX);
    let worst = Saved {
        network: "a".repeat(64),
        revision: 1 << 53,
        name: Name::new(&[0; 32]),
        security: Security::Enterprise,
        join_by_itself: false,
        wrong_password: false,
        address: Some("5e:1b:20:c4:9a:07".into()),
        saved_by: SavedBy::Another,
        may: vec![May::Change, May::Forget, May::Password],
    };
    assert!(Reply::Saved { networks: vec![worst; 300], revision: 1 << 53 }.text().len() <= REPLY_MAX);
}

#[test]
fn who_may_call() {
    let at = |uid, class: &str| Some(AtScreen { uid, class: class.into() });
    let ann = at(1000, "user");
    for (who, screen, yes) in [
        (Who::Root, None, true),
        (Who::Program(1000), ann.clone(), true),
        (Who::Program(1000), at(1000, "user-early"), true),
        (Who::Program(1001), ann.clone(), false),
        (Who::Program(1000), None, false),
        (Who::Another, ann.clone(), false),
        // The setup's screens, and nobody else's under that word.
        (Who::Program(855), at(855, "greeter"), true),
        (Who::Program(1000), at(1000, "greeter"), false),
        (Who::Program(860), at(860, "greeter"), false),
        (Who::Program(855), at(855, "user"), false),
        (Who::Program(990), at(990, "user"), false),
        (Who::Program(1000), at(1000, "manager"), false),
    ] {
        assert_eq!(screen::may(who, screen.as_ref()), yes, "{who:?} {screen:?}");
    }
}

/// A service with Ann at the screen, and the orders that its one thread takes.
struct Bed {
    service: Arc<Service>,
    hub: Arc<Hub>,
    at: Arc<Mutex<Option<AtScreen>>>,
    /// What the account service says of whoever calls, and how often it was asked.
    is_administrator: Arc<AtomicBool>,
    asked: Arc<AtomicU64>,
}

const ANN: Who = Who::Program(1000);

fn bed() -> Bed {
    let at = Arc::new(Mutex::new(Some(AtScreen { uid: 1000, class: "user".into() })));
    let shown = at.clone();
    let hub = Arc::new(Hub::new(move || shown.lock().unwrap().clone()));
    hub.hinder(None);
    Bed { service: Arc::new(Service { hub: hub.clone() }), hub, at, is_administrator: Default::default(), asked: Default::default() }
}

impl Bed {
    /// A connection of `who`, served on a thread of its own.
    fn connect(&self, who: Who) -> UnixStream {
        let (mut ours, theirs) = UnixStream::pair().unwrap();
        let (service, is, asked) = (self.service.clone(), self.is_administrator.clone(), self.asked.clone());
        std::thread::spawn(move || {
            service.attend(&mut ours, who, &|| {
                asked.fetch_add(1, Ordering::Relaxed);
                is.load(Ordering::Relaxed)
            });
        });
        theirs
    }

    fn call(&self, who: Who, message: &str) -> UnixStream {
        let mut s = self.connect(who);
        write_message(&mut s, message.as_bytes(), LONG).unwrap();
        s
    }

    fn order(&self) -> Order {
        until(|| self.hub.take())
    }

    /// Until somebody has opened a list.
    fn opened(&self) {
        until(|| self.hub.is_opened().then_some(()));
    }
}

fn until<T>(test: impl Fn() -> Option<T>) -> T {
    let end = Instant::now() + LONG;
    loop {
        if let Some(got) = test() {
            return got;
        }
        assert!(Instant::now() < end, "it does not come");
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn hear(s: &mut UnixStream) -> Value {
    serde_json::from_slice(&read_reply(s, REPLY_MAX, LONG).unwrap()).unwrap()
}

fn line(name: &str) -> Value {
    examples()[name]["answer"].clone()
}

#[test]
fn others_are_refused_before_anything_is_read() {
    let bed = bed();
    for who in [Who::Program(1001), Who::Another] {
        // Not a word sent.
        assert_eq!(hear(&mut bed.connect(who)), line("refused-not-allowed"));
    }
    *bed.at.lock().unwrap() = None;
    assert_eq!(hear(&mut bed.connect(ANN)), line("refused-not-allowed"));
    assert!(!bed.hub.has_orders());
}

#[test]
fn somebody_else_at_the_screen_before_the_call_is_sent() {
    let bed = bed();
    let mut s = bed.connect(ANN);
    std::thread::sleep(Duration::from_millis(100));
    bed.at.lock().unwrap().as_mut().unwrap().uid = 1001;
    write_message(&mut s, request("leave").as_bytes(), LONG).unwrap();
    assert_eq!(hear(&mut s), line("refused-not-allowed"));
    assert!(!bed.hub.has_orders());
}

#[test]
fn a_wish_and_its_end() {
    let bed = bed();
    let mut s = bed.call(ANN, &request("join-open"));
    let Order { who: ANN, wish, tell, .. } = bed.order() else { panic!() };
    assert_eq!(wish, Wish::Join { name: b"Cafe".into(), is_open: true, password: None });
    tell.try_send(Reply::Joined { network: Some("7f3a90c2".into()), password_saved: true }).unwrap();
    assert_eq!(hear(&mut s), line("join-done"));
    // Closed by us, after one reply.
    assert_eq!(s.read(&mut [0; 1]).unwrap(), 0);

    // An order that is dropped: nobody knows how it ended.
    let mut s = bed.call(Who::Root, &request("set-wifi-on"));
    drop(bed.order());
    assert_eq!(hear(&mut s), line("not-known"));

    let mut s = bed.call(ANN, "x".repeat(CALL_MAX + 1).as_str());
    assert_eq!(hear(&mut s), line("bad-request"));
}

/// The setup of a new computer has it asked while it is at the screen (D453),
/// and the sign-in screen never.
#[test]
fn who_has_the_network_asked() {
    const GREETER: u32 = 60;
    let bed = bed();
    let setup = Who::Program(855);
    for (who, uid, class) in [(setup, 855, "greeter"), (Who::Root, GREETER, "greeter"), (ANN, 1000, "user")] {
        *bed.at.lock().unwrap() = Some(AtScreen { uid, class: class.into() });
        let mut s = bed.call(who, &request("check-internet"));
        bed.order().tell.try_send(Reply::Internet(Internet::SignIn)).unwrap();
        assert_eq!(hear(&mut s), line("check-internet-sign-in"), "{who:?}");
    }
    // The setup's user with somebody else at the screen, or nobody.
    for screen in [Some((GREETER, "greeter")), Some((1000, "user")), None] {
        *bed.at.lock().unwrap() = screen.map(|(uid, class)| AtScreen { uid, class: class.into() });
        for who in [Who::Program(GREETER), Who::Another, setup] {
            // Before a word is sent.
            assert_eq!(hear(&mut bed.connect(who)), line("refused-not-allowed"), "{who:?} {screen:?}");
        }
    }
    assert!(!bed.hub.has_orders());
}

/// Asked for each call anew: the right can come and go while somebody is signed
/// in.
#[test]
fn who_is_an_administrator_is_asked_for_each_call() {
    let bed = bed();
    for by_administrator in [false, true, false] {
        bed.is_administrator.store(by_administrator, Ordering::Relaxed);
        let _s = bed.call(ANN, &request("forget"));
        assert_eq!(bed.order().wish, Wish::Forget { network: "7f3a90c2".into(), revision: 42, by_administrator });
        let _s = bed.call(ANN, &request("list-saved"));
        assert_eq!(bed.order().wish, Wish::ListSaved { by_administrator });
    }
    assert_eq!(bed.asked.load(Ordering::Relaxed), 6);
    // Nor is it asked for what anybody at the screen may, or of somebody who is
    // not there.
    let _s = bed.call(ANN, &request("change"));
    assert!(matches!(bed.order().wish, Wish::Change { .. }));
    assert_eq!(hear(&mut bed.connect(Who::Program(1001))), line("refused-not-allowed"));
    assert_eq!(bed.asked.load(Ordering::Relaxed), 6);
}

#[test]
fn an_order_goes_with_its_caller_until_it_begins() {
    let bed = bed();
    let as_it_was = Some(Reply::End(End::Unavailable(Unavailable::Failed)));
    // Nobody has taken it: nothing was done, and nothing will be.
    let begun = Instant::now();
    assert_eq!(bed.hub.ask(ANN, Wish::Leave, Duration::from_millis(400), &|_| false), as_it_was);
    assert!(begun.elapsed() >= Duration::from_millis(400));
    assert_eq!(bed.hub.ask(ANN, Wish::Leave, LONG, &|_| true), None);
    assert!(!bed.hub.has_orders());
    // One after the other that leaves: no place is kept from anybody.
    let calls: Vec<_> = (0..8).map(|_| bed.call(ANN, &request("leave"))).collect();
    until(|| bed.hub.has_orders().then_some(()));
    drop(calls);
    until(|| (!bed.hub.has_orders()).then_some(()));
    // Once it has begun it goes on, and nobody knows how it ends.
    std::thread::scope(|t| {
        let late = t.spawn(|| bed.hub.ask(ANN, Wish::Leave, Duration::from_millis(400), &|_| false));
        let order = bed.order();
        assert_eq!(late.join().unwrap(), Some(Reply::End(End::NotKnown)));
        assert!(order.tell.try_send(Reply::Done).is_err());
    });
}

#[test]
fn a_list_from_its_first_answer_to_its_end() {
    let bed = bed();
    let mut s = bed.call(ANN, &request("look"));
    bed.opened();
    // What is known already comes first, before the look around.
    let home = seen("Home", Security::Password, 3, Some("7f3a90c2"));
    bed.hub.show(vec![home.clone()], false);
    assert_eq!(hear(&mut s), line("look-first"));
    bed.hub.look_begins();
    // A list that is opened now waits for a look around of its own.
    let mut second = bed.call(ANN, &request("look"));
    bed.opened();
    assert_eq!(hear(&mut second), line("look-first"));
    // Its end comes with what it has found, and not a moment before.
    bed.hub.show(vec![], true);
    assert_eq!(hear(&mut s), line("look-nothing-near"));
    assert_eq!(hear(&mut second), line("look-first-nothing-known"));
    // One closes; the other goes on.
    drop(s);
    bed.hub.look_begins();
    bed.hub.show(vec![], true);
    assert_eq!(hear(&mut second), line("look-nothing-near"));
    assert!(bed.hub.is_looked_at());
    // Somebody else comes to the screen.
    bed.at.lock().unwrap().as_mut().unwrap().uid = 1001;
    assert_eq!(hear(&mut second), line("refused-not-allowed"));
    until(|| (!bed.hub.is_looked_at()).then_some(()));
    // Nothing that comes late is kept.
    bed.at.lock().unwrap().as_mut().unwrap().uid = 1000;
    bed.hub.show(vec![home], false);
    let mut s = bed.call(ANN, &request("look"));
    assert_eq!(hear(&mut s), line("look-first-nothing-known"));
    bed.hub.hinder(Some(Unavailable::Off));
    assert_eq!(hear(&mut s), line("unavailable-off"));
    assert_eq!(hear(&mut bed.call(ANN, &request("look"))), line("unavailable-off"));
}

#[test]
fn only_so_many_lists() {
    let bed = bed();
    let places: Vec<_> = std::thread::scope(|t| {
        let open: Vec<_> = (0..hub::LOOKS).map(|_| t.spawn(|| bed.hub.look(1000))).collect();
        open.into_iter().map(|o| o.join().unwrap().ok().unwrap()).collect()
    });
    assert_eq!(bed.hub.look(1000).err(), Some(Unavailable::Busy));
    assert!(bed.hub.look(0).is_ok());
    drop(places);
    assert!(bed.hub.look(1000).is_ok());
    let too_many = (0..SHOWN_MAX + 1).map(|i| seen(&i.to_string(), Security::Open, 1, None)).collect();
    let place = bed.hub.look(1000).ok().unwrap();
    bed.hub.show(too_many, false);
    let near = place.now().unwrap();
    assert_eq!((near.networks.len(), near.is_complete), (SHOWN_MAX, false));
}

#[test]
fn the_file_is_replaced_whole() {
    let folder = std::env::temp_dir().join(format!("rouge-network-file-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    let path = folder.join("state.json");
    std::fs::write(&path, "of an earlier process").unwrap();
    std::fs::write(folder.join(".state.json.new"), "half of one").unwrap();
    let mut file = StateFile::new(&folder).unwrap();
    assert!(!path.exists());
    let state = State {
        version: 1,
        kept: true,
        saved: 41,
        internet: Internet::Offline,
        internet_checked: None,
        sign_in_open: None,
        metered: None,
        cable: Cable::Unplugged,
        wifi: None,
    };
    file.say(Some(state.clone())).unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    assert_eq!(serde_json::from_str::<Value>(&text).unwrap(), examples()["state-cable-unplugged"]["state"]);
    assert_eq!(std::fs::metadata(&path).unwrap().permissions().mode() & 0o777, 0o644);
    // The same again is not written: whoever watches is not woken.
    std::fs::write(&path, "untouched").unwrap();
    file.say(Some(state.clone())).unwrap();
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "untouched");
    // Another is a new file, so nobody reads half of one.
    let mut open = std::fs::File::open(&path).unwrap();
    file.say(Some(State { cable: Cable::Joining, ..state })).unwrap();
    let mut old = String::new();
    open.read_to_string(&mut old).unwrap();
    assert_eq!(old, "untouched");
    assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 1);
    file.say(None).unwrap();
    assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 0);
    std::fs::remove_dir_all(&folder).unwrap();
}

#[test]
fn a_count_that_starts_again_is_higher() {
    let mut count = file::Count::new();
    let first = count.now();
    assert_eq!(count.next(), first + 1);
    std::thread::sleep(Duration::from_millis(5));
    assert!(file::Count::new().now() > count.now());
    assert!(first < 1 << 53);
}
