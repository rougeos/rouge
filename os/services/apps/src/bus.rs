//! What the service needs of the two buses, asked of a unit of its own
//! (units/rouge-apps-bus@.service): the service reads what sources send, and a
//! way to the session's bus is a way out of its unit. Four errands, each with
//! its own fixed command, and nothing of a source's in any of them but an
//! app's id. Both ends are this program.

use crate::rules;
use crate::wire::is_app_id;
use rouge_peer::{read_message, write_message};
use serde::{Deserialize, Serialize};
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
    /// Whether the connection is paid for by what goes over it.
    IsMetered,
    /// Whether nobody uses the computer: what the person's sessions say of
    /// themselves to the login service.
    IsIdle,
    /// The portals forget what the person allowed an app.
    Forget(String),
}

/// What came of an errand. None: not known.
type Answer = Option<bool>;

/// Has an errand done, and gives its answer.
pub fn ask(socket: &Path, errand: &Errand) -> Result<Answer, String> {
    let mut s = UnixStream::connect(socket).map_err(|e| format!("{}: {e}", socket.display()))?;
    write_message(&mut s, &serde_json::to_vec(errand).map_err(|e| e.to_string())?, TIME).map_err(|e| e.to_string())?;
    let answer = read_message(&mut s, 64, WORK_TIME).map_err(|e| format!("{errand:?}: no answer ({e:?})"))?;
    serde_json::from_slice(&answer).map_err(|e| e.to_string())
}

/// The other end: one errand, on the standard input.
pub fn work(uid: u32) -> Result<(), String> {
    answer(&mut rules::caller(uid)?, uid, &run)
}

/// Starts a program with these arguments, and gives what it printed.
type Run<'a> = &'a dyn Fn(&str, &[&str]) -> Result<String, String>;

/// Does one errand with `run`. What is not one of the
/// four, or names no app, starts nothing and gets no answer.
fn answer(s: &mut UnixStream, uid: u32, run: Run) -> Result<(), String> {
    const BUS: &str = "/usr/bin/busctl";
    const RELOAD: [&str; 7] = ["--user", "--timeout=5", "call", "org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus", "ReloadConfig"];
    const METERED: [&str; 7] =
        ["--system", "--timeout=5", "get-property", "org.freedesktop.NetworkManager", "/org/freedesktop/NetworkManager", "org.freedesktop.NetworkManager", "Metered"];
    let errand = read_message(s, 1024, TIME).map_err(|e| format!("no errand ({e:?})"))?;
    let done: Answer = match serde_json::from_slice(&errand).map_err(|_| "not an errand")? {
        Errand::Reload => run(BUS, &RELOAD).map(|_| Some(true))?,
        // Nobody there who knows is no fault.
        Errand::IsMetered => run(BUS, &METERED).ok().and_then(|said| is_metered(&said)),
        Errand::IsIdle => {
            let user = format!("/org/freedesktop/login1/user/_{uid}");
            let ask = ["--system", "--timeout=5", "get-property", "org.freedesktop.login1", &user, "org.freedesktop.login1.User", "IdleHint"];
            run(BUS, &ask).ok().and_then(|said| is_idle(&said))
        }
        Errand::Forget(id) if is_app_id(&id) => run("/usr/bin/flatpak", &["permission-reset", &id]).map(|_| Some(true))?,
        Errand::Forget(_) => return Err("not an app's id".into()),
    };
    write_message(s, &serde_json::to_vec(&done).map_err(|e| e.to_string())?, TIME).map_err(|e| e.to_string())
}

/// NetworkManager's word for it, `u 1`: 1 is yes, 3 a guess that it is; 0 is
/// not known, 2 no, 4 a guess that it is not.
fn is_metered(said: &str) -> Answer {
    match said.trim().strip_prefix("u ")? {
        "1" | "3" => Some(true),
        "2" | "4" => Some(false),
        _ => None,
    }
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

    /// What one message has it start, and what it answers.
    fn told(message: &str) -> (Vec<String>, Option<Answer>) {
        let (mut ours, mut its) = UnixStream::pair().unwrap();
        write_message(&mut ours, message.as_bytes(), TIME).unwrap();
        let started = RefCell::new(Vec::new());
        let run = |program: &str, arguments: &[&str]| {
            started.borrow_mut().push(format!("{program} {}", arguments.join(" ")));
            if arguments.contains(&"Metered") { Err("no such name".into()) } else { Ok(String::new()) }
        };
        let result = answer(&mut its, 1000, &run);
        drop(its);
        let said = read_message(&mut ours, 64, TIME).ok().map(|m| serde_json::from_slice(&m).unwrap());
        assert_eq!(result.is_ok(), said.is_some());
        (started.into_inner(), said)
    }

    #[test]
    fn four_errands_and_no_other() {
        let forget = |id: &str| serde_json::to_string(&Errand::Forget(id.into())).unwrap();
        let (started, said) = told(r#""Reload""#);
        assert!(started.len() == 1 && started[0].ends_with(" ReloadConfig") && said == Some(Some(true)), "{started:?} {said:?}");
        let (started, said) = told(r#""IsMetered""#);
        assert!(started.len() == 1 && said == Some(None), "nobody knows: {started:?} {said:?}");
        let (started, said) = told(r#""IsIdle""#);
        assert!(started.len() == 1 && started[0].ends_with(" /org/freedesktop/login1/user/_1000 org.freedesktop.login1.User IdleHint") && said == Some(None), "{started:?} {said:?}");
        assert_eq!(["b true\n", "b false\n", "", "u 1"].map(is_idle), [Some(true), Some(false), None, None]);
        assert_eq!(told(&forget("org.example.App")), (vec!["/usr/bin/flatpak permission-reset org.example.App".into()], Some(Some(true))));
        for bad in [r#""Quit""#, r#"{"Forget":"org.example.App","more":1}"#, r#"{"Call":"org.example.App"}"#, "Reload", "", "[]", &forget("--all"), &forget(""), &forget("app"), &forget("org.example.App --all"), &forget("../x.y.z")] {
            assert_eq!(told(bad), (vec![], None), "{bad}");
        }
    }

    #[test]
    fn the_network_managers_word_is_read() {
        assert_eq!(["u 0\n", "u 1\n", "u 2\n", "u 3\n", "u 4\n", "", "u 9", "s \"1\""].map(is_metered), [None, Some(true), Some(false), Some(true), Some(false), None, None, None]);
    }
}
