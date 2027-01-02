//! `Watch`: an answer to a caller after each change of what `List`, `Links`,
//! `Requests` or `Images` answer (com.rougeos.Environments.varlink; T3127).
//!
//! The one place that says that something changed is the file `requests`
//! (`link::changed`). One thread, the teller, watches its folder and wakes
//! every watcher when the file is replaced. Who changes something replaces it:
//! this service, `rouge-env` by command, and an environment's engine. What
//! nobody of ours makes, the teller looks at itself and replaces the file for:
//! Developer Mode, a metered line, an app installed or removed, a session that
//! ended, and how far a download is. The teller and each watcher sleep until
//! something happens; a clock runs only to gather changes, and while a download
//! does.

use crate::image;
use crate::link;
use crate::record::{Person, Res, check_id, dev_mode_of};
use std::collections::HashMap;
use std::ffi::{CString, OsStr};
use std::fs::File;
use std::io::{Error, ErrorKind, Read};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::{Duration, Instant};

/// Changes this close together come as one answer.
const TOGETHER: Duration = Duration::from_millis(50);
/// The most reads of events in one turn of the teller: a folder that is written
/// without end must not keep it from waking the watchers.
const READS: usize = 16;
/// The least time between two replacements for how far a download is. Nothing
/// else waits for it.
const PROGRESS: Duration = Duration::from_secs(1);
/// The same for sessions that begin and end by themselves: programs of an
/// environment can write that folder without end. The first is told at once.
const SESSIONS: Duration = Duration::from_millis(500);

/// A descriptor that wakes a sleeper, however often it is rung meanwhile.
pub struct Bell(File);

impl Bell {
    pub fn new() -> std::io::Result<Bell> {
        // SAFETY: the new descriptor is ours alone.
        let fd = unsafe { libc::eventfd(0, libc::EFD_CLOEXEC | libc::EFD_NONBLOCK) };
        if fd < 0 {
            return Err(Error::last_os_error());
        }
        // SAFETY: as above.
        Ok(Bell(File::from(unsafe { OwnedFd::from_raw_fd(fd) })))
    }

    pub fn ring(&self) {
        // One that is full says it already.
        let _ = std::io::Write::write(&mut &self.0, &1u64.to_ne_bytes());
    }

    fn hear(&self) {
        let _ = (&self.0).read(&mut [0; 8]);
    }
}

/// Who is to be woken at a change.
static WATCHERS: Mutex<Vec<Arc<Bell>>> = Mutex::new(Vec::new());
/// Wakes the teller for what only this process knows of: a download's bytes.
static TELLER: OnceLock<Arc<Bell>> = OnceLock::new();

fn watchers() -> MutexGuard<'static, Vec<Arc<Bell>>> {
    WATCHERS.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A download of this process has something new to say.
pub fn moved() {
    if let Some(bell) = TELLER.get() {
        bell.ring();
    }
}

/// One watcher's place among those woken, given back when dropped.
pub struct Heard(Arc<Bell>);

impl Drop for Heard {
    fn drop(&mut self) {
        watchers().retain(|bell| !Arc::ptr_eq(bell, &self.0));
    }
}

/// From here on every change wakes it: taken before the first answer, so that
/// none falls between that and what the caller reads then. `None` where there is
/// no teller.
pub fn listen() -> Option<Heard> {
    TELLER.get()?;
    let bell = Arc::new(Bell::new().ok()?);
    watchers().push(Arc::clone(&bell));
    Some(Heard(bell))
}

