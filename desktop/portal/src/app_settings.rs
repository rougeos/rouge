//! `com.rougeos.AppSettings`: an app asks for its own page of Settings (D578; specs/18-settings.md,
//! "Settings of our own apps"). It is a call and not a link, so that **the system and not the app says
//! who asks**. The bus gives a descriptor of the caller's process, and the process's control group says:
//!
//! - **A Flatpak's app:** `app-flatpak-ID-N.scope`, where Flatpak puts each start of an app with the
//!   proxy that talks to the bus for it (os/docs/service.md). Nothing the caller writes is looked at.
//! - **An app of ours in no sandbox:** its unit, `app-ID.service` or `app-ID@N.service`.
//! - **Any other program in no sandbox** (one started from a terminal) is the person (D183, D413), and
//!   the option `app` is believed. It never wins over what the group says.
//! - A bus proxy in no app's group is a sandbox that cannot be named, and is refused, as is all that
//!   cannot be told.
//!
//! (`rouge_peer::process` is not used: for a sandboxed app's proxy it wants to read the proxy's root,
//! which this program's unit is kept from.)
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
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use kit_core::launch;
use rouge_portal::app::{self, is_app_id};
use rustix::event::{PollFd, PollFlags, Timespec, poll};
use tokio::sync::Semaphore;
use tokio::time::timeout;
use zbus::Connection;
use zbus::message::Header;
use zbus::zvariant::{OwnedValue, Value};

use crate::links::press;

pub const NAME: &str = "com.rougeos.AppSettings";
pub const PATH: &str = "/com/rougeos/AppSettings";

const SETTINGS: &str = kit_core::apps::SETTINGS;
const SETTINGS_PATH: &str = "/com/rougeos/Settings";
const APPLICATION: &str = "org.freedesktop.Application";

/// Calls under way at once whose caller is not yet known or not yet answered by the compositor.
const MAX_CALLS: usize = 16;
/// The longest name of a row, as a description of settings has it.
const MAX_ROW: usize = 64;
/// How long the bus and the compositor may each take.
const WITHIN: Duration = Duration::from_secs(2);
/// How long Settings may take to start and say that it has the link.
const SETTINGS_WITHIN: Duration = Duration::from_secs(10);
/// An app that asked without a press is refused at once for this long, with no question to the
/// compositor.
const UNPRESSED_FOR: Duration = Duration::from_millis(500);
const MAX_UNPRESSED: usize = 64;

#[derive(Debug, zbus::DBusError)]
#[zbus(prefix = "com.rougeos.AppSettings")]
pub enum Refusal {
    #[zbus(error)]
    Bus(zbus::Error),
    /// Who asks cannot be told, or names no app, or one of the app's calls is under way.
    Refused(String),
    /// The person pressed nothing in the app.
    NoPress(String),
    /// Settings is not there, or did not take it.
    Unavailable(String),
    /// Settings did not answer in time: it may have the link.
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
    /// The apps with a call under way.
    busy: Mutex<HashSet<String>>,
    unpressed: Mutex<HashMap<String, Instant>>,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self { places: Semaphore::new(MAX_CALLS), busy: Mutex::default(), unpressed: Mutex::default() }
    }
}

/// An app's one call: its place is free again when this goes, also when the call is dropped.
struct Busy<'a>(&'a Mutex<HashSet<String>>, String);

impl Drop for Busy<'_> {
    fn drop(&mut self) {
        lock(self.0).remove(&self.1);
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

fn refused(why: &str) -> Refusal {
    Refusal::Refused(why.into())
}

fn unpressed() -> Refusal {
    Refusal::NoPress("nothing was pressed".into())
}

#[zbus::interface(name = "com.rougeos.AppSettings")]
impl AppSettings {
    /// Opens Settings at the caller's own page. `row`: one row of the page to go to, or empty.
    /// `options`, both looked at only where the caller is in no sandbox: `app`, its id, where no unit
    /// of an app's says it; `activation_token`, the token of the person's press.
    async fn open(
        &self, row: &str, options: HashMap<String, OwnedValue>,
        #[zbus(header)] header: Header<'_>, #[zbus(connection)] bus: &Connection,
    ) -> Result<(), Refusal> {
        let place = self.places.try_acquire().map_err(|_| refused("too many ask at once"))?;
        let sender = header.sender().ok_or_else(|| refused("nobody asks"))?.as_str();
        let who = timeout(WITHIN, who(bus, sender)).await.ok().flatten().ok_or_else(|| refused("who asks cannot be told"))?;
        let said = |key: &str| options.get(key).and_then(|value| <&str>::try_from(value).ok());
        let (app, token, _busy) = match who {
            Who::Sandboxed(app) => {
                if lock(&self.unpressed).get(&app).is_some_and(|since| since.elapsed() < UNPRESSED_FOR) {
                    return Err(unpressed());
                }
                let busy = self.take(&app)?;
                let Ok(Ok(Some(token))) = timeout(WITHIN, press::ask(bus, &app)).await else {
                    self.keep_out(&app);
                    return Err(unpressed());
                };
                (app, Some(token), busy)
            }
            who => {
                let app = match who {
                    Who::Unit(app) => app,
                    _ => said("app").filter(|app| is_app_id(app)).ok_or_else(|| refused("that is no app's id"))?.to_owned(),
                };
                let busy = self.take(&app)?;
                (app, said("activation_token").and_then(launch::token).map(String::from), busy)
            }
        };
        drop(place);
        show(bus, &link(&app, row), token.as_deref()).await
    }
}

impl AppSettings {
    fn take(&self, app: &str) -> Result<Busy<'_>, Refusal> {
        if !lock(&self.busy).insert(app.to_owned()) {
            return Err(refused("one of this app's calls is under way"));
        }
        Ok(Busy(&self.busy, app.to_owned()))
    }

    fn keep_out(&self, app: &str) {
        let mut unpressed = lock(&self.unpressed);
        unpressed.retain(|_, since| since.elapsed() < UNPRESSED_FOR);
        if unpressed.len() < MAX_UNPRESSED {
            unpressed.insert(app.to_owned(), Instant::now());
        }
    }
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
    if !matches!(poll(&mut ended, Some(&Timespec::default())), Ok(0)) {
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

/// The link to `app`'s page, at `row` if that is a row's name (`[a-z][a-z0-9-]*`, 64 at most): one that
/// is none is left out, and the page is shown all the same.
fn link(app: &str, row: &str) -> String {
    let mut bytes = row.bytes();
    let is_row = row.len() <= MAX_ROW
        && bytes.next().is_some_and(|byte| byte.is_ascii_lowercase())
        && bytes.all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-');
    match is_row {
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
    match timeout(SETTINGS_WITHIN, sent).await {
        Ok(Ok(_)) => Ok(()),
        Ok(Err(error)) => Err(Refusal::Unavailable(format!("Settings did not take it: {error}"))),
        Err(_) => Err(Refusal::NoAnswer("Settings did not answer".into())),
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

    #[test]
    fn the_link_holds_a_rows_name_and_nothing_else_of_the_callers() {
        assert_eq!(link("a.b", "text-size"), "rouge-settings:apps?app=a.b&row=text-size");
        for row in ["", "Text", "1a", "a b", "a&app=c.d", "a#", &"a".repeat(65)] {
            assert_eq!(link("a.b", row), "rouge-settings:apps?app=a.b", "{row}");
        }
        assert!(kit_core::apps::is_settings_link(&link("a.b", "c")));
        assert!(!kit_core::apps::is_public_settings_link(&link("a.b", "c")));
    }
}
