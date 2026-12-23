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
//! - **Several files:** each is judged by itself, and those that go to the same app go together, in
//!   their order: in one launch, or in one start of a program that takes several. The apps are asked at
//!   the same time. One that takes a file at a time is started once for each, and no more than
//!   [`MAX_STARTS`] programs are started by one request.
//! - **What can wait for ever is bounded:** each file, and the folders with the apps' programs, are
//!   looked at on threads of their own, left behind past [`LOOK_WITHIN`].

use std::collections::HashSet;
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};
use std::time::{Duration, Instant};

use crate::entries::{self, Defaults, Entry, Folder, Locale};
use crate::launch::{self, Refusal};
use crate::opens::{self, MimeDb, PathKind};
use crate::stuck::{Late, MAX_STUCK, Stuck};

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
/// How long reading the files' kinds, the entries and the lists may take: a disk that has to wake
/// answers in it, one that never answers is given up.
pub const LOOK_WITHIN: Duration = opens::JUDGE_WITHIN;
/// What the entries and the lists still have of it, at the least, when a file has used it up: its disk
/// may be dead, and the other files' is not.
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
    /// The app opens only what is in Home, and the file is not.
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
    /// The image's own folders, and the person's and the installed apps' as the session's
    /// variables have them (the XDG Base Directory Specification: a path that is not absolute is
    /// ignored). The behaviour checks' build moves the image's with `KIT_TEST_IMAGE_SHARE` and the
    /// temporary ones with `KIT_TEST_OWN_FOLDER`, and says with `KIT_TEST_USER_MANAGER` (1 or 0)
    /// whether the system has user managers.
    pub fn from_env() -> Places {
        let env = session_env(std::env::vars_os());
        let absolute = |k: &str| env.iter().find(|(name, _)| name == k).map(|(_, v)| PathBuf::from(v)).filter(|p| p.is_absolute());
        let home = absolute("HOME").unwrap_or_else(|| "/".into());
        let data = absolute("XDG_DATA_HOME").unwrap_or_else(|| home.join(".local/share"));
        let config = absolute("XDG_CONFIG_HOME").unwrap_or_else(|| home.join(".config"));
        let list = |k: &str, otherwise: &str| -> Vec<PathBuf> {
            let set = std::env::var_os(k).filter(|v| !v.is_empty()).unwrap_or_else(|| otherwise.into());
            std::env::split_paths(&set).filter(|p| p.is_absolute()).collect()
        };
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
        let mut folders = vec![Folder { path: image.clone(), is_image: true }];
        for share in [data].into_iter().chain(list("XDG_DATA_DIRS", "/usr/local/share:/usr/share")) {
            let path = share.join("applications");
            if folders.iter().all(|f| f.path != path) {
                folders.push(Folder { path, is_image: false });
            }
        }
        Places {
            folders,
            saved: config.join("mimeapps.list"),
            image: image.join("mimeapps.list"),
            mime: share.join("mime"),
            text_kinds: share.join(TEXT_KINDS),
            own_folders,
            has_manager,
            is_sandboxed: Path::new("/.flatpak-info").exists(),
            programs: list("PATH", "/usr/bin"),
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
/// `handing.may_go()` just before the files go, and sends nothing if it says no. It also asks
/// `handing.is_given_up()` before it starts an app; one that is being started as the request is given
/// up may still open, without the files. Several apps are reached at the same time.
pub trait Deliver: Sync {
    /// `Open` with `uris` on the app's name, or `Activate` with none, the app started if it does not
    /// run. `is_image`: the image's entry names it. The files' names are text.
    fn on_bus(&self, id: &str, is_image: bool, uris: &[String], handing: &Handing) -> Reply;
    /// The program started, as no part of this process.
    fn start(&self, id: &str, command: &Command, handing: &Handing) -> Reply;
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
    const ONCE: [&str; 26] = [
        "WAYLAND_SOCKET",
        "XDG_ACTIVATION_TOKEN",
        "DESKTOP_STARTUP_ID",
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
        // On the image, a folder of this app's own, removed when it stops.
        "TMPDIR",
        "MEMORY_PRESSURE_WATCH",
        "MEMORY_PRESSURE_WRITE",
        "NODE_CHANNEL_FD",
        "NODE_CHANNEL_SERIALIZATION_MODE",
        "NODE_UNIQUE_ID",
        // The folders of the shell a development start was typed in.
        "PWD",
        "OLDPWD",
    ];
    !OURS.iter().chain(&UNITS).any(|p| variable.starts_with(p)) && !ONCE.contains(&variable)
}

/// A request's state, file by file, shared with the caller that may give it up: for each file,
/// whichever comes first, the handing over or the giving up, decides, once.
#[derive(Clone)]
pub struct Request {
    state: Arc<Mutex<State>>,
    /// Where the token of the press comes, until an app has it.
    press: Arc<Mutex<Option<Receiver<Option<String>>>>>,
}

struct State {
    is_given_up: bool,
    files: Vec<Stage>,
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
        Request { state: Arc::new(Mutex::new(State { is_given_up: false, files: vec![Stage::Here; files] })), press: Arc::default() }
    }

    /// The request is for a press of the person's, whose token comes through `token`: it lets one app's
    /// window come forward with the keyboard, once (desktop/compositor/docs/activation.md).
    pub fn for_press(&self, token: Receiver<Option<String>>) {
        *self.press.lock().unwrap_or_else(|e| e.into_inner()) = Some(token);
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// How many files it is for.
    pub fn count(&self) -> usize {
        self.state().files.len()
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
}

/// A request's files that go to one app: what a delivery asks before it sends.
pub struct Handing<'a> {
    request: &'a Request,
    /// Which of the request's.
    files: &'a [usize],
    app: App,
    /// It is the request's one app that comes forward.
    is_in_front: bool,
    places: &'a Places,
}

impl Handing<'_> {
    /// The token of the person's press, for this app to come forward with: given once, and waited for
    /// [`PRESS_WITHIN`]. None when nobody pressed, or the token is another app's.
    pub fn press_token(&self) -> Option<String> {
        if !self.is_in_front {
            return None;
        }
        let coming = self.request.press.lock().unwrap_or_else(|e| e.into_inner()).take()?;
        coming.recv_timeout(PRESS_WITHIN).ok()?.filter(|t| launch::token(t).is_some())
    }

    /// Whether the request was given up: asked before an app is started for it.
    pub fn is_given_up(&self) -> bool {
        self.request.state().is_given_up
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

    /// The files are known not to have reached the app after all. They can be given up in time again;
    /// if the request was given up meanwhile, nothing more is started or sent for it.
    pub fn did_not_arrive(&self) {
        self.request.set(self.files, Stage::Here);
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
    /// None for an app reached on the bus, and for one whose line cannot be read.
    program: Option<PathBuf>,
}

impl Installed {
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
        let args = self.entry.command(&bytes).ok()?;
        let dir = self.entry.dir.as_ref().map(PathBuf::from).filter(|d| d.is_absolute()).unwrap_or_else(|| places.home.clone());
        Some(Command { program: self.program.clone()?, args, is_name_text: paths.iter().all(|p| p.to_str().is_some()), dir, env: places.env.clone() })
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
}

impl Kinds {
    /// What the file at `path` is: more than one kind when its name matches two equally. None for a file
    /// that is given to no app ([`Places::own_folders`]). `kinds`: read once for a request, when its
    /// first file is there.
    fn of(path: &Path, places: &Places, kinds: &OnceLock<Kinds>) -> std::io::Result<Option<Vec<Kind>>> {
        #[cfg(feature = "test-hooks")]
        opens::wait_as_a_slow_disk(path);
        let what = opens::kind_at(path)?;
        let kinds = kinds.get_or_init(|| Kinds { mime: MimeDb::read(&places.mime).unwrap_or_default(), text: entries::read_kinds(&places.text_kinds) });
        let names = match what {
            PathKind::Folder => vec![opens::FOLDER.to_string()],
            PathKind::Other(kind) => vec![kind.to_string()],
            // Only the matching of globs reads the name as text.
            PathKind::File => kinds.mime.file_kinds(&path.file_name().unwrap_or_default().to_string_lossy()),
        };
        if goes_through(path, &places.own_folders) {
            return Ok(None);
        }
        // Whether the person may read it, found out by opening it: before any app starts. A pipe
        // or a device is not opened, which could do something, and no app is used for one.
        if !names[0].starts_with("inode/") || names[0] == opens::FOLDER {
            entries::open_now(path)?;
        }
        Ok(Some(names.into_iter().map(|name| Kind { is_text: kinds.text.contains(&name), name }).collect()))
    }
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
    fn read(kinds: &[Kind], with: Option<&str>, places: &Places) -> Apps {
        let is_wanted = |e: &Entry| e.id != REFUSING && with.map_or_else(|| declares(e, kinds), |id| e.id == id);
        let installed = entries::read_installed(&places.folders, &places.locale).into_iter().filter(is_wanted).filter_map(|e| Installed::find(e, places)).collect();
        Apps { installed, saved: Defaults::read(&places.saved), image: Defaults::read(&places.image) }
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

/// What was read for a request: each file's kinds, or its answer, and the apps.
struct Look {
    files: Vec<Result<Vec<Kind>, Outcome>>,
    apps: Apps,
}

impl Look {
    /// Everything of a request that waits for a disk but the delivery's own, within [`LOOK_WITHIN`]. The
    /// files are looked at a few at a time, so that one on a dead disk does not keep the others from it.
    fn at(paths: &[PathBuf], with: Option<&str>, places: &Places, stuck: &Stuck) -> Look {
        let none = |why: RefusedBy| Look { files: vec![Err(Outcome::Refused(why)); paths.len()], apps: Apps::default() };
        if places.is_sandboxed {
            return none(RefusedBy::Sandbox);
        }
        if paths.len() > MAX_FILES {
            return none(RefusedBy::TooMany);
        }
        let deadline = Instant::now() + LOOK_WITHIN;
        let left = || deadline.saturating_duration_since(Instant::now());
        let (kinds, places) = (Arc::new(OnceLock::<Kinds>::new()), Arc::new(places.clone()));
        let file = |path: &PathBuf| {
            let (path, kinds, places) = (path.clone(), Arc::clone(&kinds), Arc::clone(&places));
            match stuck.run("kit-open-look", left(), move || Kinds::of(&path, &places, &kinds)) {
                Ok(Ok(Some(kinds))) => Ok(kinds),
                Ok(Ok(None)) => Err(Outcome::Refused(RefusedBy::TemporaryFolder)),
                Ok(Err(e)) if matches!(e.kind(), std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory) => Err(Outcome::FileMissing),
                Ok(Err(e)) => Err(Outcome::FileUnreadable(e.raw_os_error().map_or(Unreadable::ByApp, Unreadable::Error))),
                Err(late) => Err(unread(late)),
            }
        };
        let next = AtomicUsize::new(0);
        let one_by_one = || {
            let mut out = Vec::new();
            loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                let Some(path) = paths.get(i) else { return out };
                out.push((i, file(path)));
            }
        };
        let mut looked = std::thread::scope(|s| {
            // One that cannot be started leaves its files to the others.
            let start = |_| std::thread::Builder::new().name("kit-open-files".into()).spawn_scoped(s, &one_by_one).ok();
            let others: Vec<_> = (1..paths.len().min(MAX_STUCK)).filter_map(start).collect();
            let mut out = one_by_one();
            out.extend(others.into_iter().flat_map(|o| o.join().unwrap_or_else(|fault| std::panic::resume_unwind(fault))));
            out
        });
        looked.sort_by_key(|(i, _)| *i);
        let mut files: Vec<_> = looked.into_iter().map(|(_, file)| file).collect();

        let mut all: Vec<Kind> = Vec::new();
        for kind in files.iter().flatten().flatten() {
            if !all.contains(kind) {
                all.push(kind.clone());
            }
        }
        if all.is_empty() {
            return Look { files, apps: Apps::default() };
        }
        let with = with.map(str::to_string);
        match stuck.run("kit-open-look", left().max(APPS_WITHIN), move || Apps::read(&all, with.as_deref(), &places)) {
            Ok(apps) => Look { files, apps },
            Err(late) => {
                files.iter_mut().filter(|f| f.is_ok()).for_each(|f| *f = Err(unread(late)));
                Look { files, apps: Apps::default() }
            }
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
pub fn candidates(paths: &[PathBuf], places: &Places, stuck: &Stuck) -> Vec<Result<Candidates, Outcome>> {
    let Look { files, apps } = Look::at(paths, None, places, stuck);
    let of = |kinds: Vec<Kind>| {
        let found = apps.candidates(&kinds);
        Candidates {
            kind: kinds[0].name.clone(),
            default: apps.default_for(&kinds, &found).map(|(a, from)| (a.entry.id.clone(), from)),
            apps: found.into_iter().map(|a| App::from(&a.entry)).collect(),
        }
    };
    files.into_iter().map(|file| file.map(of)).collect()
}

/// Opens the files at `paths` (absolute), each in the app `with` or in the default for its kind: one
/// answer for each, in their order. `request` is for as many.
pub fn open(paths: &[PathBuf], with: Option<&str>, places: &Places, stuck: &Stuck, deliver: &dyn Deliver, request: &Request) -> Vec<Outcome> {
    let Look { files, apps } = Look::at(paths, with, places, stuck);
    // Each app with its files, in the order of its first.
    let mut parcels: Vec<Parcel> = Vec::new();
    for (i, file) in files.iter().enumerate() {
        match file.as_ref().map_err(Outcome::clone).and_then(|kinds| apps.app_for(kinds, with)) {
            Err(outcome) => request.set(&[i], Stage::Answered(outcome)),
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
    let handover = &Handover { paths, files: &files, front, places, deliver, request };
    // At the same time, so that an app that hangs holds up no other. With no thread to be had, on this one.
    std::thread::scope(|s| {
        let Some((last, others)) = parcels.split_last() else { return };
        for parcel in others {
            if std::thread::Builder::new().name("kit-open-app".into()).spawn_scoped(s, move || handover.hand(parcel)).is_err() {
                handover.hand(parcel);
            }
        }
        handover.hand(last);
    });
    request.state().outcomes()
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

/// A request whose files have each their app.
struct Handover<'a> {
    paths: &'a [PathBuf],
    files: &'a [Result<Vec<Kind>, Outcome>],
    /// The app that comes forward, by its id: that of the first file that goes to one.
    front: &'a str,
    places: &'a Places,
    deliver: &'a dyn Deliver,
    request: &'a Request,
}

impl Handover<'_> {
    /// Hands `parcel` over, and notes the answer of each of its files.
    fn hand(&self, parcel: &Parcel) {
        let entry = &parcel.app.entry;
        let (text, other): (Vec<usize>, Vec<usize>) = parcel.files.iter().partition(|&&i| self.paths[i].to_str().is_some());
        if entry.is_reached_on_bus() {
            // Asked of the name itself: made into an address, it would look like text.
            self.settle(entry, &other, Reply::NotText);
            if !text.is_empty() {
                let uris: Vec<String> = text.iter().map(|&i| entries::file_uri(self.paths[i].as_os_str().as_encoded_bytes())).collect();
                let reply = self.deliver.on_bus(&entry.id, entry.is_image, &uris, &self.handing(entry, &text));
                self.settle(entry, &text, reply);
            }
        } else if entry.takes_several() {
            let reply = self.start(parcel.app, &parcel.files);
            if reply == Reply::NotText && !text.is_empty() {
                // Nothing was sent: the files whose names can go there do.
                self.settle(entry, &other, reply);
                let reply = self.start(parcel.app, &text);
                self.settle(entry, &text, reply);
            } else {
                self.settle(entry, &parcel.files, reply);
            }
        } else {
            let mut is_unanswered = false;
            for file in &parcel.files {
                let file = std::slice::from_ref(file);
                // What did not answer for one is not asked for the next, each for as long again.
                let reply = if is_unanswered { Reply::NotStarted } else { self.start(parcel.app, file) };
                is_unanswered |= reply == Reply::NoAnswer;
                self.settle(entry, file, reply);
            }
        }
    }

    fn handing<'b>(&'b self, entry: &Entry, files: &'b [usize]) -> Handing<'b> {
        Handing { request: self.request, files, app: App::from(entry), is_in_front: entry.id == self.front, places: self.places }
    }

    /// One start of the app's program with `files`.
    fn start(&self, app: &Installed, files: &[usize]) -> Reply {
        let paths: Vec<&Path> = files.iter().map(|&i| self.paths[i].as_path()).collect();
        match app.command(&paths, self.places) {
            Some(command) => self.deliver.start(&app.entry.id, &command, &self.handing(&app.entry, files)),
            None => Reply::NotStarted,
        }
    }

    /// Notes what `reply`, the app's to all of `files`, says of each.
    fn settle(&self, entry: &Entry, files: &[usize], reply: Reply) {
        for &i in files {
            let app = App::from(entry);
            let outcome = match &reply {
                Reply::Taken | Reply::TakenByRunning => Outcome::Delivered(app),
                Reply::NotHanded => Outcome::Canceled,
                Reply::NoAnswer => Outcome::NoAnswer(app),
                Reply::NotStarted => Outcome::StartFailed(app),
                Reply::Refused(name) => refused(name, app, self.files[i].as_ref().map(|kinds| kinds[0].name.clone()).unwrap_or_default()),
                Reply::NotText => Outcome::NameNotCarried(app),
            };
            self.request.set(&[i], Stage::Answered(outcome));
        }
    }
}

/// Starts the app `id`, or has the one that runs come forward. `request` is for one. The answer is one of
/// `Activated`, `Started`, `Canceled`, `AppMissing`, `Refused` (by the app, or in a sandbox), `NoAnswer`
/// and `StartFailed`.
///
/// Whether it ran is known of an app reached on the bus, which has one process. One with a command line
/// only is started each time, and may itself hand over to a copy that runs.
pub fn start(id: &str, places: &Places, stuck: &Stuck, deliver: &dyn Deliver, request: &Request) -> Outcome {
    if places.is_sandboxed {
        return Outcome::Refused(RefusedBy::Sandbox);
    }
    let look = {
        let (id, places) = (id.to_string(), places.clone());
        move || Apps::read(&[], Some(&id), &places).installed.into_iter().next()
    };
    let app = match stuck.run("kit-open-look", LOOK_WITHIN, look) {
        Ok(Some(app)) => app,
        Ok(None) => return Outcome::AppMissing,
        // Its name is not known, nor whether it is there.
        Err(_) => return Outcome::StartFailed(App { id: id.to_string(), name: entries::clean(id) }),
    };
    let entry = &app.entry;
    let handing = Handing { request, files: &[0], app: App::from(entry), is_in_front: true, places };
    let reply = if entry.needs_terminal {
        Reply::NotStarted
    } else if entry.is_reached_on_bus() {
        deliver.on_bus(&entry.id, entry.is_image, &[], &handing)
    } else {
        app.command(&[], places).map_or(Reply::NotStarted, |command| deliver.start(&entry.id, &command, &handing))
    };
    let app = App::from(entry);
    let outcome = match reply {
        Reply::TakenByRunning => Outcome::Activated(app),
        Reply::Taken => Outcome::Started(app),
        Reply::NotHanded => Outcome::Canceled,
        Reply::Refused(_) => Outcome::Refused(RefusedBy::App(app)),
        Reply::NoAnswer => Outcome::NoAnswer(app),
        Reply::NotStarted | Reply::NotText => Outcome::StartFailed(app),
    };
    request.set(&[0], Stage::Answered(outcome.clone()));
    outcome
}

/// What an app's refusal says to the caller, by its error's name (crate::launch's, for an app of
/// ours; any other is a refusal and no more).
fn refused(name: &str, app: App, kind: String) -> Outcome {
    let is = |r: Refusal| r.name() == name;
    if is(Refusal::OpensNothing) || is(Refusal::KindNotOpened { path: String::new(), kind: None, opens: Vec::new() }) {
        Outcome::KindNotOpened { app, kind }
    } else if is(Refusal::NotText) || is(Refusal::TooLong) || is(Refusal::BadPath) {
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
    struct World(PathBuf);

    impl Drop for World {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    const GLOBS: &str = "50:image/png:*.png\n50:text/x-python:*.py\n50:text/plain:*.txt\n50:application/x-desktop:*.desktop\n50:a/one:*.two\n50:a/two:*.two\n";

    impl World {
        fn new(name: &str) -> World {
            let w = World(std::env::temp_dir().join(format!("kit-apps-{}-{name}", std::process::id())));
            let _ = fs::remove_dir_all(&w.0);
            w.put("image/mime/globs2", GLOBS);
            w.put("image/mime/subclasses", "text/x-python application/x-executable\ntext/x-python text/plain\n");
            w.put("image/mime/aliases", "image/x-png image/png\n");
            w.put("files/a.png", "");
            w.program("view");
            w
        }

        fn put(&self, file: &str, text: &str) -> PathBuf {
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
        fn app(&self, folder: &str, id: &str, kinds: &str) {
            self.entry(folder, id, &format!("Type=Application\nName={id}\nExec=view %f\nMimeType={kinds}\n"));
        }

        fn entry(&self, folder: &str, id: &str, lines: &str) {
            self.put(&format!("{folder}/applications/{id}.desktop"), &format!("[Desktop Entry]\n{lines}"));
        }

        fn remove(&self, file: &str) {
            fs::remove_file(self.0.join(file)).unwrap();
        }

        fn saved(&self, kind: &str, id: &str) {
            self.put("config/mimeapps.list", &format!("[Default Applications]\n{kind}={id}.desktop\n\n[Added Associations]\n{kind}={id}.desktop;\n"));
        }

        fn image(&self, kind: &str, id: &str) {
            self.put("image/applications/mimeapps.list", &format!("[Default Applications]\n{kind}={id}.desktop\n"));
        }

        fn places(&self) -> Places {
            let folder = |f: &str, is_image| Folder { path: self.0.join(f).join("applications"), is_image };
            Places {
                folders: vec![folder("image", true), folder("home", false), folder("flatpak", false)],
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
            open(&paths, with, &self.places(), &Stuck::in_turn(), sent, &Request::new(paths.len())).iter().map(short).collect()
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
        let [outcome]: [Outcome; 1] = open(&[path.to_path_buf()], with, places, &Stuck::default(), deliver, request).try_into().unwrap();
        outcome
    }

    fn candidates_one(path: &Path, places: &Places) -> Result<Candidates, Outcome> {
        let [found]: [Result<Candidates, Outcome>; 1] = candidates(&[path.to_path_buf()], places, &Stuck::default()).try_into().unwrap();
        found
    }

    /// An answer's name and its app.
    fn short(outcome: &Outcome) -> String {
        match outcome {
            Outcome::Delivered(a) => format!("to {}", a.id),
            Outcome::Canceled => "canceled".into(),
            Outcome::FileMissing => "missing".into(),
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

        fn start(&self, id: &str, command: &Command, handing: &Handing) -> Reply {
            let args: Vec<_> = command.args[1..].iter().map(|a| String::from_utf8_lossy(a).into_owned()).collect();
            self.go(format!("start {id} {}{}", args.join(" "), if command.is_name_text { "" } else { " (not text)" }), handing)
        }
    }

    fn app(id: &str) -> App {
        App { id: id.into(), name: id.into() }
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
        // On the bus nothing is sent, and no app is started for it.
        w.entry("flatpak", "org.a", "Type=Application\nName=org.a\nDBusActivatable=true\nMimeType=image/png;\n");
        assert_eq!(open(), (Outcome::NameNotCarried(app("org.a")), vec![]));
        // Its address is text, and the delivery is told that the name is not.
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
            let look = Look::at(&[w.0.join("files/a.png")], Some(id), &w.places(), &Stuck::default());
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
            "MALLOC_ARENA_MAX",
            "INVOCATION_ID",
            "LISTEN_FDS",
            "DBUS_STARTER_ADDRESS",
            "PWD",
            "TMPDIR",
            "NODE_CHANNEL_FD",
            "NODE_CHANNEL_SERIALIZATION_MODE",
            "NODE_UNIQUE_ID",
        ] {
            assert!(!is_handed_on(ours), "{ours}");
        }
        // Its program was found in the look, and is not looked for again.
        let look = Look::at(&[w.0.join("files/a.png")], None, &w.places(), &Stuck::default());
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
        fs::set_permissions(w.0.join("files/a.png"), PermissionsExt::from_mode(0)).unwrap();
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
                Reply::Refused(Refusal::NotText.name().into())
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
        assert_eq!(go(), Outcome::NameNotCarried(app("org.a")));
        assert!(sent.0.lock().unwrap().is_empty(), "nothing is sent on the bus, which carries text alone");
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
            (refusal(Refusal::NotText), Outcome::NameNotCarried(a())),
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
        let handing = Handing { request: &request, files: &[0], app: app("org.a"), is_in_front: false, places: &places };
        assert!(!handing.is_given_up());
        assert_eq!(request.give_up(), [Outcome::Canceled]);
        assert!(handing.is_given_up());
        let png = w.0.join("files/a.png");
        assert_eq!(open_one(&png, None, &w.places(), &sent, &request), Outcome::Canceled);
        assert!(sent.lines().is_empty());
        let request = Request::new(1);
        assert!(Handing { request: &request, files: &[0], app: app("org.a"), is_in_front: false, places: &places }.may_go());
        assert_eq!(request.give_up(), [Outcome::NoAnswer(app("org.a"))]);
        // Answered already: that answer stays.
        let request = Request::new(1);
        assert_eq!(open_one(&png, None, &w.places(), &sent, &request), Outcome::Delivered(app("org.a")));
        assert_eq!(request.give_up(), [Outcome::Delivered(app("org.a"))]);
    }

    #[test]
    fn a_file_that_did_not_arrive_can_be_given_up_again() {
        let (request, places) = (Request::new(1), World::new("again").places());
        let handing = Handing { request: &request, files: &[0], app: app("org.a"), is_in_front: false, places: &places };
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
        let handing = Handing { request: &request, files: &[0], app: app("org.a"), is_in_front: false, places: &places };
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
            let mut answers = w.open_all(&files.iter().map(String::as_str).collect::<Vec<_>>(), None, &sent);
            answers.dedup();
            (answers, sent.lines().len())
        };
        assert_eq!(go(&[("png", 16)]), (vec!["to org.png".into()], 16));
        assert_eq!(go(&[("png", 17)]), (vec!["too many".into()], 0));
        // The first has its ten, the second would need more than are left, and the others still go: one
        // start for all of a program's files, and a launch on the bus is none.
        assert_eq!(go(&[("png", 10), ("txt", 10), ("two", 17), ("py", 17)]), (vec!["to org.png".into(), "too many".into(), "to org.two".into(), "to org.py".into()], 12));
        assert_eq!(go(&[("png", 10), ("txt", 6), ("two", 1)]).0, ["to org.png", "to org.txt", "too many"]);
    }

    #[test]
    fn more_files_than_a_request_holds_open_nothing() {
        let w = World::new("too-many");
        by(&w, "org.bus", "", "image/png;");
        for (n, answer, sent_times) in [(MAX_FILES, "to org.bus", 1), (MAX_FILES + 1, "too many", 0)] {
            let sent = Sent::new(Reply::Taken);
            assert_eq!(w.open_all(&vec!["files/a.png"; n], None, &sent), vec![answer; n]);
            assert_eq!(sent.lines().len(), sent_times);
        }
        let found = candidates(&vec![w.0.join("files/a.png"); MAX_FILES + 1], &w.places(), &Stuck::in_turn());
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
    }

    #[test]
    fn a_request_given_up_between_two_starts_says_what_became_of_each_file() {
        /// Gives the request up once the first file is taken, and again while the next is on its way.
        struct Stops<'a>(&'a Request, Mutex<Vec<Vec<String>>>);
        impl Deliver for Stops<'_> {
            fn on_bus(&self, _: &str, _: bool, _: &[String], _: &Handing) -> Reply {
                unreachable!()
            }
            fn start(&self, _: &str, _: &Command, handing: &Handing) -> Reply {
                if self.1.lock().unwrap().is_empty() && self.0.state().outcomes()[0] == Outcome::Canceled {
                    assert!(handing.may_go());
                    return Reply::Taken;
                }
                let may_go = handing.may_go();
                self.1.lock().unwrap().push(self.0.give_up().iter().map(short).collect());
                if may_go { Reply::Taken } else { Reply::NotHanded }
            }
        }
        let w = World::new("given-up-each");
        by(&w, "org.one", "view %f", "text/plain;");
        let paths: Vec<PathBuf> = ["1", "2", "3"].iter().map(|f| w.put(&format!("files/{f}.txt"), "")).collect();
        let request = Request::new(3);
        let stops = Stops(&request, Mutex::default());
        let answers: Vec<_> = open(&paths, None, &w.places(), &Stuck::in_turn(), &stops, &request).iter().map(short).collect();
        assert_eq!(answers, ["to org.one", "to org.one", "canceled"]);
        assert_eq!(stops.1.lock().unwrap()[0], ["to org.one", "org.one?", "canceled"], "what the caller is told as it gives up");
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
        for exec in ["", "view %F", "view %f"] {
            by(&w, "org.a", exec, "image/png;");
            let text = Text(Sent::new(Reply::Taken));
            let answers: Vec<_> = open(&paths, None, &w.places(), &Stuck::in_turn(), &text, &Request::new(3)).iter().map(short).collect();
            assert_eq!(answers, ["to org.a", "name: org.a", "to org.a"], "{exec}");
            assert_eq!(text.0.lines().len(), if exec == "view %f" { 2 } else { 1 }, "{exec}");
        }
    }

    /// A start of `id`, and what was sent for it.
    fn start_one(w: &World, id: &str, reply: Reply) -> (Outcome, Vec<String>) {
        let sent = Sent::new(reply);
        (start(id, &w.places(), &Stuck::default(), &sent, &Request::new(1)), sent.lines())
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
        assert_eq!(start("org.line", &inside, &Stuck::default(), &Sent::new(Reply::Taken), &Request::new(1)), Outcome::Refused(RefusedBy::Sandbox));
    }

    #[test]
    fn a_start_that_was_given_up_starts_nothing() {
        let w = World::new("start-given-up");
        w.app("flatpak", "org.a", "image/png;");
        let (sent, request) = (Sent::new(Reply::Taken), Request::new(1));
        assert_eq!(request.give_up(), [Outcome::Canceled]);
        assert_eq!((start("org.a", &w.places(), &Stuck::default(), &sent, &request), sent.lines()), (Outcome::Canceled, vec![]));
    }

    /// A delivery that notes which app was given the press's token.
    struct Pressed(Mutex<Vec<String>>);

    impl Deliver for Pressed {
        fn on_bus(&self, _: &str, _: bool, _: &[String], _: &Handing) -> Reply {
            Reply::NotStarted
        }

        fn start(&self, id: &str, _: &Command, handing: &Handing) -> Reply {
            self.0.lock().unwrap().push(format!("{id} {:?}", handing.press_token()));
            Reply::Taken
        }
    }

    #[test]
    fn a_press_brings_one_app_forward_that_of_the_first_file() {
        let w = World::new("press");
        let request = |files: usize, token: Option<&str>| {
            let (request, (tx, rx)) = (Request::new(files), std::sync::mpsc::channel());
            tx.send(token.map(str::to_string)).unwrap();
            request.for_press(rx);
            request
        };
        let given = |go: &dyn Fn(&Pressed)| {
            let pressed = Pressed(Mutex::default());
            go(&pressed);
            let mut lines = pressed.0.into_inner().unwrap();
            lines.sort();
            lines
        };
        let start = |request: Request| given(&|to| _ = start("org.a", &w.places(), &Stuck::default(), to, &request));
        w.app("flatpak", "org.a", "image/png;");
        w.app("flatpak", "org.b", "text/plain;");
        assert_eq!(start(request(1, Some("abc"))), [r#"org.a Some("abc")"#]);
        // Nobody pressed; the compositor has none for it; what came is no token.
        for request in [Request::new(1), request(1, None), request(1, Some("a b"))] {
            assert_eq!(start(request), ["org.a None"]);
        }
        let paths: Vec<PathBuf> = ["files/none.png", "files/b.txt", "files/a.png", "files/c.txt"].iter().map(|f| w.0.join(f)).collect();
        paths[1..].iter().for_each(|p| fs::write(p, "").unwrap());
        let lines = given(&|to| _ = open(&paths, None, &w.places(), &Stuck::in_turn(), to, &request(4, Some("abc"))));
        assert_eq!(lines, ["org.a None", "org.b None", r#"org.b Some("abc")"#]);
    }
}
