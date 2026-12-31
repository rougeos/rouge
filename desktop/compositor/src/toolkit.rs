//! Which toolkit draws a client's windows, and how far that toolkit scrolls
//! (T755, D222; measured in docs/toolkits.md).
//!
//! No protocol says it. The one place that does is what the client's
//! process has mapped: its toolkit's library, or for Chromium and Electron,
//! whose engine is part of the program, the engine's own data file. The mark
//! is the file's name, never its folder (a sandbox has it elsewhere), and
//! never the app's name.
//!
//! - **When.** Read once for a client, at its first window. That window's
//!   first configure waits for the answer, `WAIT` at most, so that whatever
//!   depends on the toolkit is right from the first configure on. An answer
//!   that comes later is not used: unknown, for as long as the client lives.
//! - **Where.** On a thread of its own. The kernel gives a process's list
//!   under that process's own memory lock, so the read can wait for as long
//!   as the process likes: an app in a sandbox must not hold the desktop by
//!   it. At most `READS` are in progress, `READS_EACH` of them for one app;
//!   one more is not started, and its client is unknown.
//! - **GPUI** maps nothing that tells it, so for a client that nothing else
//!   classes its program's file is read too (gpui.rs). That takes longer than a
//!   first window may wait, so nothing waits: the client is unknown until the
//!   answer, and from its next stroke GPUI's (`stroke_begins`).
//! - **What a client gains by a false mark.** It can only lie about itself:
//!   how far its own content scrolls, how large its own windows are shown
//!   (app_scale.rs), and whether the release of a first click on it waits a
//!   moment (first_click.rs). For a person who has added a typing method also:
//!   it is offered text input, and learns with that when a method is turned
//!   on or off while it has the keyboard; and with GTK 4's mark its keys come
//!   as text.
//! - **Ours** is an app of our framework, by its native module, whatever else
//!   it has mapped. **Unknown** is everything else. Both get what the protocol
//!   says, unchanged (`is_corrected`), and each has a name of its own, so that
//!   what is done for one is not done for the other unasked.
//!
//! **Read once more, as an app connects,** for a person who has added a typing
//! method (T1922, typing.rs): whether text may be put in its fields
//! (`Marks::takes_text`; docs/proposals/text-insert.md, section 3). Of the
//! toolkits only Qt takes an offer that comes later, so the connection waits
//! for the answer before it is let in, `WAIT_TO_COME` at most (`comes`). That is too
//! early for the toolkit itself: Electron's data file is not there yet.

use std::{
    collections::HashMap,
    io::Read,
    os::unix::net::UnixStream,
    sync::Mutex,
    time::{Duration, Instant},
};

use smithay::reexports::{
    calloop::{
        channel::{self, Sender},
        timer::{TimeoutAction, Timer},
    },
    wayland_server::{Client, Resource, protocol::wl_surface::WlSurface},
};

use crate::{
    clients::Key,
    launched::Process,
    state::{ClientState, Comp},
};

/// How long a window's first configure waits for the answer.
const WAIT: Duration = Duration::from_millis(100);
/// And a connection, before it is let in. Longer: on a busy computer a read can take over 100 ms, and what is not known
/// by then never is, for as long as the app runs. Nobody waits but that app.
const WAIT_TO_COME: Duration = Duration::from_secs(1);
/// Reads in progress at most, of everyone and of one app.
const READS: usize = 32;
const READS_EACH: usize = 4;
/// No more of a process's list than this is read (the largest measured, a
/// browser's, is 173 KB).
const LIST_MAX: u64 = 4 << 20;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Toolkit {
    #[default]
    Unknown,
    /// Our framework: it scrolls and glides by itself, a point for a point.
    Ours,
    Gtk4,
    Gtk3,
    /// wxWidgets on GTK 3: GTK 3 in all but the steps it counts in (`steps`).
    Wx,
    QtWidgets,
    QtQuick,
    /// Qt Quick's controls drawn by KDE's desktop style: its scroll views go
    /// by a wheel's angle, its bare lists by the distance.
    QtKde,
    Firefox,
    /// Zed's toolkit, which apps are written in too (gpui.rs).
    Gpui,
    /// And Electron, which is Chromium's engine.
    Chromium,
}

