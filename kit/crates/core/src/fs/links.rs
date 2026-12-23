//! Which links of an open folder lead to a folder inside another one (packages/fs/README.md), for an
//! app that shows a folder and offers to go on through a link only where that stays in the person's
//! home.
//!
//! An answer is a place, never the right to it: nothing is opened for whoever asks, and the real
//! place is given as names, to be opened from the outer folder down without following a link.
//!
//! - Linux: the way is walked here, name by name from the system's root down, and each entry is
//!   pinned with `O_PATH`, which follows no link and runs nothing's own open. A link is read and its
//!   text walked in its place. So nothing outside the outer folder is looked at but the folders
//!   above it: a link to a disk elsewhere never touches that disk.
//! - Elsewhere: every answer is [`LinkTarget::Unknown`].
//!
//! A disk that has stopped answering holds whoever asks it, for good. So the asking is done by a
//! thread of its own, and one that has not answered for a name in two seconds is left to its mount.
//! Until it comes back, nobody else asks that mount, and what leads into it is `Unknown` at once. One
//! call asks at a time, so there is never more than one such thread a mount.
//!
//! It blocks: two seconds at most for each mount that does not answer, and while another call asks.

use std::ffi::OsString;
use std::os::fd::OwnedFd;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

/// Where an entry leads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LinkTarget {
    /// A link to a folder inside the outer one, or to that one itself, which this process may list.
    /// Its real place: the names from the outer folder down, none of them a link's.
    Folder(Vec<OsString>),
    /// Anything else: a link to a file or to a folder outside, one that is broken or goes in a
    /// circle, or an entry that is no link.
    Other,
    /// There is no entry of that name in the folder.
    Missing,
    /// It could not be told: no right to look or to list, a disk that did not answer in time, or a
    /// call that was canceled.
    Unknown,
    /// The name is not a single entry's: refused before any call.
    InvalidName,
}

/// Where each of the entries `names` of `directory` leads, in their order. `within` is the outer
/// folder, which `directory` is inside of (every answer is `Unknown` otherwise). After `canceled` is
/// set, the names not looked at yet are `Unknown`.
///
/// It takes the folders for its own: a thread left to a disk that does not answer keeps them.
pub fn linked_folders(directory: OwnedFd, names: Vec<OsString>, within: OwnedFd, canceled: Arc<AtomicBool>) -> Vec<LinkTarget> {
    #[cfg(target_os = "linux")]
    return sys::linked_folders(sys::Ask { directory, names, within, canceled, before: Box::new(|_| ()) });
    #[cfg(not(target_os = "linux"))]
    {
        drop((directory, within, canceled));
        vec![LinkTarget::Unknown; names.len()]
    }
}

