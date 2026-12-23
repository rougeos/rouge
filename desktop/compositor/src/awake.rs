//! Keeping the screen on (T868, D241; README, "Keeping the screen on"): any
//! app may ask for it with a surface (`zwp_idle_inhibit_manager_v1`), and the
//! person sees which one does and can stop it.
//!
//! - **When a request counts**: while the last frame showed the surface, and
//!   while a piece that takes `awake = yes` can show the app and stop it
//!   (feed.rs). With no such piece no app keeps the screen on.
//! - **Who asks** is never the app's own word. In a sandbox it is the id the
//!   sandbox gave (sandbox.rs); outside one, the id in the name of the unit
//!   the process ran in when it connected (`unit_of`), if the image has an
//!   app of that id. So a program started in a terminal is the terminal.
//!   Anyone else is not counted. The shell's own pieces are the desktop:
//!   theirs count, and are not in the list.
//! - **What that name is worth** (D183): a sandboxed app cannot change it. A
//!   program the person runs outside a sandbox can put itself in a unit named
//!   after any app, and is then shown, and stopped, as that app.
//! - **A stop** goes by the id, for all of the app's windows, and ends when
//!   the person allows the app again or the app has quit: its last sandbox
//!   has ended and the units it ran in are gone. A window or a connection
//!   closed and opened again changes nothing, and what the app starts while
//!   it runs is stopped too.

use std::{
    collections::{BTreeMap, HashMap},
    io::Read,
    os::{
        fd::{AsRawFd, FromRawFd, OwnedFd},
        unix::{fs::MetadataExt, net::UnixStream},
    },
    path::{Path, PathBuf},
    sync::{Arc, atomic::Ordering},
};

use smithay::{
    desktop::{layer_map_for_output, utils::surface_primary_scanout_output},
    reexports::wayland_server::{DisplayHandle, Resource, backend::ObjectId, protocol::wl_surface::WlSurface},
    wayland::{
        compositor::SurfaceData,
        idle_inhibit::{IdleInhibitHandler, IdleInhibitManagerState},
    },
};

use crate::state::{ClientState, Comp};

/// The surfaces of one app that may ask at once; one more is not counted.
const MAX_PER_APP: usize = 64;
/// The longest `/proc/PID/cgroup` that is read; a real one has a few hundred
/// bytes.
const MAX_GROUP: u64 = 4096;
/// The longest app id.
const MAX_ID: usize = 255;
/// `getsockopt`'s name for the peer's descriptor (asm-generic/socket.h).
const SO_PEERPIDFD: libc::c_int = 77;

/// The unit a program ran in when it connected, if it is named after an app.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unit {
    id: String,
    /// Its control group, and that one's number, which no later one has.
    path: String,
    number: u64,
}

impl Unit {
    /// Whether it is there still, and not one made since with its name.
    fn runs(&self, groups: &Path) -> bool {
        group_number(groups, &self.path) == Some(self.number)
    }
}

/// Where units and apps are looked up. (Elsewhere in the check only.)
pub struct Places {
    pub groups: PathBuf,
    pub entries: PathBuf,
    /// The control group every program that connects is taken to be in.
    pub group: Option<String>,
}

impl Default for Places {
    fn default() -> Self {
        Places { groups: "/sys/fs/cgroup".into(), entries: "/usr/share/applications".into(), group: None }
    }
}

/// Who asks.
#[derive(Clone, Debug, PartialEq)]
enum Who {
    /// A piece of the shell.
    Desktop,
    /// By its id.
    App(String),
}

/// A surface that asks, and how many times it did.
struct Keeper {
    times: u32,
    who: Who,
}

/// An app in the list a piece is told: its id, and whether it is stopped.
type Listed = (String, bool);

pub struct Awake {
    _global: IdleInhibitManagerState,
    /// The surfaces that ask, of who is counted. The library says when an
    /// object goes by its client's request only: a surface that goes is
    /// forgotten by `keeper_gone`.
    keepers: HashMap<ObjectId, Keeper>,
    /// The apps the person stopped, each with the units it ran in.
    stops: HashMap<String, Vec<Arc<Unit>>>,
    /// As the piece is told it.
    list: Vec<Listed>,
    pub places: Places,
}

impl Awake {
    pub fn new(dh: &DisplayHandle) -> Self {
        Awake {
            _global: IdleInhibitManagerState::new::<Comp>(dh),
            keepers: HashMap::new(),
            stops: HashMap::new(),
            list: Vec::new(),
            places: Places::default(),
        }
    }

