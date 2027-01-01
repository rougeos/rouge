//! What the service needs of the two buses, and of rouge-answers, asked of a
//! unit of its own (units/rouge-apps-bus@.service): the service reads what
//! sources send, a way to the session's bus is a way out of its unit, and
//! whoever reaches rouge-answers can answer for the person. Five errands, each
//! with its own fixed command, and nothing of a source's in any of them but
//! apps' ids. Both ends are this program.

use crate::wire::is_app_id;
use crate::{reserved, rules};
use rouge_peer::{folder, read_message, write_message, ReadError};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeSet;
use std::io::ErrorKind;
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Duration;

const TIME: Duration = Duration::from_secs(5);
/// A little more than the unit gives it (RuntimeMaxSec=).
const WORK_TIME: Duration = Duration::from_secs(12);

#[derive(Debug, Serialize, Deserialize)]
pub enum Errand {
    /// The session's bus reads its service files again. Flatpak asks for that
    /// too, but the second half has no way to the bus: without this the bus
    /// does not list the names of an account's first app (T516).
    Reload,
    /// Whether nobody uses the computer: what the person's sessions say of
    /// themselves to the login service.
    IsIdle,
    /// The portals and rouge-answers forget what the person allowed an app.
    Forget(String),
    /// rouge-answers forgets every app but these and the system's own.
    Keep(BTreeSet<String>),
    /// What the person allowed an app, as rouge-answers has it.
    Allowed(String),
}

/// What the person said yes to, and for which install of the app they said it.
#[derive(Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Allowed {
    pub words: Vec<String>,
    /// As Flatpak wrote it: `crate::apps::install_of` gives the same.
    pub installation: Option<String>,
}

/// The socket of rouge-answers (os/services/answers).
const ANSWERS: &str = "/run/rouge-answers/answers";

/// What an errand finds on the machine; other places in the tests.
struct Places<'a> {
    answers: &'a Path,
    reserved: &'a Path,
}
/// The longest errand: every app of an account, 4,000 of the longest ids.
const ERRAND_MAX: usize = 1 << 20;
/// The longest reply of rouge-answers, as its interface promises it.
const ANSWERS_MAX: usize = 1 << 20;
/// 16 words of 64 letters at the most, and an install.
pub(crate) const ALLOWED_MAX: usize = folder::KEPT_MAX * (folder::WORD_MAX + 3) + 4096;

/// What came of an errand. None: not known.
type Answer = Option<bool>;

/// Has an errand done, and gives its answer.
pub fn ask(socket: &Path, errand: &Errand) -> Result<Answer, String> {
    send(socket, errand, 64)
}

/// What the person allowed an app.
pub fn allowed(socket: &Path, id: &str) -> Result<Allowed, String> {
    send(socket, &Errand::Allowed(id.into()), ALLOWED_MAX)
}

fn send<T: DeserializeOwned>(socket: &Path, errand: &Errand, max: usize) -> Result<T, String> {
    let mut s = UnixStream::connect(socket).map_err(|e| format!("{}: {e}", socket.display()))?;
    write_message(&mut s, &serde_json::to_vec(errand).map_err(|e| e.to_string())?, TIME).map_err(|e| e.to_string())?;
    let answer = read_message(&mut s, max, WORK_TIME).map_err(|e| format!("{errand:?}: no answer ({e:?})"))?;
    serde_json::from_slice(&answer).map_err(|e| e.to_string())
}

/// The other end: one errand, on the standard input.
pub fn work(uid: u32) -> Result<(), String> {
    answer(&mut rules::caller(uid)?, uid, &run, &Places { answers: Path::new(ANSWERS), reserved: Path::new(reserved::LIST) })
}

/// Starts a program with these arguments, and gives what it printed.
type Run<'a> = &'a dyn Fn(&str, &[&str]) -> Result<String, String>;