impl Toolkit {
    pub fn name(self) -> &'static str {
        match self {
            Toolkit::Unknown => "unknown",
            Toolkit::Ours => "ours",
            Toolkit::Gtk4 => "gtk4",
            Toolkit::Gtk3 => "gtk3",
            Toolkit::Wx => "wx",
            Toolkit::QtWidgets => "qt-widgets",
            Toolkit::QtQuick => "qt-quick",
            Toolkit::QtKde => "qt-kde",
            Toolkit::Firefox => "firefox",
            Toolkit::Chromium => "chromium",
            Toolkit::Gpui => "gpui",
        }
    }

    /// Whether a finger's scroll to it is divided and glided by us. To the
    /// others it goes as the protocol says, its stop at the lift.
    pub fn is_corrected(self) -> bool {
        !matches!(self, Toolkit::Unknown | Toolkit::Ours)
    }

    /// How many points its content moves for one point of a finger's scroll,
    /// in a window this tall (in the client's own points). A finger's scroll
    /// is divided by it, so that the same stroke moves every app's content
    /// as far.
    pub fn points(self, height: f64) -> f64 {
        match self {
            Toolkit::Unknown | Toolkit::Ours | Toolkit::QtQuick | Toolkit::QtKde => 1.0,
            Toolkit::Gtk4 => 2.5,
            // Its step follows the size of what scrolls, which only the app
            // knows: the window's height is close where the page fills it.
            // Never outside what was measured (windows of 200 to 700).
            Toolkit::Gtk3 | Toolkit::Wx => (height.max(0.0).powf(2.0 / 3.0) / 10.0).clamp(3.4, 7.9),
            Toolkit::QtWidgets => 6.0,
            Toolkit::Firefox => 4.0,
            Toolkit::Chromium => 12.0,
            // Zed's. Sonora 0.55.2's own copy makes it 4.5 (docs/toolkits.md, "GPUI").
            Toolkit::Gpui => 3.0,
        }
    }

    /// The steps a finger's distance is sent in, so many to a point of the
    /// app's own: as fine as the protocol carries. But wxWidgets counts in
    /// whole 120ths of a wheel's click, of which GTK 3 makes 12 a point, and
    /// drops what is left of one at each movement: a slow scroll moved
    /// nothing. A quarter point is three of them (T1881; one of them, a 12th,
    /// is not a number the protocol carries).
    pub fn steps(self) -> f64 {
        if self == Toolkit::Wx { 4.0 } else { 256.0 }
    }

    /// For a toolkit that reads a wheel's angle beside a finger's distance:
    /// the units sent for each point (a wheel's click is 120), as
    /// `axis_value120` in the same frame. Without it Qt works out 12 a point,
    /// which KDE's scroll views and Qt's widgets turn into 6 points; with 2
    /// they move 1 (docs/toolkits.md, "KDE's apps").
    pub fn wheel_units(self) -> Option<f64> {
        (self == Toolkit::QtKde).then_some(2.0)
    }
}

/// The marks found in a process's list.
#[derive(Default)]
struct Marks {
    gtk4: bool,
    gtk3: bool,
    widgets: bool,
    quick: bool,
    /// Quick's own controls, which a program written in QML draws with.
    controls: bool,
    /// Qt's web engine.
    web_engine: bool,
    /// KDE's desktop style for Quick's controls.
    kde_style: bool,
    /// KDE's platform theme, which loads the library of Quick's controls into every app.
    kde_theme: bool,
    /// Quick's controls as a program in QML takes them in, by their module.
    controls_module: bool,
    firefox: bool,
    chromium: bool,
    embedded: bool,
    /// It draws its own windows, whatever else it maps.
    own_drawing: bool,
    /// wxWidgets, drawing with GTK 3.
    wx: bool,
    /// A library that brings SDL into apps whose windows are GTK's.
    brings_sdl: bool,
    /// What makes the connection in GTK 3, in Qt and in our framework.
    gdk3: bool,
    qt_wayland: bool,
    ours: bool,
}

impl Marks {
    /// One line of the list (proc_pid_maps(5)): the file is what follows the
    /// five columns.
    fn line(&mut self, line: &str) {
        let Some(slash) = line.find('/') else { return };
        let name = line[slash..].rsplit('/').next().unwrap_or("");
        match name {
            n if n.starts_with("libgtk-4.so") => self.gtk4 = true,
            n if n.starts_with("libgtk-3.so") => self.gtk3 = true,
            n if n.starts_with("libQt6Widgets.so") => self.widgets = true,
            n if n.starts_with("libQt6Quick.so") => self.quick = true,
            n if n.starts_with("libQt6QuickControls2.so") => self.controls = true,
            n if n.starts_with("libQt6WebEngineCore.so") => self.web_engine = true,
            n if n.starts_with("libqqc2desktopstyleplugin.so") => self.kde_style = true,
            n if n.starts_with("KDEPlasmaPlatformTheme") => self.kde_theme = true,
            n if n.starts_with("libqtquickcontrols2plugin.so") => self.controls_module = true,
            n if n.starts_with("libxul.so") => self.firefox = true,
            n if n.starts_with("chrome_100_percent.pak") => self.chromium = true,
            n if n.starts_with("libcef.so") => self.embedded = true,
            n if n.starts_with("libdecor") || n.starts_with("libSDL") => self.own_drawing = true,
            // It plays sounds with SDL, so that says nothing of its windows.
            n if n.starts_with("libwx_gtk3") => self.wx = true,
            // GIMP's image library, GEGL, loads two plugins that need it.
            n if n.starts_with("libgegl-0") => self.brings_sdl = true,
            n if n.starts_with("libgdk-3.so") => self.gdk3 = true,
            n if n.starts_with("libQt6WaylandClient.so") => self.qt_wayland = true,
            "kit_node_host.node" => self.ours = true,
            _ => {}
        }
    }

