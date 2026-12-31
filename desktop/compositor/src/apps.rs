//! The person's apps, for a piece of the shell that shows how each one is
//! (T662; kit/docs/proposals/app-states.md): which have windows, which do not
//! answer, which are opening. That piece's file says `apps = yes`, and nobody
//! else is told (feed.rs).
//!
//! - **Who is one app** is never a program's own word: the id that its sandbox
//!   or its unit gave it, as awake.rs has it. What is in no app's unit is a
//!   program by itself, one for each process, and so is one whose windows all
//!   say that they are another app than their unit's: a copy started in a
//!   terminal is not the terminal. An app in a sandbox is that app, whatever
//!   its windows say, and nobody is told of one that its sandbox gave no id.
//! - **An app is opening** from a launch until a window of its shows. A launch
//!   is a good token (activation.rs) that names the app it is for
//!   (`xdg_activation_token_v1.set_app_id`). It ends too as a window that took
//!   the token shows, and after `LATE`; but if a window made since it began has
//!   not shown by then, the app takes long to open, until it does or that
//!   window goes. One more launch gives it its time anew. If programs of the
//!   app came since and the last has gone, it ends a tenth of `LATE` later,
//!   unless one comes again: some programs look at the display once, from a
//!   connection or a process of its own, before they really start. An app with a
//!   window is never opening. A token of an app in a sandbox names nobody, nor
//!   does one for which it is not known yet, as it is made, whether the person
//!   asked for it (`activation::Unanswered`).
//! - **An app is asked whether it answers** (`Comp::ping`) at a launch that
//!   names it, and when the piece says so: at a press on its icon or its menu,
//!   and once a second while a list of the apps is open. The compositor has no
//!   timer of its own for it. An app with windows is asked through those that
//!   have one; one with none through all its connections, but for one that
//!   only opens: it came less than `LATE` ago, or has a window that never
//!   showed, made less than `LATE` ago or since a launch that still goes on.
//!   Who is not asked does not count, nor who destroyed what it was asked
//!   through (`xdg_wm_base`): it runs. With a window, an app answers if all
//!   that were asked do, and with none if one does.
//! - **An end** (`Comp::program_end`): the piece may have a program by itself
//!   ended, and no app: those go through the person's service manager. The
//!   signal goes through the kernel's descriptor of the process that opened the
//!   connection, taken then, so never to another that has its number since (nor
//!   to one that was handed the connection). It is told to stop, and killed
//!   `KILL_AFTER` later if it still runs. The piece could do as much itself, as
//!   could any program outside a sandbox.

use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet, HashMap},
    os::fd::{AsRawFd, OwnedFd},
    rc::Rc,
    time::{Duration, Instant},
};

use smithay::{
    desktop::Window,
    reexports::{
        calloop::{
            RegistrationToken,
            timer::{TimeoutAction, Timer},
        },
        wayland_server::{Resource, backend::ClientId, protocol::wl_surface::WlSurface},
    },
    wayland::shell::xdg::{ShellClient, ToplevelSurface},
};

use crate::{
    awake,
    closed::Goes,
    feed::{app_id_of, claims},
    state::{ClientState, Comp, WinData},
};

/// How long an app may be opening before it takes long, and for how long one
/// that has just connected is not asked.
pub const LATE: Duration = Duration::from_secs(10);
/// How long a program that is ended has from the word to the kill.
const KILL_AFTER: Duration = Duration::from_secs(2);
/// The apps one line may name to quit: as many as a disk or anything else is held by.
const QUIT: usize = 64;
/// The launches known at once.
const LAUNCHES: usize = 64;
/// The programs by themselves that the piece is told of, the oldest first, and
/// the focused one.
const PROGRAMS: usize = 64;
/// The apps it is told of, those with a window before the others. Nobody has as many installed and
/// running; a program outside a sandbox can make up more (sandbox.rs), and the piece reads no line
/// that is longer than so many names (T109).
const APPS: usize = 128;
/// The binds of `xdg_wm_base` kept of one client, to ask it through.
const BINDS: usize = 4;

/// Who a program is, for the person.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Which {
    /// By its id.
    App(String),
    /// By its process's number here (`clients::Peer`), no process id.
    Program(u64),
}

/// A launch that named its app, until that shows.
struct Launch {
    /// Its own, never given again: its token has it (activation.rs).
    number: u64,
    id: String,
    /// The first token, and the last: the time runs from that one.
    began: Duration,
    since: Duration,
    is_late: bool,
    /// The token was one of the shell's pieces.
    is_shells: bool,
    /// The last window that took such a token, not shown by then.
    taken_by: Option<WlSurface>,
    /// A program of the app came, and has not been seen to go.
    came: bool,
    /// What looks at it next; it goes with the launch.
    timer: Option<RegistrationToken>,
}

