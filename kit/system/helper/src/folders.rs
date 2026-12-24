//! The folders of desktop entries, for the apps family: each read whole in bounded time and
//! memory, and watched, on a thread of its own.
//!
//! A file system may never answer, and any process of the person can put one in the way: a link
//! into it is enough. So a folder's thread is the only one that touches the folder, there is never
//! a second one, and what each holds is taken from here without waiting for any. One that is stuck
//! stops itself alone, and keeps the names last read of it.
//!
//! Between changes the threads sleep. A watch is set on a folder before it is read, then its
//! thread waits for a change, and reads it all again. A folder that is not there is awaited at its
//! nearest parent. No watch sees everything (a folder above this one replaced, what a link leads
//! to written again), so each is read again every five minutes whatever happened, all in the same
//! moment; every minute where a watch could not be had.
use std::collections::{HashMap, HashSet};
use std::ffi::{OsStr, OsString};
use std::fs::File;
use std::io::Read;
use std::mem::MaybeUninit;
use std::ops::Range;
use std::os::fd::{AsRawFd, OwnedFd};
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use rustix::event::{PollFd, PollFlags, Timespec, poll};
use rustix::fs::inotify::{self, CreateFlags, ReadFlags, WatchFlags};
use rustix::fs::{FileType, Mode, OFlags, fstat, open};
use rustix::io::Errno;
use rustix::time::{ClockId, clock_gettime};

use crate::entry::{self, Languages, Said, is_id};
use crate::icons::{self, Icon, Sources, Theme};

/// How much of a file is read. The entries with the most translations are under 100 KB.
pub const MAX_FILE: usize = 256 * 1024;
/// How many files and folders a folder gives, with those of the folders in it.
const MAX_FILES: usize = 2000;
/// How many names are looked at in a folder and in its icons', whatever they are.
const MAX_LOOKED: usize = 20_000;
/// How much is read of a folder's files in one pass.
const MAX_FOLDER: usize = 16 * 1024 * 1024;
/// How deep the folders in a folder are read (`kde/x.desktop` is one deep).
const MAX_DEPTH: usize = 3;
/// How many events are looked at before a rest: more than the kernel keeps for a watch.
const MAX_EVENTS: usize = 20_000;
/// The folder's list of kinds, written again by Flatpak's trigger after an install, an update or a
/// removal: an update may change what an entry's link leads to, and leave the link as it was.
const LIST_OF_KINDS: &[u8] = b"mimeinfo.cache";
/// The least time between two passes, and between two lines.
pub const GAP: Duration = Duration::from_millis(100);
/// How long a folder may take to answer before it is said that it does not.
const ANSWERS_IN: Duration = Duration::from_secs(5);
/// In seconds, how often a folder is read whatever happened.
pub const AGAIN: u64 = 300;
/// The same where a watch could not be had.
const AGAIN_WITH_NO_WATCH: u64 = 60;

pub fn trace(what: std::fmt::Arguments) {
    let t = clock_gettime(ClockId::Monotonic);
    let _ = std::io::Write::write_all(&mut std::io::stderr(), format!("T {}.{:03} {what}\n", t.tv_sec, t.tv_nsec / 1_000_000).as_bytes());
}

/// What a folder holds, as last read.
#[derive(Debug, Default, PartialEq)]
pub struct Found {
    /// By their ids, in the order of their names.
    pub entries: Vec<(String, Said)>,
    /// The apps' icons, by the same ids. Not every app has one.
    pub icons: HashMap<String, Icon>,
    /// A bound was met: there is more than this.
    pub is_cut: bool,
}

/// A thread's share of the tenth of a core that all of them may take together, whatever is
/// written. In the time of the processor: waiting for a disk costs nothing.
pub struct Share {
    /// How long the thread rests for what it did.
    rest: u32,
    counted: Duration,
    until: Instant,
}

impl Share {
    /// For the thread that calls it, one of `threads`.
    pub fn of(threads: usize) -> Share {
        Share { rest: 10 * threads as u32, counted: Share::used(), until: Instant::now() }
    }

    fn used() -> Duration {
        let t = clock_gettime(ClockId::ThreadCPUTime);
        Duration::new(t.tv_sec as u64, t.tv_nsec as u32)
    }

