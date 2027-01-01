//! Keeping the screen on (T868, D241; README, "Keeping the screen on"): any
//! app may ask for it with a surface (`zwp_idle_inhibit_manager_v1`), and the
//! person sees which one does and can stop it.
//!
//! - **When a request counts**: while the last frame showed the surface and the
//!   desktop is in sight (`is_desktop_seen`), and while a piece that takes
//!   `awake = yes` can show the app and stop it (feed.rs). With no such piece no
//!   app keeps the screen on.
//! - **Who asks** is never the app's own word. In a sandbox it is the id the
//!   sandbox gave (sandbox.rs); outside one, the id in the name of the unit
//!   the process ran in when it connected (`app_by_unit`), if the image has an
//!   app of that id (a desktop entry, or a declaration). So a program started in a terminal is the terminal.
//!   Anyone else is not counted. The shell's own pieces are the desktop:
//!   theirs count, and are not in the list.
//! - **The other way in** is the portal's (T1119, `rouge_awake_v1`): its service
//!   says which app asks, by id. That names no surface, so it counts while the
//!   last frame showed any window of the app's. The rest is the same: the list,
//!   the stop, and who may be in it.
//! - **What that name is worth** (D183): a sandboxed app cannot change it. A
//!   program the person runs outside a sandbox can put itself in a unit named
//!   after any app, and is then shown, and stopped, as that app.
//! - **A game** that has game mode (game.rs) keeps it on as if it had asked, and is in the list.
//! - **The person's own hour** (the Control Center's "For 1 hour") is said by the
//!   same piece, and is kept here: it ends by itself though that piece has gone.
//!   It names no app, so it needs no surface and nobody to show it; with the
//!   desktop out of sight it holds nothing, as an app's does.
//! - **A stop** goes by the id, for all of the app's windows and connections,
//!   and ends when the person allows the app again or its last connection has
//!   gone (`awake_left`): for the person it has quit then. Nothing else is
//!   looked at, whatever of it runs on unseen: if it comes back and asks, it is
//!   in the list again.

use std::{
    cell::OnceCell,
    collections::{BTreeMap, HashMap, HashSet},
    io::Read,
    os::{
        fd::{AsRawFd, FromRawFd, OwnedFd},
        unix::net::UnixStream,
    },
    path::{Path, PathBuf},
    sync::atomic::Ordering,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use smithay::{
    desktop::{layer_map_for_output, utils::surface_primary_scanout_output},
    reexports::calloop::timer::{TimeoutAction, Timer},
    reexports::wayland_server::{
        Client, DataInit, DisplayHandle, New, Resource,
        backend::{ClientId, GlobalId, ObjectId},
        protocol::wl_surface::WlSurface,
    },
    wayland::{
        Dispatch2, GlobalDispatch2,
        compositor::SurfaceData,
        idle_inhibit::{IdleInhibitHandler, IdleInhibitManagerState},
    },
};

use crate::{
    lock::since_boot,
    sandbox::App,
    state::{ClientState, Comp},
};

#[allow(non_upper_case_globals, non_camel_case_types, dead_code, unused_imports, clippy::all)]
mod proto {
    use smithay::reexports::wayland_server;
    use smithay::reexports::wayland_server::protocol::*;
    pub mod __interfaces {
        use smithay::reexports::wayland_server::backend as wayland_backend;
        use smithay::reexports::wayland_server::protocol::__interfaces::*;
        wayland_scanner::generate_interfaces!("protocols/rouge-awake-v1.xml");
    }
    use self::__interfaces::*;
    wayland_scanner::generate_server_code!("protocols/rouge-awake-v1.xml");
}
use proto::{
    rouge_awake_ask_v1::{self as ask, RougeAwakeAskV1},
    rouge_awake_manager_v1::{self as mgr, RougeAwakeManagerV1},
};

/// The XML as an input of this file (see src/painter.rs).
const _PROTOCOL: &[u8] = include_bytes!("../protocols/rouge-awake-v1.xml");

/// The apps that one client may say ask through the portal, at once; one more is
/// not counted.
const MAX_ASKS: usize = 1024;
/// The surfaces of one app that may ask at once; one more is not counted.
const MAX_PER_APP: usize = 64;
/// The apps in the list a piece is told, at most: the first by name. One more is
/// not counted, for the person could not stop it.
const MOST_LISTED: usize = 128;
/// The longest `/proc/PID/cgroup` that is read; a real one has a few hundred
/// bytes. A longer one names nobody.
const MAX_GROUP: usize = 4096;
/// The longest app id.
const MAX_ID: usize = 255;
/// The longest the person may hold the screen on at once.
const MOST_HELD: Duration = Duration::from_secs(3600);
/// How long the hour's timer sleeps at most: it counts no time asleep, and the
/// hour does.
const HOUR_LOOK: Duration = Duration::from_secs(60);
/// `getsockopt`'s name for the peer's descriptor (asm-generic/socket.h).
const SO_PEERPIDFD: libc::c_int = 77;

/// Where apps are looked up. (Elsewhere in the check only.)
pub struct Places {
    pub entries: PathBuf,
    /// Where the image declares its apps, a folder each.
    pub declarations: PathBuf,
    /// What is declared there (`declared_apps`), read when first asked for.
    pub declared: OnceCell<HashSet<String>>,
    /// The control group every program that connects is taken to be in.
    pub group: Option<String>,
    /// Where the person's service manager keeps the id of each start (`start_of`).
    pub starts: PathBuf,
}

impl Default for Places {
    fn default() -> Self {
        // (Without the folder, which main.rs asks for, no start is known.)
        let runtime = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from).unwrap_or_default();
        let declarations = "/usr/lib/rouge/apps".into();
        Places { entries: "/usr/share/applications".into(), declarations, declared: OnceCell::new(), group: None, starts: runtime.join("systemd/units") }
    }
}

