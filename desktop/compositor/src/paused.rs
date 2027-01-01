//! Apps that are paused when memory runs out (T1485; D173, D197).
//!
//! The base's guard (os/memory-guard) freezes the person's apps, and tells the compositor of their
//! session which units those are, at once and at each change. A client is of the unit that its
//! process was in as it connected.
//!
//! **While its unit is on that list, nothing is sent to a client that it did not ask for:** what is
//! sent to one that does not read is kept, and past a bound the library disconnects it, with the
//! person's work in it.
//!
//! - It has neither the pointer nor the keyboard (`give_keyboard`, `window_hit`). What it held of the
//!   person's input is taken back. A button that is down on it stays its, and it is told of no movement.
//! - What a window is to be told waits, and is one configure as it goes on (mode.rs, `ConfigureOwed`),
//!   and one word to close. So does its scale.
//! - It is not asked whether it answers, so it is never called hung for this. One that was asked
//!   before has its time anew as it goes on.
//! - Its last picture stays, and its windows are moved, put away and laid out as any. Nobody waits for it.
//!
//! What it asks for is answered: the guard lets a unit that is still starting run on for a moment.
//!
//! **The guard's line** is read in the event loop and never waited for. Its end means that nothing is
//! paused, as the guard lets all go on as it ends. It is opened again after a pause, or as its socket
//! comes. No socket: this system has no guard.
//!
//! **The question** (T2487) is drawn by the piece whose file says `memory = NAMESPACE`; what it is told
//! and may order is in docs/memory-line.md. Nothing else on any screen takes a press while it is seen, so
//! its program has a time to draw what it is told (`LOOKS`): past it the program is ended, which takes the
//! question and its scrim away, and started again as after any end.

use std::{
    collections::{HashMap, HashSet, VecDeque},
    io::{self, Read, Write},
    net::Shutdown,
    os::unix::net::UnixStream,
    path::{Path, PathBuf},
    sync::atomic::Ordering,
    time::{Duration, Instant},
};

use smithay::{
    backend::renderer::element::Id,
    desktop::{Window, layer_map_for_output},
    reexports::{
        calloop::{
            Interest, Mode, PostAction, RegistrationToken,
            generic::Generic,
            timer::{TimeoutAction, Timer},
        },
        rustix,
        wayland_server::{Resource, backend::ClientId, protocol::wl_surface::WlSurface},
    },
    utils::{IsAlive, SERIAL_COUNTER},
    wayland::shell::{wlr_layer::KeyboardInteractivity, xdg::ToplevelSurface},
};

use crate::state::{ClientState, Comp, client_id, has_buffer};

/// The guard's socket.
pub const SOCKET: &str = "/run/rouge/memory";
/// The longest message of the guard's: its own bound for a watcher that does not read.
const MESSAGE_MAX: usize = 1 << 20;
/// What is kept of one: the units it pauses at most, and the longest name of a control group.
const UNITS_MAX: usize = 512;
const NAME_MAX: usize = 255;
/// How much is read at once.
const CHUNK: usize = 16 << 10;
/// The pause before a lost line is opened again: the first, twice as long each time, and the longest.
const PAUSE: Duration = Duration::from_secs(1);
const PAUSE_MAX: Duration = Duration::from_secs(60);
/// How long the guard has to answer the orders of one press.
const ANSWERS_WITHIN: Duration = Duration::from_secs(10);
/// How long the question has to have been there before a press on it can be an order.
const SETTLED: Duration = Duration::from_millis(500);
/// How often the question's program is looked at while it has not drawn what it was told, and how far apart:
/// after the last look it is ended. Counted, so that a sleep, or a standstill of ours, is one look and not its
/// whole time. The program ends itself before that where one of its threads hangs (T2211).
const LOOKS: u32 = 4;
const LOOK: Duration = Duration::from_secs(5);
/// It is not ended before it has run for as many of them.
const STARTS: u32 = 12;
/// The color over everything but the question: the library's `--color-scrim`.
pub const SCRIM: [f32; 4] = [0.0, 0.0, 0.0, 0.25];

/// A paused unit of the person's.
#[derive(Clone, Debug, PartialEq)]
struct Unit {
    id: u64,
    app: Option<String>,
    name: String,
    kind: &'static str,
    bytes: u64,
}

/// What is paused, as the guard said it last.
#[derive(Clone, Debug, Default, PartialEq)]
struct Told {
    /// Pausing frees enough. (Meaningless with no unit.)
    is_enough: bool,
    units: Vec<Unit>,
    /// The memory of other people's.
    others: Option<u64>,
}

#[derive(serde::Deserialize)]
struct Message {
    error: Option<String>,
    parameters: Option<State>,
}

#[derive(serde::Deserialize)]
struct State {
    enough: bool,
    units: Vec<Listed>,
}

