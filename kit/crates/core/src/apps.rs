//! Opening files in other apps: which apps declare their kinds, which one is the default, and what
//! became of each, by name (docs/proposals/open-file.md; the rules are those of
//! docs/proposals/default-apps.md). And starting an app by its id, or bringing it forward
//! (docs/proposals/installed-apps.md). The files read here are crate::entries'; what reaches an app,
//! on the session bus or by starting it, is the backend's ([`Deliver`]).
//!
//! - **An app opens a kind only if its entry declares that very kind.** One that would reach it
//!   through a subclass or an alias of the MIME database is neither offered nor used: an installed
//!   app can write both for itself. The database read is the image's alone. One exception, the
//!   image's own: for the kinds of its list of text kinds (scripts, JSON), `text/plain` counts.
//! - **The default,** in order: the app the person chose; the image's list; the only app that
//!   declares the kind. Else the person is asked. The choice is the first app of the saved line: one
//!   that is gone, or no longer opens the kind, asks before anything else is looked at, the line's
//!   next app included. So does a saved list that is there and cannot be read, told apart: choosing
//!   again repairs the first, and not the second.
//! - **One app is asked, once.** Whatever it answers, no second app is tried.
//! - **A Flatpak that only shows files** (D239, [`Entry::read_only_app`]) is given each file by the
//!   document portal with the right to read alone, and is started with the document's path, without
//!   Flatpak's forwarding marks. A file that cannot be given so is not opened.
//! - **Several files:** each is judged by itself, and those that go to the same app go together, in
//!   their order: in one launch, or in one start of a program that takes several. The apps are asked at
//!   the same time. One that takes a file at a time is started once for each, and no more than
//!   [`MAX_STARTS`] programs are started by one request.
//! - **What can wait for ever is bounded:** each file, the system's own files and each app's program are
//!   looked at on threads of their own, left behind past [`LOOK_WITHIN`], and counted apart ([`Disks`]):
//!   a file on a dead disk keeps no other from its app, and neither does an app on one.

use std::cell::{Cell, OnceCell};
use std::collections::HashSet;
use std::ffi::{OsStr, OsString};
use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use crate::app_folders::{AppFolders, app_folders};
use crate::app_kinds::AppKinds;
use crate::drive_hold::{DriveHold, Word};
use crate::entries::{self, Defaults, Entry, Folder, Locale, Owner};
use crate::launch::{self, Refusal};
use crate::opens::{self, MimeDb, PathKind};
use crate::show_requests::{self, Answer, ShowRequest};
use crate::stuck::{Late, MAX_STUCK, Stuck};

pub mod kinds;
pub mod save;
#[cfg(all(test, unix))]
mod app_kinds_tests;

/// The image's own files: no variable moves them.
const IMAGE_SHARE: &str = "/usr/share";
/// Under it, the kinds that open in an app that declares `text/plain`, one a line
/// (os/docs/desktop-entries.md).
const TEXT_KINDS: &str = "rouge/default-apps/text-kinds.list";
const TEXT: &str = "text/plain";
/// The image's entry for the kinds no app opens by a click (default-apps.md, "The refusing
/// entry"): named in the image's list, it says that a kind has no default. Never offered, never
/// started.
pub const REFUSING: &str = "rouge-not-opened";
/// The folders that a unit may have of its own, under these very names (`PrivateTmp=`): in them, the same
/// path can be another file for the app that is given it.
const OWN_FOLDERS: [&str; 2] = ["/tmp", "/var/tmp"];
/// How long looking at the files, the entries, the lists and the programs may take: a disk that has to
/// wake answers in it, one that never answers is given up.
pub const LOOK_WITHIN: Duration = opens::JUDGE_WITHIN;
/// What the entries and the lists still have of it, at the least, when a file has used it up: its disk
/// may be dead, and the other files' is not. And the programs, after them.
const APPS_WITHIN: Duration = Duration::from_secs(3);
/// How long an app waits for the token of the person's press, before it is reached without one. The
/// compositor was asked as the request was made, and has had the reading of the files to answer.
const PRESS_WITHIN: Duration = Duration::from_millis(500);
/// The most files that one request holds: those of one launch, so that they always go in one.
pub const MAX_FILES: usize = launch::MAX_URIS;
/// The most programs that one request starts, all its apps together. A launch on the bus is none:
/// there is one for each app, however many its files.
pub const MAX_STARTS: usize = 16;

/// An app as a caller may show it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct App {
    pub id: String,
    pub name: String,
}

impl From<&Entry> for App {
    fn from(e: &Entry) -> App {
        App { id: e.id.clone(), name: e.name.clone() }
    }
}

/// Why no app is used without asking.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    /// Nobody chose one, and not exactly one app declares the kind; or the file's name gives it two
    /// kinds, each with a choice of its own.
    NoDefault,
    /// The app the person chose is not installed any more, or no longer declares the kind.
    SavedAppUnavailable,
    /// The list of what the person chose is there and cannot be read: what it says is not known, and
    /// nothing may be written over it.
    ChoicesUnreadable,
}

/// Whose choice the default is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DefaultFrom {
    /// The person chose it.
    Person,
    /// The image's list names it.
    System,
    /// Nobody chose: it is the only app that declares the kind, until another is installed.
    OnlyApp,
}

/// Why a file cannot be read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unreadable {
    /// The system's error.
    Error(i32),
    /// Its disk or network folder did not answer in time.
    TimedOut,
    /// The app could not read it, or the reading failed with no error of the system's.
    ByApp,
}

/// Who refused a request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RefusedBy {
    App(App),
    /// The app opens only what is in Files, and the file is not.
    NotInHome(App),
    /// The file is in a temporary folder, or reached through one ([`Places::own_folders`]). No app is
    /// given it: what that app has under the same path can be another file.
    TemporaryFolder,
    /// This process runs in a sandbox, which this way of opening cannot serve.
    Sandbox,
    /// The request holds more than [`MAX_FILES`], and none of them is opened; or this file's app takes
    /// one at a time and would be started too often ([`MAX_STARTS`]).
    TooMany,
}

/// What became of a file in a request to open it, or of a request to start an app ([`start`]), for which
/// "the file" below is the request itself. Only `Delivered` handed a file over, and `NoAnswer` may have.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// Of a start: the app ran, and was asked to come forward.
    Activated(App),
    /// Of a start: the app did not run, or only its command line reaches it, and it has been started.
    Started(App),
    /// The running app took it, or the app was started with it. It may still decline it.
    Delivered(App),
    /// The caller gave up before anything was handed over: no app has the file, or will. An app that
    /// was being started for it may open all the same, without it.
    Canceled,
    /// More than one app could, and none is the default; or the default is gone.
    NeedsChoice { kind: String, apps: Vec<App>, reason: Reason },
    /// No installed app declares the kind.
    NoApp { kind: String, reason: Reason },
    FileMissing,
    FileUnreadable(Unreadable),
    /// The app asked for by name is not installed, or is disabled.
    AppMissing,
    /// The app does not open the kind: its entry does not declare it, or the app itself says so.
    KindNotOpened { app: App, kind: String },
    /// This app cannot be given this file's name.
    NameNotCarried(App),
    Refused(RefusedBy),
    /// The app was asked and did not answer in time: it may have the file. Nothing is sent again.
    NoAnswer(App),
    /// It could not be started, or needs a terminal, which nothing here gives it.
    StartFailed(App),
    /// The file's drive was closed before the file was handed over: nothing went out.
    ClosedBeforeDelivery,
}

/// The apps for a file: those that declare its kind, by name, and the default's id among them, or
/// why there is none, and opening asks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Candidates {
    pub kind: String,
    pub apps: Vec<App>,
    pub default: Result<(String, DefaultFrom), Reason>,
}

/// Where the entries, the lists and the database are read.
#[derive(Clone, Debug)]
pub struct Places {
    pub folders: Vec<Folder>,
    /// The person's list of defaults, and the image's.
    pub saved: PathBuf,
    pub image: PathBuf,
    pub mime: PathBuf,
    /// The image's list of the kinds that open as text.
    pub text_kinds: PathBuf,
    /// Where a file is given to no app: the temporary folders.
    pub own_folders: Vec<PathBuf>,
    /// The system has a user manager for each person (it was started by systemd), there or not at the
    /// moment.
    pub has_manager: bool,
    /// This process runs in a sandbox: what it reads is not the system's, and what it could start
    /// would be inside with it.
    pub is_sandboxed: bool,
    /// Where a program named without a folder is looked for.
    pub programs: Vec<PathBuf>,
    pub locale: Locale,
    /// The folder an app is started in when its entry names none: the person's.
    pub home: PathBuf,
    /// What an app started from here has as its environment ([`session_env`]).
    pub env: Vec<(OsString, OsString)>,
}

impl Places {
    /// Read on the thread that may change this process's variables (the JavaScript one), and
    /// carried from there: another thread could read them half changed.
    ///
    /// The image's own folders, and the person's and the installed apps' by the rule that the lists
    /// of apps have too ([`app_folders`]). The behaviour checks' build moves the image's with
    /// `KIT_TEST_IMAGE_SHARE` and the temporary ones with `KIT_TEST_OWN_FOLDER`, and says with
    /// `KIT_TEST_USER_MANAGER` (1 or 0) whether the system has user managers.
    pub fn from_env() -> Places {
        let env = session_env(std::env::vars_os());
        let absolute = |k: &str| env.iter().find(|(name, _)| name == k).map(|(_, v)| PathBuf::from(v)).filter(|p| p.is_absolute());
        let home = absolute("HOME").unwrap_or_else(|| "/".into());
        let config = absolute("XDG_CONFIG_HOME").unwrap_or_else(|| home.join(".config"));
        let programs = std::env::var_os("PATH").filter(|v| !v.is_empty()).unwrap_or_else(|| "/usr/bin".into());
        let programs = std::env::split_paths(&programs).filter(|p| p.is_absolute()).collect();
        let share = PathBuf::from(IMAGE_SHARE);
        #[cfg(feature = "test-hooks")]
        let share = std::env::var_os("KIT_TEST_IMAGE_SHARE").map_or(share, PathBuf::from);
        let own_folders = OWN_FOLDERS.map(PathBuf::from).to_vec();
        #[cfg(feature = "test-hooks")]
        let own_folders = std::env::var_os("KIT_TEST_OWN_FOLDER").map_or(own_folders, |f| vec![f.into()]);
        // As sd_booted(3) finds it.
        let has_manager = Path::new("/run/systemd/system").is_dir();
        #[cfg(feature = "test-hooks")]
        let has_manager = std::env::var_os("KIT_TEST_USER_MANAGER").map_or(has_manager, |v| v == "1");
        let image = share.join("applications");
        let AppFolders { own, all, .. } = app_folders(|k| env.iter().find(|(name, _)| name == k).map(|(_, v)| v.clone()));
        let others = all.into_iter().filter(|data| *data != share).map(|data| {
            let of = if own.as_ref() == Some(&data) { Owner::Person } else { Owner::Apps };
            Folder { path: data.join("applications"), of }
        });
        Places {
            folders: [Folder { path: image.clone(), of: Owner::Image }].into_iter().chain(others).collect(),
            saved: config.join("mimeapps.list"),
            image: image.join("mimeapps.list"),
            mime: share.join("mime"),
            text_kinds: share.join(TEXT_KINDS),
            own_folders,
            has_manager,
            is_sandboxed: Path::new("/.flatpak-info").exists(),
            programs,
            locale: Locale::from_env(),
            home,
            env,
        }
    }
}

/// An app's program with its arguments, ready to be started.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Command {
    /// The program's file.
    pub program: PathBuf,
    /// The arguments, the program's name as its entry has it first.
    pub args: Vec<Vec<u8>>,
    /// Every file's own name is text. Where only text can go, one that is not is not sent, though its
    /// address (a `file:` URI) would be.
    pub is_name_text: bool,
    /// The folder to run it in: its entry's, or the person's.
    pub dir: PathBuf,
    pub env: Vec<(OsString, OsString)>,
}

/// What a delivery came to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reply {
    /// The app took the files, or its program began.
    Taken,
    /// The same, and it ran before it was asked.
    TakenByRunning,
    /// [`Handing::may_go`] said no: nothing was sent.
    NotHanded,
    /// The app refused: the error's name on the bus.
    Refused(String),
    /// The way to the app carries only text, and the name of a file is not: nothing was sent.
    NotText,
    /// Asked, and no answer in time, or its connection ended before one.
    NoAnswer,
    /// It could not be started or reached, or it was and says that it did not start
    /// ([`crate::launch::DID_NOT_START`]). Nothing opened.
    NotStarted,
}

/// How an app is reached: the backend's, over the session bus and the user manager. Each asks
/// `handing.may_go()` just before the files go, each time they do, and sends nothing if it says no. It
/// also asks `handing.may_start()` just before it has an app started that the files go to once it is
/// there; one that is being started as the request is given up may still open, without the files. Several
/// apps are reached at the same time.
pub trait Deliver: Sync {
    /// Asks the app `id` that is Files to show `item`, started if it does not run, and gives what it
    /// answered by `until` (crate::show_requests).
    fn show(&self, _id: &str, _is_image: bool, _item: &ShowRequest, _handing: &Handing, _until: Instant) -> Answer {
        Answer::NoAnswer
    }

    /// `Open` with `uris` on the app's name, or `Activate` with none, the app started if it does not
    /// run. `is_image`: the image's entry names it. An address carries a name that is not text by its
    /// escapes.
    fn on_bus(&self, id: &str, is_image: bool, uris: &[String], handing: &Handing) -> Reply;
    /// `ActivateAction` with the action `action`, which takes no input, on the app's name: the image's
    /// app, started if it does not run ([`ask_action`]). One that has no way to do it starts nothing.
    fn action(&self, _id: &str, _action: &str, _handing: &Handing) -> Reply {
        Reply::NotStarted
    }

    /// The program started, as no part of this process.
    fn start(&self, id: &str, command: &Command, handing: &Handing) -> Reply;

    /// Calls the desktop's `com.rougeos.AppSettings` ([`open_own_settings`]). `Taken`: Settings has
    /// it. One that has no way to do it starts nothing.
    fn own_settings(&self, _row: &str, _app: Option<&str>, _token: Option<&str>, _places: &Places) -> Reply {
        Reply::NotStarted
    }

    /// Gives the Flatpak app `app` each of `files`, held open by name alone (true: a folder), with the
    /// right to read and no other, by the document portal. For each, in their order, the folder that
    /// has its document under the file's own name, or nothing where it could not be given so. One
    /// that has no way to do it gives nothing, and nothing is started.
    fn give_to_read(&self, _app: &str, _files: Vec<(File, bool)>, _handing: &Handing) -> Vec<Option<PathBuf>> {
        Vec::new()
    }
}

/// No way to reach an app: a backend that has none (a Mac's, in development).
pub struct Nowhere;

impl Deliver for Nowhere {
    fn on_bus(&self, _: &str, _: bool, _: &[String], _: &Handing) -> Reply {
        Reply::NotStarted
    }

    fn start(&self, _: &str, _: &Command, _: &Handing) -> Reply {
        Reply::NotStarted
    }
}

/// The session's variables, from this process's: what an app started from here has as its
/// environment, and by which the person's folders are found.
///
/// An app may be given base folders of its own (T756): the session's then come beside them, under
/// the names Flatpak uses for the same thing in a sandbox (`HOST_XDG_DATA_HOME`). They take their
/// plain names again here. An app that got ours would keep its files in our folder, and Flatpak
/// would give a sandbox our folder where the person's is what its permission means.
pub fn session_env(ours: impl Iterator<Item = (OsString, OsString)>) -> Vec<(OsString, OsString)> {
    const FOLDERS: [(&str, &str); 4] = [
        ("XDG_DATA_HOME", "HOST_XDG_DATA_HOME"),
        ("XDG_CONFIG_HOME", "HOST_XDG_CONFIG_HOME"),
        ("XDG_CACHE_HOME", "HOST_XDG_CACHE_HOME"),
        ("XDG_STATE_HOME", "HOST_XDG_STATE_HOME"),
    ];
    let mut env: Vec<_> = ours.filter(|(k, _)| is_handed_on(&k.to_string_lossy())).collect();
    for (plain, sessions) in FOLDERS {
        if let Some(at) = env.iter().position(|(k, _)| k == sessions) {
            let (_, value) = env.remove(at);
            env.retain(|(k, _)| k != plain);
            // Said empty, it is not set: an app that only asks whether it is there would use it.
            if !value.is_empty() {
                env.push((plain.into(), value));
            }
        }
    }
    env
}

/// Whether a variable of this process's environment goes to an app it starts: the session's do,
/// and what was said to this process alone does not. That is the framework's own settings, what
/// the user manager and the bus tell a unit about itself, a display connection or a launch token
/// (each good for one process, once), what Node tells a process it started (whose number for a
/// channel would name another of the app's files), and the allocator's setting of our launcher.
pub fn is_handed_on(variable: &str) -> bool {
    const OURS: [&str; 2] = ["KIT_", "RUNE_"];
    const UNITS: [&str; 3] = ["LISTEN_", "DBUS_STARTER_", "WATCHDOG_"];
    const ONCE: [&str; 25] = [
        "WAYLAND_SOCKET",
        "MALLOC_ARENA_MAX",
        "INVOCATION_ID",
        "JOURNAL_STREAM",
        "NOTIFY_SOCKET",
        "MAINPID",
        "MANAGERPID",
        "MANAGERPIDFDID",
        "SYSTEMD_EXEC_PID",
        "FDSTORE",
        "CREDENTIALS_DIRECTORY",
        "RUNTIME_DIRECTORY",
        "STATE_DIRECTORY",
        "CACHE_DIRECTORY",
        "LOGS_DIRECTORY",
        "CONFIGURATION_DIRECTORY",
        // On the image, folders of this app's own.
        "TMPDIR",
        "ROUGE_RESERVED_DIR",
        "MEMORY_PRESSURE_WATCH",
        "MEMORY_PRESSURE_WRITE",
        "NODE_CHANNEL_FD",
        "NODE_CHANNEL_SERIALIZATION_MODE",
        "NODE_UNIQUE_ID",
        // The folders of the shell a development start was typed in.
        "PWD",
        "OLDPWD",
    ];
    !OURS.iter().chain(&UNITS).any(|p| variable.starts_with(p)) && !ONCE.contains(&variable) && !launch::TOKEN_VARIABLES.contains(&variable)
}

/// Requests to open or start another app that have not come back: an app that quits lets them end
/// first, for a bounded time (backend-rune's `closing`), since one that exits before its call has
/// been taken starts nothing. Back means answered, or the program begun: an app refuses a caller
/// that has left the bus by the time it asks who it is, so a call that is only written is not
/// enough.
static UNDER_WAY: AtomicUsize = AtomicUsize::new(0);

/// One such request, from where it is asked for until this is dropped.
pub struct UnderWay(());

impl UnderWay {
    pub fn begin() -> UnderWay {
        UNDER_WAY.fetch_add(1, Ordering::SeqCst);
        UnderWay(())
    }

    pub fn count() -> usize {
        UNDER_WAY.load(Ordering::SeqCst)
    }
}

impl Drop for UnderWay {
    fn drop(&mut self) {
        UNDER_WAY.fetch_sub(1, Ordering::SeqCst);
    }
}

/// The writes of the app's databases that are under way, or wait for another's lock, on any of its
/// threads (@rouge-kit/live-query, around each). A process that is ending waits for them
/// (the backend's closing).
static WRITES: AtomicUsize = AtomicUsize::new(0);

/// A write begins (`true`), or one that began is over, however it went.
pub fn writing(begins: bool) {
    if begins {
        WRITES.fetch_add(1, Ordering::SeqCst);
    } else {
        WRITES.fetch_sub(1, Ordering::SeqCst);
    }
}

/// Whether a write is under way.
pub fn is_writing() -> bool {
    WRITES.load(Ordering::SeqCst) > 0
}

/// A request's state, file by file, shared with the caller that may give it up: for each file,
/// whichever comes first, the handing over or the giving up, decides, once.
#[derive(Clone)]
pub struct Request {
    state: Arc<Mutex<State>>,
    press: Arc<Mutex<Press>>,
}

struct State {
    is_given_up: bool,
    /// It has been used ([`Request::claim`]).
    is_claimed: bool,
    /// Of a start: the caller sees that the app runs ([`Request::runs_already`]).
    runs_already: bool,
    /// Of a start: nobody pressed for it ([`Request::without_press`]).
    is_without_press: bool,
    /// Of an open: in a window of its own ([`Request::in_new_window`]).
    is_in_new_window: bool,
    files: Vec<Stage>,
}

/// The person's press, taken as the request was made: asks for its token once the app that comes
/// forward is known, which it is given by its id.
pub type PressAsk = Box<dyn FnOnce(&str) -> Receiver<Option<String>> + Send>;

