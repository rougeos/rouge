//! The desktop's folder dialog, asked of the portal as any app asks
//! (`org.freedesktop.portal.FileChooser`, `OpenFile` with `directory`; T2943), and whether there is
//! one. What an answer means is `kit_core::folder_choice`; the asking window's handle is
//! `chooser_parent.rs`.
//!
//! Each request has a connection and a thread of its own: the serving thread of the app's name is
//! never held, and a person chooses for as long as they like. So has whoever follows whether there is
//! a dialog, for as long as it follows.
//!
//! - The answer can come before the call's own reply, so it is listened for first, on the path that
//!   the portal makes of this connection's name and the call's `handle_token`. A portal that makes
//!   another path says so in its reply, and that one is listened on too.
//! - The bus library passes on a signal that a rule names a well-known sender for only when it is the
//!   owner's, so no other program can answer.
//! - The portal ending, or another taking its name, ends the request: no answer will come.
//! - A request given up (by the app, or as its window goes) is closed at the portal.

use std::collections::HashMap;
use std::os::fd::BorrowedFd;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError, Weak};
use std::time::Duration;

use kit_core::folder_choice::{self, Asked, Chosen, Request};
use rune_dbus::{Connection, MatchRule, ObjectPath, PollSource, SubscriptionId, Value, VarDict, Wakeup, poll_until};

use super::{BUS, BUS_PATH};
use crate::chooser_parent::Parent;
use crate::host::Slot;

const PORTAL: &str = "org.freedesktop.portal.Desktop";
const PORTAL_PATH: &str = "/org/freedesktop/portal/desktop";
const CHOOSER: &str = "org.freedesktop.portal.FileChooser";
const REQUEST: &str = "org.freedesktop.portal.Request";
/// For the bus, and for the portal to be started and to take the call. The person has no limit.
const REPLY_WITHIN: Duration = Duration::from_secs(10);
/// For the first answer to whether there is a dialog, which nobody waits on with a hand on a button.
const ASK_WITHIN: Duration = Duration::from_secs(25);
const CLOSE_WITHIN: Duration = Duration::from_secs(2);

/// The requests that are open over a window.
static OVER: Mutex<Vec<(Slot, Weak<Request>)>> = Mutex::new(Vec::new());

/// The window `slot` is going: what was asked over it is given up.
pub(crate) fn window_gone(slot: Slot) {
    let gone: Vec<_> = {
        let mut over = OVER.lock().unwrap_or_else(PoisonError::into_inner);
        let gone = over.iter().filter(|(s, _)| *s == slot).filter_map(|(_, r)| r.upgrade()).collect();
        over.retain(|(s, r)| *s != slot && r.strong_count() > 0);
        gone
    };
    gone.iter().for_each(|request| request.give_up());
}

/// Asks on a thread of its own, over `parent` (the window `slot`), and gives `answer` what came of it.
pub(crate) fn start(asked: Asked, request: Arc<Request>, over: Option<Slot>, parent: Option<Parent>, answer: Box<dyn FnOnce(Chosen) + Send>) {
    if let Some(slot) = over {
        OVER.lock().unwrap_or_else(PoisonError::into_inner).push((slot, Arc::downgrade(&request)));
    }
    // Kept where the thread can take it, so that there is an answer also without a thread.
    let answer = Arc::new(Mutex::new(Some(answer)));
    let theirs = Arc::clone(&answer);
    let spawned = std::thread::Builder::new().name("kit-chooser".into()).spawn(move || {
        let chosen = ask(&asked, &request, parent);
        request.end();
        if let Some(answer) = theirs.lock().unwrap_or_else(PoisonError::into_inner).take() {
            answer(chosen);
        }
    });
    if spawned.is_err()
        && let Some(answer) = answer.lock().unwrap_or_else(PoisonError::into_inner).take()
    {
        answer(Chosen::Unavailable);
    }
}

fn ask(asked: &Asked, request: &Request, parent: Option<Parent>) -> Chosen {
    if super::is_sandboxed() {
        return Chosen::Sandboxed;
    }
    let Ok(wake) = Wakeup::new() else { return Chosen::Unavailable };
    let wake = Arc::new(wake);
    let theirs = Arc::clone(&wake);
    request.on_give_up(move || theirs.wake());
    if request.is_given_up() {
        return Chosen::Canceled;
    }
    let chosen = through_the_portal(asked, request, parent, wake.as_fd());
    // What came as the app gave up is not handed to it.
    if request.is_given_up() { Chosen::Canceled } else { chosen }
}

