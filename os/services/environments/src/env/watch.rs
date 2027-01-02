//! `Watch`: an answer to a caller after each change of what `List`, `Links`,
//! `Requests` or `Images` answer (com.rougeos.Environments.varlink; T3127).
//!
//! The one place that says that something changed is the file `requests`
//! (`link::changed`). One thread, the teller, watches its folder and wakes
//! every watcher when the file is replaced. Who changes something replaces it:
//! this service, `rouge-env` by command, and an environment's engine. What
//! nobody of ours makes, the teller looks at itself and replaces the file for:
//! Developer Mode, a metered line, an app installed or removed, a session that
//! began or ended, and how far a download is. The teller and each watcher sleep until
//! something happens; a clock runs only to gather changes, and while a download
//! does.

use crate::image;
use crate::link;
use crate::record::{Person, Res, check_id};
use std::collections::HashMap;
use std::ffi::{CString, OsStr, OsString};
use std::fs::File;
use std::io::{Error, ErrorKind, Read};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

/// Changes this close together come as one answer.
const TOGETHER: Duration = Duration::from_millis(50);
/// The most reads of events in one turn of the teller: a folder that is written
/// without end must not keep it busy.
const READS: usize = 16;
/// The least time between two replacements for how far a download is. Nothing
/// else waits for it.
const PROGRESS: Duration = Duration::from_secs(1);
/// The same for the account's file, and for sessions that begin and end: programs
/// of an environment can write their folder without end, and after each look at
/// it, it is not listened to for this long. The first is told at once.
const SESSIONS: Duration = Duration::from_millis(500);

/// A descriptor that wakes a sleeper, however often it is rung meanwhile; the
/// second: that there is nothing more to wake for.
pub struct Bell(File, AtomicBool);