#[cfg(target_os = "linux")]
mod sys {
    use super::LinkTarget;
    use std::ffi::{CStr, CString, OsStr, OsString};
    use std::io;
    use std::os::fd::{AsFd, AsRawFd, BorrowedFd, FromRawFd, OwnedFd};
    use std::os::unix::ffi::OsStrExt;
    use std::path::{Path, PathBuf};
    use std::rc::Rc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Mutex, MutexGuard, PoisonError, mpsc};
    use std::time::Duration;

    /// How long a name's answer is waited for.
    pub const ANSWER_TIME: Duration = Duration::from_secs(2);

    /// How many links one way may go through, as the kernel's own.
    pub const MAX_LINKS: usize = 40;

    /// Held by the call that asks.
    static TURN: Mutex<()> = Mutex::new(());

    /// The mounts that a thread was left to, each by the path it is mounted at.
    static STUCK: Mutex<Vec<Arc<Path>>> = Mutex::new(Vec::new());

    fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
        mutex.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub struct Ask {
        pub directory: OwnedFd,
        pub names: Vec<OsString>,
        pub within: OwnedFd,
        pub canceled: Arc<AtomicBool>,
        /// Runs before a mount is asked for anything, with its path: where the checks hold a thread.
        pub before: Box<dyn Fn(&Path) + Send + Sync>,
    }

    pub fn linked_folders(ask: Ask) -> Vec<LinkTarget> {
        let ask = Arc::new(ask);
        let count = ask.names.len();
        let mut targets = Vec::with_capacity(count);
        let _turn = lock(&TURN);
        while targets.len() < count && !ask.canceled.load(Ordering::Relaxed) {
            let (look, first) = (Arc::new(Look::default()), targets.len());
            let (tx, rx) = mpsc::channel();
            let begun = std::thread::Builder::new().name("kit-links".into()).spawn({
                let (ask, look) = (Arc::clone(&ask), Arc::clone(&look));
                move || look.run(&ask, first, &tx)
            });
            if begun.is_err() {
                break;
            }
            while let Ok(target) = rx.recv_timeout(ANSWER_TIME) {
                targets.push(target);
            }
            look.leave();
            // The name it did not come back from. The next look begins after it.
            if targets.len() < count {
                targets.push(LinkTarget::Unknown);
            }
        }
        targets.resize(count, LinkTarget::Unknown);
        targets
    }

    /// One thread's asking.
    #[derive(Default)]
    struct Look(Mutex<At>);

    #[derive(Default)]
    struct At {
        /// The mount it asks; none before the first and after the last.
        mount: Option<Arc<Path>>,
        /// Nobody waits for it any more, and `mount` is in [`STUCK`].
        is_left: bool,
    }

    /// Ends the asking, on every way out of its thread.
    struct End<'a>(&'a Look);

    impl Drop for End<'_> {
        fn drop(&mut self) {
            let mut at = lock(&self.0.0);
            let mount = at.mount.take();
            if at.is_left {
                lock(&STUCK).retain(|m| Some(m) != mount.as_ref());
            }
        }
    }

    impl Look {
        fn run(&self, ask: &Ask, first: usize, targets: &mpsc::Sender<LinkTarget>) {
            let _end = End(self);
            let start = Start::find(ask, self);
            for name in &ask.names[first..] {
                if ask.canceled.load(Ordering::Relaxed) {
                    return;
                }
                let target = match (crate::fs::entry_name(name), &start) {
                    (None, _) => LinkTarget::InvalidName,
                    (_, Err(_)) => LinkTarget::Unknown,
                    (Some(name), Ok(start)) => start.follow(&name).map_or_else(|why| why, LinkTarget::Folder),
                };
                if targets.send(target).is_err() {
                    return;
                }
            }
        }

        /// Gives the thread up. If it has not ended, its mount is asked by nobody until it does.
        fn leave(&self) {
            let mut at = lock(&self.0);
            if let Some(mount) = at.mount.clone() {
                at.is_left = true;
                lock(&STUCK).push(mount);
            }
        }

        /// Before each question to `mount`: refused where a thread was left to it, or if this one was
        /// left, so that it asks nothing more.
        fn turn_to(&self, ask: &Ask, mount: &Arc<Path>) -> io::Result<()> {
            let mut at = lock(&self.0);
            if at.is_left || lock(&STUCK).contains(mount) {
                return Err(io::ErrorKind::TimedOut.into());
            }
            at.mount = Some(Arc::clone(mount));
            drop(at);
            (ask.before)(mount);
            Ok(())
        }
    }

    /// A folder on the way, pinned.
    struct Folder {
        fd: OwnedFd,
        /// Its device and its number there.
        id: (libc::dev_t, libc::ino_t),
        path: PathBuf,
        /// The path of its mount.
        mount: Arc<Path>,
    }

    enum Entry {
        Folder(Folder),
        /// With its text.
        Link(Vec<u8>),
        Other,
    }

    /// Where the ways of a call's names begin.
    struct Start<'a> {
        ask: &'a Ask,
        look: &'a Look,
        /// The real path of `within`.
        home: PathBuf,
        /// The folders from the root down to `directory`.
        way: Vec<Rc<Folder>>,
    }

    impl<'a> Start<'a> {
        fn find(ask: &'a Ask, look: &'a Look) -> io::Result<Start<'a>> {
            let (home, directory) = (path_of(&ask.within)?, path_of(&ask.directory)?);
            if !directory.starts_with(&home) {
                return Err(io::ErrorKind::NotFound.into());
            }
            let mount: Arc<Path> = Path::new("/").into();
            look.turn_to(ask, &mount)?;
            // SAFETY: the path is NUL-terminated.
            let root = owned(unsafe { libc::open(c"/".as_ptr(), libc::O_PATH | libc::O_DIRECTORY | libc::O_CLOEXEC) })?;
            let root = Folder { id: id(&stat(root.as_fd())?), fd: root, path: "/".into(), mount };
            let mut start = Start { ask, look, home, way: vec![Rc::new(root)] };
            for name in directory.iter().skip(1) {
                let Entry::Folder(folder) = start.entry(start.last(), &CString::new(name.as_bytes())?)? else {
                    return Err(io::ErrorKind::NotFound.into());
                };
                start.way.push(Rc::new(folder));
            }
            // A path can have come to lead to another folder since, or be under a later mount.
            for (fd, folder) in [(&ask.within, &*start.way[start.home.iter().count() - 1]), (&ask.directory, start.last())] {
                look.turn_to(ask, &folder.mount)?;
                if id(&stat(fd.as_fd())?) != folder.id {
                    return Err(io::ErrorKind::NotFound.into());
                }
            }
            Ok(start)
        }

        fn last(&self) -> &Folder {
            &self.way[self.way.len() - 1]
        }

        /// What `name` is in `folder`. Another mount at that name is entered only on the way to
        /// `within` or inside it; elsewhere it is `Other`.
        fn entry(&self, folder: &Folder, name: &CStr) -> io::Result<Entry> {
            let path = folder.path.join(OsStr::from_bytes(name.to_bytes()));
            let is_outside = !path.starts_with(&self.home) && !self.home.starts_with(&path);
            let mut mount = Arc::clone(&folder.mount);
            self.look.turn_to(self.ask, &mount)?;
            let fd = match pin(folder.fd.as_fd(), name, libc::RESOLVE_NO_XDEV) {
                Err(e) if e.raw_os_error() == Some(libc::EXDEV) => {
                    if is_outside {
                        return Ok(Entry::Other);
                    }
                    mount = path.as_path().into();
                    self.look.turn_to(self.ask, &mount)?;
                    pin(folder.fd.as_fd(), name, 0)?
                }
                fd => fd?,
            };
            let stat = stat(fd.as_fd())?;
            Ok(match stat.st_mode & libc::S_IFMT {
                libc::S_IFLNK => Entry::Link(read_link(fd.as_fd())?),
                libc::S_IFDIR if !is_outside => Entry::Folder(Folder { fd, id: id(&stat), path, mount }),
                _ => Entry::Other,
            })
        }

        /// The place that the link `name` of `directory` leads to, or why it is none.
        fn follow(&self, name: &CStr) -> Result<Vec<OsString>, LinkTarget> {
            let mut text = match self.entry(self.last(), name) {
                Ok(Entry::Link(text)) => text,
                Ok(_) => return Err(LinkTarget::Other),
                Err(e) if e.raw_os_error() == Some(libc::ENOENT) => return Err(LinkTarget::Missing),
                Err(_) => return Err(LinkTarget::Unknown),
            };
            let mut way = self.way.clone();
            // The names still to walk, the next one last.
            let mut left: Vec<Vec<u8>> = Vec::new();
            for _ in 0..MAX_LINKS {
                if text.starts_with(b"/") {
                    way.truncate(1);
                }
                left.extend(text.split(|b| *b == b'/').rev().map(<[u8]>::to_vec));
                match self.walk(&mut way, &mut left)? {
                    Some(next) => text = next,
                    None => return self.place(&way[way.len() - 1]),
                }
            }
            Err(LinkTarget::Other)
        }

        /// Walks the names `left` from the end of `way`, up to the first link, whose text it gives.
        fn walk(&self, way: &mut Vec<Rc<Folder>>, left: &mut Vec<Vec<u8>>) -> Result<Option<Vec<u8>>, LinkTarget> {
            while let Some(name) = left.pop() {
                match name.as_slice() {
                    b"" | b"." => {}
                    // The root is its own parent.
                    b".." => way.truncate((way.len() - 1).max(1)),
                    _ => {
                        let name = CString::new(name).map_err(|_| LinkTarget::Other)?;
                        match self.entry(&way[way.len() - 1], &name).map_err(classify)? {
                            Entry::Folder(folder) => way.push(Rc::new(folder)),
                            Entry::Link(text) => return Ok(Some(text)),
                            Entry::Other => return Err(LinkTarget::Other),
                        }
                    }
                }
            }
            Ok(None)
        }

        /// The names of `folder` from `within` down, if it is inside and may be listed.
        fn place(&self, folder: &Folder) -> Result<Vec<OsString>, LinkTarget> {
            let names = folder.path.strip_prefix(&self.home).map_err(|_| LinkTarget::Other)?;
            self.look.turn_to(self.ask, &folder.mount).map_err(classify)?;
            // SAFETY: the name is NUL-terminated, and the descriptor is open through the call.
            let listed = unsafe { libc::openat(folder.fd.as_raw_fd(), c".".as_ptr(), libc::O_RDONLY | libc::O_DIRECTORY | libc::O_CLOEXEC) };
            owned(listed).map_err(classify)?;
            Ok(names.iter().map(OsStr::to_owned).collect())
        }
    }

    /// What a system error on the way of a link means.
    fn classify(e: io::Error) -> LinkTarget {
        match e.raw_os_error() {
            // Broken: nothing is there, or the text is no path the system takes.
            Some(libc::ENOENT | libc::ENOTDIR | libc::ENAMETOOLONG) => LinkTarget::Other,
            _ => LinkTarget::Unknown,
        }
    }

    /// The real path of an open folder. The kernel knows it, and asks no disk. A folder that was
    /// removed has one that leads nowhere.
    fn path_of(folder: &OwnedFd) -> io::Result<PathBuf> {
        let path = std::fs::read_link(format!("/proc/self/fd/{}", folder.as_raw_fd()))?;
        if path.is_absolute() { Ok(path) } else { Err(io::ErrorKind::NotFound.into()) }
    }

    /// Pins the entry `name` of `folder`, a link as itself.
    fn pin(folder: BorrowedFd<'_>, name: &CStr, resolve: u64) -> io::Result<OwnedFd> {
        // SAFETY: a struct of three numbers, for which 0 is a value.
        let mut how: libc::open_how = unsafe { std::mem::zeroed() };
        how.flags = (libc::O_PATH | libc::O_NOFOLLOW | libc::O_CLOEXEC) as u64;
        how.resolve = resolve;
        // SAFETY: the name is NUL-terminated, and `how` and its size are what openat2 reads; both live
        // through the call.
        let fd = unsafe { libc::syscall(libc::SYS_openat2, folder.as_raw_fd(), name.as_ptr(), &raw const how, size_of_val(&how)) };
        owned(fd as libc::c_int)
    }

    /// The descriptor a call has just returned, or its error.
    fn owned(fd: libc::c_int) -> io::Result<OwnedFd> {
        if fd < 0 {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: the caller has just been given it, and nothing else holds it.
        Ok(unsafe { OwnedFd::from_raw_fd(fd) })
    }

    fn stat(fd: BorrowedFd<'_>) -> io::Result<libc::stat> {
        let mut stat = std::mem::MaybeUninit::<libc::stat>::uninit();
        // SAFETY: `fstat` writes one `stat` to the pointer, or fails.
        if unsafe { libc::fstat(fd.as_raw_fd(), stat.as_mut_ptr()) } != 0 {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: the call succeeded, so it is filled.
        Ok(unsafe { stat.assume_init() })
    }

    fn id(stat: &libc::stat) -> (libc::dev_t, libc::ino_t) {
        (stat.st_dev, stat.st_ino)
    }

    /// The text of a pinned link.
    fn read_link(link: BorrowedFd<'_>) -> io::Result<Vec<u8>> {
        // No link's text is longer than a path may be.
        let mut text = vec![0u8; libc::PATH_MAX as usize];
        // SAFETY: the empty path means the link itself, and the call writes at most the buffer's length.
        let n = unsafe { libc::readlinkat(link.as_raw_fd(), c"".as_ptr(), text.as_mut_ptr().cast(), text.len()) };
        if n < 0 {
            return Err(io::Error::last_os_error());
        }
        text.truncate(n as usize);
        Ok(text)
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::sys::{ANSWER_TIME, Ask, MAX_LINKS};
    use super::*;
    use crate::fs::tests::Scratch;
    use std::ffi::OsStr;
    use std::fs::{self, File, Permissions};
    use std::os::unix::ffi::OsStrExt;
    use std::os::unix::fs::{PermissionsExt, symlink};
    use std::path::{Path, PathBuf};
    use std::sync::{Mutex, PoisonError, mpsc};
    use std::time::{Duration, Instant};

    /// Held by a check that measures how long a mount is waited for. Calls take turns, so two such
    /// checks at once would measure each other's wait.
    static MEASURED: Mutex<()> = Mutex::new(());

    fn open(path: &Path) -> OwnedFd {
        File::open(path).expect("the folder opens").into()
    }

    fn folder(path: &str) -> LinkTarget {
        LinkTarget::Folder(Path::new(path).iter().map(OsString::from).collect())
    }

    /// The question about `names` of `directory`; `before` runs before a mount is asked anything.
    fn ask(directory: &Path, within: &Path, names: &[&str], before: impl Fn(&Path) + Send + Sync + 'static) -> Ask {
        let names = names.iter().map(OsString::from).collect();
        Ask { directory: open(directory), names, within: open(within), canceled: Arc::default(), before: Box::new(before) }
    }

    fn look(directory: &Path, within: &Path, names: &[&str]) -> Vec<LinkTarget> {
        sys::linked_folders(ask(directory, within, names, |_| ()))
    }

    /// A person's home, with folders beside it.
    struct Home {
        _scratch: Scratch,
        path: PathBuf,
    }

    impl Home {
        fn new(parent: &Path) -> Home {
            let scratch = Scratch::within(parent, "links");
            let path = scratch.path(b"homes/person");
            for name in ["Work/Maps/Old", "Shown", "../another"] {
                fs::create_dir_all(path.join(name)).unwrap();
            }
            fs::write(path.join("Work/plan.txt"), "a plan").unwrap();
            Home { _scratch: scratch, path }
        }

        fn link(&self, name: &str, to: impl AsRef<Path>) {
            symlink(to, self.path.join("Shown").join(name)).unwrap();
        }

        fn look(&self, names: &[&str]) -> Vec<LinkTarget> {
            look(&self.path.join("Shown"), &self.path, names)
        }

        /// Makes each link in the folder `Shown`, asks for all in one call, and compares.
        fn check(&self, links: &[(&str, &str, LinkTarget)]) {
            for (name, to, _) in links {
                self.link(name, to);
            }
            let names: Vec<&str> = links.iter().map(|l| l.0).collect();
            for ((name, to, wanted), seen) in links.iter().zip(self.look(&names)) {
                assert_eq!(seen, *wanted, "{name} -> {to}, in {}", self.path.display());
            }
        }
    }

    /// The temporary folder, and the memory file system.
    fn homes() -> [Home; 2] {
        [Home::new(&std::env::temp_dir()), Home::new(Path::new("/dev/shm"))]
    }

    #[test]
    fn a_link_to_a_folder_inside_gives_its_real_place() {
        for home in homes() {
            symlink(home.path.join("Work/Maps"), home.path.join("Work/third")).unwrap();
            home.check(&[
                ("relative", "../Work/Maps", folder("Work/Maps")),
                ("absolute", home.path.join("Work/Maps").to_str().unwrap(), folder("Work/Maps")),
                ("untidy", ".././/Work/./Maps/../Maps//", folder("Work/Maps")),
                ("out and back", "../../../homes/person/Work", folder("Work")),
                ("home", "..", folder("")),
                ("itself", ".", folder("Shown")),
                ("first of a chain", "second", folder("Work/Maps/Old")),
                ("second", "../Work/third/Old", folder("Work/Maps/Old")),
            ]);
        }
    }

    #[test]
    fn a_link_to_anything_else_gives_none() {
        for home in homes() {
            home.check(&[
                ("file", "../Work/plan.txt", LinkTarget::Other),
                ("through a file", "../Work/plan.txt/../Maps", LinkTarget::Other),
                ("broken", "../Work/None", LinkTarget::Other),
                ("broken on the way", "../None/Maps", LinkTarget::Other),
                ("circle", "circle", LinkTarget::Other),
                ("circle of two", "circle of two again", LinkTarget::Other),
                ("circle of two again", "circle of two", LinkTarget::Other),
                ("a longer and longer way", "a longer and longer way/x", LinkTarget::Other),
                ("beside home", "../../another", LinkTarget::Other),
                // It comes back, but a folder outside would have to be looked into.
                ("through one beside home", "../../another/../person/Work", LinkTarget::Other),
                ("above home", "../..", LinkTarget::Other),
                ("the system", "/usr/share", LinkTarget::Other),
                ("the root", "/", LinkTarget::Other),
                ("above the root", &"../".repeat(60), LinkTarget::Other),
            ]);
            let names = ["../Work", "", "..", "none", "Shown", "a\0"];
            let wanted = [LinkTarget::InvalidName, LinkTarget::InvalidName, LinkTarget::InvalidName, LinkTarget::Missing, LinkTarget::Missing, LinkTarget::InvalidName];
            assert_eq!(home.look(&names), wanted);
            // The entries of the home itself: a folder and none of them a link.
            assert_eq!(look(&home.path, &home.path, &["Work", "Shown"]), [LinkTarget::Other, LinkTarget::Other]);
        }
    }

    #[test]
    fn a_link_that_goes_through_one_above_home_is_followed() {
        for home in homes() {
            let homes = home.path.parent().unwrap();
            let alias = homes.with_file_name("alias");
            symlink("homes", &alias).unwrap();
            home.check(&[
                ("by the other name", alias.join("person/Work").to_str().unwrap(), folder("Work")),
                ("beside, by the other name", alias.join("another").to_str().unwrap(), LinkTarget::Other),
            ]);
            // Opened by the other name, it is the same folder.
            assert_eq!(look(&alias.join("person/Shown"), &alias.join("person"), &["by the other name"]), [folder("Work")]);
        }
    }

    #[test]
    fn a_name_that_is_not_text_is_kept_exactly() {
        for home in homes() {
            let (link, target) = (OsStr::from_bytes(b"link \xff\n"), OsStr::from_bytes(b"\xfe folder\n"));
            fs::create_dir(home.path.join(target)).unwrap();
            symlink(Path::new("..").join(target), home.path.join("Shown").join(link)).unwrap();
            let seen = linked_folders(open(&home.path.join("Shown")), vec![link.into()], open(&home.path), Arc::default());
            assert_eq!(seen, [LinkTarget::Folder(vec![target.into()])]);
        }
    }

    #[test]
    fn as_many_links_are_followed_as_the_kernel_does() {
        let [home, _] = homes();
        home.link("1", "../Work");
        for n in 2..=MAX_LINKS + 1 {
            home.link(&n.to_string(), (n - 1).to_string());
        }
        let (most, over) = (MAX_LINKS.to_string(), (MAX_LINKS + 1).to_string());
        let is_followed = |name: &str| fs::metadata(home.path.join("Shown").join(name)).is_ok();
        assert_eq!((is_followed(&most), is_followed(&over)), (true, false));
        assert_eq!(home.look(&[most.as_str(), over.as_str()]), [folder("Work"), LinkTarget::Other]);
    }

    /// Made-up links, in every folder and by the same names, so that a way often goes through several.
    /// Each is compared with where the system's own walk ends.
    #[test]
    fn the_answers_are_those_of_the_kernel() {
        let mut state = 0x2545_F491_4F6C_DD1D_u64;
        let mut pick = |n: usize| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state % n as u64) as usize
        };
        for home in homes() {
            let (mut folders, mut others) = (0, 0);
            for round in 0..40 {
                let root = home.path.join(round.to_string());
                let places = ["", "a", "a/b", "c"].map(|name| root.join(name));
                places.iter().for_each(|place| fs::create_dir_all(place).unwrap());
                fs::write(root.join("a/file"), "").unwrap();
                let parts = ["a", "a", "b", "c", "c", "..", "..", ".", "", "file", "none", "0", "1", "2", "3"];
                let mut links = Vec::new();
                for place in &places {
                    for name in ["0", "1", "2", "3"] {
                        let mut text = if pick(4) == 0 { root.clone().into_os_string() } else { OsString::from(".") };
                        for _ in 0..=pick(2) {
                            text.push("/");
                            text.push(parts[pick(parts.len())]);
                        }
                        symlink(&text, place.join(name)).unwrap();
                        links.push((place, name, text));
                    }
                }
                for (place, name, text) in links {
                    let end = place.join(name).canonicalize().ok().filter(|end| end.is_dir());
                    let wanted = match end.as_ref().and_then(|end| end.strip_prefix(&root).ok()) {
                        Some(end) => LinkTarget::Folder(end.iter().map(OsStr::to_owned).collect()),
                        None => LinkTarget::Other,
                    };
                    *if wanted == LinkTarget::Other { &mut others } else { &mut folders } += 1;
                    assert_eq!(look(place, &root, &[name]), [wanted], "round {round}: {name} -> {text:?}");
                }
            }
            assert!(folders > 100 && others > 100, "{folders} folders and {others} others");
        }
    }

    #[test]
    fn a_folder_that_may_not_be_entered_or_listed_is_not_known() {
        // SAFETY: it takes nothing and cannot fail.
        if unsafe { libc::geteuid() } == 0 {
            eprintln!("skipped: root may enter every folder");
            return;
        }
        for home in homes() {
            let maps = home.path.join("Work/Maps");
            home.link("through", "../Work/Maps/Old");
            home.link("to", "../Work/Maps");
            for (mode, through, to) in [
                (0o000, LinkTarget::Unknown, LinkTarget::Unknown),
                // It may be passed, not listed.
                (0o100, folder("Work/Maps/Old"), LinkTarget::Unknown),
                // Listed, and nothing in it reached.
                (0o400, LinkTarget::Unknown, LinkTarget::Unknown),
                (0o700, folder("Work/Maps/Old"), folder("Work/Maps")),
            ] {
                fs::set_permissions(&maps, Permissions::from_mode(mode)).unwrap();
                let seen = home.look(&["through", "to"]);
                fs::set_permissions(&maps, Permissions::from_mode(0o700)).unwrap();
                assert_eq!(seen, [through, to], "{mode:o}");
            }
        }
    }

    #[test]
    fn a_second_look_tells_what_is_there_by_then() {
        for home in homes() {
            home.link("link", "../Work/Maps");
            assert_eq!(home.look(&["link"]), [folder("Work/Maps")]);
            // Another folder on the way, by the same names.
            fs::rename(home.path.join("Work"), home.path.join("Before")).unwrap();
            symlink("Before", home.path.join("Work")).unwrap();
            assert_eq!(home.look(&["link"]), [folder("Before/Maps")]);
            fs::remove_file(home.path.join("Work")).unwrap();
            assert_eq!(home.look(&["link"]), [LinkTarget::Other]);
            let link = home.path.join("Shown/link");
            fs::remove_file(&link).unwrap();
            assert_eq!(home.look(&["link"]), [LinkTarget::Missing]);
            fs::create_dir(&link).unwrap();
            assert_eq!(home.look(&["link"]), [LinkTarget::Other]);
        }
    }

    #[test]
    fn a_folder_that_is_not_inside_has_no_answers() {
        for home in homes() {
            home.link("link", "../Work");
            let shown = open(&home.path.join("Shown"));
            let look = |directory: &OwnedFd| linked_folders(directory.try_clone().unwrap(), vec!["link".into()], open(&home.path), Arc::default());
            assert_eq!(look(&shown), [folder("Work")]);
            // It was moved inside, then out, then removed, and is open all the while.
            fs::rename(home.path.join("Shown"), home.path.join("Work/Moved")).unwrap();
            assert_eq!(look(&shown), [LinkTarget::Other]);
            fs::rename(home.path.join("Work/Moved"), home.path.join("../another/Shown")).unwrap();
            assert_eq!(look(&shown), [LinkTarget::Unknown]);
            fs::remove_dir_all(home.path.join("../another/Shown")).unwrap();
            assert_eq!(look(&shown), [LinkTarget::Unknown]);
        }
    }

    #[test]
    fn a_mount_outside_is_not_asked() {
        let [home, other] = homes();
        assert!(!home.path.starts_with("/dev"), "the temporary folder is not in /dev");
        home.link("away", other.path.join("Work"));
        home.link("inside", "../Work");
        let asked = Arc::new(Mutex::new(Vec::new()));
        let seen = Arc::clone(&asked);
        let ask = ask(&home.path.join("Shown"), &home.path, &["away", "inside"], move |mount| seen.lock().unwrap().push(mount.to_owned()));
        assert_eq!(sys::linked_folders(ask), [LinkTarget::Other, folder("Work")]);
        let asked = asked.lock().unwrap();
        assert!(!asked.is_empty() && asked.iter().all(|mount| !mount.starts_with("/dev")), "{asked:?}");
    }

    #[test]
    fn a_canceled_call_asks_no_more() {
        let [home, _] = homes();
        home.link("link", "../Work");
        let mut ask = ask(&home.path.join("Shown"), &home.path, &["link", "link", "link"], |_| ());
        // Canceled while the first is looked at.
        let canceled = Arc::clone(&ask.canceled);
        ask.before = Box::new(move |_| canceled.store(true, std::sync::atomic::Ordering::Relaxed));
        assert_eq!(sys::linked_folders(ask), [LinkTarget::Unknown, LinkTarget::Unknown, LinkTarget::Unknown]);
        assert_eq!(home.look(&["link"]), [folder("Work")]);
    }

    /// `/proc`, which no other check asks, stands for a disk that stops answering: whoever asks it is
    /// held until the check lets go. The outer folder is the root, so that it is inside.
    #[test]
    fn a_mount_that_does_not_answer_holds_one_thread_and_nothing_else() {
        let _alone = MEASURED.lock().unwrap_or_else(PoisonError::into_inner);
        let [home, _] = homes();
        home.link("on it", "/proc/sys/kernel");
        home.link("on it too", "/proc/sys/fs");
        home.link("elsewhere", "../Work");
        let (names, root) = (["on it", "elsewhere", "on it too", "elsewhere"], Path::new("/"));
        let shown = home.path.join("Shown");
        let elsewhere = folder(home.path.join("Work").strip_prefix("/").unwrap().to_str().unwrap());
        let (let_go, held) = mpsc::channel::<()>();
        let (held, holds) = (Mutex::new(held), Arc::new(Mutex::new(0)));
        let count = Arc::clone(&holds);
        let hold = move |mount: &Path| {
            if mount == Path::new("/proc") {
                *count.lock().unwrap() += 1;
                // Ends when the check drops the other half.
                let _ = held.lock().unwrap().recv();
            }
        };
        let began = Instant::now();
        let seen = sys::linked_folders(ask(&shown, root, &names, hold));
        let took = began.elapsed();
        assert_eq!(seen, [LinkTarget::Unknown, elsewhere.clone(), LinkTarget::Unknown, elsewhere.clone()]);
        assert!(took >= ANSWER_TIME && took < ANSWER_TIME * 2, "one wait for the mount: {took:?}");
        // The next call does not wait at all, nor does it ask that mount.
        let asked = Arc::new(Mutex::new(Vec::new()));
        let mounts = Arc::clone(&asked);
        let began = Instant::now();
        let seen = sys::linked_folders(ask(&shown, root, &names, move |mount| mounts.lock().unwrap().push(mount.to_owned())));
        assert_eq!(seen, [LinkTarget::Unknown, elsewhere.clone(), LinkTarget::Unknown, elsewhere.clone()]);
        assert!(began.elapsed() < ANSWER_TIME / 2, "{:?}", began.elapsed());
        assert!(!asked.lock().unwrap().iter().any(|mount| mount == Path::new("/proc")));
        assert_eq!(*holds.lock().unwrap(), 1);
        // It answers again: the thread ends, and the mount is asked like any other.
        drop(let_go);
        let began = Instant::now();
        while look(&shown, root, &names[..1]) != [folder("proc/sys/kernel")] {
            assert!(began.elapsed() < Duration::from_secs(10), "the mount is still given up");
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    /// A mount whose program never answers, made by tests/ci/fs-volumes.sh beside the temporary
    /// folder.
    #[test]
    fn a_real_mount_that_does_not_answer_holds_nothing_else() {
        let Some(hangs) = std::env::var_os("KIT_FS_HANGS").map(PathBuf::from) else {
            eprintln!("skipped: no mount that does not answer (KIT_FS_HANGS)");
            return;
        };
        let _alone = MEASURED.lock().unwrap_or_else(PoisonError::into_inner);
        let home = Home::new(&std::env::temp_dir());
        let within = hangs.parent().unwrap();
        let elsewhere = folder(home.path.join("Work").strip_prefix(within).unwrap().to_str().unwrap());
        home.link("on it", hangs.join("a/folder"));
        home.link("it", &hangs);
        home.link("elsewhere", "../Work");
        for (least, most) in [(ANSWER_TIME, ANSWER_TIME * 2), (Duration::ZERO, ANSWER_TIME / 2)] {
            let began = Instant::now();
            let seen = look(&home.path.join("Shown"), within, &["on it", "elsewhere", "it", "elsewhere"]);
            let took = began.elapsed();
            assert_eq!(seen, [LinkTarget::Unknown, elsewhere.clone(), LinkTarget::Unknown, elsewhere.clone()]);
            assert!(took >= least && took < most, "{took:?}");
            println!("on a mount that does not answer: 4 names in {took:?}");
        }
    }
}