    /// Whether this was tried with text put in its fields: by the library that makes the connection.
    /// Not with SDL, whose games say that a text field is there, nor with what it and others draw a
    /// title bar with.
    fn takes_text(&self) -> bool {
        let is_tried = self.gdk3 || self.gtk4 || self.qt_wayland || self.firefox || self.ours || (self.chromium && !self.embedded);
        is_tried && !self.own_drawing
    }

    /// Whether it leaves accents to us once it is offered text input: GTK 4 does. Not what has GTK 4 for its
    /// dialogs alone.
    fn leaves_accents(&self) -> bool {
        self.takes_text() && self.toolkit() == Toolkit::Gtk4 && !self.qt_wayland
    }

    fn toolkit(&self) -> Toolkit {
        // Ours before all: what else it has mapped draws none of its windows.
        if self.ours {
            return Toolkit::Ours;
        }
        // Chromium's engine inside another program (our own web view): that
        // program takes the scroll, not the engine's window.
        if self.embedded {
            return Toolkit::Unknown;
        }
        // Both browsers map GTK 3 for their dialogs, and Qt does for GTK's
        // look, so GTK 3 is the last asked. libdecor maps it to draw a title
        // bar for a program that is not GTK's (SDL's are such programs).
        if self.firefox {
            return Toolkit::Firefox;
        }
        if self.chromium {
            return Toolkit::Chromium;
        }
        // Before the web engine and the widgets: the angle it is sent moves
        // those 1 for 1 too, and leaves a bare list what it is.
        if self.kde_style {
            return Toolkit::QtKde;
        }
        // Qt's web engine takes the wheel's angle as widgets do, 6 points
        // for one, and has no glide of its own (docs/toolkits.md).
        if self.web_engine {
            return Toolkit::QtWidgets;
        }
        match (self.widgets, self.quick) {
            // Which of the two draws what is under the pointer cannot be
            // told, and a wrong division makes a page six times too slow.
            // Under KDE's theme that library says nothing by itself (T2534): an app of widgets was
            // taken for unknown, and a finger scrolled it six times too far.
            (true, true) if self.controls && (!self.kde_theme || self.controls_module) => return Toolkit::Unknown,
            // Quick's library beside widgets is mostly KDE's style for them
            // (Breeze), which asks for it: every app of widgets that wears
            // it maps both. The programs in QML that were looked at map
            // Quick's controls too (docs/toolkits.md, "KDE's apps").
            (true, _) => return Toolkit::QtWidgets,
            (false, true) => return Toolkit::QtQuick,
            (false, false) => {}
        }
        if self.gtk4 {
            return Toolkit::Gtk4;
        }
        if self.gtk3 && self.wx {
            return Toolkit::Wx;
        }
        if self.gtk3 && (self.brings_sdl || !self.own_drawing) { Toolkit::Gtk3 } else { Toolkit::Unknown }
    }
}

fn marks_of(list: &str) -> Marks {
    let mut marks = Marks::default();
    list.lines().for_each(|l| marks.line(l));
    marks
}

/// Reads a process's list. A process that does not let itself be read has no
/// marks, as one that has gone.
fn read(pid: libc::pid_t) -> Marks {
    let mut list = Vec::new();
    match std::fs::File::open(format!("/proc/{pid}/maps")).and_then(|f| f.take(LIST_MAX).read_to_end(&mut list)) {
        Ok(_) => marks_of(&String::from_utf8_lossy(&list)),
        Err(_) => Marks::default(),
    }
}

/// What is known of a client's toolkit (in its `ClientState`).
#[derive(Debug, Default)]
pub enum Known {
    #[default]
    NotAsked,
    /// Being read: the windows whose first configure waits for it.
    Asked(Vec<WlSurface>),
    Is(Toolkit),
    /// Unknown until the client's next stroke, then this: it was learnt late, and a stroke goes by one
    /// class from its first movement to its stop.
    Next(Toolkit),
}