impl Bell {
    pub fn new() -> std::io::Result<Bell> {
        // SAFETY: the new descriptor is ours alone.
        let fd = unsafe { libc::eventfd(0, libc::EFD_CLOEXEC | libc::EFD_NONBLOCK) };
        if fd < 0 {
            return Err(Error::last_os_error());
        }
        // SAFETY: as above.
        Ok(Bell(File::from(unsafe { OwnedFd::from_raw_fd(fd) }), AtomicBool::new(false)))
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
/// Wakes the teller for what only this process knows of, such as a download's
/// bytes. `None` where there is no teller.
static TELLER: Mutex<Option<Arc<Bell>>> = Mutex::new(None);
/// Held by a test that counts on there being a teller, or none.
#[cfg(test)]
pub static TELLER_TESTS: Mutex<()> = Mutex::new(());

fn watchers() -> MutexGuard<'static, Vec<Arc<Bell>>> {
    WATCHERS.lock().unwrap_or_else(PoisonError::into_inner)
}

fn teller() -> MutexGuard<'static, Option<Arc<Bell>>> {
    TELLER.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A download of this process has something new to say.
pub fn moved() {
    if let Some(bell) = teller().as_ref() {
        bell.ring();
    }
}

/// Dropped when the teller's thread ends, however it does: every `Watch` ends,
/// and no other is answered.
struct Gone;

impl Drop for Gone {
    fn drop(&mut self) {
        let mut teller = teller();
        *teller = None;
        for watcher in watchers().iter() {
            watcher.1.store(true, Ordering::Relaxed);
            watcher.ring();
        }
        rouge_peer::log!("rouge-env: watching for changes has ended");
    }
}

/// Runs `work` as the teller that `bell` wakes. There is one from when its
/// thread is there until it ends.
fn employ(bell: Arc<Bell>, work: impl FnOnce() + Send + 'static) -> Res<()> {
    // Held over the start: one that ends at once waits for this.
    let mut teller = teller();
    std::thread::Builder::new()
        .spawn(move || {
            let _gone = Gone;
            work();
        })
        .map_err(|e| format!("a thread: {e}"))?;
    *teller = Some(bell);
    Ok(())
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
    // Held while the place is taken: a teller that ends then sees it.
    let teller = teller();
    teller.as_ref()?;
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
            if heard.0.1.load(Ordering::Relaxed) {
                return;
            }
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
    /// `/run/rouge`, where the next two come.
    Computer,
    /// The account's file.
    Account,
    /// The network's file.
    Network,
    /// The person's installation of apps.
    Apps,
    /// The nearest folder above that installation while it is not there.
    Above,
}

/// Where the teller looks.
pub struct Places {
    /// `$XDG_RUNTIME_DIR/rouge-environments`.
    pub runtime: PathBuf,
    /// `/run/rouge`.
    pub computer: PathBuf,
    /// The name of the account's file in its folder there.
    pub account: String,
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

/// Names that come and go in a folder.
const NAMES: u32 = libc::IN_CREATE | libc::IN_DELETE | libc::IN_MOVED_FROM | libc::IN_MOVED_TO;

fn inotify() -> Res<File> {
    // SAFETY: the new descriptor is ours alone.
    let fd = unsafe { libc::inotify_init1(libc::IN_CLOEXEC | libc::IN_NONBLOCK) };
    if fd < 0 {
        return Err(format!("inotify: {}", Error::last_os_error()));
    }
    // SAFETY: as above.
    Ok(File::from(unsafe { OwnedFd::from_raw_fd(fd) }))
}

/// The watch of `folder`, if it is there and no link.
fn watch(events: &File, folder: &Path, mask: u32) -> Option<i32> {
    let path = CString::new(folder.as_os_str().as_bytes()).ok()?;
    let mask = mask | libc::IN_ONLYDIR | libc::IN_DONT_FOLLOW;
    // SAFETY: a descriptor that is open and a text that lives through it.
    let added = unsafe { libc::inotify_add_watch(events.as_raw_fd(), path.as_ptr(), mask) };
    (added >= 0).then_some(added)
}

fn forget_watch(events: &File, wd: i32) {
    // SAFETY: numbers alone; one that is gone is refused.
    unsafe { libc::inotify_rm_watch(events.as_raw_fd(), wd) };
}

/// Gives `each` the events that have come, as far as `READS` go: its watch, its
/// mask and its name. `true`: there may be more, which stay.
fn events_of(events: &File, mut each: impl FnMut(i32, u32, &OsStr)) -> bool {
    let mut bytes = [0u8; 4096];
    for _ in 0..READS {
        let Ok(n @ 1..) = (&*events).read(&mut bytes) else { return false };
        let mut at = 0;
        const HEAD: usize = std::mem::size_of::<libc::inotify_event>();
        while at + HEAD <= n {
            // SAFETY: a whole head lies there; read without asking for its
            // alignment.
            let event: libc::inotify_event = unsafe { std::ptr::read_unaligned(bytes[at..].as_ptr().cast()) };
            let end = (at + HEAD + event.len as usize).min(n);
            let name = bytes[at + HEAD..end].split(|&b| b == 0).next().unwrap_or_default();
            at = end;
            each(event.wd, event.mask, OsStr::from_bytes(name));
        }
    }
    true
}

fn is_folder(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|m| m.is_dir())
}

struct Teller {
    events: File,
    /// The environments' folders of sessions have their own, so that what is
    /// written there fills no other queue.
    sessions: File,
    places: Places,
    watched: HashMap<i32, What>,
    /// The watch above the installation of apps, and the name awaited there.
    above: Option<(i32, OsString)>,
    /// The installation of apps is watched.
    is_apps: bool,
    /// How often it has woken, which a test reads.
    turns: Arc<AtomicUsize>,
}

impl Teller {
    fn new(places: Places) -> Res<Teller> {
        let (events, sessions, watched) = (inotify()?, inotify()?, HashMap::new());
        let mut teller =
            Teller { events, sessions, places, watched, above: None, is_apps: false, turns: Default::default() };
        std::os::unix::fs::DirBuilderExt::mode(std::fs::DirBuilder::new().recursive(true), 0o700)
            .create(&teller.places.runtime)
            .map_err(|e| format!("{}: {e}", teller.places.runtime.display()))?;
        if teller.add(&teller.places.runtime.clone(), What::Runtime).is_none() {
            return Err(format!("{}: {}", teller.places.runtime.display(), Error::last_os_error()));
        }
        teller.look_for_folders();
        Ok(teller)
    }