/// The path that the portal gives the request of the connection `unique` with `token`.
fn request_path(unique: &str, token: &str) -> String {
    format!("{PORTAL_PATH}/request/{}/{token}", unique.trim_start_matches(':').replace('.', "_"))
}

fn response_rule(path: &str) -> MatchRule {
    MatchRule::signal().sender(PORTAL).path(path).interface(REQUEST).member("Response")
}

fn owner_rule() -> MatchRule {
    MatchRule::signal().sender(BUS).path(BUS_PATH).interface(BUS).member("NameOwnerChanged").arg(0, PORTAL)
}

/// A line for whoever looks into why there was none: an error's name, never a path or a title.
fn none_because(why: &dyn std::fmt::Display) -> Chosen {
    eprintln!("kit: no folder dialog could be had: {why}");
    Chosen::Unavailable
}

fn named(e: &rune_dbus::Error) -> String {
    e.error_name().map_or_else(|| "the bus did not answer".to_owned(), str::to_owned)
}

fn through_the_portal(asked: &Asked, request: &Request, mut parent: Option<Parent>, woken: BorrowedFd<'_>) -> Chosen {
    static NUMBERS: AtomicU64 = AtomicU64::new(1);
    let conn = match Connection::session_timeout(REPLY_WITHIN) {
        Ok(conn) => conn,
        Err(e) => return none_because(&named(&e)),
    };
    register(&conn);
    let Some(unique) = conn.unique_name() else { return none_because(&"the connection has no name") };
    let token = format!("kit_{}_{}", std::process::id(), NUMBERS.fetch_add(1, Ordering::Relaxed));
    let mut path = request_path(unique, &token);
    let subscribed = (conn.subscribe(response_rule(&path), REPLY_WITHIN), conn.subscribe(owner_rule(), REPLY_WITHIN));
    let (Ok(mut responses), Ok(owners)) = subscribed else { return none_because(&"the bus takes no rule") };

    let handle = parent.as_mut().and_then(Parent::handle);
    let window = handle.map_or_else(String::new, |handle| format!("wayland:{handle}"));
    let mut options = HashMap::from([
        ("handle_token", Value::from(token.as_str())),
        ("modal", Value::from(true)),
        ("directory", Value::from(true)),
        ("multiple", Value::from(false)),
    ]);
    if let Some(folder) = asked.folder.as_deref().and_then(folder_choice::sendable_folder) {
        options.insert("current_folder", Value::Bytes(folder));
    }
    let title = folder_choice::sendable_title(&asked.title);
    let body = (window.as_str(), title.as_str(), options);
    let reply = conn.call_message_with_options(Some(PORTAL), PORTAL_PATH, Some(CHOOSER), "OpenFile", &body, REPLY_WITHIN, Some(woken), false);
    let reply = match reply {
        Ok(reply) => reply,
        Err(e) => {
            // The portal may have the call all the same, and would show a dialog for nobody.
            if matches!(e, rune_dbus::Error::Cancelled | rune_dbus::Error::TimedOut) {
                close(&conn, &path);
            }
            return none_because(&named(&e));
        }
    };
    let Ok(given) = reply.decode_body::<ObjectPath>() else { return none_because(&"the portal's reply is no path") };
    let owner = reply.header.sender.clone().unwrap_or_default();
    if given.as_str() != path {
        path = given.into_inner();
        let Ok(other) = conn.subscribe(response_rule(&path), REPLY_WITHIN) else { return none_because(&"the bus takes no rule") };
        responses = other;
    }

    loop {
        if request.is_given_up() {
            close(&conn, &path);
            return Chosen::Canceled;
        }
        // Without waiting: what has come is read, and the answer looked for before the end of
        // whoever sent it.
        let pumped = conn.pump_incoming();
        if let Some(chosen) = response(&conn, responses) {
            return chosen;
        }
        if is_gone(&conn, owners, &owner) {
            return none_because(&"the portal ended");
        }
        if pumped.is_err() {
            return none_because(&"the bus ended");
        }
        let mut sources = [PollSource::read(conn.as_fd()), PollSource::read(woken)];
        if poll_until(&mut sources, None).is_err() {
            close(&conn, &path);
            return none_because(&"the bus cannot be waited on");
        }
    }
}

/// A host app's id, for the dialog to name it where the portal cannot tell from the app's unit. A
/// portal without the call, or one that knows already, says no, which is nothing.
fn register(conn: &Connection) {
    let Some(id) = crate::first_content::app_id() else { return };
    let options: HashMap<&str, Value> = HashMap::new();
    let _ = conn.call::<_, ()>(Some(PORTAL), PORTAL_PATH, Some("org.freedesktop.host.portal.Registry"), "Register", &(id, options), CLOSE_WITHIN);
}