/// The apps with a window that the image declares: `kit.id` of each `package.json` in a folder of
/// `declarations` that says `kit.hasWindow`. A piece of the desktop says that it has none, and is no app.
fn declared_apps(declarations: &Path) -> HashSet<String> {
    let folders = std::fs::read_dir(declarations).into_iter().flatten().flatten();
    folders
        .filter_map(|folder| {
            let path = folder.path().join("package.json");
            let read = std::fs::read(&path).and_then(|text| Ok(serde_json::from_slice::<serde_json::Value>(&text)?));
            let declaration = match read {
                Ok(declaration) => declaration,
                Err(e) => {
                    if e.kind() != std::io::ErrorKind::NotFound {
                        tracing::warn!("{}: not read, so it declares no app: {e}", path.display());
                    }
                    return None;
                }
            };
            let kit = &declaration["kit"];
            kit["id"].as_str().filter(|id| kit["hasWindow"] == true && is_app_id(id)).map(str::to_string)
        })
        .collect()
}

/// Who asks.
#[derive(Clone, Debug, PartialEq)]
enum Who {
    /// A piece of the shell.
    Desktop,
    /// By its id.
    App(String),
}

/// The hour that the person asked for.
#[derive(Clone, Copy)]
struct Hour {
    /// Since boot.
    end: Duration,
    /// As the piece is told it: milliseconds since 1970.
    until: u64,
}

/// An app in the list a piece is told: its id, and whether it is stopped.
type Listed = (String, bool);

pub struct Awake {
    _global: IdleInhibitManagerState,
    _portal: GlobalId,
    /// How many requests each surface has, counted or not: the library names
    /// the surface when one goes, not which. It does so by the client's request
    /// only: a surface that goes is forgotten by `keeper_gone`.
    asked: HashMap<ObjectId, u32>,
    /// The surfaces whose requests are counted, and for whom.
    keepers: HashMap<ObjectId, Who>,
    /// The apps that ask through the portal, by the object that says so, with
    /// whose that is.
    asks: HashMap<ObjectId, (ClientId, String)>,
    /// The apps the person stopped.
    stops: HashSet<String>,
    hour: Option<Hour>,
    /// The longest hour (`MOST_HELD`; shorter in a check).
    pub most_held: Duration,
    /// As the piece is told it.
    list: Vec<Listed>,
    pub places: Places,
}

impl Awake {
    pub fn new(dh: &DisplayHandle) -> Self {
        Awake {
            _global: IdleInhibitManagerState::new::<Comp>(dh),
            _portal: dh.create_global::<Comp, RougeAwakeManagerV1, _>(1, AskGlobal),
            asked: HashMap::new(),
            keepers: HashMap::new(),
            asks: HashMap::new(),
            stops: HashSet::new(),
            hour: None,
            most_held: MOST_HELD,
            list: Vec::new(),
            places: Places::default(),
        }
    }

    /// The list, for the feed's state line.
    pub fn list(&self) -> serde_json::Value {
        self.list.iter().map(|(id, stopped)| serde_json::json!({"id": id, "stopped": stopped})).collect()
    }

    /// When the person's hour ends, while it runs.
    pub fn until(&self) -> Option<u64> {
        self.hour.map(|h| h.until)
    }

    /// For the check: the surfaces that are counted, the objects that ask for
    /// an app, the apps stopped.
    pub fn report(&self) -> (usize, usize, usize) {
        (self.keepers.len(), self.asks.len(), self.stops.len())
    }

    /// Whether the app asks now, either way.
    fn has_asked(&self, id: &str) -> bool {
        self.asks.values().any(|(_, i)| i == id) || self.keepers.values().any(|k| matches!(k, Who::App(i) if i == id))
    }
}

/// What the last frame showed of who asks: a piece of the shell's, and the
/// apps. Whether the screen is kept on, and the list. `desktop`: the shell's
/// own, or the person's hour. `told`: a piece can show the list and stop an
/// app.
fn decide(desktop: bool, apps: impl IntoIterator<Item = String>, told: bool, is_stopped: impl Fn(&str) -> bool) -> (bool, Vec<Listed>) {
    if !told {
        return (desktop, Vec::new());
    }
    let apps: BTreeMap<String, bool> = apps.into_iter().map(|id| (is_stopped(&id), id)).map(|(s, id)| (id, s)).collect();
    let list: Vec<Listed> = apps.into_iter().take(MOST_LISTED).collect();
    (desktop || list.iter().any(|(_, stopped)| !stopped), list)
}

/// An app's id: elements of letters, digits, `_` and `-`, two at the least,
/// with a dot between them.
pub fn is_app_id(id: &str) -> bool {
    id.len() <= MAX_ID
        && id.split('.').count() >= 2
        && id.split('.').all(|e| !e.is_empty() && e.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'-'))
}

/// The app a control group is named after: that of the first slice under
/// `app.slice` that has an app's name (a terminal gives each of its tabs a
/// scope in its own), or of the first unit. What is inside a unit is the
/// app's own to name, and is not read.
fn app_of_group(path: &str) -> Option<String> {
    for part in path.split('/').skip_while(|p| *p != "app.slice").skip(1) {
        let id = app_of_unit(part);
        if id.is_some() || !part.ends_with(".slice") {
            return id;
        }
    }
    None
}

/// `app-ID.service`, `app-ID@ANY.service`, `app-ID-ANY.scope` or
/// `app-ID.slice`, each with or without a launcher's name before the id
/// (systemd's "Desktop Environments"). A `-` in a name is written `\x2d`
/// there, so that one more is always between two names.
pub fn app_of_unit(unit: &str) -> Option<String> {
    let (names, kind) = unit.strip_prefix("app-")?.rsplit_once('.')?;
    let names = match kind {
        "scope" => names.rsplit_once('-')?.0,
        "service" => names.split_once('@').map_or(names, |(names, _)| names),
        "slice" => names,
        _ => return None,
    };
    let id = names.rsplit_once('-').map_or(names, |(_, id)| id).replace("\\x2d", "-");
    is_app_id(&id).then_some(id)
}