    /// Counts what was done since the last time.
    fn count(&mut self) {
        let used = Share::used();
        self.until = self.until.max(Instant::now()) + (used - self.counted) * self.rest;
        self.counted = used;
    }

    /// Sleeps for what was done, and GAP at least.
    pub fn rest(&mut self) {
        self.count();
        std::thread::sleep(GAP.max(self.until.saturating_duration_since(Instant::now())));
    }
}

/// What is held of a folder.
#[derive(Default)]
struct Held {
    /// None before it is read for the first time.
    found: Option<Arc<Found>>,
    /// Its entries as read by the pass that goes on now, with the icons known so far; and from when
    /// they are told without waiting for the rest of it.
    names: Option<(Instant, Arc<Found>)>,
    /// When the pass that goes on now began.
    since: Option<Instant>,
    /// It took longer than ANSWERS_IN once.
    is_late: bool,
}

struct State {
    held: Vec<Held>,
    /// Something of it was not given by `next` yet.
    is_new: bool,
}

/// A folder of entries, and where their icons are.
#[derive(Clone, Debug, PartialEq)]
pub struct Place {
    pub entries: PathBuf,
    pub icons: Sources,
}

pub struct Folders {
    places: Vec<Place>,
    languages: Languages,
    start: Instant,
    /// AGAIN, or what the checks say.
    again: u64,
    state: Mutex<State>,
    changed: Condvar,
}