fn response(conn: &Connection, responses: SubscriptionId) -> Option<Chosen> {
    let signal = conn.try_next_signal(responses)?;
    let Ok((code, results)) = signal.decode_body::<(u32, VarDict)>() else { return Some(none_because(&"the portal's answer cannot be read")) };
    let uris = results.get("uris").and_then(|v| Vec::<String>::try_from(v.clone()).ok()).unwrap_or_default();
    let documents = std::env::var_os("XDG_RUNTIME_DIR").map(|folder| std::path::Path::new(&folder).join("doc").into_os_string());
    Some(folder_choice::judge(code, &uris, documents.as_deref()))
}

/// Whether the portal that took the call, `owner`, has lost the name.
fn is_gone(conn: &Connection, owners: SubscriptionId, owner: &str) -> bool {
    let mut is_gone = false;
    while let Some(change) = conn.try_next_signal(owners) {
        if let Ok((_, old, new)) = change.decode_body::<(String, String, String)>() {
            is_gone |= old == owner && new != owner;
        }
    }
    is_gone
}

fn close(conn: &Connection, path: &str) {
    let _ = conn.call::<_, ()>(Some(PORTAL), path, Some(REQUEST), "Close", &(), CLOSE_WITHIN);
}

/// Tells `on_value` whether there is a folder dialog: once, and again whenever the answer is another
/// with a new owner of the portal's name. What is returned ends it.
///
/// The question is the file chooser's `version`, which the portal has only where a service for file
/// dialogs is set up. It starts a portal that does not run; it opens nothing and starts no app.
pub(crate) fn follow(on_value: Box<dyn Fn(bool) + Send>) -> Box<dyn FnOnce() + Send> {
    let Ok(wake) = Wakeup::new() else {
        on_value(false);
        return Box::new(|| {});
    };
    let wake = Arc::new(wake);
    let is_stopped = Arc::new(AtomicBool::new(false));
    let (theirs, stopped, asking) = (Arc::clone(&wake), Arc::clone(&is_stopped), Arc::clone(&is_stopped));
    let on_value = Arc::new(Mutex::new(on_value));
    let told = Arc::clone(&on_value);
    let spawned = std::thread::Builder::new().name("kit-chooser".into()).spawn(move || {
        let mut last = None;
        let mut tell = |is_available: bool| {
            if !stopped.load(Ordering::SeqCst) && last != Some(is_available) {
                last = Some(is_available);
                (told.lock().unwrap_or_else(PoisonError::into_inner))(is_available);
            }
        };
        watch(&theirs, &asking, &mut tell);
    });
    if spawned.is_err() {
        (on_value.lock().unwrap_or_else(PoisonError::into_inner))(false);
    }
    Box::new(move || {
        is_stopped.store(true, Ordering::SeqCst);
        wake.wake();
    })
}

fn watch(wake: &Wakeup, is_stopped: &AtomicBool, tell: &mut impl FnMut(bool)) {
    if super::is_sandboxed() {
        return tell(false);
    }
    let Ok(conn) = Connection::session_timeout(ASK_WITHIN) else { return tell(false) };
    let Ok(owners) = conn.subscribe(owner_rule(), ASK_WITHIN) else { return tell(false) };
    // The owner that was asked, so that the start of the portal by the question is not asked about again.
    let mut asked = ask_version(&conn, tell);
    while !is_stopped.load(Ordering::SeqCst) {
        if conn.pump_incoming().is_err() {
            return tell(false);
        }
        let mut newest = None;
        while let Some(change) = conn.try_next_signal(owners) {
            if let Ok((_, _, new)) = change.decode_body::<(String, String, String)>() {
                newest = Some(new);
            }
        }
        // A portal that ends is left be: asking would start it again.
        if let Some(owner) = newest.filter(|owner| !owner.is_empty() && *owner != asked) {
            let answered = ask_version(&conn, tell);
            asked = if answered.is_empty() { owner } else { answered };
            continue;
        }
        let mut sources = [PollSource::read(conn.as_fd()), PollSource::read(wake.as_fd())];
        if poll_until(&mut sources, None).is_err() {
            return tell(false);
        }
    }
}

/// Asks, tells, and says who answered, or "".
fn ask_version(conn: &Connection, tell: &mut impl FnMut(bool)) -> String {
    let reply = conn.call_message_with_options(Some(PORTAL), PORTAL_PATH, Some("org.freedesktop.DBus.Properties"), "Get", &(CHOOSER, "version"), ASK_WITHIN, None, false);
    tell(reply.is_ok());
    reply.ok().and_then(|reply| reply.header.sender.clone()).unwrap_or_default()
}