#[derive(serde::Deserialize)]
struct Listed {
    id: u64,
    app: Option<String>,
    name: Option<String>,
    kind: String,
    bytes: u64,
    yours: bool,
}

/// What a message of the guard's says is paused. Err: it is none of its messages, or refuses.
fn told(message: &[u8]) -> Result<Told, String> {
    let message: Message = serde_json::from_slice(message).map_err(|_| "it says what is not known".to_owned())?;
    if let Some(e) = message.error {
        return Err(format!("it refuses: {}", cut(e)));
    }
    let state = message.parameters.ok_or("it says nothing")?;
    let mut told = Told { is_enough: state.enough, ..Told::default() };
    for unit in state.units {
        let Some(name) = unit.name.filter(|_| unit.yours) else {
            told.others = Some(told.others.unwrap_or(0).saturating_add(unit.bytes));
            continue;
        };
        if told.units.len() < UNITS_MAX {
            let kind = ["app", "container", "service"].into_iter().find(|k| *k == unit.kind).unwrap_or("scope");
            told.units.push(Unit { id: unit.id, app: unit.app.filter(|id| crate::awake::is_app_id(id)), name: cut(name), kind, bytes: unit.bytes });
        }
    }
    Ok(told)
}

fn cut(mut text: String) -> String {
    text.truncate(text.floor_char_boundary(NAME_MAX));
    text
}

/// The unit that a control group is in or is, as the guard counts them: the first below the slices of
/// apps, containers and background work of a person's manager. None: it is never paused.
pub fn unit_of(group: &str) -> Option<&str> {
    let (_, below) = group.split_once("/user@")?;
    let mut parts = below.split('/').skip(1);
    parts.next().filter(|slice| matches!(*slice, "app.slice" | "user.slice" | "background.slice"))?;
    parts.find(|part| !part.ends_with(".slice"))
}

/// An order to the guard.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Call {
    End(u64),
    GoOn,
}

impl Call {
    fn message(self) -> Vec<u8> {
        let mut said = match self {
            Call::End(id) => serde_json::json!({"method": "com.rougeos.MemoryGuard.End", "parameters": {"id": id}}),
            Call::GoOn => serde_json::json!({"method": "com.rougeos.MemoryGuard.Resume"}),
        }
        .to_string()
        .into_bytes();
        said.push(0);
        said
    }
}

/// What the question's piece says on its feed.
#[derive(Debug, PartialEq, serde::Deserialize)]
#[serde(tag = "memory", deny_unknown_fields)]
pub enum Say {
    #[serde(rename = "end")]
    End { ids: Vec<String> },
    #[serde(rename = "goOn")]
    GoOn {},
    /// Its picture of the state `n` is committed.
    #[serde(rename = "drawn")]
    Drawn { n: u64 },
}

/// A connection to the guard, and what has come on it that is no whole message yet.
struct Line {
    number: u64,
    stream: UnixStream,
    heard: Vec<u8>,
}

impl Line {
    /// The whole messages that have come by now, a turn's at most. Err: it is over, and why.
    fn hear(&mut self) -> Result<Vec<Vec<u8>>, String> {
        let mut chunk = [0; CHUNK];
        match self.stream.read(&mut chunk) {
            Ok(0) => return Err("it has ended".into()),
            Ok(n) => self.heard.extend_from_slice(&chunk[..n]),
            Err(e) if matches!(e.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted) => {}
            Err(e) => return Err(e.to_string()),
        }
        let whole = messages(&mut self.heard);
        if self.heard.len() > MESSAGE_MAX { Err("a message that is too long".into()) } else { Ok(whole) }
    }

    fn say(&mut self, message: &[u8]) -> io::Result<()> {
        self.stream.write_all(message)
    }
}

impl Drop for Line {
    /// The event loop's own copy of it wakes, and goes.
    fn drop(&mut self) {
        let _ = self.stream.shutdown(Shutdown::Both);
    }
}

/// Takes the whole messages, each ended by a zero byte.
fn messages(heard: &mut Vec<u8>) -> Vec<Vec<u8>> {
    let Some(end) = heard.iter().rposition(|b| *b == 0) else { return Vec::new() };
    let rest = heard.split_off(end + 1);
    let whole = std::mem::replace(heard, rest);
    whole[..end].split(|b| *b == 0).map(<[u8]>::to_vec).collect()
}

/// The orders of a press that the guard has not all answered.
struct Orders {
    line: Line,
    /// The first has been sent.
    calls: VecDeque<Call>,
    is_refused: bool,
}