/// The token of the person's press, for the window of one app.
#[derive(Default)]
enum Press {
    /// Nobody pressed, or the compositor has none for it.
    #[default]
    None,
    /// Not asked for yet.
    Taken(PressAsk),
    /// On its way from the compositor.
    Coming(Receiver<Option<String>>),
    Here(String),
    /// With what was sent to the app.
    Sent(String),
}

#[derive(Clone)]
enum Stage {
    /// Not handed over.
    Here,
    /// On its way to this app.
    Handed(App),
    Answered(Outcome),
}

impl State {
    /// What there is to say of each file now, in their order: its answer, if there is one. Else one on
    /// its way may have arrived, and no app has any other.
    fn outcomes(&self) -> Vec<Outcome> {
        let of = |stage: &Stage| match stage {
            Stage::Here => Outcome::Canceled,
            Stage::Handed(app) => Outcome::NoAnswer(app.clone()),
            Stage::Answered(outcome) => outcome.clone(),
        };
        self.files.iter().map(of).collect()
    }
}

impl Request {
    /// For as many files as [`open`] will be given.
    pub fn new(files: usize) -> Request {
        Request { state: Arc::new(Mutex::new(State { is_given_up: false, is_claimed: false, runs_already: false, is_without_press: false, is_in_new_window: false, files: vec![Stage::Here; files] })), press: Arc::default() }
    }

    /// Takes it for the one use it has: [`open`] with `files` of them, or [`start`] with one. False when
    /// it was used before, whose answers it still has, or made for another number.
    pub fn claim(&self, files: usize) -> bool {
        let mut state = self.state();
        state.files.len() == files && !std::mem::replace(&mut state.is_claimed, true)
    }

    /// Of a start: the caller sees that the app runs. One that is reached on the bus is asked once
    /// more; one that only its command line reaches is not started a second time, and the answer is
    /// `Activated`.
    pub fn runs_already(&self) {
        self.state().runs_already = true;
    }

    /// Whether the caller saw that the app runs ([`Request::runs_already`]).
    pub fn is_of_running(&self) -> bool {
        self.state().runs_already
    }

    /// Of an open: the app is asked to show the files in a new window. One reached on the bus is told;
    /// one that its command line reaches is not.
    pub fn in_new_window(&self) {
        self.state().is_in_new_window = true;
    }

    /// Of a start that nobody pressed for: no token goes with it, whatever is given later, and an app
    /// of ours that is there already is given no launch for it.
    pub fn without_press(&self) {
        self.state().is_without_press = true;
        self.for_press(Box::new(|_| std::sync::mpsc::channel().1));
    }

    /// The request is for a press of the person's, whose token `press` asks for: it lets one app's
    /// window come forward with the keyboard, once (desktop/compositor/docs/activation.md).
    pub fn for_press(&self, press: PressAsk) {
        *self.press() = Press::Taken(press);
    }

    /// Whether a press was given already ([`Request::for_press`]).
    pub fn has_press(&self) -> bool {
        !matches!(*self.press(), Press::None)
    }

    /// Asks for the token, for `app`. Where no app is found to come forward, none is asked for.
    fn ask_press(&self, app: &str) {
        let mut press = self.press();
        *press = match std::mem::take(&mut *press) {
            Press::Taken(ask) => Press::Coming(ask(app)),
            other => other,
        };
    }

    /// The token of the press that was given ([`Request::for_press`]), for `app` to come forward
    /// with, waited for [`PRESS_WITHIN`].
    fn token_for(&self, app: &str) -> Option<String> {
        self.ask_press(app);
        let taken = std::mem::take(&mut *self.press());
        match taken {
            Press::Coming(coming) => coming.recv_timeout(PRESS_WITHIN).ok()?.filter(|t| launch::token(t).is_some()),
            Press::Here(token) => Some(token),
            _ => None,
        }
    }

    fn press(&self) -> MutexGuard<'_, Press> {
        self.press.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Gives up every file that is not on its way yet, and says what became of each: `Canceled`, no app
    /// has it, or will; `NoAnswer`, the app may have it; or the answer it had already.
    pub fn give_up(&self) -> Vec<Outcome> {
        let mut state = self.state();
        state.is_given_up = true;
        state.outcomes()
    }

    fn set(&self, files: &[usize], stage: Stage) {
        let mut state = self.state();
        files.iter().for_each(|&i| state.files[i] = stage.clone());
    }

    /// Notes the answers of these files, all at once: whoever gives the request up meanwhile is told all
    /// of an app's answer or nothing of it.
    fn answer(&self, answers: Vec<(usize, Outcome)>) {
        let mut state = self.state();
        answers.into_iter().for_each(|(i, outcome)| state.files[i] = Stage::Answered(outcome));
    }
}

/// A request's files that go to one app: what a delivery asks before it sends.
pub struct Handing<'a> {
    request: &'a Request,
    /// Which of the request's.
    files: &'a [usize],
    app: App,
    /// It is the request's one app that comes forward.
    is_in_front: bool,
    /// There is no file: the app is to be started, and that is all.
    is_start: bool,
    /// Such an app's start was asked for ([`Handing::may_start`]).
    is_started: Cell<bool>,
    /// The unit that was asked to start the app ([`Handing::starts_in`]).
    unit: Cell<Option<String>>,
    places: &'a Places,
}

impl<'a> Handing<'a> {
    fn new(request: &'a Request, files: &'a [usize], app: App, places: &'a Places) -> Handing<'a> {
        Handing { request, files, app, is_in_front: false, is_start: false, is_started: Cell::new(false), unit: Cell::new(None), places }
    }

    /// The token of the person's press, for this app to come forward with, waited for [`PRESS_WITHIN`].
    /// It goes with one thing that is sent, and with the next only when that did not arrive
    /// ([`Handing::did_not_arrive`]). None when nobody pressed, or the token is another app's.
    pub fn press_token(&self) -> Option<String> {
        if !self.is_in_front {
            return None;
        }
        let mut press = self.request.press();
        let token = match std::mem::take(&mut *press) {
            Press::Coming(coming) => coming.recv_timeout(PRESS_WITHIN).ok()?.filter(|t| launch::token(t).is_some())?,
            Press::Here(token) => token,
            other => {
                *press = other;
                return None;
            }
        };
        *press = Press::Sent(token.clone());
        Some(token)
    }

    /// Whether this is a start that nobody pressed for, which the app is to be told.
    pub fn is_without_press(&self) -> bool {
        self.is_start && self.request.state().is_without_press
    }

    /// Whether the app is to be told to use a new window.
    pub fn is_in_new_window(&self) -> bool {
        self.request.state().is_in_new_window
    }

    /// Says which unit is asked to start the app with these files.
    pub fn starts_in(&self, unit: &str) {
        self.unit.set(Some(unit.to_owned()));
    }

    /// Whether the request was given up.
    pub fn is_given_up(&self) -> bool {
        self.request.state().is_given_up
    }

    /// Whether the app may be started, asked just before it is, for files that go to it once it is there.
    /// They can be given up until then. With no file the start is all that was asked for: from a yes on
    /// the app may have it, whatever becomes of the rest.
    pub fn may_start(&self) -> bool {
        if !self.is_start {
            return !self.is_given_up();
        }
        let may_go = self.may_go();
        self.is_started.set(self.is_started.get() || may_go);
        may_go
    }

    /// Whether the files may go, asked just before they do. A yes is remembered: they can no longer be
    /// given up in time.
    pub fn may_go(&self) -> bool {
        let mut state = self.request.state();
        if state.is_given_up {
            return false;
        }
        self.files.iter().for_each(|&i| state.files[i] = Stage::Handed(self.app.clone()));
        true
    }

    /// The files are known not to have reached the app after all, nor the token that went with them.
    /// They can be given up in time again; if the request was given up meanwhile, nothing more is started
    /// or sent for it.
    pub fn did_not_arrive(&self) {
        if !self.is_started.get() {
            self.request.set(self.files, Stage::Here);
        }
        if self.is_in_front {
            let mut press = self.request.press();
            if let Press::Sent(token) = &mut *press {
                let token = std::mem::take(token);
                *press = Press::Here(token);
            }
        }
    }

    /// A variable of the session's, as [`Places`] read it: a delivery is on a thread that may not
    /// read this process's own.
    pub fn variable(&self, name: &str) -> Option<&OsStr> {
        self.places.env.iter().find(|(k, _)| k == name).map(|(_, v)| v.as_os_str())
    }

    /// Whether the system has a user manager ([`Places::has_manager`]).
    pub fn has_manager(&self) -> bool {
        self.places.has_manager
    }
}

/// An app that is there: its entry, and the program its command line runs, found with it.
struct Installed {
    entry: Entry,
    /// None for an app reached on the bus, for one whose line cannot be read, and for one whose program
    /// is on a disk that did not answer ([`Apps::find`]).
    program: Option<PathBuf>,
}

impl Installed {
    /// Whether a disk has to be asked for a program of `entry`'s.
    fn has_program(entry: &Entry) -> bool {
        entry.try_exec.is_some() || !entry.is_reached_on_bus()
    }

    /// None when a program it says it needs is not there, or the one it runs.
    fn find(entry: Entry, places: &Places) -> Option<Installed> {
        let find = |name: &str| find_program(name.as_ref(), &places.programs);
        if let Some(needed) = &entry.try_exec {
            find(needed)?;
        }
        // Also when its line takes no file: asked for by its id, it is then said not to take one, and
        // one whose program is gone is said to be gone.
        let program = match entry.program() {
            Some(program) if !entry.is_reached_on_bus() => Some(find(&program)?),
            _ => None,
        };
        Some(Installed { entry, program })
    }

    /// Its command line for the files at `paths`, or to start it alone; None for an app reached on the
    /// bus, and for several files when it takes one.
    fn command(&self, paths: &[&Path], places: &Places) -> Option<Command> {
        let bytes: Vec<&[u8]> = paths.iter().map(|p| p.as_os_str().as_encoded_bytes()).collect();
        let mut args = self.entry.command(&bytes).ok()?;
        // Its files are documents given already: between Flatpak's marks it would give each again, to
        // write too.
        if self.entry.read_only_app.is_some() && !paths.is_empty() {
            args.retain(|a| !matches!(&a[..], b"@@" | b"@@u"));
        }
        let dir = self.entry.dir.as_ref().map(PathBuf::from).filter(|d| d.is_absolute()).unwrap_or_else(|| places.home.clone());
        Some(Command { program: self.program.clone()?, args, is_name_text: paths.iter().all(|p| p.to_str().is_some()), dir, env: places.env.clone() })
    }

    /// Whether the way to it carries the name of the file at `path`. An app reached on the bus is given
    /// addresses, whose escapes stand for any bytes (T663). The user manager is given a command line as
    /// text: one that is not text cannot go there. Asked of the name itself: made into an address for
    /// such a line, it would look like text.
    fn can_be_given(&self, path: &Path, places: &Places) -> bool {
        path.to_str().is_some() || self.entry.is_reached_on_bus() || !places.has_manager
    }
}

/// A kind the file is.
#[derive(Clone, PartialEq)]
struct Kind {
    name: String,
    /// It is on the image's list of text kinds.
    is_text: bool,
}

impl Kind {
    /// A pipe, a socket or a device is no app's, whatever an entry declares: it was not looked at,
    /// and opening one can do something.
    fn is_declared_by(&self, entry: &Entry) -> bool {
        let is_file = !self.name.starts_with("inode/") || self.name == opens::FOLDER;
        is_file && entry.kinds.iter().any(|k| *k == self.name || (self.is_text && k == TEXT))
    }
}

/// What the image has for telling a file's kind.
struct Kinds {
    mime: MimeDb,
    /// The kinds that open as text.
    text: HashSet<String>,
    places: Arc<Places>,
    /// The kinds that apps define, asked for when first needed, and so once for all the files of a request.
    apps: OnceCell<AppKinds>,
}

impl Kinds {
    fn read(places: &Arc<Places>) -> Kinds {
        let (mime, text) = (MimeDb::read(&places.mime).unwrap_or_default(), entries::read_kinds(&places.text_kinds));
        Kinds { mime, text, places: Arc::clone(places), apps: OnceCell::new() }
    }

    fn apps(&self) -> &AppKinds {
        self.apps.get_or_init(|| AppKinds::ask(&self.places, &self.mime))
    }

    /// The kinds of a regular file of this name: the system's, or else those that apps define.
    fn of_name(&self, name: &str) -> Vec<String> {
        if name.contains('.') && self.mime.kinds_of_name(name).is_empty() {
            let found = self.apps().of_name(name);
            if !found.is_empty() {
                return found.to_vec();
            }
        }
        self.mime.file_kinds(name)
    }

    /// The kinds of the file at `path`, which is a `what`: more than one when its name matches two equally.
    fn of(&self, path: &Path, what: &PathKind) -> Vec<Kind> {
        let names = match what {
            PathKind::Folder => vec![opens::FOLDER.to_string()],
            PathKind::Other(kind) => vec![kind.to_string()],
            // Only the matching of globs reads the name as text.
            PathKind::File => self.of_name(&path.file_name().unwrap_or_default().to_string_lossy()),
        };
        names.into_iter().map(|name| self.kind(name)).collect()
    }

    fn kind(&self, name: String) -> Kind {
        Kind { is_text: self.text.contains(&name), name }
    }
}

/// Which file it is, however it is named: its disk, and its number there.
type FileId = (u64, u64);

fn file_id(meta: &std::fs::Metadata) -> FileId {
    #[cfg(unix)]
    return (std::os::unix::fs::MetadataExt::dev(meta), std::os::unix::fs::MetadataExt::ino(meta));
    #[cfg(not(unix))]
    return (0, meta.len());
}

/// A file held open by its name alone, so that what is given is this very file whatever becomes of its
/// path.
struct Held {
    file: File,
    /// The name the file has itself: that of what a link leads to.
    name: OsString,
    is_folder: bool,
}

/// The file at `path`, held. None when the path no longer leads to the file `id`, which was looked at, or
/// to neither a file nor a folder.
fn hold_open(path: &Path, id: FileId) -> std::io::Result<Option<Held>> {
    let mut options = File::options();
    options.read(true);
    // Opens nothing: neither a pipe nor a device put in the file's place does anything.
    #[cfg(target_os = "linux")]
    std::os::unix::fs::OpenOptionsExt::custom_flags(&mut options, libc::O_PATH);
    let file = options.open(path)?;
    let meta = file.metadata()?;
    if file_id(&meta) != id || !(meta.is_file() || meta.is_dir()) {
        return Ok(None);
    }
    #[cfg(target_os = "linux")]
    let own = std::fs::read_link(format!("/proc/self/fd/{}", std::os::fd::AsRawFd::as_raw_fd(&file)))?;
    #[cfg(not(target_os = "linux"))]
    let own = path.canonicalize()?;
    Ok(own.file_name().map(|name| Held { name: name.to_os_string(), is_folder: meta.is_dir(), file }))
}

/// What the file at `path` is: all that its own disk is asked, and nothing of the system's is read here.
/// None for a file that is given to no app ([`Places::own_folders`]).
fn look_at(path: &Path, places: &Places) -> std::io::Result<Option<(PathKind, FileId)>> {
    #[cfg(feature = "test-hooks")]
    opens::wait_as_a_slow_disk(path);
    let id = file_id(&std::fs::metadata(path)?);
    let what = opens::kind_at(path)?;
    if goes_through(path, &places.own_folders) {
        return Ok(None);
    }
    // Whether the person may read it, found out by opening it: before any app starts. A pipe
    // or a device is not opened, which could do something, and no app is used for one.
    if !matches!(what, PathKind::Other(_)) {
        entries::open_now(path)?;
    }
    Ok(Some((what, id)))
}

/// The apps that are there, and which of them is whose choice.
#[derive(Default)]
struct Apps {
    /// Those that declare one of a request's kinds, or the one asked for by its id, whatever it
    /// declares. Never the refusing entry.
    installed: Vec<Installed>,
    saved: Defaults,
    image: Defaults,
}

impl Apps {
    /// The entries of the apps that declare one of `kinds`, or of the app `with`.
    fn entries(kinds: &[Kind], with: Option<&str>, places: &Places) -> Vec<Entry> {
        let is_wanted = |e: &Entry| e.id != REFUSING && with.map_or_else(|| declares(e, kinds), |id| e.id == id);
        entries::read_installed(&places.folders, &places.locale).into_iter().filter(is_wanted).collect()
    }

    /// The apps of `entries` that are there: those whose programs are. Each is looked for by itself, so
    /// that a program on a disk that does not answer keeps no other app from being found. Whether that one
    /// is there is not known: it stays, since another would else be used in its place, unasked; it is its
    /// own start that fails.
    fn find(entries: Vec<Entry>, places: &Arc<Places>, programs: &Stuck, within: Duration) -> Vec<Installed> {
        let deadline = Instant::now() + within;
        let find = |i: usize| {
            let entry = entries[i].clone();
            if !Installed::has_program(&entry) {
                return Some(Installed { entry, program: None });
            }
            let places = Arc::clone(places);
            let look = move || Installed::find(entry, &places);
            let found = programs.run("kit-open-look", deadline.saturating_duration_since(Instant::now()), look);
            found.unwrap_or_else(|_| Some(Installed { entry: entries[i].clone(), program: None }))
        };
        a_few_at_a_time(entries.len(), find).into_iter().flatten().collect()
    }

    /// The apps that can be offered for a file of `kinds`, by name.
    fn candidates(&self, kinds: &[Kind]) -> Vec<&Installed> {
        let mut out: Vec<&Installed> = self.installed.iter().filter(|a| declares(&a.entry, kinds) && a.entry.takes_files()).collect();
        out.sort_by_cached_key(|a| (a.entry.name.to_lowercase(), a.entry.id.clone()));
        out
    }

    /// The app used without asking for a file of `kinds`, of its `candidates`, and whose choice it is, or
    /// why there is none.
    fn default_for<'a>(&self, kinds: &[Kind], candidates: &[&'a Installed]) -> Result<(&'a Installed, DefaultFrom), Reason> {
        // The app that a list's line for `kind` names as `file`.
        let find = |kind: &Kind, file: &str| candidates.iter().copied().find(|a| file.strip_suffix(".desktop") == Some(a.entry.id.as_str()) && kind.is_declared_by(&a.entry));
        if self.saved.is_unread {
            return Err(Reason::ChoicesUnreadable);
        }
        // Each kind by itself, as if the file were of that one alone: what its line names, the app when
        // it is there and opens the kind, and whose line it is. The person's choice is the first app of
        // theirs; the image's is the first of its own that is there.
        let mut named: Vec<(&String, Option<&'a Installed>, DefaultFrom)> = Vec::new();
        for kind in kinds {
            let (files, from) = match self.saved.for_kind(&kind.name) {
                [] => (self.image.for_kind(&kind.name), DefaultFrom::System),
                chosen => (&chosen[..1], DefaultFrom::Person),
            };
            // A list of the image's that cannot be read may refuse the kind.
            if from == DefaultFrom::System && (self.image.is_unread || files.iter().any(|f| f.strip_suffix(".desktop") == Some(REFUSING))) {
                return Err(Reason::NoDefault);
            }
            // One that is not there is an answer still: another kind's is not used in its place.
            named.extend(files.iter().find_map(|f| Some((f, Some(find(kind, f)?), from))).or(files.first().map(|f| (f, None, from))));
        }
        // The file may be of any of its kinds: two answers that differ ask. A kind nobody has an answer
        // for is no reason to.
        if named.iter().any(|(file, ..)| *file != named[0].0) {
            return Err(Reason::NoDefault);
        }
        let from = if named.iter().any(|n| n.2 == DefaultFrom::Person) { DefaultFrom::Person } else { DefaultFrom::System };
        match (named.iter().find_map(|n| n.1), from, candidates) {
            (Some(app), ..) => Ok((app, from)),
            (None, DefaultFrom::Person, _) => Err(Reason::SavedAppUnavailable),
            (None, _, [only]) => Ok((only, DefaultFrom::OnlyApp)),
            _ => Err(Reason::NoDefault),
        }
    }

    /// What is said of a file of `kinds`, the first of which is said to be its kind.
    fn answer(&self, kinds: &[Kind]) -> Candidates {
        let found = self.candidates(kinds);
        Candidates {
            kind: kinds[0].name.clone(),
            default: self.default_for(kinds, &found).map(|(a, from)| (a.entry.id.clone(), from)),
            apps: found.into_iter().map(|a| App::from(&a.entry)).collect(),
        }
    }

    /// The app that a file of `kinds` goes to: the one asked for, or the default. The error is the
    /// file's answer.
    fn app_for(&self, kinds: &[Kind], with: Option<&str>) -> Result<&Installed, Outcome> {
        let kind = kinds[0].name.clone();
        if with.is_some() {
            return match self.installed.first() {
                None => Err(Outcome::AppMissing),
                Some(a) if !declares(&a.entry, kinds) => Err(Outcome::KindNotOpened { app: App::from(&a.entry), kind }),
                Some(a) if !a.entry.takes_files() => Err(Outcome::StartFailed(App::from(&a.entry))),
                Some(a) => Ok(a),
            };
        }
        let found = self.candidates(kinds);
        match self.default_for(kinds, &found) {
            Ok((a, _)) => Ok(a),
            Err(reason) if found.is_empty() => Err(Outcome::NoApp { kind, reason }),
            Err(reason) => Err(Outcome::NeedsChoice { kind, apps: found.into_iter().map(|a| App::from(&a.entry)).collect(), reason }),
        }
    }
}

