//! "Is it really you?" (D475; spec 26 section 18.6): what polkit asks its agent,
//! passed on by ours (reauth_agent.rs). The action is judged against the image's
//! list, the app is found behind the process that polkit names, the desktop's
//! question (question.rs) asks the person for their own password, and polkit is
//! told yes for that person alone. An app is asked about only while the person's
//! answer for it (rouge-answers, read at each call) is yes. A yes counts for the one call that polkit
//! stands in; every other end is no.
//!
//! On /run/rouge/accounts-reauth, root's alone, one call a connection, each
//! message as varlink frames it:
//!
//!   {"method":"com.rougeos.Reauthentication.Ask","parameters":{"uid":1003,
//!    "action":"...","pid":1234,"cookie":"...","identities":[1003]}}
//!
//! `{"parameters":{}}` once polkit has taken the yes, else
//! `{"error":"com.rougeos.Reauthentication.No","parameters":{}}`. A connection
//! closed meanwhile takes the question back.
//!
//! What the desktop is shown about the app comes from the system (the control
//! group and the mounts of the process), not from the caller's words. Outside a
//! sandbox that proves nothing (D183): a program of the person there can stand
//! as an app, and a yes given to it grants it nothing by itself. The cookie is in
//! no line of a log.

use crate::between::Sessions;
use crate::check;
use crate::question::{self, App, Ask, Reply, Sure, What, World};
use crate::turns::hung_up;
use rouge_peer::{Caller, Kind, Sandbox, Slots};
use serde::Deserialize;
use std::collections::HashMap;
use std::io;
use std::os::fd::AsRawFd;
use std::os::unix::net::UnixStream;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub const SOCKET: &str = "/run/rouge/accounts-reauth";
/// The image's list of the actions that ask whether it is you.
const LIST: &str = "/usr/share/rouge/auth-actions/auth-actions.list";
/// Where the person's answers about apps are asked (os/services/answers).
const ANSWERS: &str = "/run/rouge-answers/answers";
const MESSAGE_MAX: usize = 4096;
const TIME: Duration = Duration::from_secs(5);
/// Connections of the agents together (all are root's).
const TOTAL: usize = 16;
/// Of those, the ones of one person at a time.
const PER_PERSON: usize = 4;
/// How long a full answer service is waited for.
const FULL: Duration = Duration::from_secs(2);

const YES: &str = r#"{"parameters":{}}"#;
const NO: &str = r#"{"error":"com.rougeos.Reauthentication.No","parameters":{}}"#;

/// One line of the image's list.
#[derive(Debug, PartialEq)]
pub struct Entry {
    action: String,
    /// The app ids that may use it; None: any.
    apps: Option<Vec<String>>,
    what: What,
}

/// The image's list (`NAME APPS WORD`, os/files/auth-actions). A line that is not
/// as written is no entry: that action is not answered.
pub fn list_of(text: &str) -> Vec<Entry> {
    let entry = |line: &str| {
        let mut fields = line.split_whitespace();
        let (action, apps, word) = (fields.next()?, fields.next()?, fields.next()?);
        let what = match word {
            "reauthenticate" => What::Reauthenticate,
            "unlock" => What::Unlock,
            "command_line" => What::CommandLine,
            "ssh_agent" => What::SshAgent,
            _ => return None,
        };
        let apps = match apps {
            "any" => None,
            "-" => Some(vec![]),
            ids => Some(ids.split(',').map(String::from).collect()),
        };
        fields.next().is_none().then(|| Entry { action: action.into(), apps, what })
    };
    text.lines().filter(|l| !l.starts_with('#')).filter_map(entry).collect()
}

/// What the agent passes on of polkit's call.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Call {
    /// The person whose agent it is.
    pub uid: u32,
    pub action: String,
    /// `polkit.caller-pid`: who called polkit, not the subject that it named.
    pub pid: u32,
    pub cookie: String,
    /// The users that polkit would take the yes of.
    pub identities: Vec<u32>,
}

impl Call {
    fn of(message: &[u8]) -> Option<Call> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Message {
            method: String,
            parameters: Call,
        }
        let Message { method, parameters } = serde_json::from_slice(message).ok()?;
        (method == "com.rougeos.Reauthentication.Ask" && !parameters.cookie.is_empty()).then_some(parameters)
    }
}

