//! The person's apps, for a piece of the shell that shows how each one is
//! (T662; kit/docs/proposals/app-states.md): which have windows, which do not
//! answer, which are opening. That piece's file says `apps = yes`, and nobody
//! else is told (feed.rs).
//!
//! - **Who is one app** is never a program's own word: the id that its sandbox
//!   or its unit gave it, as awake.rs has it. What is in no app's unit is a
//!   program by itself, one for each process, and so is one whose windows all
//!   say that they are another app than their unit's: a copy started in a
//!   terminal is not the terminal. (An app in a sandbox is that app, whatever
//!   its windows say.)
//! - **An app is opening** from a launch until a window of its shows. A launch
//!   is a good token (activation.rs) that names the app it is for
//!   (`xdg_activation_token_v1.set_app_id`). It ends too as a window that took
//!   the token shows, and after `LATE`; but if a window was made by then and
//!   has not shown, the app takes long to open, until it does or that window
//!   goes. An app with a window is never opening. A token of an app in a
//!   sandbox names nobody.
//! - **An app is asked whether it answers** (`Comp::ping`) at a launch that
//!   names it, and when the piece says so: at a press on its icon or its menu,
//!   and once a second while a list of the apps is open. The compositor has no
//!   timer of its own for it. An app with windows is asked through those that
//!   have one; one with none through all its connections, but for one that
//!   only opens: it has made a window that never showed, or came less than
//!   `LATE` ago. A connection that never asked for `xdg_wm_base` cannot be.
//! - **An end** (`Comp::program_end`): the piece may have a program by itself
//!   ended, and no app: those go through the person's service manager. The
//!   signal goes through the kernel's descriptor of the process, taken as it
//!   connected, so never to another that has its number since. It is told to
//!   stop, and killed `KILL_AFTER` later if it still runs. The piece could do
//!   as much itself, as could any program outside a sandbox.

use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    os::fd::{AsRawFd, OwnedFd},
    rc::Rc,
    time::{Duration, Instant},
};

use smithay::{
    desktop::Window,
    reexports::{
        calloop::timer::{TimeoutAction, Timer},
        wayland_server::{Resource, backend::ClientId, protocol::wl_surface::WlSurface},
    },
    wayland::shell::xdg::ShellClient,
};

use crate::{
    awake,
    feed::claims,
    state::{ClientState, Comp, WinData},
};

/// How long an app may be opening before it takes long, and for how long one
/// that has just connected is not asked.
pub const LATE: Duration = Duration::from_secs(10);
/// How long a program that is ended has from the word to the kill.
const KILL_AFTER: Duration = Duration::from_secs(2);
/// The launches known at once.
const LAUNCHES: usize = 64;
/// The programs by themselves that the piece is told of, the oldest first.
/// (Of apps there are no more than are installed.)
const PROGRAMS: usize = 64;
/// The binds of `xdg_wm_base` kept of one client, to ask it through.
const BINDS: usize = 4;

/// Who a program is, for the person.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Which {
    /// By its id.
    App(String),
    /// By its process's number here (`clients::Peer`), no process id.
    Program(u64),
}

/// A launch that named its app, until that shows.
struct Launch {
    id: String,
    since: Duration,
    is_late: bool,
    /// The token was one of the shell's pieces.
    is_shells: bool,
    /// The last window that took such a token, not shown by then.
    taken_by: Option<WlSurface>,
}

pub struct Apps {
    launches: Vec<Launch>,
    /// Whose bind is being made: the library does not hand that on.
    pub binds: Option<ClientId>,
    shells: HashMap<ClientId, Vec<Rc<ShellClient>>>,
    /// `LATE`, or the check's (main.rs).
    pub late: Duration,
}

impl Default for Apps {
    fn default() -> Self {
        Apps { launches: Vec::new(), binds: None, shells: HashMap::new(), late: LATE }
    }
}

/// A connection, as far as its app goes.
#[derive(Clone, Debug)]
struct Member<C> {
    client: C,
    /// Its process's number here.
    number: u64,
    /// The app that its sandbox or its unit names, and whether it is a sandbox.
    id: Option<String>,
    is_sandboxed: bool,
    /// What each of its shown windows says it is.
    says: Vec<String>,
    /// A window of its has never shown.
    is_opening: bool,
    is_new: bool,
    is_stuck: bool,
}