    fn add(&mut self, folder: &Path, what: What) -> Option<i32> {
        let mask = match what {
            What::Runtime => libc::IN_MOVED_TO,
            What::Above => libc::IN_CREATE | libc::IN_MOVED_TO,
            What::Computer | What::Account | What::Network => NAMES | libc::IN_CLOSE_WRITE,
            What::Apps => NAMES | libc::IN_CLOSE_WRITE | libc::IN_ATTRIB,
        };
        let added = watch(&self.events, folder, mask)?;
        // A folder watched already keeps what it is watched for.
        self.watched.entry(added).or_insert(what);
        Some(added)
    }

    /// Watches what has come since the last look. One that is not there is not
    /// asked for again until something changes. `true`: the installation of
    /// apps is watched from now on.
    fn look_for_folders(&mut self) -> bool {
        let computer = self.places.computer.clone();
        self.add(&computer, What::Computer);
        self.add(&computer.join("accounts-list"), What::Account);
        self.add(&computer.join("network"), What::Network);
        let environments = std::fs::read_dir(&self.places.runtime).into_iter().flatten().flatten();
        for run in environments.filter(|e| e.file_name().as_bytes().starts_with(b"run-")) {
            // Only names: a write into a file there is no news.
            watch(&self.sessions, &run.path().join("sessions"), NAMES);
        }
        self.look_for_apps()
    }

    fn look_for_apps(&mut self) -> bool {
        let Some(apps) = self.places.apps.clone() else { return false };
        // Again where a folder came between the look and the watch.
        for _ in 0..8 {
            if self.add(&apps, What::Apps).is_some() {
                self.stand(None);
                return !std::mem::replace(&mut self.is_apps, true);
            }
            self.is_apps = false;
            let mut pairs = apps.ancestors().zip(apps.ancestors().skip(1));
            let Some((below, above)) = pairs.find(|(_, above)| is_folder(above)) else { break };
            let added = self.add(above, What::Above);
            self.stand(added.zip(below.file_name().map(OsStr::to_owned)));
            if !is_folder(below) {
                break;
            }
        }
        false
    }

    /// Moves the watch above the installation, and ends the one it was.
    fn stand(&mut self, above: Option<(i32, OsString)>) {
        let next = above.as_ref().map(|a| a.0);
        if let Some((was, _)) = std::mem::replace(&mut self.above, above)
            && Some(was) != next
            && self.watched.get(&was) == Some(&What::Above)
        {
            self.watched.remove(&was);
            forget_watch(&self.events, was);
        }
    }

    /// What has happened outside the folders of sessions.
    fn take(&mut self) -> Said {
        let mut said = Said::default();
        let Teller { events, places, watched, above, is_apps, .. } = self;
        events_of(events, |wd, mask, name| {
            if mask & libc::IN_Q_OVERFLOW != 0 {
                // Anything may be among what was lost, an end of a watch too:
                // all are made anew.
                watched.drain().for_each(|(wd, _)| forget_watch(events, wd));
                (*above, *is_apps) = (None, false);
                (said.is_account, said.is_network, said.is_new) = (true, true, true);
                return;
            }
            let Some(&what) = watched.get(&wd) else { return };
            if mask & libc::IN_IGNORED != 0 {
                watched.remove(&wd);
                said.is_new = true;
                if what == What::Apps {
                    (*is_apps, said.is_app) = (false, true);
                }
                return;
            }
            match what {
                What::Runtime => said.is_replaced |= name == "requests",
                // A folder that came may have its file already.
                What::Computer => {
                    said.is_account |= name == "accounts-list";
                    said.is_network |= name == "network";
                    said.is_new |= name == "accounts-list" || name == "network";
                }
                What::Account => said.is_account |= name == places.account.as_str(),
                What::Network => said.is_network |= name == "state.json",
                What::Apps => said.is_app |= name == ".changed",
                What::Above => said.is_new |= above.as_ref().is_some_and(|a| a.0 == wd && name == a.1),
            }
        });
        said
    }

