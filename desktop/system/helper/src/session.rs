//! The session family (T2200): what the desktop asks before and at the end of a session, on the
//! system bus.
//!
//! - `session.unfinishedWork`, served only while it is watched: the lines of the login service's
//!   list that say an app of this person has work under way (spec 34 section 5): of the kind
//!   `shutdown` and the mode `block` or `block-weak`. A value: `apps`, a row for each app with its
//!   `summaries`, and `hasOthers`, that there is a line of a program that is no app, whose text is
//!   not passed on. Which app it is comes from the line's process and its unit, never from the name
//!   in the line. The list is read, then the processes' units, then the list again: a line that is
//!   not in both is gone. The login service says nothing when one of several lines goes, so while
//!   watched it is read every second; unwatched, nothing is read.
//! - A write `{"write":"session.sleep",…}` puts the computer to sleep: `Suspend`, with no question
//!   for a password. `done` once the login service has taken it. Where it refuses, the lines that
//!   hold a sleep are said first, as the value of `session.sleep`, in the form above: a row for each
//!   app of this person, and `hasOthers` for whatever else does, another account's lines included.
use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use serde_json::{Value as Json, json};
use tokio::sync::mpsc::unbounded_channel;
use tokio::time::{Instant, timeout, timeout_at};
use zbus::Connection;

use crate::player::clean;
use crate::{bus, input, lines, units};

const WORK: &str = "session.unfinishedWork";
const SLEEP: &str = "session.sleep";
const LOGIN: &str = "org.freedesktop.login1";
const PATH: &str = "/org/freedesktop/login1";
const MANAGER: &str = "org.freedesktop.login1.Manager";

const EVERY: Duration = Duration::from_secs(1);
const CALL_LIMIT: Duration = Duration::from_secs(10);
/// The most apps told, and the most of one app's lines: the list is any program's to add to.
const MAX_APPS: usize = 32;
const MAX_SUMMARIES: usize = 4;
const MAX_SUMMARY: usize = 120;
/// The longest refusal passed on.
const MAX_DETAIL: usize = 400;

/// A line of the list: what, who, why, mode, user, process.
type Inhibitor = (String, String, String, String, u32, u32);

pub async fn run(group_of: fn(i32) -> Option<String>) {
    let (tx, mut heard) = unbounded_channel();
    input::spawn(move |line| tx.send(line).is_ok(), || std::process::exit(0));
    let mut conn = None;
    let mut is_watched = false;
    let mut said = String::new();
    let mut next = Instant::now();
    let t = || std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis();
    if std::path::Path::new("/tmp/t3192-early").exists() {
        connected(&mut conn).await;
        eprintln!("[t3192] helper connected-early {}", t());
    }
    loop {
        let line = if is_watched { timeout_at(next, heard.recv()).await.ok() } else { Some(heard.recv().await) };
        match line {
            Some(None) => return,
            Some(Some(line)) => {
                let Ok(line) = serde_json::from_slice::<Json>(&line) else { continue };
                if let Some(watched) = line["watch"].as_array() {
                    let is_asked = watched.iter().any(|name| name == WORK);
                    if is_asked && !is_watched {
                        next = Instant::now();
                        said.clear();
                    }
                    is_watched = is_asked;
                    eprintln!("[t3192] helper watch {is_asked} {}", t());
                } else if line["write"] == SLEEP {
                    let conn = connected(&mut conn).await;
                    let (result, detail) = sleep(conn).await;
                    if let (Some(conn), "refused") = (conn, result) {
                        // (A list that cannot be read says nothing of who holds it.)
                        let holders = read(conn, group_of, holds_sleep).await.unwrap_or_else(|_| value_of([].into_iter()));
                        lines::send(&json!({ "source": SLEEP, "state": "value", "value": holders }));
                    }
                    let mut answer = json!({ "source": SLEEP, "write": line["id"], "result": result });
                    if let Some(detail) = detail {
                        answer["detail"] = detail.into();
                    }
                    lines::send(&answer);
                }
            }
            None => {}
        }
        if is_watched && Instant::now() >= next {
            let had = conn.is_some();
            let got = connected(&mut conn).await;
            eprintln!("[t3192] helper bus {} {}", if had { "had" } else { "made" }, t());
            let told = match got {
                Some(conn) => read(conn, group_of, is_work).await,
                None => Err("noService"),
            };
            let told = match told {
                Ok(value) => json!({ "source": WORK, "state": "value", "value": value }),
                Err(state) => json!({ "source": WORK, "state": state }),
            };
            let line = told.to_string();
            eprintln!("[t3192] helper read {}", t());
            if line != said {
                lines::send(&told);
                said = line;
            }
            next = Instant::now() + EVERY;
        }
    }
}