/// Whether the control group is that of the portal service's unit, in a person's own manager
/// (desktop/portal/units/rouge-portal.service).
pub fn is_portal_unit(group: &str) -> bool {
    let below = group.split_once("/user@").and_then(|(_, rest)| rest.split_once('/'));
    below.is_some_and(|(_, unit)| unit == "session.slice/rouge-portal.service")
}

/// The app that the unit of a control group is named after; None too if the image has no such app: none
/// with a desktop entry, and none that it declares (`declared_apps`).
pub fn app_by_unit(group: &str, places: &Places) -> Option<String> {
    let has_entry = |id: &str| places.entries.join(format!("{id}.desktop")).is_file();
    app_of_group(group).filter(|id| has_entry(id) || places.declared.get_or_init(|| declared_apps(&places.declarations)).contains(id))
}

/// Which copy of an app a connection is of, as the unit of that copy: the one place that says so. It is
/// `unit`, which the connection came from (paused.rs, `unit_of`), but for the X server of an app of X11
/// (os/docs/x11-apps.md), which draws the app's windows from a unit of its own: then it is the app's
/// scope, `app-flatpak-K.scope`. Only for one that came through Flatpak's security context of that very
/// start and runs in its server's unit, `rouge-x11@K.service` (or `rouge-x11-nocard@`), K being the app's
/// id and the instance, escaped as Flatpak does. Nothing that a window says of itself counts.
pub fn copy_unit(app: Option<&App>, unit: Option<&str>) -> Option<String> {
    let unit = unit?;
    let server_of = || {
        let app = app.filter(|app| app.engine.as_deref() == Some(crate::translate::FLATPAK))?;
        let id = app.id.as_deref().filter(|id| is_app_id(id))?;
        let instance = app.instance.as_deref().filter(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))?;
        // (Of an id, only `-` is escaped.)
        let k = format!("{}-{instance}", id.replace('-', "\\x2d"));
        let is_server = ["rouge-x11@", "rouge-x11-nocard@"].iter().any(|of| unit.strip_prefix(of).and_then(|rest| rest.strip_suffix(".service")) == Some(k.as_str()));
        is_server.then(|| format!("app-flatpak-{k}.scope"))
    };
    Some(server_of().unwrap_or_else(|| unit.to_string()))
}

/// The service manager's id of the start of the unit `unit`, 32 hex digits. A person's own manager keeps
/// it as a link beside its units, `invocation:UNIT`, for as long as the unit is started. (On the unit's
/// control group only the system's manager writes it.) None: none that is started.
pub fn start_of(unit: &str, places: &Places) -> Option<String> {
    let id = std::fs::read_link(places.starts.join(format!("invocation:{unit}"))).ok()?.into_os_string().into_string().ok()?;
    (id.len() == 32 && id.bytes().all(|b| b.is_ascii_hexdigit())).then_some(id)
}

/// The control group of who connects, whose number is `pid`, read when it does. The process is held
/// by a descriptor of the kernel's meanwhile: if it still runs after its number was used, the number
/// was its own.
pub fn group_as_it_comes(stream: &UnixStream, pid: libc::pid_t, places: &Places) -> Option<String> {
    places.group.clone().or_else(|| group_of(stream, pid))
}

fn group_of(stream: &UnixStream, pid: libc::pid_t) -> Option<String> {
    let process = process_of(stream)?;
    let mut text = String::new();
    std::fs::File::open(format!("/proc/{pid}/cgroup")).ok()?.take(MAX_GROUP as u64 + 1).read_to_string(&mut text).ok()?;
    let path = group_in(&text)?.to_string();
    still_runs(&process).then_some(path)
}

/// The control group in the text of `/proc/PID/cgroup`: its one line's, whole.
fn group_in(text: &str) -> Option<&str> {
    let path = text.strip_prefix("0::")?.strip_suffix('\n')?;
    (text.len() <= MAX_GROUP && !path.contains('\n')).then_some(path)
}

/// The kernel's descriptor of the process that connected.
pub fn process_of(stream: &UnixStream) -> Option<OwnedFd> {
    let mut fd: libc::c_int = -1;
    let mut len = std::mem::size_of::<libc::c_int>() as libc::socklen_t;
    // SAFETY: reads one int into a value of its size.
    let r = unsafe { libc::getsockopt(stream.as_raw_fd(), libc::SOL_SOCKET, SO_PEERPIDFD, (&raw mut fd).cast(), &mut len) };
    // SAFETY: a new descriptor, given to us.
    (r == 0 && fd >= 0).then(|| unsafe { OwnedFd::from_raw_fd(fd) })
}

/// (Such a descriptor is readable once its process has ended.)
pub fn still_runs(process: &OwnedFd) -> bool {
    let mut ask = libc::pollfd { fd: process.as_raw_fd(), events: libc::POLLIN, revents: 0 };
    // SAFETY: one pollfd of ours, and no wait.
    unsafe { libc::poll(&mut ask, 1, 0) == 0 }
}

/// What a piece says back on its feed (feed.rs).
#[derive(Debug, PartialEq, serde::Deserialize)]
#[serde(untagged)]
pub enum Say {
    /// `{"awake":"stop","id":"…"}`, `{"awake":"allow","id":"…"}`.
    App(SayApp),
    /// `{"awake":"hold","seconds":3600}`: the person's own hour; 0 ends it.
    Hour(SayHour),
}