/// Does one errand with `run`, or at the socket of rouge-answers. What is not
/// one of the five, or names no app, starts nothing and gets no answer.
fn answer(s: &mut UnixStream, uid: u32, run: Run, places: &Places) -> Result<(), String> {
    const BUS: &str = "/usr/bin/busctl";
    const RELOAD: [&str; 7] = ["--user", "--timeout=5", "call", "org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus", "ReloadConfig"];
    let errand = read_message(s, ERRAND_MAX, TIME).map_err(|e| format!("no errand ({e:?})"))?;
    let done: Answer = match serde_json::from_slice(&errand).map_err(|_| "not an errand")? {
        Errand::Reload => run(BUS, &RELOAD).map(|_| Some(true))?,
        // Nobody there who knows is no fault.
        Errand::IsIdle => {
            let user = format!("/org/freedesktop/login1/user/_{uid}");
            let ask = ["--system", "--timeout=5", "get-property", "org.freedesktop.login1", &user, "org.freedesktop.login1.User", "IdleHint"];
            run(BUS, &ask).ok().and_then(|said| is_idle(&said))
        }
        Errand::Forget(id) if is_app_id(&id) => {
            // Both, whatever comes of the first. The portals second: their
            // store can hang until this unit is ended.
            let answers = forget(places.answers, &id);
            run("/usr/bin/flatpak", &["permission-reset", &id])?;
            answers.map(|()| Some(true))?
        }
        Errand::Allowed(id) if is_app_id(&id) => {
            let said = serde_json::to_vec(&said_yes(places.answers, &id)?).map_err(|e| e.to_string())?;
            return write_message(s, &said, TIME).map_err(|e| e.to_string());
        }
        Errand::Forget(_) | Errand::Allowed(_) => return Err("not an app's id".into()),
        Errand::Keep(ids) => {
            keep(places, &ids)?;
            Some(true)
        }
    };
    write_message(s, &serde_json::to_vec(&done).map_err(|e| e.to_string())?, TIME).map_err(|e| e.to_string())
}

/// Has rouge-answers forget what is not among these apps. The system's own are
/// not Flatpak's, so no list of what is installed has them: they are left
/// alone, and nothing is forgotten while it is not known which they are.
fn keep(places: &Places, installed: &BTreeSet<String>) -> Result<(), String> {
    let mut gone = Vec::new();
    for id in answered(places.answers)?.difference(installed) {
        if !reserved::is_kept(places.reserved, id, false)? {
            gone.push(id.clone());
        }
    }
    // One that fails keeps no other from being forgotten.
    let failed: Vec<String> = gone.iter().filter_map(|id| forget(places.answers, id).err()).collect();
    failed.first().map_or(Ok(()), |e| Err(format!("{} of {} apps are not forgotten: {e}", failed.len(), gone.len())))
}

/// Has rouge-answers forget one app.
fn forget(socket: &Path, id: &str) -> Result<(), String> {
    call(socket, "Forget", serde_json::json!({"app": id})).map(drop)
}

/// The apps that the person has answered for.
fn answered(socket: &Path) -> Result<BTreeSet<String>, String> {
    let said = call(socket, "Read", serde_json::json!({}))?;
    let ids = said.map(|p| p["apps"].as_array().into_iter().flatten().filter_map(|a| a["id"].as_str().map(String::from)).collect());
    Ok(ids.unwrap_or_default())
}

/// What the person said yes to for one app. It is asked on an image that asks
/// the person: there it is a fault that nobody keeps answers.
fn said_yes(socket: &Path, id: &str) -> Result<Allowed, String> {
    let said = call(socket, "Read", serde_json::json!({"app": id}))?.ok_or("nobody keeps answers")?;
    let app = &said["apps"][0];
    let yes = app["words"].as_array().into_iter().flatten().filter(|w| w["state"] == "yes");
    Ok(Allowed { words: yes.filter_map(|w| w["word"].as_str().map(String::from)).collect(), installation: app["asked"]["installation"].as_str().map(String::from) })
}

