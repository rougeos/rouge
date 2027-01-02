//! `com.rougeos.AppSettings`: an app asks for its own page of Settings (D578; specs/18-settings.md,
//! "Settings of our own apps"). It is a call and not a link, so that **the system and not the app says
//! who asks**. The bus gives a descriptor of the caller's process, and the process's control group says:
//!
//! - **A Flatpak's app:** `app-flatpak-ID-N.scope`, where Flatpak puts each start of an app with the
//!   proxy that talks to the bus for it (os/docs/service.md). Nothing the caller writes is looked at.
//! - **A program in no sandbox** is the person (D183, D413), and the app that it names in the option
//!   `app` is believed. The name only chooses which page opens and gives no right.
//! - **One that names none** is the app of its unit, `app-ID.service` or `app-ID@N.service`, if it is
//!   in one. (A program started from Terminal is not Terminal, so what it names goes first.)
//! - A bus proxy in no app's group is a sandbox that cannot be named, and is refused, as is all that
//!   cannot be told.
//!
//! (`rouge_peer::process` is not used: for a sandboxed app's proxy it wants to read the proxy's root,
//! which this program's unit is kept from.)
//!
//! **Only an app with settings is answered**, whoever asks for it: the right to talk to this name is one
//! that any app can ask for. Which apps have them, and which rows their pages have, rouge-apps says from
//! each app's description (`SettingsPages`, os/docs/apps-service.md; T3108). While it cannot be asked,
//! every call is refused.
//!
//! **The name is this program's from the session's start** (its unit is started with the session), and
//! nothing else is started for it: no file of the bus's names it. It is not given up to another that asks
//! for it. Where another holds it first, this program waits in line and has it when the other lets go.
//!
//! A sandboxed app is answered only right after the person's press in it, which the compositor is asked
//! about as for a link (`links/press.rs`). The compositor counts presses for Flatpak's apps alone, so a
//! program in no sandbox is not asked about.
//!
//! What is made here is `rouge-settings:apps?app=ID&row=ROW`, and nothing else of the caller's words is
//! in it. A link to that page from a sandbox is refused (`links.rs`).
use std::collections::{HashMap, HashSet};
use std::fs;
use std::os::fd::OwnedFd;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use kit_core::launch;
use rouge_portal::app;
use rustix::event::{PollFd, PollFlags, Timespec, poll};
use rustix::io::Errno;
use serde::Deserialize;
use serde::de::IgnoredAny;
use serde_json::value::RawValue;
use tokio::sync::Semaphore;
use tokio::time::timeout;
use zbus::Connection;
use zbus::message::Header;
use zbus::zvariant::{OwnedValue, Value};

use crate::links::{installed, press};
use crate::say;

pub const NAME: &str = "com.rougeos.AppSettings";
pub const PATH: &str = "/com/rougeos/AppSettings";

const SETTINGS: &str = kit_core::apps::SETTINGS;
const SETTINGS_PATH: &str = "/com/rougeos/Settings";
const APPLICATION: &str = "org.freedesktop.Application";

/// Calls under way at once whose caller is not yet known or not yet answered by the compositor. (One
/// connection has one of them at the most.)
const MAX_CALLS: usize = 16;
/// The longest name of a row, as a description of settings has it.
const MAX_ROW: usize = 64;
/// The longest id of an app, in bytes.
const MAX_ID: usize = 255;
/// How long rouge-apps may take to say which apps have settings: it reads each one's description.
const APPS_WITHIN: Duration = Duration::from_secs(5);
/// How long the bus and the compositor may each take.
///
/// (The compositor is asked about the press after the bus and rouge-apps, which take `WITHIN` and
/// `APPS_WITHIN` at the most, 7 s. It keeps a press for 10 s, `PRESS_LIFE` in the compositor's
/// activation.rs, so the press is still there to be asked about.)
const WITHIN: Duration = Duration::from_secs(2);
/// How long Settings may take to start and say that it has the link.
const SETTINGS_WITHIN: Duration = Duration::from_secs(10);
/// An app in a sandbox that was refused after something was asked for it is refused at once for this
/// long, with no question to anyone.
const KEPT_OUT_FOR: Duration = Duration::from_millis(500);
const MAX_KEPT_OUT: usize = 64;