#[derive(Debug, PartialEq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SayApp {
    awake: Word,
    id: String,
}

#[derive(Debug, PartialEq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SayHour {
    #[serde(rename = "awake")]
    _hold: Hold,
    seconds: u64,
}

#[derive(Debug, PartialEq, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Word {
    Stop,
    Allow,
}

#[derive(Debug, PartialEq, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
enum Hold {
    Hold,
}

impl IdleInhibitHandler for Comp {
    fn inhibit(&mut self, surface: WlSurface) {
        *self.awake.asked.entry(surface.id()).or_default() += 1;
        if self.awake.keepers.contains_key(&surface.id()) {
            return;
        }
        let Some(who) = self.who_asks(&surface) else { return };
        if let Who::App(id) = &who {
            let asking = self.awake.keepers.values().filter(|k| **k == who).count();
            if asking >= MAX_PER_APP {
                if first_time_told(&surface) {
                    tracing::warn!("app {id}: {MAX_PER_APP} of its surfaces ask to keep the screen on: one more is not counted");
                }
                return;
            }
        }
        self.awake.keepers.insert(surface.id(), who);
        self.schedule_redraw();
    }

    fn uninhibit(&mut self, surface: WlSurface) {
        // (None: the surface went first.)
        let Some(n) = self.awake.asked.get_mut(&surface.id()) else { return };
        *n -= 1;
        if *n == 0 {
            self.keeper_gone(&surface);
        }
    }
}

struct AskGlobal;
struct AskManager;
struct Ask;

impl GlobalDispatch2<RougeAwakeManagerV1, Comp> for AskGlobal {
    fn bind(&self, _: &mut Comp, _: &DisplayHandle, _: &Client, res: New<RougeAwakeManagerV1>, init: &mut DataInit<'_, Comp>) {
        init.init(res, AskManager);
    }
}

impl Dispatch2<RougeAwakeManagerV1, Comp> for AskManager {
    fn request(&self, state: &mut Comp, client: &Client, _: &RougeAwakeManagerV1, req: mgr::Request, _: &DisplayHandle, init: &mut DataInit<'_, Comp>) {
        match req {
            mgr::Request::Destroy => {}
            mgr::Request::Ask { id, app } => {
                let object = init.init(id, Ask);
                let client = client.id();
                if !is_app_id(&app) || state.awake.asks.values().filter(|(of, _)| *of == client).count() >= MAX_ASKS {
                    return;
                }
                state.awake.asks.insert(object.id(), (client, app));
                state.schedule_redraw();
            }
        }
    }
}

impl Dispatch2<RougeAwakeAskV1, Comp> for Ask {
    fn request(&self, _: &mut Comp, _: &Client, _: &RougeAwakeAskV1, req: ask::Request, _: &DisplayHandle, _: &mut DataInit<'_, Comp>) {
        match req {
            ask::Request::Destroy => {}
        }
    }

    /// By its request, or with its client.
    fn destroyed(&self, state: &mut Comp, _: ClientId, object: &RougeAwakeAskV1) {
        if state.awake.asks.remove(&object.id()).is_some() {
            state.schedule_redraw();
        }
    }
}

/// Whether the log has not said yet that a request of this surface's client is
/// not counted: it says so once for each connection.
fn first_time_told(surface: &WlSurface) -> bool {
    surface.client().and_then(|c| c.get_data::<ClientState>().map(|d| !d.not_counted.swap(true, Ordering::Relaxed))).unwrap_or(false)
}

/// The app a program is, for all that is here: its sandbox's id, or its unit's.
pub fn id_of(client: &ClientState) -> Option<&str> {
    match (&client.app, &client.app_by_unit) {
        (Some(app), _) => app.id.as_deref().filter(|id| is_app_id(id)),
        (None, by_unit) => by_unit.as_deref(),
    }
}

/// Whether the client is in Flatpak's sandbox and `id` is the one the sandbox gave. A unit's name
/// says nothing here: a program in no sandbox may run in a unit of any name. An empty id is nobody's.
pub fn is_flatpak_app(client: &ClientState, id: &str) -> bool {
    !id.is_empty()
        && client.app.as_ref().is_some_and(|app| app.engine.as_deref() == Some(crate::translate::FLATPAK) && app.id.as_deref() == Some(id))
}

impl Comp {
    /// None: nobody the person could be told of.
    fn who_asks(&self, surface: &WlSurface) -> Option<Who> {
        let client = surface.client()?;
        let data = client.get_data::<ClientState>()?;
        if data.shell.is_some() {
            return Some(Who::Desktop);
        }
        let id = id_of(data);
        if id.is_none() && first_time_told(surface) {
            let peer = crate::clients::key_of(data).map(|k| k.to_string()).unwrap_or_default();
            tracing::info!("{peer} asks to keep the screen on: not counted, no installed app is known for it");
        }
        id.map(|id| Who::App(id.into()))
    }

    /// A surface is destroyed, or asks no longer. (Any surface, while the
    /// screen is kept on: the one that asks may have been under it.)
    pub fn keeper_gone(&mut self, surface: &WlSurface) {
        self.awake.asked.remove(&surface.id());
        if self.awake.keepers.remove(&surface.id()).is_some() || self.idle.is_kept_on() {
            self.schedule_redraw();
        }
    }

    /// Whether the desktop is where somebody can see it: not behind the lock or
    /// another session, nor with the screens dark (unused.rs) or all gone.
    /// Whatever the last frame showed then: there may be none after it.
    pub fn is_desktop_seen(&self) -> bool {
        !(self.is_behind() || self.desktop_is_covered() || self.unused.is_off() || self.screens.ids().all(|s| self.screens[s].is_dark))
    }