    /// Whether a session may have begun or ended.
    fn take_sessions(&mut self) -> bool {
        let mut is_one = false;
        let is_more = events_of(&self.sessions, |_, mask, name| {
            is_one |= mask & libc::IN_Q_OVERFLOW != 0 || name.to_str().is_some_and(|n| check_id(n).is_ok());
        });
        // More than is looked through counts as one: who is told asks anew what
        // is there.
        is_one || is_more
    }
}

#[derive(Default)]
struct Said {
    /// The file was replaced.
    is_replaced: bool,
    /// The account's file may say something else.
    is_account: bool,
    /// The network's.
    is_network: bool,
    /// An app was installed or removed.
    is_app: bool,
    /// A folder may have come or gone.
    is_new: bool,
}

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

/// Runs until the events cannot be read. `first`: how it stood before anybody
/// could watch, the line and the downloads.
fn tell(
    mut teller: Teller,
    bell: &Bell,
    first: (bool, Downloads),
    metered: impl Fn() -> bool,
    downloads: impl Fn() -> Downloads,
    woken: impl Fn(),
    changed: impl Fn(),
) {
    // What was said of the downloads, and when one may fall silent.
    let (mut stands, mut told) = first;
    let mut quiet = told.next.map(|n| Instant::now() + n);
    let (mut account, mut progress) = (Paced::new(SESSIONS), Paced::new(PROGRESS));
    // Until when the folders of sessions are not listened to.
    let mut shut = None::<Instant>;
    loop {
        shut = shut.filter(|s| *s > Instant::now());
        // None where nothing is to be said and no download may fall silent.
        let until = [shut, account.at(), progress.at(), quiet].into_iter().flatten().min();
        // A negative descriptor is not polled.
        let sessions = if shut.is_none() { teller.sessions.as_raw_fd() } else { -1 };
        let mut polled = [teller.events.as_raw_fd(), bell.0.as_raw_fd(), sessions]
            .map(|fd| libc::pollfd { fd, events: libc::POLLIN, revents: 0 });
        if !poll(&mut polled, until) {
            rouge_peer::log!("rouge-env: watching for changes: {}", Error::last_os_error());
            return;
        }
        teller.turns.fetch_add(1, Ordering::Relaxed);
        // Whether the file is to be replaced before we sleep.
        let mut is_now = false;
        let mut look = quiet.is_some_and(|q| q <= Instant::now());
        if polled[1].revents != 0 {
            bell.hear();
            look = true;
        }
        if polled[2].revents != 0 {
            is_now |= teller.take_sessions();
            shut = Some(Instant::now() + SESSIONS);
        }
        if polled[0].revents != 0 {
            let said = teller.take();
            // Before anybody is woken: what they then read is watched.
            if said.is_replaced || said.is_new {
                is_now |= teller.look_for_folders();
            }
            if said.is_replaced {
                woken();
            }
            // The network's file is written for each change of the signal and
            // of the last check, most of which no answer of ours goes by.
            if said.is_network {
                let now = metered();
                is_now |= now != stands;
                stands = now;
            }
            is_now |= said.is_app;
            // The account's is written only when it says something else, and is
            // not compared: it may have been back before it was looked at.
            account.is_due |= said.is_account;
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
        is_now |= account.take();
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
        account: format!("{}.json", person.uid),
        apps: Some(installation(&person)),
    };
    let teller = Teller::new(places)?;
    let downloads = {
        let person = Arc::clone(&person);
        move || image::downloads(&person)
    };
    // Taken before anybody can watch: what changes afterwards is not taken for
    // how it stood.
    let first = (image::is_line_metered(), downloads());
    let rung = Arc::clone(&bell);
    employ(Arc::clone(&bell), move || {
        let woken = || watchers().iter().for_each(|watcher| watcher.ring());
        tell(teller, &rung, first, image::is_line_metered, downloads, woken, || link::changed(&person));
    })?;
    // A download that began meanwhile rang nobody.
    bell.ring();
    Ok(())
}

#[cfg(test)]
mod tests;