#[derive(Debug, zbus::DBusError)]
#[zbus(prefix = "com.rougeos.AppSettings")]
pub enum Refusal {
    #[zbus(error)]
    Bus(zbus::Error),
    /// Who asks cannot be told, or names no app with settings.
    Refused(String),
    /// The person pressed nothing in the app.
    NoPress(String),
    /// Settings is not there, or did not take it; or the compositor did not say whether the app was
    /// pressed.
    Unavailable(String),
    /// Nobody can say what came of it, and Settings may open: it did not answer, its answer was lost,
    /// or a call of the same caller's is under way.
    NoAnswer(String),
}

/// Who asks, as the system has it.
#[derive(Debug, PartialEq)]
enum Who {
    /// A Flatpak's app, by its id.
    Sandboxed(String),
    /// An app of ours in no sandbox, by its unit.
    Unit(String),
    /// Another program in no sandbox.
    Person,
}

#[derive(Debug)]
pub struct AppSettings {
    places: Semaphore,
    /// rouge-apps' socket.
    apps: PathBuf,
    /// It was said in the journal, since the last good answer, that rouge-apps cannot be asked which
    /// apps have settings.
    is_said: AtomicBool,
    /// The connections with a call under way.
    senders: Mutex<HashSet<String>>,
    /// The apps with a call under way.
    busy: Mutex<HashSet<String>>,
    kept_out: Mutex<HashMap<String, Instant>>,
}

impl Default for AppSettings {
    fn default() -> Self {
        // (With no runtime folder the path leads nowhere, and no app has settings.)
        let runtime = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from).filter(|folder| folder.is_absolute());
        let apps = runtime.map(|folder| folder.join("rouge-apps/apps")).unwrap_or_default();
        Self { places: Semaphore::new(MAX_CALLS), apps, is_said: AtomicBool::new(false), senders: Mutex::default(), busy: Mutex::default(), kept_out: Mutex::default() }
    }
}

/// The one call of a connection's, or of an app's: its place is free again when this goes, also when
/// the call is dropped.
struct Busy<'a>(&'a Mutex<HashSet<String>>, String);

impl Drop for Busy<'_> {
    fn drop(&mut self) {
        lock(self.0).remove(&self.1);
    }
}

/// `who`'s one call in `under_way`, if it has none there.
fn take<'a>(under_way: &'a Mutex<HashSet<String>>, who: &str) -> Result<Busy<'a>, Refusal> {
    if !lock(under_way).insert(who.to_owned()) {
        return Err(Refusal::NoAnswer("another call of yours is under way".into()));
    }
    Ok(Busy(under_way, who.to_owned()))
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

fn refused(why: &str) -> Refusal {
    Refusal::Refused(why.into())
}

#[zbus::interface(name = "com.rougeos.AppSettings")]
impl AppSettings {
    /// Opens Settings at the caller's own page. `row`: one row of the page to go to, or empty.
    /// `options`, both looked at only where the caller is in no sandbox: `app`, its id;
    /// `activation_token`, the token of the person's press.
    async fn open(
        &self, row: &str, options: HashMap<String, OwnedValue>,
        #[zbus(header)] header: Header<'_>, #[zbus(connection)] bus: &Connection,
    ) -> Result<(), Refusal> {
        let sender = header.sender().ok_or_else(|| refused("nobody asks"))?.as_str();
        // Before a place is taken, so that no one connection can hold them all.
        let _one = take(&self.senders, sender)?;
        let place = self.places.try_acquire().map_err(|_| refused("too many ask at once"))?;
        let who = timeout(WITHIN, who(bus, sender)).await.ok().flatten().ok_or_else(|| refused("who asks cannot be told"))?;
        let said = |key: &str| options.get(key).and_then(|value| <&str>::try_from(value).ok());
        let (app, token, rows, _busy) = match who {
            Who::Sandboxed(app) => {
                if lock(&self.kept_out).get(&app).is_some_and(|since| since.elapsed() < KEPT_OUT_FOR) {
                    return Err(refused("asked again too soon"));
                }
                let busy = take(&self.busy, &app)?;
                // Before the press is asked for, so that a call that is refused does not use it.
                let rows = self.rows(&app).await.inspect_err(|_| self.keep_out(&app))?;
                let token = match timeout(WITHIN, press::ask(bus, &app)).await {
                    Ok(Ok(Some(token))) => token,
                    Ok(Ok(None)) => {
                        self.keep_out(&app);
                        return Err(Refusal::NoPress("nothing was pressed".into()));
                    }
                    // Not a "no": nothing is held against the app.
                    _ => return Err(Refusal::Unavailable("the compositor did not say whether the app was pressed".into())),
                };
                (app, Some(token), rows, busy)
            }
            who => {
                // What it names goes before its unit: it is the person's program, and the name only
                // chooses which page opens and gives no right.
                let app = match (said("app"), who) {
                    (Some(named), _) if is_installable_id(named) => named.to_owned(),
                    (None, Who::Unit(app)) => app,
                    _ => return Err(refused("that is no app's id")),
                };
                let busy = take(&self.busy, &app)?;
                let rows = self.rows(&app).await?;
                (app, said("activation_token").and_then(launch::token).map(String::from), rows, busy)
            }
        };
        drop(place);
        show(bus, &link(&app, row, &rows), token.as_deref()).await
    }
}