pub struct Paused {
    /// None: nobody is asked here.
    socket: Option<PathBuf>,
    /// The making of the socket is told, so that nothing has to look for it.
    is_watched: bool,
    line: Option<Line>,
    /// The number of the last connection.
    number: u64,
    again: Option<RegistrationToken>,
    pause: Duration,
    told: Told,
    orders: Option<Orders>,
    /// The units whose end was ordered.
    ending: HashSet<u64>,
    /// The windows that are to be asked to close as their apps go on.
    closes: Vec<(Window, bool)>,
    /// The question's surface, while the question can be seen on it, and since when.
    seen: Option<(WlSurface, Instant)>,
    /// The last of the person's presses that went to that surface.
    press: Option<(u64, Instant)>,
    /// The question may be seen: something is paused, and neither the lock nor another session is in front.
    is_asked: bool,
    /// The number of what its program is to draw, and of what it has drawn.
    n: u64,
    drawn: u64,
    /// How often it was looked at in vain, and the next look.
    waits: Option<(u32, RegistrationToken)>,
    /// `LOOK`, or the check's.
    pub look: Duration,
    /// The scrim's, for the damage.
    pub scrim: Id,
}

impl Default for Paused {
    fn default() -> Self {
        Paused {
            socket: None,
            is_watched: false,
            line: None,
            number: 0,
            again: None,
            pause: PAUSE,
            told: Told::default(),
            orders: None,
            ending: HashSet::new(),
            closes: Vec::new(),
            seen: None,
            press: None,
            is_asked: false,
            n: 0,
            drawn: 0,
            waits: None,
            look: LOOK,
            scrim: Id::new(),
        }
    }
}

impl Paused {
    /// Whether any app of the person's is paused.
    pub fn is_any(&self) -> bool {
        !self.told.units.is_empty()
    }

    fn lists(&self, unit: &str) -> bool {
        self.told.units.iter().any(|u| u.name == unit)
    }

    fn has(&self, client: &ClientState) -> bool {
        // Its own unit, or its copy's: an app of X11 stands as well while its server runs on.
        [&client.unit, &client.copy_unit].into_iter().flatten().any(|unit| self.lists(unit))
    }

    /// The question's surface, while the question is seen: nothing else is pressed then.
    pub fn question(&self) -> Option<&WlSurface> {
        self.seen.as_ref().map(|(surface, _)| surface)
    }
}

/// Whether the surface's app is paused.
pub fn is_paused(surface: &WlSurface) -> bool {
    surface.client().and_then(|c| c.get_data::<ClientState>().map(|d| d.paused.load(Ordering::Relaxed))).unwrap_or(false)
}

/// A connection that is made at once or not at all.
fn connect(path: &Path) -> io::Result<UnixStream> {
    use rustix::net::{AddressFamily, SocketAddrUnix, SocketFlags, SocketType};
    let socket = rustix::net::socket_with(AddressFamily::UNIX, SocketType::STREAM, SocketFlags::NONBLOCK | SocketFlags::CLOEXEC, None)?;
    rustix::net::connect(&socket, &SocketAddrUnix::new(path)?)?;
    Ok(UnixStream::from(socket))
}

/// `socket`: the guard's, or the check's.
pub fn start(state: &mut Comp, socket: PathBuf) {
    let watched = folder_watched(state, &socket);
    if let Err(e) = &watched {
        tracing::warn!("the memory guard's folder is not watched: {e}");
    }
    (state.paused.is_watched, state.paused.socket) = (watched.is_ok(), Some(socket));
    state.guard_connect();
}

/// The guard's socket is looked for as something is made in its folder.
fn folder_watched(state: &Comp, socket: &Path) -> Result<(), String> {
    use rustix::fs::inotify;
    let folder = socket.parent().unwrap_or(Path::new("/")).to_owned();
    let inotify = inotify::init(inotify::CreateFlags::NONBLOCK | inotify::CreateFlags::CLOEXEC).map_err(|e| e.to_string())?;
    let mut above = Vec::new();
    crate::layout::watch(&inotify, &folder, &mut above).map_err(|e| e.to_string())?;
    let source = Generic::new(inotify, Interest::READ, Mode::Level);
    let watched = state.handle.insert_source(source, move |_, inotify, state| {
        let mut buf = [0u8; 4096];
        while rustix::io::read(&**inotify, &mut buf).is_ok_and(|n| n > 0) {}
        if let Err(e) = crate::layout::watch(inotify, &folder, &mut above) {
            tracing::warn!("the memory guard's folder is not watched any more: {e}");
            state.paused.is_watched = false;
        }
        if state.paused.line.is_none() {
            state.guard_connect();
        }
        Ok(if state.paused.is_watched { PostAction::Continue } else { PostAction::Remove })
    });
    watched.map(|_| ()).map_err(|e| e.to_string())
}

/// The close, with its word just before it where it is for a quit.
fn close_now(toplevel: &ToplevelSurface, is_for_quit: bool) {
    if is_for_quit {
        crate::shape::says_quit(toplevel);
    }
    toplevel.send_close();
}