impl Folders {
    pub fn new(places: Vec<Place>, languages: Languages, again: u64) -> Arc<Folders> {
        let state = Mutex::new(State { held: places.iter().map(|_| Held::default()).collect(), is_new: false });
        Arc::new(Folders { places, languages, start: Instant::now(), again, state, changed: Condvar::new() })
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Starts the thread of the folder `at`, its only one. Were there none to be had, the folder
    /// would be one that does not answer.
    pub fn start(self: &Arc<Self>, at: usize) {
        self.begins(at);
        let all = self.clone();
        let _ = std::thread::Builder::new().name("kit-system-apps".into()).stack_size(256 * 1024).spawn(move || all.follow(at));
    }

    fn begins(&self, at: usize) {
        self.state().held[at].since = Some(Instant::now());
        self.changed.notify_one();
    }

    /// The entries are read, and their icons are still to be found, which may be on a file system that
    /// does not answer. A name waits for them only a moment, and most come within it.
    fn has_names(&self, at: usize, read: &Found) {
        let mut state = self.state();
        let held = &mut state.held[at];
        if held.found.as_ref().is_some_and(|found| found.entries == read.entries) {
            return;
        }
        let icons = held.found.as_ref().map(|found| found.icons.clone()).unwrap_or_default();
        held.names = Some((Instant::now() + GAP, Arc::new(Found { entries: read.entries.clone(), icons, is_cut: read.is_cut })));
        drop(state);
        self.changed.notify_one();
    }

    fn ends(&self, at: usize, found: Found) {
        let mut state = self.state();
        state.held[at].since = None;
        state.held[at].names = None;
        if state.held[at].found.as_deref() != Some(&found) {
            state.held[at].found = Some(Arc::new(found));
            state.is_new = true;
        }
        drop(state);
        self.changed.notify_one();
    }

    /// Sleeps until each of `which` was read once, at most for `time`.
    pub fn wait_for_the_first(&self, which: Range<usize>, time: Duration) {
        let is_unread = |state: &mut State| state.held[which.clone()].iter().any(|h| h.found.is_none());
        drop(self.changed.wait_timeout_while(self.state(), time, is_unread));
    }

    /// Sleeps until there is something new; then gives what every folder holds, and those that were
    /// found not to answer, each once.
    pub fn next(&self) -> (Vec<Option<Arc<Found>>>, Vec<&Path>) {
        let mut state = self.state();
        loop {
            let now = Instant::now();
            let mut late = Vec::new();
            let mut waits = Vec::new();
            let mut is_named = false;
            for (held, place) in state.held.iter_mut().zip(&self.places) {
                if let Some((_, names)) = held.names.take_if(|(from, _)| *from <= now) {
                    held.found = Some(names);
                    is_named = true;
                }
                waits.extend(held.names.as_ref().map(|(from, _)| *from - now));
                let Some(since) = held.since.filter(|_| !held.is_late) else { continue };
                match ANSWERS_IN.checked_sub(since.elapsed()) {
                    Some(left) => waits.push(left),
                    None => {
                        held.is_late = true;
                        late.push(place.entries.as_path());
                    }
                }
            }
            if state.is_new || is_named || !late.is_empty() {
                state.is_new = false;
                return (state.held.iter().map(|h| h.found.clone()).collect(), late);
            }
            state = match waits.into_iter().min() {
                Some(left) => self.changed.wait_timeout(state, left).unwrap_or_else(PoisonError::into_inner).0,
                None => self.changed.wait(state).unwrap_or_else(PoisonError::into_inner),
            };
        }
    }

    /// A folder's thread.
    fn follow(&self, at: usize) -> ! {
        let place = &self.places[at];
        let mut share = Share::of(self.places.len() + 1);
        loop {
            self.begins(at);
            let mut pass = Pass::new(&self.languages);
            pass.read(&place.entries, "", 0);
            let churn = pass.found.entries.iter().find(|(id, _)| id == "churn").map(|(_, s)| format!("{s:?}"));
            trace(format_args!("{at} listed {} {} looked {} cut {}", pass.found.entries.len(), churn.as_deref().unwrap_or("-").chars().take(40).collect::<String>(), pass.looked, pass.found.is_cut));
            self.has_names(at, &pass.found);
            pass.find_icons(&place.icons);
            let Pass { watches, found, .. } = pass;
            self.ends(at, found);
            let due = self.due(if watches.is_short { AGAIN_WITH_NO_WATCH.min(self.again) } else { self.again });
            share.count();
            trace(format_args!("{at} done, rest owed {:?} short {}", share.until.saturating_duration_since(Instant::now()), watches.is_short));
            loop {
                watches.sleep(due);
                // All that comes meanwhile is looked at together, and read in the pass that follows,
                // which sets its watches before it reads.
                share.rest();
                // The time is looked at whatever comes: news that is none cannot put it off.
                let news = watches.is_news();
                trace(format_args!("{at} woke, news {news}"));
                if news || Instant::now() >= due {
                    break;
                }
            }
        }
    }

    /// The next of the moments that are `every` seconds apart: the same for all folders, so that
    /// a machine at rest is woken once for them all.
    fn due(&self, every: u64) -> Instant {
        self.start + Duration::from_secs((self.start.elapsed().as_secs() / every + 1) * every)
    }
}

/// One reading of a folder and of the folders in it, each watched before it is read.
struct Pass<'a> {
    languages: &'a Languages,
    watches: Watches,
    found: Found,
    /// The ids that an entry of the folder has: of two with one id, the first is the app's, whole.
    ids: HashSet<String>,
    files: usize,
    bytes: usize,
    looked: usize,
    buffer: Vec<u8>,
}

