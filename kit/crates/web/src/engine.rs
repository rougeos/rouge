//! The framework's side of a web engine that is a program of its own: starts it with the first page
//! of the app, ends it after the last, and keeps every view through both and through a crash.
//!
//! One [`Engine`] an app, whatever number of windows it has. Nothing here waits for the program:
//! each call sends a message or changes a list and returns. Two threads belong to a program while it
//! runs. One reads what it says. The other starts it, watches the time limits, and ends it.
//!
//! - It is started by the first page, and never by itself after it ended: a page that was stopped
//!   comes back when it is reloaded.
//! - It ends [`IDLE`] after the last page closed. Asked to end, it has [`GRACE`]; then it is killed,
//!   with all that it started.
//! - When it has not answered for [`ANSWER`] its pages say so ([`Standing::Silent`]), and what a
//!   person does over them meanwhile is not done later. After [`SILENCE`] without that same answer
//!   the engine is ended. Nothing is asked of an engine that is left alone, so an idle app has no timer.

use std::collections::{HashMap, HashSet, VecDeque};
use std::ffi::OsString;
use std::io;
use std::mem::replace;
#[cfg(target_os = "linux")]
use std::os::fd::AsRawFd;
use std::path::PathBuf;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError, mpsc};
use std::thread::{Builder, JoinHandle};
use std::time::{Duration, Instant};

#[cfg(target_os = "linux")]
use kit_core::surface::DmabufPlane;
use kit_core::surface::{Alpha, Caret, Cursor, CursorPicture, Edit, Frame, FrameHandle, Input, Layer, Painter, SurfaceClient, SurfaceHold, SurfaceHost, SurfaceSize, painter, WheelPhase};

use crate::ViewOptions;
use crate::folder::{self, Folder};
use crate::pace::{Pace, Step};
use crate::line::message::{ADDRESS, Answer, Asks, CLIPPED, Cause, Command as Do, Editing, Ended, LIST, Life, Profile, TYPED, ToApp, ToEngine, fitting, lets_go, written, CursorParts};
use crate::line::closing::is_held_up;
use crate::line::{Arrived, End, Ledger, Line, NUMBER, PROFILES, Picture, Room, UNSEEN, Verdict, WAITING_BYTES, within};
#[cfg(target_os = "linux")]
use crate::line::{Opened, Pixels};
use crate::program::{Far, How, Program, way};
use crate::serve::{MOMENTUM_ENDS, OPEN_PAGES, PRESSES};

/// The most key presses of one page that may still come back unused.
const PRESSED: usize = 64;
/// How long the engine may take to answer before its pages say so.
pub const ANSWER: Duration = Duration::from_secs(5);
/// How long in all to wait for the engine's thread, independently of any page load.
pub const SILENCE: Duration = Duration::from_secs(30);
/// How long it may take to say its first word.
pub const START: Duration = Duration::from_secs(30);
/// How long it stays without a page.
pub const IDLE: Duration = Duration::from_secs(10);
/// How long it has to end by itself.
pub const GRACE: Duration = Duration::from_secs(3);
/// How long the drawing thread waits to hear whether a page has a use for a sideways stroke, once a stroke
/// (docs/web-view.md, "A sideways stroke", has the measurements). With no answer the stroke is the page's.
pub const STROKE: Duration = Duration::from_millis(100);

/// All that the engine's program gets of the app's variables.
#[cfg(target_os = "macos")]
const PASSED_ON: [&str; 8] = [
    // Where a person's fonts and settings for them are, their language and time, and files of the moment.
    "HOME", "TMPDIR", "LANG", "LC_ALL", "LC_CTYPE", "TZ", "__CF_USER_TEXT_ENCODING",
    // A trial's: switches.
    "KIT_WEB_FLAGS",
];
/// All that the engine's program gets of the app's variables.
#[cfg(target_os = "linux")]
const PASSED_ON: [&str; 12] = [
    // Where a person's fonts and settings for them are, and their language and time.
    "HOME", "XDG_CONFIG_HOME", "XDG_CACHE_HOME", "XDG_DATA_DIRS", "LANG", "LC_ALL", "LC_CTYPE", "TZ",
    // The graphics card, through the desktop it draws on.
    "XDG_RUNTIME_DIR", "WAYLAND_DISPLAY",
    // A trial's, never a package's: libraries that are not where the system keeps them, and switches.
    "LD_LIBRARY_PATH", "KIT_WEB_FLAGS",
];
/// Set for a trial, it lets the program's own errors through to the app's. They may hold addresses.
const ERRORS: &str = "KIT_WEB_ENGINE_ERRORS";
/// How far a picture may go past its view, in pixels a side: a graphics card rounds sizes up.
const SPARE: u32 = 64;
/// What a page is told when the engine's program never said its first word.
const NOT_STARTED: &str = "the web engine did not start";
/// How long the engine's start waits for the app's first window to say what draws it.
const PAINTER: Duration = Duration::from_secs(3);
/// How long the engine has to give what a copy or a cut asked for. A later answer is not taken.
const COPY_WITHIN: Duration = Duration::from_secs(2);
/// An engine that ends by itself sooner than this after its start is started once more, in software.
const SOON: Duration = Duration::from_secs(30);
/// Most lines a minute on pages' processes that ended, before one that says there were more.
const ENDED_LINES: u32 = 20;
/// The longest side of a page's own list, which may be larger than its view.
pub const POPUP: u32 = 4096;
/// The most parts of one text: 1 MiB, more than anybody writes at once, and far from what may wait for an engine.
const PARTS: usize = 64;
/// The most events of a page that wait to be heard: twice what an engine lets a page say (`serve::UNHEARD`).
const UNHEARD: u32 = 64;

/// Told when a view has something to say; [`View::hear`] then gives all of it. Any thread, and also before
/// the call that opens the view has returned; must not block.
pub type Wake = Arc<dyn Fn() + Send + Sync>;
/// Where the engine keeps its files. Asked at each start of its program, by a thread that may wait. With `None`
/// that start makes a folder of its own, which is gone with it.
pub type Keeps = Box<dyn Fn() -> Option<String> + Send + Sync>;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Standing {
    Live,
    /// The engine has not answered for a while. It may yet, and then the page is live again.
    Silent,
    /// The page's process, or the whole engine, is gone. The last picture stays; a reload brings it back.
    Stopped,
    /// It closed itself, or its opener did.
    Closed,
}

/// How a page is now.
#[derive(Clone, PartialEq)]
pub struct PageState {
    pub standing: Standing,
    /// The one that was asked for until the page shows a document. Empty when it cannot be known: a page may
    /// make one of any length.
    pub address: String,
    pub title: String,
    pub is_loading: bool,
    pub can_go_back: bool,
    pub can_go_forward: bool,
    /// Why the page did not get where it was going: set while the engine's page about that is what it shows,
    /// and for an address that was not opened at all. `address` stays the last document's.
    pub error: Option<PageError>,
    /// The newest failure that the engine told of, and whether its page about it is shown.
    failed: Option<PageError>,
    shows_error: bool,
}

/// An address that was not loaded, and the engine's word for why: for a log, not for a person.
#[derive(Clone, PartialEq, Debug)]
pub struct PageError {
    pub address: String,
    pub reason: String,
}

/// What a page does, in its order. Only the newest [`PageState`] waits, where an older one stood.
#[derive(Clone, PartialEq)]
pub enum Event {
    State(PageState),
    /// Milliseconds from opening the view to its surface receiving the page’s first main picture.
    FirstPicture { ms: f64 },
    LoadFailed { address: String, reason: String },
    /// To be answered with [`View::answer`], now or later.
    Question { question: u64, asks: Asks },
    /// The page opened another. To be answered with [`Engine::take`] or [`Engine::refuse`].
    Offered { offer: u64, address: String, from_press: bool },
    Visit { address: String },
    Download { download: u64, address: String, name: String },
    /// The last one.
    Closed,
}

pub struct Engine(Arc<Shared>);

/// One view. Dropped, it closes.
pub struct View {
    id: u64,
    shared: Arc<Shared>,
    /// Locked while the view gets a page: one at a time.
    place: Mutex<Place>,
}

/// What a view draws on, and who hears of that.
struct Place {
    host: Arc<dyn SurfaceHost>,
    client: Arc<Client>,
}