impl AppSettings {
    /// The rows of `app`'s page, if it has settings.
    async fn rows(&self, app: &str) -> Result<Vec<String>, Refusal> {
        let call = r#"{"method":"com.rougeos.Apps.SettingsPages","parameters":{}}"#;
        let answer = timeout(APPS_WITHIN, installed::exchange(&self.apps, call)).await.ok().flatten();
        let pages = answer.as_deref().and_then(pages_of);
        // (Once until it answers again: a caller could have the line written at every call.)
        match &pages {
            Some(_) => self.is_said.store(false, Ordering::Relaxed),
            None if !self.is_said.swap(true, Ordering::Relaxed) => {
                say(format_args!("no app's settings are opened: rouge-apps does not say which apps have them (SettingsPages)"));
            }
            None => {}
        }
        pages.and_then(|pages| rows_of(&pages, app)).ok_or_else(|| refused("that app has no settings that can be told"))
    }

    fn keep_out(&self, app: &str) {
        let mut kept_out = lock(&self.kept_out);
        kept_out.retain(|_, since| since.elapsed() < KEPT_OUT_FOR);
        // A full table forgets the one that it has had longest.
        if kept_out.len() >= MAX_KEPT_OUT
            && !kept_out.contains_key(app)
            && let Some(oldest) = kept_out.iter().min_by_key(|(_, since)| **since).map(|(app, _)| app.clone())
        {
            kept_out.remove(&oldest);
        }
        kept_out.insert(app.to_owned(), Instant::now());
    }
}

/// An app's id as one can be installed: that of os/services/apps/src/wire.rs, `is_app_id`, and of
/// kit/packages/apps/src/settingsLink.ts. Three parts or more, none starting with a digit, a hyphen only
/// in the last.
fn is_installable_id(id: &str) -> bool {
    let parts: Vec<&str> = id.split('.').collect();
    let last = parts.len().saturating_sub(1);
    let is_part = |(at, part): (usize, &&str)| {
        !part.is_empty()
            && !part.starts_with(|first: char| first.is_ascii_digit())
            && part.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'_' || (at == last && byte == b'-'))
    };
    id.len() <= MAX_ID && parts.len() >= 3 && parts.iter().enumerate().all(is_part)
}

/// An app of an answer to `SettingsPages`. Its description is read only for the app that asks: one that
/// cannot be read refuses nobody else.
#[derive(Deserialize)]
struct Page {
    id: String,
    unusable: Option<IgnoredAny>,
    description: Option<Box<RawValue>>,
}

/// The apps of an answer to `SettingsPages`. None: it is none, as an image without the call answers
/// with an error.
fn pages_of(answer: &[u8]) -> Option<Vec<Page>> {
    #[derive(Deserialize)]
    struct Answer {
        error: Option<String>,
        parameters: Option<Pages>,
    }
    #[derive(Deserialize)]
    struct Pages {
        pages: Vec<Page>,
    }
    let Answer { error: None, parameters: Some(said) } = serde_json::from_slice(answer).ok()? else { return None };
    Some(said.pages)
}

/// The rows of `app`'s page. None: the app is not there once, with a description that can be used.
fn rows_of(pages: &[Page], app: &str) -> Option<Vec<String>> {
    #[derive(Deserialize)]
    struct Description {
        groups: Vec<Group>,
    }
    #[derive(Deserialize)]
    struct Group {
        rows: Vec<Row>,
    }
    #[derive(Deserialize)]
    struct Row {
        id: String,
    }
    let mut of_app = pages.iter().filter(|page| page.id == app);
    let (Some(page @ Page { unusable: None, .. }), None) = (of_app.next(), of_app.next()) else { return None };
    let description: Description = serde_json::from_str(page.description.as_ref()?.get()).ok()?;
    Some(description.groups.into_iter().flat_map(|group| group.rows).map(|row| row.id).collect())
}