impl Pass<'_> {
    fn new(languages: &Languages) -> Pass<'_> {
        Pass { languages, watches: Watches::new(), found: Found::default(), ids: HashSet::new(), files: 0, bytes: 0, looked: 0, buffer: Vec::new() }
    }

    /// `prefix`: what an id begins with in a folder of a folder (`kde-` for `kde/x.desktop`).
    fn read(&mut self, folder: &Path, prefix: &str, depth: usize) {
        if depth == 0 {
            self.watches.add(folder, &Awaited::Entries);
        } else {
            self.watches.watch(folder, Awaited::Entries);
        }
        let listing = names_in(folder);
        self.found.is_cut |= listing.is_cut;
        self.watches.is_short |= listing.is_short;
        for (name, is_folder) in listing.names {
            self.looked += 1;
            if self.looked > MAX_LOOKED || self.files >= MAX_FILES || self.bytes >= MAX_FOLDER {
                self.found.is_cut = true;
                return;
            }
            // A name that is not UTF-8 is no window's id.
            let Some(name) = name.to_str() else { continue };
            let path = folder.join(name);
            if is_folder {
                if depth < MAX_DEPTH {
                    self.files += 1;
                    self.read(&path, &format!("{prefix}{name}-"), depth + 1);
                }
                continue;
            }
            let Some(id) = name.strip_suffix(".desktop").map(|id| format!("{prefix}{id}")).filter(|id| is_id(id)) else { continue };
            self.files += 1;
            let most = MAX_FILE.min(MAX_FOLDER - self.bytes);
            let is_read = read_file(&path, most, &mut self.buffer);
            // All that was read, whatever comes of it.
            self.bytes += self.buffer.len();
            if !is_read {
                continue;
            }
            // Cut where the folder's allowance ends, it could say something else than it does.
            if self.buffer.len() > most && most < MAX_FILE {
                self.found.is_cut = true;
                return;
            }
            if let Some(said) = entry::parse(whole_lines(&self.buffer, most), self.languages)
                && self.ids.insert(id.clone())
            {
                self.found.entries.push((id, said));
            }
        }
    }

    /// Finds the file of each app's icon. The themes are listed whole, once: asking for each app in
    /// each size would be many more calls.
    fn find_icons(&mut self, sources: &Sources) {
        let mut wanted: Vec<(String, String)> = self.found.entries.iter()
            .filter_map(|(id, said)| if let Said::App(entry) = said { Some((id.clone(), entry.icon.clone()?)) } else { None })
            .collect();
        if sources.are_by_id {
            wanted.retain(|(id, icon)| icons::is_by_id(icon, id));
        }
        if sources.takes_a_path {
            wanted.retain(|(id, icon)| {
                let is_path = icon.starts_with('/');
                if let Some(icon) = Some(icon).filter(|_| is_path).and_then(|path| icons::at(path)) {
                    self.found.icons.insert(id.clone(), icon);
                }
                !is_path
            });
        }
        for theme in &sources.themes {
            if wanted.is_empty() {
                return;
            }
            let theme = self.theme(theme);
            wanted.retain(|(id, name)| match theme.find(name) {
                Some(icon) => {
                    self.found.icons.insert(id.clone(), icon);
                    false
                }
                None => true,
            });
        }
    }

    /// What a theme has for apps: `<size>/apps/<name>.svg` or `.png`.
    fn theme(&mut self, folder: &Path) -> Theme {
        let mut theme = Theme::default();
        self.watches.add(folder, &Awaited::Icons);
        for (size, _) in self.icons_in(folder).names {
            let Some(side) = size.to_str().and_then(icons::side) else { continue };
            let size = folder.join(size);
            self.watches.watch(&size, Awaited::Icons);
            let apps = size.join("apps");
            self.watches.watch(&apps, Awaited::Icons);
            for (file, _) in self.icons_in(&apps).names {
                if let Some(file) = file.to_str() {
                    theme.put(side, &apps, file);
                }
            }
        }
        theme
    }

    /// The names of a folder of icons, no more than are left to be looked at.
    fn icons_in(&mut self, folder: &Path) -> Listing {
        let mut listing = names_in(folder);
        let left = MAX_LOOKED - self.looked.min(MAX_LOOKED);
        self.found.is_cut |= listing.is_cut || listing.names.len() > left;
        self.watches.is_short |= listing.is_short;
        listing.names.truncate(left);
        self.looked += listing.names.len();
        listing
    }
}

#[derive(Default)]
pub struct Listing {
    /// Sorted, so that two passes over the same files say the same; with whether it is a folder,
    /// and not a link to one, which could lead back here.
    pub names: Vec<(OsString, bool)>,
    /// There are more than are looked at.
    is_cut: bool,
    /// It is there and could not be read, or not to its end.
    is_short: bool,
}

pub fn names_in(folder: &Path) -> Listing {
    let mut listing = Listing::default();
    let all = match std::fs::read_dir(folder) {
        Ok(all) => all,
        Err(e) => {
            use std::io::ErrorKind::{NotADirectory, NotFound};
            listing.is_short = !matches!(e.kind(), NotFound | NotADirectory);
            return listing;
        }
    };
    for one in all {
        if listing.names.len() == MAX_LOOKED {
            listing.is_cut = true;
            break;
        }
        match one {
            Ok(one) => listing.names.push((one.file_name(), one.file_type().is_ok_and(|t| t.is_dir()))),
            Err(_) => {
                listing.is_short = true;
                break;
            }
        }
    }
    listing.names.sort();
    listing
}