impl Comp {
    fn guard_connect(&mut self) {
        if let Some(again) = self.paused.again.take() {
            self.handle.remove(again);
        }
        let Some(socket) = &self.paused.socket else { return };
        let made = connect(socket).and_then(|stream| self.guard_line(stream, Comp::guard_hear));
        let made = made.and_then(|mut line| {
            line.say(b"{\"method\":\"com.rougeos.MemoryGuard.Watch\",\"more\":true}\0")?;
            Ok(line)
        });
        match made {
            Ok(line) => self.paused.line = Some(line),
            // (Its making is told.)
            Err(e) if e.kind() == io::ErrorKind::NotFound && self.paused.is_watched => {}
            Err(e) => self.guard_lost(&e.to_string()),
        }
    }

    /// What comes on it is heard from now on, as long as `hear` says so of its number.
    fn guard_line(&mut self, stream: UnixStream, hear: fn(&mut Comp, u64) -> bool) -> io::Result<Line> {
        self.paused.number += 1;
        let number = self.paused.number;
        let source = Generic::new(stream.try_clone()?, Interest::READ, Mode::Level);
        self.handle
            .insert_source(source, move |_, _, state| Ok(if hear(state, number) { PostAction::Continue } else { PostAction::Remove }))
            .map_err(|e| io::Error::other(e.to_string()))?;
        Ok(Line { number, stream, heard: Vec::new() })
    }

    fn guard_hear(&mut self, number: u64) -> bool {
        let Some(line) = self.paused.line.as_mut().filter(|l| l.number == number) else { return false };
        let heard = line.hear().and_then(|messages| messages.last().map(|m| told(m)).transpose());
        match heard {
            // (Each message is the whole of it: only the last counts.)
            Ok(Some(told)) => {
                self.paused.pause = PAUSE;
                self.paused_are(told);
            }
            Ok(None) => {}
            Err(why) => {
                self.paused.line = None;
                self.guard_lost(&why);
                return false;
            }
        }
        true
    }

    /// The line is gone, or could not be made: the guard lets all go on as it ends.
    fn guard_lost(&mut self, why: &str) {
        let pause = self.paused.pause;
        self.paused.pause = (pause * 2).min(PAUSE_MAX);
        tracing::info!("the memory guard's line: {why}: opened again in {} s", pause.as_secs());
        let again = self.handle.insert_source(Timer::from_duration(pause), |_, _, state| {
            state.paused.again = None;
            state.guard_connect();
            TimeoutAction::Drop
        });
        self.paused.again = again.map_err(|e| tracing::warn!("the memory guard's line is not opened again: {e}")).ok();
        self.paused_are(Told::default());
    }

    /// A program connected.
    pub fn paused_came(&self, client: &ClientState) {
        client.paused.store(self.paused.has(client), Ordering::Relaxed);
    }

    /// Whether that client's app is paused.
    pub fn client_paused(&self, id: &ClientId) -> bool {
        let data = self.dh.backend_handle().get_client_data(id.clone()).ok();
        data.as_ref().and_then(|d| d.downcast_ref::<ClientState>()).is_some_and(|d| d.paused.load(Ordering::Relaxed))
    }

    /// What is paused from now on.
    fn paused_are(&mut self, told: Told) {
        if told == self.paused.told {
            return;
        }
        let had = std::mem::replace(&mut self.paused.told, told);
        let units = &self.paused.told.units;
        self.paused.ending.retain(|id| units.iter().any(|u| u.id == *id));
        if had.units.len() != units.len() {
            let names: Vec<&str> = units.iter().map(|u| u.name.as_str()).collect();
            tracing::info!("paused as memory runs out: {names:?}");
        }
        let (mut clients, mut stopped, mut go_on) = (Vec::new(), Vec::new(), HashSet::new());
        let handle = self.dh.backend_handle();
        handle.with_all_clients(|c| clients.push(c));
        for id in clients {
            let Ok(data) = handle.get_client_data(id.clone()) else { continue };
            let Some(data) = data.downcast_ref::<ClientState>() else { continue };
            let is = self.paused.has(data);
            match (data.paused.swap(is, Ordering::Relaxed), is) {
                (false, true) => stopped.push(id),
                (true, false) => _ = go_on.insert(id),
                _ => {}
            }
        }
        // (Each knows by now whether it is paused, whatever is done for another.)
        if !stopped.is_empty() {
            self.apps_stop(&stopped);
        }
        if !go_on.is_empty() {
            self.apps_go_on(&go_on);
        }
        let was_asked = self.paused.is_asked;
        self.memory_look();
        if was_asked && self.paused.is_asked {
            self.memory_asks();
        }
        self.feed_memory();
    }