/// An app, or a program by itself.
#[derive(Debug, PartialEq)]
struct Row<C> {
    windows: usize,
    answers: bool,
    /// Who is asked whether it answers.
    ask: Vec<C>,
}

/// Who each of them is.
fn which<C>(members: &[Member<C>]) -> Vec<Which> {
    // By process: whether one of its windows says that it is the unit's app.
    let mut own: HashMap<u64, bool> = HashMap::new();
    for m in members.iter().filter(|m| !m.is_sandboxed) {
        for s in m.says.iter().filter(|s| !s.is_empty()) {
            *own.entry(m.number).or_default() |= m.id.as_ref() == Some(s);
        }
    }
    let of = |m: &Member<C>| match &m.id {
        Some(id) if m.is_sandboxed || own.get(&m.number) != Some(&false) => Which::App(id.clone()),
        _ => Which::Program(m.number),
    };
    members.iter().map(of).collect()
}

fn rows<C: Clone>(members: &[Member<C>], who: &[Which]) -> BTreeMap<Which, Row<C>> {
    let mut of: BTreeMap<&Which, Vec<&Member<C>>> = BTreeMap::new();
    for (m, w) in members.iter().zip(who) {
        of.entry(w).or_default().push(m);
    }
    let row = |its: Vec<&Member<C>>| {
        let windows = its.iter().map(|m| m.says.len()).sum();
        let judged = || its.iter().filter(|m| windows == 0 || !m.says.is_empty());
        Row {
            windows,
            answers: !judged().any(|m| m.is_stuck),
            ask: judged().filter(|m| windows > 0 || !(m.is_opening || m.is_new)).map(|m| m.client.clone()).collect(),
        }
    };
    of.into_iter().map(|(w, its)| (w.clone(), row(its))).collect()
}

/// Whether one more launch can be known.
#[derive(Debug, PartialEq)]
enum Room {
    There,
    /// Once this one has gone.
    After(usize),
    None,
}

/// Of `launches`, the oldest first, each a piece of the shell's or not: which
/// gives way to one more. None of the shell's does to another's.
fn gives_way(launches: &[bool], is_shells: bool) -> Room {
    if launches.len() < LAUNCHES {
        return Room::There;
    }
    launches.iter().position(|of_shell| is_shells || !of_shell).map_or(Room::None, Room::After)
}

/// What the piece says back on its feed (feed.rs), one line each:
/// `{"apps":"ask"}`, `{"apps":"ask","id":"…"}`, `{"apps":"end","program":3}`.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, serde::Deserialize)]
#[serde(try_from = "Line")]
pub enum Say {
    /// Whether that app answers; None: everyone in the list.
    Ask(Option<String>),
    End(u64),
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Line {
    apps: Word,
    id: Option<String>,
    program: Option<u64>,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "lowercase")]
enum Word {
    Ask,
    End,
}

impl TryFrom<Line> for Say {
    type Error = &'static str;

    fn try_from(l: Line) -> Result<Self, Self::Error> {
        match (l.apps, l.id, l.program) {
            (Word::Ask, id, None) => Ok(Say::Ask(id)),
            (Word::End, None, Some(program)) => Ok(Say::End(program)),
            _ => Err("not a word on apps"),
        }
    }
}

/// The machine's time without its sleep, which is Node's `process.hrtime`.
fn now() -> Duration {
    let mut t = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    // SAFETY: writes one timespec into a value of its size. The clock exists
    // on every Linux.
    unsafe { libc::clock_gettime(libc::CLOCK_MONOTONIC, &mut t) };
    Duration::new(t.tv_sec as u64, t.tv_nsec as u32)
}

fn signal(process: &OwnedFd, signal: libc::c_int) -> std::io::Result<()> {
    let info = std::ptr::null::<libc::siginfo_t>();
    // SAFETY: a descriptor of ours, a signal's number, no information and no flags.
    let r = unsafe { libc::syscall(libc::SYS_pidfd_send_signal, process.as_raw_fd(), signal, info, 0) };
    if r == 0 { Ok(()) } else { Err(std::io::Error::last_os_error()) }
}

/// Whether a window has never shown.
fn never_shown(w: &Window) -> bool {
    w.user_data().get::<std::cell::RefCell<WinData>>().is_some_and(|d| !d.borrow().shown)
}