pub struct Apps {
    launches: Vec<Launch>,
    /// The last launch's number.
    last: u64,
    /// Whose bind is being made: the library does not hand that on.
    pub binds: Option<ClientId>,
    shells: HashMap<ClientId, Vec<Rc<ShellClient>>>,
    /// `LATE`, or the check's (main.rs).
    pub late: Duration,
    /// What a window of a package with several entries is shown as.
    pub parts: crate::parts::Parts,
    /// Which apps closed their last window themselves.
    pub closed: crate::closed::Closed<ClientId>,
}

impl Default for Apps {
    fn default() -> Self {
        Apps { launches: Vec::new(), last: 0, binds: None, shells: HashMap::new(), late: LATE, parts: Default::default(), closed: Default::default() }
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
    /// A window of its has never shown, and may be a while yet.
    is_opening: bool,
    is_new: bool,
    /// Whether it answers; None: it was never asked.
    answers: Option<bool>,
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
        let windows: usize = its.iter().map(|m| m.says.len()).sum();
        let is_asked = |m: &&&Member<C>| if windows > 0 { !m.says.is_empty() } else { !(m.is_opening || m.is_new) };
        let asked = || its.iter().filter(is_asked);
        // Of an app with no window one is enough: another connection may be one
        // that nobody reads.
        let mut said = asked().filter_map(|m| m.answers).peekable();
        let answers = if windows > 0 { said.all(|yes| yes) } else { said.peek().is_none() || said.any(|yes| yes) };
        Row { windows, answers, ask: asked().map(|m| m.client.clone()).collect() }
    };
    of.into_iter().map(|(w, its)| (w.clone(), row(its))).collect()
}

/// Those that the piece is told of: the apps, and the programs with a window.
fn listed<'a, C>(rows: &'a BTreeMap<Which, Row<C>>, focus: Option<&'a Which>, keep: &BTreeSet<&str>) -> impl Iterator<Item = (&'a Which, &'a Row<C>)> + use<'a, C> {
    let is_program = |w: &Which| matches!(w, Which::Program(_));
    let programs = rows.iter().filter(move |(w, r)| is_program(w) && r.windows > 0).enumerate();
    let mut apps: Vec<_> = rows.iter().filter(move |(w, _)| !is_program(w)).collect();
    if apps.len() > APPS {
        // (A package of which a part is told is told with it.)
        let is_kept = |w: &Which| matches!(w, Which::App(id) if keep.contains(id.as_str()));
        apps.sort_by_key(|(w, r)| (focus != Some(*w) && !is_kept(w), r.windows == 0));
        apps.truncate(APPS);
        apps.sort_by_key(|(w, _)| *w);
    }
    apps.into_iter().chain(programs.filter(move |(n, (w, _))| *n < PROGRAMS || focus == Some(*w)).map(|(_, row)| row))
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
/// `{"apps":"ask"}`, `{"apps":"ask","id":"…"}`, `{"apps":"end","program":3}`,
/// `{"apps":"quit","by":"disk","ids":["…"]}` (closing.rs).
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, serde::Deserialize)]
#[serde(try_from = "Line")]
pub enum Say {
    /// Whether that app answers; None: everyone in the list.
    Ask(Option<String>),
    End(u64),
    /// The windows of these apps are to close; none: that one's order is taken back.
    Quit(Asker, Vec<String>),
}

/// What in the desktop's program gives an order to quit (closing.rs).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Asker {
    /// The dialog of a disk that cannot be ejected.
    Disk,
    Dock,
    /// The menu under the app's name in the bar.
    Bar,
    /// The offer to start an app again once it is linked to a development environment.
    Link,
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Line {
    apps: Word,
    id: Option<String>,
    program: Option<u64>,
    ids: Option<Vec<String>>,
    by: Option<Asker>,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "lowercase")]
enum Word {
    Ask,
    End,
    Quit,
}

impl TryFrom<Line> for Say {
    type Error = &'static str;

    fn try_from(l: Line) -> Result<Self, Self::Error> {
        match (l.apps, l.id, l.program, l.ids, l.by) {
            (Word::Ask, id, None, None, None) => Ok(Say::Ask(id)),
            (Word::End, None, Some(program), None, None) => Ok(Say::End(program)),
            (Word::Quit, None, None, Some(ids), Some(by)) if ids.len() <= QUIT => Ok(Say::Quit(by, ids)),
            _ => Err("not a word on apps"),
        }
    }
}