/// Reads a regular file, one byte past `most` at the most: that byte says that there is more. What
/// it is, is read before it is opened: a pipe or a device is never opened, as opening one can
/// already do something, or wait. A link is followed: Flatpak's exports are links.
pub fn read_file(path: &Path, most: usize, buffer: &mut Vec<u8>) -> bool {
    buffer.clear();
    let Ok(found) = open(path, OFlags::PATH | OFlags::CLOEXEC, Mode::empty()) else { return false };
    if !fstat(&found).is_ok_and(|s| FileType::from_raw_mode(s.st_mode) == FileType::RegularFile) {
        return false;
    }
    // The same object, by its descriptor.
    let same = format!("/proc/self/fd/{}", found.as_raw_fd());
    let Ok(file) = open(same, OFlags::RDONLY | OFlags::NONBLOCK | OFlags::NOCTTY | OFlags::CLOEXEC, Mode::empty()) else { return false };
    File::from(file).take(most as u64 + 1).read_to_end(buffer).is_ok()
}

/// What was read of a file: all of it, or the whole lines of its first `most` bytes.
fn whole_lines(bytes: &[u8], most: usize) -> &[u8] {
    match bytes.get(..most) {
        Some(first) if bytes.len() > most => &first[..first.iter().rposition(|b| *b == b'\n').unwrap_or(0)],
        _ => bytes,
    }
}

/// What is awaited in a watched folder.
#[derive(Clone, Debug, PartialEq)]
enum Awaited {
    /// Its entries, and the folders in it.
    Entries,
    /// Its icons, and the folders in it.
    Icons,
    /// A folder of this name, which is not there.
    Folder(OsString),
}

/// The watches of a folder and of the folders in it, for one pass and the wait after it.
struct Watches {
    inotify: Option<OwnedFd>,
    awaited: HashMap<i32, Vec<Awaited>>,
    /// Something that is there could not be watched, or not be read.
    is_short: bool,
}

impl Watches {
    fn new() -> Watches {
        let inotify = inotify::init(CreateFlags::CLOEXEC | CreateFlags::NONBLOCK).ok();
        Watches { is_short: inotify.is_none(), inotify, awaited: HashMap::new() }
    }

    /// Watches a folder for `what`; one that is not there is awaited at its nearest parent.
    fn add(&mut self, folder: &Path, what: &Awaited) {
        // Again where it came while its parent was being watched.
        for _ in 0..8 {
            if self.watch(folder, what.clone()) {
                return;
            }
            let mut missing = folder;
            loop {
                let (Some(parent), Some(name)) = (missing.parent(), missing.file_name()) else {
                    // A path whose parents end (`none/../x`): nowhere to await it.
                    self.is_short = true;
                    return;
                };
                if self.watch(parent, Awaited::Folder(name.to_owned())) {
                    break;
                }
                missing = parent;
            }
            if !missing.is_dir() {
                return;
            }
        }
        // There, and not to be watched.
        self.is_short = true;
    }

    fn watch(&mut self, folder: &Path, awaited: Awaited) -> bool {
        // One mask for all: two paths may be one folder, whose watch the later mask replaces.
        const MASK: WatchFlags = WatchFlags::ONLYDIR
            .union(WatchFlags::ATTRIB)
            .union(WatchFlags::CLOSE_WRITE)
            .union(WatchFlags::CREATE)
            .union(WatchFlags::DELETE)
            .union(WatchFlags::MOVED_FROM)
            .union(WatchFlags::MOVED_TO)
            .union(WatchFlags::DELETE_SELF)
            .union(WatchFlags::MOVE_SELF);
        let Some(inotify) = &self.inotify else { return false };
        match inotify::add_watch(inotify, folder, MASK) {
            Ok(watch) => {
                self.awaited.entry(watch).or_default().push(awaited);
                true
            }
            Err(e) => {
                self.is_short |= !matches!(e, Errno::NOENT | Errno::NOTDIR);
                false
            }
        }
    }