/// Everyone as they are now.
struct Seen {
    of: HashMap<ClientId, Which>,
    rows: BTreeMap<Which, Row<ClientId>>,
}

impl Seen {
    /// Those that the piece is told of: every app, and the programs with a window.
    fn listed(&self) -> impl Iterator<Item = (&Which, &Row<ClientId>)> {
        let is_program = |w: &Which| matches!(w, Which::Program(_));
        let apps = self.rows.iter().filter(move |(w, _)| !is_program(w));
        apps.chain(self.rows.iter().filter(move |(w, r)| is_program(w) && r.windows > 0).take(PROGRAMS))
    }

    fn windows_of(&self, id: &str) -> usize {
        self.rows.get(&Which::App(id.to_string())).map_or(0, |r| r.windows)
    }
}

/// What the piece's state line holds of it.
pub struct Told {
    pub apps: serde_json::Value,
    pub programs: serde_json::Value,
    /// Who has the focus.
    pub focus: Option<Which>,
}

impl Comp {
    fn seen(&self) -> Seen {
        let mut says: HashMap<ClientId, Vec<String>> = HashMap::new();
        for s in self.space.elements().filter_map(|w| w.toplevel()).map(|t| t.wl_surface()) {
            if let Some(c) = s.client() {
                says.entry(c.id()).or_default().push(claims(s).0);
            }
        }
        let opening: Vec<ClientId> = self.unmapped.iter().filter(|w| never_shown(w)).filter_map(|w| Some(w.toplevel()?.wl_surface().client()?.id())).collect();
        let handle = self.dh.backend_handle();
        let mut clients = Vec::new();
        handle.with_all_clients(|c| clients.push(c));
        let member = |client: ClientId| {
            let data = handle.get_client_data(client.clone()).ok()?;
            let c = data.downcast_ref::<ClientState>()?;
            // (A piece of the shell is nobody's app, and has no peer.)
            let number = c.peer.as_ref().filter(|_| !c.gone.load(std::sync::atomic::Ordering::Relaxed))?.number;
            Some(Member {
                number,
                id: awake::id_of(c).map(str::to_string),
                is_sandboxed: c.app.is_some(),
                says: says.remove(&client).unwrap_or_default(),
                is_opening: opening.contains(&client),
                is_new: c.process.is_some_and(|p| p.connected_within(self.apps.late)),
                is_stuck: self.client_stuck(&client),
                client,
            })
        };
        let members: Vec<_> = clients.into_iter().filter_map(member).collect();
        let who = which(&members);
        let rows = rows(&members, &who);
        Seen { of: members.into_iter().map(|m| m.client).zip(who).collect(), rows }
    }

    /// For the state line of the piece that shows the apps.
    pub fn apps_told(&self, focus: Option<&WlSurface>) -> Told {
        let seen = self.seen();
        let who = |s: &WlSurface| s.client().and_then(|c| seen.of.get(&c.id()));
        let (mut apps, mut programs) = (BTreeMap::new(), Vec::new());
        for (w, r) in seen.listed() {
            match w {
                Which::App(id) => {
                    apps.insert(id.clone(), serde_json::json!({"id": id, "windows": r.windows, "answers": r.answers}));
                }
                Which::Program(n) => {
                    let mut its = self.space.elements().rev().filter_map(|x| x.toplevel()).map(|t| t.wl_surface());
                    let (app_id, title) = its.find(|s| who(s) == Some(w)).map(claims).unwrap_or_default();
                    programs.push(serde_json::json!({"program": n, "app_id": app_id, "title": title, "windows": r.windows, "answers": r.answers}));
                }
            }
        }
        for l in &self.apps.launches {
            let app = apps.entry(l.id.clone()).or_insert_with(|| serde_json::json!({"id": l.id, "windows": 0, "answers": true}));
            app["opening"] = serde_json::json!({"since": l.since.as_millis() as u64, "late": l.is_late});
        }
        Told { apps: apps.into_values().collect(), programs: programs.into(), focus: focus.and_then(who).cloned() }
    }

    /// Whether a title of that surface's client is one that the piece is told.
    pub fn is_by_itself(&self, s: &WlSurface) -> bool {
        s.client().is_some_and(|c| matches!(self.seen().of.get(&c.id()), Some(Which::Program(_))))
    }