/// An answer: of which read, and how long it took.
enum Answer {
    Mapped(u64, Marks, Duration),
    /// Of a program: whether it is GPUI's.
    Gpui(u64, bool, Duration),
}

/// Who waits for a read.
enum Waits {
    Client(Client),
    /// A connection that is not let in yet. None: it was, without the answer.
    Coming(Option<Box<(UnixStream, ClientState)>>),
}

/// The reads in progress, and where their answers come in.
pub struct Reads {
    answers: Option<Sender<Answer>>,
    /// Whose each is.
    of: HashMap<u64, (Waits, Option<Key>)>,
    last: u64,
    /// Test only (`ROUGE_COMPOSITOR_TEST_TOOLKIT_MS`): each read takes this
    /// much longer, as one a process holds would.
    pub slow: Duration,
    /// Whose program is being asked about (gpui.rs), and the thread that reads them, once one is.
    programs: HashMap<u64, Client>,
    scanner: Option<crate::gpui::Scanner>,
    /// Test only (`ROUGE_COMPOSITOR_TEST_GPUI_MS`): a program not read before takes this much longer.
    pub slow_gpui: Duration,
}

impl Reads {
    pub fn new(handle: &smithay::reexports::calloop::LoopHandle<'static, Comp>) -> Reads {
        let (tx, rx) = channel::channel();
        let answers = match handle.insert_source(rx, |event: channel::Event<Answer>, _, state: &mut Comp| {
            let (n, marks, took) = match event {
                channel::Event::Msg(Answer::Mapped(n, marks, took)) => (n, marks, took),
                channel::Event::Msg(Answer::Gpui(n, is, took)) => return state.toolkits.program_is(n, is, took),
                channel::Event::Closed => return,
            };
            match state.toolkits.of.remove(&n) {
                Some((Waits::Client(client), _)) => {
                    let toolkit = marks.toolkit();
                    state.toolkit_is(&client, toolkit, Some(took));
                    if toolkit == Toolkit::Unknown {
                        state.toolkits.ask_program(client);
                    }
                }
                Some((Waits::Coming(Some(coming)), _)) => {
                    let (stream, data) = *coming;
                    let (takes_text, leaves_accents) = (marks.takes_text(), marks.leaves_accents());
                    tracing::debug!("{:?} connects: text {} be put in its fields, read in {:.2} ms", data.process.and_then(Process::pid), if takes_text { "can" } else { "can't" }, took.as_secs_f64() * 1000.0);
                    state.let_in(stream, ClientState { takes_text, leaves_accents, ..data });
                }
                Some((Waits::Coming(None), _)) | None => {}
            }
        }) {
            Ok(_) => Some(tx),
            Err(e) => {
                tracing::error!("toolkits: every client's stays unknown: {e}");
                None
            }
        };
        Reads { answers, of: HashMap::new(), last: 0, slow: Duration::ZERO, programs: HashMap::new(), scanner: None, slow_gpui: Duration::ZERO }
    }

    /// Asks whether a client's program is GPUI's, and waits for nothing.
    fn ask_program(&mut self, client: Client) {
        let Some(pid) = client.get_data::<ClientState>().and_then(|d| d.process.and_then(Process::pid)) else { return };
        let Some(answers) = self.answers.clone() else { return };
        if self.scanner.is_none() {
            self.scanner = crate::gpui::Scanner::start(self.slow_gpui, move |n, is, took| {
                let _ = answers.send(Answer::Gpui(n, is, took));
            });
        }
        self.last += 1;
        if self.scanner.as_ref().is_some_and(|s| s.ask(self.last, pid)) {
            self.programs.insert(self.last, client);
        }
    }

    fn program_is(&mut self, n: u64, is_gpui: bool, took: Duration) {
        let Some(client) = self.programs.remove(&n) else { return };
        let Some(data) = client.get_data::<ClientState>() else { return };
        tracing::debug!("toolkit: {:?}'s program {} GPUI's, known in {:.0} ms", data.process.and_then(Process::pid), if is_gpui { "is" } else { "is not" }, took.as_secs_f64() * 1000.0);
        let mut now = known(&data.toolkit);
        if is_gpui && matches!(*now, Known::Is(Toolkit::Unknown)) {
            *now = Known::Next(Toolkit::Gpui);
        }
    }