/// Who the connection `sender` is. The process is held by the descriptor that the bus gave, and is asked
/// for last: a number is another process's only once this one has ended.
async fn who(bus: &Connection, sender: &str) -> Option<Who> {
    let daemon = "org.freedesktop.DBus";
    let said = bus.call_method(Some(daemon), "/org/freedesktop/DBus", Some(daemon), "GetConnectionCredentials", &sender).await.ok()?;
    let credentials: HashMap<String, OwnedValue> = said.body().deserialize().ok()?;
    let Value::U32(user) = &**credentials.get("UnixUserID")? else { return None };
    let Value::U32(pid) = &**credentials.get("ProcessID")? else { return None };
    let Value::Fd(process) = &**credentials.get("ProcessFD")? else { return None };
    let process: OwnedFd = rustix::io::fcntl_dupfd_cloexec(process, 0).ok()?;
    if *user != rustix::process::getuid().as_raw() {
        return None;
    }
    let group = launch::cgroup_of(&fs::read_to_string(format!("/proc/{pid}/cgroup")).ok()?)?;
    let name = fs::read_to_string(format!("/proc/{pid}/comm")).ok()?;
    let mut ended = [PollFd::new(&process, PollFlags::IN)];
    let has_ended = loop {
        match poll(&mut ended, Some(&Timespec::default())) {
            Err(Errno::INTR) => {}
            said => break !matches!(said, Ok(0)),
        }
    };
    if has_ended {
        return None;
    }
    judge(&group, &name)
}

/// Who a process in the control group `group`, with the name `name`, is. The outermost part that is a
/// Flatpak's, or an app's unit, counts: what is below it is the app's own to name.
fn judge(group: &str, name: &str) -> Option<Who> {
    if launch::is_sandboxed(group) {
        let scope = group.split('/').find(|part| part.starts_with("app-flatpak-") || part.starts_with("flatpak-"))?;
        return app::of_scope(scope).map(Who::Sandboxed);
    }
    if launch::is_bus_proxy(name) {
        return None;
    }
    Some(group.split('/').find_map(app::of_unit).map_or(Who::Person, Who::Unit))
}

/// The link to `app`'s page, at `row` if that is a row's name (`[a-z][a-z0-9-]{0,63}`) and one of the
/// page's `rows`: else it is left out, and the page is shown all the same.
fn link(app: &str, row: &str, rows: &[String]) -> String {
    let mut bytes = row.bytes();
    let is_name = row.len() <= MAX_ROW
        && bytes.next().is_some_and(|byte| byte.is_ascii_lowercase())
        && bytes.all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-');
    match is_name && rows.iter().any(|one| one == row) {
        true => format!("rouge-settings:apps?app={app}&row={row}"),
        false => format!("rouge-settings:apps?app={app}"),
    }
}