struct Shared {
    program: PathBuf,
    keeps: Keeps,
    /// These three are read from the app's variables once, by the thread that makes the engine: another could be
    /// setting one later on.
    variables: Vec<(&'static str, OsString)>,
    shows_errors: bool,
    /// The system's folder for files of the moment.
    moment: PathBuf,
    state: Mutex<State>,
    /// Wakes the thread that minds the program.
    minder: Condvar,
    /// Held while a surface is told of the pointer or cleared of it, so that the threads that do so do it in
    /// order. Taken before the state's lock, never with that one held.
    pointer: Mutex<()>,
    /// The time that the pace of pointer pictures goes by, where a check holds it.
    #[cfg(test)]
    clock: Mutex<Option<Instant>>,
    /// Wakes the drawing thread, which waits for the answer about a stroke.
    answered: Condvar,
}

#[derive(Default)]
struct State {
    run: Option<Run>,
    /// How many programs were started: the number of the newest.
    runs: u64,
    views: HashMap<u64, Slot>,
    /// The highest number given to a view, an offer, a question or a download. The engine's own begin again
    /// in each program, so nothing outside this file ever sees one of those.
    given: u64,
    /// The thread that minds the newest program. The next program waits for its end, as both use the same folder.
    before: Option<JoinHandle<()>>,
    /// Until when that thread sleeps; `None` when no limit runs.
    sleeps_until: Option<Instant>,
    has_quit: bool,
    journal: Journal,
    /// The checks' own wait for a stroke's answer, in place of [`STROKE`].
    stroke_wait: Option<Duration>,
    /// Whether an engine was started once more: once an app, and every program from then on draws in software.
    is_again: bool,
    /// The views that had a page in the program whose line closed by itself.
    lost: Vec<u64>,
}

/// A program at work.
struct Run {
    number: u64,
    line: Arc<Line<ToEngine, ToApp>>,
    ledger: Ledger,
    shown_by: HashMap<u32, u64>,
    offers: HashMap<u64, Offer>,
    questions: HashMap<u64, Question>,
    /// Keyed by the app's number. A save survives the loss of the page and its view.
    downloads: HashMap<u64, Download>,
    has_greeted: bool,
    /// The engine said in its hello that it takes [`MOMENTUM_ENDS`].
    takes_momentum_ends: bool,
    /// And [`PRESSES`].
    takes_presses: bool,
    /// Since when an answer, or the first word, is awaited.
    asked: Option<Instant>,
    /// Something was said since then, so the answer is followed by the next question.
    asks_again: bool,
    is_silent: bool,
    /// Since when it has no page.
    idle: Option<Instant>,
    /// The person's last copy or cut, until it is answered. One at a time: a new one takes its place.
    copying: Option<Copying>,
}

/// What an answer must fit to be taken: it is the only way from a page to the clipboard.
struct Copying {
    page: u32,
    ticket: u64,
    is_cut: bool,
    until: Instant,
    /// The parts that came, and how long they were on the line.
    text: String,
    length: usize,
}

/// What is the surface's to do.
enum ForSurface {
    Say(Arc<dyn SurfaceHold>, ToApp),
    /// A page's pointer picture, all its parts in.
    Picture(Arc<dyn SurfaceHold>, u32, Arc<CursorPicture>, u64),
    /// The page had no use for the press that the surface gave under this number.
    Unused(Arc<dyn SurfaceHold>, u64),
    Answers(Arc<dyn SurfaceHold>),
    /// The page does not answer: since the press that the surface gave under this number.
    Silent(Arc<dyn SurfaceHold>, u64),
    /// `cut`: the page and ticket of a cut, whose text goes from the page once the clipboard has it.
    Copy { surface: Arc<dyn SurfaceHold>, text: String, cut: Option<(u32, u64)> },
}

struct Offer {
    page: u32,
    state: PageState,
    /// Its opener's.
    profile: Profile,
    /// What this one opened before the app could take it, including when it has already closed.
    pending: VecDeque<Event>,
    bytes: usize,
}

type Finished = Box<dyn FnOnce(bool) + Send>;

struct Download {
    /// The number in this engine only.
    number: u64,
    finished: Option<Finished>,
}

/// One that waits for its answer. It goes with its page.
struct Question {
    /// Who was asked, and nobody else may answer.
    view: u64,
    page: u32,
    /// What the engine calls it.
    number: u64,
}

/// What is known of a view, in whatever program its page is.
struct Slot {
    /// Its page's own, taken just before the view gets that page and given up with it.
    hold: Option<Arc<dyn SurfaceHold>>,
    options: ViewOptions,
    wake: Wake,
    /// Its page in the program at work; none before it has one, and when it was stopped or closed.
    page: Option<u32>,
    size: SurfaceSize,
    /// The app wants the strokes that its page has no use for.
    wants_strokes: bool,
    /// How many strokes were asked about, and the answer that is awaited: the stroke's number and what came.
    strokes: u32,
    asked: Option<(u32, Option<bool>)>,
    /// It did not answer about a stroke in time: none is waited for until it has answered, or has a new document.
    is_late: bool,
    /// The key presses that the page may still say it had no use for: the engine's number and the surface's, the
    /// oldest first.
    presses: VecDeque<(u32, u64)>,
    pressed: u32,
    /// The largest it was while it had this page, in pixels: pictures of its older sizes are still on their way.
    largest: (u32, u32),
    has_focus: bool,
    /// The page's caret is in a password's field, as the engine last said.
    is_secret: bool,
    /// Whether a view shows it.
    is_shown: bool,
    state: PageState,
    opened: Instant,
    has_picture: bool,
    /// Of the pointer picture that the page says in parts.
    cursor_parts: CursorParts,
    /// The whole ones: the app takes no more of them than this lets it, whatever the engine sends.
    cursor_pace: Pace,
    pointer_number: u64,
    /// Its page went with an engine that is started once more: the view asks for it again when it is heard.
    is_to_return: bool,
    heard: VecDeque<Event>,
    /// How many of those the engine counts, and how long they were on the line.
    unheard: u32,
    unheard_bytes: usize,
    is_woken: bool,
}

/// What waits until nobody holds the state: telling the app may call back here, a surface gives pictures back
/// when it changes hands, and whoever reads our errors may be slow.
#[derive(Default)]
struct After {
    /// Of pages that are gone.
    ended: Vec<Arc<dyn SurfaceHold>>,
    /// Of pages that stopped in an engine that goes on. What such a page had open would stay until its reload.
    emptied: Vec<Arc<dyn SurfaceHold>>,
    /// Of pages that now show another document.
    moved_on: Vec<Arc<dyn SurfaceHold>>,
    wakes: Vec<Wake>,
    downloads: Vec<(Finished, bool)>,
    gone: Vec<Slot>,
    error: Option<String>,
}

impl After {
    fn tell(self, pointer: &Mutex<()>) {
        self.ended.iter().for_each(|hold| hold.stop());
        if !self.moved_on.is_empty() || !self.emptied.is_empty() {
            let _in_order = pointer.lock().unwrap_or_else(PoisonError::into_inner);
            for hold in &self.moved_on {
                hold.moved_on();
                hold.cursor(Cursor::Default);
            }
            for hold in &self.emptied {
                hold.moved_on();
                hold.popup(None);
                hold.cursor(Cursor::Default);
                hold.caret(None);
            }
        }
        self.wakes.iter().for_each(|wake| wake());
        for (finished, saved) in self.downloads {
            finished(saved);
        }
        if let Some(error) = &self.error {
            eprintln!("kit: {error}");
        }
    }
}

/// The journal's line on an engine's program that went by itself. `status` is `waitpid`'s.
fn engine_ended(status: Option<i32>, ran: Duration) -> String {
    let how = match status {
        Some(status) if libc::WIFSIGNALED(status) => format!("signal {}", libc::WTERMSIG(status)),
        Some(status) => format!("exit code {}", libc::WEXITSTATUS(status)),
        None => "not over yet".into(),
    };
    format!("the web engine ended by itself: {how}, after {:.1} s", ran.as_secs_f32())
}

/// Whether the engine is to draw its pages without shared textures. An app that has not said by `limit` is
/// taken to draw in software: a picture copied where it need not be costs little.
fn drawn_in_software(painter: impl Fn() -> Painter, is_wanted: impl Fn() -> bool, limit: Duration) -> bool {
    let from = Instant::now();
    while painter() == Painter::NotYet && from.elapsed() < limit && is_wanted() {
        std::thread::sleep(Duration::from_millis(10));
    }
    matches!(painter(), Painter::Software | Painter::NotYet)
}

/// Whether someone ended the program: the person, the system for its memory, or a sign-out. A program that
/// is not over yet counts too, as nothing says how it ends.
fn is_by_force(status: Option<i32>) -> bool {
    status.is_none_or(|status| libc::WIFSIGNALED(status) && [libc::SIGKILL, libc::SIGTERM, libc::SIGINT, libc::SIGHUP].contains(&libc::WTERMSIG(status)))
}

/// The journal's lines on pages' processes that ended. An engine says when they do, so there is a most.
#[derive(Default)]
struct Journal {
    /// Since when `ends` are counted.
    since: Option<Instant>,
    ends: u32,
}

impl Journal {
    fn line(&mut self, Ended { cause, code }: Ended, now: Instant) -> Option<String> {
        if self.since.is_none_or(|since| now.duration_since(since) >= Duration::from_secs(60)) {
            *self = Journal { since: Some(now), ends: 0 };
        }
        self.ends = self.ends.saturating_add(1);
        if self.ends > ENDED_LINES {
            return (self.ends == ENDED_LINES + 1).then(|| "more web pages' processes ended, and are not written here for now".into());
        }
        let cause = match cause {
            Cause::Crashed => "crashed",
            Cause::Killed => "killed",
            Cause::OutOfMemory => "out of memory",
            Cause::DidNotStart => "did not start",
            Cause::Abnormal => "ended abnormally",
            Cause::Unknown => "unknown",
        };
        Some(format!("a web page's process ended: {cause}, code {code}"))
    }
}

impl PageState {
    fn new(address: String) -> PageState {
        PageState { standing: Standing::Live, address, title: String::new(), is_loading: true, can_go_back: false, can_go_forward: false, error: None, failed: None, shows_error: false }
    }

    /// True when the page stops with this.
    #[allow(clippy::too_many_arguments)]
    fn take(&mut self, life: Life, address: Option<String>, title: String, is_loading: bool, back: bool, forward: bool, shows_error: bool) -> bool {
        let standing = match life {
            Life::Live => Standing::Live,
            Life::Crashed => Standing::Stopped,
            Life::Closed => Standing::Closed,
        };
        // A page that has not shown a document yet has no address: the one it was asked for stays, for a reload.
        let address = address.unwrap_or_else(|| std::mem::take(&mut self.address));
        let stops = standing == Standing::Stopped && self.standing != Standing::Stopped;
        // Another document took the engine's page about a failure, or a new loading what was not opened at all.
        let is_over = !shows_error && (self.shows_error || (is_loading && !self.is_loading));
        let failed = self.failed.take().filter(|_| !(self.shows_error && !shows_error));
        let error = if shows_error { failed.clone() } else { self.error.take().filter(|_| !is_over) };
        *self = PageState { standing, address, title, is_loading, can_go_back: back, can_go_forward: forward, error, failed, shows_error };
        stops
    }

