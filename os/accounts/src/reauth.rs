//! "Is it really you?" (D475; spec 26 section 18.6): what polkit asks its agent,
//! passed on by ours (reauth_agent.rs). The action is judged against the image's
//! list, the app is found behind the process that polkit names, the desktop's
//! question (question.rs) asks the person for their own password, and polkit is
//! told yes for that person alone. A yes counts for the one call that polkit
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
//! group and the mounts of the process), never from the caller's words. The
//! cookie is in no line of a log.

use crate::between::Sessions;
use crate::check;
use crate::question::{self, App, Ask, Reply, Sure, What, World};
use crate::turns::hung_up;
use rouge_peer::{Caller, Kind, Sandbox, Slots};
use serde::Deserialize;
use std::io;
use std::os::fd::AsRawFd;
use std::os::unix::net::UnixStream;
use std::sync::Arc;
use std::time::Duration;

pub const SOCKET: &str = "/run/rouge/accounts-reauth";
/// The image's list of the actions that ask whether it is you.
const LIST: &str = "/usr/share/rouge/auth-actions/auth-actions.list";
const MESSAGE_MAX: usize = 4096;
const TIME: Duration = Duration::from_secs(5);
/// Connections of the agents together (all are root's).
const TOTAL: usize = 16;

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

/// One call, to its end. `yes` hands polkit the yes: whether polkit took it.
pub fn serve_one(s: &mut UnixStream, sessions: &Sessions, world: Arc<dyn World>, list: &[Entry],
                 caller: impl FnOnce(u32) -> Result<Caller, rouge_peer::Refused>, yes: &dyn Fn(u32, &str) -> Result<(), String>) {
    let Ok(message) = rouge_peer::read_message(s, MESSAGE_MAX, TIME) else { return };
    let fd = s.as_raw_fd();
    let mut tell = |line: &str| rouge_peer::write_message(s, line.as_bytes(), TIME).is_ok();
    let Some(call) = Call::of(&message) else {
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
    std::thread::Builder::new().name("reauth".into()).spawn(move || loop {
        let list = list.clone();
        let e = rouge_peer::serve(&listener, &Slots::new(TOTAL, TOTAL), NO.into(), move |mut s, caller| {
            // The socket is root's; this is the second look.
            if caller.uid() == 0 {
                serve_one(&mut s, Sessions::shared(), Arc::new(question::Computer), &list, rouge_peer::process, &tell_polkit);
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

    /// Nothing is shown and the agent hears no, for a call that does not pass, and
    /// polkit is never told yes.
    #[test]
    fn a_refused_call_ends_as_no_and_tells_polkit_nothing() {
        for message in [&b"x"[..], br#"{"method":"com.rougeos.Reauthentication.Ask","parameters":{"uid":1003,"action":"a.b.c","pid":2,"cookie":"x","identities":[1003]}}"#] {
            let (mut near, mut far) = UnixStream::pair().unwrap();
            rouge_peer::write_message(&mut near, message, TIME).unwrap();
            let sessions = Sessions::switched_on();
            serve_one(&mut far, &sessions, Arc::new(question::Computer), &list_of(LIST_AS_WRITTEN),
                      |_| caller_at("/user.slice/user-1003.slice/session-3.scope", 1003), &|_, _| panic!("a yes"));
            assert_eq!(rouge_peer::read_message(&mut near, MESSAGE_MAX, TIME).unwrap(), NO.as_bytes());
        }
    }
}
