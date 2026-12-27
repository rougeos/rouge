//! The whole service but for its socket, beside a `rouge-answers` and a
//! `rouge-apps` that are played here. Its times are short.

use super::*;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::net::UnixListener;
use std::path::Path;
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError};
use std::sync::Arc;

const MS: Duration = Duration::from_millis(1);
const LONG: Duration = Duration::from_secs(20);
const APP: &str = "org.example.App";

/// What the others know, and how `rouge-answers` behaves.
#[derive(Default)]
struct Known {
    /// Of each app, the words that were answered, and what was asked about.
    answers: HashMap<String, (HashMap<String, bool>, Option<Value>)>,
    about: HashMap<String, Value>,
    fails: bool,
    /// Every Save, as it came.
    saved: Vec<Value>,
}

struct World {
    service: Arc<Service>,
    known: Arc<Mutex<Known>>,
    dir: PathBuf,
}

impl Drop for World {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn serve(socket: &Path, answer: impl Fn(&str, &Value) -> Value + Send + 'static) {
    let listener = UnixListener::bind(socket).unwrap();
    std::thread::spawn(move || {
        for mut s in listener.incoming().flatten() {
            let Ok(call) = read_message(&mut s, 1 << 16, LONG) else { continue };
            let call: Value = serde_json::from_slice(&call).unwrap();
            let _ = write_message(&mut s, answer(call["method"].as_str().unwrap(), &call["parameters"]).to_string().as_bytes(), LONG);
        }
    });
}

fn answers(known: &Mutex<Known>, method: &str, p: &Value) -> Value {
    let mut known = known.lock().unwrap();
    if known.fails {
        return json!({"error": "com.rougeos.Answers.Failed", "parameters": {}});
    }
    let app = p["app"].as_str().unwrap().to_string();
    match method.rsplit('.').next().unwrap() {
        "Read" => {
            let (words, asked) = known.answers.get(&app).cloned().unwrap_or_default();
            let state = |w: &str| words.get(w).map_or("unanswered", |yes| if *yes { "yes" } else { "no" });
            let words: Vec<Value> = ["notifications", "files"].iter().map(|w| json!({"word": w, "state": state(w), "may_ask": true})).collect();
            let mut said = json!({"id": app, "words": words});
            if let Some(asked) = asked {
                said["asked"] = asked;
            }
            json!({"parameters": {"apps": [said], "revision": 1}})
        }
        "Save" => {
            known.saved.push(p.clone());
            let (words, asked) = known.answers.entry(app).or_default();
            if asked.as_ref().is_some_and(|a| a["installation"] != p["asked"]["installation"]) {
                words.clear();
            }
            *asked = Some(p["asked"].clone());
            for a in p["answers"].as_array().unwrap() {
                words.insert(a["word"].as_str().unwrap().into(), a["yes"].as_bool().unwrap());
            }
            json!({"parameters": {}})
        }
        other => panic!("{other}"),
    }
}

impl World {
    fn new(name: &str, times: Times) -> World {
        let dir = std::env::temp_dir().join(format!("rouge-permissions-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let known = Arc::new(Mutex::new(Known::default()));
        let others = Others { answers: dir.join("answers"), apps: dir.join("apps") };
        let of = known.clone();
        serve(&others.answers, move |method, p| answers(&of, method, p));
        let of = known.clone();
        serve(&others.apps, move |method, p| {
            assert_eq!(method, "com.rougeos.Apps.About");
            match of.lock().unwrap().about.get(p["id"].as_str().unwrap()) {
                Some(about) => json!({"parameters": about}),
                None => json!({"error": "com.rougeos.Apps.UnknownApp", "parameters": {}}),
            }
        });
        let service = Service {
            questions: Mutex::new(Questions::new(times, "1".into(), Instant::now())),
            changed: Condvar::new(),
            others,
            starts: AtomicUsize::new(0),
            repeat: 100 * MS,
            uid: 0,
        };
        let world = World { service: Arc::new(service), known, dir };
        world.is_from(APP, true);
        world
    }

    /// Time enough for a dialog.
    fn calm(name: &str) -> World {
        World::new(name, Times { to_be_shown: LONG, in_line: LONG })
    }

    fn is_from(&self, app: &str, is_confirmed: bool) {
        let mut about = json!({"id": app, "name": "The App", "name_from": "source", "source": "flathub", "title": "Flathub", "maker": "not_confirmed", "running": false, "new_field": 1});
        if is_confirmed {
            about["maker"] = "confirmed".into();
            about["publisher"] = "example.org".into();
        }
        self.known.lock().unwrap().about.insert(app.into(), about);
    }

    /// The person was asked about this app: an older build of the install that
    /// `start` is about, or another install.
    fn was_asked(&self, words: &[(&str, bool)], installation: &str) {
        let asked = json!({"installation": installation, "commit": "old"});
        let words = words.iter().map(|(w, yes)| (w.to_string(), *yes)).collect();
        self.known.lock().unwrap().answers.insert(APP.into(), (words, Some(asked)));
    }

    fn saved(&self) -> Vec<Value> {
        self.known.lock().unwrap().saved.clone()
    }

    fn call(&self, method: &str, parameters: Value, more: bool) -> Caller {
        let (mut ours, mut its) = UnixStream::pair().unwrap();
        let call = json!({"method": format!("com.rougeos.Permissions.{method}"), "parameters": parameters, "more": more});
        ours.write_all(format!("{call}\0").as_bytes()).unwrap();
        let service = self.service.clone();
        std::thread::spawn(move || service.answer(&mut its));
        let (say, heard) = channel();
        let reader = BufReader::new(ours.try_clone().unwrap());
        std::thread::spawn(move || {
            for m in reader.split(0).map_while(Result::ok) {
                if say.send(serde_json::from_slice(&m).unwrap()).is_err() {
                    return;
                }
            }
        });
        Caller { s: ours, heard }
    }

    fn one(&self, method: &str, parameters: Value) -> Value {
        self.call(method, parameters, false).next()
    }

    fn start(&self, change: impl Fn(&mut Start)) -> Caller {
        let mut start = messages::tests::start(APP);
        change(&mut start);
        let mut parameters = json!({"app": start.app, "words": start.words, "asked": start.asked, "may_ask": start.may_ask});
        if let Some(token) = start.token {
            parameters["token"] = token.into();
        }
        self.call("Start", parameters, true)
    }

    /// The question that a dialog is told of next.
    fn question(dialog: &Caller) -> Value {
        let said = dialog.next();
        assert_eq!(said["continues"], true);
        said["parameters"]["question"].clone()
    }

    fn show(&self, q: &Value) {
        assert_eq!(self.one("Shown", json!({"number": q["number"]})), done());
    }
}

fn done() -> Value {
    json!({"parameters": {}})
}

fn error(name: &str) -> Value {
    json!({"error": format!("com.rougeos.Permissions.{name}"), "parameters": {}})
}

/// The other end of one call, and what it hears.
struct Caller {
    s: UnixStream,
    heard: Receiver<Value>,
}

impl Caller {
    fn next(&self) -> Value {
        self.heard.recv_timeout(LONG).unwrap()
    }

    /// The last word of a start, after any number of `waiting`.
    fn end(&self) -> (Value, usize) {
        for n in 0.. {
            let m = self.next();
            if m != json!({"parameters": {"now": "waiting"}, "continues": true}) {
                assert_eq!(self.heard.recv_timeout(LONG), Err(RecvTimeoutError::Disconnected), "it is the last word");
                return (m["parameters"].clone(), n);
            }
        }
        unreachable!()
    }

    fn goes(&self) {
        assert_eq!(self.end().0, json!({"now": "go"}));
    }

    fn stops(&self, why: &str) {
        assert_eq!(self.end().0, json!({"now": "stop", "why": why}));
    }

    fn leave(self) {
        self.s.shutdown(std::net::Shutdown::Both).unwrap();
    }
}

fn said(files: bool, notifications: bool) -> Value {
    json!([{"word": "files", "yes": files}, {"word": "notifications", "yes": notifications}])
}

#[test]
fn a_first_start_and_its_answer() {
    let w = World::calm("first");
    let dialog = w.call("Watch", json!({}), true);
    assert_eq!(World::question(&dialog), Value::Null);
    let start = w.start(|s| s.token = Some("token".into()));
    let q = World::question(&dialog);
    assert_eq!(
        q,
        json!({
            "number": "1-1", "kind": "first", "id": APP, "name": "The App", "name_from": "source", "source": "Flathub", "maker": "confirmed",
            "publisher": "example.org", "risks": [], "running": false, "token": "token",
            "permissions": [{"word": "files", "on": true}, {"word": "notifications", "on": true}],
        })
    );
    assert_eq!(w.one("Watch", json!({}))["parameters"]["question"], q, "one that only looks takes no place");
    let number = &q["number"];
    assert_eq!(w.one("Answer", json!({"number": number, "answers": said(true, true)})), error("Gone"), "nobody saw it yet");
    w.show(&q);
    // A word that it does not have, and a call that is about none.
    assert_eq!(w.one("Answer", json!({"number": number, "answers": [{"word": "camera", "yes": true}]})), error("BadRequest"));
    assert_eq!(w.one("Answer", json!({"number": "1-9", "answers": said(true, true)})), error("Gone"));
    assert_eq!(w.saved(), Vec::<Value>::new());
    // What the dialog leaves out is a no.
    assert_eq!(w.one("Answer", json!({"number": number, "answers": [{"word": "files", "yes": true}]})), done());
    start.goes();
    assert_eq!(World::question(&dialog), Value::Null);
    let asked = messages::tests::start(APP).asked;
    assert_eq!(w.saved(), [json!({"app": APP, "origin": "first", "answers": said(true, false), "asked": asked})]);
    assert_eq!(w.one("Answer", json!({"number": number, "answers": said(true, true)})), error("Gone"));
    // The next build asks for nothing new.
    w.start(|s| s.asked.commit = "new".into()).goes();
    assert_eq!((w.saved().len(), &w.saved()[1]["answers"], &w.saved()[1]["asked"]["commit"]), (2, &json!([]), &json!("new")));
}

#[test]
fn closed_without_an_answer() {
    let w = World::calm("closed");
    let dialog = w.call("Watch", json!({}), true);
    World::question(&dialog);
    let close = |kind: &str, words: Value| {
        let q = World::question(&dialog);
        assert_eq!((&q["kind"], &q["permissions"]), (&json!(kind), &words));
        w.show(&q);
        assert_eq!(w.one("Close", json!({"number": q["number"]})), done());
        assert_eq!(World::question(&dialog), Value::Null);
    };
    let on = |word: &str| json!({"word": word, "on": true});
    let start = w.start(|_| {});
    close("first", json!([on("files"), on("notifications")]));
    start.stops("closed");
    // An update that asks for more: only what is new, and it starts without.
    w.was_asked(&[("notifications", false)], "1f-2");
    let start = w.start(|_| {});
    close("update", json!([on("files")]));
    start.goes();
    // What was said about an install that is gone says nothing.
    w.was_asked(&[("notifications", true), ("files", true)], "1f-1");
    let start = w.start(|_| {});
    close("first", json!([on("files"), on("notifications")]));
    start.stops("closed");
    assert_eq!(w.saved(), Vec::<Value>::new());
}

#[test]
fn nobody_to_ask() {
    let w = World::new("nobody", Times { to_be_shown: 700 * MS, in_line: LONG });
    // Without a dialog, and with one that does not show it.
    for with_dialog in [false, true] {
        let dialog = with_dialog.then(|| w.call("Watch", json!({}), true));
        let begun = Instant::now();
        let (last, waited) = w.start(|_| {}).end();
        assert_eq!(last, json!({"now": "stop", "why": "nobody-to-ask"}));
        assert!(begun.elapsed() >= 600 * MS && waited > 0, "{:?}, {waited}", begun.elapsed());
        drop(dialog);
    }
    w.was_asked(&[("files", true)], "1f-2");
    w.start(|_| {}).goes();
    assert_eq!(w.saved(), Vec::<Value>::new());
}

#[test]
fn a_start_that_must_not_ask() {
    let w = World::calm("must-not");
    let dialog = w.call("Watch", json!({}), true);
    World::question(&dialog);
    w.start(|s| s.may_ask = false).stops("nobody-to-ask");
    w.was_asked(&[("files", true)], "1f-2");
    w.start(|s| s.may_ask = false).goes();
    assert_eq!(w.saved(), Vec::<Value>::new(), "the next press asks");
    // Nothing to ask is nothing to wait for; a risk is.
    w.known.lock().unwrap().answers.clear();
    w.is_from(APP, false);
    let none = |s: &mut Start| (s.may_ask, s.words) = (false, vec![]);
    w.start(none).stops("nobody-to-ask");
    w.is_from(APP, true);
    w.start(none).goes();
    assert_eq!(w.saved().len(), 1);
    assert_eq!(dialog.heard.recv_timeout(300 * MS), Err(RecvTimeoutError::Timeout), "no question was made");
}

#[test]
fn a_risk_alone_is_a_question() {
    let w = World::calm("risk");
    w.is_from(APP, false);
    let dialog = w.call("Watch", json!({}), true);
    World::question(&dialog);
    let none = |s: &mut Start| s.words = vec![];
    let start = w.start(none);
    let q = World::question(&dialog);
    assert_eq!((&q["permissions"], &q["risks"], &q["maker"]), (&json!([]), &json!(["maker-not-confirmed"]), &json!("not_confirmed")));
    w.show(&q);
    assert_eq!(w.one("Answer", json!({"number": q["number"], "answers": []})), done());
    start.goes();
    assert_eq!(World::question(&dialog), Value::Null);
    // It is told once.
    w.start(|s| (s.words, s.asked.commit) = (vec![], "new".into())).goes();
    // Who it is from is not known at all: that is a risk, and no switch is on.
    w.known.lock().unwrap().about.clear();
    w.known.lock().unwrap().answers.clear();
    let start = w.start(|_| {});
    let q = World::question(&dialog);
    assert_eq!((&q["name"], &q["name_from"], &q["risks"]), (&json!(APP), &json!("app"), &json!(["maker-not-confirmed", "unknown-source"])));
    assert_eq!(q["permissions"], json!([{"word": "files", "on": false}, {"word": "notifications", "on": false}]));
    start.leave();
    assert_eq!(World::question(&dialog), Value::Null, "it goes with who waits for it");
}

#[test]
fn answers_that_cannot_be_read_or_kept() {
    let w = World::calm("unread");
    let dialog = w.call("Watch", json!({}), true);
    World::question(&dialog);
    let start = w.start(|_| {});
    let q = World::question(&dialog);
    w.show(&q);
    w.known.lock().unwrap().fails = true;
    let answer = || w.one("Answer", json!({"number": q["number"], "answers": said(true, true)}));
    assert_eq!(answer(), error("Failed"));
    // Flatpak starts it with nothing.
    w.start(|_| {}).goes();
    w.known.lock().unwrap().fails = false;
    assert_eq!(answer(), done(), "the question still stood");
    start.goes();
    std::fs::remove_file(w.dir.join("answers")).unwrap();
    w.start(|_| {}).goes();
}

#[test]
fn two_starts_of_one_app() {
    let w = World::calm("two");
    let starts = [w.start(|_| {}), w.start(|_| {})];
    let end = Instant::now() + LONG;
    while w.service.starts.load(Ordering::SeqCst) < 2 || w.one("Watch", json!({}))["parameters"]["question"].is_null() {
        assert!(Instant::now() < end);
    }
    let dialog = w.call("Watch", json!({}), true);
    let q = World::question(&dialog);
    w.show(&q);
    std::thread::sleep(200 * MS);
    assert_eq!(w.one("Answer", json!({"number": q["number"], "answers": said(true, true)})), done());
    starts.iter().for_each(Caller::goes);
    assert_eq!(World::question(&dialog), Value::Null);
    assert_eq!(w.saved().len(), 1);
}

#[test]
fn a_new_dialog_takes_the_place_of_the_old() {
    let w = World::calm("dialogs");
    let old = w.call("Watch", json!({}), true);
    World::question(&old);
    let start = w.start(|_| {});
    let q = World::question(&old);
    w.show(&q);
    let new = w.call("Watch", json!({}), true);
    assert_eq!(World::question(&new), q);
    assert_eq!(old.heard.recv_timeout(LONG), Err(RecvTimeoutError::Disconnected));
    assert_eq!(w.one("Close", json!({"number": q["number"]})), error("Gone"), "the new one has not shown it");
    w.show(&q);
    assert_eq!(w.one("Close", json!({"number": q["number"]})), done());
    start.stops("closed");
}

/// Starts leave room for the dialog, and one too many is told nothing.
#[test]
fn as_many_starts_as_there_is_room_for() {
    let w = World::calm("many");
    let waits: Vec<Caller> = (0..STARTS).map(|n| w.start(|s| s.asked.commit = n.to_string())).collect();
    waits.iter().for_each(|c| drop(c.next()));
    let mut s = w.start(|_| {}).s;
    let mut heard = Vec::new();
    s.read_to_end(&mut heard).unwrap();
    assert_eq!(heard, b"");
    waits.into_iter().for_each(Caller::leave);
    let end = Instant::now() + LONG;
    while w.service.starts.load(Ordering::SeqCst) > 0 {
        assert!(Instant::now() < end);
        std::thread::sleep(10 * MS);
    }
}