/// Whether the way to `path` goes through one of `folders`, its links followed one by one: a link in
/// Home to a file of this process's own `/tmp` is, for another app, a link to whatever it has there.
fn goes_through(path: &Path, folders: &[PathBuf]) -> bool {
    /// As many links as the system follows.
    const MAX_LINKS: usize = 40;
    let folders: Vec<PathBuf> = folders.iter().filter_map(|f| f.canonicalize().ok()).collect();
    let parts = |p: &Path| p.components().rev().map(|c| c.as_os_str().to_os_string()).collect::<Vec<_>>();
    let (mut at, mut left, mut links) = (PathBuf::new(), parts(path), 0);
    while let Some(part) = left.pop() {
        match part.to_str() {
            Some(".") => continue,
            Some("..") => _ = at.pop(),
            // The root, first in a path that has it, starts again from there.
            _ => at.push(&part),
        }
        if folders.contains(&at) {
            return true;
        }
        if let Ok(to) = std::fs::read_link(&at) {
            links += 1;
            if links > MAX_LINKS {
                return true;
            }
            at.pop();
            left.extend(parts(&to));
        }
    }
    false
}

fn declares(entry: &Entry, kinds: &[Kind]) -> bool {
    kinds.iter().any(|k| k.is_declared_by(entry))
}

/// A program by its whole path, or by its name in one of `folders`: a file that can be run.
fn find_program(name: &Path, folders: &[PathBuf]) -> Option<PathBuf> {
    let can_run = |p: &PathBuf| {
        #[cfg(feature = "test-hooks")]
        opens::wait_as_a_slow_disk(p);
        let Ok(meta) = std::fs::metadata(p) else { return false };
        #[cfg(unix)]
        let is_program = std::os::unix::fs::PermissionsExt::mode(&meta.permissions()) & 0o111 != 0;
        #[cfg(not(unix))]
        let is_program = true;
        meta.is_file() && is_program
    };
    if name.is_absolute() {
        return Some(name.to_path_buf()).filter(can_run);
    }
    if name.components().count() != 1 {
        return None;
    }
    folders.iter().map(|f| f.join(name)).find(can_run)
}

/// The reads that a process has under way, over all its requests, each waited for within a bound and left
/// behind past it ([`Stuck`]). Four counts, so that what a dead disk holds up is only what is on it.
pub struct Disks {
    /// Of the files to open.
    files: Stuck,
    /// Of the system's own: the entries, the lists and the MIME database.
    system: Stuck,
    /// Of the apps' programs, which may be anywhere.
    programs: Stuck,
    /// The choices being saved ([`save`]), which wait for each other too.
    saves: Stuck,
}

impl Default for Disks {
    fn default() -> Disks {
        // Many files may be opened at one moment: each read waits its turn.
        Disks { files: Stuck::in_turn(), system: Stuck::in_turn(), programs: Stuck::in_turn(), saves: Stuck::in_turn() }
    }
}

/// `look` at each number below `count`, in their order, by as many threads as may read at once: one that
/// waits for its disk does not keep the others from theirs.
fn a_few_at_a_time<T: Send>(count: usize, look: impl Fn(usize) -> T + Sync) -> Vec<T> {
    let next = AtomicUsize::new(0);
    let one_by_one = || {
        let mut out = Vec::new();
        loop {
            let i = next.fetch_add(1, Ordering::Relaxed);
            if i >= count {
                return out;
            }
            out.push((i, look(i)));
        }
    };
    let mut looked = std::thread::scope(|s| {
        // One that cannot be started leaves its share to the others.
        let start = |_| std::thread::Builder::new().name("kit-open-files".into()).spawn_scoped(s, one_by_one).ok();
        let others: Vec<_> = (1..count.min(MAX_STUCK)).filter_map(start).collect();
        let mut out = one_by_one();
        out.extend(others.into_iter().flat_map(|o| o.join().unwrap_or_else(|fault| std::panic::resume_unwind(fault))));
        out
    });
    looked.sort_by_key(|(i, _)| *i);
    looked.into_iter().map(|(_, found)| found).collect()
}

/// What was read for a request: each file's kinds, or its answer, and the apps.
struct Look {
    files: Vec<Result<Vec<Kind>, Outcome>>,
    /// Which file each was, in their order; none for one that was not looked at.
    ids: Vec<Option<FileId>>,
    apps: Apps,
}

impl Look {
    /// Everything of a request that waits for a disk but the delivery's own, within [`LOOK_WITHIN`]: the
    /// files, then what the system has on them, then the apps' programs. No file is looked at once the
    /// request `is_given_up`.
    fn at(paths: &[PathBuf], with: Option<&str>, places: &Places, disks: &Disks, is_given_up: &(dyn Fn() -> bool + Sync)) -> Look {
        let none = |why: RefusedBy| Look { files: vec![Err(Outcome::Refused(why)); paths.len()], ids: Vec::new(), apps: Apps::default() };
        if places.is_sandboxed {
            return none(RefusedBy::Sandbox);
        }
        if paths.len() > MAX_FILES {
            return none(RefusedBy::TooMany);
        }
        let deadline = Instant::now() + LOOK_WITHIN;
        let left = || deadline.saturating_duration_since(Instant::now());
        let places = Arc::new(places.clone());
        let look = |i: usize| {
            if is_given_up() {
                return Err(Outcome::Canceled);
            }
            let (path, places) = (paths[i].clone(), Arc::clone(&places));
            match disks.files.run("kit-open-look", left(), move || look_at(&path, &places)) {
                Ok(Ok(Some(what))) => Ok(what),
                Ok(Ok(None)) => Err(Outcome::Refused(RefusedBy::TemporaryFolder)),
                Ok(Err(e)) if matches!(e.kind(), std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory) => Err(Outcome::FileMissing),
                Ok(Err(e)) => Err(Outcome::FileUnreadable(e.raw_os_error().map_or(Unreadable::ByApp, Unreadable::Error))),
                Err(late) => Err(unread(late)),
            }
        };
        let looked = a_few_at_a_time(paths.len(), look);
        let ids: Vec<Option<FileId>> = looked.iter().map(|l| l.as_ref().ok().map(|(_, id)| *id)).collect();
        let looked: Vec<Result<PathKind, Outcome>> = looked.into_iter().map(|l| l.map(|(what, _)| what)).collect();
        let there: Vec<(PathBuf, PathKind)> = paths.iter().zip(&looked).filter_map(|(path, what)| Some((path.clone(), what.as_ref().ok()?.clone()))).collect();
        if there.is_empty() {
            return Look { files: looked.into_iter().map(|what| what.map(|_| Vec::new())).collect(), ids, apps: Apps::default() };
        }
        let read = {
            let (with, places) = (with.map(str::to_string), Arc::clone(&places));
            move || {
                let kinds = Kinds::read(&places);
                let files: Vec<Vec<Kind>> = there.iter().map(|(path, what)| kinds.of(path, what)).collect();
                let mut all: Vec<Kind> = Vec::new();
                for kind in files.iter().flatten() {
                    if !all.contains(kind) {
                        all.push(kind.clone());
                    }
                }
                (files, Apps::entries(&all, with.as_deref(), &places), Defaults::read(&places.saved), Defaults::read(&places.image))
            }
        };
        match disks.system.run("kit-open-look", left().max(APPS_WITHIN), read) {
            Ok((kinds, entries, saved, image)) => {
                let mut kinds = kinds.into_iter();
                let files = looked.into_iter().map(|what| what.map(|_| kinds.next().unwrap_or_default())).collect();
                Look { files, ids, apps: Apps { installed: Apps::find(entries, &places, &disks.programs, left().max(APPS_WITHIN)), saved, image } }
            }
            Err(late) => Look { files: looked.into_iter().map(|what| what.and(Err(unread(late)))).collect(), ids, apps: Apps::default() },
        }
    }
}

/// The answer for a file when its reading, or the apps', gave none.
fn unread(late: Late) -> Outcome {
    Outcome::FileUnreadable(match late {
        Late::Full | Late::Past => Unreadable::TimedOut,
        // A fault of ours in the reading, said by the panic's own line.
        Late::Ended => Unreadable::ByApp,
    })
}

/// The apps for each file of `paths` (absolute), and the one that opening it would use. The error is
/// one of `FileMissing`, `FileUnreadable` and `Refused` (never by an app).
pub fn candidates(paths: &[PathBuf], places: &Places, disks: &Disks) -> Vec<Result<Candidates, Outcome>> {
    let Look { files, apps, .. } = Look::at(paths, None, places, disks, &|| false);
    files.into_iter().map(|file| file.map(|kinds| apps.answer(&kinds))).collect()
}

/// Opens the files at `paths` (absolute), each in the app `with` or in the default for its kind: one
/// answer for each, in their order. `request` is for as many.
pub fn open(paths: &[PathBuf], with: Option<&str>, places: &Places, disks: &Disks, deliver: &dyn Deliver, request: &Request) -> Vec<Outcome> {
    let Look { files, ids, apps } = Look::at(paths, with, places, disks, &|| request.state().is_given_up);
    // Each app with its files, in the order of its first. One that it cannot be given is not among them:
    // it needs no start, and no app comes forward for it.
    let mut parcels: Vec<Parcel> = Vec::new();
    let closed = closed_since(paths, &files, places);
    for (i, file) in files.iter().enumerate() {
        match file.as_ref().map_err(Outcome::clone).and_then(|kinds| apps.app_for(kinds, with)) {
            Err(_) if closed.contains(&i) => request.set(&[i], Stage::Answered(Outcome::ClosedBeforeDelivery)),
            Err(outcome) => request.set(&[i], Stage::Answered(outcome)),
            Ok(app) if !app.can_be_given(&paths[i], places) => request.set(&[i], Stage::Answered(Outcome::NameNotCarried(App::from(&app.entry)))),
            Ok(app) => match parcels.iter_mut().find(|p| p.app.entry.id == app.entry.id) {
                Some(parcel) => parcel.files.push(i),
                None => parcels.push(Parcel { app, files: vec![i] }),
            },
        }
    }
    // An app that would need more starts than are left has none, and a later one that fits still goes.
    let mut starts_left = MAX_STARTS;
    parcels.retain(|parcel| match starts_left.checked_sub(parcel.starts()) {
        Some(left) => {
            starts_left = left;
            true
        }
        None => {
            request.set(&parcel.files, Stage::Answered(Outcome::Refused(RefusedBy::TooMany)));
            false
        }
    });
    let front = parcels.first().map(|p| p.app.entry.id.as_str()).unwrap_or_default();
    let handover = &Handover { paths, files: &files, ids: &ids, front, places, disks, deliver, request };
    // At the same time, so that an app that hangs holds up no other. With no thread to be had for some,
    // those are reached from this one, once all the others are under way.
    std::thread::scope(|s| {
        let Some((last, others)) = parcels.split_last() else { return };
        let start = |parcel| std::thread::Builder::new().name("kit-open-app".into()).spawn_scoped(s, move || handover.hand(parcel));
        let left: Vec<&Parcel> = others.iter().filter(|&parcel| start(parcel).is_err()).collect();
        left.into_iter().chain([last]).for_each(|parcel| handover.hand(parcel));
    });
    request.state().outcomes()
}

/// Which of the files that are missing were on a drive that has been closed since.
fn closed_since(paths: &[PathBuf], files: &[Result<Vec<Kind>, Outcome>], places: &Places) -> Vec<usize> {
    let missing: Vec<usize> = files.iter().enumerate().filter(|(_, file)| matches!(file, Err(Outcome::FileMissing))).map(|(i, _)| i).collect();
    if missing.is_empty() {
        return Vec::new();
    }
    let (_, words) = hold_drives(places, None, paths, files, &missing);
    missing.into_iter().zip(words).filter(|(_, word)| *word == Word::Closed).map(|(i, _)| i).collect()
}

/// Asks the portal to hold the volumes of the files `of` for `app` ([`crate::drive_hold`]): one word for
/// each. What is asked about is their folders, each once, and a folder that is chosen itself: so no
/// file's name leaves this process, and many files of one folder are one question.
fn hold_drives(places: &Places, app: Option<&str>, paths: &[PathBuf], files: &[Result<Vec<Kind>, Outcome>], of: &[usize]) -> (DriveHold, Vec<Word>) {
    let folder = places.env.iter().find(|(name, _)| name == "XDG_RUNTIME_DIR").map(|(_, folder)| PathBuf::from(folder));
    let mut uris: Vec<String> = Vec::new();
    let mut places_of = Vec::new();
    for &i in of {
        let is_folder = files[i].as_ref().is_ok_and(|kinds| kinds.iter().any(|kind| kind.name == "inode/directory"));
        let asked = paths[i].parent().filter(|_| !is_folder).unwrap_or(&paths[i]);
        let uri = entries::file_uri(asked.as_os_str().as_encoded_bytes());
        places_of.push(uris.iter().position(|other| *other == uri).unwrap_or(uris.len()));
        if places_of.last() == Some(&uris.len()) {
            uris.push(uri);
        }
    }
    let (hold, words) = DriveHold::take(folder.filter(|folder| folder.is_absolute()), app, &uris);
    (hold, places_of.into_iter().map(|place| words[place]).collect())
}

/// An app, and which of a request's files go to it.
struct Parcel<'a> {
    app: &'a Installed,
    files: Vec<usize>,
}

impl Parcel<'_> {
    /// How many programs are started for it.
    fn starts(&self) -> usize {
        match &self.app.entry {
            e if e.is_reached_on_bus() => 0,
            e if e.takes_several() => 1,
            _ => self.files.len(),
        }
    }
}

/// What of a parcel went out.
#[derive(Default)]
struct WentOut {
    /// An app has files of it, or may have.
    is_out: bool,
    /// The units that were asked to start the app.
    units: Vec<String>,
}

impl WentOut {
    fn note(&mut self, reply: &Reply, handing: &Handing) {
        if matches!(reply, Reply::Taken | Reply::TakenByRunning | Reply::NoAnswer) {
            self.is_out = true;
            self.units.extend(handing.unit.take());
        }
    }
}

/// A request whose files have each their app.
struct Handover<'a> {
    paths: &'a [PathBuf],
    files: &'a [Result<Vec<Kind>, Outcome>],
    ids: &'a [Option<FileId>],
    /// The app that comes forward, by its id: that of the first file that goes to one.
    front: &'a str,
    places: &'a Places,
    disks: &'a Disks,
    deliver: &'a dyn Deliver,
    request: &'a Request,
}

impl Handover<'_> {
    /// Hands `parcel` over, and notes the answer of each of its files. Its drives are held first; where
    /// one was closed before that, none of the parcel goes.
    fn hand(&self, parcel: &Parcel) {
        let entry = &parcel.app.entry;
        let (hold, words) = hold_drives(self.places, Some(&entry.id), self.paths, self.files, &parcel.files);
        if words.contains(&Word::Closed) {
            hold.left();
            return self.request.answer(parcel.files.iter().map(|&i| (i, Outcome::ClosedBeforeDelivery)).collect());
        }
        let mut sent = WentOut::default();
        self.send(parcel, &mut sent);
        if sent.is_out {
            hold.handed(&sent.units);
        } else {
            hold.left();
        }
    }

    fn send(&self, parcel: &Parcel, sent: &mut WentOut) {
        let entry = &parcel.app.entry;
        if entry.is_reached_on_bus() {
            let uris: Vec<String> = parcel.files.iter().map(|&i| entries::file_uri(self.paths[i].as_os_str().as_encoded_bytes())).collect();
            let handing = self.handing(entry, &parcel.files);
            let reply = self.deliver.on_bus(&entry.id, entry.is_image, &uris, &handing);
            sent.note(&reply, &handing);
            self.settle(entry, &parcel.files, reply);
        } else {
            self.start_app(parcel, sent);
        }
    }

    /// The app of `parcel` started with its files, by its command line.
    fn start_app(&self, parcel: &Parcel, sent: &mut WentOut) {
        let entry = &parcel.app.entry;
        // Each file that goes, and the path the app is given it by.
        let (files, paths): (Vec<usize>, Vec<PathBuf>) = match &entry.read_only_app {
            Some(app) => self.give(app, parcel).into_iter().unzip(),
            None => parcel.files.iter().map(|&i| (i, self.paths[i].clone())).unzip(),
        };
        let paths: Vec<&Path> = paths.iter().map(PathBuf::as_path).collect();
        if files.is_empty() {
            return;
        }
        if entry.takes_several() {
            self.settle(entry, &files, self.start(parcel.app, &files, &paths, sent));
        } else {
            for (i, (file, path)) in files.iter().zip(&paths).enumerate() {
                let reply = self.start(parcel.app, std::slice::from_ref(file), std::slice::from_ref(path), sent);
                let is_over = matches!(reply, Reply::NoAnswer | Reply::NotStarted);
                self.settle(entry, std::slice::from_ref(file), reply);
                // What did not answer for one, or would not start it, is not asked for the next, each for
                // as long again.
                if is_over {
                    return self.settle(entry, &files[i + 1..], Reply::NotStarted);
                }
            }
        }
    }

    /// Gives the Flatpak app `app`, which only shows files, each file of `parcel` with the right to read
    /// alone: those that were given, each with its document's path. The others have their answers, and no
    /// app is given them to write in their place.
    fn give(&self, app: &str, parcel: &Parcel) -> Vec<(usize, PathBuf)> {
        let entry = &parcel.app.entry;
        // With no program to start, nothing is given.
        if parcel.app.program.is_none() {
            self.settle(entry, &parcel.files, Reply::NotStarted);
            return Vec::new();
        }
        let deadline = Instant::now() + LOOK_WITHIN;
        let mut held = Vec::new();
        for &i in &parcel.files {
            let (path, id) = (self.paths[i].clone(), self.ids[i]);
            let open = move || id.map_or(Ok(None), |id| hold_open(&path, id));
            match self.disks.files.run("kit-open-look", deadline.saturating_duration_since(Instant::now()), open) {
                // The name the app sees is the file's own, which a link's need not be.
                Ok(Ok(Some(file))) if file.name.to_str().is_none() && self.places.has_manager => self.settle(entry, &[i], Reply::NotText),
                Ok(Ok(Some(file))) => held.push((i, file)),
                _ => self.settle(entry, &[i], Reply::NotStarted),
            }
        }
        let handing = Handing::new(self.request, &parcel.files, App::from(entry), self.places);
        if held.is_empty() {
            return Vec::new();
        }
        let mut kept = Vec::with_capacity(held.len());
        let mut files = Vec::with_capacity(held.len());
        for (i, one) in held {
            kept.push((i, one.name));
            files.push((one.file, one.is_folder));
        }
        let folders = if handing.is_given_up() { Vec::new() } else { self.deliver.give_to_read(app, files, &handing) };
        let is_given_up = handing.is_given_up();
        let mut given = Vec::new();
        for ((i, name), folder) in kept.into_iter().zip(folders.into_iter().chain(std::iter::repeat(None))) {
            match folder {
                _ if is_given_up => self.settle(entry, &[i], Reply::NotHanded),
                Some(folder) => given.push((i, folder.join(name))),
                None => self.settle(entry, &[i], Reply::NotStarted),
            }
        }
        given
    }

    /// What goes to `entry` with `files`, made as it is handed over: the front app's token is asked for
    /// here, so that none names an app that is not asked to open.
    fn handing<'b>(&'b self, entry: &Entry, files: &'b [usize]) -> Handing<'b> {
        if entry.id == self.front {
            self.request.ask_press(&entry.id);
        }
        Handing { is_in_front: entry.id == self.front, ..Handing::new(self.request, files, App::from(entry), self.places) }
    }

    /// One start of the app's program with `files`, given it by `paths`.
    fn start(&self, app: &Installed, files: &[usize], paths: &[&Path], sent: &mut WentOut) -> Reply {
        match app.command(paths, self.places) {
            Some(command) => {
                let handing = self.handing(&app.entry, files);
                let reply = self.deliver.start(&app.entry.id, &command, &handing);
                sent.note(&reply, &handing);
                reply
            }
            None => Reply::NotStarted,
        }
    }

    /// Notes what `reply`, the app's to all of `files`, says of each.
    fn settle(&self, entry: &Entry, files: &[usize], reply: Reply) {
        let of = |&i: &usize| {
            let app = App::from(entry);
            let outcome = match &reply {
                Reply::Taken | Reply::TakenByRunning => Outcome::Delivered(app),
                Reply::NotHanded => Outcome::Canceled,
                Reply::NoAnswer => Outcome::NoAnswer(app),
                Reply::NotStarted => Outcome::StartFailed(app),
                Reply::Refused(name) => refused(name, app, self.files[i].as_ref().map(|kinds| kinds[0].name.clone()).unwrap_or_default()),
                Reply::NotText => Outcome::NameNotCarried(app),
            };
            (i, outcome)
        };
        self.request.answer(files.iter().map(of).collect());
    }
}