    /// What the piece said: a press on an app's icon or menu, its open list,
    /// or a Force Quit.
    pub fn apps_said(&mut self, said: BTreeSet<Say>) {
        for s in said {
            match s {
                Say::Ask(id) => self.apps_ask(id),
                Say::End(program) => self.program_end(program),
            }
        }
    }

    /// Asks an app whether it answers, or everyone in the list.
    fn apps_ask(&mut self, id: Option<String>) {
        let only = id.map(Which::App);
        let seen = self.seen();
        let asked: Vec<ClientId> = seen.listed().filter(|(w, _)| only.as_ref().is_none_or(|o| *w == o)).flat_map(|(_, r)| r.ask.clone()).collect();
        for client in asked {
            // Through a bind that it made a window with, if it has a window.
            let of_window = self.space.elements().find(|w| w.toplevel().and_then(|t| t.wl_surface().client()).is_some_and(|c| c.id() == client));
            let shell = match of_window.and_then(|w| w.toplevel()) {
                Some(t) => Some(Rc::new(t.client())),
                None => self.apps.shells.get(&client).and_then(|s| s.iter().rfind(|s| s.alive()).cloned()),
            };
            if let Some(shell) = shell {
                self.ping(client, shell);
            }
        }
    }

    /// A program bound `xdg_wm_base`: it can be asked from now on.
    pub fn app_bound(&mut self, shell: ShellClient) {
        let Some(client) = self.apps.binds.take() else { return };
        let its = self.apps.shells.entry(client).or_default();
        if its.len() >= BINDS {
            its.retain(|s| s.alive());
        }
        if its.len() < BINDS {
            its.push(Rc::new(shell));
        }
    }

    /// Ends a program by itself that the piece is told of.
    fn program_end(&mut self, number: u64) {
        let program = Which::Program(number);
        let seen = self.seen();
        if !seen.listed().any(|(w, _)| *w == program) {
            tracing::info!("program {number}: not ended, it is in the list no more");
            return;
        }
        let client = seen.of.into_iter().find(|(_, w)| *w == program).map(|(c, _)| c);
        let data = client.and_then(|c| self.dh.backend_handle().get_client_data(c).ok());
        let Some(peer) = data.as_ref().and_then(|d| d.downcast_ref::<ClientState>()).and_then(|c| c.peer.clone()) else { return };
        let name = peer.to_string();
        let Some(process) = peer.process.as_ref().and_then(|p| p.try_clone().ok()) else {
            tracing::warn!("{name}: cannot be ended, the kernel gave no descriptor of it");
            return;
        };
        if let Err(e) = signal(&process, libc::SIGTERM) {
            tracing::warn!("{name}: cannot be ended: {e}");
            return;
        }
        tracing::info!("{name}: told to stop, on the person's word");
        let kill = move |_: Instant, _: &mut (), _: &mut Comp| {
            if awake::still_runs(&process) {
                match signal(&process, libc::SIGKILL) {
                    Ok(()) => tracing::info!("{name}: killed, it did not stop within {} s", KILL_AFTER.as_secs()),
                    Err(e) => tracing::warn!("{name}: cannot be killed: {e}"),
                }
            }
            TimeoutAction::Drop
        };
        if let Err(e) = self.handle.insert_source(Timer::from_duration(KILL_AFTER), kill) {
            tracing::warn!("the time after which a program is killed could not be registered: {e}");
        }
    }

    /// A good token names the app that it is for. `is_shells`: a piece of the
    /// shell asked for it.
    pub fn launch_begins(&mut self, id: String, is_shells: bool) {
        if self.seen().windows_of(&id) == 0 {
            self.launch_opens(&id, is_shells);
        }
        self.apps_ask(Some(id));
    }

    fn launch_opens(&mut self, id: &str, is_shells: bool) {
        if let Some(l) = self.apps.launches.iter_mut().find(|l| l.id == id) {
            l.is_shells |= is_shells;
            return;
        }
        let of_shell: Vec<bool> = self.apps.launches.iter().map(|l| l.is_shells).collect();
        match gives_way(&of_shell, is_shells) {
            Room::There => {}
            Room::After(n) => _ = self.apps.launches.remove(n),
            Room::None => return,
        }
        let (since, name) = (now(), id.to_string());
        let look = move |_: Instant, _: &mut (), state: &mut Comp| {
            if let Some(l) = state.apps.launches.iter_mut().find(|l| l.id == name && l.since == since) {
                l.is_late = true;
                state.apps_look();
            }
            TimeoutAction::Drop
        };
        // (Without its end it is none.)
        if self.handle.insert_source(Timer::from_duration(self.apps.late), look).is_ok() {
            self.apps.launches.push(Launch { id: id.to_string(), since, is_late: false, is_shells, taken_by: None });
            self.feed_apps();
        }
    }