    fn apps_stop(&mut self, clients: &[ClientId]) {
        for id in clients {
            let its: Vec<Window> = self.windows().chain(self.unmapped.iter()).filter(|w| client_id(w).as_ref() == Some(id)).cloned().collect();
            self.release_input(&its, Some(id));
            self.ping_stands(id);
        }
        let focus = self.seat.get_keyboard().unwrap().current_focus();
        if focus.as_ref().is_some_and(is_paused) {
            // (It is refused it now, and has it back as it goes on.)
            self.give_keyboard(focus, SERIAL_COUNTER.next_serial());
        }
        let pointer = self.seat.get_pointer().unwrap();
        if let Some(client) = pointer.current_focus().filter(|f| pointer.is_grabbed() && is_paused(&f.0)).and_then(|f| f.client()) {
            self.behind.hold(client.id());
        }
        self.paused_changed();
    }

    fn apps_go_on(&mut self, clients: &HashSet<ClientId>) {
        for id in clients {
            self.ping_goes_on(id);
        }
        // Its scale before any configure, as at a change of it.
        self.tell_scales();
        let its: Vec<Window> = self.windows().chain(self.unmapped.iter()).filter(|w| client_id(w).is_some_and(|id| clients.contains(&id))).cloned().collect();
        for toplevel in its.iter().filter_map(Window::toplevel) {
            crate::mode::owed_goes(toplevel);
        }
        for (w, is_for_quit) in self.paused.closes.extract_if(.., |(w, _)| !w.alive() || its.contains(w)).filter(|(w, _)| w.alive()) {
            if let Some(toplevel) = w.toplevel() {
                close_now(toplevel, is_for_quit);
            }
        }
        let had = self.focus_return.clone();
        let is_free = self.seat.get_keyboard().unwrap().current_focus().is_none() && !self.keyboard_is_kept() && !self.is_opening();
        if is_free && had.as_ref().is_some_and(|s| !is_paused(s)) {
            self.give_back(had.as_ref());
        }
        self.paused_changed();
    }

    fn paused_changed(&mut self) {
        self.pointer_recheck = true;
        self.schedule_redraw();
        self.feed_apps();
        self.keep_awake_look();
    }

    /// A window is asked to close, as by the person's close of it: a paused app once, as it goes on.
    pub fn send_close(&mut self, w: &Window) {
        self.ask_close_of(w, false);
    }

    /// As [`Comp::send_close`], for a quit or the session's end: the client is told so just before
    /// (shape.rs, [`crate::shape::says_quit`]).
    pub fn send_quit_close(&mut self, w: &Window) {
        self.ask_close_of(w, true);
    }

    /// The one way a window is asked to close.
    fn ask_close_of(&mut self, w: &Window, is_for_quit: bool) {
        let Some(toplevel) = w.toplevel() else { return };
        if !is_paused(toplevel.wl_surface()) {
            close_now(toplevel, is_for_quit);
        } else if let Some((_, is_already)) = self.paused.closes.iter_mut().find(|(other, _)| other == w) {
            // The last to ask says what it is.
            *is_already = is_for_quit;
        } else {
            self.paused.closes.push((w.clone(), is_for_quit));
        }
    }

    /// Those are not to close any more, where they were not told yet.
    pub fn close_taken_back(&mut self, windows: &[(Window, bool)]) {
        self.paused.closes.retain(|(w, _)| !windows.iter().any(|(other, _)| other == w));
    }

    /// The piece that asks the question.
    fn memory_piece(&self) -> Option<usize> {
        self.shell.iter().position(|p| p.memory.is_some())
    }

    /// `surface` was committed.
    pub fn memory_commit(&mut self, surface: &WlSurface) {
        let of = surface.client().and_then(|c| c.get_data::<ClientState>()?.shell);
        if of.is_none_or(|i| self.shell[i].memory.is_none()) {
            return;
        }
        let map = layer_map_for_output(&self.screens[self.surface_screen(surface)].output);
        let layer = map.layers().find(|l| l.wl_surface() == surface && is_the_questions(self, l)).cloned();
        drop(map);
        if let Some(l) = layer {
            crate::launcher::in_the_middle(surface, l.cached_state().size);
            self.memory_look();
        }
    }