/// The machine's time without its sleep, which is Node's `process.hrtime`.
pub fn now() -> Duration {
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

/// A part of a package that is shown by itself (parts.rs): an app of the piece's list beside its package's.
struct Part {
    of: String,
    windows: usize,
}

/// Everyone as they are now.
struct Seen {
    /// Of a program by itself that is in an app's unit, that app.
    units: HashMap<u64, String>,
    of: HashMap<ClientId, Which>,
    rows: BTreeMap<Which, Row<ClientId>>,
    /// By the part's id. Its windows are counted in its package's row too: that row's program is
    /// there for as long as any of them is.
    parts: BTreeMap<String, Part>,
    /// The packages of which a window is shown, or about to be, as a part.
    parted: BTreeSet<String>,
    /// Whose last window that never showed was made when.
    waiting: HashMap<Which, Duration>,
    /// Who has the focus.
    focus: Option<Which>,
}

impl Seen {
    fn listed(&self) -> impl Iterator<Item = (&Which, &Row<ClientId>)> {
        let keep = self.parts.values().map(|p| p.of.as_str()).chain(match &self.focus {
            Some(Which::App(id)) => self.parts.get(id).map(|p| p.of.as_str()),
            _ => None,
        });
        listed(&self.rows, self.focus.as_ref(), &keep.collect())
    }

    /// A program of the app is connected.
    fn has(&self, id: &str) -> bool {
        self.rows.contains_key(&Which::App(id.to_string())) || self.parts.contains_key(id)
    }

    /// The windows shown under this very id: of a package, its own alone.
    fn windows_of(&self, id: &str) -> usize {
        let Some(row) = self.rows.get(&Which::App(id.to_string())) else { return self.parts.get(id).map_or(0, |p| p.windows) };
        row.windows - self.in_parts(id)
    }

    /// A program that a launch of `id` waits for is connected: the app's, or its package's.
    fn is_there_for(&self, parts: &crate::parts::Parts, id: &str) -> bool {
        self.has(id) || self.rows.keys().any(|w| matches!(w, Which::App(package) if parts.is_of(package, id)))
    }

    fn in_parts(&self, package: &str) -> usize {
        self.parts.values().filter(|p| p.of == package).map(|p| p.windows).sum()
    }
}

/// What the piece's state line holds of it.
pub struct Told {
    pub apps: serde_json::Value,
    pub programs: serde_json::Value,
    /// The apps whose last window they closed themselves.
    pub closed: serde_json::Value,
    /// Who has the focus.
    pub focus: Option<Which>,
}

impl Comp {
    fn seen(&self) -> Seen {
        self.seen_with(None)
    }

    fn seen_with(&self, one_more: Option<&WlSurface>) -> Seen {
        let mut says: HashMap<ClientId, Vec<String>> = HashMap::new();
        // (On every desktop: an app is open wherever its windows are.)
        for s in self.windows().filter_map(|w| w.toplevel()).map(|t| t.wl_surface()).chain(one_more) {
            if let Some(c) = s.client() {
                says.entry(c.id()).or_default().push(app_id_of(s));
            }
        }
        let mut waiting: HashMap<ClientId, Duration> = HashMap::new();
        for (s, since) in self.never_shown() {
            if let Some(c) = s.client() {
                let last = waiting.entry(c.id()).or_insert(since);
                *last = since.max(*last);
            }
        }
        let (handle, time) = (self.dh.backend_handle(), now());
        let mut clients = Vec::new();
        handle.with_all_clients(|c| clients.push(c));
        let member = |client: ClientId| {
            let data = handle.get_client_data(client.clone()).ok()?;
            let c = data.downcast_ref::<ClientState>()?;
            // (A piece of the shell is nobody's app, and has no peer.)
            let number = c.peer.as_ref().filter(|_| !c.gone.load(std::sync::atomic::Ordering::Relaxed))?.number;
            let id = awake::id_of(c).map(str::to_string);
            // A sandbox that gave its app no id, or none that is one: nobody to
            // name, and no program of the person's to end.
            if c.app.is_some() && id.is_none() {
                return None;
            }
            Some(Member {
                number,
                id,
                is_sandboxed: c.app.is_some(),
                says: says.remove(&client).unwrap_or_default(),
                is_opening: false,
                is_new: time.saturating_sub(c.came) < self.apps.late,
                answers: self.pings.get(&client).map(|p| p.answering),
                client,
            })
        };
        let mut members: Vec<_> = clients.into_iter().filter_map(member).collect();
        let who = which(&members);
        let units = members.iter().zip(&who).filter_map(|(m, w)| match w {
            Which::Program(n) if !m.is_sandboxed => Some((*n, m.id.clone()?)),
            _ => None,
        }).collect();
        let mut last = HashMap::new();
        for (m, w) in members.iter_mut().zip(&who) {
            let Some(&since) = waiting.get(&m.client) else { continue };
            let is_launched = |l: &Launch| matches!(w, Which::App(package) if self.apps.parts.is_of(package, &l.id)) && l.began <= since;
            m.is_opening = time.saturating_sub(since) < self.apps.late || self.apps.launches.iter().any(is_launched);
            let of_all = last.entry(w.clone()).or_insert(since);
            *of_all = since.max(*of_all);
        }
        let rows = rows(&members, &who);
        let of: HashMap<ClientId, Which> = members.into_iter().map(|m| m.client).zip(who).collect();
        let (mut parts, mut parted) = (BTreeMap::<String, Part>::new(), BTreeSet::new());
        let windows = self.windows().map(|w| (w, None));
        let unmapped = self.unmapped.iter().filter_map(|w| Some((w, Some(w.user_data().get::<RefCell<WinData>>()?.borrow().waiting?))));
        for (w, since) in windows.chain(unmapped) {
            let Some(Which::App(package)) = crate::state::client_id(w).and_then(|c| of.get(&c)) else { continue };
            let Some(Which::App(id)) = self.shown_as(w, &of) else { continue };
            if id == *package {
                continue;
            }
            parted.insert(package.clone());
            match since {
                None => parts.entry(id).or_insert(Part { of: package.clone(), windows: 0 }).windows += 1,
                Some(since) => {
                    let of_it = last.entry(Which::App(id)).or_insert(since);
                    *of_it = since.max(*of_it);
                }
            }
        }
        let focus = self.feed_focused().and_then(|s| match self.window_for_surface(s) {
            Some(w) => self.shown_as(&w, &of),
            None => of.get(&s.client()?.id()).cloned(),
        });
        Seen { of, rows, parts, parted, units, waiting: last, focus }
    }

    /// The part that a window of `package` names, or, of a dialog that names none, the nearest window
    /// over it of the same package. (Only for what is shown: whatever an app may do goes by its
    /// package.)
    pub fn part_of(&self, w: &Window, package: &str) -> Option<String> {
        let named = |w: &Window| crate::parts::of(w.toplevel()?.wl_surface());
        if let Some(part) = named(w) {
            return Some(part);
        }
        if !self.apps.parts.has_any(package) {
            return None;
        }
        let over: Vec<_> = crate::dialogs::parents(w)
            .map(|p| {
                let client = p.toplevel().and_then(|t| t.wl_surface().client());
                let data = client.as_ref().and_then(|c| c.get_data::<ClientState>());
                (data.filter(|d| d.app.is_some()).and_then(awake::id_of).map(str::to_string), named(&p))
            })
            .collect();
        crate::parts::nearest(package, over.iter().map(|(its, part)| (its.as_deref(), part.clone())))
    }

    /// What a window is shown as; `of` says who each program is. A part that somebody connected is
    /// already (a program of the system's, a package installed since) is left to them, and the window
    /// is its package's. None: its client is none of them.
    pub fn shown_as(&self, w: &Window, of: &HashMap<ClientId, Which>) -> Option<Which> {
        let who = of.get(&crate::state::client_id(w)?)?;
        let Which::App(package) = who else { return Some(who.clone()) };
        let part = self.part_of(w, package).map(Which::App);
        Some(part.filter(|part| !of.values().any(|other| other == part)).unwrap_or_else(|| who.clone()))
    }

    /// Who each connected program with a window is (switcher.rs).
    pub fn apps_who(&self) -> HashMap<ClientId, Which> {
        self.seen().of
    }

    /// Who a window's program is. What the window says itself counts before it is
    /// shown, too.
    pub fn which_of(&self, window: &WlSurface) -> Option<Which> {
        self.seen_with(Some(window)).of.remove(&window.client()?.id())
    }

    /// Of which apps a program is connected.
    pub fn apps_there(&self) -> impl Fn(&str) -> bool + use<> {
        let seen = self.seen();
        move |id| seen.has(id)
    }

    /// The windows that never showed, and since when they are there.
    fn never_shown(&self) -> impl Iterator<Item = (&WlSurface, Duration)> {
        let since = |w: &Window| w.user_data().get::<RefCell<WinData>>()?.borrow().waiting;
        self.unmapped.iter().filter_map(move |w| Some((w.toplevel()?.wl_surface(), since(w)?)))
    }

    /// For the state line of the piece that shows the apps.
    pub fn apps_told(&self) -> Told {
        let seen = self.seen();
        // The uppermost window of each program by itself, one in sight before any other.
        let mut top: HashMap<u64, &WlSurface> = HashMap::new();
        for s in self.windows().rev().filter_map(|w| w.toplevel()).map(|t| t.wl_surface()) {
            if let Some(Which::Program(n)) = s.client().and_then(|c| seen.of.get(&c.id())) {
                top.entry(*n).or_insert(s);
            }
        }
        let (mut apps, mut programs) = (BTreeMap::new(), Vec::new());
        for (w, r) in seen.listed() {
            match w {
                Which::App(id) => {
                    apps.insert(id.clone(), serde_json::json!({"id": id, "windows": r.windows, "answers": r.answers}));
                }
                Which::Program(n) => {
                    let (app_id, title) = top.get(n).map(|s| claims(s)).unwrap_or_default();
                    let mut row = serde_json::json!({"program": n, "app_id": app_id, "title": title, "windows": r.windows, "answers": r.answers});
                    if let Some(unit) = seen.units.get(n) {
                        row["unit"] = unit.as_str().into();
                    }
                    programs.push(row);
                }
            }
        }
        // (Its package's row is there: `listed` keeps it.)
        for (id, part) in seen.parts.iter().filter(|(_, p)| apps.contains_key(&p.of)).collect::<Vec<_>>() {
            let answers = seen.rows.get(&Which::App(part.of.clone())).is_none_or(|r| r.answers);
            apps.entry(id.clone()).or_insert_with(|| serde_json::json!({"id": id, "windows": part.windows, "answers": answers, "of": part.of}));
        }
        for id in &seen.parted {
            if let (Some(app), Some(row)) = (apps.get_mut(id), seen.rows.get(&Which::App(id.clone()))) {
                app["ownWindows"] = (row.windows - seen.in_parts(id)).into();
            }
        }
        for l in &self.apps.launches {
            let app = apps.entry(l.id.clone()).or_insert_with(|| serde_json::json!({"id": l.id, "windows": 0, "answers": true}));
            app["opening"] = serde_json::json!({"since": l.since.as_millis() as u64, "late": l.is_late});
        }
        for (w, since) in &seen.waiting {
            if let Which::App(id) = w
                && let Some(app) = apps.get_mut(id)
            {
                app["waiting"] = (since.as_millis() as u64).into();
            }
        }
        let closed = self.apps.closed.apps().cloned().collect::<Vec<_>>().into();
        Told { apps: apps.into_values().collect(), programs: programs.into(), closed, focus: seen.focus }
    }

    /// What the piece said: a press on an app's icon or menu, its open list,
    /// or a Force Quit.
    pub fn apps_said(&mut self, said: BTreeSet<Say>) {
        for s in said {
            match s {
                Say::Ask(id) => self.apps_ask(id),
                Say::End(program) => self.program_end(program),
                // It counts only with a press, on a feed that stays (feed.rs).
                Say::Quit(..) => {}
            }
        }
    }

    /// Asks an app whether it answers, or everyone in the list.
    fn apps_ask(&mut self, id: Option<String>) {
        let seen = self.seen();
        // (A part is its package's program.)
        let only = id.map(|id| Which::App(seen.parts.get(&id).map_or(id, |p| p.of.clone())));
        let asked: Vec<ClientId> = seen.listed().filter(|(w, _)| only.as_ref().is_none_or(|o| *w == o)).flat_map(|(_, r)| r.ask.clone()).collect();
        // Through a bind that it made a window with, if it has a window.
        let of_window = |t: &ToplevelSurface| Some((t.wl_surface().client()?.id(), t.client()));
        let mut binds: HashMap<ClientId, ShellClient> = self.windows().filter_map(|w| of_window(w.toplevel()?)).collect();
        for client in asked {
            let shell = match binds.remove(&client) {
                Some(shell) => Some(Rc::new(shell)),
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
        its.retain(|s| s.alive());
        if its.len() >= BINDS {
            its.remove(0);
        }
        its.push(Rc::new(shell));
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
    /// shell asked for it. The launch's number, for that token alone.
    pub fn launch_begins(&mut self, id: String, is_shells: bool) -> Option<u64> {
        let launch = if self.seen().windows_of(&id) == 0 { self.launch_opens(&id, is_shells) } else { None };
        if launch.is_some() {
            tracing::debug!("{id}: opening, a token names it");
        }
        self.apps_ask(Some(id));
        launch
    }

    fn launch_opens(&mut self, id: &str, is_shells: bool) -> Option<u64> {
        let since = now();
        self.apps.last += 1;
        let mut launch = Launch { number: self.apps.last, id: id.to_string(), began: since, since, is_late: false, is_shells, taken_by: None, came: false, timer: None };
        match self.apps.launches.iter().position(|l| l.id == id) {
            // One more try: the time anew, and the last in the row.
            Some(n) => {
                let l = self.launch_ends(n);
                launch = Launch { number: l.number, began: l.began, is_shells: is_shells || l.is_shells, taken_by: l.taken_by, came: l.came, ..launch };
            }
            None => {
                let of_shell: Vec<bool> = self.apps.launches.iter().map(|l| l.is_shells).collect();
                match gives_way(&of_shell, is_shells) {
                    Room::There => {}
                    Room::After(n) => _ = self.launch_ends(n),
                    Room::None => return None,
                }
            }
        }
        let number = launch.number;
        self.apps.launches.push(launch);
        self.launch_waits(self.apps.launches.len() - 1, self.apps.late);
        self.feed_apps();
        Some(number)
    }

    fn launch_of(&self, number: u64) -> Option<usize> {
        self.apps.launches.iter().position(|l| l.number == number)
    }

    /// The launch is looked at after that time, and not when it was to be.
    fn launch_waits(&mut self, n: usize, time: Duration) {
        let number = self.apps.launches[n].number;
        let look = move |_: Instant, _: &mut (), state: &mut Comp| {
            state.launch_due(number);
            TimeoutAction::Drop
        };
        let timer = self.handle.insert_source(Timer::from_duration(time), look);
        let old = std::mem::replace(&mut self.apps.launches[n].timer, timer.ok());
        if let Some(t) = old {
            self.handle.remove(t);
        }
        // (Without its end it is none.)
        if self.apps.launches[n].timer.is_none() {
            self.launch_ends(n);
        }
    }

    fn launch_ends(&mut self, n: usize) -> Launch {
        let l = self.apps.launches.remove(n);
        if let Some(t) = l.timer {
            self.handle.remove(t);
        }
        l
    }

    /// Nothing of that app is told as opening any more: a question of the system stands for its
    /// start (questions.rs).
    pub fn launch_over(&mut self, id: &str) {
        self.launches_end(|l| l.id == id);
        self.feed_apps();
    }

    fn launches_end(&mut self, ends: impl Fn(&Launch) -> bool) {
        while let Some(n) = self.apps.launches.iter().position(&ends) {
            self.launch_ends(n);
        }
    }

    /// A launch has had its time, or all the programs of the app went a while
    /// ago.
    fn launch_due(&mut self, number: u64) {
        let Some(n) = self.launch_of(number) else { return };
        let l = &mut self.apps.launches[n];
        l.timer = None;
        let left = (l.since + self.apps.late).saturating_sub(now());
        if left.is_zero() && self.paused.is_any() {
            // Nothing that opens now is quick, or runs at all: it has its time again.
            return self.launch_waits(n, self.apps.late);
        } else if left.is_zero() {
            l.is_late = true;
        } else if self.seen().is_there_for(&self.apps.parts, &self.apps.launches[n].id) {
            // One came again.
            return self.launch_waits(n, left);
        } else {
            self.launch_ends(n);
        }
        self.apps_look();
    }

    /// A window took the token of that launch.
    pub fn launch_taken(&mut self, number: u64, surface: &WlSurface) {
        let is_shown = self.windows().any(|w| w.toplevel().is_some_and(|t| t.wl_surface() == surface));
        let Some(n) = self.launch_of(number) else { return };
        if is_shown {
            self.launch_ends(n);
            self.feed_apps();
        } else {
            self.apps.launches[n].taken_by = Some(surface.clone());
        }
    }

    /// A window shows.
    pub fn app_shown(&mut self, window: &Window) {
        let surface = window.toplevel().map(|t| t.wl_surface());
        self.launches_end(|l| l.taken_by.is_some() && l.taken_by.as_ref() == surface);
        let client = window.toplevel().and_then(|t| t.wl_surface().client());
        let app = client.as_ref().and_then(|c| c.get_data::<ClientState>()).and_then(awake::id_of);
        if let (Some(client), Some(app)) = (&client, app) {
            self.apps.closed.shown(crate::state::win_id(window), client.id(), app.to_string());
        }
        self.apps_look();
    }

    /// A shown window goes: the program took it away, or goes itself (closed.rs).
    pub fn window_goes(&mut self, window: &Window) {
        let client = window.toplevel().and_then(|t| t.wl_surface().client());
        let data = client.as_ref().and_then(|c| c.get_data::<ClientState>()).filter(|c| !c.gone.load(std::sync::atomic::Ordering::Relaxed));
        let how = match data {
            None => Goes::WithProgram,
            Some(data) if data.unit.as_deref().is_some_and(awake::is_x_server) => Goes::ByItsServer,
            Some(_) => Goes::ByItself,
        };
        // (In the journal, for what a person's report of an app that "quit unexpectedly" leaves open.)
        if let Some(app) = self.apps.closed.goes(crate::state::win_id(window), how, now()) {
            tracing::info!("{app}: its last window went, and the app is not known to have closed it");
        }
    }

    /// Something of an app came or went, or a launch has had its time.
    pub fn apps_look(&mut self) {
        self.launches_look();
        self.feed_apps();
    }

    /// Of the launches, those that go on: of an app with no window, and one that
    /// takes long only while a window waits to be shown.
    pub fn launches_look(&mut self) {
        if self.apps.launches.is_empty() {
            return;
        }
        let seen = self.seen();
        let taken: Vec<WlSurface> = self.never_shown().map(|(s, _)| s.clone()).collect();
        let waits = |l: &Launch| {
            let is_its = seen.waiting.get(&Which::App(l.id.clone())).is_some_and(|since| *since >= l.began);
            is_its || l.taken_by.as_ref().is_some_and(|s| taken.contains(s))
        };
        self.launches_end(|l| seen.windows_of(&l.id) > 0 || l.is_late && !waits(l));
    }

    /// A program connected.
    pub fn app_came(&mut self, client: &ClientState) {
        let id = awake::id_of(client);
        let parts = &self.apps.parts;
        self.apps.launches.iter_mut().filter(|l| id.is_some_and(|id| parts.is_of(id, &l.id))).for_each(|l| l.came = true);
        self.feed_apps();
    }

    /// Programs went.
    pub fn apps_left(&mut self) {
        let handle = self.dh.backend_handle();
        let is_there = |c: &ClientId| handle.get_client_data(c.clone()).is_ok();
        self.apps.shells.retain(|c, _| is_there(c));
        self.pings.retain(|c, _| is_there(c));
        if self.apps.launches.iter().any(|l| l.came) {
            let seen = self.seen();
            for n in (0..self.apps.launches.len()).rev() {
                let l = &mut self.apps.launches[n];
                if l.came && !l.is_late && !seen.is_there_for(&self.apps.parts, &l.id) {
                    l.came = false;
                    let left = (l.since + self.apps.late).saturating_sub(now());
                    self.launch_waits(n, left.min(self.apps.late / 10));
                }
            }
        }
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
            answers: None,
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
        let stuck = |m: &Member<u32>| Member { answers: Some(false), ..m.clone() };
        let other = of(2, 8, Some(TERM), &[]);
        assert_eq!(row(&[window.clone(), other.clone()]), Row { windows: 2, answers: true, ask: vec![1] });
        // What runs in its unit unseen says nothing of it; another window does.
        assert!(row(&[window.clone(), stuck(&other)]).answers);
        assert_eq!(row(&[window.clone(), stuck(&of(2, 8, Some(TERM), &[TERM]))]), Row { windows: 3, answers: false, ask: vec![1, 2] });
        // With no window at all, one of those asked is enough.
        let none = of(1, 7, Some(TERM), &[]);
        assert_eq!(row(&[none.clone(), stuck(&other)]), Row { windows: 0, answers: false, ask: vec![1, 2] });
        assert!(row(&[Member { answers: Some(true), ..none.clone() }, stuck(&other)]).answers);
        assert!(!row(&[stuck(&none), stuck(&other)]).answers);
        assert!(row(&[none, other]).answers);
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
    fn who_is_not_asked_does_not_count() {
        let none = Member { answers: Some(false), ..of(1, 7, Some(FILM), &[]) };
        assert!(row(&[Member { is_new: true, ..none.clone() }]).answers);
        assert!(row(&[Member { is_opening: true, ..none.clone() }]).answers);
        assert!(!row(&[none]).answers);
    }

    #[test]
    fn the_focused_program_is_told_however_many_there_are() {
        let programs: Vec<Member<u32>> = (1..=PROGRAMS as u32 + 5).map(|n| of(n, n as u64, None, &[FILM])).collect();
        let all = rows(&programs, &which(&programs));
        let told = |focus: Option<u64>| -> Vec<u64> {
            let focus = focus.map(Which::Program);
            let number = |w: &Which| match w {
                Which::Program(n) => *n,
                Which::App(id) => panic!("no app: {id}"),
            };
            listed(&all, focus.as_ref(), &BTreeSet::new()).map(|(w, _)| number(w)).collect()
        };
        let first: Vec<u64> = (1..=PROGRAMS as u64).collect();
        assert_eq!(told(None), first);
        assert_eq!(told(Some(3)), first);
        let last = PROGRAMS as u64 + 4;
        assert_eq!(told(Some(last)), [first, vec![last]].concat());
    }

    /// However many names are made up, those with a window are told, and the one in front.
    #[test]
    fn the_package_of_a_part_is_told_however_many_there_are() {
        let mut all: BTreeMap<Which, Row<u32>> = (0..APPS).map(|n| (app(&format!("org.example.A{n:03}")), Row { windows: 1, answers: true, ask: vec![] })).collect();
        all.insert(app("org.example.Zed"), Row { windows: 1, answers: true, ask: vec![] });
        let is_told = |keep: &BTreeSet<&str>| listed(&all, None, keep).any(|(w, _)| *w == app("org.example.Zed"));
        assert!(!is_told(&BTreeSet::new()), "cut, as the last of too many");
        assert!(is_told(&BTreeSet::from(["org.example.Zed"])));
    }

    #[test]
    fn apps_with_a_window_are_told_first() {
        let row = |windows| Row::<u32> { windows, answers: true, ask: vec![] };
        let name = |i: usize| Which::App(format!("org.example.A{i:04}"));
        let rows: BTreeMap<Which, Row<u32>> = (0..1000).map(|i| (name(i), row(usize::from(i % 10 == 9)))).collect();
        let focus = name(998);
        let told: Vec<&Which> = listed(&rows, Some(&focus), &BTreeSet::new()).map(|(w, _)| w).collect();
        assert_eq!(told.len(), APPS);
        assert!(told.is_sorted() && told.contains(&&focus));
        assert!((0..100).all(|i| told.contains(&&name(i * 10 + 9))), "each with a window");
        assert!(told.contains(&&name(0)), "and the first of the others");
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
    fn the_piece_has_four_words() {
        let said = |line: &str| serde_json::from_str::<Say>(line).ok();
        assert_eq!(said(r#"{"apps":"ask"}"#), Some(Say::Ask(None)));
        assert_eq!(said(r#"{"apps":"ask","id":"org.example.Film"}"#), Some(Say::Ask(Some(FILM.into()))));
        assert_eq!(said(r#"{"apps":"end","program":3}"#), Some(Say::End(3)));
        assert_eq!(said(r#"{"apps":"quit","by":"disk","ids":["org.example.Film"]}"#), Some(Say::Quit(Asker::Disk, vec![FILM.into()])));
        assert_eq!(said(r#"{"apps":"quit","by":"dock","ids":[]}"#), Some(Say::Quit(Asker::Dock, Vec::new())));
        assert_eq!(said(r#"{"apps":"quit","by":"link","ids":[]}"#), Some(Say::Quit(Asker::Link, Vec::new())));
        let many = |n: usize| format!(r#"{{"apps":"quit","by":"disk","ids":[{}]}}"#, vec![r#""a""#; n].join(","));
        assert!(said(&many(QUIT)).is_some() && said(&many(QUIT + 1)).is_none());
        for bad in [
            r#"{"apps":"end"}"#,
            r#"{"apps":"end","id":"org.example.Film"}"#,
            r#"{"apps":"end","id":"org.example.Film","program":3}"#,
            r#"{"apps":"end","program":-3}"#,
            r#"{"apps":"ask","program":3}"#,
            r#"{"apps":"quit","by":"disk"}"#,
            r#"{"apps":"quit","ids":[]}"#,
            r#"{"apps":"quit","by":"panel","ids":[]}"#,
            r#"{"apps":"quit","by":"disk","id":"org.example.Film"}"#,
            r#"{"apps":"ask","by":"disk"}"#,
            r#"{"apps":"end","program":3,"ids":[]}"#,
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