    /// The engine tells of a failure. True when it is already what the page shows.
    fn fails(&mut self, error: PageError) -> bool {
        if self.shows_error {
            self.error = Some(error.clone());
        }
        self.failed = Some(error);
        self.shows_error
    }
}

impl Engine {
    /// `program` is looked up at each start, so one that was replaced is used from the next start on.
    pub fn new(program: PathBuf, keeps: Keeps) -> Engine {
        let variables = PASSED_ON.iter().filter_map(|n| Some((*n, std::env::var_os(n)?))).collect();
        let shows_errors = std::env::var_os(ERRORS).is_some_and(|v| v == "1");
        Engine(Arc::new(Shared { program, keeps, variables, shows_errors, moment: std::env::temp_dir(), state: Mutex::default(), minder: Condvar::new(), pointer: Mutex::default(), #[cfg(test)] clock: Mutex::default(), answered: Condvar::new() }))
    }

    /// Opens a page that draws into `host`.
    pub fn open(&self, host: Arc<dyn SurfaceHost>, options: ViewOptions, wake: Wake) -> View {
        let view = self.view(host, options, wake);
        view.attach(&view.place(), true);
        self.0.with(|s, after| self.0.give_page(s, view.id, after));
        view
    }

    /// Takes a page that was offered. `None` when it is not on offer any more. What it did meanwhile
    /// is heard after this; that it has closed already is in its state.
    pub fn take(&self, offer: u64, host: Arc<dyn SurfaceHost>, wake: Wake) -> Option<View> {
        // Before the surface changes hands.
        if self.0.lock().run.as_ref().is_none_or(|r| !r.offers.contains_key(&offer)) {
            return None;
        }
        let view = self.view(host, ViewOptions::default(), wake);
        view.attach(&view.place(), true);
        // Dropped again when the page has closed since.
        self.0.with(|s, after| {
            let run = s.run.as_mut()?;
            let Offer { page, state, profile, pending, bytes } = run.offers.remove(&offer)?;
            let closed = matches!(pending.back(), Some(Event::Closed));
            if !closed && !run.ledger.adopt(page) {
                return None;
            }
            let slot = s.views.get_mut(&view.id)?;
            (slot.state, slot.options.profile) = (state, profile);
            if closed {
                slot.leave(after);
            } else {
                slot.page = Some(page);
                slot.unheard = pending.len() as u32;
                slot.unheard_bytes = bytes;
            }
            for event in pending {
                slot.tell(event, after);
            }
            if !closed {
                self.0.give_page(s, view.id, after);
            }
            Some(())
        })?;
        Some(view)
    }

    pub fn refuse(&self, offer: u64) {
        self.0.with(|s, _| {
            s.refuse(offer);
            self.0.settle(s);
        });
    }

    /// Start a download that was offered, into a fresh file the app provides. The answer may come
    /// on any thread. False also when the engine has gone in the meantime.
    pub fn save(&self, download: u64, path: String, finished: impl FnOnce(bool) + Send + 'static) {
        self.0.with(|s, after| {
            let item = s.run.as_mut().and_then(|r| r.downloads.get_mut(&download));
            if let Some(item) = item.filter(|i| i.finished.is_none())
                && written(&path) <= ADDRESS && path.starts_with('/') && !path.contains('\0')
            {
                let number = item.number;
                item.finished = Some(Box::new(finished));
                self.0.say(s, ToEngine::Save { download: number, path });
            } else {
                s.refuse_download(download);
                after.downloads.push((Box::new(finished), false));
                self.0.settle(s);
            }
        });
    }

    /// Before a save this declines the offer. During a save it asks the engine to stop it.
    pub fn cancel(&self, download: u64) {
        self.0.with(|s, _| {
            if let Some(run) = &mut s.run {
                let is_saving = run.downloads.get(&download).is_some_and(|d| d.finished.is_some());
                run.cancel(download);
                // Even with its last page gone, a save still needs the engine's answer.
                if is_saving {
                    self.0.ask(s);
                }
            }
            self.0.settle(s);
        });
    }

    /// Asks the engine to end, for an app that is about to. Waits for nothing: an engine whose app
    /// is gone ends by itself.
    pub fn quit(&self) {
        self.0.with(|s, after| {
            s.has_quit = true;
            if let Some(run) = s.run.take() {
                run.line.send(ToEngine::End, vec![]).ok();
                after.downloads.extend(run.downloads.into_values().filter_map(|d| Some((d.finished?, false))));
            }
            self.0.minder.notify_all();
        });
    }

    /// A view without a page.
    fn view(&self, host: Arc<dyn SurfaceHost>, options: ViewOptions, wake: Wake) -> View {
        let shared = self.0.clone();
        let id = shared.with(|s, _| {
            s.given += 1;
            s.views.insert(s.given, Slot::new(options, wake));
            s.given
        });
        let client = Arc::new(Client { id, shared: shared.clone() });
        View { id, shared, place: Mutex::new(Place { host, client }) }
    }
}

impl View {
    fn place(&self) -> MutexGuard<'_, Place> {
        self.place.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Takes the surface for the page that the view is about to get. A hold for each page: nothing that the one
    /// before left there, or that comes late of it, is over the next one. Its last picture stays for a reload only.
    /// Nothing else is locked here, as the surface gives pictures back.
    fn attach(&self, place: &Place, is_elsewhere: bool) {
        let hold = place.host.clone().attach(place.client.clone());
        if is_elsewhere {
            hold.clear();
        }
        // The surface tells each new size by itself, and one may come between the question and this. So it is
        // asked until it is the one that was told last.
        let mut told = None;
        while let Some(size) = place.host.size().filter(|size| told != Some(*size)) {
            place.client.resized(size);
            told = Some(size);
        }
        self.shared.with(|s, after| {
            // One that was closed meanwhile leaves the surface once this is over.
            if let Some(slot) = s.views.get_mut(&self.id) {
                after.ended.extend(slot.hold.replace(hold));
            }
        });
    }

    /// Whether the strokes that the page has no use for are for what is around the view
    /// ([`SurfaceClient::is_free_stroke`]). Off until it is asked for: the page is then watched from here on.
    pub fn set_free_strokes(&self, is_wanted: bool) {
        self.shared.with(|s, _| {
            let Some(slot) = s.views.get_mut(&self.id) else { return };
            slot.wants_strokes = is_wanted;
            if let (true, Some(run), Some(page)) = (is_wanted, &s.run, slot.page) {
                run.line.send(ToEngine::Watch { page }, vec![]).ok();
            }
        });
    }

    pub fn state(&self) -> Option<PageState> {
        self.shared.lock().views.get(&self.id).map(|v| v.state.clone())
    }

    /// What the page did since the last call.
    pub fn hear(&self) -> VecDeque<Event> {
        let is_to_return = self.shared.lock().views.get_mut(&self.id).is_some_and(|slot| {
            std::mem::take(&mut slot.is_to_return) && slot.page.is_none() && slot.state.standing == Standing::Stopped
        });
        if is_to_return {
            self.reload();
        }
        let mut s = self.shared.lock();
        let State { views, run, .. } = &mut *s;
        let Some(slot) = views.get_mut(&self.id) else { return VecDeque::new() };
        slot.is_woken = false;
        let count = replace(&mut slot.unheard, 0);
        slot.unheard_bytes = 0;
        if let (Some(run), Some(page), true) = (run, slot.page, count > 0) {
            run.line.send(ToEngine::Heard { page, count }, vec![]).ok();
        }
        std::mem::take(&mut slot.heard)
    }

    pub fn go(&self, address: &str) {
        if written(address) > ADDRESS {
            return self.shared.with(|s, after| {
                if let Some(slot) = s.views.get_mut(&self.id) {
                    slot.refuses(TOO_LONG, after);
                }
            });
        }
        self.load(Some(address), |page| ToEngine::Go { page, address: address.into() });
    }

    pub fn back(&self) {
        self.command(Do::Back);
    }

    pub fn forward(&self) {
        self.command(Do::Forward);
    }

    pub fn stop(&self) {
        self.command(Do::Stop);
    }

    /// Also brings back a page that stopped or closed. For an engine that does not answer it is the
    /// way out: that one is ended, with every page in it, and this page opens in a new one.
    pub fn reload(&self) {
        self.load(None, |page| ToEngine::Do { page, what: Do::Reload });
    }

    /// The page is about to show something else: what was on its way to what it shows stops.
    fn moves_on(&self) {
        let hold = self.shared.with(|s, _| {
            let slot = s.views.get_mut(&self.id)?;
            slot.forget_pointer();
            slot.hold.clone()
        });
        if let Some(hold) = hold {
            hold.moved_on();
            let _in_order = self.shared.pointer.lock().unwrap_or_else(PoisonError::into_inner);
            hold.cursor(Cursor::Default);
        }
    }

    /// Asks the page of this view for it. A view without one gets a new page, at `address` or where it was.
    fn load(&self, address: Option<&str>, ask: impl FnOnce(u32) -> ToEngine) {
        self.moves_on();
        // Told when nothing at all is locked: the app may ask for the next page at once.
        let mut after = After::default();
        {
            let place = self.place();
            let is_elsewhere = {
                let s = &mut *self.shared.lock();
                // One that was closed ends no engine under the others.
                let Some(slot) = s.views.get(&self.id) else { return };
                let is_elsewhere = address.is_some_and(|a| a != slot.state.address);
                if address.is_none() && s.run.as_ref().is_some_and(|r| r.is_silent) {
                    // Not as closed by the program: it is ours that ends it, and the journal says nothing of it.
                    self.shared.stop(s, End::Broken("it does not answer"), &mut after);
                }
                if let Some(page) = s.views.get(&self.id).and_then(|v| v.page) {
                    return self.shared.say(s, ask(page));
                }
                is_elsewhere
            };
            self.attach(&place, is_elsewhere);
            let s = &mut *self.shared.lock();
            if let Some(slot) = s.views.get_mut(&self.id) {
                slot.state = PageState::new(address.map_or_else(|| slot.state.address.clone(), String::from));
                self.shared.give_page(s, self.id, &mut after);
            }
        }
        after.tell(&self.shared.pointer);
    }

    /// Runs a script in the page (tests, measurements). False for one that is longer than the line takes.
    pub fn script(&self, script: &str) -> bool {
        let fits = written(script) <= ADDRESS;
        if fits {
            self.to_page(|page| ToEngine::Script { page, script: script.into() });
        }
        fits
    }

    /// Answers a question of this page. Once: a second answer goes nowhere.
    pub fn answer(&self, question: u64, answer: Answer) {
        self.shared.with(|s, _| {
            let Some(run) = &mut s.run else { return };
            if run.questions.get(&question).is_none_or(|q| q.view != self.id) {
                return;
            }
            if let Some(Question { number, .. }) = run.questions.remove(&question).filter(|q| run.ledger.answer(q.number)) {
                run.line.send(ToEngine::Answer { question: number, answer }, vec![]).ok();
            }
        });
    }

    /// Closes the page; once this has returned its surface gets nothing more of it.
    pub fn close(&self) {
        self.shared.with(|s, after| {
            let Some(slot) = s.views.remove(&self.id) else { return };
            if let (Some(run), Some(page)) = (&mut s.run, slot.page) {
                run.forget(page);
                if run.ledger.close(page) {
                    run.line.send(ToEngine::Close { page }, vec![]).ok();
                }
            }
            // Nobody will hear of these any more.
            for event in &slot.heard {
                match event {
                    Event::Offered { offer, .. } => s.refuse(*offer),
                    Event::Download { download, .. } => s.refuse_download(*download),
                    _ => {}
                }
            }
            self.shared.settle(s);
            self.shared.answered.notify_all();
            after.gone.push(slot);
        });
        // By its client, as the hold is gone with a page that stopped. The surface may be taken right now for a page
        // that this view was about to get: this waits for that.
        let place = self.place();
        place.host.leave(&*place.client);
    }

    /// Whether a view shows the page now. A page that none shows keeps running, draws nothing and has no
    /// keyboard; its surface keeps the last picture, and loses the list, cursor and caret it had there.
    pub fn show(&self, on: bool) {
        let hold = self.shared.with(|s, _| {
            let slot = s.views.get_mut(&self.id).filter(|slot| slot.is_shown != on)?;
            slot.is_shown = on;
            slot.forget_pointer();
            let had_focus = !on && replace(&mut slot.has_focus, false);
            let (page, hold) = (slot.page?, slot.hold.clone());
            if had_focus {
                self.shared.say(s, ToEngine::Input { page, input: Input::Focus { on: false } });
            }
            self.shared.say(s, ToEngine::Show { page, on });
            hold.filter(|_| !on)
        });
        // With nothing held, as the surface gives pictures back.
        if let Some(hold) = hold {
            hold.moved_on();
            self.shared.clear(&*hold);
        }
    }

    fn command(&self, what: Do) {
        if what != Do::Stop {
            self.moves_on();
        }
        self.to_page(|page| ToEngine::Do { page, what });
    }

    fn to_page(&self, message: impl FnOnce(u32) -> ToEngine) {
        self.shared.with(|s, _| {
            if let Some(page) = s.views.get(&self.id).and_then(|v| v.page) {
                self.shared.say(s, message(page));
            }
        });
    }
}

impl Drop for View {
    fn drop(&mut self) {
        self.close();
    }
}

const TOO_LONG: &str = "the address is too long";
const TOO_MANY: &str = "too many profiles are open";

/// Takes from a surface what a page had put there beside its picture.
fn clear(surface: &dyn SurfaceHold) {
    surface.popup(None);
    surface.cursor(Cursor::Default);
    surface.caret(None);
}

// ---------------------------------------------------------------------------------------------
// The surface's side

struct Client {
    id: u64,
    shared: Arc<Shared>,
}

impl SurfaceClient for Client {
    fn resized(&self, size: SurfaceSize) {
        let size = within(size);
        self.shared.with(|s, _| {
            let Some(slot) = s.views.get_mut(&self.id) else { return };
            if replace(&mut slot.size, size) == size {
                return;
            }
            let (now, most) = (size.pixels(), slot.largest);
            slot.largest = (now.0.max(most.0), now.1.max(most.1));
            if let (Some(run), Some(page)) = (&s.run, slot.page) {
                run.line.send(ToEngine::Resize { page, size }, vec![]).ok();
            }
        });
    }

    fn takes_keys(&self) -> bool {
        self.shared.lock().views.get(&self.id).is_some_and(|v| v.state.standing == Standing::Live)
    }

    fn takes_free_strokes(&self) -> bool {
        self.shared.lock().views.get(&self.id).is_some_and(|v| v.wants_strokes)
    }

    fn is_free_stroke(&self, movement: Input) -> bool {
        let shared = &self.shared;
        let mut s = shared.lock();
        let State { views, run, .. } = &mut *s;
        // Nothing is waited for of an engine that would not answer.
        let slot = views.get_mut(&self.id).filter(|v| v.wants_strokes && v.state.standing == Standing::Live);
        let Some((slot, page)) = slot.and_then(|v| v.page.map(|page| (v, page))).filter(|_| run.as_ref().is_some_and(|r| r.has_greeted && !r.is_silent)) else {
            drop(s);
            self.input(movement);
            return false;
        };
        slot.strokes = slot.strokes.wrapping_add(1);
        let stroke = slot.strokes;
        slot.asked = Some((stroke, None));
        let is_late = slot.is_late;
        let until = Instant::now() + s.stroke_wait.unwrap_or(STROKE);
        shared.say(&mut s, ToEngine::Stroke { page, stroke, input: movement });
        // Asked all the same, as its answer is how it is known to answer again.
        if is_late {
            return false;
        }
        let is_free = loop {
            let answer = s.views.get(&self.id).filter(|v| v.page == Some(page)).and_then(|v| v.asked.filter(|a| a.0 == stroke));
            match (answer, until.checked_duration_since(Instant::now())) {
                (Some((_, None)), Some(left)) => s = shared.answered.wait_timeout(s, left).unwrap_or_else(PoisonError::into_inner).0,
                // One that is found once the time is up is not used.
                (answer, left) => break left.is_some() && answer.and_then(|a| a.1) == Some(true),
            }
        };
        if let Some(slot) = s.views.get_mut(&self.id).filter(|v| v.page == Some(page)) {
            slot.is_late = slot.asked == Some((stroke, None));
            if !slot.is_late {
                slot.asked = None;
            }
        }
        is_free
    }

    fn input(&self, input: Input) {
        self.shared.with(|s, _| {
            let Some(slot) = s.views.get_mut(&self.id) else { return };
            if let Input::Focus { on } = input {
                slot.has_focus = on;
            }
            let (Some(run), Some(page)) = (&s.run, slot.page) else { return };
            // Not kept for later while the engine does not answer, or has not begun.
            if (run.has_greeted && !run.is_silent) || lets_go(&input) {
                let Some(input) = as_taken(input, run.takes_momentum_ends) else { return };
                in_parts(input, |input| self.shared.say(s, ToEngine::Input { page, input }));
            }
        });
    }

    fn press(&self, number: u64, input: Input) {
        let is_asked = self.shared.with(|s, _| {
            let Some(slot) = s.views.get_mut(&self.id) else { return false };
            let Some((run, page)) = s.run.as_ref().zip(slot.page) else { return false };
            if !(run.takes_presses && run.has_greeted && !run.is_silent) {
                return false;
            }
            slot.pressed = slot.pressed.wrapping_add(1);
            let press = slot.pressed;
            if slot.presses.len() == PRESSED {
                slot.presses.pop_front();
            }
            slot.presses.push_back((press, number));
            self.shared.say(s, ToEngine::Press { page, press, input: input.clone() });
            true
        });
        // An engine of before takes the key all the same.
        if !is_asked {
            self.input(input);
        }
    }

    fn takes_edits(&self) -> bool {
        true
    }

    /// Only the person gets here, by a key or a menu in this process: so a copy is noted here, and nowhere
    /// else.
    fn edit(&self, edit: Edit) {
        self.shared.with(|s, _| {
            s.given += 1;
            let ticket = s.given;
            let Some(slot) = s.views.get(&self.id).filter(|v| v.state.standing == Standing::Live) else { return };
            let is_secret = slot.is_secret;
            let (Some(run), Some(page)) = (&mut s.run, slot.page) else { return };
            // Not kept for later, as other input.
            if !run.has_greeted || run.is_silent {
                return;
            }
            let edit = match edit {
                Edit::Copy | Edit::Cut => {
                    // A password gives nothing to the clipboard.
                    run.copying = (!is_secret).then(|| Copying { page, ticket, is_cut: edit == Edit::Cut, until: Instant::now() + COPY_WITHIN, text: String::new(), length: 0 });
                    match (is_secret, edit) {
                        (true, _) => return,
                        (false, Edit::Cut) => Editing::Cut { ticket },
                        (false, _) => Editing::Copy { ticket },
                    }
                }
                Edit::SelectAll => Editing::SelectAll,
                Edit::Undo => Editing::Undo,
                Edit::Redo => Editing::Redo,
            };
            self.shared.say(s, ToEngine::Edit { page, edit });
        });
    }

    fn paste(&self, text: &str) {
        // A part of what was copied, put in without a word, could pass for all of it.
        if written(text) > CLIPPED {
            eprintln!("kit: what was to be pasted into a web page is longer than it takes");
            return;
        }
        if !text.is_empty() {
            self.input(Input::Commit { text: text.into() });
        }
    }
}

/// The input as the engine can read it. One that did not say it takes the ends of the system's momentum
/// (none has said anything before its hello) is given all of it as momentum that moves, and nothing for an
/// end that moves nothing.
fn as_taken(mut input: Input, takes_momentum_ends: bool) -> Option<Input> {
    if let Input::Wheel { dx, dy, phase, .. } = &mut input
        && !takes_momentum_ends
        && matches!(phase, WheelPhase::MomentumBegan | WheelPhase::MomentumEnded)
    {
        if *phase == WheelPhase::MomentumEnded && *dx == 0.0 && *dy == 0.0 {
            return None;
        }
        *phase = WheelPhase::Momentum;
    }
    Some(input)
}

/// What an input method gives has no limit, and the line has one. A text that is written comes in parts, up
/// to [`PARTS`] of them. One that is still being composed is only shown, so its start is enough.
fn in_parts(input: Input, mut say: impl FnMut(Input)) {
    match input {
        Input::Commit { text } => {
            let mut rest = text.as_str();
            for _ in 0..PARTS {
                let (part, after) = rest.split_at(fitting(rest, TYPED).len());
                say(Input::Commit { text: part.into() });
                rest = after;
                if rest.is_empty() {
                    break;
                }
            }
        }
        Input::Compose { mut text, cursor, mut parts } => {
            text.truncate(fitting(&text, TYPED).len());
            let end = text.chars().count();
            parts.retain(|p| p.from < p.to && p.to <= end);
            parts.truncate(LIST);
            say(Input::Compose { text, cursor: cursor.min(end), parts });
        }
        input => say(input),
    }
}

/// Goes with a picture; dropped, the picture is the engine's again.
struct Held {
    shared: Arc<Shared>,
    run: u64,
    page: u32,
    picture: u64,
}

impl Drop for Held {
    fn drop(&mut self) {
        let mut s = self.shared.lock();
        let Some(run) = s.run.as_mut().filter(|r| r.number == self.run) else { return };
        if run.ledger.done(self.page, self.picture) {
            run.line.send(ToEngine::PictureDone { page: self.page, picture: self.picture }, vec![]).ok();
        }
    }
}

// ---------------------------------------------------------------------------------------------
// The state, and what changes it. A line that ended gives an error to whoever sends on it; the
// thread that reads it says so to the pages, so nobody else has to.

impl Slot {
    fn new(options: ViewOptions, wake: Wake) -> Slot {
        let state = PageState::new(options.url.clone());
        Slot {
            hold: None,
            options,
            wake,
            page: None,
            size: UNSEEN,
            wants_strokes: false,
            strokes: 0,
            asked: None,
            is_late: false,
            presses: VecDeque::new(),
            pressed: 0,
            largest: UNSEEN.pixels(),
            has_focus: false,
            is_secret: false,
            is_shown: true,
            state,
            opened: Instant::now(),
            has_picture: false,
            cursor_parts: CursorParts::default(),
            cursor_pace: Pace::default(),
            pointer_number: 0,
            is_to_return: false,
            heard: VecDeque::new(),
            unheard: 0,
            unheard_bytes: 0,
            is_woken: false,
        }
    }

    /// An address that is not opened at all: the page says so, and keeps what it shows.
    fn refuses(&mut self, reason: &str, after: &mut After) {
        self.state.error = Some(PageError { address: String::new(), reason: reason.into() });
        self.tell(Event::State(self.state.clone()), after);
        self.tell(Event::LoadFailed { address: String::new(), reason: reason.into() }, after);
    }

    fn tell(&mut self, event: Event, after: &mut After) {
        let older = self.heard.iter_mut().find(|e| matches!((e, &event), (Event::State(_), Event::State(_))));
        match older {
            Some(older) => *older = event,
            None => self.heard.push_back(event),
        }
        if !replace(&mut self.is_woken, true) {
            after.wakes.push(self.wake.clone());
        }
    }

    /// Nothing of the page's pointer picture is to come any more: one that is on its way to the surface has an
    /// older number than the slot from now on.
    fn forget_pointer(&mut self) {
        self.pointer_number += 1;
        self.cursor_parts = CursorParts::default();
        self.cursor_pace.forget();
    }

    /// Its page is gone, and with it its hold on the surface, what the engine counts and whatever could be
    /// answered. What the page did is still to be heard, and so is a window that it opened: that one outlives it, as on
    /// the web.
    fn leave(&mut self, after: &mut After) {
        (self.page, self.is_secret, self.is_late, self.asked) = (None, false, false, None);
        self.presses.clear();
        self.forget_pointer();
        after.ended.extend(self.hold.take());
        (self.unheard, self.unheard_bytes) = (0, 0);
        self.heard.retain(|e| !matches!(e, Event::Question { .. }));
    }

    fn stand(&mut self, standing: Standing, after: &mut After) {
        if self.state.standing != standing {
            self.state.standing = standing;
            self.state.is_loading &= standing != Standing::Stopped;
            self.tell(Event::State(self.state.clone()), after);
        }
    }
}

impl Run {
    fn new(number: u64, line: Arc<Line<ToEngine, ToApp>>) -> Run {
        Run {
            number,
            line,
            ledger: Ledger::default(),
            takes_presses: false,
            shown_by: HashMap::new(),
            offers: HashMap::new(),
            questions: HashMap::new(),
            downloads: HashMap::new(),
            has_greeted: false,
            takes_momentum_ends: false,
            asked: Some(Instant::now()),
            asks_again: false,
            is_silent: false,
            idle: None,
            copying: None,
        }
    }

    fn cancel(&mut self, download: u64) {
        let Some(item) = self.downloads.get(&download) else { return };
        self.line.send(ToEngine::Cancel { download: item.number }, vec![]).ok();
        if item.finished.is_none() {
            self.downloads.remove(&download);
        }
    }

    fn forget(&mut self, page: u32) {
        self.shown_by.remove(&page);
        self.questions.retain(|_, q| q.page != page);
        self.copying.take_if(|c| c.page == page);
    }
}

impl State {
    /// Whether a page of this profile may be opened beside those that are there, offered ones too.
    fn has_room(&self, profile: &Profile) -> bool {
        let shown = self.run.iter().flat_map(|run| run.shown_by.values()).filter_map(|id| self.views.get(id)).map(|v| &v.options.profile);
        let offered = self.run.iter().flat_map(|run| run.offers.values()).map(|o| &o.profile);
        let open: HashSet<&Profile> = shown.chain(offered).collect();
        open.contains(profile) || open.len() < PROFILES
    }

    fn refuse_download(&mut self, download: u64) {
        if let Some(run) = &mut self.run
            && run.downloads.get(&download).is_some_and(|item| item.finished.is_none())
        {
            run.cancel(download);
        }
    }

    fn refuse(&mut self, offer: u64) {
        let Some(run) = &mut self.run else { return };
        let mut refused = vec![offer];
        while let Some(offer) = refused.pop() {
            let Some(Offer { page, pending, .. }) = run.offers.remove(&offer) else { continue };
            if run.ledger.close(page) {
                run.line.send(ToEngine::Close { page }, vec![]).ok();
            }
            for event in pending {
                match event {
                    Event::Offered { offer, .. } => refused.push(offer),
                    Event::Download { download, .. } => run.cancel(download),
                    _ => {}
                }
            }
        }
    }
}

impl Shared {
    fn lock(&self) -> MutexGuard<'_, State> {
        // A panic of ours elsewhere is no reason to stop here too: each change below is whole.
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn with<R>(&self, f: impl FnOnce(&mut State, &mut After) -> R) -> R {
        let mut after = After::default();
        let result = f(&mut self.lock(), &mut after);
        after.tell(&self.pointer);
        result
    }

    /// Sends what the engine has to act on, and wants to know that it still does.
    fn say(&self, s: &mut State, message: ToEngine) {
        if let Some(run) = &s.run {
            run.line.send(message, vec![]).ok();
            self.ask(s);
        }
    }

    fn ask(&self, s: &mut State) {
        let Some(run) = &mut s.run else { return };
        // One question at a time, and the answer to it says nothing of what was sent after it.
        let mark = if run.has_greeted { run.ledger.ask() } else { None };
        let Some(mark) = mark else {
            run.asks_again = true;
            return;
        };
        run.line.send(ToEngine::StillThere { mark }, vec![]).ok();
        let now = Instant::now();
        run.asked = Some(now);
        if s.sleeps_until.is_none_or(|t| t > now + ANSWER) {
            self.minder.notify_all();
        }
    }

    /// The page that the view was offered, or a new one. Starts the program if none is at work.
    fn give_page(self: &Arc<Self>, s: &mut State, id: u64, after: &mut After) {
        let Some(slot) = s.views.get_mut(&id) else { return };
        slot.tell(Event::State(slot.state.clone()), after);
        // Before a program is started, which would have no page and nobody to end it.
        let address = slot.state.address.clone();
        if written(&address) > ADDRESS {
            slot.refuses(TOO_LONG, after);
            return slot.stand(Standing::Stopped, after);
        }
        // An offered page has its opener's, which is counted already.
        let (is_new, profile) = (slot.page.is_none(), slot.options.profile.clone());
        if is_new && !s.has_room(&profile) {
            let Some(slot) = s.views.get_mut(&id) else { return };
            slot.refuses(TOO_MANY, after);
            return slot.stand(Standing::Stopped, after);
        }
        if s.run.is_none() && !s.has_quit {
            s.run = self.start(s).ok();
        }
        let State { run, views, .. } = &mut *s;
        let Some(slot) = views.get_mut(&id) else { return };
        let Some(run) = run else { return slot.stand(Standing::Stopped, after) };
        let size = slot.size;
        slot.largest = size.pixels();
        let (page, message) = match slot.page {
            Some(page) => (page, ToEngine::Adopt { page, size }),
            None => {
                let Some(page) = run.ledger.open() else { return slot.stand(Standing::Stopped, after) };
                let profile = slot.options.profile.clone();
                (page, ToEngine::NewPage { page, address, transparent: slot.options.transparent, rate: slot.options.frame_rate, size, profile })
            }
        };
        slot.page = Some(page);
        let is_watched = slot.wants_strokes;
        run.shown_by.insert(page, id);
        if run.is_silent && slot.state.standing == Standing::Live {
            slot.stand(Standing::Silent, after);
        }
        let (has_focus, is_shown) = (slot.has_focus, slot.is_shown);
        self.say(s, message);
        if !is_shown {
            self.say(s, ToEngine::Show { page, on: false });
        }
        if is_watched {
            self.say(s, ToEngine::Watch { page });
        }
        if has_focus {
            self.say(s, ToEngine::Input { page, input: Input::Focus { on: true } });
        }
        self.settle(s);
    }

    /// Starts counting when the last page is gone, and stops when there is one again.
    fn settle(&self, s: &mut State) {
        let Some(run) = &mut s.run else { return };
        let is_idle = run.ledger.pages() == 0 && run.downloads.is_empty();
        if is_idle != run.idle.is_some() {
            run.idle = is_idle.then(Instant::now);
            self.minder.notify_all();
        }
    }

    /// The program at work is so no more: every page in it stops.
    fn stop(&self, s: &mut State, why: End, after: &mut After) {
        let Some(run) = s.run.take() else { return };
        run.line.end(why);
        after.downloads.extend(run.downloads.into_values().filter_map(|d| Some((d.finished?, false))));
        self.answered.notify_all();
        for id in run.shown_by.values() {
            if let Some(slot) = s.views.get_mut(id) {
                slot.leave(after);
                slot.heard.retain(|e| !matches!(e, Event::Offered { .. }));
                slot.stand(Standing::Stopped, after);
            }
        }
        self.minder.notify_all();
    }

    /// Stops the pages of a program that never said its first word, and tells each that.
    fn fail_start(&self, s: &mut State, why: End, after: &mut After) {
        let pages: Vec<u64> = s.run.iter().flat_map(|run| run.shown_by.values().copied()).collect();
        self.stop(s, why, after);
        for id in pages {
            if let Some(slot) = s.views.get_mut(&id) {
                let (address, reason) = (slot.state.address.clone(), NOT_STARTED.to_string());
                // The page's state says it too, as of an address that failed.
                slot.state.shows_error = true;
                slot.state.fails(PageError { address: address.clone(), reason: reason.clone() });
                slot.tell(Event::State(slot.state.clone()), after);
                slot.tell(Event::LoadFailed { address, reason }, after);
            }
        }
    }

    // -----------------------------------------------------------------------------------------
    // The program

    /// Its line is there at once and the program a moment later: what is said meanwhile waits in the line.
    fn start(self: &Arc<Self>, s: &mut State) -> io::Result<Run> {
        if is_held_up() {
            return Err(io::Error::other("what engines before it left is still being closed"));
        }
        let (ours, theirs) = way()?;
        let line = Arc::new(Line::held(ours));
        s.runs += 1;
        let number = s.runs;
        let (me, its) = (self.clone(), line.clone());
        // It is given the thread before it only once it is there itself. Without a thread nothing has changed.
        let (gives, before) = mpsc::channel();
        let minder = Builder::new().name("kit-web-minder".into()).spawn(move || me.mind(number, &its, theirs, before.recv().ok().flatten()))?;
        gives.send(s.before.replace(minder)).ok();
        let (me, its) = (self.clone(), line.clone());
        // Without this one the minder finds that its run is not the one at work, and starts nothing.
        Builder::new().name("kit-web-reader".into()).spawn(move || me.read(number, &its))?;
        Ok(Run::new(number, line))
    }

    /// The thread that starts the program and sees to its end.
    fn mind(&self, number: u64, line: &Line<ToEngine, ToApp>, theirs: Far, before: Option<JoinHandle<()>>) {
        if let Some(before) = before {
            before.join().ok();
        }
        // That takes a while, and so may a folder. The app may have quit since, or the page may be gone with a
        // reload.
        let is_at_work = || self.lock().run.as_ref().is_some_and(|r| r.number == number);
        let folder = is_at_work().then(|| (self.keeps)().map_or_else(|| folder::new(&self.moment), |path| Ok(Folder { path, is_new: false })));
        let folder = match folder.filter(|_| is_at_work()) {
            Some(Ok(folder)) => folder,
            Some(Err(_)) => {
                line.end(End::Broken("there is no folder for its files"));
                return;
            }
            None => {
                line.end(End::Closed);
                return;
            }
        };
        let software = cfg!(target_os = "linux") && drawn_in_software(painter, is_at_work, PAINTER);
        let again = self.lock().is_again;
        let software = software || again;
        line.begin(ToEngine::Hello { number: NUMBER, can: vec![crate::line::message::DOWNLOADS.into()], folder: folder.path.clone(), is_new: folder.is_new, software, again });
        let how = How { program: &self.program, variables: &self.variables, shows_errors: self.shows_errors };
        // The program's end is held until the reason is told: the thread that reads takes its closing for the end.
        let Ok(program) = Program::start(&how, &line.way, &theirs, Instant::now() + START) else {
            line.end(End::Broken("its program does not start"));
            return;
        };
        drop(theirs);
        let started = Instant::now();
        let mut was_asked = false;
        let mut after = After::default();
        let mut s = self.lock();
        while let Some(run) = s.run.as_mut().filter(|r| r.number == number) {
            let now = Instant::now();
            let answer = run.asked.filter(|_| !run.is_silent).map(|t| t + if run.has_greeted { ANSWER } else { START });
            // Only an outstanding StillThere counts. Its numbered answer clears both limits under this lock.
            let silence = run.asked.filter(|_| run.has_greeted && run.is_silent).map(|t| t + SILENCE);
            if silence.is_some_and(|t| t <= now) {
                self.stop(&mut s, End::Broken("it does not answer"), &mut after);
                was_asked = true;
                break;
            }
            let idle = run.idle.map(|t| t + IDLE);
            if idle.is_some_and(|t| t <= now) {
                run.line.send(ToEngine::End, vec![]).ok();
                s.run = None;
                was_asked = true;
                break;
            }
            if answer.is_some_and(|t| t <= now) {
                // One that has not said its first word in that time will say none: it is ended.
                if !run.has_greeted {
                    let mut after = After::default();
                    self.fail_start(&mut s, End::Broken("it does not answer"), &mut after);
                    drop(s);
                    after.tell(&self.pointer);
                    s = self.lock();
                    break;
                }
                s = self.fall_silent(s);
                continue;
            }
            let picture = s.views.values().filter_map(|slot| slot.cursor_pace.deadline()).min();
            let paced = self.now();
            if picture.is_some_and(|t| t <= paced) {
                drop(s);
                self.give_due(number);
                s = self.lock();
                continue;
            }
            // As long as it is until then by the pace's time.
            let picture = picture.map(|t| now + t.saturating_duration_since(paced));
            s = self.sleep(s, [answer, silence, idle, picture].into_iter().flatten().min());
        }
        let until = Instant::now() + GRACE;
        while line.ended().is_none() && Instant::now() < until {
            s = self.sleep(s, Some(until));
        }
        was_asked |= s.has_quit;
        drop(s);
        after.tell(&self.pointer);
        // Closed by the program and not for anything that we asked of it: it ends, or has ended, by itself.
        let went = !was_asked && line.ended() == Some(End::Closed);
        let ran = started.elapsed();
        // The thread that reads ends with the line, whatever the program does.
        line.end(End::Closed);
        let status = program.end();
        if went {
            eprintln!("kit: {}", engine_ended(status, ran));
            if ran < SOON && !is_by_force(status) {
                self.open_again();
            }
        }
    }

    /// The pages of an engine that ended soon after its start come back, in a new one that draws in software.
    /// Once an app: what ends that one too stays ended.
    fn open_again(&self) {
        let mut after = After::default();
        {
            let s = &mut *self.lock();
            if s.is_again || s.has_quit {
                return;
            }
            s.is_again = true;
            eprintln!("kit: the web engine is started once more, and draws without the graphics card");
            for id in std::mem::take(&mut s.lost) {
                if let Some(slot) = s.views.get_mut(&id).filter(|slot| slot.page.is_none()) {
                    slot.is_to_return = true;
                    // Said once more, so that the view is heard again.
                    slot.tell(Event::State(slot.state.clone()), &mut after);
                }
            }
        }
        after.tell(&self.pointer);
    }

    /// The engine does not answer. In one go for it and its pages: an answer that came between the two would
    /// leave them silent for good.
    fn fall_silent<'a>(&'a self, mut s: MutexGuard<'a, State>) -> MutexGuard<'a, State> {
        let mut after = After::default();
        if let Some(run) = &mut s.run {
            run.is_silent = true;
        }
        s.each_page(|slot| if slot.state.standing == Standing::Live { slot.stand(Standing::Silent, &mut after) });
        drop(s);
        after.tell(&self.pointer);
        self.lock()
    }

    fn sleep<'a>(&self, mut s: MutexGuard<'a, State>, until: Option<Instant>) -> MutexGuard<'a, State> {
        s.sleeps_until = until;
        match until {
            Some(t) => self.minder.wait_timeout(s, t.saturating_duration_since(Instant::now())).unwrap_or_else(PoisonError::into_inner).0,
            None => self.minder.wait(s).unwrap_or_else(PoisonError::into_inner),
        }
    }

    // -----------------------------------------------------------------------------------------
    // What the engine says

    /// The thread that reads.
    fn read(self: &Arc<Self>, number: u64, line: &Line<ToEngine, ToApp>) {
        let (mut buffer, mut room) = (Vec::new(), Room::default());
        let why = loop {
            match line.next(&mut buffer) {
                Err(why) => break why,
                Ok((message, files)) => {
                    if let Err(why) = self.take(number, message, files, &mut room) {
                        break line.end(why);
                    }
                }
            }
        };
        self.with(|s, after| {
            if let Some(run) = s.run.as_ref().filter(|r| r.number == number) {
                let has_greeted = run.has_greeted;
                // In words of ours, with nothing in them that a page wrote.
                after.error = Some(match why {
                    End::Closed => "the web engine is gone".into(),
                    End::OtherNumber(n) => format!("the web engine speaks number {n}, and this app {NUMBER}"),
                    End::Broken(rule) => format!("the web engine was ended: {rule}"),
                });
                if why == End::Closed {
                    s.lost = s.run.as_ref().map(|r| r.shown_by.values().copied().collect()).unwrap_or_default();
                    s.lost.retain(|id| s.views.get(id).is_some_and(|slot| slot.state.standing != Standing::Stopped));
                }
                if has_greeted {
                    self.stop(s, why, after);
                } else {
                    self.fail_start(s, why, after);
                }
            }
            // Also for a program that was asked to end, and did.
            self.minder.notify_all();
        });
    }

    fn now(&self) -> Instant {
        #[cfg(test)]
        if let Some(held) = *self.clock.lock().unwrap_or_else(PoisonError::into_inner) {
            return held;
        }
        Instant::now()
    }

    /// Takes from a surface what a page had put there, the pointer in its order.
    fn clear(&self, surface: &dyn SurfaceHold) {
        let _in_order = self.pointer.lock().unwrap_or_else(PoisonError::into_inner);
        clear(surface);
    }

    /// With `pointer` held. `newest` is the slot's number of when the picture was taken for the surface.
    fn give_picture(&self, number: u64, page: u32, surface: &dyn SurfaceHold, picture: &CursorPicture, newest: u64) {
        // As every word to a surface: not to one whose page is shown to nobody by now.
        if self.lock().shown(number, page).is_none_or(|slot| slot.pointer_number != newest) {
            return;
        }
        surface.cursor_picture(picture.clone());
        if self.lock().shown(number, page).is_none() {
            clear(surface);
        }
    }

    /// The pictures that waited and whose time has come. In order with what the thread that reads says of the
    /// pointer: a named cursor that came meanwhile has taken its picture away, or comes after it.
    fn give_due(&self, number: u64) {
        let _in_order = self.pointer.lock().unwrap_or_else(PoisonError::into_inner);
        let mut due = vec![];
        {
            let s = &mut *self.lock();
            let Some(run) = s.run.as_ref().filter(|run| run.number == number) else { return };
            let now = self.now();
            for (page, id) in &run.shown_by {
                let Some(slot) = s.views.get_mut(id).filter(|slot| slot.cursor_pace.deadline().is_some_and(|at| at <= now)) else { continue };
                let newest = slot.pointer_number;
                due.extend(slot.cursor_pace.due(now).zip(slot.hold.clone()).map(|(picture, surface)| (*page, surface, picture, newest)));
            }
        }
        for (page, surface, picture, newest) in due {
            self.give_picture(number, page, &*surface, &picture, newest);
        }
    }

    /// Takes one message. An error ends the line.
    fn take(self: &Arc<Self>, number: u64, message: ToApp, files: Vec<Arrived>, room: &mut Room) -> Result<(), End> {
        let for_surface = self.with(|s, after| s.take(self, number, message, after))?;
        let (surface, message) = match for_surface {
            None => return Ok(()),
            Some(ForSurface::Say(surface, message)) => (surface, message),
            Some(ForSurface::Unused(surface, press)) => {
                surface.unused(press);
                return Ok(());
            }
            Some(ForSurface::Silent(surface, since)) => {
                surface.silent(since);
                return Ok(());
            }
            Some(ForSurface::Answers(surface)) => {
                surface.answers();
                return Ok(());
            }
            Some(ForSurface::Picture(surface, page, picture, newest)) => {
                let _in_order = self.pointer.lock().unwrap_or_else(PoisonError::into_inner);
                self.give_picture(number, page, &*surface, &picture, newest);
                return Ok(());
            }
            Some(ForSurface::Copy { surface, text, cut }) => {
                let me = self.clone();
                surface.copy(
                    text,
                    Box::new(move |is_taken| {
                        let Some((page, ticket)) = cut.filter(|_| is_taken) else { return };
                        me.with(|s, _| {
                            if s.run.as_ref().is_some_and(|r| r.number == number) {
                                me.say(s, ToEngine::Edit { page, edit: Editing::Delete { ticket } });
                            }
                        });
                    }),
                );
                return Ok(());
            }
        };
        // In the order they came, and with nothing held: the surface may give a picture back at once.
        // What was on its way to a page that is hidden by now does not come back to its surface.
        let page = message.page().unwrap_or_default();
        if !matches!(message, ToApp::Picture(_)) && self.lock().shown(number, page).is_none() {
            return Ok(());
        }
        match message {
            ToApp::Picture(p) => return self.present(number, &*surface, &p, files, room),
            ToApp::Popup { place, .. } => surface.popup(place),
            ToApp::Cursor { cursor, .. } => {
                let _in_order = self.pointer.lock().unwrap_or_else(PoisonError::into_inner);
                surface.cursor(cursor)
            }
            ToApp::Caret { place, is_secret, .. } => surface.caret(place.map(|place| Caret { place, is_secret })),
            ToApp::FocusLeaves { forward, .. } => surface.focus_next(forward),
            _ => {}
        }
        // Hidden while it was told, after what hiding cleared: cleared once more.
        if self.lock().shown(number, page).is_none() {
            self.clear(&*surface);
        }
        Ok(())
    }

    fn present(self: &Arc<Self>, run: u64, surface: &dyn SurfaceHold, p: &Picture, files: Vec<Arrived>, room: &mut Room) -> Result<(), End> {
        let held = Box::new(Held { shared: self.clone(), run, page: p.page, picture: p.picture });
        let opened = p.open(files, room)?;
        // Given back at once, by what would have held it.
        let Some(has_picture) = self.lock().shown(run, p.page).map(|slot| slot.has_picture) else { return Ok(()) };
        #[cfg(target_os = "macos")]
        let handle = FrameHandle::IoSurface(opened.as_ptr());
        #[cfg(target_os = "linux")]
        let planes: Vec<DmabufPlane>;
        #[cfg(target_os = "linux")]
        let handle = match (&p.pixels, &opened) {
            (Pixels::Memory { stride }, Opened::Memory(data)) => FrameHandle::Bgra { data, stride: *stride },
            (Pixels::Card { fourcc, modifier, planes: said }, Opened::Card(files)) => {
                planes = files.iter().zip(said).map(|(f, p)| DmabufPlane { fd: f.as_raw_fd(), offset: p.offset, stride: p.stride }).collect();
                FrameHandle::Dmabuf { fourcc: *fourcc, modifier: *modifier, planes: &planes }
            }
            _ => return Ok(()),
        };
        surface.present(p.layer, Frame { handle, width: p.width, height: p.height, alpha: Alpha::Premultiplied, form: Default::default() }, Some(held));
        // Only a main picture the app has received. A list can arrive before it, and the surface can
        // give the picture back, hide the page or close it during the call.
        if !has_picture && p.layer == Layer::Main {
            self.with(|s, after| {
                if let Some(slot) = s.shown(run, p.page) {
                    slot.has_picture = true;
                    let ms = slot.opened.elapsed().as_secs_f64() * 1000.0;
                    slot.tell(Event::FirstPicture { ms }, after);
                }
            });
        }
        Ok(())
    }
}

impl State {
    fn shown(&mut self, number: u64, page: u32) -> Option<&mut Slot> {
        let run = self.run.as_ref().filter(|run| run.number == number)?;
        self.views.get_mut(run.shown_by.get(&page)?).filter(|slot| slot.is_shown)
    }