/// What rouge-answers says to a call; None on an image that comes without it.
fn call(socket: &Path, method: &str, parameters: Value) -> Result<Option<Value>, String> {
    let call = serde_json::json!({"method": format!("com.rougeos.Answers.{method}"), "parameters": parameters}).to_string();
    // It closes a connection when the person has too many: then again.
    for _ in 0..10 {
        let mut s = match UnixStream::connect(socket) {
            Err(e) if e.kind() == ErrorKind::NotFound => {
                rouge_peer::log!("rouge-apps: no {}: nobody keeps answers here", socket.display());
                return Ok(None);
            }
            s => s.map_err(|e| format!("{}: {e}", socket.display()))?,
        };
        let said = write_message(&mut s, call.as_bytes(), TIME).map_err(|_| ReadError::Closed).and_then(|()| read_message(&mut s, ANSWERS_MAX, TIME));
        match said {
            Ok(b) => {
                let mut v: Value = serde_json::from_slice(&b).map_err(|e| e.to_string())?;
                return if v["error"].is_null() { Ok(Some(v["parameters"].take())) } else { Err(format!("rouge-answers: {method}: {}", v["error"])) };
            }
            Err(ReadError::Closed | ReadError::Io(ErrorKind::ConnectionReset)) => std::thread::sleep(Duration::from_millis(100)),
            Err(e) => return Err(format!("rouge-answers: {method}: {e:?}")),
        }
    }
    Err(format!("rouge-answers: {method}: no answer"))
}

/// The login service's word, `b true` or `b false`.
fn is_idle(said: &str) -> Answer {
    said.trim().strip_prefix("b ")?.parse().ok()
}