/// Whether the person is asked, and what about. Else why not, for the journal.
pub fn judge(list: &[Entry], call: &Call, caller: impl FnOnce(u32) -> Result<Caller, rouge_peer::Refused>) -> Result<(What, App), &'static str> {
    // A yes is the person's own, and theirs alone: our actions are `auth_self`,
    // so polkit offers that one user and no other.
    if call.identities != [call.uid] {
        return Err("polkit would take the yes of another");
    }
    let entry = list.iter().find(|e| e.action == call.action).ok_or("an action that is not on the list")?;
    let caller = caller(call.pid).map_err(|e| {
        rouge_peer::log!("whether it is them, for uid {}: {e}", call.uid);
        "who called cannot be told"
    })?;
    if caller.uid() != call.uid {
        return Err("a program of another user called");
    }
    let app = match caller.kind() {
        Kind::User { sandbox: Sandbox::Flatpak { app_id } } => {
            if entry.apps.as_ref().is_some_and(|apps| !apps.contains(app_id)) {
                return Err("an action of another app");
            }
            App { id: app_id.clone(), sure: Sure::AppSays }
        }
        // The general action alone: any program can claim a name (D183).
        Kind::User { sandbox: Sandbox::None } => {
            if entry.apps.is_some() {
                return Err("an app's action, from outside its sandbox");
            }
            App { id: String::new(), sure: Sure::NotKnown }
        }
        _ => return Err("not a person's program"),
    };
    Ok((entry.what, app))
}

/// Whether the person `uid` says yes, now, to the app asking whether it is them. A
/// no, no answer kept, and one that cannot be read are all no.
fn said_yes(socket: &str, uid: u32, app: &str) -> bool {
    let call = serde_json::json!({"method": "com.rougeos.Answers.Said", "parameters": {"user": uid, "app": app, "word": "reauthentication"}});
    let ask = || {
        let mut s = UnixStream::connect(socket).ok()?;
        // A full service refuses and closes without reading: its refusal is there all the same.
        let _ = rouge_peer::write_message(&mut s, call.to_string().as_bytes(), TIME);
        let reply = rouge_peer::read_message(&mut s, MESSAGE_MAX, TIME).ok()?;
        serde_json::from_slice::<serde_json::Value>(&reply).ok()
    };
    let end = Instant::now() + FULL;
    loop {
        let said = ask();
        // Root is refused only when its few places there are taken: not their no.
        let is_full = said.as_ref().is_some_and(|v| v["error"] == "com.rougeos.Answers.NotAllowed");
        if is_full && Instant::now() < end {
            std::thread::sleep(Duration::from_millis(20));
            continue;
        }
        return said == Some(serde_json::json!({"parameters": {"state": "yes"}}));
    }
}

/// The calls of each person that are being served.
#[derive(Default)]
pub struct Persons(Mutex<HashMap<u32, usize>>);

impl Persons {
    /// A place for `uid`, until it is dropped; None: all of theirs are taken.
    fn enter(&self, uid: u32) -> Option<Place<'_>> {
        let mut held = self.0.lock().unwrap_or_else(|e| e.into_inner());
        let its = held.entry(uid).or_default();
        (*its < PER_PERSON).then(|| {
            *its += 1;
            Place(self, uid)
        })
    }
}

struct Place<'a>(&'a Persons, u32);

impl Drop for Place<'_> {
    fn drop(&mut self) {
        let mut held = self.0 .0.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(its) = held.get_mut(&self.1) {
            *its -= 1;
        }
    }
}