    /// Whether the question is seen, after a change of what is paused, of the lock or of its surface. It
    /// is once its surface, which stands empty from the program's start, takes the keyboard.
    pub fn memory_look(&mut self) {
        if self.memory_piece().is_none() {
            return;
        }
        let may_show = self.paused.is_any() && !self.input_is_taken() && self.lock.is_in_front();
        if may_show != self.paused.is_asked {
            self.paused.is_asked = may_show;
            if may_show {
                self.memory_asks();
            } else {
                self.memory_rests();
            }
        }
        let its = self.screens.ids().find_map(|screen| {
            let map = layer_map_for_output(&self.screens[screen].output);
            map.layers().find(|l| is_the_questions(self, l)).cloned()
        });
        let seen = its.as_ref().filter(|l| may_show && has_buffer(l.wl_surface()) && l.cached_state().keyboard_interactivity != KeyboardInteractivity::None);
        let seen = seen.map(|l| l.wl_surface().clone());
        self.hiding.resting = its.map(|l| l.wl_surface().clone()).filter(|s| seen.as_ref() != Some(s));
        if seen.as_ref() != self.paused.question() {
            self.paused.seen = seen.map(|s| (s, Instant::now()));
            self.pointer_recheck = true;
            self.schedule_redraw();
        }
    }

    /// The person's last press went to `surface`.
    pub fn memory_pressed(&mut self, surface: &WlSurface) {
        let mut root = surface.clone();
        while let Some(parent) = smithay::wayland::compositor::get_parent(&root) {
            root = parent;
        }
        if self.paused.question() == Some(&root) {
            self.paused.press = Some((self.activation.presses.number(), Instant::now()));
            self.memory_asks();
        }
    }

    /// The question's program is to draw what is so now: a press on it too, which one that hangs does not hear.
    fn memory_asks(&mut self) {
        self.paused.n += 1;
        self.memory_waits();
        self.feed_memory();
    }

    /// It has started: it has drawn nothing yet.
    pub fn memory_came(&mut self) {
        self.memory_rests();
        if self.paused.is_asked {
            self.memory_asks();
        }
    }

    /// Nobody waits for it.
    pub fn memory_rests(&mut self) {
        if let Some((_, look)) = self.paused.waits.take() {
            self.handle.remove(look);
        }
    }

    fn memory_drawn(&mut self, n: u64) {
        if n > self.paused.drawn && n <= self.paused.n {
            self.paused.drawn = n;
            self.memory_rests();
            self.memory_waits();
        }
    }

    /// It is waited for, if it has not drawn all it was told and somebody can see it. (With the screens off no
    /// surface is told to draw. Each way they come back asks here: a monitor, a wake-up, our session
    /// in front again all go through `screens_lit`, unused.rs.)
    pub fn memory_waits(&mut self) {
        if self.paused.waits.is_some() || !self.memory_is_owed() {
            return;
        }
        let look = self.handle.insert_source(Timer::from_duration(self.paused.look), |_, _, state| match state.memory_waited() {
            true => TimeoutAction::ToDuration(state.paused.look),
            false => {
                state.paused.waits = None;
                TimeoutAction::Drop
            }
        });
        match look {
            Ok(look) => self.paused.waits = Some((0, look)),
            Err(e) => tracing::warn!("nobody would see that the question about the paused apps hangs: no timer ({e})"),
        }
    }

    fn memory_is_owed(&self) -> bool {
        self.paused.is_asked && self.paused.drawn < self.paused.n && self.is_desktop_seen()
    }

    /// A look at it: whether there is to be another.
    fn memory_waited(&mut self) -> bool {
        let Some(i) = self.memory_piece().filter(|_| self.memory_is_owed()) else { return false };
        // (One that does not run is waited for as it starts.)
        let Some(ran) = self.shell[i].ran() else { return false };
        let Some((looks, _)) = &mut self.paused.waits else { return false };
        *looks += 1;
        if *looks < LOOKS || ran < self.paused.look * STARTS {
            return true;
        }
        let waited = self.paused.look * *looks;
        tracing::warn!("shell process `{}` has not drawn the question about the paused apps for {waited:?}: it is started again", self.shell[i].name());
        crate::shell::end(self, i);
        false
    }

    /// What the piece's state line says. None: nothing of the person's is paused.
    pub fn memory_told(&self) -> Option<serde_json::Value> {
        if !self.paused.is_any() {
            return None;
        }
        if self.lock.is_shut() {
            return Some(serde_json::json!({"locked": true}));
        }
        let mut windows: HashMap<String, u64> = HashMap::new();
        for w in self.windows().filter(|w| crate::dialogs::parent_of(w).is_none()) {
            let client = w.toplevel().and_then(|t| t.wl_surface().client());
            let Some(data) = client.as_ref().and_then(|c| c.get_data::<ClientState>()) else { continue };
            // Counted once: an X11 app's with its app where that is paused, else with its server.
            if let Some(unit) = data.copy_unit.as_ref().filter(|u| self.paused.lists(u)).or(data.unit.as_ref()) {
                *windows.entry(unit.clone()).or_default() += 1;
            }
        }
        let unit = |u: &Unit| {
            let mut v = serde_json::json!({
                "id": u.id.to_string(), "app": u.app, "name": u.name, "kind": u.kind, "bytes": u.bytes,
                "windows": windows.get(&u.name).copied().unwrap_or(0),
            });
            if self.paused.ending.contains(&u.id) {
                v["ending"] = true.into();
            }
            v
        };
        let units: Vec<_> = self.paused.told.units.iter().map(unit).collect();
        let mut v = serde_json::json!({"n": self.paused.n, "enough": self.paused.told.is_enough, "units": units});
        if let Some(bytes) = self.paused.told.others {
            v["others"] = bytes.into();
        }
        Some(v)
    }