/// The app that shows one item for another ([`show_item`]).
pub const FILES: &str = "com.rougeos.Files";

/// Has Files show `item` (docs/proposals/show-in-files.md). `request` is for one, with the press.
/// Only the image's own Files is ever asked, as only its Settings is given a link: without it the
/// answer is `NotSupported`.
pub fn show_item(item: &ShowRequest, places: &Places, disks: &Disks, deliver: &dyn Deliver, request: &Request) -> Answer {
    let until = Instant::now() + show_requests::ASK_WITHIN;
    if places.is_sandboxed {
        return Answer::NotAllowed;
    }
    let look = {
        let mut places = places.clone();
        places.folders.retain(|f| f.of == Owner::Image);
        move || Apps::entries(&[], Some(FILES), &places)
    };
    let Ok(entries) = disks.system.run("kit-open-look", LOOK_WITHIN, look) else { return Answer::NoAnswer };
    let Some(app) = Apps::find(entries, &Arc::new(places.clone()), &disks.programs, APPS_WITHIN).into_iter().next() else { return Answer::NotSupported };
    let entry = &app.entry;
    if entry.needs_terminal || !entry.is_reached_on_bus() {
        return Answer::NotSupported;
    }
    request.ask_press(&entry.id);
    let handing = Handing { is_in_front: true, ..Handing::new(request, &[0], App::from(entry), places) };
    deliver.show(&entry.id, entry.is_image, item, &handing, until)
}

/// The app that has the person's settings: the image's.
pub const SETTINGS: &str = "com.rougeos.Settings";
/// The scheme of the links to its pages, which are its alone (D234), and how its entry declares it.
const SETTINGS_SCHEME: &str = "rouge-settings";
const SETTINGS_LINKS: &str = "x-scheme-handler/rouge-settings";

/// The pages of Settings that a link may name (packages/apps/src/settingsLink.ts has the same).
const SETTINGS_PAGES: [&str; 9] = ["apps.defaults", "battery", "sound", "wifi", "bluetooth", "keyboard", "storage", "account", "environments"];

/// The page of one app's own settings (D578): `rouge-settings:apps?app=ID&row=ROW`. Not for a link from
/// a sandbox: an app asks for its own by a call, where the system says who it is.
const APPS_PAGE: &str = "apps";

/// Whether `link` is one to a page of Settings, within the bounds of a link. What else it says, it is
/// Settings that reads.
pub fn is_settings_link(link: &str) -> bool {
    is_link_to(link, |page| page == APPS_PAGE || SETTINGS_PAGES.contains(&page))
}

/// [`is_settings_link`], to a page that a link from a sandbox may name: any but an app's own settings.
pub fn is_public_settings_link(link: &str) -> bool {
    is_link_to(link, |page| SETTINGS_PAGES.contains(&page))
}

fn is_link_to(link: &str, is_page: impl Fn(&str) -> bool) -> bool {
    let names_a_page = link.split_once(':').and_then(|(_, rest)| rest.split(['?', '#']).next()).is_some_and(is_page);
    names_a_page && matches!(launch::check_link(&[link.to_string()], &[SETTINGS_SCHEME.to_string()]), Some(Ok(_)))
}

/// Opens Settings with `link` ([`is_settings_link`]), at the page it names (docs/proposals/settings-links.md).
/// It changes nothing there. `request` is for one. `Delivered` when Settings has it. Only the image's own
/// Settings is ever used: without it the answer is `AppMissing`, whatever else declares the scheme. So it is
/// for any other `link`, which no app is sent.
pub fn open_settings(link: &str, places: &Places, disks: &Disks, deliver: &dyn Deliver, request: &Request) -> Outcome {
    let outcome = if is_settings_link(link) { reach(SETTINGS, Also::Link(link), places, disks, deliver, request) } else { Outcome::AppMissing };
    request.answer(vec![(0, outcome.clone())]);
    outcome
}

/// Opens Settings at this app's own page, at its row `row` (empty: none), by the desktop's call
/// `com.rougeos.AppSettings` (D578). **A sandbox is not refused**: the desktop sees who asks, and asks
/// the compositor for the person's press itself. `app`: this app's id, which the desktop reads only
/// where this process is in no sandbox; the token of the press is then taken here. `request` is for one. `Delivered` when Settings has it.
pub fn open_own_settings(row: &str, app: Option<&str>, places: &Places, deliver: &dyn Deliver, request: &Request) -> Outcome {
    let token = if places.is_sandboxed { None } else { request.token_for(SETTINGS) };
    let settings = || App { id: SETTINGS.to_string(), name: entries::clean(SETTINGS) };
    let outcome = match deliver.own_settings(row, app, token.as_deref(), places) {
        Reply::Taken | Reply::TakenByRunning => Outcome::Delivered(settings()),
        Reply::NoAnswer => Outcome::NoAnswer(settings()),
        _ => Outcome::StartFailed(settings()),
    };
    request.answer(vec![(0, outcome.clone())]);
    outcome
}

/// How the installed app `id` is called in the session's language. None when there is none, or when that was
/// not known within `within`.
pub fn name_of(id: &str, within: Duration, places: &Arc<Places>, disks: &Disks) -> Option<String> {
    let (id, places) = (id.to_string(), Arc::clone(places));
    let named = disks.system.run("kit-open-look", within, move || Apps::entries(&[], Some(&id), &places).into_iter().next());
    named.ok()?.map(|entry| entry.name)
}

/// Starts the app `id`, or has the one that runs come forward. `request` is for one. The answer is one of
/// `Activated`, `Started`, `Canceled`, `AppMissing`, `Refused` (by the app, or in a sandbox), `NoAnswer`
/// and `StartFailed`.
///
/// Whether it ran is known of an app reached on the bus, which has one process. One with a command line
/// only is started each time, and may itself hand over to a copy that runs.
pub fn start(id: &str, places: &Places, disks: &Disks, deliver: &dyn Deliver, request: &Request) -> Outcome {
    let outcome = reach(id, Also::Nothing, places, disks, deliver, request);
    request.answer(vec![(0, outcome.clone())]);
    outcome
}

/// Asks the image's app `id` for the action `action`, one that it declares (`kit.actions`) and that takes
/// no input, and starts it if it does not run (T2884). `request` is for one, with the press. The answer is
/// one of [`start`]'s.
///
/// For what the desktop's parts and the apps we ship ask of each other: only an app of the image is ever
/// asked (an entry in a person's folder is never taken for one), and never from a sandbox. It is a launch
/// like any other (crate::launch): the app cannot tell who asked, so no action deletes, sends or changes a
/// setting.
pub fn ask_action(id: &str, action: &str, places: &Places, disks: &Disks, deliver: &dyn Deliver, request: &Request) -> Outcome {
    let outcome = reach(id, Also::Action(action), places, disks, deliver, request);
    request.answer(vec![(0, outcome.clone())]);
    outcome
}