/// One call, to its end. `persons`: the calls that are being served. `allows`: whether the person's answer for this app is yes.
/// `yes` hands polkit the yes: whether polkit took it.
#[allow(clippy::too_many_arguments)]
pub fn serve_one(s: &mut UnixStream, sessions: &Sessions, world: Arc<dyn World>, list: &[Entry], persons: &Persons,
                 caller: impl FnOnce(u32) -> Result<Caller, rouge_peer::Refused>, allows: &dyn Fn(u32, &str) -> bool,
                 yes: &dyn Fn(u32, &str) -> Result<(), String>) {
    let Ok(message) = rouge_peer::read_message(s, MESSAGE_MAX, TIME) else { return };
    let fd = s.as_raw_fd();
    let mut tell = |line: &str| rouge_peer::write_message(s, line.as_bytes(), TIME).is_ok();
    let Some(call) = Call::of(&message) else {
        tell(NO);
        return;
    };
    let Some(_place) = persons.enter(call.uid) else {
        tell(NO);
        return;
    };
    let (what, app) = match judge(list, &call, caller) {
        Ok(asked) => asked,
        Err(why) => {
            rouge_peer::log!("whether it is them, for uid {}: no, {why}", call.uid);
            tell(NO);
            return;
        }
    };
    // A program outside a sandbox is no app, and has no answer.
    // The answer is read for the person in front alone, with nothing in the way: a
    // call that would end as no anyway takes no place of the answer service's.
    if !app.id.is_empty() && !(question::could_ask(sessions, &*world, call.uid, &app.id) && allows(call.uid, &app.id)) {
        rouge_peer::log!("whether it is them, for uid {}: no, their answer for {} is not yes, or it cannot be asked now", call.uid, app.id);
        tell(NO);
        return;
    }
    let ask = Ask { what, uid: call.uid, people: None, thing: None, app: Some(app) };
    let is_gone = || hung_up(fd);
    question::ask(sessions, world, &ask, &is_gone, &mut |reply| {
        let is_yes = matches!(reply, Reply::Yes(_)) && !is_gone() && match yes(call.uid, &call.cookie) {
            Ok(()) => true,
            Err(e) => {
                rouge_peer::log!("whether it is them, for uid {}: polkit did not take the yes: {e}", call.uid);
                false
            }
        };
        let was_told = tell(if is_yes { YES } else { NO });
        // For the question: a yes that polkit did not take is none.
        was_told && (is_yes || !matches!(reply, Reply::Yes(_)))
    });
}

/// Tells polkit that this person has proven to be there, for the question that
/// its cookie names. polkit takes it from root alone.
fn tell_polkit(uid: u32, cookie: &str) -> Result<(), String> {
    use zbus::zvariant::Value;
    let text = |e: &dyn std::fmt::Display| e.to_string();
    let run = tokio::runtime::Builder::new_current_thread().enable_all().build().map_err(|e| text(&e))?;
    run.block_on(async {
        let send = async {
            let bus = zbus::Connection::system().await?;
            let identity = ("unix-user", std::collections::HashMap::from([("uid", Value::U32(uid))]));
            bus.call_method(Some("org.freedesktop.PolicyKit1"), "/org/freedesktop/PolicyKit1/Authority",
                            Some("org.freedesktop.PolicyKit1.Authority"), "AuthenticationAgentResponse2", &(uid, cookie, identity)).await?;
            Ok::<_, zbus::Error>(())
        };
        tokio::time::timeout(TIME, send).await.map_err(|e| text(&e))?.map_err(|e| text(&e))
    })
}