    /// What the piece says: its order, for the person's press on the question, or what it has drawn.
    pub fn memory_said(&mut self, i: usize, say: Say) {
        let calls: VecDeque<Call> = match say {
            Say::GoOn {} => [Call::GoOn].into(),
            Say::Drawn { n } => return self.memory_drawn(n),
            Say::End { ids } => {
                let ids: HashSet<u64> = ids.iter().filter_map(|id| id.parse().ok()).collect();
                // (One that has gone by now is what was asked for.)
                self.paused.told.units.iter().filter(|u| ids.contains(&u.id)).map(|u| Call::End(u.id)).collect()
            }
        };
        let is_unused = self.shell[i].client.as_ref().is_some_and(|c| self.activation.presses.is_unused_on(c));
        let press = self.paused.press.filter(|(n, _)| is_unused && *n == self.activation.presses.number());
        let (Some((_, at)), Some((_, since))) = (press, self.paused.seen.as_ref()) else {
            tracing::info!("an order about the paused apps is not taken: no press of the person's is on the question");
            return self.memory_refused(i);
        };
        if at.saturating_duration_since(*since) < SETTLED {
            tracing::info!("an order about the paused apps is not taken: the press began too soon");
            return;
        }
        if self.shell[i].client.as_ref().is_some_and(|c| self.activation.presses.take(c)) && !calls.is_empty() {
            self.guard_order(calls);
        }
    }

    fn memory_refused(&mut self, i: usize) {
        self.feed_event(i, &serde_json::json!({"memory": "refused"}));
    }

    fn guard_order(&mut self, calls: VecDeque<Call>) {
        self.paused.ending.extend(calls.iter().filter_map(|c| if let Call::End(id) = c { Some(*id) } else { None }));
        self.feed_memory();
        if let Some(orders) = &mut self.paused.orders {
            orders.calls.extend(calls);
            return;
        }
        let made = self.paused.socket.as_deref().ok_or(io::ErrorKind::NotFound.into()).and_then(connect);
        let made = made.and_then(|stream| self.guard_line(stream, Comp::guard_answers)).and_then(|mut line| {
            line.say(&calls[0].message())?;
            Ok(line)
        });
        let line = match made {
            Ok(line) => line,
            Err(e) => return self.orders_over(calls, true, &e.to_string()),
        };
        let number = line.number;
        self.paused.orders = Some(Orders { line, calls, is_refused: false });
        let late = self.handle.insert_source(Timer::from_duration(ANSWERS_WITHIN), move |_, _, state| {
            if let Some(orders) = state.paused.orders.take_if(|o| o.line.number == number) {
                state.orders_over(orders.calls, true, "no answer");
            }
            TimeoutAction::Drop
        });
        if let Err(e) = late {
            tracing::warn!("the memory guard's answer is waited for without an end: {e}");
        }
    }

    /// One answer for each order: the next is sent then.
    fn guard_answers(&mut self, number: u64) -> bool {
        let Some(mut orders) = self.paused.orders.take_if(|o| o.line.number == number) else { return false };
        let heard = match orders.line.hear() {
            Ok(heard) => heard,
            Err(why) => {
                self.orders_over(orders.calls, true, &why);
                return false;
            }
        };
        for message in heard {
            let is_done = serde_json::from_slice::<serde_json::Value>(&message).is_ok_and(|v| v.get("error").is_none());
            if let Some(call) = orders.calls.pop_front().filter(|_| !is_done) {
                tracing::info!("the memory guard refuses {call:?}");
                orders.is_refused = true;
                if let Call::End(id) = call {
                    self.paused.ending.remove(&id);
                }
            }
            let Some(next) = orders.calls.front() else {
                self.orders_over(VecDeque::new(), orders.is_refused, "refused");
                return false;
            };
            if let Err(e) = orders.line.say(&next.message()) {
                self.orders_over(orders.calls, true, &e.to_string());
                return false;
            }
        }
        self.paused.orders = Some(orders);
        true
    }

    /// `left`: those that were not answered.
    fn orders_over(&mut self, left: VecDeque<Call>, is_refused: bool, why: &str) {
        for call in left {
            if let Call::End(id) = call {
                self.paused.ending.remove(&id);
            }
        }
        if is_refused {
            tracing::warn!("an order to the memory guard: {why}");
            if let Some(i) = self.memory_piece() {
                self.memory_refused(i);
            }
            self.feed_memory();
        }
    }
}