/// Settings, started if it does not run, is given `link`, and the token to come forward with.
async fn show(bus: &Connection, link: &str, token: Option<&str>) -> Result<(), Refusal> {
    let data: HashMap<&str, Value<'_>> = token.iter().flat_map(|token| launch::TOKENS_IN_CALL.map(|key| (key, Value::from(*token)))).collect();
    let uris = [link];
    let body = (&uris[..], data);
    let sent = bus.call_method(Some(SETTINGS), SETTINGS_PATH, Some(APPLICATION), "Open", &body);
    // Only an error that is said of the call, by Settings or by the bus, says that nothing opens. An
    // answer that was lost, or a connection that ended after the call was sent, says nothing of that.
    let lost = ["org.freedesktop.DBus.Error.NoReply", "org.freedesktop.DBus.Error.Timeout", "org.freedesktop.DBus.Error.TimedOut", "org.freedesktop.DBus.Error.Disconnected"];
    match timeout(SETTINGS_WITHIN, sent).await {
        Ok(Ok(_)) => Ok(()),
        Ok(Err(zbus::Error::MethodError(name, ..))) if !lost.contains(&name.as_str()) => Err(Refusal::Unavailable(format!("Settings did not take it: {}", name.as_str()))),
        _ => Err(Refusal::NoAnswer("Settings did not answer".into())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SLICE: &str = "/user.slice/user-1000.slice/user@1000.service/app.slice";

    #[test]
    fn an_app_is_known_by_its_group() {
        let of = |last: &str, name: &str| judge(&format!("{SLICE}/{last}"), name);
        let sandboxed = |id: &str| Some(Who::Sandboxed(id.into()));
        let unit = |id: &str| Some(Who::Unit(id.into()));
        for name in ["xdg-dbus-proxy\n", "film\n"] {
            assert_eq!(of("app-flatpak-org.example.Film-12.scope", name), sandboxed("org.example.Film"));
        }
        assert_eq!(of(r"app-flatpak-org.example.A\x2dpp-1.scope", "a"), sandboxed("org.example.A-pp"));
        // The outermost: a group below an app's own is the app's to name.
        for below in ["app-flatpak-org.example.Talk-2.scope", "app-com.rougeos.Talk.service"] {
            assert_eq!(of(&format!("app-flatpak-org.example.Film-1.scope/{below}"), "a"), sandboxed("org.example.Film"), "{below}");
        }
        assert_eq!(of("app-com.rougeos.Files.service", "a"), unit("com.rougeos.Files"));
        assert_eq!(of(r"app-com.rougeos.my\x2dapp@7.service", "a"), unit("com.rougeos.my-app"));
        for other in ["app-gnome-terminal.scope", "app-org.example.Sync@autostart.service", "session.slice/rouge-compositor.service"] {
            assert_eq!(of(other, "a"), Some(Who::Person), "{other}");
        }
        // A sandbox that cannot be named is nobody.
        for group in ["flatpak-session-helper.service", "app-flatpak-1.scope", "flatpak-org.example.Film-1.scope"] {
            assert_eq!(of(group, "a"), None, "{group}");
        }
        assert_eq!(of("app-com.rougeos.Files.service", "xdg-dbus-proxy\n"), None);
    }

    // (The same ids as kit/packages/apps/test/settingsLink.test.mjs: one grammar, that of rouge-apps,
    // which says what is installed.)
    #[test]
    fn an_app_id_is_one_that_can_be_installed() {
        for id in ["org.example.Film", "com.rougeos.Files", "org.example.An-App_2", "_a._b.c", "a.b.c.d", &format!("a.b.{}", "c".repeat(251))] {
            assert!(is_installable_id(id), "{id}");
        }
        for id in ["", "a.b", "org.2fa.App", "org.example.2D", "2rg.example.App", "my-org.example.App", "org.my-org.App", "a..b.c", ".a.b.c", "a.b.c.", "a.b.c d", "a.b.é", &format!("a.b.{}", "c".repeat(252))] {
            assert!(!is_installable_id(id), "{id}");
        }
    }

    #[test]
    fn a_full_table_of_apps_kept_out_drops_the_oldest() {
        let service = AppSettings::default();
        for number in 0..=MAX_KEPT_OUT {
            service.keep_out(&format!("a.b.c{number}"));
        }
        let kept = lock(&service.kept_out);
        assert_eq!(kept.len(), MAX_KEPT_OUT);
        assert!(kept.contains_key(&format!("a.b.c{MAX_KEPT_OUT}")) && !kept.contains_key("a.b.c0"));
    }

    #[test]
    fn the_link_holds_a_row_of_the_page_and_nothing_else_of_the_callers() {
        let rows = ["text-size", "a&b", "Text"].map(String::from);
        assert_eq!(link("a.b", "text-size", &rows), "rouge-settings:apps?app=a.b&row=text-size");
        // One that is not there, and one that is there and is no name.
        for row in ["", "size", "a&b", "Text"] {
            assert_eq!(link("a.b", row, &rows), "rouge-settings:apps?app=a.b", "{row}");
        }
        assert!(kit_core::apps::is_settings_link(&link("a.b", "text-size", &rows)));
        assert!(!kit_core::apps::is_public_settings_link(&link("a.b", "text-size", &rows)));
    }

    #[test]
    fn an_app_has_settings_where_rouge_apps_gives_its_description() {
        let answer = br#"{"parameters":{"pages":[{"id":"a.b","commit":"c","place":"image","description":{"version":1,"groups":[{"id":"g","rows":[{"id":"r","kind":"switch"}]}]}},{"id":"c.d","unusable":"too_large"}]}}"#;
        let rows_of = |answer: &[u8], app: &str| pages_of(answer).and_then(|pages| rows_of(&pages, app));
        assert_eq!(rows_of(answer, "a.b"), Some(vec!["r".to_owned()]));
        for app in ["c.d", "e.f"] {
            assert_eq!(rows_of(answer, app), None, "{app}");
        }
        for answer in [&br#"{"error":"org.varlink.service.MethodNotFound","parameters":{}}"#[..], b"{}", b"no"] {
            assert!(pages_of(answer).is_none());
        }
    }
}