/// Makes the socket and answers on it, on threads of its own. Only where the
/// image switches it on (`ROUGE_REAUTH=on` in the service's unit): until then no
/// app gets an answer.
pub fn start() -> io::Result<()> {
    if !std::env::var("ROUGE_REAUTH").is_ok_and(|v| v == "on") {
        return Ok(());
    }
    let list = Arc::new(list_of(&std::fs::read_to_string(LIST)?));
    if list.is_empty() {
        return Err(io::Error::other("the list of actions is empty"));
    }
    let listener = check::listen(SOCKET, check::Open::User(0))?;
    let persons = Arc::new(Persons::default());
    std::thread::Builder::new().name("reauth".into()).spawn(move || loop {
        let (list, persons) = (list.clone(), persons.clone());
        let e = rouge_peer::serve(&listener, &Slots::new(TOTAL, TOTAL), NO.into(), move |mut s, caller| {
            // The socket is root's; this is the second look.
            if caller.uid() == 0 {
                let allows = |uid, app: &str| said_yes(ANSWERS, uid, app);
                serve_one(&mut s, Sessions::shared(), Arc::new(question::Computer), &list, &persons, rouge_peer::process, &allows, &tell_polkit);
            }
        });
        rouge_peer::log!("whether it is them: {e}; again in 10 s");
        std::thread::sleep(Duration::from_secs(10));
    })?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIST_AS_WRITTEN: &str = "# NAME APPS WORD\ncom.rougeos.reauthenticate any reauthenticate\n\
        com.1password.1Password.unlock com.onepassword.OnePassword unlock\norg.example.App.none - ssh_agent\n";
    const PROXY: &str = "/user.slice/user-1003.slice/user@1003.service/app.slice/app-flatpak-com.onepassword.OnePassword-7.scope";

    /// A caller as rouge-peer tells it, from a control group alone.
    fn caller_at(path: &str, uid: u32) -> Result<Caller, rouge_peer::Refused> {
        rouge_peer::caller_for_tests(path, uid)
    }

    fn call(action: &str) -> Call {
        Call { uid: 1003, action: action.into(), pid: 4242, cookie: "c".into(), identities: vec![1003] }
    }

    fn judged(call: &Call, path: &str, uid: u32) -> Result<(What, App), &'static str> {
        judge(&list_of(LIST_AS_WRITTEN), call, |pid| {
            assert_eq!(pid, call.pid);
            caller_at(path, uid)
        })
    }

    #[test]
    fn an_app_and_a_program_are_told_apart_and_only_the_list_is_answered() {
        let app = |id: &str, sure| App { id: id.into(), sure };
        let generic = call("com.rougeos.reauthenticate");
        let unlock = call("com.1password.1Password.unlock");
        assert_eq!(judged(&unlock, PROXY, 1003), Ok((What::Unlock, app("com.onepassword.OnePassword", Sure::AppSays))));
        assert_eq!(judged(&generic, PROXY, 1003), Ok((What::Reauthenticate, app("com.onepassword.OnePassword", Sure::AppSays))));
        let shell = "/user.slice/user-1003.slice/session-3.scope";
        assert_eq!(judged(&generic, shell, 1003), Ok((What::Reauthenticate, app("", Sure::NotKnown))));
        // Every no.
        assert_eq!(judged(&call("org.freedesktop.timedate1.set-time"), PROXY, 1003), Err("an action that is not on the list"));
        assert_eq!(judged(&unlock, shell, 1003), Err("an app's action, from outside its sandbox"));
        let other = "/user.slice/user-1003.slice/user@1003.service/app.slice/app-flatpak-org.example.Other-7.scope";
        assert_eq!(judged(&unlock, other, 1003), Err("an action of another app"));
        assert_eq!(judged(&call("org.example.App.none"), PROXY, 1003), Err("an action of another app"));
        assert_eq!(judged(&generic, "/user.slice/user-1004.slice/session-4.scope", 1004), Err("a program of another user called"));
        assert_eq!(judged(&generic, "/system.slice/x.service", 1003), Err("not a person's program"));
        assert_eq!(judged(&generic, "/machine.slice/x.scope", 1003), Err("who called cannot be told"));
        for identities in [vec![], vec![0], vec![1003, 1000], vec![u32::MAX]] {
            let it = Call { identities, ..call("com.rougeos.reauthenticate") };
            assert_eq!(judged(&it, shell, 1003), Err("polkit would take the yes of another"));
        }
    }

    #[test]
    fn a_line_of_the_list_that_is_not_as_written_answers_nothing() {
        for bad in ["a.b.c any", "a.b.c any sing", "a.b.c any unlock more", ""] {
            assert_eq!(list_of(bad), [], "{bad}");
        }
        assert_eq!(list_of(LIST_AS_WRITTEN).len(), 3);
    }

    #[test]
    fn a_call_of_the_agent_is_as_written_or_nothing() {
        let good = r#"{"method":"com.rougeos.Reauthentication.Ask","parameters":{"uid":1003,"action":"a.b.c","pid":2,"cookie":"x","identities":[1003]}}"#;
        assert!(Call::of(good.as_bytes()).is_some());
        for bad in [good.replace(".Ask", ".Yes"), good.replace("\"x\"", "\"\""), good.replace("\"pid\":2", "\"pid\":-1"),
                    good.replace("\"pid\":2", "\"pid\":2,\"app\":\"x\"")] {
            assert!(Call::of(bad.as_bytes()).is_none(), "{bad}");
        }
    }

    /// A computer of which only the first look is taken: who is in front, which is
    /// where a question begins.
    struct Looked(u32, std::sync::atomic::AtomicUsize);

    impl World for Looked {
        fn front(&self) -> Option<(String, u32)> {
            self.1.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            Some(("3".into(), self.0))
        }
        fn moment(&self) -> rouge_peer::screen::Moment {
            rouge_peer::screen::Moment::now()
        }
        fn is_locked(&self, _: &str) -> Option<bool> {
            unimplemented!()
        }
        fn folders(&self) -> (std::path::PathBuf, std::path::PathBuf) {
            unimplemented!()
        }
        fn accounts(&self) -> crate::record::Res<Vec<crate::record::Record>> {
            unimplemented!()
        }
        fn is_administrator(&self, _: &question::Who) -> bool {
            unimplemented!()
        }
        fn check(&self, _: &question::Who, _: &UnixStream, _: &[u8]) -> crate::check::Answer {
            unimplemented!()
        }
        fn check_own(&self, _: &question::Who, _: &UnixStream, _: &[u8]) -> crate::check::Answer {
            unimplemented!()
        }
        fn tries(&self, _: bool) -> &crate::tries::Tries {
            unimplemented!()
        }
    }

    /// The person's answer is read at each call of an app, before anything of a
    /// question; a program outside a sandbox has none to read.
    #[test]
    fn an_app_that_the_person_says_no_to_now_is_not_asked_about() {
        let shell = "/user.slice/user-1003.slice/session-3.scope";
        for (path, front, answer, read, looks) in [(PROXY, 1003, false, 1, 1), (PROXY, 1003, true, 1, 2), (shell, 1003, false, 0, 1),
                                                  (PROXY, 1004, true, 0, 1)] {
            let (mut near, mut far) = UnixStream::pair().unwrap();
            let message = r#"{"method":"com.rougeos.Reauthentication.Ask","parameters":{"uid":1003,"action":"com.rougeos.reauthenticate","pid":2,"cookie":"x","identities":[1003]}}"#;
            rouge_peer::write_message(&mut near, message.as_bytes(), TIME).unwrap();
            let world = Arc::new(Looked(front, Default::default()));
            let reads = std::cell::RefCell::new(vec![]);
            serve_one(&mut far, &Sessions::switched_on(), world.clone(), &list_of(LIST_AS_WRITTEN), &Persons::default(), |_| caller_at(path, 1003),
                      &|uid, app| {
                          reads.borrow_mut().push((uid, app.to_string()));
                          answer
                      },
                      &|_, _| panic!("a yes"));
            assert_eq!(reads.borrow().len(), read, "{path}");
            assert!(reads.borrow().iter().all(|(uid, app)| *uid == 1003 && app == "com.onepassword.OnePassword"));
            assert_eq!(world.1.load(std::sync::atomic::Ordering::SeqCst), looks, "{path} {answer} {front}");
            assert_eq!(rouge_peer::read_message(&mut near, MESSAGE_MAX, TIME).unwrap(), NO.as_bytes());
        }
    }

    /// The service's places for root are few: full ones are waited for, not a no.
    #[test]
    fn an_answer_service_that_is_full_for_a_moment_is_asked_again() {
        let dir = crate::store::temp_dir("reauth-full");
        let socket = dir.join("answers");
        let listener = std::os::unix::net::UnixListener::bind(&socket).unwrap();
        let full = r#"{"error":"com.rougeos.Answers.NotAllowed","parameters":{}}"#;
        let server = std::thread::spawn(move || {
            for reply in [full, full, r#"{"parameters":{"state":"yes"}}"#] {
                let (mut s, _) = listener.accept().unwrap();
                // Refused ones are not read.
                if reply != full {
                    rouge_peer::read_message(&mut s, MESSAGE_MAX, TIME).unwrap();
                }
                rouge_peer::write_message(&mut s, reply.as_bytes(), TIME).unwrap();
            }
        });
        assert!(said_yes(socket.to_str().unwrap(), 1003, "org.example.A"));
        server.join().unwrap();
        let _ = std::fs::remove_dir_all(dir);
    }

    /// A person has four calls at a time: the fifth is no before anything is looked
    /// at, and another person's is served.
    #[test]
    fn a_person_has_a_limit_of_calls_at_a_time() {
        let persons = Persons::default();
        let held: Vec<_> = (0..PER_PERSON).map(|_| persons.enter(1003).unwrap()).collect();
        let (mut near, mut far) = UnixStream::pair().unwrap();
        let message = r#"{"method":"com.rougeos.Reauthentication.Ask","parameters":{"uid":1003,"action":"com.rougeos.reauthenticate","pid":2,"cookie":"x","identities":[1003]}}"#;
        rouge_peer::write_message(&mut near, message.as_bytes(), TIME).unwrap();
        serve_one(&mut far, &Sessions::switched_on(), Arc::new(question::Computer), &list_of(LIST_AS_WRITTEN), &persons,
                  |_| panic!("looked at"), &|_, _| panic!("an answer"), &|_, _| panic!("a yes"));
        assert_eq!(rouge_peer::read_message(&mut near, MESSAGE_MAX, TIME).unwrap(), NO.as_bytes());
        assert!(persons.enter(1004).is_some());
        drop(held);
        assert!(persons.enter(1003).is_some());
    }

    /// Only the service's yes is a yes: everything else, and nothing, is no.
    #[test]
    fn an_answer_that_cannot_be_read_is_no() {
        let dir = crate::store::temp_dir("reauth-answers");
        let socket = dir.join("answers");
        let path = socket.to_str().unwrap();
        assert!(!said_yes(path, 1003, "org.example.A"), "no service");
        let listener = std::os::unix::net::UnixListener::bind(&socket).unwrap();
        for (reply, is_yes) in [(r#"{"parameters":{"state":"yes"}}"#, true), (r#"{"parameters":{"state":"no"}}"#, false),
                                (r#"{"parameters":{"state":"unanswered"}}"#, false),
                                (r#"{"error":"com.rougeos.Answers.Failed","parameters":{}}"#, false),
                                (r#"{"parameters":{"state":"yes"},"error":"x"}"#, false), ("yes", false), ("", false)] {
            std::thread::scope(|threads| {
                threads.spawn(|| {
                    let (mut s, _) = listener.accept().unwrap();
                    let call = rouge_peer::read_message(&mut s, MESSAGE_MAX, TIME).unwrap();
                    assert_eq!(serde_json::from_slice::<serde_json::Value>(&call).unwrap(),
                               serde_json::json!({"method": "com.rougeos.Answers.Said",
                                                  "parameters": {"user": 1003, "app": "org.example.A", "word": "reauthentication"}}));
                    if !reply.is_empty() {
                        rouge_peer::write_message(&mut s, reply.as_bytes(), TIME).unwrap();
                    }
                });
                assert_eq!(said_yes(path, 1003, "org.example.A"), is_yes, "{reply}");
            });
        }
        let _ = std::fs::remove_dir_all(dir);
    }

    /// Nothing is shown and the agent hears no, for a call that does not pass, and
    /// polkit is never told yes.
    #[test]
    fn a_refused_call_ends_as_no_and_tells_polkit_nothing() {
        for message in [&b"x"[..], br#"{"method":"com.rougeos.Reauthentication.Ask","parameters":{"uid":1003,"action":"a.b.c","pid":2,"cookie":"x","identities":[1003]}}"#] {
            let (mut near, mut far) = UnixStream::pair().unwrap();
            rouge_peer::write_message(&mut near, message, TIME).unwrap();
            let sessions = Sessions::switched_on();
            serve_one(&mut far, &sessions, Arc::new(question::Computer), &list_of(LIST_AS_WRITTEN), &Persons::default(),
                      |_| caller_at("/user.slice/user-1003.slice/session-3.scope", 1003), &|_, _| panic!("an answer"), &|_, _| panic!("a yes"));
            assert_eq!(rouge_peer::read_message(&mut near, MESSAGE_MAX, TIME).unwrap(), NO.as_bytes());
        }
    }
}