    /// Whether something on the screen keeps it on, looked at again: right
    /// after a frame pass, drawn or not, when the desktop goes out of sight, when
    /// the person stopped an app, and when they can do so no more, or again
    /// (feed.rs). Not in between: until the next pass, a surface that was
    /// hidden and is shown again still has its old answer.
    /// So a request, its end and a surface that goes only ask for a pass: one
    /// always comes while the desktop is in sight. (Not as the screens go dark:
    /// that waits until nothing keeps them on, or for the lock.)
    pub fn keep_awake_look(&mut self) {
        self.game_look();
        if self.awake.hour.is_some_and(|h| h.end <= since_boot()) {
            self.awake.hour = None;
            self.feed_awake();
        }
        if self.awake.keepers.is_empty() && self.awake.asks.is_empty() && self.awake.list.is_empty() && self.awake.hour.is_none() && self.game.on().is_none() && !self.idle.is_kept_on() {
            return;
        }
        let is_seen = self.is_desktop_seen();
        let (desktop, mut apps) = if is_seen { self.keepers_shown() } else { (false, Vec::new()) };
        // Somebody who plays with a pad alone does nothing that we see (game.rs).
        apps.extend(self.game.on().filter(|_| is_seen).map(str::to_string));
        let told = self.awake_is_told();
        let hour = self.awake.hour.is_some() && is_seen;
        let (on, list) = decide(desktop || hour, apps, told, |id| self.awake.stops.contains(id));
        if list != self.awake.list {
            self.awake.list = list;
            self.feed_awake();
        }
        self.idle_kept_on(on);
    }

    /// Who the last frame showed of those that ask, with a window's or a layer
    /// surface's popups and subsurfaces; a cursor's or a drag's picture never.
    /// An app that asks through the portal is shown with any of its windows'.
    fn keepers_shown(&self) -> (bool, Vec<String>) {
        let (mut desktop, mut apps) = (false, Vec::new());
        // On any of the screens.
        let is_seen = |s: &WlSurface, states: &SurfaceData| surface_primary_scanout_output(s, states).is_some_and(|on| self.space.outputs().any(|o| *o == on));
        let mut look = |s: &WlSurface, states: &SurfaceData| match self.awake.keepers.get(&s.id()) {
            // (An app that is paused shows nothing new.)
            Some(who) if is_seen(s, states) && !crate::paused::is_paused(s) => match who {
                Who::Desktop => desktop = true,
                Who::App(id) => apps.push(id.clone()),
            },
            _ => {}
        };
        for w in self.windows_in_sight() {
            w.with_surfaces(&mut look);
        }
        for screen in self.screens.ids() {
            for l in layer_map_for_output(&self.screens[screen].output).layers() {
                l.with_surfaces(&mut look);
            }
        }
        let asks: HashSet<&str> = self.awake.asks.values().map(|(_, app)| app.as_str()).collect();
        for w in self.windows_in_sight().filter(|_| !asks.is_empty()) {
            let Some(client) = w.toplevel().and_then(|t| t.wl_surface().client()) else { continue };
            let data = client.get_data::<ClientState>().filter(|d| !d.paused.load(Ordering::Relaxed));
            let Some(id) = data.and_then(id_of).filter(|id| asks.contains(id)) else { continue };
            let mut seen = false;
            w.with_surfaces(|s, states| seen |= is_seen(s, states));
            if seen {
                apps.push(id.into());
            }
        }
        (desktop, apps)
    }

    /// The person asked for the screen to stay on for a while, or takes that
    /// back (0). What was asked before is over.
    fn hold(&mut self, seconds: u64) {
        let of = Duration::from_secs(seconds).min(self.awake.most_held);
        self.awake.hour = None;
        if !of.is_zero() {
            let end = since_boot() + of;
            let until = (SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default() + of).as_millis() as u64;
            // A timer of an hour that is over, or was replaced, ends at its next look.
            let timer = self.handle.insert_source(Timer::from_duration(of.min(HOUR_LOOK)), move |_, _, state: &mut Comp| {
                if state.awake.hour.is_none_or(|h| h.end != end) {
                    return TimeoutAction::Drop;
                }
                let left = end.saturating_sub(since_boot());
                if left.is_zero() {
                    state.keep_awake_look();
                    return TimeoutAction::Drop;
                }
                TimeoutAction::ToDuration(left.min(HOUR_LOOK))
            });
            match timer {
                Ok(_) => self.awake.hour = Some(Hour { end, until }),
                // Without a timer there is no hour: nothing would end it.
                Err(e) => tracing::warn!("the screen cannot be held on for a while: no timer ({e})"),
            }
        }
        self.feed_awake();
    }

    /// The person stopped apps, or allows them again, on the piece that shows
    /// them. It only takes away what an app asked for, or gives that back. One
    /// that asks for nothing now, or has no connection (it may just have gone,
    /// and what the portal said of it is still to end), is not stopped: that
    /// would hold for its next start. One that is stopped may be allowed at any
    /// time.
    pub fn awake_said(&mut self, said: Vec<Say>) {
        // The last word on each.
        let (mut apps, mut hour) = (BTreeMap::new(), None);
        for s in said {
            match s {
                Say::App(s) => _ = apps.insert(s.id, s.awake),
                Say::Hour(s) => hour = Some(s.seconds),
            }
        }
        if let Some(seconds) = hour {
            self.hold(seconds);
        }
        for (id, word) in apps {
            match word {
                Word::Stop => {
                    if (self.awake.has_asked(&id) || self.game.on() == Some(id.as_str())) && !self.awake.stops.contains(&id) && !self.connected(|i| i == id).is_empty() {
                        tracing::info!("an app is stopped from keeping the screen on");
                        self.awake.stops.insert(id);
                    }
                }
                Word::Allow => {
                    if self.awake.stops.remove(&id) {
                        tracing::info!("an app may keep the screen on again");
                    }
                }
            }
        }
        self.keep_awake_look();
    }