    /// A window took a token that names `id`.
    pub fn launch_taken(&mut self, id: &str, surface: &WlSurface) {
        let is_shown = self.space.elements().any(|w| w.toplevel().is_some_and(|t| t.wl_surface() == surface));
        let Some(n) = self.apps.launches.iter().position(|l| l.id == id) else { return };
        if is_shown {
            self.apps.launches.remove(n);
            self.feed_apps();
        } else {
            self.apps.launches[n].taken_by = Some(surface.clone());
        }
    }

    /// A window shows.
    pub fn app_shown(&mut self, window: &Window) {
        if let Some(s) = window.toplevel().map(|t| t.wl_surface().clone()).filter(|_| !self.apps.launches.is_empty()) {
            let who = s.client().and_then(|c| self.seen().of.remove(&c.id()));
            self.apps.launches.retain(|l| l.taken_by.as_ref() != Some(&s) && who != Some(Which::App(l.id.clone())));
        }
        self.feed_apps();
    }

    /// Something of an app went, or a launch has had its time: one that takes
    /// long does so only while a window waits to be shown.
    pub fn apps_look(&mut self) {
        if self.apps.launches.iter().any(|l| l.is_late) {
            let seen = self.seen();
            let waiting: Vec<&WlSurface> = self.unmapped.iter().filter(|w| never_shown(w)).filter_map(|w| Some(w.toplevel()?.wl_surface())).collect();
            let waits = |l: &Launch| {
                let is_its = |s: &WlSurface| s.client().and_then(|c| seen.of.get(&c.id())).is_some_and(|w| *w == Which::App(l.id.clone()));
                waiting.iter().any(|s| l.taken_by.as_ref() == Some(*s) || is_its(s))
            };
            self.apps.launches.retain(|l| !l.is_late || waits(l));
        }
        self.feed_apps();
    }

