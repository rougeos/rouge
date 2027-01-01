//! The whole service but for its socket, beside a `rouge-answers` and a
//! `rouge-apps` that are played here. Its times are short.

use super::*;
use serde_json::{json, Value};
use rouge_peer::read_message;
use std::collections::{HashMap, HashSet};
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::net::UnixListener;
use std::path::Path;
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};

const MS: Duration = Duration::from_millis(1);
const LONG: Duration = Duration::from_secs(20);
const APP: &str = "org.example.App";

/// A build, by its number.
fn commit(n: usize) -> String {
    format!("{n:064x}")
}

/// What the others know, and how `rouge-answers` behaves.
#[derive(Default)]
struct Known {
    /// Of each app, the words that were answered, and what was asked about.
    answers: HashMap<String, (HashMap<String, bool>, Option<Value>)>,
    /// The app and the word of each question alone that is used up.
    alone: HashSet<(String, String)>,
    about: HashMap<String, Value>,
    fails: bool,
    /// How long a Save takes.
    slow: Duration,
    /// Every Save, as it came.
    saved: Vec<Value>,
    /// How often what is kept was read.
    reads: usize,
    /// The next reply of this method waits: it says so, and goes when it is
    /// told to.
    held: Option<(&'static str, Sender<()>, Receiver<()>)>,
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

/// Holds a reply that is made already, if the test wants that.
fn hold(known: &Mutex<Known>, method: &str) {
    let held = known.lock().unwrap().held.take_if(|h| method.ends_with(h.0));
    if let Some((_, is_made, go)) = held {
        is_made.send(()).unwrap();
        go.recv().unwrap();
    }
}

fn answers(known: &Mutex<Known>, method: &str, p: &Value) -> Value {
    let slow = known.lock().unwrap().slow;
    if method.ends_with("Save") {
        std::thread::sleep(slow);
    }
    let mut known = known.lock().unwrap();
    if known.fails {
        return json!({"error": "com.rougeos.Answers.Failed", "parameters": {}});
    }
    let app = p["app"].as_str().unwrap().to_string();
    match method.rsplit('.').next().unwrap() {
        "Read" => {
            known.reads += 1;
            let (words, asked) = known.answers.get(&app).cloned().unwrap_or_default();
            let state = |w: &str| words.get(w).map_or("unanswered", |yes| if *yes { "yes" } else { "no" });
            let may_ask = |w: &str| !known.alone.contains(&(app.clone(), w.to_string()));
            let mut folders: Vec<&str> = words.keys().map(String::as_str).filter(|w| w.starts_with("folder:")).collect();
            folders.sort();
            let words: Vec<Value> = ["notifications", "files", "microphone", "reauthentication"].into_iter().chain(folders).map(|w| json!({"word": w, "state": state(w), "may_ask": may_ask(w)})).collect();
            let mut said = json!({"id": app, "words": words});
            if let Some(asked) = asked {
                said["asked"] = asked;
            }
            json!({"parameters": {"apps": [said], "revision": 1}})
        }
        "Save" => {
            known.saved.push(p.clone());
            if p["origin"] == "alone" {
                let word = p["answers"][0]["word"].as_str().unwrap().to_string();
                if !known.alone.insert((app.clone(), word.clone())) {
                    return json!({"error": "com.rougeos.Answers.AlreadyAsked", "parameters": {}});
                }
                known.answers.entry(app).or_default().0.insert(word, p["answers"][0]["yes"].as_bool().unwrap());
                return json!({"parameters": {}});
            }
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
        serve(&others.answers, move |method, p| {
            let reply = answers(&of, method, p);
            hold(&of, method);
            reply
        });
        let of = known.clone();
        serve(&others.apps, move |method, p| {
            assert_eq!(method, "com.rougeos.Apps.About");
            hold(&of, method);
            match of.lock().unwrap().about.get(p["id"].as_str().unwrap()) {
                Some(about) => json!({"parameters": about}),
                None => json!({"error": "com.rougeos.Apps.UnknownApp", "parameters": {}}),
            }
        });
        let service = Service {
            questions: Mutex::new(Questions::new(times, "1".into(), Instant::now())),
            changed: Bell::default(),
            others,
            starts: AtomicUsize::new(0),
            uses: Mutex::default(),
            told: Bell::default(),
            teller: Mutex::default(),
            watchers: AtomicUsize::new(0),
            repeat: 100 * MS,
            put_off: 4000 * MS,
            uid: 0,
        };
        let service = Arc::new(service);
        let asks = service.clone();
        std::thread::spawn(move || asks.ask_alone());
        let world = World { service, known, dir };
        world.is_from(APP, true);
        world
    }

    /// Time enough for a dialog.
    fn calm(name: &str) -> World {
        World::new(name, Times { to_be_shown: LONG, in_line: LONG })
    }

    fn is_from(&self, app: &str, is_confirmed: bool) {
        let mut about = json!({"id": app, "name": "The App", "name_from": "source", "source": "flathub", "title": "Flathub", "maker": "not_confirmed", "running": false, "new_field": 1});
        about["reasons"] = json!([{"word": "microphone", "text": "To talk"}]);
        if is_confirmed {
            about["maker"] = "confirmed".into();
            about["publisher"] = "example.org".into();
        }
        self.known.lock().unwrap().about.insert(app.into(), about);
    }

    /// The person was asked about this app: an older build of the install that
    /// `start` is about, or another install.
    fn was_asked(&self, words: &[(&str, bool)], installation: &str) {
        let asked = json!({"installation": installation, "commit": commit(0)});
        let words = words.iter().map(|(w, yes)| (w.to_string(), *yes)).collect();
        self.known.lock().unwrap().answers.insert(APP.into(), (words, Some(asked)));
    }

    /// The next reply of this method waits. What it hears once it is made, and
    /// what lets it go.
    fn hold(&self, method: &'static str) -> (Receiver<()>, Sender<()>) {
        let ((made, is_made), (go, may_go)) = (channel(), channel());
        self.known.lock().unwrap().held = Some((method, made, may_go));
        (is_made, go)
    }

    /// Until no start is served any more.
    fn no_starts(&self) {
        let end = Instant::now() + LONG;
        while self.service.starts.load(Ordering::SeqCst) > 0 {
            assert!(Instant::now() < end);
            std::thread::sleep(10 * MS);
        }
    }

    fn saved(&self) -> Vec<Value> {
        self.known.lock().unwrap().saved.clone()
    }

    fn call(&self, method: &str, parameters: Value, more: bool) -> Caller {
        let (mut ours, mut its) = UnixStream::pair().unwrap();
        let mut call = json!({"method": format!("com.rougeos.Permissions.{method}"), "parameters": parameters, "more": more});
        if method == "Tell" {
            call["oneway"] = true.into();
        }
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
    w.start(|s| s.asked.commit = commit(1)).goes();
    assert_eq!((w.saved().len(), &w.saved()[1]["answers"], &w.saved()[1]["asked"]["commit"]), (2, &json!([]), &json!(commit(1))));
}

/// Whether it is you (D475): the switch starts on also for an app that nobody
/// confirmed, a no is kept as one, and an update that declares it asks for it
/// alone.
#[test]
fn whether_it_is_you() {
    let w = World::calm("whether-it-is-you");
    w.is_from(APP, false);
    let dialog = w.call("Watch", json!({}), true);
    assert_eq!(World::question(&dialog), Value::Null);
    let start = w.start(|s| s.words = vec!["files".into(), "reauthentication".into()]);
    let q = World::question(&dialog);
    assert_eq!((&q["kind"], &q["permissions"]), (&json!("first"), &json!([{"word": "files", "on": false}, {"word": "reauthentication", "on": true}])));
    w.show(&q);
    let answers = json!([{"word": "files", "yes": false}, {"word": "reauthentication", "yes": false}]);
    assert_eq!(w.one("Answer", json!({"number": q["number"], "answers": answers})), done());
    start.goes();
    assert_eq!(w.saved()[0]["answers"], answers);
    assert_eq!(World::question(&dialog), Value::Null);

    w.was_asked(&[("files", true)], "1f-2");
    let start = w.start(|s| {
        s.words = vec!["files".into(), "reauthentication".into()];
        s.asked.commit = commit(1);
    });
    let q = World::question(&dialog);
    assert_eq!((&q["kind"], &q["permissions"]), (&json!("update"), &json!([{"word": "reauthentication", "on": true}])));
    w.show(&q);
    assert_eq!(w.one("Answer", json!({"number": q["number"], "answers": [{"word": "reauthentication", "yes": true}]})), done());
    start.goes();
}

const DOWN: &str = "folder:rw:xdg-download";
const DOCS: &str = "folder:rw:xdg-documents";
const MUSIC: &str = "folder:ro:xdg-music";

fn row(word: &str, folders: &[(&str, &str)], on: bool) -> Value {
    let folders: Vec<Value> = folders.iter().map(|(name, level)| json!({"name": name, "level": level})).collect();
    json!({"word": word, "on": on, "folders": folders})
}

/// Starts with these words and answers the question, which has to be of this
/// kind and these rows, with a yes or a no to all. The words that are saved.
fn asked_and_answered(w: &World, dialog: &Caller, build: usize, words: &[&str], want: (&str, Value), yes: bool) -> Value {
    let words: Vec<String> = words.iter().map(|w| w.to_string()).collect();
    let start = w.start(move |s| {
        s.words = words.clone();
        s.asked.commit = commit(build);
    });
    let q = World::question(dialog);
    assert_eq!((q["kind"].as_str().unwrap(), &q["permissions"]), (want.0, &want.1), "build {build}");
    w.show(&q);
    let answers: Vec<Value> = q["permissions"].as_array().unwrap().iter().map(|p| json!({"word": p["word"], "yes": yes})).collect();
    assert_eq!(w.one("Answer", json!({"number": q["number"], "answers": answers})), done());
    start.goes();
    assert_eq!(World::question(dialog), Value::Null);
    w.saved().last().unwrap()["answers"].clone()
}

/// A build that asks nothing: it goes, and no question stands.
fn goes_unasked(w: &World, build: usize, words: &[&str]) {
    let words: Vec<String> = words.iter().map(|w| w.to_string()).collect();
    w.start(move |s| {
        s.words = words.clone();
        s.asked.commit = commit(build);
    })
    .goes();
    assert_eq!(w.saved().last().unwrap()["answers"], json!([]), "build {build}");
}

fn kept(words: &[(&str, bool)]) -> Value {
    words.iter().map(|(word, yes)| json!({"word": word, "yes": yes})).collect()
}

/// An app that names folders starts the first time: one row, one Save, a word
/// for each folder. A later build is asked about what is new alone.
#[test]
fn folders_are_one_row_and_a_word_each() {
    let w = World::calm("folders");
    let dialog = w.call("Watch", json!({}), true);
    World::question(&dialog);
    let first = ("first", json!([row("files", &[("xdg-download", "write"), ("xdg-music", "read")], true), {"word": "notifications", "on": true}]));
    let said = asked_and_answered(&w, &dialog, 1, &[DOWN, MUSIC, "notifications"], first, true);
    assert_eq!(said, kept(&[(DOWN, true), (MUSIC, true), ("notifications", true)]));
    assert_eq!(w.saved().len(), 1);
    // One new folder.
    let said = asked_and_answered(&w, &dialog, 2, &[DOCS, DOWN, MUSIC], ("update", json!([row("files", &[("xdg-documents", "write")], true)])), false);
    assert_eq!(said, kept(&[(DOCS, false)]));
    // One that was read now to be written, and one below a folder that has a
    // yes, or to be read only where writing has one: held already.
    goes_unasked(&w, 3, &[DOCS, "folder:ro:xdg-download", "folder:rw:xdg-download/x", MUSIC]);
    let said = asked_and_answered(&w, &dialog, 4, &["folder:rw:xdg-music"], ("update", json!([row("files", &[("xdg-music", "write")], true)])), true);
    assert_eq!(said, kept(&[("folder:rw:xdg-music", true)]));
    // All of them, after some: asked as `files`.
    let said = asked_and_answered(&w, &dialog, 5, &["files"], ("update", json!([{"word": "files", "on": true}])), true);
    assert_eq!(said, kept(&[("files", true)]));
    goes_unasked(&w, 6, &["folder:rw:xdg-pictures"]);
}

/// A no to all the folders from before they had words stays one. Narrowed in
/// Settings (`files` no, a folder yes), a new folder is asked.
#[test]
fn an_old_no_and_a_narrowed_yes() {
    let w = World::calm("folders-no");
    let dialog = w.call("Watch", json!({}), true);
    World::question(&dialog);
    w.was_asked(&[("files", false)], "1f-2");
    goes_unasked(&w, 1, &[DOWN, DOCS]);
    w.was_asked(&[("files", false), (DOWN, true)], "1f-2");
    let said = asked_and_answered(&w, &dialog, 2, &[DOCS, DOWN], ("update", json!([row("files", &[("xdg-documents", "write")], true)])), true);
    assert_eq!(said, kept(&[(DOCS, true)]));
    // Another install of the app: all of it anew.
    w.was_asked(&[("files", false)], "1f-1");
    asked_and_answered(&w, &dialog, 3, &[DOWN], ("first", json!([row("files", &[("xdg-download", "write")], true)])), true);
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
    w.start(|s| (s.words, s.asked.commit) = (vec![], commit(1))).goes();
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

/// The other build's question was made before the answer, or its start read
/// what is kept before: either way the person is not asked twice.
#[test]
fn two_builds_of_one_app() {
    let w = World::calm("builds");
    let dialog = w.call("Watch", json!({}), true);
    World::question(&dialog);
    let one = w.start(|_| {});
    let q = World::question(&dialog);
    w.show(&q);
    let others = [1, 2].map(|n| w.start(|s| s.asked.commit = commit(n)));
    let end = Instant::now() + LONG;
    while w.service.starts.load(Ordering::SeqCst) < 3 {
        assert!(Instant::now() < end);
    }
    std::thread::sleep(200 * MS);
    // One more reads what is kept while the answer is on its way.
    w.known.lock().unwrap().slow = 300 * MS;
    let answer = w.call("Answer", json!({"number": q["number"], "answers": said(true, false)}), false);
    std::thread::sleep(100 * MS);
    let late = w.start(|s| s.asked.commit = commit(3));
    assert_eq!(answer.next(), done());
    w.known.lock().unwrap().slow = Duration::ZERO;
    one.goes();
    others.iter().for_each(Caller::goes);
    late.goes();
    assert_eq!(World::question(&dialog), Value::Null);
    let with_words = w.saved().iter().filter(|s| s["answers"] != json!([])).count();
    assert_eq!((w.saved().len(), with_words), (4, 1));
}

/// What was said about no install is no answer for this one.
#[test]
fn an_answer_that_names_no_install() {
    let w = World::calm("no-install");
    let words = [("files".to_string(), true), ("notifications".to_string(), true)];
    w.known.lock().unwrap().answers.insert(APP.into(), (words.into(), None));
    w.start(|s| s.may_ask = false).stops("nobody-to-ask");
    let dialog = w.call("Watch", json!({}), true);
    World::question(&dialog);
    let start = w.start(|_| {});
    let q = World::question(&dialog);
    assert_eq!((&q["kind"], q["permissions"].as_array().unwrap().len()), (&json!("first"), 2));
    w.show(&q);
    assert_eq!(w.one("Answer", json!({"number": q["number"], "answers": said(false, true)})), done());
    start.goes();
    assert_eq!(w.saved()[0]["answers"], said(false, true));
}

/// Nothing is decided on what was read before an answer came.
#[test]
fn an_answer_while_it_is_read() {
    let w = World::calm("while-read");
    let dialog = w.call("Watch", json!({}), true);
    World::question(&dialog);
    let first = w.start(|_| {});
    let q = World::question(&dialog);
    w.show(&q);
    let (is_made, go) = w.hold("Read");
    let late = w.start(|s| s.may_ask = false);
    is_made.recv_timeout(LONG).unwrap();
    // As `keep` does it: the played service has one caller at a time.
    let number = q["number"].as_str().unwrap();
    assert!(w.service.questions().answered(number, Instant::now()).is_some());
    w.was_asked(&[("files", true), ("notifications", true)], "1f-2");
    w.service.questions().saved(number, Some(End::Answered), Instant::now());
    go.send(()).unwrap();
    late.goes();
    first.goes();
}

/// One that leaves while it is asked who the app is from.
#[test]
fn nothing_more_is_read_for_one_that_left() {
    let w = World::calm("left");
    let (is_made, go) = w.hold("About");
    let start = w.start(|_| {});
    is_made.recv_timeout(LONG).unwrap();
    start.leave();
    w.no_starts();
    go.send(()).unwrap();
    assert_eq!(w.known.lock().unwrap().reads, 1);
}

/// That there was nothing to ask is kept slowly.
#[test]
fn a_start_hears_that_it_waits_while_that_is_kept() {
    let w = World::calm("slow-save");
    w.known.lock().unwrap().slow = 2500 * MS;
    let (last, waited) = w.start(|s| s.words = vec![]).end();
    assert_eq!((last, w.saved().len()), (json!({"now": "go"}), 1));
    assert!(waited >= 3, "{waited}");
}

/// It says nothing until one of its few places is free, and lets nobody in, or
/// is not there: the start that waits is still told so, and may leave.
#[test]
fn an_other_that_has_no_place() {
    let dir = std::env::temp_dir().join(format!("rouge-permissions-place-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let others = Others { answers: dir.join("answers"), apps: dir.join("apps") };
    let begun = Instant::now();
    assert!(others.kept(APP, &mut || true).unwrap_err().contains("NotFound"));
    assert!(begun.elapsed() < 1000 * MS, "nothing to wait for");

    let listener = UnixListener::bind(&others.answers).unwrap();
    // SAFETY: a listening socket's own descriptor; none waits but one.
    assert_eq!(unsafe { libc::listen(listener.as_raw_fd(), 0) }, 0);
    let first = UnixStream::connect(&others.answers).unwrap();
    let (mut asked, begun) = (0, Instant::now());
    let mut go_on = || {
        asked += 1;
        asked < 5
    };
    assert!(others.kept(APP, &mut go_on).unwrap_err().contains("nobody waits"));
    assert!(asked == 5 && begun.elapsed() < 2000 * MS, "{asked} times in {:?}", begun.elapsed());
    // Once there is a place it is asked.
    let known = Arc::new(Mutex::new(Known::default()));
    std::thread::spawn(move || {
        std::thread::sleep(300 * MS);
        drop(first);
        for mut s in listener.incoming().flatten() {
            let Ok(call) = read_message(&mut s, 1 << 16, LONG) else { continue };
            let call: Value = serde_json::from_slice(&call).unwrap();
            let _ = write_message(&mut s, answers(&known, call["method"].as_str().unwrap(), &call["parameters"]).to_string().as_bytes(), LONG);
        }
    });
    let open = ["notifications", "files", "microphone", "reauthentication"].map(String::from).to_vec();
    assert_eq!(others.kept(APP, &mut || true), Ok(Kept { open, ..Kept::default() }));

    // A socket that nobody listens at any more, for a moment.
    drop(UnixListener::bind(&others.apps).unwrap());
    let begun = Instant::now();
    assert!(others.about(APP, &mut || begun.elapsed() < 300 * MS).unwrap_err().contains("nobody waits"));
    let (apps, again) = (others.apps.clone(), dir.join("again"));
    std::thread::spawn(move || {
        std::thread::sleep(300 * MS);
        let about = json!({"parameters": {"name": "The App", "source": "x", "maker": "ours", "running": true}});
        serve(&again, move |method, _| if method.ends_with("About") { about.clone() } else { json!({"error": "org.varlink.service.MethodNotFound"}) });
        std::fs::rename(&again, &apps).unwrap();
    });
    assert!(others.about(APP, &mut || true).unwrap().running);
    let _ = std::fs::remove_dir_all(&dir);
}

/// Only what is confirmed is said of where an app is from.
#[test]
fn who_an_app_is_from() {
    let about = |maker, title: Option<&str>| {
        let about = About { name: Some("The App".into()), name_from: Some(NameFrom::Source), title: title.map(String::from), maker, publisher: Some("example.org".into()), is_packaged_by_source: None, running: false, reasons: vec![] };
        let q = question(Kind::First, APP, &["files".into()], None, Some(about));
        (q.source, q.publisher, q.risks, q.permissions[0].on)
    };
    let publisher = Some("example.org".to_string());
    assert_eq!(about(Maker::Confirmed, Some("Flathub")), ("Flathub".into(), publisher.clone(), vec![], true));
    assert_eq!(about(Maker::NotConfirmed, Some("Flathub")), ("Flathub".into(), None, vec!["maker-not-confirmed"], false));
    assert_eq!(about(Maker::Ours, Some("Rouge")), ("Rouge".into(), None, vec![], true));
    assert_eq!(about(Maker::Confirmed, None), (String::new(), publisher, vec!["unknown-source"], true));
    assert_eq!(about(Maker::Ours, None), (String::new(), None, vec![], true), "one that comes with the image");
}

/// The question says who made the package as `rouge-apps` says it, and
/// nothing where that says nothing.
#[test]
fn who_packaged_an_app() {
    for said in [Some(true), Some(false), None] {
        let mut about = json!({"name": "The App", "name_from": "source", "title": "Flatport", "maker": "confirmed", "running": false});
        if let Some(is_packaged) = said {
            about["is_packaged_by_source"] = is_packaged.into();
        }
        let q = question(Kind::First, APP, &["files".into()], None, Some(serde_json::from_value(about).unwrap()));
        assert_eq!(serde_json::to_value(&q).unwrap().get("is_packaged_by_source").and_then(Value::as_bool), said);
        assert!(q.risks.is_empty() && q.permissions[0].on);
    }
}

/// The rule beside the sound server.
struct Rule(Caller);

impl Rule {
    fn new(w: &World) -> Rule {
        let mut rule = Rule(w.call("Tell", json!({}), false));
        rule.all();
        rule
    }
    fn say(&mut self, parameters: Value) {
        self.0.s.write_all(format!("{}\0", json!({"method": "com.rougeos.Permissions.Tell", "parameters": parameters, "oneway": true})).as_bytes()).unwrap();
    }
    fn all(&mut self) {
        self.say(json!({}));
    }
    fn app(&mut self, number: i64, state: &str) {
        self.of(APP, number, state);
    }
    fn of(&mut self, app: &str, number: i64, state: &str) {
        self.say(json!({"use": {"number": number, "word": "microphone", "state": state, "app": app, "name": "x"}}));
    }
    fn ends(&mut self, number: i64) {
        self.say(json!({"use": {"number": number, "word": "microphone"}}));
    }
}

/// The states in the next list.
fn states(sign: &Caller) -> Vec<String> {
    let said = sign.next();
    assert_eq!(said["continues"], true);
    said["parameters"]["uses"].as_array().unwrap().iter().map(|u| u["state"].as_str().unwrap().to_string()).collect()
}

fn is_closed(c: &Caller) -> bool {
    c.heard.recv_timeout(LONG) == Err(RecvTimeoutError::Disconnected)
}

#[test]
fn who_records_is_told() {
    let w = World::calm("uses");
    assert!(is_closed(&w.call("Uses", json!({}), true)), "not known before the rule is there");
    let mut rule = Rule::new(&w);
    let sign = loop {
        let sign = w.call("Uses", json!({}), true);
        if let Ok(first) = sign.heard.recv_timeout(LONG) {
            assert_eq!(first, json!({"parameters": {"uses": []}, "continues": true}));
            break sign;
        }
    };
    let begun = running_time();
    // Many at once, the shortest too, in their order.
    for n in 0..5 {
        rule.app(n, "open");
        rule.ends(n);
    }
    for _ in 0..5 {
        assert_eq!((states(&sign), states(&sign)), (vec!["open".to_string()], vec![]));
    }
    rule.say(json!({"use": {"number": 9, "word": "microphone", "state": "open", "name": "a\nprogram"}}));
    let said = sign.next()["parameters"]["uses"][0].clone();
    assert_eq!((&said["name"], &said["app"], &said["word"]), (&json!("a program"), &Value::Null, &json!("microphone")));
    assert!((begun..=running_time()).contains(&said["since"].as_i64().unwrap()));
    assert_eq!(w.one("Uses", json!({}))["parameters"]["uses"].as_array().unwrap().len(), 1);
    // Three at a time.
    let more = [w.call("Uses", json!({}), true), w.call("Uses", json!({}), true)];
    more.iter().for_each(|c| drop(states(c)));
    assert!(is_closed(&w.call("Uses", json!({}), true)));
    // Another rule in its place, or none: not known.
    let new = Rule::new(&w);
    assert!(is_closed(&rule.0) && is_closed(&sign) && more.iter().all(is_closed));
    let sign = loop {
        let sign = w.call("Uses", json!({}), true);
        if sign.heard.recv_timeout(LONG).is_ok() {
            break sign;
        }
    };
    new.0.leave();
    assert!(is_closed(&sign));
    // What is no call of it ends it too.
    let mut rule = Rule::new(&w);
    rule.say(json!({"use": {"number": 1, "word": "files", "state": "open"}}));
    assert!(is_closed(&rule.0) && is_closed(&w.call("Uses", json!({}), true)));
}

#[test]
fn a_word_alone_is_asked_about() {
    let w = World::calm("alone");
    let dialog = w.call("Watch", json!({}), true);
    World::question(&dialog);
    let mut rule = Rule::new(&w);
    // Too short to ask.
    rule.app(1, "waiting");
    rule.ends(1);
    assert_eq!(dialog.heard.recv_timeout(600 * MS), Err(RecvTimeoutError::Timeout));
    // It stands while one of its recordings waits, and goes with the last.
    let begun = Instant::now();
    rule.app(2, "waiting");
    rule.app(3, "waiting");
    let q = World::question(&dialog);
    assert!(begun.elapsed() >= uses::ASK_AFTER);
    assert_eq!((&q["kind"], &q["id"], &q["name"]), (&json!("alone"), &json!(APP), &json!("The App")));
    assert_eq!(q["permissions"], json!([{"word": "microphone", "on": false, "reason": "To talk"}]));
    rule.ends(2);
    assert_eq!(dialog.heard.recv_timeout(300 * MS), Err(RecvTimeoutError::Timeout));
    rule.ends(3);
    assert_eq!(World::question(&dialog), Value::Null);
    // The next one asks anew, and a yes is kept.
    rule.app(4, "waiting");
    let q = World::question(&dialog);
    w.show(&q);
    let yes = json!([{"word": "microphone", "yes": true}]);
    assert_eq!(w.one("Answer", json!({"number": q["number"], "answers": yes})), done());
    assert_eq!(World::question(&dialog), Value::Null);
    assert_eq!(w.saved(), [json!({"app": APP, "origin": "alone", "answers": yes})]);
    // The rule says so a moment later: nothing is asked meanwhile, or again.
    rule.app(5, "waiting");
    assert_eq!(dialog.heard.recv_timeout(600 * MS), Err(RecvTimeoutError::Timeout));
}

#[test]
fn a_word_alone_that_is_closed_is_a_no() {
    let w = World::calm("alone-closed");
    let dialog = w.call("Watch", json!({}), true);
    World::question(&dialog);
    let mut rule = Rule::new(&w);
    rule.app(1, "waiting");
    let q = World::question(&dialog);
    let close = || w.one("Close", json!({"number": q["number"]}));
    assert_eq!(close(), error("Gone"), "nobody saw it yet");
    w.show(&q);
    // One that is not kept ends the question, and it comes again after a while.
    w.known.lock().unwrap().fails = true;
    let failed = Instant::now();
    assert_eq!(close(), error("Failed"));
    assert_eq!((World::question(&dialog), close()), (Value::Null, error("Gone")));
    w.known.lock().unwrap().fails = false;
    let q = World::question(&dialog);
    assert!(q["kind"] == "alone" && failed.elapsed() >= w.service.put_off);
    w.show(&q);
    // Settings was quicker: that counts, and the question goes.
    w.known.lock().unwrap().alone.insert((APP.into(), "microphone".into()));
    assert_eq!(w.one("Close", json!({"number": q["number"]})), done());
    assert_eq!(World::question(&dialog), Value::Null);
    let saved = json!({"app": APP, "origin": "alone", "answers": [{"word": "microphone", "yes": false}]});
    assert_eq!((w.saved(), w.known.lock().unwrap().answers.len()), (vec![saved], 0));
}

/// A locked screen, or no dialog yet: it waits, and holds no start up.
#[test]
fn a_word_alone_waits_for_the_screen() {
    let w = World::new("alone-waits", Times { to_be_shown: 700 * MS, in_line: 900 * MS });
    let mut rule = Rule::new(&w);
    rule.app(1, "waiting");
    std::thread::sleep(1500 * MS);
    let dialog = w.call("Watch", json!({}), true);
    let q = World::question(&dialog);
    assert_eq!(q["kind"], "alone");
    std::thread::sleep(1500 * MS);
    assert_eq!(dialog.heard.try_recv().ok(), None, "the same one still");
    // Behind a start that came later, whose question nobody shows either.
    let start = w.start(|_| {});
    assert_eq!(World::question(&dialog)["kind"], "first");
    start.stops("nobody-to-ask");
    let again = World::question(&dialog);
    assert_eq!(again, q);
    w.show(&q);
    assert_eq!(w.one("Answer", json!({"number": q["number"], "answers": []})), done());
    assert_eq!(w.saved()[0]["answers"], json!([{"word": "microphone", "yes": false}]));
}

/// Whose turn it is, of several that wait.
#[test]
fn the_app_asked_about_longest_ago_is_next() {
    let program = |app: &str| Program { app: Some(app.into()), name: "x".into(), word: "microphone".into() };
    let start = Instant::now();
    let waiting: Vec<_> = (0..).zip(["a.b.A", "a.b.B", "a.b.C"]).map(|(n, app)| (program(app), start + n * MS)).collect();
    let mut tried = BTreeMap::new();
    let mut asked = Vec::new();
    for round in 1..=4 {
        let now = start + round * 100 * MS;
        let next = first_due(&waiting, &tried, now).unwrap();
        tried.insert(next.clone(), Tried { at: now, again: now });
        asked.push(next.app.unwrap());
    }
    assert_eq!(asked, ["a.b.A", "a.b.B", "a.b.C", "a.b.A"]);
    // One that is put off is passed over, and alone it says when it may be.
    let put_off = Tried { at: start, again: start + 900 * MS };
    let tried = BTreeMap::from([(program("a.b.A"), put_off)]);
    let now = start + 500 * MS;
    assert_eq!(first_due(&waiting[..2], &tried, now), Ok(program("a.b.B")));
    assert_eq!(first_due(&waiting[..1], &tried, now), Err(Some(start + 900 * MS)));
    assert_eq!(first_due(&[], &tried, now), Err(None));
}

/// One that nobody saw makes room for the next app that waits.
#[test]
fn several_apps_wait_for_a_word() {
    let w = World::calm("alone-several");
    let apps = ["a.b.A", "a.b.B", "a.b.C"];
    apps.iter().for_each(|app| w.is_from(app, true));
    let dialog = w.call("Watch", json!({}), true);
    World::question(&dialog);
    let mut rule = Rule::new(&w);
    // All begin and the one asked about goes, over and over. Which one it is
    // depends on the machine here: they are told of one after the other.
    for round in 0..4 {
        (1..).zip(apps).for_each(|(n, app)| rule.of(app, 10 * round + n, "waiting"));
        let q = World::question(&dialog);
        assert!(apps.contains(&q["id"].as_str().unwrap()));
        // The next one of the others would come at once.
        (1..4).for_each(|n| rule.ends(10 * round + n));
        while World::question(&dialog) != Value::Null {}
    }
}

/// The rule begins anew: a question on the screen does not go for that.
#[test]
fn a_word_alone_and_a_rule_that_begins_anew() {
    let w = World::calm("alone-anew");
    let dialog = w.call("Watch", json!({}), true);
    World::question(&dialog);
    let mut rule = Rule::new(&w);
    rule.app(1, "waiting");
    let q = World::question(&dialog);
    w.show(&q);
    rule.0.leave();
    assert_eq!(dialog.heard.recv_timeout(2000 * MS), Err(RecvTimeoutError::Timeout));
    // It has told of the app again, and then of all.
    let mut rule = Rule(w.call("Tell", json!({"use": {"number": 7, "word": "microphone", "state": "waiting", "app": APP}}), false));
    rule.all();
    assert_eq!(dialog.heard.recv_timeout(4000 * MS), Err(RecvTimeoutError::Timeout));
    // Nobody comes back.
    let lost = Instant::now();
    rule.0.leave();
    assert_eq!(World::question(&dialog), Value::Null);
    assert!((4500 * MS..7000 * MS).contains(&lost.elapsed()), "{:?}", lost.elapsed());
}

/// The switch of the microphone starts off, whoever the app is from.
#[test]
fn the_microphone_in_the_first_dialog() {
    let w = World::calm("microphone");
    let dialog = w.call("Watch", json!({}), true);
    World::question(&dialog);
    let start = w.start(|s| s.words = vec!["microphone".into(), "files".into()]);
    let q = World::question(&dialog);
    assert_eq!(q["permissions"], json!([{"word": "files", "on": true}, {"word": "microphone", "on": false, "reason": "To talk"}]));
    start.leave();
}

/// Starts leave room for the dialog, and one too many is told nothing.
#[test]
fn as_many_starts_as_there_is_room_for() {
    let w = World::calm("many");
    let waits: Vec<Caller> = (0..STARTS).map(|n| w.start(|s| s.asked.commit = commit(n))).collect();
    waits.iter().for_each(|c| drop(c.next()));
    let mut s = w.start(|_| {}).s;
    let mut heard = Vec::new();
    s.read_to_end(&mut heard).unwrap();
    assert_eq!(heard, b"");
    waits.into_iter().for_each(Caller::leave);
    w.no_starts();
}

/// A thread of this process, by how often it went to sleep.
fn sleeps(tid: i32) -> u64 {
    let status = std::fs::read_to_string(format!("/proc/self/task/{tid}/status")).unwrap();
    status.lines().find_map(|l| l.strip_prefix("voluntary_ctxt_switches:")).unwrap().trim().parse().unwrap()
}

/// A call that stays, on a thread whose wakes can be counted.
fn staying(w: &World, method: &str) -> (Caller, i32, std::thread::JoinHandle<()>) {
    let (mut ours, mut its) = UnixStream::pair().unwrap();
    ours.write_all(format!("{}\0", json!({"method": format!("com.rougeos.Permissions.{method}"), "parameters": {}, "more": true})).as_bytes()).unwrap();
    let (service, (say_tid, tid)) = (w.service.clone(), channel());
    let thread = std::thread::spawn(move || {
        // SAFETY: no arguments, and it cannot fail.
        say_tid.send(unsafe { libc::gettid() }).unwrap();
        service.answer(&mut its);
    });
    let (say, heard) = channel();
    let reader = BufReader::new(ours.try_clone().unwrap());
    std::thread::spawn(move || {
        for m in reader.split(0).map_while(Result::ok) {
            if say.send(serde_json::from_slice(&m).unwrap()).is_err() {
                return;
            }
        }
    });
    (Caller { s: ours, heard }, tid.recv().unwrap(), thread)
}

/// At rest the dialog and the sign hold their connections: neither is woken,
/// each hears of a change at once, and each is let go at once when it leaves.
#[test]
fn a_dialog_and_a_sign_at_rest_are_not_woken() {
    let w = World::calm("rest");
    let mut rule = Rule::new(&w);
    let (dialog, dialog_tid, dialog_thread) = staying(&w, "Watch");
    assert_eq!(World::question(&dialog), Value::Null);
    let (sign, sign_tid, sign_thread) = loop {
        let (sign, tid, thread) = staying(&w, "Uses");
        if let Ok(first) = sign.heard.recv_timeout(LONG) {
            assert_eq!(first["parameters"]["uses"], json!([]));
            break (sign, tid, thread);
        }
    };
    std::thread::sleep(500 * MS);
    let before = (sleeps(dialog_tid), sleeps(sign_tid));
    std::thread::sleep(10_000 * MS);
    assert_eq!((sleeps(dialog_tid), sleeps(sign_tid)), before, "woken with nothing to hear");

    let begun = Instant::now();
    rule.app(1, "open");
    assert_eq!(states(&sign), ["open"]);
    let start = w.start(|_| {});
    assert_eq!(World::question(&dialog)["kind"], "first");
    assert!(begun.elapsed() < 500 * MS, "{:?}", begun.elapsed());
    start.leave();
    assert_eq!(World::question(&dialog), Value::Null);

    // A refused one goes from the list at its time, which nobody tells.
    rule.ends(1);
    assert_eq!(states(&sign), Vec::<String>::new());
    let refused = Instant::now();
    rule.app(2, "refused");
    assert_eq!(states(&sign), ["refused"]);
    assert_eq!(states(&sign), Vec::<String>::new());
    assert!((9500 * MS..11_500 * MS).contains(&refused.elapsed()), "{:?}", refused.elapsed());

    let left = Instant::now();
    dialog.leave();
    sign.leave();
    dialog_thread.join().unwrap();
    sign_thread.join().unwrap();
    assert!(left.elapsed() < 500 * MS, "{:?}", left.elapsed());
}

/// Nothing rings while a list stands still: those that left are taken away by
/// the next that listens.
#[test]
fn one_that_left_leaves_no_entry() {
    let bell = Bell::default();
    (0..5).for_each(|_| drop(bell.listen().unwrap()));
    let _there = bell.listen().unwrap();
    assert_eq!(bell.entries(), 1);
}

#[test]
fn one_that_asks_once_for_the_list_listens_for_nothing() {
    let w = World::calm("once");
    let _teller = Rule::new(&w);
    // Until it is heard.
    let end = Instant::now() + LONG;
    while w.call("Uses", json!({}), false).heard.recv_timeout(100 * MS).is_err() {
        assert!(Instant::now() < end);
    }
    assert_eq!(w.service.told.entries(), 0);
}