/// The system bus, asked for again each time until it is there.
async fn connected(conn: &mut Option<Connection>) -> Option<&Connection> {
    if conn.is_none() {
        *conn = bus::connection("system bus", Connection::system()).await.ok();
    }
    conn.as_ref()
}

async fn sleep(conn: Option<&Connection>) -> (&'static str, Option<String>) {
    let Some(conn) = conn else { return ("unavailable", None) };
    // (`false`: do not ask the person for a password.)
    let call = conn.call_method(Some(LOGIN), PATH, Some(MANAGER), "Suspend", &(false,));
    match timeout(CALL_LIMIT, call).await {
        Ok(Ok(_)) => ("done", None),
        Ok(Err(zbus::Error::MethodError(name, words, _))) => match name.as_str() {
            "org.freedesktop.DBus.Error.ServiceUnknown" | "org.freedesktop.DBus.Error.NameHasNoOwner" => ("unavailable", None),
            "org.freedesktop.DBus.Error.NoReply" | "org.freedesktop.DBus.Error.Timeout" | "org.freedesktop.DBus.Error.Disconnected" => ("unknown", None),
            _ => ("refused", words.and_then(|words| clean(&words, MAX_DETAIL))),
        },
        Ok(Err(_)) | Err(_) => ("unknown", None),
    }
}

async fn list(conn: &Connection) -> Result<Vec<Inhibitor>, &'static str> {
    let call = conn.call_method(Some(LOGIN), PATH, Some(MANAGER), "ListInhibitors", &());
    match timeout(CALL_LIMIT, call).await {
        Ok(Ok(reply)) => reply.body().deserialize().map_err(|_| "unknown"),
        Ok(Err(zbus::Error::MethodError(name, ..))) if name.as_str() == "org.freedesktop.DBus.Error.ServiceUnknown" => Err("noService"),
        Ok(Err(_)) | Err(_) => Err("unknown"),
    }
}

/// The lines that `counts`, each with its app, as a value.
async fn read(conn: &Connection, group_of: fn(i32) -> Option<String>, counts: fn(&Inhibitor, u32) -> bool) -> Result<Json, &'static str> {
    let user = rustix::process::getuid().as_raw();
    let mut first = list(conn).await?;
    first.retain(|line| counts(line, user));
    let app = |line: &Inhibitor| group_of(line.5 as i32).filter(|_| line.4 == user).and_then(|group| app_of_group(&group, user));
    let apps: Vec<Option<String>> = first.iter().map(app).collect();
    let second = if first.is_empty() { Vec::new() } else { list(conn).await? };
    Ok(value_of(first.iter().zip(apps).filter(|(line, _)| second.contains(line))))
}

fn is_work((what, _, _, mode, user, _): &Inhibitor, own: u32) -> bool {
    *user == own && what.split(':').any(|kind| kind == "shutdown") && matches!(mode.as_str(), "block" | "block-weak")
}

/// A `block` of any account, and a `block-weak` of another's: the login service does not let a weak
/// line stand against the person who owns it, so it is not the cause of their refusal.
fn holds_sleep((what, _, _, mode, user, _): &Inhibitor, own: u32) -> bool {
    what.split(':').any(|kind| kind == "sleep") && (mode == "block" || mode == "block-weak" && *user != own)
}