    fn each_page(&mut self, mut f: impl FnMut(&mut Slot)) {
        let Some(run) = &self.run else { return };
        for id in run.shown_by.values() {
            if let Some(slot) = self.views.get_mut(id) {
                f(slot);
            }
        }
    }

    /// Judges a message and keeps what it says. Gives it back, with the surface, when it is the surface's.
    fn take(&mut self, shared: &Shared, number: u64, message: ToApp, after: &mut After) -> Result<Option<ForSurface>, End> {
        let Some(run) = self.run.as_mut().filter(|r| r.number == number) else { return Ok(None) };
        if run.ledger.take(&message)? == Verdict::Leave {
            return Ok(None);
        }
        if let ToApp::Hello { can, .. } = &message {
            run.takes_momentum_ends = can.iter().any(|c| c == MOMENTUM_ENDS);
            run.takes_presses = can.iter().any(|c| c == PRESSES);
        }
        if matches!(&message, ToApp::Hello { can, .. } if can.iter().any(|c| c == OPEN_PAGES)) {
            eprintln!("kit: web pages are not shut in here: a development run asked for open pages (docs/web-view.md)");
        }
        if matches!(message, ToApp::Hello { .. } | ToApp::Here { .. }) {
            run.has_greeted = true;
            run.asked = None;
            let asks_again = replace(&mut run.asks_again, false);
            if replace(&mut run.is_silent, false) {
                self.each_page(|slot| if slot.state.standing == Standing::Silent { slot.stand(Standing::Live, after) });
            }
            if asks_again {
                shared.ask(self);
            }
            return Ok(None);
        }
        if let ToApp::Downloaded { download, saved } = message {
            let Some(id) = run.downloads.iter().find_map(|(id, d)| (d.number == download).then_some(*id)) else {
                return Err(End::Broken("a result for no download"));
            };
            let finished = run.downloads.remove(&id).and_then(|d| d.finished).ok_or(End::Broken("a download that was never accepted"))?;
            after.downloads.push((finished, saved));
            shared.settle(self);
            return Ok(None);
        }
        let Some(page) = message.page() else { return Ok(None) };
        let (is_event, bytes) = (message.is_event(), message.event_bytes());
        let shown_by = run.shown_by.get(&page).copied();
        let slot = shown_by.and_then(|id| self.views.get_mut(&id));
        let event = match message {
            ToApp::State { life, address, title, loading, can_back, can_forward, ended, shows_error, .. } => {
                // Whether this is the first that the app sees of a stop, of a page that it shows or holds.
                let mut stops = false;
                if let Some(slot) = slot {
                    let (was_loading, was_at) = (slot.state.is_loading, slot.state.address.clone());
                    stops = slot.state.take(life, address, title, loading, can_back, can_forward, shows_error);
                    // Another document, not a page that only rewrote its address (which loads nothing).
                    if slot.state.address != was_at && (loading || was_loading) {
                        slot.forget_pointer();
                        slot.presses.clear();
                        after.moved_on.extend(slot.hold.clone());
                    }
                    // A new document has not been late yet.
                    if (loading && !was_loading) || slot.state.address != was_at {
                        slot.is_late = false;
                    }
                    if run.is_silent && slot.state.standing == Standing::Live {
                        slot.state.standing = Standing::Silent;
                    }
                    if slot.state.standing == Standing::Stopped {
                        slot.forget_pointer();
                        after.emptied.extend(slot.hold.clone());
                    }
                    slot.tell(Event::State(slot.state.clone()), after);
                } else if let Some(offer) = run.offers.values_mut().find(|o| o.page == page) {
                    stops = offer.state.take(life, address, title, loading, can_back, can_forward, shows_error);
                }
                if let Some(ended) = ended.filter(|_| stops) {
                    after.error = self.journal.line(ended, Instant::now());
                }
                return Ok(None);
            }
            ToApp::Offered { page, opener, address, from_press } => {
                // Its opener may itself be on offer. Without either, nobody can be asked.
                let profile = slot.map(|slot| &slot.options.profile).or_else(|| run.offers.values().find(|o| o.page == opener).map(|o| &o.profile));
                let Some(profile) = profile.cloned() else {
                    if run.ledger.close(page) {
                        run.line.send(ToEngine::Close { page }, vec![]).ok();
                    }
                    return Ok(None);
                };
                self.given += 1;
                let offer = self.given;
                if run.offers.len() >= 2 * crate::line::PAGES {
                    return Err(End::Broken("too many pending offers"));
                }
                run.offers.insert(offer, Offer { page, state: PageState::new(address.clone()), profile, pending: VecDeque::new(), bytes: 0 });
                Some(Event::Offered { offer, address, from_press })
            }
            ToApp::Question { question, asks: Asks::Unknown, .. } => {
                if run.ledger.answer(question) {
                    run.line.send(ToEngine::Answer { question, answer: Answer::Refuse }, vec![]).ok();
                }
                None
            }
            ToApp::Question { question: number, asks, .. } => {
                let Some(view) = shown_by else { return Ok(None) };
                self.given += 1;
                run.questions.insert(self.given, Question { view, page, number });
                Some(Event::Question { question: self.given, asks })
            }
            ToApp::LoadFailed { address, reason, .. } => {
                let error = PageError { address: address.clone(), reason: reason.clone() };
                if let Some(view) = shown_by.and_then(|id| self.views.get_mut(&id)) {
                    if view.state.fails(error) {
                        view.tell(Event::State(view.state.clone()), after);
                    }
                } else if let Some(offer) = run.offers.values_mut().find(|o| o.page == page) {
                    offer.state.fails(error);
                }
                Some(Event::LoadFailed { address, reason })
            }
            ToApp::Visit { address, .. } => Some(Event::Visit { address }),
            ToApp::Download { download, address, name, .. } => {
                if slot.is_none() && !run.offers.values().any(|o| o.page == page) {
                    run.line.send(ToEngine::Cancel { download }, vec![]).ok();
                    return Ok(None);
                }
                if run.downloads.len() >= 2 * crate::serve::DOWNLOADS {
                    return Err(End::Broken("too many open downloads"));
                }
                self.given += 1;
                run.downloads.insert(self.given, Download { number: download, finished: None });
                Some(Event::Download { download: self.given, address, name })
            }
            ToApp::Unused { press, .. } => {
                let Some(slot) = slot else { return Ok(None) };
                // Only one that it was given, and once. What was pressed before it was used.
                let Some(at) = slot.presses.iter().position(|(n, _)| *n == press) else { return Ok(None) };
                let number = slot.presses.drain(..=at).next_back().map(|(_, number)| number);
                return Ok(slot.hold.clone().zip(number).map(|(surface, number)| ForSurface::Unused(surface, number)));
            }
            ToApp::Answering { answering, since, .. } => {
                let Some((slot, surface)) = slot.and_then(|slot| slot.hold.clone().map(|surface| (slot, surface))) else { return Ok(None) };
                return Ok(Some(if answering {
                    ForSurface::Answers(surface)
                } else {
                    let since = slot.presses.iter().find(|(n, _)| *n >= since).map_or(u64::MAX, |(_, number)| *number);
                    ForSurface::Silent(surface, since)
                }));
            }
            ToApp::Stroke { stroke, free, .. } => {
                // Once, and only while it is waited for.
                if let Some(slot) = slot.filter(|v| v.asked == Some((stroke, None))) {
                    // Too late to be used: it says only that the page answers.
                    slot.asked = (!replace(&mut slot.is_late, false)).then_some((stroke, Some(free)));
                    shared.answered.notify_all();
                }
                return Ok(None);
            }
            ToApp::Closed { .. } => {
                run.forget(page);
                shared.answered.notify_all();
                // A closed page may have a download or a child for its taker.
                run.offers.retain(|_, o| o.page != page || !o.pending.is_empty());
                if let Some(offer) = run.offers.values_mut().find(|o| o.page == page) {
                    offer.state.standing = Standing::Closed;
                    offer.pending.push_back(Event::Closed);
                }
                if let Some(slot) = slot {
                    slot.leave(after);
                    slot.stand(Standing::Closed, after);
                }
                shared.settle(self);
                Some(Event::Closed)
            }
            ToApp::Picture(ref p) => {
                let Some(slot) = slot else { return Ok(None) };
                let most = if p.layer == Layer::Main { (slot.largest.0 + SPARE, slot.largest.1 + SPARE) } else { (POPUP, POPUP) };
                if p.width > most.0 || p.height > most.1 {
                    return Err(End::Broken("a picture larger than its view"));
                }
                return Ok(slot.hold.clone().map(|surface| ForSurface::Say(surface, message)));
            }
            // Only a page that has the focus can give it up, and once: a person gives it again.
            ToApp::FocusLeaves { .. } => {
                let had = slot.filter(|v| v.has_focus).and_then(|v| {
                    v.has_focus = false;
                    v.hold.clone()
                });
                return Ok(had.map(|surface| ForSurface::Say(surface, message)));
            }
            // Taken only as the one answer to the person's own copy or cut, of the page that it was asked of, in
            // its time. Any other is left.
            ToApp::Copied { ticket, text, more, too_long, .. } => {
                let now = Instant::now();
                let Some(copy) = run.copying.as_mut().filter(|c| c.page == page && c.ticket == ticket && now <= c.until) else { return Ok(None) };
                if too_long {
                    run.copying = None;
                    after.error = Some("what a web page had selected is more than can be copied".into());
                    return Ok(None);
                }
                copy.length += written(&text);
                if copy.length > CLIPPED {
                    return Err(End::Broken("more than can be copied"));
                }
                copy.text.push_str(&text);
                if more {
                    return Ok(None);
                }
                let Some(Copying { text, is_cut, .. }) = run.copying.take() else { return Ok(None) };
                let Some(surface) = slot.filter(|v| !v.is_secret && !text.is_empty()).and_then(|v| v.hold.clone()) else { return Ok(None) };
                return Ok(Some(ForSurface::Copy { surface, text, cut: is_cut.then_some((page, ticket)) }));
            }
            ToApp::CursorPicture { .. } => {
                // None of a page that has stopped: what it had says nothing of what is shown now.
                let Some(slot) = slot.filter(|slot| slot.is_shown && slot.state.standing != Standing::Stopped) else { return Ok(None) };
                let Some(picture) = slot.cursor_parts.take(&message) else { return Ok(None) };
                let picture = match slot.cursor_pace.offer(Arc::new(picture), shared.now()) {
                    Step::Say(picture) => picture,
                    // The minder gives it when its time comes.
                    Step::Later(_) | Step::Nothing => {
                        if slot.cursor_pace.deadline().is_some_and(|due| self.sleeps_until.is_none_or(|until| until > due)) {
                            shared.minder.notify_all();
                        }
                        return Ok(None);
                    }
                };
                return Ok(slot.hold.clone().map(|surface| ForSurface::Picture(surface, page, picture, slot.pointer_number)));
            }
            _ => {
                let Some(slot) = slot else { return Ok(None) };
                if let ToApp::Cursor { .. } = message {
                    slot.forget_pointer();
                }
                if let ToApp::Caret { is_secret, .. } = message {
                    slot.is_secret = is_secret;
                }
                return Ok(slot.hold.clone().map(|surface| ForSurface::Say(surface, message)));
            }
        };
        let run = self.run.as_mut().expect("the same program");
        let held: usize = self.views.values().map(|v| v.unheard_bytes).chain(run.offers.values().map(|o| o.bytes)).sum();
        let Some(slot) = shown_by.and_then(|id| self.views.get_mut(&id)) else {
            if let Some(event @ (Event::Download { .. } | Event::Offered { .. })) = event
                && let Some(offer) = run.offers.values_mut().find(|o| o.page == page)
            {
                if offer.pending.len() >= UNHEARD as usize || held + bytes > WAITING_BYTES {
                    return Err(End::Broken("too many events before adoption"));
                }
                offer.bytes += bytes;
                offer.pending.push_back(event);
            }
            return Ok(None);
        };
        if is_event && (slot.unheard >= UNHEARD || held + bytes > WAITING_BYTES) {
            return Err(End::Broken("more events than the app has heard"));
        }
        slot.unheard += u32::from(is_event);
        slot.unheard_bytes += bytes;
        match event {
            Some(event) => slot.tell(event, after),
            // The app is told nothing, so nothing would make it listen. With more to hear it is counted then: the
            // engine takes the oldest off its count, whichever was heard.
            None if slot.unheard == 1 => {
                (slot.unheard, slot.unheard_bytes) = (0, 0);
                if let Some(run) = &self.run {
                    run.line.send(ToEngine::Heard { page, count: 1 }, vec![]).ok();
                }
            }
            None => {}
        }
        Ok(None)
    }
}

#[cfg(all(test, target_os = "linux"))]
#[path = "engine_tests.rs"]
mod tests;