/// The answers of one `Watch`, on `conn`, until the caller goes away or says
/// anything more. A caller that does not read costs one answer here, whatever
/// changes; it hears the next once it has taken that one.
pub fn answers(conn: &UnixStream, heard: &Heard) {
    let mut number: u64 = 0;
    let answer = |number: u64| {
        format!("{{\"parameters\":{{\"change\":{number}}},\"continues\":true}}\0").into_bytes()
    };
    let mut waiting = answer(number);
    // When the next answer is due: `TOGETHER` after the first change that no
    // answer has told of.
    let mut due: Option<Instant> = None;
    loop {
        if waiting.is_empty() && due.is_some_and(|d| d <= Instant::now()) {
            due = None;
            number += 1;
            waiting = answer(number);
        }
        if !waiting.is_empty() {
            // SAFETY: as much as the buffer holds, on a descriptor that is open.
            let sent = unsafe {
                libc::send(conn.as_raw_fd(), waiting.as_ptr().cast(), waiting.len(), libc::MSG_DONTWAIT | libc::MSG_NOSIGNAL)
            };
            match usize::try_from(sent) {
                Ok(sent) => drop(waiting.drain(..sent)),
                Err(_) if matches!(Error::last_os_error().kind(), ErrorKind::WouldBlock | ErrorKind::Interrupted) => {}
                Err(_) => return,
            }
        }
        let output = if waiting.is_empty() { 0 } else { libc::POLLOUT };
        let mut polled = [
            libc::pollfd { fd: heard.0.0.as_raw_fd(), events: libc::POLLIN, revents: 0 },
            libc::pollfd { fd: conn.as_raw_fd(), events: libc::POLLIN | libc::POLLRDHUP | output, revents: 0 },
        ];
        // While an answer waits for the caller, no clock: its room wakes us.
        if !poll(&mut polled, due.filter(|_| waiting.is_empty())) {
            return;
        }
        if polled[0].revents != 0 {
            heard.0.hear();
            due.get_or_insert_with(|| Instant::now() + TOGETHER);
        }
        // Gone, or a second call: there is none on this connection.
        if polled[1].revents & (libc::POLLIN | libc::POLLRDHUP | libc::POLLHUP | libc::POLLERR) != 0 {
            return;
        }
    }
}

/// `false`: it cannot be waited.
fn poll(polled: &mut [libc::pollfd], until: Option<Instant>) -> bool {
    let timeout = until.map_or(-1, |u| u.saturating_duration_since(Instant::now()).as_millis() as i32 + 1);
    // SAFETY: as many as are named.
    let got = unsafe { libc::poll(polled.as_mut_ptr(), polled.len() as libc::nfds_t, timeout) };
    got >= 0 || Error::last_os_error().kind() == ErrorKind::Interrupted
}

/// What the teller watches a folder for.
#[derive(Clone, Copy, PartialEq, Debug)]
enum What {
    /// Ours: the file that says that something changed.
    Runtime,
    /// The account's and the network's files.
    Computer,
    /// The person's installation of apps.
    Apps,
    /// The holders' sockets of one environment.
    Sessions,
}

/// Where the teller looks.
pub struct Places {
    /// `$XDG_RUNTIME_DIR/rouge-environments`.
    pub runtime: PathBuf,
    /// `/run/rouge`.
    pub computer: PathBuf,
    /// The person's installation of apps.
    pub apps: Option<PathBuf>,
}

/// As our Flatpak finds the person's installation.
pub fn installation(person: &Person) -> PathBuf {
    let named = |name: &str| std::env::var_os(name).map(PathBuf::from).filter(|p| p.is_absolute());
    named("FLATPAK_USER_DIR").unwrap_or_else(|| {
        named("XDG_DATA_HOME").unwrap_or_else(|| person.home.join(".local/share")).join("flatpak")
    })
}

struct Teller {
    events: File,
    places: Places,
    watched: HashMap<i32, What>,
}

impl Teller {
    fn new(places: Places) -> Res<Teller> {
        // SAFETY: the new descriptor is ours alone.
        let fd = unsafe { libc::inotify_init1(libc::IN_CLOEXEC | libc::IN_NONBLOCK) };
        if fd < 0 {
            return Err(format!("inotify: {}", Error::last_os_error()));
        }
        // SAFETY: as above.
        let events = File::from(unsafe { OwnedFd::from_raw_fd(fd) });
        let mut teller = Teller { events, places, watched: HashMap::new() };
        std::os::unix::fs::DirBuilderExt::mode(std::fs::DirBuilder::new().recursive(true), 0o700)
            .create(&teller.places.runtime)
            .map_err(|e| format!("{}: {e}", teller.places.runtime.display()))?;
        if !teller.add(&teller.places.runtime.clone(), What::Runtime) {
            return Err(format!("{}: {}", teller.places.runtime.display(), Error::last_os_error()));
        }
        teller.look_for_folders();
        Ok(teller)
    }