    /// Starts reading a process, with a number for it. Who waits for that is given back if it is not
    /// started.
    fn start(&mut self, waits: Waits, key: Option<Key>, pid: libc::pid_t) -> Result<u64, Waits> {
        let room = self.of.len() < READS && self.of.values().filter(|(_, k)| *k == key).count() < READS_EACH;
        let Some(answers) = self.answers.clone().filter(|_| room) else { return Err(waits) };
        self.last += 1;
        let (n, slow) = (self.last, self.slow);
        let started = std::thread::Builder::new().name("toolkit".into()).stack_size(64 << 10).spawn(move || {
            let t = Instant::now();
            std::thread::sleep(slow);
            let marks = read(pid);
            let _ = answers.send(Answer::Mapped(n, marks, t.elapsed()));
        });
        if let Err(e) = &started {
            tracing::warn!("toolkits: a client's process is not read: {e}");
            return Err(waits);
        }
        self.of.insert(n, (waits, key));
        Ok(n)
    }
}

/// The toolkit of a surface's client. Known from before its first window's
/// first configure; unknown before.
pub fn of(surface: &WlSurface) -> Toolkit {
    surface.client().map_or(Toolkit::Unknown, |c| of_client(&c))
}

/// What is known of a surface's client, also what counts only from its next stroke: what the control
/// socket says.
pub fn learned(surface: &WlSurface) -> Toolkit {
    surface.client().and_then(|c| c.get_data::<ClientState>().map(|d| match *known(&d.toolkit) {
        Known::Is(t) | Known::Next(t) => t,
        _ => Toolkit::Unknown,
    })).unwrap_or_default()
}

/// A finger's stroke begins over this surface: what was learnt of its client counts from here.
pub fn stroke_begins(surface: &WlSurface) {
    let Some(client) = surface.client() else { return };
    let Some(data) = client.get_data::<ClientState>() else { return };
    let mut now = known(&data.toolkit);
    if let Known::Next(toolkit) = *now {
        *now = Known::Is(toolkit);
    }
}

/// Whether a surface's client leaves accents to us (accents.rs).
pub fn leaves_accents(surface: &WlSurface) -> bool {
    surface.client().is_some_and(|c| c.get_data::<ClientState>().is_some_and(|d| d.leaves_accents))
}

pub fn of_client(client: &Client) -> Toolkit {
    client.get_data::<ClientState>().map_or(Toolkit::Unknown, |d| match *known(&d.toolkit) {
        Known::Is(t) => t,
        _ => Toolkit::Unknown,
    })
}

fn known(of: &Mutex<Known>) -> std::sync::MutexGuard<'_, Known> {
    of.lock().unwrap_or_else(|e| e.into_inner())
}

impl Comp {
    /// A program has connected. It is let in now, or once it is known whether text may be put in its
    /// fields.
    pub fn comes(&mut self, stream: UnixStream, data: ClientState) {
        let Some(pid) = data.process.and_then(Process::pid).filter(|_| self.typing.is_offered()) else { return self.let_in(stream, data) };
        let key = crate::clients::key_of(&data);
        match self.toolkits.start(Waits::Coming(Some(Box::new((stream, data)))), key, pid) {
            Ok(n) => {
                let timer = self.handle.insert_source(Timer::from_duration(WAIT_TO_COME), move |_, _, state| {
                    state.comes_unread(n);
                    TimeoutAction::Drop
                });
                if let Err(e) = timer {
                    tracing::error!("toolkits: nothing ends the wait for one: {e}");
                    self.comes_unread(n);
                }
            }
            Err(Waits::Coming(Some(coming))) => self.let_in(coming.0, coming.1),
            Err(_) => {}
        }
    }

    /// The wait is over, if it was not before. The read goes on, and counts among the others.
    fn comes_unread(&mut self, n: u64) {
        if let Some((Waits::Coming(coming), _)) = self.toolkits.of.get_mut(&n)
            && let Some(coming) = coming.take()
        {
            tracing::info!("toolkit: {:?} not read within {} ms as it connects: no text is put in its fields", coming.1.process.and_then(Process::pid), WAIT_TO_COME.as_millis());
            self.let_in(coming.0, coming.1);
        }
    }

    /// A window asks for its first configure: whether its client's toolkit is
    /// known by now. If not, it is asked for, and the configure is sent when
    /// the answer is in (`toolkit_is`).
    pub fn toolkit_first(&mut self, surface: &WlSurface) -> bool {
        let Some(client) = surface.client() else { return true };
        let Some(data) = client.get_data::<ClientState>() else { return true };
        let mut now = known(&data.toolkit);
        match &mut *now {
            Known::Is(_) | Known::Next(_) => return true,
            Known::Asked(waiting) => {
                if !waiting.contains(surface) {
                    waiting.push(surface.clone());
                }
                return false;
            }
            Known::NotAsked => {}
        }
        // The shell's pieces are ours. (Their connections have no process.)
        let started = data.process.and_then(Process::pid).is_some_and(|pid| self.toolkits.start(Waits::Client(client.clone()), crate::clients::key_of(data), pid).is_ok());
        if !started {
            *now = Known::Is(Toolkit::Unknown);
            return true;
        }
        *now = Known::Asked(vec![surface.clone()]);
        drop(now);
        let its = client.clone();
        let timer = self.handle.insert_source(Timer::from_duration(WAIT), move |_, _, state| {
            state.toolkit_is(&its, Toolkit::Unknown, None);
            TimeoutAction::Drop
        });
        if let Err(e) = timer {
            tracing::error!("toolkits: nothing ends the wait for one: {e}");
            self.toolkit_is(&client, Toolkit::Unknown, None);
        }
        false
    }