    /// The list, for the feed's state line.
    pub fn list(&self) -> serde_json::Value {
        self.list.iter().map(|(id, stopped)| serde_json::json!({"id": id, "stopped": stopped})).collect()
    }

    /// For the check: the surfaces that ask and are known, the apps stopped.
    pub fn report(&self) -> (usize, usize) {
        (self.keepers.len(), self.stops.len())
    }
}

/// What the last frame showed of who asks: a piece of the shell's, and the
/// apps. Whether the screen is kept on, and the list. `told`: a piece can
/// show the list and stop an app.
fn decide(desktop: bool, apps: impl IntoIterator<Item = String>, told: bool, is_stopped: impl Fn(&str) -> bool) -> (bool, Vec<Listed>) {
    if !told {
        return (desktop, Vec::new());
    }
    let apps: BTreeMap<String, bool> = apps.into_iter().map(|id| (is_stopped(&id), id)).map(|(s, id)| (id, s)).collect();
    (desktop || apps.values().any(|stopped| !stopped), apps.into_iter().collect())
}

/// An app's id: elements of letters, digits, `_` and `-`, two at the least,
/// with a dot between them.
fn is_app_id(id: &str) -> bool {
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
fn app_of_unit(unit: &str) -> Option<String> {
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

/// The unit of who connected, read when it connects. The process is held by a
/// descriptor of the kernel's meanwhile: if it still runs after its number
/// was used, the number was its own.
pub fn unit_of(stream: &UnixStream, pid: libc::pid_t, places: &Places) -> Option<Arc<Unit>> {
    let path = places.group.clone().or_else(|| group_of(stream, pid))?;
    let id = app_of_group(&path)?;
    let number = group_number(&places.groups, &path)?;
    Some(Arc::new(Unit { id, path, number }))
}

/// The control group of who connected, whose number is `pid`.
fn group_of(stream: &UnixStream, pid: libc::pid_t) -> Option<String> {
    let process = process_of(stream)?;
    let mut text = String::new();
    std::fs::File::open(format!("/proc/{pid}/cgroup")).ok()?.take(MAX_GROUP).read_to_string(&mut text).ok()?;
    let path = text.lines().find_map(|l| l.strip_prefix("0::"))?.to_string();
    still_runs(&process).then_some(path)
}

fn group_number(groups: &Path, path: &str) -> Option<u64> {
    // (No `..` is in a path of the kernel's; one would lead out of `groups`.)
    let path = Path::new(path.strip_prefix('/')?);
    let is_plain = path.components().all(|c| matches!(c, std::path::Component::Normal(_)));
    is_plain.then(|| std::fs::metadata(groups.join(path)).ok())?.map(|m| m.ino())
}

/// The kernel's descriptor of the process that connected.
fn process_of(stream: &UnixStream) -> Option<OwnedFd> {
    let mut fd: libc::c_int = -1;
    let mut len = std::mem::size_of::<libc::c_int>() as libc::socklen_t;
    // SAFETY: reads one int into a value of its size.
    let r = unsafe { libc::getsockopt(stream.as_raw_fd(), libc::SOL_SOCKET, SO_PEERPIDFD, (&raw mut fd).cast(), &mut len) };
    // SAFETY: a new descriptor, given to us.
    (r == 0 && fd >= 0).then(|| unsafe { OwnedFd::from_raw_fd(fd) })
}

/// (Such a descriptor is readable once its process has ended.)
fn still_runs(process: &OwnedFd) -> bool {
    let mut ask = libc::pollfd { fd: process.as_raw_fd(), events: libc::POLLIN, revents: 0 };
    // SAFETY: one pollfd of ours, and no wait.
    unsafe { libc::poll(&mut ask, 1, 0) == 0 }
}

/// What a piece says back on its feed (feed.rs).
#[derive(Debug, PartialEq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Say {
    awake: Word,
    id: String,
}

#[derive(Debug, PartialEq, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
enum Word {
    Stop,
    Allow,
}

impl IdleInhibitHandler for Comp {
    fn inhibit(&mut self, surface: WlSurface) {
        if let Some(k) = self.awake.keepers.get_mut(&surface.id()) {
            k.times = k.times.saturating_add(1);
            return;
        }
        let Some(who) = self.who_asks(&surface) else { return };
        if let Who::App(id) = &who {
            let asking = self.awake.keepers.values().filter(|k| k.who == who).count();
            if asking >= MAX_PER_APP {
                if first_time_told(&surface) {
                    tracing::warn!("app {id}: {MAX_PER_APP} of its surfaces ask to keep the screen on: one more is not counted");
                }
                return;
            }
        }
        self.awake.keepers.insert(surface.id(), Keeper { times: 1, who });
        self.schedule_redraw();
    }

    fn uninhibit(&mut self, surface: WlSurface) {
        // (None: not counted, or the surface went first.)
        let Some(k) = self.awake.keepers.get_mut(&surface.id()) else { return };
        k.times -= 1;
        if k.times == 0 {
            self.keeper_gone(&surface);
        }
    }
}

/// Whether the log has not said yet that a request of this surface's client is
/// not counted: it says so once for each connection.
fn first_time_told(surface: &WlSurface) -> bool {
    surface.client().and_then(|c| c.get_data::<ClientState>().map(|d| !d.not_counted.swap(true, Ordering::Relaxed))).unwrap_or(false)
}

impl Comp {
    /// None: nobody the person could be told of.
    fn who_asks(&self, surface: &WlSurface) -> Option<Who> {
        let client = surface.client()?;
        let data = client.get_data::<ClientState>()?;
        if data.shell.is_some() {
            return Some(Who::Desktop);
        }
        let id = match (&data.app, &data.unit) {
            (Some(app), _) => app.id.as_ref().filter(|id| is_app_id(id)),
            (None, Some(unit)) => Some(&unit.id).filter(|id| self.awake.places.entries.join(format!("{id}.desktop")).is_file()),
            (None, None) => None,
        };
        if id.is_none() && first_time_told(surface) {
            let peer = crate::clients::key_of(data).map(|k| k.to_string()).unwrap_or_default();
            tracing::info!("{peer} asks to keep the screen on: not counted, no installed app is known for it");
        }
        id.cloned().map(Who::App)
    }

    /// A surface is destroyed, or asks no longer. (Any surface, while the
    /// screen is kept on: the one that asks may have been under it.)
    pub fn keeper_gone(&mut self, surface: &WlSurface) {
        if self.awake.keepers.remove(&surface.id()).is_some() || self.idle.is_kept_on() {
            self.schedule_redraw();
        }
    }

    /// Whether something on the screen keeps it on, looked at again: right
    /// after a frame pass, drawn or not, when the screen is given back, and
    /// when the person stopped an app. Not in between: until the next pass, a
    /// surface that was hidden and is shown again still has its old answer.
    /// So a request, its end and a surface that goes only ask for a pass.
    pub fn keep_awake_look(&mut self) {
        if self.awake.keepers.is_empty() && self.awake.list.is_empty() && !self.idle.is_kept_on() {
            return;
        }
        let (desktop, apps) = if self.backend.is_active() { self.keepers_shown() } else { (false, Vec::new()) };
        let told = self.awake_is_told();
        let (on, list) = decide(desktop, apps, told, |id| self.awake.stops.contains_key(id));
        if list != self.awake.list {
            self.awake.list = list;
            self.feed_awake();
        }
        self.idle_kept_on(on);
    }

    /// Who the last frame showed of those that ask, with a window's or a layer
    /// surface's popups and subsurfaces; a cursor's or a drag's picture never.
    fn keepers_shown(&self) -> (bool, Vec<String>) {
        let (mut desktop, mut apps) = (false, Vec::new());
        let mut look = |s: &WlSurface, states: &SurfaceData| {
            let Some(k) = self.awake.keepers.get(&s.id()) else { return };
            if surface_primary_scanout_output(s, states).is_none_or(|o| o != self.output) {
                return;
            }
            match &k.who {
                Who::Desktop => desktop = true,
                Who::App(id) => apps.push(id.clone()),
            }
        };
        for w in self.space.elements() {
            w.with_surfaces(&mut look);
        }
        for l in layer_map_for_output(&self.output).layers() {
            l.with_surfaces(&mut look);
        }
        (desktop, apps)
    }

    /// The person stopped an app, or allows it again, on the piece that shows
    /// it. It only takes away what the app asked for, or gives that back. One
    /// that asks for nothing now is no fault: it may just have gone.
    pub fn awake_said(&mut self, say: Say) {
        let Say { awake, id } = say;
        match awake {
            Word::Stop => {
                let asks = self.awake.keepers.values().any(|k| matches!(&k.who, Who::App(i) if *i == id));
                if !asks || self.awake.stops.contains_key(&id) {
                    return;
                }
                tracing::info!("app {id}: stopped from keeping the screen on");
                let units = self.units_connected(&id);
                self.awake.stops.insert(id, units);
            }
            Word::Allow => {
                if self.awake.stops.remove(&id).is_none() {
                    return;
                }
                tracing::info!("app {id}: may keep the screen on again");
            }
        }
        self.keep_awake_look();
    }

    /// The units an app runs in, of those with a connection.
    fn units_connected(&self, id: &str) -> Vec<Arc<Unit>> {
        let handle = self.dh.backend_handle();
        let mut clients = Vec::new();
        handle.with_all_clients(|c| clients.push(c));
        let mut units: Vec<Arc<Unit>> = Vec::new();
        for client in clients {
            let Ok(data) = handle.get_client_data(client) else { continue };
            let Some(unit) = data.downcast_ref::<ClientState>().and_then(|d| d.unit.as_ref()) else { continue };
            if unit.id == id && !units.contains(unit) {
                units.push(unit.clone());
            }
        }
        units
    }

    /// A program connected from a unit: a stop of its app holds for it too,
    /// if the app has not quit since.
    pub fn awake_connected(&mut self, unit: &Arc<Unit>) {
        self.awake_ended(&unit.id);
        let groups = &self.awake.places.groups;
        if let Some(units) = self.awake.stops.get_mut(&unit.id)
            && !units.contains(unit)
        {
            units.retain(|u| u.runs(groups));
            units.push(unit.clone());
        }
    }

    /// Something an app ran in has ended: a stop does not outlive the app.
    pub fn awake_ended(&mut self, id: &str) {
        let Some(units) = self.awake.stops.get(id) else { return };
        if !self.contexts.has(id) && !units.iter().any(|u| u.runs(&self.awake.places.groups)) {
            self.awake.stops.remove(id);
            tracing::info!("app {id}: it has quit, and may keep the screen on when it runs again");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SLICE: &str = "/user.slice/user-1000.slice/user@1000.service/app.slice";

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
    fn a_group_made_again_is_another() {
        let groups = std::env::temp_dir().join(format!("awake-groups-{}", std::process::id()));
        let one = groups.join("app.slice/one");
        std::fs::create_dir_all(&one).unwrap();
        let number = |p: &str| group_number(&groups, p);
        let first = number("/app.slice/one");
        assert!(first.is_some());
        assert_eq!(first, number("/app.slice/one"));
        std::fs::rename(&one, groups.join("two")).unwrap();
        assert_eq!(number("/app.slice/one"), None);
        std::fs::create_dir(&one).unwrap();
        assert_ne!(number("/app.slice/one"), first);
        for out in ["/../x", "app.slice/one", "/app.slice/../two", "//etc"] {
            assert_eq!(number(out), None, "{out}");
        }
        std::fs::remove_dir_all(&groups).unwrap();
    }

    #[test]
    fn the_group_is_that_of_who_connected() {
        // (The peer of a pair is this very process.)
        let (a, _b) = UnixStream::pair().unwrap();
        let own = std::fs::read_to_string("/proc/self/cgroup").unwrap();
        let own = own.lines().find_map(|l| l.strip_prefix("0::")).map(str::to_string);
        assert!(own.is_some(), "no control groups of version 2 here");
        assert_eq!(group_of(&a, std::process::id() as libc::pid_t), own);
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
    fn a_line_says_stop_or_allow_and_one_id() {
        let say = |s: &str| serde_json::from_str::<Say>(s).ok();
        assert_eq!(say(r#"{"awake":"stop","id":"org.a.A"}"#), Some(Say { awake: Word::Stop, id: "org.a.A".into() }));
        assert_eq!(say(r#"{"id":"org.a.A","awake":"allow"}"#), Some(Say { awake: Word::Allow, id: "org.a.A".into() }));
        for bad in [
            "", "x", "{}", "[]", "null", r#"{"awake":"stop"}"#, r#"{"id":"org.a.A"}"#, r#"{"awake":"Stop","id":"a.b"}"#,
            r#"{"awake":"on","id":"a.b"}"#, r#"{"awake":true,"id":"a.b"}"#, r#"{"awake":"stop","id":7}"#, r#"{"awake":"stop","id":["a.b"]}"#,
            r#"{"awake":"stop","id":"a.b","more":1}"#, r#"{"awake":"stop","id":"a.b","id":"c.d"}"#, r#"{"awake":"stop","id":"a.b"} x"#,
        ] {
            assert_eq!(say(bad), None, "{bad}");
        }
    }
}