    /// Whether what happened in a folder can change a name.
    fn can_change_a_name(&self, watch: i32, what: ReadFlags, name: Option<&[u8]>) -> bool {
        // The folder itself went, or more happened than was kept.
        if what.intersects(ReadFlags::IGNORED | ReadFlags::DELETE_SELF | ReadFlags::MOVE_SELF | ReadFlags::QUEUE_OVERFLOW | ReadFlags::UNMOUNT) {
            return true;
        }
        let name = name.unwrap_or_default();
        self.awaited.get(&watch).into_iter().flatten().any(|a| match a {
            Awaited::Entries => what.contains(ReadFlags::ISDIR) || name.ends_with(b".desktop") || name == LIST_OF_KINDS,
            Awaited::Icons => what.contains(ReadFlags::ISDIR) || name.ends_with(b".svg") || name.ends_with(b".png"),
            Awaited::Folder(folder) => OsStr::from_bytes(name) == folder,
        })
    }

    /// Sleeps until something happens, or until `due`.
    fn sleep(&self, due: Instant) {
        let left = due.saturating_duration_since(Instant::now());
        let Some(inotify) = &self.inotify else { return std::thread::sleep(left) };
        let left = Timespec { tv_sec: left.as_secs() as i64, tv_nsec: left.subsec_nanos().into() };
        let _ = poll(&mut [PollFd::new(inotify, PollFlags::IN)], Some(&left));
    }

    /// Whether anything that happened can change a name. What is left after MAX_EVENTS is looked at
    /// the next time.
    fn is_news(&self) -> bool {
        let Some(inotify) = &self.inotify else { return false };
        let mut buffer = [MaybeUninit::uninit(); 8192];
        let mut events = inotify::Reader::new(inotify, &mut buffer);
        let mut looked = 0;
        while looked < MAX_EVENTS || !events.is_buffer_empty() {
            looked += 1;
            match events.next() {
                Ok(e) if self.can_change_a_name(e.wd(), e.events(), e.file_name().map(|n| n.to_bytes())) => return true,
                Ok(_) | Err(Errno::INTR) => {}
                Err(Errno::AGAIN) => return false,
                // They cannot be read: as if there had been some.
                Err(_) => return true,
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_is_cut_only_where_there_is_more() {
        assert_eq!(whole_lines(b"a\nb", 3), b"a\nb", "all of it, its last line too");
        assert_eq!(whole_lines(b"a\nbc", 3), b"a");
        assert_eq!(whole_lines(b"abcd", 3), b"", "no whole line");
        assert_eq!(whole_lines(b"", 3), b"");
    }

    #[test]
    fn a_folder_nowhere_to_be_awaited_is_read_by_the_clock() {
        let is_short = |path: &str| {
            let mut watches = Watches::new();
            watches.add(Path::new(path), &Awaited::Entries);
            watches.is_short
        };
        assert!(!is_short("/none of this name/x/applications"), "awaited in /");
        assert!(is_short("/none of this name/../x/applications"));
        assert!(!is_short("/dev/null/applications"), "a file where a folder is awaited");
    }

    #[test]
    fn every_folder_is_read_again_at_the_same_moments() {
        let folders = Folders::new(Vec::new(), Languages::default(), AGAIN);
        let from_the_start = |every| folders.due(every).duration_since(folders.start).as_secs();
        assert_eq!((from_the_start(300), from_the_start(60)), (300, 60));
    }

    #[test]
    fn a_thread_rests_ten_times_what_it_did_by_all_the_threads() {
        let mut share = Share::of(3);
        let t = Instant::now();
        while Share::used() - share.counted < Duration::from_millis(10) {
            std::hint::spin_loop();
        }
        share.count();
        let rest = share.until.saturating_duration_since(Instant::now());
        assert!(rest > Duration::from_millis(290), "{rest:?} after {:?}", t.elapsed());
        // Time in which nothing was done counts for the rest.
        std::thread::sleep(rest);
        share.count();
        assert!(share.until.saturating_duration_since(Instant::now()) < Duration::from_millis(100));
    }
}