    /// The answer for a client, or the end of the wait for it (`took` None):
    /// the first of the two counts, and its windows get their first
    /// configure.
    fn toolkit_is(&mut self, client: &Client, toolkit: Toolkit, took: Option<Duration>) {
        let Some(data) = client.get_data::<ClientState>() else { return };
        let mut now = known(&data.toolkit);
        let Known::Asked(waiting) = &mut *now else { return };
        let waiting = std::mem::take(waiting);
        *now = Known::Is(toolkit);
        drop(now);
        self.scale_by_toolkit(data, toolkit, &waiting);
        match took {
            Some(t) => tracing::debug!("toolkit: {} for {:?}, read in {:.2} ms", toolkit.name(), data.process.and_then(Process::pid), t.as_secs_f64() * 1000.0),
            None => tracing::info!("toolkit: {:?} not read within {} ms: unknown", data.process.and_then(Process::pid), WAIT.as_millis()),
        }
        for surface in waiting.iter().filter(|s| s.is_alive()) {
            crate::state::ensure_initial_configure(self, surface, false);
        }
        let _ = self.dh.flush_clients();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list(files: &[&str]) -> String {
        files.iter().map(|f| format!("ffff8000-ffff9000 r-xp 00000000 00:2a 1234                       {f}\n")).collect()
    }

    fn of_list(list: &str) -> Toolkit {
        marks_of(list).toolkit()
    }

    #[test]
    fn text_is_put_only_where_it_was_tried() {
        const GDK3: &str = "/usr/lib64/libgdk-3.so.0.2404.1";
        for (files, takes) in [
            (&[GDK3][..], true),
            (&["/app/lib/libQt6WaylandClient.so.6"], true),
            (&["/usr/lib64/firefox/libxul.so", GDK3], true),
            (&["/opt/x/chrome_100_percent.pak"], true),
            (&["/usr/lib/rouge/kit_node_host.node"], true),
            (&["/usr/lib/rouge/kit_node_host.node", "/usr/lib/rouge/libcef.so", "/usr/lib/rouge/chrome_100_percent.pak"], true),
            (&[], false),
            (&["/usr/lib64/libgtk-3.so.0"], false),
            (&["/usr/lib64/libgtk-4.so.1"], true),
            (&["/usr/lib64/libgtk-4.so.1", "/usr/lib64/libSDL3.so.0"], false),
            (&["/app/lib/libSDL2-2.0.so.0", GDK3], false),
            (&["/usr/lib64/libdecor-0.so.0", GDK3], false),
            (&["/opt/x/chrome_100_percent.pak", "/opt/x/libcef.so"], false),
        ] {
            assert_eq!(marks_of(&list(files)).takes_text(), takes, "{files:?}");
        }
    }

    #[test]
    fn accents_are_left_to_us_by_gtk_4_and_not_by_what_has_it_beside() {
        const GTK4: &str = "/usr/lib64/libgtk-4.so.1";
        assert!(marks_of(&list(&[GTK4])).leaves_accents());
        for beside in ["firefox/libxul.so", "chrome_100_percent.pak", "libQt6WaylandClient.so.6", "kit_node_host.node", "libSDL3.so.0", "libdecor-0.so.0"] {
            assert!(!marks_of(&list(&[GTK4, &format!("/usr/lib64/{beside}")])).leaves_accents(), "{beside}");
        }
    }

    #[test]
    fn a_library_is_a_mark_wherever_it_is() {
        assert_eq!(of_list(&list(&["/usr/lib64/libgtk-4.so.1.2200.5"])), Toolkit::Gtk4);
        assert_eq!(of_list(&list(&["/newroot/app/lib/libgtk-4.so.1 (deleted)"])), Toolkit::Gtk4);
        assert_eq!(of_list(&list(&["/home/a b/libgtk-4.so.1/libc.so.6"])), Toolkit::Unknown);
        assert_eq!(of_list(&list(&["/usr/lib64/libQt6Widgets.so.6"])), Toolkit::QtWidgets);
        assert_eq!(of_list(&list(&["/usr/lib64/libQt6Quick.so.6", "/usr/lib64/libQt6QuickControls2.so.6"])), Toolkit::QtQuick);
    }

    #[test]
    fn our_apps_are_their_own_whatever_else_they_map() {
        const OURS: &str = "/usr/lib/rouge/kit_node_host.node";
        for beside in [&[][..], &["/usr/lib64/libgtk-3.so.0"], &["/usr/lib64/libgtk-4.so.1"], &["/opt/x/libcef.so", "/opt/x/chrome_100_percent.pak"]] {
            let files: Vec<_> = beside.iter().copied().chain([OURS]).collect();
            assert_eq!(of_list(&list(&files)), Toolkit::Ours, "{beside:?}");
        }
    }

    #[test]
    fn our_apps_and_unknown_ones_get_the_scroll_as_it_is() {
        for toolkit in [Toolkit::Unknown, Toolkit::Ours] {
            assert!(!toolkit.is_corrected(), "{toolkit:?}");
            assert_eq!((toolkit.points(500.0), toolkit.wheel_units()), (1.0, None), "{toolkit:?}");
        }
        assert!(Toolkit::Gtk4.is_corrected() && Toolkit::QtQuick.is_corrected());
        assert!(Toolkit::Gpui.is_corrected() && Toolkit::Gpui.points(500.0) == 3.0);
    }

    #[test]
    fn a_browser_wins_over_the_gtk_it_maps() {
        assert_eq!(of_list(&list(&["/usr/lib64/libgtk-3.so.0", "/usr/lib64/firefox/libxul.so"])), Toolkit::Firefox);
        assert_eq!(of_list(&list(&["/usr/lib64/libgtk-3.so.0", "/opt/any name/chrome_100_percent.pak"])), Toolkit::Chromium);
        assert_eq!(of_list(&list(&["/usr/lib64/libgtk-3.so.0", "/usr/lib64/libQt6Widgets.so.6"])), Toolkit::QtWidgets);
    }

    /// What KDE's apps had open at their first window (Flathub, KDE's runtime
    /// 6.11, 2026-12-23): the files that tell them apart, by their names.
    #[test]
    fn kde_s_style_does_not_hide_that_an_app_is_of_widgets() {
        const WIDGETS: &str = "/usr/lib/libQt6Widgets.so.6.11.3";
        const QUICK: &str = "/usr/lib/libQt6Quick.so.6.11.3";
        const QML: &str = "/usr/lib/libQt6Qml.so.6.11.3";
        const BREEZE: &str = "/usr/lib/plugins/styles/breeze6.so";
        const CONTROLS: &str = "/usr/lib/libQt6QuickControls2.so.6.11.3";
        const QUICK_WIDGETS: &str = "/usr/lib/libQt6QuickWidgets.so.6.11.3";
        const WEB_ENGINE: &str = "/usr/lib/libQt6WebEngineCore.so.6.11.3";
        const KIRIGAMI: &str = "/usr/lib/libKirigami.so.6.33.0";
        const KDE_STYLE: &str = "/usr/lib/qml/org/kde/desktop/private/libqqc2desktopstyleplugin.so";
        const THEME: &str = "/usr/lib/plugins/platformthemes/KDEPlasmaPlatformTheme6.so";
        const MODULE: &str = "/usr/lib/qml/QtQuick/Controls/libqtquickcontrols2plugin.so";
        for (apps, files, toolkit) in [
            ("KCalc, Kate, Okular, Gwenview", &[WIDGETS, QUICK, QML, BREEZE][..], Toolkit::QtWidgets),
            ("Ark, qBittorrent", &[WIDGETS], Toolkit::QtWidgets),
            ("Dolphin", &[WIDGETS, QUICK, QML, BREEZE, QUICK_WIDGETS], Toolkit::QtWidgets),
            ("Falkon", &[WIDGETS, QUICK, QUICK_WIDGETS, WEB_ENGINE], Toolkit::QtWidgets),
            ("Angelfish", &[WIDGETS, QUICK, QML, BREEZE, CONTROLS, KIRIGAMI, WEB_ENGINE, KDE_STYLE], Toolkit::QtKde),
            ("A program in QML with web pages, its controls not KDE's", &[WIDGETS, QUICK, QML, CONTROLS, WEB_ENGINE], Toolkit::QtWidgets),
            ("Koko, Marknote, Kongress, Elisa", &[WIDGETS, QUICK, QML, CONTROLS, KIRIGAMI, KDE_STYLE], Toolkit::QtKde),
            ("Kirigami without KDE's style", &[WIDGETS, QUICK, QML, CONTROLS, KIRIGAMI], Toolkit::Unknown),
            ("KClock", &[WIDGETS, QUICK, QML, BREEZE, CONTROLS], Toolkit::Unknown),
            ("Filelight, Elisa", &[WIDGETS, QUICK, QML, CONTROLS], Toolkit::Unknown),
            // With KDE's platform theme (T2534).
            ("KCalc, Dolphin with the theme", &[WIDGETS, QUICK, QML, BREEZE, CONTROLS, THEME], Toolkit::QtWidgets),
            ("A program in QML with its own style, with the theme", &[WIDGETS, QUICK, QML, CONTROLS, THEME, MODULE], Toolkit::Unknown),
            ("A program in QML with KDE's style, with the theme", &[WIDGETS, QUICK, QML, CONTROLS, THEME, MODULE, KDE_STYLE], Toolkit::QtKde),
        ] {
            assert_eq!(of_list(&list(files)), toolkit, "{apps}");
            let backwards: Vec<_> = files.iter().rev().copied().collect();
            assert_eq!(of_list(&list(&backwards)), toolkit, "{apps}, in another order");
        }
    }

    #[test]
    fn what_cannot_be_told_is_unknown() {
        assert_eq!(of_list(&list(&["/app/chrome_100_percent.pak", "/app/libcef.so"])), Toolkit::Unknown);
        assert_eq!(of_list("ffff8000-ffff9000 rw-p 00000000 00:00 0                          [stack]\n"), Toolkit::Unknown);
        assert_eq!(of_list(""), Toolkit::Unknown);
    }

    #[test]
    fn gtk_3_mapped_for_a_title_bar_is_not_the_app_s() {
        assert_eq!(of_list(&list(&["/usr/lib64/libgtk-3.so.0"])), Toolkit::Gtk3);
        assert_eq!(of_list(&list(&["/usr/lib64/libdecor-0.so.0", "/usr/lib64/libdecor/plugins-1/libdecor-gtk.so", "/usr/lib64/libgtk-3.so.0"])), Toolkit::Unknown);
        assert_eq!(of_list(&list(&["/app/lib/libSDL2-2.0.so.0", "/usr/lib64/libgtk-3.so.0"])), Toolkit::Unknown);
        assert_eq!(of_list(&list(&["/app/lib/libSDL3.so.0", "/usr/lib64/libgtk-4.so.1"])), Toolkit::Gtk4);
        // wxWidgets maps SDL for its sounds.
        let wx = ["/app/lib/libwx_gtk3u_core-3.4.so.0", "/usr/lib/libSDL3.so.0", "/usr/lib/libgtk-3.so.0"];
        assert_eq!(of_list(&list(&wx)), Toolkit::Wx);
        assert_eq!(of_list(&list(&[wx[0], wx[2]])), Toolkit::Wx);
        assert_eq!(of_list(&list(&wx[..2])), Toolkit::Unknown);
        assert_eq!(of_list(&list(&["/app/lib/libwx_gtk2u_core-3.0.so.0", wx[1], wx[2]])), Toolkit::Unknown, "not drawing with GTK 3");
        // GIMP, as it was at its first window.
        let gimp = ["/app/lib/libgegl-0.4.so.0", "/usr/lib/libSDL2-2.0.so.0", "/usr/lib/libSDL3.so.0", "/usr/lib/libdecor-0.so.0", "/usr/lib/libgtk-3.so.0"];
        assert_eq!(of_list(&list(&gimp)), Toolkit::Gtk3);
        assert_eq!(of_list(&list(&gimp[..4])), Toolkit::Unknown, "without GTK 3");
        assert_eq!(of_list(&list(&gimp[1..])), Toolkit::Unknown, "without its library");
    }

    #[test]
    fn gtk3_follows_the_windows_height_within_what_was_measured() {
        for (height, points) in [(200.0, 3.42), (350.0, 4.966), (500.0, 6.3), (700.0, 7.884)] {
            assert!((Toolkit::Gtk3.points(height) - points).abs() < 0.01, "{height}: {}", Toolkit::Gtk3.points(height));
        }
        assert_eq!(Toolkit::Gtk3.points(0.0), 3.4);
        assert_eq!(Toolkit::Gtk3.points(4000.0), 7.9);
    }

    #[test]
    fn our_own_process_is_unknown_and_one_that_is_not_there_too() {
        assert_eq!(read(std::process::id() as libc::pid_t).toolkit(), Toolkit::Unknown);
        assert_eq!(read(libc::pid_t::MAX).toolkit(), Toolkit::Unknown);
    }
}