    /// Programs went.
    pub fn apps_left(&mut self) {
        let handle = self.dh.backend_handle();
        self.apps.shells.retain(|c, _| handle.get_client_data(c.clone()).is_ok());
        self.apps_look();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TERM: &str = "org.example.Term";
    const FILM: &str = "org.example.Film";

    /// A connection of process `number`, in the unit of `id`, whose windows say `says`.
    fn of(client: u32, number: u64, id: Option<&str>, says: &[&str]) -> Member<u32> {
        Member {
            client,
            number,
            id: id.map(str::to_string),
            is_sandboxed: false,
            says: says.iter().map(|s| s.to_string()).collect(),
            is_opening: false,
            is_new: false,
            is_stuck: false,
        }
    }

    fn app(id: &str) -> Which {
        Which::App(id.to_string())
    }

    #[test]
    fn a_program_is_the_app_of_its_unit_unless_its_windows_all_say_another() {
        for (id, says, who) in [
            (Some(TERM), &[TERM][..], app(TERM)),
            // It says nothing yet, or has no window.
            (Some(TERM), &[""], app(TERM)),
            (Some(TERM), &[], app(TERM)),
            (Some(TERM), &[FILM, TERM], app(TERM)),
            // Started in the terminal.
            (Some(TERM), &[FILM], Which::Program(7)),
            (Some(TERM), &["", "anything"], Which::Program(7)),
            // In no app's unit, whatever it says.
            (None, &[FILM], Which::Program(7)),
            (None, &[], Which::Program(7)),
        ] {
            assert_eq!(which(&[of(1, 7, id, says)]), [who], "{id:?} {says:?}");
        }
        // Judged by process, not by connection.
        assert_eq!(which(&[of(1, 7, Some(TERM), &[FILM]), of(2, 7, Some(TERM), &[TERM])]), [app(TERM), app(TERM)]);
        assert_eq!(which(&[of(1, 7, Some(TERM), &[FILM]), of(2, 7, Some(TERM), &[])]), [Which::Program(7), Which::Program(7)]);
        // In a sandbox it is that app.
        let boxed = Member { is_sandboxed: true, ..of(1, 7, Some(TERM), &[FILM]) };
        assert_eq!(which(&[boxed]), [app(TERM)]);
    }

    fn row(members: &[Member<u32>]) -> Row<u32> {
        let mut all = rows(members, &which(members));
        assert_eq!(all.len(), 1);
        all.pop_first().unwrap().1
    }

    #[test]
    fn an_app_answers_for_those_of_it_that_have_windows() {
        let window = of(1, 7, Some(TERM), &[TERM, TERM]);
        let stuck = |m: &Member<u32>| Member { is_stuck: true, ..m.clone() };
        let other = of(2, 8, Some(TERM), &[]);
        assert_eq!(row(&[window.clone(), other.clone()]), Row { windows: 2, answers: true, ask: vec![1] });
        // What runs in its unit unseen says nothing of it; another window does.
        assert!(row(&[window.clone(), stuck(&other)]).answers);
        assert_eq!(row(&[window.clone(), stuck(&of(2, 8, Some(TERM), &[TERM]))]), Row { windows: 3, answers: false, ask: vec![1, 2] });
        // With no window at all, each does.
        assert_eq!(row(&[of(1, 7, Some(TERM), &[]), stuck(&other)]), Row { windows: 0, answers: false, ask: vec![1, 2] });
    }

    #[test]
    fn who_only_opens_is_not_asked() {
        let none = of(1, 7, Some(FILM), &[]);
        assert!(row(&[Member { is_new: true, ..none.clone() }]).ask.is_empty());
        assert!(row(&[Member { is_opening: true, ..none.clone() }]).ask.is_empty());
        // Its second window may take its time.
        assert_eq!(row(&[Member { is_new: true, is_opening: true, ..of(1, 7, Some(FILM), &[FILM]) }]).ask, vec![1]);
    }

    #[test]
    fn a_launch_of_the_shells_gives_way_to_none_of_an_apps() {
        let mut all = vec![true, false, true, false];
        assert_eq!(gives_way(&all, false), Room::There);
        all.resize(LAUNCHES, true);
        assert_eq!(gives_way(&all, false), Room::After(1));
        assert_eq!(gives_way(&all, true), Room::After(0));
        assert_eq!(gives_way(&[true; LAUNCHES], false), Room::None);
    }

    #[test]
    fn the_piece_has_three_words() {
        let said = |line: &str| serde_json::from_str::<Say>(line).ok();
        assert_eq!(said(r#"{"apps":"ask"}"#), Some(Say::Ask(None)));
        assert_eq!(said(r#"{"apps":"ask","id":"org.example.Film"}"#), Some(Say::Ask(Some(FILM.into()))));
        assert_eq!(said(r#"{"apps":"end","program":3}"#), Some(Say::End(3)));
        for bad in [
            r#"{"apps":"end"}"#,
            r#"{"apps":"end","id":"org.example.Film"}"#,
            r#"{"apps":"end","id":"org.example.Film","program":3}"#,
            r#"{"apps":"end","program":-3}"#,
            r#"{"apps":"ask","program":3}"#,
            r#"{"apps":"ask","pid":3}"#,
            r#"{"apps":"kill","program":3}"#,
            r#"{"id":"org.example.Film"}"#,
        ] {
            assert_eq!(said(bad), None, "{bad}");
        }
    }

    #[test]
    fn a_signal_goes_to_the_process_that_the_descriptor_is_of() {
        use std::os::fd::FromRawFd;
        let mut child = std::process::Command::new("sleep").arg("60").spawn().unwrap();
        // SAFETY: the number of a child not waited for yet; a new descriptor, given to us.
        let process = unsafe { OwnedFd::from_raw_fd(libc::syscall(libc::SYS_pidfd_open, child.id(), 0) as libc::c_int) };
        assert!(awake::still_runs(&process));
        signal(&process, libc::SIGTERM).unwrap();
        use std::os::unix::process::ExitStatusExt;
        assert_eq!(child.wait().unwrap().signal(), Some(libc::SIGTERM));
        assert!(!awake::still_runs(&process));
        assert_eq!(signal(&process, libc::SIGTERM).unwrap_err().raw_os_error(), Some(libc::ESRCH));
    }
}