    /// Programs went (`clients_left`). A stop ends with the last connection of
    /// its app.
    pub fn awake_left(&mut self) {
        if self.awake.stops.is_empty() {
            return;
        }
        let connected = self.connected(|id| self.awake.stops.contains(id));
        for _ in self.awake.stops.difference(&connected) {
            tracing::info!("a stopped app's last connection has gone, and it may keep the screen on when it runs again");
        }
        if connected.len() < self.awake.stops.len() {
            self.awake.stops = connected;
            self.keep_awake_look();
        }
    }

    /// Those of the apps meant that have a connection.
    pub fn connected(&self, is_meant: impl Fn(&str) -> bool) -> HashSet<String> {
        let handle = self.dh.backend_handle();
        let mut clients = Vec::new();
        handle.with_all_clients(|c| clients.push(c));
        let mut connected = HashSet::new();
        for client in clients {
            let Ok(data) = handle.get_client_data(client) else { continue };
            let Some(client) = data.downcast_ref::<ClientState>() else { continue };
            if !client.gone.load(Ordering::Relaxed)
                && let Some(id) = id_of(client).filter(|id| is_meant(id))
            {
                connected.insert(id.to_string());
            }
        }
        connected
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SLICE: &str = "/user.slice/user-1000.slice/user@1000.service/app.slice";

    #[test]
    fn the_portal_service_is_known_by_its_unit() {
        const MANAGER: &str = "/user.slice/user-1000.slice/user@1000.service";
        assert!(is_portal_unit(&format!("{MANAGER}/session.slice/rouge-portal.service")));
        for other in ["app.slice/rouge-portal.service", "session.slice/rouge-portal-notices.service", "session.slice/rouge-portal.service/child"] {
            assert!(!is_portal_unit(&format!("{MANAGER}/{other}")), "{other}");
        }
        assert!(!is_portal_unit("/system.slice/rouge-portal.service"));
        // What stands below a development environment's unit is not the person's own unit of that name.
        let engine = format!("{MANAGER}/app.slice/rouge-environments-engine@dev.service");
        for other in [format!("{engine}/libpod-1.scope/container"), format!("{engine}/user@1000.service/session.slice/rouge-portal.service")] {
            assert!(!is_portal_unit(&other), "{other}");
        }
    }

    #[test]
    fn a_start_is_what_the_persons_manager_keeps_beside_its_units() {
        let starts = std::env::temp_dir().join(format!("rouge-start-{}", std::process::id()));
        let places = Places { starts: starts.clone(), ..Places::default() };
        std::fs::create_dir_all(&starts).unwrap();
        let writes = |unit: &str, id: &str| {
            let link = starts.join(format!("invocation:{unit}"));
            _ = std::fs::remove_file(&link);
            std::os::unix::fs::symlink(id, link).unwrap();
        };
        const APPS: &str = "/user.slice/user-1000.slice/user@1000.service/app.slice";
        let read = |unit: &str| start_of(crate::paused::unit_of(&format!("{APPS}/{unit}"))?, &places);
        let id = "0123456789abcdef0123456789abcdef";
        assert_eq!(read("app-a@1.service"), None);
        writes("app-a@1.service", id);
        assert_eq!(read("app-a@1.service").as_deref(), Some(id));
        // A group below a unit has the unit's start, and a slice above it says nothing.
        assert_eq!(read("app-a@1.service/below").as_deref(), Some(id));
        assert_eq!(read("app-a.slice/app-a@1.service").as_deref(), Some(id));
        assert_eq!(read("app-a@2.service"), None);
        for bad in ["0123", "0123456789abcdef0123456789abcdeg", "0123456789abcdef0123456789abcdef0"] {
            writes("app-a@1.service", bad);
            assert_eq!(read("app-a@1.service"), None, "{bad}");
        }
        std::fs::remove_dir_all(starts).unwrap();
    }

    #[test]
    fn an_x_servers_copy_is_its_apps_scope() {
        let app = |engine: &str, id: &str, instance: Option<&str>| App { engine: Some(engine.into()), id: Some(id.into()), instance: instance.map(str::to_string), context: 1 };
        let game = app("org.flatpak", "org.example.A-Game", Some("7"));
        let scope = r"app-flatpak-org.example.A\x2dGame-7.scope";
        for server in [r"rouge-x11@org.example.A\x2dGame-7.service", r"rouge-x11-nocard@org.example.A\x2dGame-7.service"] {
            assert_eq!(copy_unit(Some(&game), Some(server)).as_deref(), Some(scope), "{server}");
            // Not through a context, another engine's, or one that says less: its own unit and no other's.
            for other in [None, Some(app("org.example.Box", "org.example.A-Game", Some("7"))), Some(app("org.flatpak", "org.example.A-Game", None))] {
                assert_eq!(copy_unit(other.as_ref(), Some(server)).as_deref(), Some(server), "{other:?}");
            }
        }
        // Another start's server, another app's, one not escaped, no service, and a unit of the app's.
        for unit in [
            r"rouge-x11@org.example.A\x2dGame-8.service", r"rouge-x11@org.example.A\x2dGame-77.service", "rouge-x11@org.example.Other-7.service",
            "rouge-x11@org.example.A-Game-7.service", r"rouge-x11@org.example.A\x2dGame-7.socket", r"rouge-x11-other@org.example.A\x2dGame-7.service", scope,
        ] {
            assert_eq!(copy_unit(Some(&game), Some(unit)).as_deref(), Some(unit), "{unit}");
        }
        assert_eq!(copy_unit(Some(&game), None), None);
    }

    #[test]
    fn a_unit_names_an_app_only_where_the_image_has_it() {
        let root = std::env::temp_dir().join(format!("rouge-apps-{}", std::process::id()));
        let (entries, declarations) = (root.join("entries"), root.join("declared"));
        let places = Places { entries: entries.clone(), declarations: declarations.clone(), ..Places::default() };
        std::fs::create_dir_all(&entries).unwrap();
        std::fs::write(entries.join("org.example.App.desktop"), "").unwrap();
        // An app, a piece of the desktop, one that does not say, and one that is broken.
        for (folder, text) in [
            ("app", r#"{"kit":{"id":"org.example.Declared","hasWindow":true}}"#),
            ("piece", r#"{"kit":{"id":"org.example.Piece","hasWindow":false}}"#),
            ("silent", r#"{"kit":{"id":"org.example.Silent"}}"#),
            ("broken", r#"{"kit":{"id":"org.example.Broken","hasWindow":true}"#),
        ] {
            std::fs::create_dir_all(declarations.join(folder)).unwrap();
            std::fs::write(declarations.join(folder).join("package.json"), text).unwrap();
        }
        let app = |id: &str, kind: &str| app_by_unit(&format!("{SLICE}/app-{id}@{kind}.service"), &places);
        for kind in ["63d8cdf2", "autostart"] {
            for id in ["org.example.App", "org.example.Declared"] {
                assert_eq!(app(id, kind).as_deref(), Some(id), "{kind}");
            }
            for id in ["org.example.Piece", "org.example.Silent", "org.example.Broken", "org.example.Bare"] {
                assert_eq!(app(id, kind), None, "{id}");
            }
        }
        // Read once: the same answer with the folder gone.
        std::fs::remove_dir_all(&declarations).unwrap();
        assert_eq!(app("org.example.Declared", "1").as_deref(), Some("org.example.Declared"));
        std::fs::remove_dir_all(root).unwrap();
    }

    /// The packages that the image installs under /usr/lib/rouge/apps: which are apps by this.
    #[test]
    fn no_piece_of_the_desktop_is_an_app() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let is_app = |package: &str| {
            let folder = std::env::temp_dir().join(format!("rouge-declared-{}-{}", std::process::id(), package.replace('/', "-")));
            std::fs::create_dir_all(folder.join("it")).unwrap();
            std::fs::copy(root.join(package).join("package.json"), folder.join("it/package.json")).unwrap();
            let apps = declared_apps(&folder);
            std::fs::remove_dir_all(folder).unwrap();
            !apps.is_empty()
        };
        for piece in ["desktop/apps/shell", "desktop/apps/lock", "desktop/apps/shell-painter", "desktop/apps/shell-background", "apps/onboarding", "kit/apps/dev-strip"] {
            assert!(!is_app(piece), "{piece}");
        }
        for app in ["apps/files", "apps/settings", "apps/task-manager", "kit/apps/demo", "kit/apps/prototypes/messages", "tools/tasks"] {
            assert!(is_app(app), "{app}");
        }
    }

    #[test]
    fn an_app_is_named_by_its_unit() {
        for (unit, id) in [
            ("app-com.rougeos.Files.service", "com.rougeos.Files"),
            ("app-org.example.App@autostart.service", "org.example.App"),
            ("app-org.example.App-1234.scope", "org.example.App"),
            ("app-shell-org.example.App-1234.scope", "org.example.App"),
            ("app-shell-org.example.App.service", "org.example.App"),
            (r"app-org.example.An\x2dApp-1234.scope", "org.example.An-App"),
            (r"app-my\x2dshell-org.example.App@7.service", "org.example.App"),
            ("app-org.example.App.service/a/b", "org.example.App"),
            ("app-org.example.App.slice/app-org.example.App-1.scope", "org.example.App"),
            // A terminal's tab: the terminal.
            ("app-org.example.Terminal.slice/tab-7.scope", "org.example.Terminal"),
            ("app-shell.slice/app-shell-org.example.Terminal.slice/tab-7.scope", "org.example.Terminal"),
            // Named by who is outermost, not by what it makes inside.
            ("app-org.example.App-1.scope/app-org.example.Other-1.scope", "org.example.App"),
        ] {
            assert_eq!(app_of_group(&format!("{SLICE}/{unit}")).as_deref(), Some(id), "{unit}");
        }
    }

    #[test]
    fn what_names_no_app_is_none() {
        for unit in [
            "", "app-.service", "app-files.service", "app-1234.scope", "app-org.example.App.scope", "org.example.App.service",
            "run-u12.service", "app-org..App.service", "app-org.example.App", r"app-org.example.\x2e\x2e.service",
            "vte-spawn-1.scope/app-org.example.App-1.scope", "app-org.example/App.service",
        ] {
            assert_eq!(app_of_group(&format!("{SLICE}/{unit}")), None, "{unit}");
        }
        // Not under `app.slice`: the session's own parts, a system unit, none.
        for path in ["/", "", "/system.slice/app-org.example.App.service", "/user.slice/user-1000.slice/user@1000.service/session.slice/app-org.example.App.service"] {
            assert_eq!(app_of_group(path), None, "{path}");
        }
        assert!(is_app_id(&format!("a.{}", "b".repeat(253))) && !is_app_id(&format!("a.{}", "b".repeat(254))));
    }

    #[test]
    fn an_empty_id_is_no_apps() {
        let of = |id: &str| {
            let app = crate::sandbox::App { engine: Some(crate::translate::FLATPAK.into()), id: Some(id.into()), instance: None, context: 1 };
            ClientState { app: Some(std::sync::Arc::new(app)), ..ClientState::default() }
        };
        assert!(is_flatpak_app(&of("org.example.Mail"), "org.example.Mail"));
        assert!(!is_flatpak_app(&of(""), ""));
    }

    #[test]
    fn a_group_is_read_from_one_whole_line() {
        assert_eq!(group_in("0::/a/b\n"), Some("/a/b"));
        let long = |n: usize| format!("0::/{}\n", "a".repeat(n - 5));
        assert_eq!(group_in(&long(MAX_GROUP)).map(str::len), Some(MAX_GROUP - 4));
        for none in ["", "0::/a", "1:cpu:/a\n0::/a\n", "0::/a\n1:cpu:/a\n", "0::/a\nb\n", "1:cpu:/a\n", &long(MAX_GROUP + 1)] {
            assert_eq!(group_in(none), None, "{none:.40}");
        }
    }

    #[test]
    fn the_group_is_that_of_who_connected() {
        // (The peer of a pair is this very process.)
        let (a, _b) = UnixStream::pair().unwrap();
        let own = std::fs::read_to_string("/proc/self/cgroup").unwrap();
        let own = group_in(&own).map(str::to_string);
        assert!(own.is_some(), "no control groups of version 2 alone here");
        assert_eq!(group_of(&a, std::process::id() as libc::pid_t), own);
        // (By its number, not whoever asks: no process has this one.)
        assert_eq!(group_of(&a, libc::pid_t::MAX), None);
        // One that has ended is nobody's group: its number may be another's.
        // The child connects and ends; its number stays until it is waited for.
        let path = std::env::temp_dir().join(format!("awake-peer-{}", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let listener = std::os::unix::net::UnixListener::bind(&path).unwrap();
        let mut child = std::process::Command::new("python3")
            .args(["-I", "-c", "import socket, sys; socket.socket(socket.AF_UNIX).connect(sys.argv[1])"])
            .arg(&path)
            .spawn()
            .unwrap();
        let (stream, _) = listener.accept().unwrap();
        let process = process_of(&stream).expect("the kernel gives the peer's descriptor");
        let end = std::time::Instant::now() + std::time::Duration::from_secs(20);
        while still_runs(&process) && std::time::Instant::now() < end {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert_eq!(group_of(&stream, child.id() as libc::pid_t), None);
        child.wait().unwrap();
        std::fs::remove_file(&path).unwrap();
    }

    #[test]
    fn an_app_counts_while_it_is_told_of_and_not_stopped() {
        let apps = || ["org.b.B".to_string(), "org.a.A".to_string(), "org.b.B".to_string()];
        let listed = |l: &[(&str, bool)]| l.iter().map(|(i, s)| (i.to_string(), *s)).collect::<Vec<_>>();
        let none: [String; 0] = [];
        assert_eq!(decide(false, apps(), true, |_| false), (true, listed(&[("org.a.A", false), ("org.b.B", false)])));
        assert_eq!(decide(false, apps(), true, |id| id == "org.a.A"), (true, listed(&[("org.a.A", true), ("org.b.B", false)])));
        // All stopped: they are still in the list, to be allowed again.
        assert_eq!(decide(false, apps(), true, |_| true), (false, listed(&[("org.a.A", true), ("org.b.B", true)])));
        // Nobody to show it: no app counts, the desktop's own do.
        assert_eq!(decide(false, apps(), false, |_| false), (false, vec![]));
        assert_eq!(decide(true, apps(), false, |_| false), (true, vec![]));
        assert_eq!(decide(true, none.clone(), true, |_| false), (true, vec![]));
        assert_eq!(decide(false, none, true, |_| false), (false, vec![]));
    }

    #[test]
    fn there_is_an_end_to_the_list_and_who_is_past_it_does_not_count() {
        let apps = |count: usize| (0..count).map(|n| format!("org.a.A{n:04}"));
        let (is_on, list) = decide(false, apps(1000), true, |_| false);
        assert!(is_on && list.len() == MOST_LISTED);
        // All in the list are stopped, and the one behind them is not.
        let (is_on, list) = decide(false, apps(MOST_LISTED + 1), true, |id| id != format!("org.a.A{MOST_LISTED:04}"));
        assert!(!is_on && list.len() == MOST_LISTED && list.iter().all(|(_, stopped)| *stopped));
    }

    #[test]
    fn a_line_says_stop_or_allow_and_one_id_or_holds_for_a_while() {
        let say = |s: &str| serde_json::from_str::<Say>(s).ok();
        let app = |awake, id: &str| Some(Say::App(SayApp { awake, id: id.into() }));
        assert_eq!(say(r#"{"awake":"stop","id":"org.a.A"}"#), app(Word::Stop, "org.a.A"));
        assert_eq!(say(r#"{"id":"org.a.A","awake":"allow"}"#), app(Word::Allow, "org.a.A"));
        let hour = |seconds| Some(Say::Hour(SayHour { _hold: Hold::Hold, seconds }));
        assert_eq!(say(r#"{"awake":"hold","seconds":3600}"#), hour(3600));
        assert_eq!(say(r#"{"awake":"hold","seconds":0}"#), hour(0));
        for bad in [
            "", "x", "{}", "[]", "null", r#"{"awake":"stop"}"#, r#"{"id":"org.a.A"}"#, r#"{"awake":"Stop","id":"a.b"}"#,
            r#"{"awake":"on","id":"a.b"}"#, r#"{"awake":true,"id":"a.b"}"#, r#"{"awake":"stop","id":7}"#, r#"{"awake":"stop","id":["a.b"]}"#,
            r#"{"awake":"hold"}"#, r#"{"awake":"hold","seconds":-1}"#, r#"{"awake":"hold","seconds":1.5}"#, r#"{"awake":"hold","seconds":1,"id":"a.b"}"#,
            r#"{"awake":"stop","seconds":1}"#, r#"{"awake":"stop","id":"a.b","more":1}"#, r#"{"awake":"stop","id":"a.b","id":"c.d"}"#, r#"{"awake":"stop","id":"a.b"} x"#,
        ] {
            assert_eq!(say(bad), None, "{bad}");
        }
    }
}