    fn add(&mut self, folder: &Path, what: What) -> bool {
        let Ok(path) = CString::new(folder.as_os_str().as_bytes()) else { return false };
        let mask = libc::IN_ONLYDIR | libc::IN_DONT_FOLLOW | libc::IN_MOVED_TO;
        // Only names that come and go where programs of an environment can
        // write: a write into a file there is no news.
        let names = libc::IN_CREATE | libc::IN_DELETE | libc::IN_MOVED_FROM;
        let mask = mask
            | match what {
                What::Runtime => 0,
                What::Sessions => names,
                What::Computer => names | libc::IN_CLOSE_WRITE,
                What::Apps => names | libc::IN_CLOSE_WRITE | libc::IN_ATTRIB,
            };
        // SAFETY: a descriptor that is open and a text that lives through it.
        let added = unsafe { libc::inotify_add_watch(self.events.as_raw_fd(), path.as_ptr(), mask) };
        if added >= 0 {
            // A folder watched already keeps what it is watched for.
            self.watched.entry(added).or_insert(what);
        }
        added >= 0
    }

    /// Watches what has come since the last look. One that is not there is not
    /// asked for again until something changes.
    fn look_for_folders(&mut self) {
        let computer = self.places.computer.clone();
        for folder in [computer.clone(), computer.join("accounts-list"), computer.join("network")] {
            self.add(&folder, What::Computer);
        }
        if let Some(apps) = self.places.apps.clone()
            && !self.add(&apps, What::Apps)
            && let Some(above) = apps.parent()
        {
            self.add(above, What::Apps);
        }
        let environments = std::fs::read_dir(&self.places.runtime).into_iter().flatten().flatten();
        for run in environments.filter(|e| e.file_name().as_bytes().starts_with(b"run-")) {
            self.add(&run.path().join("sessions"), What::Sessions);
        }
    }

    /// What the events that have come say, as far as `READS` go: what is left is
    /// there at the next look.
    fn take(&mut self) -> Said {
        let mut said = Said::default();
        let mut bytes = [0u8; 4096];
        for _ in 0..READS {
            let Ok(n @ 1..) = (&self.events).read(&mut bytes) else { break };
            let mut at = 0;
            const HEAD: usize = std::mem::size_of::<libc::inotify_event>();
            while at + HEAD <= n {
                // SAFETY: a whole head lies there; read without asking for its
                // alignment.
                let event: libc::inotify_event = unsafe { std::ptr::read_unaligned(bytes[at..].as_ptr().cast()) };
                let end = (at + HEAD + event.len as usize).min(n);
                let name = bytes[at + HEAD..end].split(|&b| b == 0).next().unwrap_or_default();
                let name = OsStr::from_bytes(name);
                at = end;
                if event.mask & libc::IN_Q_OVERFLOW != 0 {
                    // Anything may be among what was lost. Told as a
                    // session's change is, so no faster than that.
                    (said.is_computer, said.is_session, said.is_lost) = (true, true, true);
                    continue;
                }
                let Some(&what) = self.watched.get(&event.wd) else { continue };
                if event.mask & libc::IN_IGNORED != 0 {
                    self.watched.remove(&event.wd);
                    continue;
                }
                match what {
                    What::Runtime => said.is_replaced |= name == "requests",
                    What::Computer => said.is_computer = true,
                    What::Apps => {
                        let own = self.places.apps.as_ref().and_then(|a| a.file_name());
                        said.is_app |= name == ".changed" || Some(name) == own;
                    }
                    What::Sessions => said.is_session |= name.to_str().is_some_and(|n| check_id(n).is_ok()),
                }
            }
        }
        said
    }
}

#[derive(Default)]
struct Said {
    /// The file was replaced.
    is_replaced: bool,
    /// The account's or the network's files may say something else.
    is_computer: bool,
    /// An app was installed or removed.
    is_app: bool,
    /// A holder's socket came or went.
    is_session: bool,
    /// There were more events than are kept.
    is_lost: bool,
}

/// How the computer stands, as far as our answers go by it.
type Computer = (Option<bool>, bool);
/// How the downloads of this process stand.
#[derive(Default, Clone)]
pub struct Downloads {
    /// Those that wait for the network.
    pub silent: String,
    /// How far each is; empty where none runs.
    pub bytes: String,
    /// How long until one falls silent if nothing more comes.
    pub next: Option<Duration>,
}