fn run(program: &str, arguments: &[&str]) -> Result<String, String> {
    let out = Command::new(program).args(arguments).stdin(Stdio::null()).output().map_err(|e| format!("{program}: {e}"))?;
    if !out.status.success() {
        return Err(format!("{program} {}: {}", arguments[0], String::from_utf8_lossy(&out.stderr).trim().escape_debug()));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::cell::RefCell;
    use std::os::unix::net::UnixListener;
    use std::path::PathBuf;
    use std::sync::{Arc, Mutex};

    fn told(message: &str) -> (Vec<String>, Option<Answer>) {
        told_at(message, Path::new("/none/answers"), true)
    }

    /// What one message has it start, and what it answers. `portals`: whether
    /// they do what they are asked.
    fn told_at(message: &str, answers: &Path, portals: bool) -> (Vec<String>, Option<Answer>) {
        let (mut ours, mut its) = UnixStream::pair().unwrap();
        write_message(&mut ours, message.as_bytes(), TIME).unwrap();
        let started = RefCell::new(Vec::new());
        let run = |program: &str, arguments: &[&str]| {
            started.borrow_mut().push(format!("{program} {}", arguments.join(" ")));
            let fails = !portals && arguments.contains(&"permission-reset");
            if fails { Err("no such name".into()) } else { Ok(String::new()) }
        };
        let result = answer(&mut its, 1000, &run, &Places { answers, reserved: Path::new("/none/reserved") });
        drop(its);
        let said = read_message(&mut ours, 64, TIME).ok().map(|m| serde_json::from_slice(&m).unwrap());
        assert_eq!(result.is_ok(), said.is_some());
        (started.into_inner(), said)
    }

    #[test]
    fn five_errands_and_no_other() {
        let forget = |id: &str| serde_json::to_string(&Errand::Forget(id.into())).unwrap();
        let (started, said) = told(r#""Reload""#);
        assert!(started.len() == 1 && started[0].ends_with(" ReloadConfig") && said == Some(Some(true)), "{started:?} {said:?}");
        let (started, said) = told(r#""IsIdle""#);
        assert!(started.len() == 1 && started[0].ends_with(" /org/freedesktop/login1/user/_1000 org.freedesktop.login1.User IdleHint") && said == Some(None), "{started:?} {said:?}");
        assert_eq!(["b true\n", "b false\n", "", "u 1"].map(is_idle), [Some(true), Some(false), None, None]);
        assert_eq!(told(&forget("org.example.App")), (vec!["/usr/bin/flatpak permission-reset org.example.App".into()], Some(Some(true))));
        for bad in [r#""Quit""#, r#""IsMetered""#, r#"{"Forget":"org.example.App","more":1}"#, r#"{"Call":"org.example.App"}"#, "Reload", "", "[]", &forget("--all"), &forget(""), &forget("app"), &forget("org.example.App --all"), &forget("../x.y.z"), r#"{"Allowed":"--all"}"#, r#"{"Allowed":""}"#] {
            assert_eq!(told(bad), (vec![], None), "{bad}");
        }
    }

    /// A rouge-answers that gives these replies, one a connection (an empty one
    /// is a closed connection), and what it was asked.
    fn answers(name: &str, replies: &'static [&'static str]) -> (PathBuf, Arc<Mutex<Vec<String>>>) {
        let socket = std::env::temp_dir().join(format!("rouge-apps-{}-{name}", std::process::id()));
        let _ = std::fs::remove_file(&socket);
        let (listener, asked) = (UnixListener::bind(&socket).unwrap(), Arc::new(Mutex::new(Vec::new())));
        let noted = asked.clone();
        std::thread::spawn(move || {
            for (reply, s) in replies.iter().zip(listener.incoming()) {
                let mut s = s.unwrap();
                let call: Value = serde_json::from_slice(&read_message(&mut s, 4096, TIME).unwrap()).unwrap();
                if !reply.is_empty() {
                    noted.lock().unwrap().push(format!("{} {}", call["method"].as_str().unwrap(), call["parameters"]));
                    write_message(&mut s, reply.as_bytes(), TIME).unwrap();
                }
            }
        });
        (socket, asked)
    }

    const DONE: &str = r#"{"parameters":{}}"#;
    const FAILED: &str = r#"{"error":"com.rougeos.Answers.Failed","parameters":{}}"#;

    #[test]
    fn the_persons_answers_go_with_an_app() {
        let forget = serde_json::to_string(&Errand::Forget("org.example.A".into())).unwrap();
        let asked_to = r#"com.rougeos.Answers.Forget {"app":"org.example.A"}"#;
        let reset = vec!["/usr/bin/flatpak permission-reset org.example.A".to_string()];
        let (socket, asked) = answers("forget", &["", DONE, FAILED, DONE]);
        assert_eq!(told_at(&forget, &socket, true), (reset.clone(), Some(Some(true))), "one that was turned away asks again");
        assert_eq!(*asked.lock().unwrap(), [asked_to]);
        assert_eq!(told_at(&forget, &socket, true), (reset.clone(), None), "an error is no success, and the portals are asked");
        assert_eq!(told_at(&forget, &socket, false), (reset, None));
        assert_eq!(*asked.lock().unwrap(), [asked_to; 3], "portals that fail keep no answer");
    }

    #[test]
    fn what_the_person_allowed_is_read() {
        let app = r#"{"parameters":{"apps":[{"id":"org.example.A","words":[{"word":"notifications","state":"no","may_ask":true},{"word":"files","state":"yes","may_ask":true},{"word":"new","state":"unanswered","may_ask":true}],"asked":{"installation":"1f-2","commit":"00"}}],"revision":4}}"#;
        let never = r#"{"parameters":{"apps":[{"id":"org.example.A","words":[{"word":"files","state":"unanswered","may_ask":true}]}],"revision":4}}"#;
        let (socket, asked) = answers("allowed", Box::leak(Box::new([app, never, FAILED])));
        let read = |answers: &Path| {
            let (mut ours, mut its) = UnixStream::pair().unwrap();
            write_message(&mut ours, br#"{"Allowed":"org.example.A"}"#, TIME).unwrap();
            let done = answer(&mut its, 1000, &|_, _| panic!("it starts nothing"), &Places { answers, reserved: Path::new("/none/reserved") });
            drop(its);
            let said = read_message(&mut ours, ALLOWED_MAX, TIME).ok().map(|m| serde_json::from_slice::<Allowed>(&m).unwrap());
            assert_eq!(done.is_ok(), said.is_some());
            said
        };
        assert_eq!(read(&socket), Some(Allowed { words: vec!["files".into()], installation: Some("1f-2".into()) }));
        assert_eq!(read(&socket), Some(Allowed::default()));
        assert_eq!(read(&socket), None, "an error is not a no");
        assert_eq!(*asked.lock().unwrap(), [r#"com.rougeos.Answers.Read {"app":"org.example.A"}"#; 3]);
        assert_eq!(read(Path::new("/none/answers")), None, "nor is nobody there");
    }

    /// The portals are asked when the answers are gone, not before.
    #[test]
    fn the_answers_go_first() {
        let (socket, asked) = answers("first", &[DONE]);
        let before = RefCell::new(None);
        let run = |_: &str, _: &[&str]| {
            *before.borrow_mut() = Some(asked.lock().unwrap().len());
            Ok(String::new())
        };
        let (mut ours, mut its) = UnixStream::pair().unwrap();
        write_message(&mut ours, br#"{"Forget":"org.example.A"}"#, TIME).unwrap();
        answer(&mut its, 1000, &run, &Places { answers: &socket, reserved: Path::new("/none/reserved") }).unwrap();
        assert_eq!(before.into_inner(), Some(1));
    }

    #[test]
    fn only_the_answers_to_what_is_gone_are_forgotten() {
        let keep = |ids: &[&str]| serde_json::to_string(&Errand::Keep(ids.iter().map(|i| i.to_string()).collect())).unwrap();
        let app = |id: &str| format!(r#"com.rougeos.Answers.Forget {{"app":"{id}"}}"#);
        let have = r#"{"parameters":{"apps":[{"id":"com.rougeos.Files","words":[]},{"id":"org.example.A","words":[]},{"id":"org.example.B","words":[]},{"id":"org.example.C","words":[]}],"revision":4}}"#;
        let (socket, asked) = answers("keep", Box::leak(Box::new([have, DONE, have, have, FAILED, DONE, DONE])));
        let read = "com.rougeos.Answers.Read {}".to_string();
        assert_eq!(told_at(&keep(&["org.example.B", "org.example.C", "org.example.D"]), &socket, true), (vec![], Some(Some(true))));
        assert_eq!(*asked.lock().unwrap(), [read.clone(), app("org.example.A")], "the system's own are left alone");
        assert_eq!(told_at(&keep(&["org.example.A", "org.example.B", "org.example.C"]), &socket, true), (vec![], Some(Some(true))));
        assert_eq!(asked.lock().unwrap()[2..], *std::slice::from_ref(&read));
        assert_eq!(told_at(&keep(&[]), &socket, true), (vec![], None));
        assert_eq!(asked.lock().unwrap()[3..], [read, app("org.example.A"), app("org.example.B"), app("org.example.C")], "it goes on after one that failed");
        // An image without that service.
        assert_eq!(told(&keep(&[])), (vec![], Some(Some(true))));
    }

    /// With a list of the system's own that has a fault, nobody is forgotten.
    #[test]
    fn nothing_is_forgotten_when_the_systems_own_are_not_known() {
        let (socket, asked) = answers("reserved", &[r#"{"parameters":{"apps":[{"id":"org.example.A","words":[]}],"revision":4}}"#]);
        let list = socket.with_extension("list");
        std::fs::write(&list, "x").unwrap();
        assert_eq!(super::keep(&Places { answers: &socket, reserved: &list }, &BTreeSet::new()), Err("not-known".into()));
        assert_eq!(asked.lock().unwrap().len(), 1);
    }
}