/// Whether a layer surface is the one that its piece's file names for the question.
fn is_the_questions(state: &Comp, layer: &smithay::desktop::LayerSurface) -> bool {
    state.memory_piece().is_some_and(|i| crate::launcher::is_of(state, layer, i, state.shell[i].memory.as_deref()) == Some(true))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_unit_is_the_first_below_the_slices_that_are_paused() {
        let own = |below: &str| format!("/user.slice/user-1000.slice/user@1000.service/{below}");
        for (below, unit) in [
            ("app.slice/app-org.example.A-1.scope", Some("app-org.example.A-1.scope")),
            ("app.slice/app-x.slice/x.service/inner.scope/leaf", Some("x.service")),
            // (An X11 app's server, which is the client here: the guard pauses it with the app.)
            (r"app.slice/app-rouge\x2dx11.slice/rouge-x11@org.example.A-1.service", Some("rouge-x11@org.example.A-1.service")),
            ("user.slice/libpod-1.scope/container", Some("libpod-1.scope")),
            ("background.slice/y.service", Some("y.service")),
            ("session.slice/rouge-compositor.service", None),
            ("init.scope", None),
            ("app.slice", None),
            ("app.slice/app-x.slice", None),
        ] {
            assert_eq!(unit_of(&own(below)), unit, "{below}");
        }
        for none in ["", "/", "/user.slice/user-1000.slice/session-2.scope", "/system.slice/a.service", "/app.slice/a.scope"] {
            assert_eq!(unit_of(none), None, "{none}");
        }
    }

    #[test]
    fn what_the_guard_says_is_read_and_bounded() {
        let unit = |id: u64, name: &str, app: &str| format!(r#"{{"id":{id},"app":{app},"name":"{name}","kind":"app","bytes":5,"yours":true}}"#);
        let others = r#"{"id":0,"app":null,"name":null,"kind":"others","bytes":7,"yours":false}"#;
        let state = |units: &str| format!(r#"{{"parameters":{{"paused":true,"enough":false,"units":[{units}]}},"continues":true}}"#);
        let is = told(state(&format!("{},{others}", unit(3, "a.scope", "\"org.example.A\""))).as_bytes()).unwrap();
        let a = Unit { id: 3, app: Some("org.example.A".into()), name: "a.scope".into(), kind: "app", bytes: 5 };
        assert_eq!(is, Told { is_enough: false, units: vec![a], others: Some(7) });
        // An id that is none, and a kind that is not known.
        let is = told(state(&unit(3, "a.scope", "\"../a\"").replace("\"app\",\"bytes", "\"new\",\"bytes")).as_bytes()).unwrap();
        assert_eq!((is.units[0].app.as_deref(), is.units[0].kind), (None, "scope"));
        // No more than there may be, and no longer.
        let many: Vec<String> = (0..600).map(|n| unit(n, &"é".repeat(300), "null")).collect();
        let is = told(state(&many.join(",")).as_bytes()).unwrap();
        assert_eq!((is.units.len(), is.units[0].name.len()), (UNITS_MAX, NAME_MAX - 1));
        for none in ["", "{}", "[]", r#"{"parameters":{}}"#, r#"{"error":"com.rougeos.MemoryGuard.NotAllowed","parameters":{}}"#] {
            assert!(told(none.as_bytes()).is_err(), "{none}");
        }
    }

    #[test]
    fn messages_are_taken_whole() {
        let mut heard = b"a\0bc\0d".to_vec();
        assert_eq!(messages(&mut heard), [b"a".to_vec(), b"bc".to_vec()]);
        assert_eq!(heard, b"d");
        assert!(messages(&mut heard).is_empty());
        heard.push(0);
        assert_eq!(messages(&mut heard), [b"d".to_vec()]);
        assert!(heard.is_empty());
    }

    #[test]
    fn a_word_is_one_of_three() {
        let said = |line: &str| serde_json::from_str::<Say>(line).ok();
        assert_eq!(said(r#"{"memory":"end","ids":["4711","4712"]}"#), Some(Say::End { ids: vec!["4711".into(), "4712".into()] }));
        assert_eq!(said(r#"{"memory":"goOn"}"#), Some(Say::GoOn {}));
        assert_eq!(said(r#"{"memory":"drawn","n":7}"#), Some(Say::Drawn { n: 7 }));
        for none in [r#"{"memory":"end"}"#, r#"{"memory":"goOn","ids":[]}"#, r#"{"memory":"end","ids":[4711]}"#, r#"{"memory":"stop"}"#, r#"{"memory":"drawn"}"#, r#"{"memory":"drawn","n":-1}"#] {
            assert_eq!(said(none), None, "{none}");
        }
        assert_eq!(Call::End(4711).message().last(), Some(&0));
    }
}