/// One kind of change that is told at most once in `apart`.
struct Paced {
    apart: Duration,
    is_due: bool,
    last: Option<Instant>,
}

impl Paced {
    fn new(apart: Duration) -> Paced {
        Paced { apart, is_due: false, last: None }
    }

    /// When it is to be told, where something is to be told.
    fn at(&self) -> Option<Instant> {
        self.is_due.then(|| self.last.map_or_else(Instant::now, |l| l + self.apart))
    }

    /// Whether it is to be told now; it then counts as told.
    fn take(&mut self) -> bool {
        let is_now = self.at().is_some_and(|at| at <= Instant::now());
        if is_now {
            (self.is_due, self.last) = (false, Some(Instant::now()));
        }
        is_now
    }
}

/// Runs until the events cannot be read.
fn tell(
    mut teller: Teller,
    bell: &Bell,
    computer: impl Fn() -> Computer,
    downloads: impl Fn() -> Downloads,
    woken: impl Fn(),
    changed: impl Fn(),
) {
    let mut stands = computer();
    // What was said of the downloads, and when one may fall silent.
    let (mut told, mut quiet) = (Downloads::default(), None::<Instant>);
    let (mut sessions, mut progress) = (Paced::new(SESSIONS), Paced::new(PROGRESS));
    // The file's own event may be among those lost.
    let mut is_lost = false;
    loop {
        // None where nothing is to be said and no download may fall silent.
        let until = [sessions.at(), progress.at(), quiet].into_iter().flatten().min();
        let mut polled = [teller.events.as_raw_fd(), bell.0.as_raw_fd()]
            .map(|fd| libc::pollfd { fd, events: libc::POLLIN, revents: 0 });
        if !poll(&mut polled, until) {
            rouge_peer::log!("rouge-env: watching for changes: {}", Error::last_os_error());
            return;
        }
        // Whether the file is to be replaced before we sleep.
        let mut is_now = false;
        let mut look = quiet.is_some_and(|q| q <= Instant::now());
        if polled[1].revents != 0 {
            bell.hear();
            look = true;
        }
        if polled[0].revents != 0 {
            let said = teller.take();
            if said.is_replaced {
                woken();
            }
            if said.is_replaced || said.is_computer || said.is_app {
                teller.look_for_folders();
            }
            if said.is_computer {
                let now = computer();
                is_now |= now != stands;
                stands = now;
            }
            is_now |= said.is_app;
            sessions.is_due |= said.is_session;
            is_lost |= said.is_lost;
        }
        if look {
            let now = downloads();
            quiet = now.next.map(|n| Instant::now() + n);
            // Waiting for the network, or no more: at once.
            if now.silent != told.silent {
                is_now = true;
                told = now;
                progress.is_due = false;
            } else {
                // The end of one is said by who ends it.
                progress.is_due = !now.bytes.is_empty() && now.bytes != told.bytes;
            }
        }
        if progress.take() {
            let now = downloads();
            if !now.bytes.is_empty() && now.bytes != told.bytes {
                is_now = true;
                told = now;
            }
        }
        if sessions.take() {
            is_now = true;
            if std::mem::take(&mut is_lost) {
                woken();
            }
        }
        if is_now {
            changed();
        }
    }
}

/// Starts the teller of this process.
pub fn start(person: Arc<Person>) -> Res<()> {
    let bell = Arc::new(Bell::new().map_err(|e| format!("a bell: {e}"))?);
    let places = Places {
        runtime: person.runtime.join("rouge-environments"),
        computer: "/run/rouge".into(),
        apps: Some(installation(&person)),
    };
    let teller = Teller::new(places)?;
    TELLER.set(Arc::clone(&bell)).map_err(|_| "a second teller")?;
    let computer = {
        let person = Arc::clone(&person);
        move || (dev_mode_of(person.uid), image::is_line_metered())
    };
    let downloads = {
        let person = Arc::clone(&person);
        move || image::downloads(&person)
    };
    std::thread::Builder::new()
        .spawn(move || {
            let woken = || watchers().iter().for_each(|watcher| watcher.ring());
            tell(teller, &bell, computer, downloads, woken, || link::changed(&person));
        })
        .map_err(|e| format!("a thread: {e}"))?;
    Ok(())
}

#[cfg(test)]
mod tests;