/// The app of a process by its control group: the first unit below the person's `app.slice` that is
/// named after one. The first, so that what an app makes below its own unit does not name another.
fn app_of_group(group: &str, user: u32) -> Option<String> {
    let (_, below) = group.split_once(&format!("/user@{user}.service/app.slice/"))?;
    below.split('/').find_map(units::app_of)
}

fn value_of<'a>(lines: impl Iterator<Item = (&'a Inhibitor, Option<String>)>) -> Json {
    let mut apps = BTreeMap::<String, BTreeSet<String>>::new();
    let mut has_others = false;
    for ((_, _, why, ..), app) in lines {
        let Some(app) = app.filter(|app| apps.len() < MAX_APPS || apps.contains_key(app)) else {
            has_others = true;
            continue;
        };
        let summaries = apps.entry(app).or_default();
        if let Some(summary) = clean(why, MAX_SUMMARY).filter(|_| summaries.len() < MAX_SUMMARIES) {
            summaries.insert(summary);
        }
    }
    let apps: Vec<Json> = apps.into_iter().map(|(app, summaries)| json!({ "app": app, "summaries": summaries })).collect();
    json!({ "apps": apps, "hasOthers": has_others })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_app_is_the_units_below_the_persons_app_slice() {
        let app = |group: &str| app_of_group(group, 1000);
        let own = "/user.slice/user-1000.slice/user@1000.service";
        assert_eq!(app(&format!("{own}/app.slice/app-org.example.Files.service")).as_deref(), Some("org.example.Files"));
        assert_eq!(app(&format!("{own}/app.slice/app-org.example.Files.slice/app-org.example.Files@2.service")).as_deref(), Some("org.example.Files"));
        assert_eq!(app(&format!("{own}/app.slice/app-org.example.Files.service/app-org.example.Bank.service")).as_deref(), Some("org.example.Files"));
        assert_eq!(app(&format!("{own}/session.slice/app-org.example.Files.service")), None);
        assert_eq!(app("/user.slice/user-1000.slice/session-2.scope"), None);
        assert_eq!(app("/user.slice/user-1001.slice/user@1001.service/app.slice/app-org.example.Files.service"), None);
    }

    #[test]
    fn a_weak_line_holds_a_sleep_of_another_persons_only() {
        let line = |mode: &str, user| (String::from("sleep"), String::new(), String::new(), mode.to_string(), user, 1);
        assert!(holds_sleep(&line("block", 1000), 1000));
        assert!(holds_sleep(&line("block", 0), 1000));
        assert!(holds_sleep(&line("block-weak", 1001), 1000));
        assert!(!holds_sleep(&line("block-weak", 1000), 1000));
    }

    #[test]
    fn only_this_persons_lines_of_work_count() {
        let line = |what: &str, mode: &str, user| (what.to_string(), String::new(), String::new(), mode.to_string(), user, 1);
        assert!(is_work(&line("shutdown", "block-weak", 1000), 1000));
        assert!(is_work(&line("shutdown:sleep", "block", 1000), 1000));
        assert!(!is_work(&line("shutdown", "delay", 1000), 1000), "the desktop's own line");
        assert!(!is_work(&line("sleep", "block", 1000), 1000));
        assert!(!is_work(&line("shutdown", "block", 0), 1000));
        assert!(holds_sleep(&line("shutdown:sleep", "block", 0), 1000), "anyone's line holds a sleep");
        assert!(!holds_sleep(&line("sleep", "delay", 1000), 1000));
    }

    #[test]
    fn an_app_is_one_row_and_another_programs_text_stays() {
        let line = |why: &str| (String::new(), String::new(), why.to_string(), String::new(), 0, 0);
        let lines = [line("Copying\n214 photos"), line("Exporting"), line("Copying\n214 photos"), line("secret")];
        let apps = [Some("files".to_string()), Some("files".into()), Some("files".into()), None];
        assert_eq!(value_of(lines.iter().zip(apps)), json!({ "apps": [{ "app": "files", "summaries": ["Copying 214 photos", "Exporting"] }], "hasOthers": true }));
    }
}