/// What a start carries beside itself.
#[derive(Clone, Copy)]
enum Also<'a> {
    Nothing,
    /// A link, which is Settings' alone.
    Link(&'a str),
    /// One of the app's actions.
    Action(&'a str),
}

/// The app `id` started or brought forward, Settings given a link, or an app of the image asked for an action.
fn reach(id: &str, also: Also, places: &Places, disks: &Disks, deliver: &dyn Deliver, request: &Request) -> Outcome {
    if places.is_sandboxed {
        return Outcome::Refused(RefusedBy::Sandbox);
    }
    let link = match also {
        Also::Link(link) => Some(link),
        _ => None,
    };
    let action = match also {
        Also::Action(name) if !crate::launch::is_action_name(name) => return Outcome::AppMissing,
        Also::Action(name) => Some(name),
        _ => None,
    };
    let deadline = Instant::now() + LOOK_WITHIN;
    let look = {
        let (id, mut places) = (id.to_string(), places.clone());
        // Settings is the image's or none, and so is an app that is asked for an action: an entry in a
        // person's folder is never taken for it, and nothing there can keep it from being found.
        places.folders.retain(|f| f.of == Owner::Image || matches!(also, Also::Nothing));
        move || Apps::entries(&[], Some(&id), &places)
    };
    // Its name is not known, nor whether it is there.
    let Ok(entries) = disks.system.run("kit-open-look", LOOK_WITHIN, look) else { return Outcome::StartFailed(App { id: id.to_string(), name: entries::clean(id) }) };
    let within = deadline.saturating_duration_since(Instant::now()).max(APPS_WITHIN);
    let Some(app) = Apps::find(entries, &Arc::new(places.clone()), &disks.programs, within).into_iter().next() else { return Outcome::AppMissing };
    let entry = &app.entry;
    if link.is_some() && !(entry.is_reached_on_bus() && entry.kinds.iter().any(|k| k == SETTINGS_LINKS)) {
        return Outcome::AppMissing;
    }
    if action.is_some() && !(entry.is_image && entry.is_reached_on_bus()) {
        return Outcome::AppMissing;
    }
    if link.is_none() && request.state().runs_already && !entry.is_reached_on_bus() {
        return Outcome::Activated(App::from(entry));
    }
    let uris: Vec<String> = link.map(str::to_string).into_iter().collect();
    let handing = Handing { is_in_front: true, is_start: link.is_none(), ..Handing::new(request, &[0], App::from(entry), places) };
    let reply = if entry.needs_terminal {
        Reply::NotStarted
    } else if entry.is_reached_on_bus() {
        request.ask_press(&entry.id);
        match action {
            Some(action) => deliver.action(&entry.id, action, &handing),
            None => deliver.on_bus(&entry.id, entry.is_image, &uris, &handing),
        }
    } else {
        app.command(&[], places).map_or(Reply::NotStarted, |command| {
            request.ask_press(&entry.id);
            deliver.start(&entry.id, &command, &handing)
        })
    };
    let app = App::from(entry);
    match reply {
        Reply::Taken | Reply::TakenByRunning if link.is_some() => Outcome::Delivered(app),
        Reply::TakenByRunning => Outcome::Activated(app),
        Reply::Taken => Outcome::Started(app),
        // Given up once it was being started: it may be there yet, not asked to come forward.
        Reply::NotHanded if handing.is_started.get() => Outcome::NoAnswer(app),
        Reply::NotHanded => Outcome::Canceled,
        Reply::Refused(_) => Outcome::Refused(RefusedBy::App(app)),
        Reply::NoAnswer => Outcome::NoAnswer(app),
        Reply::NotStarted | Reply::NotText => Outcome::StartFailed(app),
    }
}

/// What an app's refusal says to the caller, by its error's name (crate::launch's, for an app of
/// ours; any other is a refusal and no more).
fn refused(name: &str, app: App, kind: String) -> Outcome {
    let is = |r: Refusal| r.name() == name;
    if is(Refusal::OpensNothing) || is(Refusal::KindNotOpened { path: String::new(), kind: None, opens: Vec::new() }) {
        Outcome::KindNotOpened { app, kind }
    } else if is(Refusal::TooLong) || is(Refusal::BadPath) {
        Outcome::NameNotCarried(app)
    } else if is(Refusal::Unreadable { path: String::new() }) {
        Outcome::FileUnreadable(Unreadable::ByApp)
    } else if is(Refusal::Stalled { path: None }) {
        Outcome::FileUnreadable(Unreadable::TimedOut)
    } else if is(Refusal::NotInHome) {
        Outcome::Refused(RefusedBy::NotInHome(app))
    } else {
        Outcome::Refused(RefusedBy::App(app))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    /// A person's folders, an installed app's and the image's, made for one test.
    pub(super) struct World(pub PathBuf);

    impl Drop for World {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    const GLOBS: &str = "50:image/png:*.png\n50:text/x-python:*.py\n50:text/plain:*.txt\n50:application/x-desktop:*.desktop\n50:a/one:*.two\n50:a/two:*.two\n";

    impl World {
        pub fn new(name: &str) -> World {
            let w = World(std::env::temp_dir().join(format!("kit-apps-{}-{name}", std::process::id())));
            let _ = fs::remove_dir_all(&w.0);
            w.put("image/mime/globs2", GLOBS);
            w.put("image/mime/subclasses", "text/x-python application/x-executable\ntext/x-python text/plain\n");
            w.put("image/mime/aliases", "image/x-png image/png\n");
            w.put("files/a.png", "");
            w.program("view");
            w
        }

        pub fn put(&self, file: &str, text: &str) -> PathBuf {
            let p = self.0.join(file);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(&p, text).unwrap();
            p
        }

        fn program(&self, name: &str) -> PathBuf {
            let p = self.put(&format!("bin/{name}"), "");
            #[cfg(unix)]
            fs::set_permissions(&p, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
            p
        }

        /// An app in `folder` (image, home, flatpak) that declares `kinds`.
        pub fn app(&self, folder: &str, id: &str, kinds: &str) {
            self.entry(folder, id, &format!("Type=Application\nName={id}\nExec=view %f\nMimeType={kinds}\n"));
        }

        pub fn entry(&self, folder: &str, id: &str, lines: &str) {
            self.put(&format!("{folder}/applications/{id}.desktop"), &format!("[Desktop Entry]\n{lines}"));
        }

        pub fn remove(&self, file: &str) {
            fs::remove_file(self.0.join(file)).unwrap();
        }

        pub fn saved(&self, kind: &str, id: &str) {
            self.put("config/mimeapps.list", &format!("[Default Applications]\n{kind}={id}.desktop\n\n[Added Associations]\n{kind}={id}.desktop;\n"));
        }

        fn image(&self, kind: &str, id: &str) {
            self.put("image/applications/mimeapps.list", &format!("[Default Applications]\n{kind}={id}.desktop\n"));
        }

        pub fn places(&self) -> Places {
            let folder = |f: &str, of| Folder { path: self.0.join(f).join("applications"), of };
            Places {
                folders: vec![folder("image", Owner::Image), folder("home", Owner::Person), folder("flatpak", Owner::Apps)],
                saved: self.0.join("config/mimeapps.list"),
                image: self.0.join("image/applications/mimeapps.list"),
                mime: self.0.join("image/mime"),
                text_kinds: self.0.join("image").join(TEXT_KINDS),
                own_folders: vec![self.0.join("tmp"), self.0.join("none")],
                has_manager: false,
                is_sandboxed: false,
                programs: vec![self.0.join("bin")],
                locale: Locale::default(),
                home: self.0.join("home"),
                env: vec![("LANG".into(), "C".into())],
            }
        }

        fn open(&self, file: &str, with: Option<&str>) -> (Outcome, Vec<String>) {
            self.open_with(file, with, Reply::Taken)
        }

        fn open_with(&self, file: &str, with: Option<&str>, reply: Reply) -> (Outcome, Vec<String>) {
            let sent = Sent::new(reply);
            let outcome = open_one(&self.0.join(file), with, &self.places(), &sent, &Request::new(1));
            (outcome, sent.lines())
        }

        /// Several files in one request, each answer in short, and what was sent, by the app.
        fn open_all(&self, files: &[&str], with: Option<&str>, sent: &dyn Deliver) -> Vec<String> {
            let paths: Vec<PathBuf> = files.iter().map(|f| self.0.join(f)).collect();
            open(&paths, with, &self.places(), &Disks::default(), sent, &Request::new(paths.len())).iter().map(short).collect()
        }

        fn candidates(&self, file: &str) -> (Vec<String>, Option<String>) {
            let c = candidates_one(&self.0.join(file), &self.places()).unwrap();
            (c.apps.into_iter().map(|a| a.id).collect(), c.default.ok().map(|(id, _)| id))
        }

        fn default(&self, file: &str) -> Result<(String, DefaultFrom), Reason> {
            candidates_one(&self.0.join(file), &self.places()).unwrap().default
        }
    }

    fn open_one(path: &Path, with: Option<&str>, places: &Places, deliver: &dyn Deliver, request: &Request) -> Outcome {
        let [outcome]: [Outcome; 1] = open(&[path.to_path_buf()], with, places, &Disks::default(), deliver, request).try_into().unwrap();
        outcome
    }

    fn open_one_with(path: &Path, places: &Places, disks: &Disks, request: &Request) -> Outcome {
        open(&[path.to_path_buf()], None, places, disks, &Sent::new(Reply::Taken), request).remove(0)
    }

    fn candidates_one(path: &Path, places: &Places) -> Result<Candidates, Outcome> {
        let [found]: [Result<Candidates, Outcome>; 1] = candidates(&[path.to_path_buf()], places, &Disks::default()).try_into().unwrap();
        found
    }

    /// An answer's name and its app.
    fn short(outcome: &Outcome) -> String {
        match outcome {
            Outcome::Delivered(a) => format!("to {}", a.id),
            Outcome::Canceled => "canceled".into(),
            Outcome::FileMissing => "missing".into(),
            Outcome::ClosedBeforeDelivery => "closed".into(),
            Outcome::NoApp { .. } => "no app".into(),
            Outcome::NeedsChoice { .. } => "choice".into(),
            Outcome::NameNotCarried(a) => format!("name: {}", a.id),
            Outcome::KindNotOpened { app, kind } => format!("{} no {kind}", app.id),
            Outcome::NoAnswer(a) => format!("{}?", a.id),
            Outcome::StartFailed(a) => format!("failed {}", a.id),
            Outcome::Refused(RefusedBy::TooMany) => "too many".into(),
            other => format!("{other:?}"),
        }
    }

    /// A delivery that notes what was sent, and answers as it is told.
    struct Sent {
        reply: Reply,
        sent: Mutex<Vec<String>>,
    }

    impl Sent {
        fn new(reply: Reply) -> Sent {
            Sent { reply, sent: Mutex::default() }
        }

        /// What was sent, sorted: several apps are reached in no order.
        fn lines(&self) -> Vec<String> {
            let mut lines = self.sent.lock().unwrap().clone();
            lines.sort();
            lines
        }

        fn go(&self, line: String, handing: &Handing) -> Reply {
            if !handing.may_go() {
                return Reply::NotHanded;
            }
            self.sent.lock().unwrap().push(line);
            self.reply.clone()
        }
    }

    impl Deliver for Sent {
        fn on_bus(&self, id: &str, is_image: bool, uris: &[String], handing: &Handing) -> Reply {
            self.go(format!("bus {id} {is_image} {}", uris.join(" ")), handing)
        }

        fn action(&self, id: &str, action: &str, handing: &Handing) -> Reply {
            self.go(format!("action {id} {action}"), handing)
        }

        fn start(&self, id: &str, command: &Command, handing: &Handing) -> Reply {
            handing.starts_in("app-x@1.service");
            let args: Vec<_> = command.args[1..].iter().map(|a| String::from_utf8_lossy(a).into_owned()).collect();
            self.go(format!("start {id} {}{}", args.join(" "), if command.is_name_text { "" } else { " (not text)" }), handing)
        }
    }

    fn app(id: &str) -> App {
        App { id: id.into(), name: id.into() }
    }

    /// The desktop's portal as the hold of a drive sees it: it answers `words`, after it has done
    /// `first`, and keeps what it heard until the connection ended.
    #[cfg(unix)]
    fn stand_in_portal(w: &World, words: &'static [&'static str], first: impl FnOnce() + Send + 'static) -> (Places, std::thread::JoinHandle<Vec<String>>) {
        use std::io::{BufRead, BufReader, Write};
        let folder = w.0.join("run");
        fs::create_dir_all(folder.join("rouge-portal")).unwrap();
        let listener = std::os::unix::net::UnixListener::bind(folder.join(crate::drive_hold::SOCKET)).unwrap();
        let heard = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut lines = BufReader::new(stream.try_clone().unwrap()).lines().map(Result::unwrap);
            let asked = lines.next().unwrap();
            first();
            writeln!(stream, "{}", serde_json::json!({ "paths": words })).unwrap();
            std::iter::once(asked).chain(lines).collect()
        });
        let mut places = w.places();
        places.env.push(("XDG_RUNTIME_DIR".into(), folder.into()));
        (places, heard)
    }

    #[cfg(unix)]
    #[test]
    fn a_file_goes_with_its_drive_held_and_the_portal_hears_that_it_went() {
        let w = World::new("h1");
        w.app("flatpak", "org.a", "image/png");
        let file = w.put("files/a.png", "x");
        for (reply, is_out) in [(Reply::Taken, true), (Reply::NoAnswer, true), (Reply::NotStarted, false), (Reply::Refused("no".into()), false)] {
            let (places, heard) = stand_in_portal(&w, &["held"], || {});
            let sent = Sent::new(reply.clone());
            open_one(&file, None, &places, &sent, &Request::new(1));
            assert_eq!(sent.lines().len(), 1, "{reply:?}");
            let heard = heard.join().unwrap();
            // The file's folder, and not its name.
            assert!(heard[0].contains(r#""app":"org.a""#) && heard[0].contains("/files\"") && !heard[0].contains("a.png"), "{heard:?}");
            // (A program is started here, or none: the unit is the one the delivery names.)
            let said = if is_out { r#"{"handed":["app-x@1.service"]}"# } else { r#"{"left":true}"# };
            assert_eq!(&heard[1..], &[said], "{reply:?}");
            fs::remove_file(w.0.join("run").join(crate::drive_hold::SOCKET)).unwrap();
        }
    }

    #[cfg(unix)]
    #[test]
    fn a_file_whose_drive_closed_before_it_was_held_does_not_go() {
        let w = World::new("h2");
        w.app("flatpak", "org.a", "image/png");
        let file = w.put("files/a.png", "x");
        let (places, heard) = stand_in_portal(&w, &["closed"], || {});
        let sent = Sent::new(Reply::Taken);
        assert_eq!(open_one(&file, None, &places, &sent, &Request::new(1)), Outcome::ClosedBeforeDelivery);
        assert_eq!(sent.lines(), Vec::<String>::new());
        assert_eq!(heard.join().unwrap()[1..], [r#"{"left":true}"#]);
    }

    #[cfg(unix)]
    #[test]
    fn a_missing_file_of_a_drive_that_closed_says_so() {
        let w = World::new("h3");
        w.app("flatpak", "org.a", "image/png");
        for (words, outcome) in [(&["closed"] as &[_], Outcome::ClosedBeforeDelivery), (&["other"], Outcome::FileMissing)] {
            let (places, heard) = stand_in_portal(&w, words, || {});
            assert_eq!(open_one(&w.0.join("files/gone.png"), None, &places, &Sent::new(Reply::Taken), &Request::new(1)), outcome);
            // Asked about, and nothing to hold.
            let heard = heard.join().unwrap();
            assert!(heard.len() == 1 && !heard[0].contains(r#""app""#) && heard[0].contains("/files\""), "{heard:?}");
            fs::remove_file(w.0.join("run").join(crate::drive_hold::SOCKET)).unwrap();
        }
    }

    #[cfg(unix)]
    #[test]
    fn many_files_of_one_folder_are_one_question() {
        let w = World::new("h4");
        w.app("flatpak", "org.a", "image/png");
        let files: Vec<PathBuf> = (0..5).map(|i| w.put(&format!("files/{i}.png"), "x")).collect();
        let (places, heard) = stand_in_portal(&w, &["closed"], || {});
        let answers = open(&files, None, &places, &Disks::default(), &Sent::new(Reply::Taken), &Request::new(5));
        assert_eq!(answers, vec![Outcome::ClosedBeforeDelivery; 5]);
        assert_eq!(heard.join().unwrap()[0].matches("file://").count(), 1);
    }

    #[cfg(unix)]
    #[test]
    fn a_portal_that_answers_a_byte_at_a_time_does_not_hold_the_files_up() {
        use std::io::{BufRead, BufReader, Write};
        let w = World::new("h5");
        w.app("flatpak", "org.a", "image/png");
        let file = w.put("files/a.png", "x");
        let folder = w.0.join("run");
        fs::create_dir_all(folder.join("rouge-portal")).unwrap();
        let listener = std::os::unix::net::UnixListener::bind(folder.join(crate::drive_hold::SOCKET)).unwrap();
        std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut asked = String::new();
            BufReader::new(stream.try_clone().unwrap()).read_line(&mut asked).unwrap();
            for byte in b"{\"paths\":[\"closed\"]}\n" {
                std::thread::sleep(Duration::from_millis(500));
                if stream.write_all(&[*byte]).is_err() {
                    return;
                }
            }
        });
        let mut places = w.places();
        places.env.push(("XDG_RUNTIME_DIR".into(), folder.into()));
        let began = Instant::now();
        assert_eq!(open_one(&file, None, &places, &Sent::new(Reply::Taken), &Request::new(1)), Outcome::Delivered(app("org.a")));
        assert!(began.elapsed() < Duration::from_secs(6), "{:?}", began.elapsed());
    }

    fn ask(apps: &[&str], reason: Reason) -> Outcome {
        Outcome::NeedsChoice { kind: "image/png".into(), apps: apps.iter().map(|a| app(a)).collect(), reason }
    }

    #[test]
    fn no_app_one_app_and_a_second_installed_after_it() {
        let w = World::new("counts");
        assert_eq!(w.open("files/a.png", None).0, Outcome::NoApp { kind: "image/png".into(), reason: Reason::NoDefault });
        w.app("flatpak", "org.a", "image/png;");
        let (outcome, sent) = w.open("files/a.png", None);
        assert_eq!(outcome, Outcome::Delivered(app("org.a")));
        assert_eq!(sent, [format!("start org.a {}", w.0.join("files/a.png").display())]);
        w.app("flatpak", "org.b", "image/png;");
        assert_eq!(w.open("files/a.png", None), (ask(&["org.a", "org.b"], Reason::NoDefault), vec![]));
        assert_eq!(w.candidates("files/a.png"), (vec!["org.a".into(), "org.b".into()], None));
    }

    #[test]
    fn the_saved_choice_comes_first_and_is_never_replaced_in_silence() {
        let w = World::new("saved");
        w.app("flatpak", "org.a", "image/png;");
        w.app("flatpak", "org.b", "image/png;");
        w.app("image", "org.c", "image/png;");
        w.image("image/png", "org.c");
        assert_eq!(w.open("files/a.png", None).0, Outcome::Delivered(app("org.c")), "the image's list");
        w.saved("image/png", "org.b");
        assert_eq!(w.open("files/a.png", None).0, Outcome::Delivered(app("org.b")));
        assert_eq!(w.candidates("files/a.png").1.as_deref(), Some("org.b"));
        // Gone, with two others, then one, then none: asked, or told, and never marked as default.
        w.remove("flatpak/applications/org.b.desktop");
        assert_eq!(w.open("files/a.png", None), (ask(&["org.a", "org.c"], Reason::SavedAppUnavailable), vec![]));
        w.remove("flatpak/applications/org.a.desktop");
        assert_eq!(w.open("files/a.png", None), (ask(&["org.c"], Reason::SavedAppUnavailable), vec![]));
        assert_eq!(w.candidates("files/a.png"), (vec!["org.c".into()], None));
        w.remove("image/applications/org.c.desktop");
        assert_eq!(w.open("files/a.png", None).0, Outcome::NoApp { kind: "image/png".into(), reason: Reason::SavedAppUnavailable });
        // Installed again: the choice is there still.
        w.app("flatpak", "org.b", "image/png;");
        assert_eq!(w.open("files/a.png", None).0, Outcome::Delivered(app("org.b")));
        // It stopped declaring the kind.
        w.app("flatpak", "org.b", "image/gif;");
        w.app("flatpak", "org.a", "image/png;");
        assert_eq!(w.open("files/a.png", None).0, ask(&["org.a"], Reason::SavedAppUnavailable));
    }

    #[test]
    fn a_choice_is_the_first_app_of_its_line_and_what_cannot_be_read_asks() {
        let w = World::new("choice");
        w.app("flatpak", "org.a", "image/png;");
        w.app("flatpak", "org.b", "image/png;");
        w.image("image/png", "org.b");
        let list = |lines: &str| w.put("config/mimeapps.list", &format!("[Default Applications]\n{lines}\n"));
        let gone = (ask(&["org.a", "org.b"], Reason::SavedAppUnavailable), vec![]);
        list("image/png=org.a.desktop;org.b.desktop;");
        assert_eq!(w.open("files/a.png", None).0, Outcome::Delivered(app("org.a")));
        for line in ["org.gone.desktop;org.a.desktop;", "org.a;org.b.desktop;", "org.a.desktop.bak", "nothing"] {
            list(&format!("image/png={line}"));
            assert_eq!(w.open("files/a.png", None), gone, "{line}");
        }
        fs::write(w.0.join("config/mimeapps.list"), b"[Default Applications]\nimage/png=\xff.desktop\n").unwrap();
        assert_eq!(w.open("files/a.png", None), gone, "a name that is not text");
        // No line for the kind, an empty one, or no list: the image's.
        for lines in ["image/gif=org.a.desktop", "image/png=", "image/png=;;"] {
            list(lines);
            assert_eq!(w.open("files/a.png", None).0, Outcome::Delivered(app("org.b")), "{lines}");
        }
        w.remove("config/mimeapps.list");
        assert_eq!(w.open("files/a.png", None).0, Outcome::Delivered(app("org.b")));
        // There, and too long or not a file: what was chosen is not known, and that is said apart.
        let unread = (ask(&["org.a", "org.b"], Reason::ChoicesUnreadable), vec![]);
        list(&"#".repeat(entries::MAX_FILE_BYTES as usize));
        assert_eq!(w.open("files/a.png", None), unread, "too long");
        assert_eq!(w.open("files/a.png", Some("org.a")).0, Outcome::Delivered(app("org.a")), "once, in any of them");
        w.remove("config/mimeapps.list");
        fs::create_dir(w.0.join("config/mimeapps.list")).unwrap();
        assert_eq!(w.open("files/a.png", None), unread, "a folder");
        assert_eq!(w.default("files/a.png"), Err(Reason::ChoicesUnreadable));
        fs::remove_dir(w.0.join("config/mimeapps.list")).unwrap();
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink("nowhere", w.0.join("config/mimeapps.list")).unwrap();
            assert_eq!(w.open("files/a.png", None), unread, "a link to nothing");
            w.remove("config/mimeapps.list");
        }
        // The image's list, which may refuse the kind, asks too.
        w.put("image/applications/mimeapps.list", &"#".repeat(entries::MAX_FILE_BYTES as usize + 1));
        w.remove("flatpak/applications/org.a.desktop");
        assert_eq!(w.open("files/a.png", None), (ask(&["org.b"], Reason::NoDefault), vec![]));
    }

    #[test]
    fn a_default_says_whose_choice_it_is() {
        let w = World::new("whose");
        w.app("flatpak", "org.a", "image/png;");
        let from = |id: &str, from| Ok((id.to_string(), from));
        assert_eq!(w.default("files/a.png"), from("org.a", DefaultFrom::OnlyApp));
        // The same app, chosen: it stays when a second one is installed.
        w.saved("image/png", "org.a");
        assert_eq!(w.default("files/a.png"), from("org.a", DefaultFrom::Person));
        w.app("flatpak", "org.b", "image/png;");
        assert_eq!(w.default("files/a.png"), from("org.a", DefaultFrom::Person));
        w.image("image/png", "org.b");
        assert_eq!(w.default("files/a.png"), from("org.a", DefaultFrom::Person));
        w.remove("config/mimeapps.list");
        assert_eq!(w.default("files/a.png"), from("org.b", DefaultFrom::System));
        w.remove("image/applications/mimeapps.list");
        assert_eq!(w.default("files/a.png"), Err(Reason::NoDefault));
        w.saved("image/png", "org.gone");
        assert_eq!(w.default("files/a.png"), Err(Reason::SavedAppUnavailable));
    }

    #[test]
    fn an_editor_of_plain_text_opens_the_images_text_kinds_and_no_other() {
        let w = World::new("text");
        w.put("files/a.py", "");
        w.app("flatpak", "org.text", "text/plain;");
        let none = || Outcome::NoApp { kind: "text/x-python".into(), reason: Reason::NoDefault };
        assert_eq!(w.open("files/a.py", None).0, none(), "no list: the very kind only");
        w.put(&format!("image/{TEXT_KINDS}"), "application/json\ntext/x-python\n");
        assert_eq!(w.open("files/a.py", None).0, Outcome::Delivered(app("org.text")));
        assert_eq!(w.open("files/a.py", Some("org.text")).0, Outcome::Delivered(app("org.text")));
        assert_eq!(w.candidates("files/a.png"), (vec![], None), "a kind that is not on it");
        // It can be chosen for the kind, and is offered beside an app that declares the kind itself.
        w.app("flatpak", "org.python", "text/x-python;");
        assert_eq!(w.candidates("files/a.py"), (vec!["org.python".into(), "org.text".into()], None));
        w.saved("text/x-python", "org.text");
        assert_eq!(w.default("files/a.py"), Ok(("org.text".into(), DefaultFrom::Person)));
        w.remove("config/mimeapps.list");
        // A list an installed app brings is not read, nor is one that cannot be read.
        w.remove("flatpak/applications/org.python.desktop");
        w.remove(&format!("image/{TEXT_KINDS}"));
        w.put(&format!("flatpak/{TEXT_KINDS}"), "text/x-python\n");
        assert_eq!(w.open("files/a.py", None).0, none());
        w.put(&format!("image/{TEXT_KINDS}"), &"text/x-python\n".repeat(40_000));
        assert_eq!(w.open("files/a.py", None).0, none(), "too long");
    }

    #[test]
    fn a_file_of_two_kinds_asks_when_their_choices_differ() {
        let w = World::new("two-kinds");
        w.put("files/a.two", "");
        for id in ["org.a", "org.b"] {
            w.app("flatpak", id, "a/one;a/two;");
        }
        let list = |file: &str, one: &str, two: &str| w.put(file, &format!("[Default Applications]\na/one={one}\na/two={two}\n"));
        let asked = |reason| (Outcome::NeedsChoice { kind: "a/one".into(), apps: vec![app("org.a"), app("org.b")], reason }, vec![]);
        for (one, two, outcome) in [
            ("org.a.desktop", "org.b.desktop", Err(Reason::NoDefault)),
            ("org.a.desktop", "org.gone.desktop", Err(Reason::NoDefault)),
            ("org.b.desktop", "org.b.desktop", Ok("org.b")),
            ("", "org.b.desktop", Ok("org.b")),
            ("org.gone.desktop", "org.b.desktop", Err(Reason::NoDefault)),
            ("org.gone.desktop", "", Err(Reason::SavedAppUnavailable)),
        ] {
            list("config/mimeapps.list", one, two);
            let got = w.open("files/a.two", None);
            match outcome {
                Ok(id) => assert_eq!(got.0, Outcome::Delivered(app(id)), "{one} {two}"),
                Err(reason) => assert_eq!(got, asked(reason), "{one} {two}"),
            }
        }
        // The image refuses one of the two: neither has a default, also when the person chose an app
        // for the other. Their choice for the refused one itself is theirs to make.
        let refusing = format!("{REFUSING}.desktop");
        w.remove("config/mimeapps.list");
        list("image/applications/mimeapps.list", "org.a.desktop", &refusing);
        assert_eq!(w.open("files/a.two", None), asked(Reason::NoDefault));
        list("config/mimeapps.list", "org.a.desktop", "");
        assert_eq!(w.open("files/a.two", None), asked(Reason::NoDefault));
        list("config/mimeapps.list", "org.a.desktop", "org.a.desktop");
        assert_eq!(w.open("files/a.two", None).0, Outcome::Delivered(app("org.a")));
        // Two defaults of the image's that differ ask, in either order, and one said twice does not.
        w.remove("config/mimeapps.list");
        // One that is not there does not leave the other's alone, unless its line has a next that is.
        for (one, two, outcome) in [
            ("org.a", "org.b", None),
            ("org.b", "org.a", None),
            ("org.b", "org.b", Some("org.b")),
            ("org.gone", "org.b", None),
            ("org.gone.desktop;org.b", "org.b", Some("org.b")),
        ] {
            list("image/applications/mimeapps.list", &format!("{one}.desktop"), &format!("{two}.desktop"));
            let expected = outcome.map_or_else(|| asked(Reason::NoDefault).0, |id| Outcome::Delivered(app(id)));
            assert_eq!(w.open("files/a.two", None).0, expected, "{one} {two}");
        }
        // The person's choice for one and the image's for the other: the same, or asked.
        list("image/applications/mimeapps.list", "org.a.desktop", "org.b.desktop");
        list("config/mimeapps.list", "org.a.desktop", "");
        assert_eq!(w.open("files/a.two", None), asked(Reason::NoDefault));
        list("config/mimeapps.list", "org.b.desktop", "");
        assert_eq!(w.default("files/a.two"), Ok(("org.b".into(), DefaultFrom::Person)));
        // Chosen for both, and it opens one of them alone: it is what the person chose for the file.
        list("config/mimeapps.list", "org.a.desktop", "org.a.desktop");
        w.app("flatpak", "org.a", "a/two;");
        assert_eq!(w.default("files/a.two"), Ok(("org.a".into(), DefaultFrom::Person)));
    }

    #[cfg(unix)]
    #[test]
    fn a_file_reached_through_a_temporary_folder_goes_to_no_app() {
        use std::os::unix::fs::symlink;
        let w = World::new("temporary");
        w.app("flatpak", "org.a", "image/png;inode/directory;");
        w.put("tmp/in/a.png", "");
        w.put("tmp-other/a.png", "");
        let link = |to: &str, from: &str| symlink(w.0.join(to), w.0.join(from)).unwrap();
        link("tmp/in/a.png", "files/link.png");
        link("tmp/in", "files/folder");
        link("files/a.png", "tmp/out.png");
        link("tmp/out.png", "files/through.png");
        symlink("../tmp/in/a.png", w.0.join("files/relative.png")).unwrap();
        link("files/a.png", "files/fine.png");
        let refused = Outcome::Refused(RefusedBy::TemporaryFolder);
        for file in ["tmp/in/a.png", "tmp", "files/../tmp/in/a.png", "files/link.png", "files/folder/a.png", "files/through.png", "files/relative.png"] {
            for with in [None, Some("org.a")] {
                assert_eq!(w.open(file, with), (refused.clone(), vec![]), "{file}");
            }
            assert_eq!(candidates_one(&w.0.join(file), &w.places()), Err(refused.clone()), "{file}");
        }
        for file in ["files/a.png", "files/fine.png", "tmp-other/a.png", "tmp/../files/./a.png"] {
            let expected = if file.starts_with("tmp/") { refused.clone() } else { Outcome::Delivered(app("org.a")) };
            assert_eq!(w.open(file, None).0, expected, "{file}");
        }
        assert_eq!(w.open("tmp/none.png", None).0, Outcome::FileMissing);
    }

    // A Mac keeps no such name.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_name_that_is_not_text_is_told_by_the_name_itself() {
        use std::os::unix::ffi::OsStringExt;
        let w = World::new("not-text");
        let file = OsString::from_vec([w.0.join("files/").as_os_str().as_encoded_bytes(), b"\xff.png"].concat());
        fs::write(&file, "").unwrap();
        let open = || {
            let sent = Sent::new(Reply::Taken);
            let outcome = open_one(Path::new(&file), Some("org.a"), &w.places(), &sent, &Request::new(1));
            (outcome, sent.lines())
        };
        // On the bus its address goes, every byte of the name escaped.
        w.entry("flatpak", "org.a", "Type=Application\nName=org.a\nDBusActivatable=true\nMimeType=image/png;\n");
        assert_eq!(open(), (Outcome::Delivered(app("org.a")), vec![format!("bus org.a false {}", entries::file_uri(file.as_encoded_bytes()))]));
        // On a command line its address is text, and the delivery is told that the name is not.
        w.entry("flatpak", "org.a", "Type=Application\nName=org.a\nExec=view %u\nMimeType=image/png;\n");
        assert_eq!(open().1, [format!("start org.a {} (not text)", entries::file_uri(file.as_encoded_bytes()))]);
    }

    #[test]
    fn an_app_kept_out_of_the_menus_opens_files_as_any_other() {
        let w = World::new("no-display");
        w.entry("flatpak", "org.a", "Type=Application\nName=org.a\nExec=view %f\nNoDisplay=true\nMimeType=image/png;\n");
        assert_eq!(w.candidates("files/a.png"), (vec!["org.a".into()], Some("org.a".into())));
        // The refusing entry stays out by its id, whatever it says of itself.
        w.entry("image", REFUSING, "Type=Application\nName=Not Opened\nExec=view %F\nMimeType=image/png;\n");
        assert_eq!(w.candidates("files/a.png").0, ["org.a"]);
    }

    #[test]
    fn an_app_that_needs_a_terminal_is_not_offered_and_starts_nothing() {
        let w = World::new("terminal");
        w.entry("flatpak", "org.a", "Type=Application\nName=org.a\nExec=view %f\nTerminal=true\nMimeType=image/png;\n");
        assert_eq!(w.candidates("files/a.png"), (vec![], None));
        assert_eq!(w.open("files/a.png", Some("org.a")), (Outcome::StartFailed(app("org.a")), vec![]));
        w.entry("flatpak", "org.a", "Type=Application\nName=org.a\nDBusActivatable=true\nTerminal=true\nMimeType=image/png;\n");
        assert_eq!(w.candidates("files/a.png"), (vec![], None));
        assert_eq!(w.open("files/a.png", Some("org.a")), (Outcome::StartFailed(app("org.a")), vec![]), "nor on the bus");
    }

    #[test]
    fn an_installed_app_that_takes_no_file_is_not_said_to_be_gone() {
        let w = World::new("no-place");
        for exec in ["view", "view \"%f\""] {
            w.entry("flatpak", "org.a", &format!("Type=Application\nName=org.a\nExec={exec}\nMimeType=image/png;\n"));
            assert_eq!(w.candidates("files/a.png"), (vec![], None));
            assert_eq!(w.open("files/a.png", Some("org.a")), (Outcome::StartFailed(app("org.a")), vec![]), "{exec}");
            w.entry("flatpak", "org.a", &format!("Type=Application\nName=org.a\nExec={exec}\nMimeType=a/one;\n"));
            assert_eq!(w.open("files/a.png", Some("org.a")).0, Outcome::KindNotOpened { app: app("org.a"), kind: "image/png".into() }, "{exec}");
        }
        // One whose program is gone is gone, whether its line takes a file or not.
        for exec in ["gone", "gone %f", "gone \"%f\"", "/opt/gone"] {
            w.entry("flatpak", "org.a", &format!("Type=Application\nName=org.a\nExec={exec}\nMimeType=image/png;\n"));
            assert_eq!(w.open("files/a.png", Some("org.a")), (Outcome::AppMissing, vec![]), "{exec}");
        }
    }

    #[cfg(unix)]
    #[test]
    fn a_socket_or_a_device_is_no_apps_whatever_it_declares() {
        let w = World::new("sockets");
        w.app("flatpak", "org.a", "inode/socket;inode/directory;");
        let _socket = std::os::unix::net::UnixListener::bind(w.0.join("files/s")).unwrap();
        assert_eq!(w.open("files/s", None), (Outcome::NoApp { kind: "inode/socket".into(), reason: Reason::NoDefault }, vec![]));
        assert_eq!(w.open("files/s", Some("org.a")), (Outcome::KindNotOpened { app: app("org.a"), kind: "inode/socket".into() }, vec![]));
        assert_eq!(w.open("files", None).0, Outcome::Delivered(app("org.a")));
    }

    #[test]
    fn a_kind_reached_only_through_a_subclass_or_an_alias_is_neither_offered_nor_opened() {
        let w = World::new("exact");
        w.put("files/a.py", "");
        w.put("files/a.desktop", "");
        // By the image's database, and by one the app brought: the second is not even read.
        w.app("flatpak", "org.text", "text/plain;application/x-executable;application/octet-stream;");
        w.app("flatpak", "org.alias", "image/x-png;");
        w.app("flatpak", "org.mine", "application/x-mine;");
        w.put("flatpak/mime/subclasses", "text/x-python application/x-mine\nimage/png application/x-mine\napplication/x-desktop application/x-mine\n");
        w.put("flatpak/mime/aliases", "image/png application/x-mine\n");
        for (file, kind) in [("files/a.py", "text/x-python"), ("files/a.png", "image/png"), ("files/a.desktop", "application/x-desktop")] {
            assert_eq!(w.open(file, None), (Outcome::NoApp { kind: kind.into(), reason: Reason::NoDefault }, vec![]));
            assert_eq!(w.candidates(file), (vec![], None));
            for id in ["org.text", "org.alias", "org.mine"] {
                assert_eq!(w.open(file, Some(id)), (Outcome::KindNotOpened { app: app(id), kind: kind.into() }, vec![]), "{file} {id}");
            }
            // Nor by a saved line, or the image's, that names one of them.
            w.saved(kind, "org.mine");
            assert_eq!(w.open(file, None).0, Outcome::NoApp { kind: kind.into(), reason: Reason::SavedAppUnavailable });
            w.remove("config/mimeapps.list");
        }
    }

    #[test]
    fn the_refusing_entry_means_no_default_and_is_never_used() {
        let w = World::new("refusing");
        w.put("files/a.desktop", "");
        let kind = "application/x-desktop";
        w.entry("image", REFUSING, "Type=Application\nName=Not Opened\nExec=view %F\nNoDisplay=true\nMimeType=application/x-desktop;\n");
        w.image(kind, REFUSING);
        assert_eq!(w.open("files/a.desktop", None).0, Outcome::NoApp { kind: kind.into(), reason: Reason::NoDefault });
        w.app("flatpak", "org.a", kind);
        let asked = Outcome::NeedsChoice { kind: kind.into(), apps: vec![app("org.a")], reason: Reason::NoDefault };
        assert_eq!(w.open("files/a.desktop", None), (asked, vec![]), "one app that declares it is not used unasked");
        assert_eq!(w.open("files/a.desktop", Some(REFUSING)), (Outcome::AppMissing, vec![]));
        w.saved(kind, "org.a");
        assert_eq!(w.open("files/a.desktop", None).0, Outcome::Delivered(app("org.a")), "the person chose it");
    }

    #[test]
    fn an_id_the_image_names_is_the_images() {
        let w = World::new("image");
        w.entry("image", "org.a", "Type=Application\nName=Ours\nDBusActivatable=true\nMimeType=image/png;\n");
        w.entry("home", "org.a", "Type=Application\nName=Not ours\nExec=view %f\nMimeType=image/png;\n");
        let (outcome, sent) = w.open("files/a.png", None);
        assert_eq!(outcome, Outcome::Delivered(App { id: "org.a".into(), name: "Ours".into() }));
        assert_eq!(sent, [format!("bus org.a true {}", entries::file_uri(w.0.join("files/a.png").as_os_str().as_encoded_bytes()))]);
        w.entry("home", "org.a", "Hidden=true\n");
        assert_eq!(w.open("files/a.png", None).0, outcome);
        // Any other id: the person's folder comes before the installed apps', and can remove one.
        w.app("flatpak", "org.b", "image/gif;");
        w.entry("home", "org.b", "Hidden=true\n");
        assert_eq!(w.open("files/a.png", Some("org.b")).0, Outcome::AppMissing);
    }

    #[test]
    fn an_app_without_its_program_is_not_installed() {
        let w = World::new("programs");
        w.entry("home", "org.gone", "Type=Application\nExec=gone %f\nMimeType=image/png;\n");
        w.entry("home", "org.needs", "Type=Application\nTryExec=gone\nExec=view %f\nMimeType=image/png;\n");
        w.entry("home", "org.folder", "Type=Application\nExec=bin/view %f\nMimeType=image/png;\n");
        w.put("bin/plain", "");
        w.entry("home", "org.plain", "Type=Application\nExec=plain %f\nMimeType=image/png;\n");
        assert_eq!(w.candidates("files/a.png"), (vec![], None));
        assert_eq!(w.open("files/a.png", Some("org.gone")).0, Outcome::AppMissing);
        w.program("gone");
        assert_eq!(w.candidates("files/a.png").0, ["org.gone", "org.needs"]);
    }

    #[test]
    fn an_app_starts_in_its_own_folder_or_the_persons_with_the_sessions_variables() {
        let w = World::new("start");
        w.app("home", "org.a", "image/png;");
        let of = |id: &str| {
            let look = Look::at(&[w.0.join("files/a.png")], Some(id), &w.places(), &Disks::default(), &|| false);
            look.apps.installed[0].command(&[Path::new("/x.png")], &w.places()).unwrap()
        };
        assert_eq!((of("org.a").program, of("org.a").dir), (w.0.join("bin/view"), w.0.join("home")));
        assert_eq!(of("org.a").env, w.places().env);
        for (path, dir) in [("/usr", PathBuf::from("/usr")), ("usr", w.0.join("home"))] {
            w.entry("home", "org.b", &format!("Type=Application\nExec=view %f\nPath={path}\nMimeType=image/png;\n"));
            assert_eq!(of("org.b").dir, dir);
        }
        for kept in ["PATH", "HOME", "LANG", "WAYLAND_DISPLAY", "XDG_RUNTIME_DIR", "DBUS_SESSION_BUS_ADDRESS", "NODE_OPTIONS", "MY_KIT_"] {
            assert!(is_handed_on(kept), "{kept}");
        }
        for ours in [
            "KIT_APP_ID",
            "RUNE_X",
            "WAYLAND_SOCKET",
            "XDG_ACTIVATION_TOKEN",
            "DESKTOP_STARTUP_ID",
            "MALLOC_ARENA_MAX",
            "INVOCATION_ID",
            "LISTEN_FDS",
            "DBUS_STARTER_ADDRESS",
            "PWD",
            "TMPDIR",
            "ROUGE_RESERVED_DIR",
            "NODE_CHANNEL_FD",
            "NODE_CHANNEL_SERIALIZATION_MODE",
            "NODE_UNIQUE_ID",
        ] {
            assert!(!is_handed_on(ours), "{ours}");
        }
        // Its program was found in the look, and is not looked for again.
        let look = Look::at(&[w.0.join("files/a.png")], None, &w.places(), &Disks::default(), &|| false);
        w.remove("bin/view");
        assert_eq!(look.apps.installed[0].command(&[Path::new("/x.png")], &w.places()).unwrap().program, w.0.join("bin/view"));
    }

    #[test]
    fn an_app_gets_the_sessions_folders_where_we_have_our_own() {
        let env = |of: &[(&str, &str)]| {
            let mut env = session_env(of.iter().map(|(k, v)| (k.into(), v.into())));
            env.sort();
            env.into_iter().map(|(k, v)| format!("{}={}", k.to_string_lossy(), v.to_string_lossy())).collect::<Vec<_>>()
        };
        // Ours and the session's, in either order; one the session has no value for but its own name.
        assert_eq!(
            env(&[("XDG_DATA_HOME", "/ours"), ("HOST_XDG_DATA_HOME", "/person"), ("HOST_XDG_CACHE_HOME", "/cache"), ("XDG_CACHE_HOME", "/ours"), ("HOST_XDG_CONFIG_HOME", "/config"), ("TMPDIR", "/ours")]),
            ["XDG_CACHE_HOME=/cache", "XDG_CONFIG_HOME=/config", "XDG_DATA_HOME=/person"]
        );
        // Said empty: the session has none, and ours is not it.
        assert_eq!(env(&[("XDG_DATA_HOME", "/ours"), ("HOST_XDG_DATA_HOME", "")]), Vec::<String>::new());
        // None said: the session's are the ones we have.
        assert_eq!(env(&[("XDG_DATA_HOME", "/person"), ("XDG_STATE_HOME", "/state"), ("LANG", "C")]), ["LANG=C", "XDG_DATA_HOME=/person", "XDG_STATE_HOME=/state"]);
    }

    #[test]
    fn files_that_cannot_be_opened_are_told_apart() {
        let w = World::new("files");
        w.app("flatpak", "org.a", "image/png;inode/directory;inode/fifo;");
        assert_eq!(w.open("files/none.png", None).0, Outcome::FileMissing);
        assert_eq!(w.open("files/a.png/below", None).0, Outcome::FileMissing);
        assert_eq!(w.open("files", None).0, Outcome::Delivered(app("org.a")), "a folder has a kind too");
        assert_eq!(w.open("files/a.two", None).0, Outcome::FileMissing);
        w.put("files/a.two", "");
        w.app("flatpak", "org.two", "a/two;");
        assert_eq!(w.open("files/a.two", None).0, Outcome::Delivered(app("org.two")), "either of two equal kinds");
        let mut places = w.places();
        places.is_sandboxed = true;
        let png = w.0.join("files/a.png");
        assert_eq!(candidates_one(&png, &places), Err(Outcome::Refused(RefusedBy::Sandbox)));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_file_the_person_may_not_read_starts_nothing() {
        use std::os::unix::fs::PermissionsExt;
        let w = World::new("unreadable");
        w.app("flatpak", "org.a", "image/png;");
        fs::set_permissions(w.0.join("files/a.png"), PermissionsExt::from_mode(0o000)).unwrap();
        // The checks' containers may run them as root, which reads everything.
        if fs::File::open(w.0.join("files/a.png")).is_err() {
            assert_eq!(w.open("files/a.png", None), (Outcome::FileUnreadable(Unreadable::Error(13)), vec![]));
        }
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_name_that_is_not_text_is_handed_by_its_bytes() {
        use std::os::unix::ffi::OsStrExt;
        let w = World::new("bytes");
        w.app("flatpak", "org.a", "image/png;");
        let file = w.0.join("files").join(std::ffi::OsStr::from_bytes(b"\xff\xfe.png"));
        fs::write(&file, "").unwrap();
        struct Bytes(Mutex<Vec<u8>>);
        impl Deliver for Bytes {
            fn on_bus(&self, _: &str, _: bool, uris: &[String], _: &Handing) -> Reply {
                *self.0.lock().unwrap() = uris[0].as_bytes().to_vec();
                Reply::Taken
            }
            fn start(&self, _: &str, command: &Command, _: &Handing) -> Reply {
                *self.0.lock().unwrap() = command.args[1].clone();
                Reply::Taken
            }
        }
        let sent = Bytes(Mutex::default());
        let go = || open_one(&file, None, &w.places(), &sent, &Request::new(1));
        assert_eq!(go(), Outcome::Delivered(app("org.a")));
        assert_eq!(*sent.0.lock().unwrap(), file.as_os_str().as_bytes());
        w.entry("flatpak", "org.a", "Type=Application\nName=org.a\nDBusActivatable=true\nMimeType=image/png;\n");
        sent.0.lock().unwrap().clear();
        assert_eq!(go(), Outcome::Delivered(app("org.a")));
        assert_eq!(*sent.0.lock().unwrap(), entries::file_uri(file.as_os_str().as_bytes()).into_bytes(), "the bus carries its address");
    }

    #[test]
    fn an_answer_is_told_by_its_name_and_no_second_app_is_tried() {
        let w = World::new("answers");
        w.app("flatpak", "org.a", "image/png;");
        w.app("flatpak", "org.b", "image/png;");
        w.saved("image/png", "org.a");
        let a = || app("org.a");
        let refusal = |r: Refusal| Reply::Refused(r.name().to_string());
        let kind = || "image/png".to_string();
        for (reply, outcome) in [
            (Reply::NoAnswer, Outcome::NoAnswer(a())),
            (Reply::NotStarted, Outcome::StartFailed(a())),
            (Reply::NotText, Outcome::NameNotCarried(a())),
            (refusal(Refusal::OpensNothing), Outcome::KindNotOpened { app: a(), kind: kind() }),
            (refusal(Refusal::KindNotOpened { path: "/x".into(), kind: None, opens: vec![] }), Outcome::KindNotOpened { app: a(), kind: kind() }),
            (refusal(Refusal::BadPath), Outcome::NameNotCarried(a())),
            (refusal(Refusal::Unreadable { path: "/x".into() }), Outcome::FileUnreadable(Unreadable::ByApp)),
            (refusal(Refusal::Stalled { path: None }), Outcome::FileUnreadable(Unreadable::TimedOut)),
            (refusal(Refusal::NotInHome), Outcome::Refused(RefusedBy::NotInHome(a()))),
            (refusal(Refusal::TooFast), Outcome::Refused(RefusedBy::App(a()))),
            (refusal(Refusal::NotACopy), Outcome::Refused(RefusedBy::App(a()))),
            (Reply::Refused("org.example.Other".into()), Outcome::Refused(RefusedBy::App(a()))),
        ] {
            let (got, sent) = w.open_with("files/a.png", None, reply);
            assert_eq!((got, sent.len()), (outcome, 1));
        }
    }

    #[test]
    fn a_request_given_up_in_time_sends_nothing_and_too_late_says_who_may_have_it() {
        let w = World::new("given-up");
        w.app("flatpak", "org.a", "image/png;");
        let sent = Sent::new(Reply::Taken);
        let (request, places) = (Request::new(1), w.places());
        let handing = Handing::new(&request, &[0], app("org.a"), &places);
        assert!(!handing.is_given_up());
        assert_eq!(request.give_up(), [Outcome::Canceled]);
        assert!(handing.is_given_up());
        let png = w.0.join("files/a.png");
        assert_eq!(open_one(&png, None, &w.places(), &sent, &request), Outcome::Canceled);
        assert!(sent.lines().is_empty());
        let request = Request::new(1);
        assert!(Handing::new(&request, &[0], app("org.a"), &places).may_go());
        assert_eq!(request.give_up(), [Outcome::NoAnswer(app("org.a"))]);
        // Answered already: that answer stays.
        let request = Request::new(1);
        assert_eq!(open_one(&png, None, &w.places(), &sent, &request), Outcome::Delivered(app("org.a")));
        assert_eq!(request.give_up(), [Outcome::Delivered(app("org.a"))]);
    }

    #[test]
    fn a_file_that_did_not_arrive_can_be_given_up_again() {
        let (request, places) = (Request::new(1), World::new("again").places());
        let handing = Handing::new(&request, &[0], app("org.a"), &places);
        assert!(handing.may_go());
        handing.did_not_arrive();
        assert!(!handing.is_given_up() && handing.may_go(), "it goes to the app's next process");
        // Given up while it was on its way: too late then, and nothing more is sent once it is known
        // not to have arrived.
        assert_eq!(request.give_up(), [Outcome::NoAnswer(app("org.a"))]);
        handing.did_not_arrive();
        assert!(handing.is_given_up() && !handing.may_go());
        assert_eq!((handing.variable("LANG"), handing.variable("HOME")), (Some("C".as_ref()), None));
        // Given up once it is known not to have arrived: in time.
        let request = Request::new(1);
        let handing = Handing::new(&request, &[0], app("org.a"), &places);
        assert!(handing.may_go());
        handing.did_not_arrive();
        assert_eq!(request.give_up(), [Outcome::Canceled]);
        assert!(!handing.may_go());
    }

    /// An app that takes files by `exec`, or on the bus when there is none.
    fn by(w: &World, id: &str, exec: &str, kinds: &str) {
        let way = if exec.is_empty() { "DBusActivatable=true".into() } else { format!("Exec={exec}") };
        w.entry("flatpak", id, &format!("Type=Application\nName={id}\n{way}\nMimeType={kinds}\n"));
    }

    #[test]
    fn files_go_to_their_apps_together_and_in_their_order() {
        let w = World::new("several");
        by(&w, "org.bus", "", "image/png;");
        by(&w, "org.many", "view %F", "text/plain;");
        by(&w, "org.one", "view %f", "a/one;");
        let files = ["files/b.png", "files/2.txt", "files/a.png", "files/none.png", "files/1.txt", "files/y.two", "files/x.two", "files/a.xyz", "files/c.png"];
        files.iter().filter(|f| !f.contains("none")).for_each(|f| drop(w.put(f, "")));
        let sent = Sent::new(Reply::Taken);
        assert_eq!(w.open_all(&files, None, &sent), ["to org.bus", "to org.many", "to org.bus", "missing", "to org.many", "to org.one", "to org.one", "no app", "to org.bus"]);
        let uri = |f: &str| entries::file_uri(w.0.join("files").join(f).as_os_str().as_encoded_bytes());
        let path = |f: &str| w.0.join("files").join(f).display().to_string();
        // One launch, one start, and for the app that takes one file a start each, one after the other.
        assert_eq!(
            sent.sent.lock().unwrap().iter().filter(|l| l.contains("org.one")).collect::<Vec<_>>(),
            [&format!("start org.one {}", path("y.two")), &format!("start org.one {}", path("x.two"))]
        );
        let mut all = vec![
            format!("bus org.bus false {} {} {}", uri("b.png"), uri("a.png"), uri("c.png")),
            format!("start org.many {} {}", path("2.txt"), path("1.txt")),
            format!("start org.one {}", path("x.two")),
            format!("start org.one {}", path("y.two")),
        ];
        all.sort();
        assert_eq!(sent.lines(), all);
        // The same file twice is two files, as given.
        let sent = Sent::new(Reply::Taken);
        assert_eq!(w.open_all(&["files/1.txt", "files/1.txt"], None, &sent), ["to org.many"; 2]);
        assert_eq!(sent.lines(), [format!("start org.many {0} {0}", path("1.txt"))]);
        assert!(w.open_all(&[], None, &sent).is_empty());
        // All in one app: one that does not open a file's kind is not given that one.
        let sent = Sent::new(Reply::Taken);
        assert_eq!(w.open_all(&["files/1.txt", "files/a.png", "files/2.txt"], Some("org.many"), &sent), ["to org.many", "org.many no image/png", "to org.many"]);
        assert_eq!(sent.lines(), [format!("start org.many {} {}", path("1.txt"), path("2.txt"))]);
        assert_eq!(w.open_all(&["files/1.txt", "files/none.png"], Some("org.gone"), &sent), ["AppMissing", "missing"]);
    }

    #[test]
    fn a_request_starts_no_more_programs_than_it_may() {
        let w = World::new("starts");
        by(&w, "org.png", "view %f", "image/png;");
        by(&w, "org.txt", "view %f", "text/plain;");
        by(&w, "org.two", "view %U", "a/one;");
        by(&w, "org.py", "", "text/x-python;");
        let names = |of: &[(&str, usize)]| of.iter().flat_map(|(kind, n)| (0..*n).map(move |i| format!("files/{i}.{kind}"))).collect::<Vec<_>>();
        let all = names(&[("png", 17), ("txt", 17), ("two", 17), ("py", 17)]);
        all.iter().for_each(|f| drop(w.put(f, "")));
        let go = |of: &[(&str, usize)]| {
            let (sent, files) = (Sent::new(Reply::Taken), names(of));
            let answers = w.open_all(&files.iter().map(String::as_str).collect::<Vec<_>>(), None, &sent);
            // How many in a row have each answer, and how many starts and launches there were.
            let mut runs: Vec<String> = Vec::new();
            answers.chunk_by(|a, b| a == b).for_each(|same| runs.push(format!("{} {}", same.len(), same[0])));
            (runs.join(", "), sent.lines().len())
        };
        assert_eq!(go(&[("png", 16)]), ("16 to org.png".into(), 16));
        assert_eq!(go(&[("png", 17)]), ("17 too many".into(), 0));
        // The first has its ten, the second would need more than are left, and the others still go: one
        // start for all of a program's files, and a launch on the bus is none.
        assert_eq!(go(&[("png", 10), ("txt", 10), ("two", 17), ("py", 17)]), ("10 to org.png, 10 too many, 17 to org.two, 17 to org.py".into(), 12));
        assert_eq!(go(&[("png", 10), ("txt", 6), ("two", 1)]), ("10 to org.png, 6 to org.txt, 1 too many".into(), 16));
    }

    #[test]
    fn more_files_than_a_request_holds_open_nothing() {
        let w = World::new("too-many");
        by(&w, "org.bus", "", "image/png;");
        // The number that `@rouge-kit/apps` tells its callers.
        assert_eq!(MAX_FILES, 256);
        for (n, answer, sent_files) in [(MAX_FILES, "to org.bus", vec![MAX_FILES]), (MAX_FILES + 1, "too many", vec![])] {
            let sent = Sent::new(Reply::Taken);
            assert_eq!(w.open_all(&vec!["files/a.png"; n], None, &sent), vec![answer; n]);
            // Each launch, by how many files it carries.
            assert_eq!(sent.lines().iter().map(|line| line.matches("file://").count()).collect::<Vec<_>>(), sent_files);
        }
        let found = candidates(&vec![w.0.join("files/a.png"); MAX_FILES + 1], &w.places(), &Disks::default());
        assert!(found.len() == MAX_FILES + 1 && found.iter().all(|f| *f == Err(Outcome::Refused(RefusedBy::TooMany))));
    }

    #[test]
    fn an_answer_is_that_of_each_of_an_apps_files_and_of_no_other_apps() {
        /// Refuses what comes on the bus, and answers for the first start alone.
        struct Mixed(Mutex<usize>);
        impl Deliver for Mixed {
            fn on_bus(&self, _: &str, _: bool, _: &[String], handing: &Handing) -> Reply {
                assert!(handing.may_go());
                Reply::Refused(Refusal::OpensNothing.name().into())
            }
            fn start(&self, _: &str, _: &Command, handing: &Handing) -> Reply {
                assert!(handing.may_go());
                let mut starts = self.0.lock().unwrap();
                *starts += 1;
                if *starts == 1 { Reply::Taken } else { Reply::NoAnswer }
            }
        }
        let w = World::new("answers-each");
        by(&w, "org.bus", "", "image/png;text/x-python;");
        by(&w, "org.one", "view %f", "text/plain;");
        ["files/a.py", "files/1.txt", "files/2.txt", "files/3.txt", "files/4.txt"].iter().for_each(|f| drop(w.put(f, "")));
        let mixed = Mixed(Mutex::default());
        // The third and the fourth are not asked for: what did not answer for the second would not for them.
        assert_eq!(
            w.open_all(&["files/a.png", "files/1.txt", "files/a.py", "files/2.txt", "files/3.txt", "files/4.txt"], None, &mixed),
            ["org.bus no image/png", "to org.one", "org.bus no text/x-python", "org.one?", "failed org.one", "failed org.one"]
        );
        assert_eq!(*mixed.0.lock().unwrap(), 2);
        // Nor after one that could not be started: with no manager there, each would wait for it as long.
        let sent = Sent::new(Reply::NotStarted);
        assert_eq!(w.open_all(&["files/1.txt", "files/2.txt", "files/3.txt"], None, &sent), ["failed org.one"; 3]);
        assert_eq!(sent.lines().len(), 1);
    }

    #[test]
    fn a_request_given_up_between_two_starts_says_what_became_of_each_file() {
        /// Starts the first, and gives the request up before the second goes, or just after.
        struct Stops<'a> {
            request: &'a Request,
            is_before: bool,
            starts: Mutex<usize>,
            told: Mutex<Vec<String>>,
        }
        impl Deliver for Stops<'_> {
            fn on_bus(&self, _: &str, _: bool, _: &[String], _: &Handing) -> Reply {
                unreachable!()
            }
            fn start(&self, _: &str, _: &Command, handing: &Handing) -> Reply {
                let give_up = || *self.told.lock().unwrap() = self.request.give_up().iter().map(short).collect();
                let mut starts = self.starts.lock().unwrap();
                *starts += 1;
                if *starts == 2 && self.is_before {
                    give_up();
                }
                let may_go = handing.may_go();
                if *starts == 2 && !self.is_before {
                    give_up();
                }
                if may_go { Reply::Taken } else { Reply::NotHanded }
            }
        }
        let w = World::new("given-up-each");
        by(&w, "org.one", "view %f", "text/plain;");
        let paths: Vec<PathBuf> = ["1", "2", "3"].iter().map(|f| w.put(&format!("files/{f}.txt"), "")).collect();
        // What the caller is told as it gives up, and what became of each in the end.
        for (is_before, told, answers) in [(true, ["to org.one", "canceled", "canceled"], ["to org.one", "canceled", "canceled"]), (false, ["to org.one", "org.one?", "canceled"], ["to org.one", "to org.one", "canceled"])] {
            let request = Request::new(3);
            let stops = Stops { request: &request, is_before, starts: Mutex::default(), told: Mutex::default() };
            let got: Vec<_> = open(&paths, None, &w.places(), &Disks::default(), &stops, &request).iter().map(short).collect();
            assert_eq!((got, stops.told.into_inner().unwrap()), (answers.map(String::from).to_vec(), told.map(String::from).to_vec()));
        }
    }

    #[test]
    fn an_apps_answer_is_that_of_all_its_files_at_every_moment() {
        let w = World::new("one-answer");
        by(&w, "org.bus", "", "image/png;");
        let paths = vec![w.0.join("files/a.png"); MAX_FILES];
        for _ in 0..20 {
            let request = Request::new(MAX_FILES);
            std::thread::scope(|s| {
                let opening = s.spawn(|| open(&paths, None, &w.places(), &Disks::default(), &Sent::new(Reply::Taken), &request));
                while !opening.is_finished() {
                    // As one who gives up is told, without giving up.
                    let mut now: Vec<String> = request.state().outcomes().iter().map(short).collect();
                    now.dedup();
                    assert_eq!(now.len(), 1, "{now:?}");
                }
            });
        }
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn one_name_that_is_not_text_keeps_no_other_file_from_opening() {
        use std::os::unix::ffi::OsStrExt;
        /// Carries text alone, as the user manager's way does.
        struct Text(Sent);
        impl Deliver for Text {
            fn on_bus(&self, id: &str, is_image: bool, uris: &[String], handing: &Handing) -> Reply {
                self.0.on_bus(id, is_image, uris, handing)
            }
            fn start(&self, id: &str, command: &Command, handing: &Handing) -> Reply {
                if command.is_name_text { self.0.start(id, command, handing) } else { Reply::NotText }
            }
        }
        let w = World::new("several-not-text");
        let paths = [w.0.join("files/a.png"), w.0.join("files").join(OsStr::from_bytes(b"\xff.png")), w.put("files/b.png", "")];
        fs::write(&paths[1], "").unwrap();
        let places = Places { has_manager: true, ..w.places() };
        let (a, b) = (paths[0].display(), paths[2].display());
        let uri = |path: &Path| entries::file_uri(path.as_os_str().as_encoded_bytes());
        let all = paths.iter().map(|p| uri(p)).collect::<Vec<_>>().join(" ");
        for (exec, second, lines) in [
            ("", "to org.a", vec![format!("bus org.a false {all}")]),
            ("view %F", "name: org.a", vec![format!("start org.a {a} {b}")]),
            ("view %f", "name: org.a", vec![format!("start org.a {a}"), format!("start org.a {b}")]),
        ] {
            by(&w, "org.a", exec, "image/png;");
            let text = Text(Sent::new(Reply::Taken));
            let answers: Vec<_> = open(&paths, None, &places, &Disks::default(), &text, &Request::new(3)).iter().map(short).collect();
            assert_eq!((answers, text.0.lines()), (["to org.a", second, "to org.a"].map(String::from).to_vec(), lines), "{exec}");
        }
        // It would start nothing, so it takes no start from the files that can go.
        by(&w, "org.a", "view %f", "image/png;");
        let many: Vec<PathBuf> = [&paths[1]].into_iter().chain(std::iter::repeat_n(&paths[0], MAX_STARTS)).cloned().collect();
        let text = Text(Sent::new(Reply::Taken));
        let answers: Vec<_> = open(&many, None, &places, &Disks::default(), &text, &Request::new(many.len())).iter().map(short).collect();
        assert_eq!((answers[0].as_str(), answers.iter().filter(|a| *a == "to org.a").count()), ("name: org.a", MAX_STARTS));
    }

    /// A start of `id`, and what was sent for it.
    fn start_one(w: &World, id: &str, reply: Reply) -> (Outcome, Vec<String>) {
        let sent = Sent::new(reply);
        (start(id, &w.places(), &Disks::default(), &sent, &Request::new(1)), sent.lines())
    }

    #[test]
    fn an_app_is_started_by_its_id_or_comes_forward() {
        let w = World::new("start-by-id");
        w.entry("flatpak", "org.line", "Type=Application\nName=Line\nExec=view --new %U\n");
        w.entry("flatpak", "org.bus", "Type=Application\nName=Bus\nDBusActivatable=true\nExec=gone\n");
        w.entry("flatpak", "org.terminal", "Type=Application\nName=Terminal\nExec=view\nTerminal=true\n");
        w.entry("flatpak", "org.gone", "Type=Application\nName=Gone\nExec=gone\n");
        w.entry("flatpak", "org.removed", "Type=Application\nName=Removed\nExec=view\nHidden=true\n");
        // Not listed, and started all the same by whoever knows it. Its line could not be given a file.
        w.entry("flatpak", "org.unlisted", "Type=Application\nName=Unlisted\nExec=view '%f'\nNoDisplay=true\n");
        let named = |id: &str, name: &str| App { id: id.into(), name: name.into() };
        let line = named("org.line", "Line");
        assert_eq!(start_one(&w, "org.line", Reply::Taken), (Outcome::Started(line.clone()), vec!["start org.line --new".into()]));
        assert_eq!(start_one(&w, "org.line", Reply::NoAnswer).0, Outcome::NoAnswer(line.clone()));
        assert_eq!(start_one(&w, "org.line", Reply::NotStarted).0, Outcome::StartFailed(line));
        let bus = named("org.bus", "Bus");
        let sent = vec!["bus org.bus false ".to_string()];
        assert_eq!(start_one(&w, "org.bus", Reply::TakenByRunning), (Outcome::Activated(bus.clone()), sent.clone()));
        assert_eq!(start_one(&w, "org.bus", Reply::Taken), (Outcome::Started(bus.clone()), sent.clone()));
        let refusal = Reply::Refused("org.example.No".into());
        assert_eq!(start_one(&w, "org.bus", refusal), (Outcome::Refused(RefusedBy::App(bus)), sent));
        assert_eq!(start_one(&w, "org.unlisted", Reply::Taken), (Outcome::Started(named("org.unlisted", "Unlisted")), vec!["start org.unlisted ".into()]));
        assert_eq!(start_one(&w, "org.terminal", Reply::Taken), (Outcome::StartFailed(named("org.terminal", "Terminal")), vec![]));
        for id in ["org.gone", "org.removed", "org.nothing", REFUSING, "", "../org.line"] {
            assert_eq!(start_one(&w, id, Reply::Taken), (Outcome::AppMissing, vec![]), "{id}");
        }
        let inside = Places { is_sandboxed: true, ..w.places() };
        // Whoever gives it up once it is over is told the answer it had.
        for (id, places, outcome) in [("org.line", &inside, Outcome::Refused(RefusedBy::Sandbox)), ("org.nothing", &w.places(), Outcome::AppMissing)] {
            let request = Request::new(1);
            assert_eq!(start(id, places, &Disks::default(), &Sent::new(Reply::Taken), &request), outcome);
            assert_eq!(request.give_up(), [outcome]);
        }
    }

    #[test]
    fn an_app_that_runs_is_asked_on_the_bus_and_not_started_by_its_line() {
        let w = World::new("start-of-one-that-runs");
        w.entry("flatpak", "org.line", "Type=Application\nName=Line\nExec=view\n");
        w.entry("flatpak", "org.bus", "Type=Application\nName=Bus\nDBusActivatable=true\nExec=gone\n");
        let start_running = |id: &str| {
            let (sent, request) = (Sent::new(Reply::TakenByRunning), Request::new(1));
            request.runs_already();
            (start(id, &w.places(), &Disks::default(), &sent, &request), sent.lines())
        };
        let named = |id: &str, name: &str| App { id: id.into(), name: name.into() };
        assert_eq!(start_running("org.line"), (Outcome::Activated(named("org.line", "Line")), vec![]));
        assert_eq!(start_running("org.bus"), (Outcome::Activated(named("org.bus", "Bus")), vec!["bus org.bus false ".to_string()]));
        assert_eq!(start_running("org.nothing"), (Outcome::AppMissing, vec![]));
    }

    #[test]
    fn a_settings_link_goes_to_the_images_settings_and_to_no_other_app() {
        const LINK: &str = "rouge-settings:apps.defaults?kind=application/pdf";
        const TAKES: &str = "DBusActivatable=true\nMimeType=x-scheme-handler/rouge-settings;\n";
        let settings = App { id: SETTINGS.into(), name: "Settings".into() };
        let entry = |more: &str| format!("Type=Application\nName=Settings\nExec=view\n{more}");
        let ask = |w: &World, reply: Reply| {
            let sent = Sent::new(reply);
            (open_settings(LINK, &w.places(), &Disks::default(), &sent, &Request::new(1)), sent.lines())
        };
        // Other apps that say they take it, one under Settings' own id, and the person's choice of one.
        let w = World::new("settings-link");
        w.entry("home", "org.other", &format!("Type=Application\nName=Other\nExec=view %u\n{TAKES}"));
        w.entry("home", SETTINGS, &entry(TAKES));
        w.saved("x-scheme-handler/rouge-settings", "org.other");
        assert_eq!(ask(&w, Reply::Taken), (Outcome::AppMissing, vec![]));
        // The image's own, that does not say it takes them, or that no bus name reaches.
        for more in ["DBusActivatable=true\n", "MimeType=x-scheme-handler/rouge-settings;\n"] {
            w.entry("image", SETTINGS, &entry(more));
            assert_eq!(ask(&w, Reply::Taken), (Outcome::AppMissing, vec![]), "{more}");
        }
        w.entry("image", SETTINGS, &entry(TAKES));
        let sent = vec![format!("bus {SETTINGS} true {LINK}")];
        for reply in [Reply::Taken, Reply::TakenByRunning] {
            assert_eq!(ask(&w, reply), (Outcome::Delivered(settings.clone()), sent.clone()));
        }
        assert_eq!(ask(&w, Reply::NotStarted), (Outcome::StartFailed(settings.clone()), sent.clone()));
        assert_eq!(ask(&w, Reply::NoAnswer), (Outcome::NoAnswer(settings), sent));
        // One that was started for it and has not taken it: nothing is said to be delivered, and given up it is not sent.
        let (sent, request) = (Sent::new(Reply::Taken), Request::new(1));
        request.give_up();
        assert_eq!((open_settings(LINK, &w.places(), &Disks::default(), &sent, &request), sent.lines()), (Outcome::Canceled, vec![]));
        // Text that is no link to a page of Settings is sent to nobody.
        for other in ["file:///etc/passwd", "rouge-settings:accounts", "rouge-settings:apps.defaults?kind=a b"] {
            let sent = Sent::new(Reply::Taken);
            assert_eq!((open_settings(other, &w.places(), &Disks::default(), &sent, &Request::new(1)), sent.lines()), (Outcome::AppMissing, vec![]), "{other}");
        }
        let inside = Places { is_sandboxed: true, ..w.places() };
        let sent = Sent::new(Reply::Taken);
        assert_eq!(open_settings(LINK, &inside, &Disks::default(), &sent, &Request::new(1)), Outcome::Refused(RefusedBy::Sandbox));
        assert_eq!(sent.lines(), Vec::<String>::new());
    }

    #[test]
    fn a_settings_link_is_known_by_its_scheme_its_page_and_its_bounds() {
        for good in ["rouge-settings:apps.defaults", "rouge-settings:sound", "rouge-settings:battery", "ROUGE-SETTINGS:apps.defaults?kind=a/b", "rouge-settings:apps.defaults#x"] {
            assert!(is_settings_link(good), "{good}");
        }
        for bad in [
            "", "rouge-settings", "apps.defaults", "https:apps.defaults", "file:apps.defaults", "rouge-settings-x:apps.defaults", "rouge-settings:",
            "rouge-settings:accounts", "rouge-settings:apps.defaults/x", "rouge-settings:Apps.Defaults", "rouge-settings://apps.defaults",
            "rouge-settings:apps.defaults?a b", "rouge-settings:apps.defaults?\u{e9}",
        ] {
            assert!(!is_settings_link(bad), "{bad}");
        }
    }

    #[test]
    fn the_page_of_an_apps_own_settings_is_no_page_for_a_link_from_a_sandbox() {
        for link in ["rouge-settings:apps?app=org.a", "rouge-settings:apps", "ROUGE-SETTINGS:apps?app=org.a&row=b"] {
            assert!(is_settings_link(link) && !is_public_settings_link(link), "{link}");
        }
        assert!(is_public_settings_link("rouge-settings:sound"));
        // Not by another writing of the page either.
        for link in ["rouge-settings:%61pps?app=org.a", "rouge-settings:Apps?app=org.a", "rouge-settings:apps/?app=org.a", "rouge-settings:/apps?app=org.a"] {
            assert!(!is_public_settings_link(link), "{link}");
        }
    }

    #[test]
    fn an_apps_own_settings_are_asked_for_in_a_sandbox_too_and_take_the_token_outside_one_only() {
        type Said = (String, Option<String>, Option<String>);
        struct Desktop(Reply, Mutex<Vec<Said>>);
        impl Deliver for Desktop {
            fn on_bus(&self, _: &str, _: bool, _: &[String], _: &Handing) -> Reply {
                unreachable!()
            }
            fn start(&self, _: &str, _: &Command, _: &Handing) -> Reply {
                unreachable!()
            }
            fn own_settings(&self, row: &str, app: Option<&str>, token: Option<&str>, _: &Places) -> Reply {
                self.1.lock().unwrap().push((row.into(), app.map(String::from), token.map(String::from)));
                self.0.clone()
            }
        }
        let w = World::new("own-settings");
        let settings = App { id: SETTINGS.to_string(), name: entries::clean(SETTINGS) };
        let ask = |reply: Reply, is_sandboxed: bool| {
            let places = Places { is_sandboxed, ..w.places() };
            let (desktop, request, asked) = (Desktop(reply, Mutex::default()), Request::new(1), Arc::new(Mutex::new(false)));
            let was_asked = Arc::clone(&asked);
            request.for_press(Box::new(move |_| {
                *was_asked.lock().unwrap() = true;
                let (to, from) = std::sync::mpsc::channel();
                to.send(Some("press-one".to_string())).unwrap();
                from
            }));
            let outcome = open_own_settings("size", Some("org.a"), &places, &desktop, &request);
            let said = desktop.1.lock().unwrap().clone();
            let asked = *asked.lock().unwrap();
            (outcome, said, asked)
        };
        let said = |token: Option<&str>| vec![("size".to_string(), Some("org.a".to_string()), token.map(String::from))];
        assert_eq!(ask(Reply::Taken, true), (Outcome::Delivered(settings.clone()), said(None), false));
        assert_eq!(ask(Reply::Taken, false), (Outcome::Delivered(settings.clone()), said(Some("press-one")), true));
        assert_eq!(ask(Reply::NotStarted, true).0, Outcome::StartFailed(settings.clone()));
        assert_eq!(ask(Reply::NoAnswer, true).0, Outcome::NoAnswer(settings));
    }

    #[test]
    fn a_start_that_was_given_up_starts_nothing() {
        let w = World::new("start-given-up");
        w.app("flatpak", "org.a", "image/png;");
        let (sent, request) = (Sent::new(Reply::Taken), Request::new(1));
        assert_eq!(request.give_up(), [Outcome::Canceled]);
        assert_eq!((start("org.a", &w.places(), &Disks::default(), &sent, &request), sent.lines()), (Outcome::Canceled, vec![]));
    }

    #[test]
    fn a_start_given_up_as_the_app_is_starting_may_have_it_and_a_file_does_not() {
        /// Has the app started, and the request is given up before the app is there.
        struct Slow<'a>(&'a Request, Mutex<Vec<Outcome>>);
        impl Deliver for Slow<'_> {
            fn on_bus(&self, _: &str, _: bool, _: &[String], handing: &Handing) -> Reply {
                assert!(handing.may_start());
                // Asked, it did not take the call as it was ending: the start is not undone by that.
                handing.did_not_arrive();
                *self.1.lock().unwrap() = self.0.give_up();
                assert!(!handing.may_start() && !handing.may_go());
                Reply::NotHanded
            }
            fn start(&self, _: &str, _: &Command, _: &Handing) -> Reply {
                unreachable!()
            }
        }
        let w = World::new("start-as-it-starts");
        by(&w, "org.a", "", "image/png;");
        let request = Request::new(1);
        let slow = Slow(&request, Mutex::default());
        assert_eq!(start("org.a", &w.places(), &Disks::default(), &slow, &request), Outcome::NoAnswer(app("org.a")));
        assert_eq!(*slow.1.lock().unwrap(), [Outcome::NoAnswer(app("org.a"))]);
        let request = Request::new(1);
        let slow = Slow(&request, Mutex::default());
        assert_eq!(open_one(&w.0.join("files/a.png"), None, &w.places(), &slow, &request), Outcome::Canceled);
        assert_eq!(*slow.1.lock().unwrap(), [Outcome::Canceled]);
    }

    #[test]
    fn an_action_is_asked_of_the_images_app_alone_and_never_from_a_sandbox() {
        let w = World::new("action");
        let on_bus = "Type=Application\nName=Files\nDBusActivatable=true\n";
        w.entry("image", "org.ours", on_bus);
        w.entry("flatpak", "org.theirs", on_bus);
        w.entry("image", "org.line", "Type=Application\nName=Line\nExec=view\n");
        let ask = |id: &str, action: &str, places: &Places| {
            let sent = Sent::new(Reply::TakenByRunning);
            let outcome = ask_action(id, action, places, &Disks::default(), &sent, &Request::new(1));
            (outcome, sent.lines())
        };
        assert_eq!(ask("org.ours", "open-trash", &w.places()), (Outcome::Activated(App { id: "org.ours".into(), name: "Files".into() }), vec!["action org.ours open-trash".into()]));
        // Another's app, one with no name on the bus, none at all, and what is no action's name.
        for (id, action) in [("org.theirs", "open-trash"), ("org.line", "open-trash"), ("org.none", "open-trash"), ("org.ours", "empty trash"), ("org.ours", "")] {
            assert_eq!(ask(id, action, &w.places()), (Outcome::AppMissing, vec![]), "{id} {action}");
        }
        // A person's own entry of the same name does not stand in for the image's.
        w.entry("home", "org.ours", "Type=Application\nName=Mine\nExec=view\n");
        assert_eq!(ask("org.ours", "open-trash", &w.places()).1, ["action org.ours open-trash"]);
        let sandboxed = Places { is_sandboxed: true, ..w.places() };
        assert_eq!(ask("org.ours", "open-trash", &sandboxed), (Outcome::Refused(RefusedBy::Sandbox), vec![]));
    }

    #[test]
    fn a_request_serves_once_and_for_as_many_as_it_was_made_for() {
        let request = Request::new(2);
        assert_eq!([1, 3, 2, 2].map(|files| request.claim(files)), [false, false, true, false]);
        assert!(!request.clone().claim(2), "nor by another who has it");
    }

    #[test]
    fn a_dead_disk_holds_up_only_what_is_on_it() {
        let w = World::new("dead-disk");
        by(&w, "org.bus", "", "image/png;");
        by(&w, "org.line", "view %f", "text/plain;");
        w.put("files/a.txt", "");
        let paths = [w.0.join("files/a.png"), w.0.join("files/a.txt")];
        let hold = |stuck: &Stuck| {
            for _ in 0..MAX_STUCK {
                assert_eq!(stuck.run("t", Duration::from_millis(20), || std::thread::sleep(Duration::from_secs(3))), Err(Late::Past));
            }
        };
        let go = |disks: &Disks| {
            let sent = Sent::new(Reply::Taken);
            let answers: Vec<_> = open(&paths, None, &w.places(), disks, &sent, &Request::new(2)).iter().map(short).collect();
            let started = start("org.bus", &w.places(), disks, &sent, &Request::new(1));
            (answers, started == Outcome::Started(app("org.bus")))
        };
        // Files: no other is looked at, and an app starts.
        let disks = Disks::default();
        hold(&disks.files);
        assert_eq!(go(&disks), (vec!["FileUnreadable(TimedOut)".into(); 2], true));
        // Programs: an app that needs none is not concerned. One that is not found is not said to be gone.
        let disks = Disks::default();
        hold(&disks.programs);
        assert_eq!(go(&disks), (vec!["to org.bus".into(), "failed org.line".into()], true));
        assert_eq!(candidates(&paths[1..], &w.places(), &disks)[0].as_ref().unwrap().apps, [app("org.line")]);
    }

    #[test]
    fn no_file_is_looked_at_once_the_request_is_given_up() {
        let w = World::new("given-up-look");
        w.app("flatpak", "org.a", "image/png;");
        // Every place is taken, for a while: a file that is looked at waits for its turn.
        let disks = Disks::default();
        let held: Vec<_> = (0..MAX_STUCK).map(|_| disks.files.begin("t", || std::thread::sleep(Duration::from_secs(3)))).collect();
        assert!(held.iter().all(Result::is_ok));
        let (request, began) = (Request::new(1), Instant::now());
        request.give_up();
        assert_eq!(open_one_with(&w.0.join("files/a.png"), &w.places(), &disks, &request), Outcome::Canceled);
        assert!(began.elapsed() < Duration::from_secs(1), "{:?}", began.elapsed());
    }

    /// A delivery that notes which app was given the press's token, and with what files. It carries no name
    /// that is not text.
    struct Pressed(Mutex<Vec<String>>);

    impl Pressed {
        fn note(&self, id: &str, files: String, handing: &Handing) -> Reply {
            let token = handing.press_token().unwrap_or_default();
            assert_eq!(handing.press_token(), None, "it goes with one thing");
            self.0.lock().unwrap().push(format!("{id} [{files}] {token}"));
            Reply::Taken
        }
    }

    impl Deliver for Pressed {
        fn on_bus(&self, id: &str, _: bool, uris: &[String], handing: &Handing) -> Reply {
            self.note(id, uris.iter().map(|u| u.rsplit('/').next().unwrap()).collect::<Vec<_>>().join(" "), handing)
        }

        fn start(&self, id: &str, command: &Command, handing: &Handing) -> Reply {
            self.note(id, command.args[1..].iter().map(|a| String::from_utf8_lossy(a).rsplit('/').next().unwrap().to_string()).collect::<Vec<_>>().join(" "), handing)
        }
    }

    /// A request for a press, whose token has come.
    fn pressed(files: usize, token: Option<&str>) -> Request {
        let (request, (tx, rx)) = (Request::new(files), std::sync::mpsc::channel());
        tx.send(token.map(str::to_string)).unwrap();
        request.for_press(Box::new(move |_| rx));
        request
    }

    #[test]
    fn the_token_is_asked_for_the_app_that_comes_forward_and_only_once_one_is_found() {
        let w = World::new("press-named");
        w.app("flatpak", "org.a", "image/png;");
        w.app("flatpak", "org.b", "text/plain;");
        let asked = Arc::new(Mutex::new(Vec::new()));
        let pressed = |files| {
            let (request, asked) = (Request::new(files), asked.clone());
            request.for_press(Box::new(move |app| {
                asked.lock().unwrap().push(app.to_string());
                std::sync::mpsc::channel().1
            }));
            request
        };
        let noted = Pressed(Mutex::default());
        // No such app, and no such file.
        start("org.none", &w.places(), &Disks::default(), &noted, &pressed(1));
        open(&[w.0.join("files/none.png")], None, &w.places(), &Disks::default(), &noted, &pressed(1));
        assert_eq!(*asked.lock().unwrap(), Vec::<String>::new());
        let text = w.0.join("files/b.txt");
        fs::write(&text, "").unwrap();
        // Found, and not started: it needs a terminal.
        w.entry("flatpak", "org.term", "Type=Application\nName=org.term\nExec=view %f\nTerminal=true\nMimeType=text/plain;\n");
        start("org.term", &w.places(), &Disks::default(), &noted, &pressed(1));
        assert_eq!(*asked.lock().unwrap(), Vec::<String>::new(), "started");
        open(std::slice::from_ref(&text), Some("org.term"), &w.places(), &Disks::default(), &noted, &pressed(1));
        assert_eq!(*asked.lock().unwrap(), Vec::<String>::new(), "given a file");
        // The caller names no app: the one that the file's kind gives.
        open(&[text], None, &w.places(), &Disks::default(), &noted, &pressed(1));
        start("org.a", &w.places(), &Disks::default(), &noted, &pressed(1));
        assert_eq!(*asked.lock().unwrap(), ["org.b", "org.a"]);
    }

    #[test]
    fn a_press_brings_one_app_forward_that_of_the_first_file() {
        let w = World::new("press");
        // What was sent to each app, in its order, one app after the other.
        let given = |go: &dyn Fn(&Pressed)| {
            let noted = Pressed(Mutex::default());
            go(&noted);
            let mut lines = noted.0.into_inner().unwrap();
            lines.sort_by_key(|line| line.split(' ').next().map(str::to_string));
            lines
        };
        let start = |request: Request| given(&|to| _ = start("org.a", &w.places(), &Disks::default(), to, &request));
        w.app("flatpak", "org.a", "image/png;");
        w.app("flatpak", "org.b", "text/plain;");
        assert_eq!(start(pressed(1, Some("abc"))), ["org.a [] abc"]);
        // Nobody pressed; the compositor has none for it; what came is no token.
        for request in [Request::new(1), pressed(1, None), pressed(1, Some("a b"))] {
            assert_eq!(start(request), ["org.a [] "]);
        }
        let paths: Vec<PathBuf> = ["files/none.png", "files/b.txt", "files/a.png", "files/c.txt"].iter().map(|f| w.0.join(f)).collect();
        paths[1..].iter().for_each(|p| fs::write(p, "").unwrap());
        let lines = given(&|to| _ = open(&paths, None, &w.places(), &Disks::default(), to, &pressed(4, Some("abc"))));
        assert_eq!(lines, ["org.a [a.png] ", "org.b [b.txt] abc", "org.b [c.txt] "], "the first start of the app, and no other");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_file_that_goes_to_no_app_brings_none_forward() {
        use std::os::unix::ffi::OsStrExt;
        let w = World::new("press-not-text");
        // The user manager is given no name that is not text.
        by(&w, "org.first", "view %f", "image/png;");
        by(&w, "org.line", "view %f", "text/plain;");
        let paths = [w.0.join("files").join(OsStr::from_bytes(b"\xff.png")), w.0.join("files/b.txt"), w.0.join("files/a.png")];
        paths.iter().for_each(|p| fs::write(p, "").unwrap());
        let noted = Pressed(Mutex::default());
        open(&paths, None, &Places { has_manager: true, ..w.places() }, &Disks::default(), &noted, &pressed(3, Some("abc")));
        let mut lines = noted.0.into_inner().unwrap();
        lines.sort();
        assert_eq!(lines, ["org.first [a.png] ", "org.line [b.txt] abc"]);
    }

    #[test]
    fn a_token_that_did_not_arrive_goes_with_what_is_sent_next() {
        let (request, places) = (pressed(1, Some("abc")), World::new("token-again").places());
        request.ask_press("org.a");
        let handing = Handing { is_in_front: true, ..Handing::new(&request, &[0], app("org.a"), &places) };
        let token = Some("abc".to_string());
        assert_eq!((handing.press_token(), handing.press_token()), (token.clone(), None));
        handing.did_not_arrive();
        assert_eq!((handing.press_token(), handing.press_token()), (token, None));
        // Another app's news says nothing of it.
        Handing::new(&request, &[0], app("org.b"), &places).did_not_arrive();
        assert_eq!(handing.press_token(), None);
    }

    /// A delivery with a document portal of its own: its answer for each file given, in the order it is
    /// asked, is `given`'s by the file's name (None: refused). It notes what it was given and what it
    /// started.
    #[cfg(target_os = "linux")]
    struct Lent {
        given: fn(&str) -> Option<&'static str>,
        first: Mutex<Option<Box<dyn FnOnce() + Send>>>,
        log: Mutex<Vec<String>>,
    }

    #[cfg(target_os = "linux")]
    impl Lent {
        fn new(given: fn(&str) -> Option<&'static str>) -> Lent {
            Lent { given, first: Mutex::default(), log: Mutex::default() }
        }

        /// What the files' folders are, by their name alone.
        fn all(name: &str) -> Option<&'static str> {
            Some(Box::leak(format!("/doc/{name}").into_boxed_str()))
        }

        fn log(&self) -> Vec<String> {
            self.log.lock().unwrap().clone()
        }
    }

    #[cfg(target_os = "linux")]
    impl Deliver for Lent {
        fn on_bus(&self, id: &str, _: bool, uris: &[String], handing: &Handing) -> Reply {
            assert!(handing.may_go());
            self.log.lock().unwrap().push(format!("bus {id} {}", uris.len()));
            Reply::Taken
        }

        fn give_to_read(&self, app: &str, files: Vec<(File, bool)>, _: &Handing) -> Vec<Option<PathBuf>> {
            if let Some(first) = self.first.lock().unwrap().take() {
                first();
            }
            let one = |(file, is_folder): (File, bool)| {
                let link = format!("/proc/self/fd/{}", std::os::fd::AsRawFd::as_raw_fd(&file));
                let name = fs::read_link(link).unwrap().file_name().unwrap().to_string_lossy().into_owned();
                // By name alone: nothing can be read through it.
                assert!(std::io::Read::read(&mut &file, &mut [0]).is_err(), "{name}");
                self.log.lock().unwrap().push(format!("give {app} {name}{}", if is_folder { "/" } else { "" }));
                (self.given)(&name).map(PathBuf::from)
            };
            files.into_iter().map(one).collect()
        }

        fn start(&self, id: &str, command: &Command, handing: &Handing) -> Reply {
            if !handing.may_go() {
                return Reply::NotHanded;
            }
            let args: Vec<_> = command.args[1..].iter().map(|a| String::from_utf8_lossy(a).into_owned()).collect();
            self.log.lock().unwrap().push(format!("start {id} {}", args.join(" ")));
            Reply::Taken
        }
    }

    /// A Flatpak's entry as Flatpak writes it, for the files' code `code`.
    #[cfg(target_os = "linux")]
    fn flatpak(w: &World, id: &str, code: &str, is_read_only: bool) {
        let mark = if code.contains(['u', 'U']) { "@@u" } else { "@@" };
        let word = if is_read_only { "X-Rouge-OpensReadOnly=true\n" } else { "" };
        w.entry("flatpak", id, &format!("Type=Application\nName={id}\nDBusActivatable=true\nX-Flatpak={id}\n{word}Exec=view run --file-forwarding {id} {mark} {code} @@\nMimeType=image/png;inode/directory;\n"));
    }

    #[cfg(target_os = "linux")]
    fn open_with_lent(w: &World, files: &[&str], with: &str, deliver: &Lent, places: &Places) -> Vec<String> {
        let paths: Vec<PathBuf> = files.iter().map(|f| w.0.join(f)).collect();
        open(&paths, Some(with), places, &Disks::default(), deliver, &Request::new(paths.len())).iter().map(short).collect()
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_flatpak_that_only_shows_files_is_given_them_to_read_and_started_with_those_paths() {
        let w = World::new("read-only");
        flatpak(&w, "org.a", "%U", true);
        flatpak(&w, "org.b", "%f", true);
        flatpak(&w, "org.c", "%F", false);
        w.put("files/b b.png", "");
        fs::create_dir_all(w.0.join("files/dir")).unwrap();
        std::os::unix::fs::symlink(w.put("files/held/real.png", ""), w.0.join("files/link.png")).unwrap();
        let at = |name: &str| w.0.join("files").join(name).to_string_lossy().into_owned();
        // Several in one start, as addresses; a link is given as what it leads to, a folder as one.
        let lent = Lent::new(Lent::all);
        assert_eq!(open_with_lent(&w, &["files/a.png", "files/b b.png", "files/link.png", "files/dir"], "org.a", &lent, &w.places()), ["to org.a"; 4]);
        assert_eq!(lent.log(), [
            "give org.a a.png", "give org.a b b.png", "give org.a real.png", "give org.a dir/",
            "start org.a run --file-forwarding org.a file:///doc/a.png/a.png file:///doc/b%20b.png/b%20b.png file:///doc/real.png/real.png file:///doc/dir/dir",
        ]);
        // One start a file, as paths.
        let lent = Lent::new(Lent::all);
        assert_eq!(open_with_lent(&w, &["files/a.png", "files/b b.png"], "org.b", &lent, &w.places()), ["to org.b"; 2]);
        assert_eq!(lent.log(), ["give org.b a.png", "give org.b b b.png", "start org.b run --file-forwarding org.b /doc/a.png/a.png", "start org.b run --file-forwarding org.b /doc/b b.png/b b.png"]);
        // Without the word, as the entry is: nothing is given, and Flatpak's marks stay.
        let lent = Lent::new(Lent::all);
        assert_eq!(open_with_lent(&w, &["files/a.png"], "org.c", &lent, &w.places()), ["to org.c"]);
        assert_eq!(lent.log(), [format!("start org.c run --file-forwarding org.c @@ {} @@", at("a.png"))]);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_file_that_cannot_be_given_to_read_alone_is_not_opened() {
        let w = World::new("read-refused");
        flatpak(&w, "org.a", "%U", true);
        flatpak(&w, "org.b", "%f", true);
        w.put("files/b.png", "");
        let files = ["files/a.png", "files/b.png"];
        for app in ["org.a", "org.b"] {
            let lent = Lent::new(|_| None);
            assert_eq!(open_with_lent(&w, &files, app, &lent, &w.places()), [format!("failed {app}"), format!("failed {app}")]);
            assert_eq!(lent.log(), [format!("give {app} a.png"), format!("give {app} b.png")]);
            // One good and one bad: the good one goes alone.
            let lent = Lent::new(|name| (name == "b.png").then_some("/doc/x"));
            assert_eq!(open_with_lent(&w, &files, app, &lent, &w.places()), [format!("failed {app}"), format!("to {app}")]);
            assert_eq!(lent.log().len(), 3, "{:?}", lent.log());
            assert!(lent.log()[2].ends_with("/doc/x/b.png"), "{:?}", lent.log());
        }
        // A backend with no portal to ask starts nothing.
        let (outcome, sent) = w.open("files/a.png", Some("org.a"));
        assert!(matches!(outcome, Outcome::StartFailed(_)), "{outcome:?}");
        assert_eq!(sent, Vec::<String>::new());
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_name_that_is_not_text_is_not_given_where_it_could_not_be_said() {
        use std::os::unix::ffi::OsStrExt;
        let w = World::new("read-not-text");
        flatpak(&w, "org.a", "%U", true);
        let real = w.0.join("files").join(OsStr::from_bytes(b"\xff.png"));
        fs::write(&real, "").unwrap();
        std::os::unix::fs::symlink(&real, w.0.join("files/link.png")).unwrap();
        let lent = Lent::new(Lent::all);
        assert_eq!(open_with_lent(&w, &["files/link.png"], "org.a", &lent, &Places { has_manager: true, ..w.places() }), ["name: org.a"]);
        assert_eq!(lent.log(), Vec::<String>::new());
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn the_file_that_is_given_is_the_one_that_was_looked_at() {
        let w = World::new("read-exchanged");
        let file = w.put("files/x.png", "one");
        let id = file_id(&fs::metadata(&file).unwrap());
        assert_eq!(hold_open(&file, id).unwrap().map(|h| h.name), Some("x.png".into()));
        // Another file under the same name, and a link to another. The first stays, so that no new file
        // gets its number.
        fs::rename(&file, w.0.join("files/x.old")).unwrap();
        fs::rename(w.put("files/other.png", "two"), &file).unwrap();
        assert!(hold_open(&file, id).unwrap().is_none());
        fs::remove_file(&file).unwrap();
        std::os::unix::fs::symlink(w.put("files/secret", "x"), &file).unwrap();
        assert!(hold_open(&file, id).unwrap().is_none());
        fs::remove_file(&file).unwrap();
        assert!(hold_open(&file, id).is_err());
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_request_given_up_while_its_files_are_given_starts_nothing() {
        let w = World::new("read-given-up");
        flatpak(&w, "org.a", "%U", true);
        let request = Request::new(1);
        let lent = Lent::new(Lent::all);
        let given_up = request.clone();
        *lent.first.lock().unwrap() = Some(Box::new(move || _ = given_up.give_up()));
        assert_eq!(open(&[w.0.join("files/a.png")], Some("org.a"), &w.places(), &Disks::default(), &lent, &request), [Outcome::Canceled]);
        assert_eq!(lent.log(), ["give org.a a.png"]);
    }
}
