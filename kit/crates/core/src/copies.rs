//! The copies of an app that is in a Flatpak's sandbox (T661; docs/proposals/second-start.md).
//!
//! Each start of an installed app is a sandbox of its own, and from inside one the bus cannot say
//! who another program is. But Flatpak gives all copies of one app a folder that no other app
//! sees, `/run/user/<uid>/app/<id>`. Each copy lists itself there, by an empty file named by its
//! unique name on the bus, before it asks for the app's name. The one that owns the name takes a
//! launch only from a listed caller, and a second start hands its launch only to a listed owner.
//!
//! A copy holds a lock on its own file for its life (`flock`). The kernel lets it go when the
//! process ends, however it ends, so a file that can be locked was left by a start that is gone:
//! [`Copies::remove_left`] takes those away, and no clock is asked.
//!
//! `launch-1` in the folder's path is the form's number: two versions of the framework that both
//! know it understand each other. The bus's id is there for a bus that starts again and gives the
//! same names anew.
//!
//! Nothing here uses the bus. What a look means is decided in crate::launch, and the bus module
//! (crates/backend-rune/src/bus.rs) asks for the looks.

use std::ffi::CString;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd, RawFd};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::time::Duration;

use crate::launch::{self, Read};

/// The form of what is in the folder. A promise between versions of the framework.
const FORM: &str = "launch-1";
/// How many files one removal looks at.
const MAX_LOOKED_AT: usize = 1000;
/// How often a start makes its file again that a removal took before it was locked, and how long it
/// waits before each: a removal holds a file for two calls of the kernel.
const TRIES: usize = 20;
const TRY_AGAIN_AFTER: Duration = Duration::from_millis(1);
/// How much of `/.flatpak-info` is read.
const MAX_INFO_BYTES: u64 = 64 * 1024;

/// Whether this start is in a sandbox, where its copies are found.
#[derive(Clone)]
pub enum Sandbox {
    /// It is not, or it cannot tell: callers are read through the bus, and refused where they
    /// cannot be.
    None,
    /// It is, and lists itself for its copies.
    Listed(Arc<Copies>),
    /// It is, and could not list itself: it takes no launch and hands none over. It still asks for
    /// the app's name, which a start by the bus must own: with the name free it runs, and with the
    /// name held it ends.
    Alone,
}

impl Sandbox {
    /// What a look at `unique` came to; None outside a sandbox, where the bus is asked.
    pub fn look(&self, unique: &str) -> Option<Read> {
        match self {
            Sandbox::None => None,
            Sandbox::Listed(copies) => Some(copies.look(unique)),
            Sandbox::Alone => Some(Read::Unreadable),
        }
    }

    pub fn unlist(&self) {
        if let Sandbox::Listed(copies) = self {
            copies.unlist();
        }
    }
}

/// The app's folder, open, with this start's file in it.
pub struct Copies {
    folder: OwnedFd,
    /// This start's unique name: its file's.
    own: CString,
    /// Its file, locked for as long as this is open.
    _file: OwnedFd,
    uid: u32,
    is_listed: AtomicBool,
}

/// The root that `/.flatpak-info` and the folder are under: `/`. In the behaviour checks' build
/// KIT_TEST_ROOT is another folder, for machines that let no process make a sandbox.
pub fn root() -> PathBuf {
    #[cfg(feature = "test-hooks")]
    if let Some(root) = std::env::var_os("KIT_TEST_ROOT") {
        return root.into();
    }
    "/".into()
}

impl Copies {
    /// Lists this start, `unique` on the bus `bus`, among the copies of `id`. Or why it cannot, for
    /// the log: no path of the person's is in it.
    pub fn list(root: &Path, id: &str, uid: u32, bus: &str, unique: &str) -> Result<Copies, String> {
        // It names a folder below.
        if id.is_empty() || id.starts_with('.') || id.contains('/') {
            return Err("its id cannot name a folder".into());
        }
        let info = read_info(root).map_err(|e| format!("its sandbox's description could not be read: {e}"))?;
        match launch::flatpak_app_id(&info) {
            Some(app) if app == id => {}
            Some(app) => return Err(format!("its sandbox is {}'s", launch::printable(app))),
            None => return Err("its sandbox's description names no app".into()),
        }
        if !launch::is_bus_id(bus) || !launch::is_unique_name(unique) {
            return Err("the session bus's id, or this start's name on it, is not of the known form".into());
        }
        // `app` is a link of Flatpak's own (seen with 1.18.6: ../../flatpak/app). From the app's
        // folder on, no link is followed, and each folder must be the person's and closed to others.
        let all = root.join(format!("run/user/{uid}/app"));
        let all = c_string(all.as_os_str().as_encoded_bytes())?;
        // SAFETY: `all` is a valid C string; the descriptor returned is owned just below.
        let all = owned(unsafe { libc::open(all.as_ptr(), libc::O_RDONLY | libc::O_DIRECTORY | libc::O_CLOEXEC) })
            .map_err(|e| format!("the folder for apps' copies could not be opened: {e}"))?;
        // Never made here: a sandbox without it (a sub-sandbox) shares it with no copy.
        let app = open_folder(&all, id, uid, "the app's folder for its copies")?;
        let form = make_folder(&app, FORM, uid)?;
        let folder = make_folder(&form, bus, uid)?;
        let own = c_string(unique.as_bytes())?;
        let file = make_locked(&folder, &own).map_err(|e| format!("its file could not be made in the app's folder for its copies: {e}"))?;
        Ok(Copies { folder, own, _file: file, uid, is_listed: AtomicBool::new(true) })
    }

    /// Whether `unique` is listed: a plain file of the person's by that name. One look at a file
    /// system in memory; only "no such file" is "not listed", and any other failure refuses the
    /// caller as one that could not be read.
    pub fn look(&self, unique: &str) -> Read {
        if !launch::is_unique_name(unique) {
            return Read::NotListed;
        }
        let Ok(name) = CString::new(unique) else { return Read::NotListed };
        match status(self.folder.as_raw_fd(), &name) {
            Ok(st) if is_file(&st) && st.st_uid == self.uid => Read::Copy,
            Ok(_) => Read::NotListed,
            Err(e) if e.raw_os_error() == Some(libc::ENOENT) => Read::NotListed,
            Err(_) => Read::Unreadable,
        }
    }

    /// Removes this start's file, once. The owner of the app's name lets it go first: a copy that
    /// met an owner not listed would send it nothing.
    pub fn unlist(&self) {
        if self.is_listed.swap(false, Ordering::AcqRel) {
            // SAFETY: `folder` is an open directory and `own` a valid C string.
            unsafe { libc::unlinkat(self.folder.as_raw_fd(), self.own.as_ptr(), 0) };
        }
    }

    /// Removes the files left by starts that did not end well, those whose lock can be had: how
    /// many. For the owner of the app's name. Never a living copy's file, nor one that is not named
    /// as a start's. What is left over (past [`MAX_LOOKED_AT`], or of a start that dies later) waits
    /// for the next owner, and lists nobody: the bus never gives a name again.
    pub fn remove_left(&self) -> std::io::Result<usize> {
        let files = std::fs::read_dir(format!("/proc/self/fd/{}", self.folder.as_raw_fd()))?;
        let mut removed = 0;
        for file in files.take(MAX_LOOKED_AT).flatten() {
            let name = file.file_name();
            let Some(name) = name.to_str().filter(|n| launch::is_unique_name(n)).and_then(|n| CString::new(n).ok()) else { continue };
            // Not blocking: opening a pipe would wait for its other end.
            // SAFETY: `folder` is an open directory and `name` a valid C string.
            let Ok(file) = owned(unsafe { libc::openat(self.folder.as_raw_fd(), name.as_ptr(), libc::O_RDONLY | libc::O_NONBLOCK | libc::O_NOFOLLOW | libc::O_CLOEXEC) }) else { continue };
            // Our own is held too, by the descriptor of our listing: a lock is a descriptor's, not
            // a process's. The name is looked at under the lock: whoever holds a file's lock is the
            // only one to take its name away.
            if lock(&file).is_ok() && leads_to(&self.folder, &name, &file) {
                // SAFETY: as above.
                removed += usize::from(unsafe { libc::unlinkat(self.folder.as_raw_fd(), name.as_ptr(), 0) } == 0);
            }
        }
        Ok(removed)
    }
}

impl Drop for Copies {
    fn drop(&mut self) {
        self.unlist();
    }
}

/// Where the removal of the files left stands: it waits for the app's first frame, so that it costs the
/// start nothing.
static REMOVAL: AtomicU8 = AtomicU8::new(NOT_WANTED);
const NOT_WANTED: u8 = 0;
const WAITS: u8 = 1;
const DUE: u8 = 2;

/// The app owns its name, in a sandbox: the files left are to be removed after its first frame.
pub fn want_removal() {
    REMOVAL.store(WAITS, Ordering::Release);
}

/// Whether a removal waits for the first frame.
pub fn waits_for_a_frame() -> bool {
    REMOVAL.load(Ordering::Acquire) == WAITS
}

/// The first frame is on screen: whether a removal was waiting for it, and is now due.
pub fn first_frame() -> bool {
    REMOVAL.compare_exchange(WAITS, DUE, Ordering::AcqRel, Ordering::Acquire).is_ok()
}

/// Whether a removal is due, asked by the thread that does it: true once.
pub fn take_due() -> bool {
    REMOVAL.compare_exchange(DUE, NOT_WANTED, Ordering::AcqRel, Ordering::Acquire).is_ok()
}

/// The text of `/.flatpak-info`, as far as it is read: the bound may cut a character.
fn read_info(root: &Path) -> std::io::Result<String> {
    use std::io::Read as _;
    let mut bytes = Vec::new();
    std::fs::File::open(root.join(".flatpak-info"))?.take(MAX_INFO_BYTES).read_to_end(&mut bytes)?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

/// Makes the empty file `name` in `folder`, and locks it. One that was there is not ours: it is
/// left as it is, and the listing fails. A removal may lock ours before we do, for a file that is
/// not locked looks left behind; it then takes it away, and it is made again.
fn make_locked(folder: &OwnedFd, name: &CString) -> std::io::Result<OwnedFd> {
    let mut last = std::io::Error::from_raw_os_error(libc::EAGAIN);
    for n in 0..TRIES {
        if n > 0 {
            std::thread::sleep(TRY_AGAIN_AFTER);
        }
        // SAFETY: `folder` is an open directory and `name` a valid C string.
        let file = match owned(unsafe { libc::openat(folder.as_raw_fd(), name.as_ptr(), libc::O_WRONLY | libc::O_CREAT | libc::O_EXCL | libc::O_NOFOLLOW | libc::O_CLOEXEC, 0o600) }) {
            Ok(file) => file,
            // The one we made, which a removal holds and has not taken away yet.
            Err(e) if n > 0 && e.raw_os_error() == Some(libc::EEXIST) => {
                last = e;
                continue;
            }
            Err(e) => return Err(e),
        };
        #[cfg(test)]
        tests::made();
        match lock(&file) {
            Ok(()) if leads_to(folder, name, &file) => return Ok(file),
            // Taken away before it was locked.
            Ok(()) => {}
            Err(e) if e.raw_os_error() == Some(libc::EWOULDBLOCK) => last = e,
            Err(e) => {
                // No lock can be had here at all: our file goes, and nobody is listed.
                // SAFETY: as above.
                unsafe { libc::unlinkat(folder.as_raw_fd(), name.as_ptr(), 0) };
                return Err(e);
            }
        }
    }
    Err(last)
}

/// The lock on a file, had at once or not at all. It goes when the last copy of the descriptor is
/// closed, which the kernel does at any end of the process.
fn lock(file: &OwnedFd) -> std::io::Result<()> {
    // SAFETY: `file` is an open descriptor.
    if unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } != 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(())
}

/// Whether `name` in `folder` is this very file, and a plain one.
fn leads_to(folder: &OwnedFd, name: &CString, file: &OwnedFd) -> bool {
    let (Ok(there), Ok(here)) = (status(folder.as_raw_fd(), name), status_of(file)) else { return false };
    is_file(&there) && (there.st_dev, there.st_ino) == (here.st_dev, here.st_ino)
}

fn c_string(bytes: &[u8]) -> Result<CString, String> {
    CString::new(bytes).map_err(|_| "a name holds a NUL".into())
}

fn owned(fd: RawFd) -> std::io::Result<OwnedFd> {
    if fd < 0 {
        return Err(std::io::Error::last_os_error());
    }
    // SAFETY: `fd` was just returned by open and nothing else owns it.
    Ok(unsafe { OwnedFd::from_raw_fd(fd) })
}

/// Opens a folder in `parent`, no link followed: the person's own, and closed to others. `what` it
/// is, for the log.
fn open_folder(parent: &OwnedFd, name: &str, uid: u32, what: &str) -> Result<OwnedFd, String> {
    let name = c_string(name.as_bytes())?;
    // SAFETY: `parent` is an open directory and `name` a valid C string.
    let folder = owned(unsafe { libc::openat(parent.as_raw_fd(), name.as_ptr(), libc::O_RDONLY | libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_CLOEXEC) })
        .map_err(|e| format!("{what} could not be opened: {e}"))?;
    let st = status_of(&folder).map_err(|e| format!("{what} could not be read: {e}"))?;
    if st.st_uid != uid || st.st_mode & 0o077 != 0 {
        return Err(format!("{what} is not the person's own and closed to others (user {}, mode {:o})", st.st_uid, st.st_mode & 0o7777));
    }
    Ok(folder)
}

/// Opens a folder of ours in `parent`, made when it is not there.
fn make_folder(parent: &OwnedFd, name: &str, uid: u32) -> Result<OwnedFd, String> {
    let what = "a folder of ours in the app's folder for its copies";
    let c_name = c_string(name.as_bytes())?;
    // SAFETY: `parent` is an open directory and `c_name` a valid C string.
    if unsafe { libc::mkdirat(parent.as_raw_fd(), c_name.as_ptr(), 0o700) } != 0 {
        let e = std::io::Error::last_os_error();
        // Another copy made it.
        if e.raw_os_error() != Some(libc::EEXIST) {
            return Err(format!("{what} could not be made: {e}"));
        }
    }
    open_folder(parent, name, uid, what)
}

fn status_of(open: &OwnedFd) -> std::io::Result<libc::stat> {
    // SAFETY: a zeroed stat is a valid buffer for fstat to fill.
    let mut st: libc::stat = unsafe { std::mem::zeroed() };
    // SAFETY: `open` is an open descriptor and `st` a writable stat.
    if unsafe { libc::fstat(open.as_raw_fd(), &mut st) } != 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(st)
}

fn status(folder: RawFd, name: &CString) -> std::io::Result<libc::stat> {
    // SAFETY: a zeroed stat is a valid buffer for fstatat to fill.
    let mut st: libc::stat = unsafe { std::mem::zeroed() };
    // SAFETY: `folder` is an open directory, `name` a valid C string, `st` a writable stat.
    if unsafe { libc::fstatat(folder, name.as_ptr(), &mut st, libc::AT_SYMLINK_NOFOLLOW) } != 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(st)
}

fn is_file(st: &libc::stat) -> bool {
    st.st_mode & libc::S_IFMT == libc::S_IFREG
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::{PermissionsExt, symlink};

    const ID: &str = "com.example.App";
    const BUS: &str = "a65526880f3f0dbf1982520b6b2b7ec4";

    /// A root as Flatpak lays it out, removed at the end.
    struct Root(PathBuf);

    impl Root {
        fn new(label: &str) -> Root {
            let root = std::env::temp_dir().join(format!("kit-copies-{}-{label}", std::process::id()));
            let _ = std::fs::remove_dir_all(&root);
            let user = root.join(format!("run/user/{}", uid()));
            std::fs::create_dir_all(&user).unwrap();
            std::fs::create_dir_all(root.join("run/flatpak/app").join(ID)).unwrap();
            symlink("../../flatpak/app", user.join("app")).unwrap();
            let root = Root(root);
            root.mode(&root.app(), 0o700);
            root.info(ID);
            root
        }
        fn app(&self) -> PathBuf {
            self.0.join("run/flatpak/app").join(ID)
        }
        fn files(&self) -> PathBuf {
            self.app().join(FORM).join(BUS)
        }
        fn info(&self, id: &str) {
            std::fs::write(self.0.join(".flatpak-info"), format!("[Application]\nname={id}\n")).unwrap();
        }
        fn mode(&self, path: &Path, mode: u32) {
            std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).unwrap();
        }
        fn list(&self, unique: &str) -> Result<Copies, String> {
            Copies::list(&self.0, ID, uid(), BUS, unique)
        }
    }

    impl Drop for Root {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn uid() -> u32 {
        // SAFETY: getuid has no preconditions and cannot fail.
        unsafe { libc::getuid() }
    }

    fn why(listed: Result<Copies, String>) -> String {
        listed.err().expect("not listed")
    }

    #[test]
    fn copies_see_each_other_until_they_end() {
        let root = Root::new("see");
        let first = root.list(":1.1").unwrap();
        let second = root.list(":1.2").unwrap();
        assert_eq!(first.look(":1.2"), Read::Copy);
        assert_eq!(second.look(":1.1"), Read::Copy);
        assert_eq!(first.look(":1.3"), Read::NotListed);
        assert_eq!(first.look("../:1.2"), Read::NotListed);
        drop(second);
        assert_eq!(first.look(":1.2"), Read::NotListed);
        first.unlist();
        assert_eq!(std::fs::read_dir(root.files()).unwrap().count(), 0);
    }

    #[test]
    fn only_a_plain_file_lists_a_copy() {
        let root = Root::new("plain");
        let first = root.list(":1.1").unwrap();
        std::fs::create_dir(root.files().join(":1.2")).unwrap();
        symlink(":1.1", root.files().join(":1.3")).unwrap();
        assert_eq!(first.look(":1.2"), Read::NotListed);
        assert_eq!(first.look(":1.3"), Read::NotListed);
    }

    #[test]
    fn a_folder_that_is_missing_is_not_made() {
        let root = Root::new("missing");
        std::fs::remove_dir(root.app()).unwrap();
        assert!(why(root.list(":1.1")).contains("could not be opened"));
        assert!(!root.app().exists());
    }

    #[test]
    fn a_folder_open_to_others_or_reached_by_a_link_is_not_used() {
        let root = Root::new("open");
        root.mode(&root.app(), 0o750);
        assert!(why(root.list(":1.1")).contains("mode 750"));
        root.mode(&root.app(), 0o700);
        drop(root.list(":1.1").unwrap());
        root.mode(&root.files(), 0o701);
        assert!(why(root.list(":1.1")).contains("mode 701"));
        let elsewhere = root.0.join("elsewhere");
        std::fs::rename(root.app(), &elsewhere).unwrap();
        symlink(&elsewhere, root.app()).unwrap();
        assert!(why(root.list(":1.1")).contains("could not be opened"));
    }

    #[test]
    fn a_sandbox_of_another_app_lists_nothing() {
        let root = Root::new("other");
        root.info("com.example.Other");
        assert_eq!(why(root.list(":1.1")), "its sandbox is com.example.Other's");
        root.info("");
        assert!(why(root.list(":1.1")).contains("names no app"));
        root.info(ID);
        assert!(why(Copies::list(&root.0, ID, uid(), "../x", ":1.1")).contains("not of the known form"));
        assert!(why(root.list("../x")).contains("not of the known form"));
        assert!(!root.app().join(FORM).exists());
    }

    #[test]
    fn a_file_that_is_there_is_not_taken_for_ones_own() {
        let root = Root::new("there");
        let first = root.list(":1.1").unwrap();
        std::fs::write(root.files().join(":1.2"), "a note").unwrap();
        assert!(why(root.list(":1.2")).contains("could not be made"));
        assert!(why(root.list(":1.1")).contains("could not be made"));
        assert_eq!(std::fs::read_to_string(root.files().join(":1.2")).unwrap(), "a note");
        assert_eq!(first.look(":1.1"), Read::Copy);
    }

    #[test]
    fn a_description_cut_in_a_character_is_read_and_an_id_that_is_a_path_is_not_used() {
        let root = Root::new("info");
        let head = format!("[Application]\nname={ID}\n");
        // A character of two bytes over the bound.
        let filler = "x".repeat(MAX_INFO_BYTES as usize - head.len() - 1);
        std::fs::write(root.0.join(".flatpak-info"), format!("{head}{filler}\u{e9}")).unwrap();
        assert!(root.list(":1.1").is_ok());
        for id in ["", ".", "..", "../x", "a/b"] {
            root.info(id);
            assert_eq!(why(Copies::list(&root.0, id, uid(), BUS, ":1.1")), "its id cannot name a folder", "{id:?}");
        }
    }

    #[test]
    fn a_living_copys_file_stays_however_old_and_a_left_one_goes() {
        let root = Root::new("left");
        let first = root.list(":1.1").unwrap();
        let second = root.list(":1.2").unwrap();
        // Left just now: no age is waited for.
        for name in [":1.3", "a-note"] {
            std::fs::write(root.files().join(name), "").unwrap();
        }
        std::fs::create_dir(root.files().join(":1.4")).unwrap();
        let old = std::time::SystemTime::now() - Duration::from_secs(24 * 3600);
        for name in [":1.1", ":1.2"] {
            std::fs::File::options().write(true).open(root.files().join(name)).unwrap().set_modified(old).unwrap();
        }
        assert_eq!(first.remove_left().unwrap(), 1);
        assert_eq!((first.look(":1.1"), first.look(":1.2"), first.look(":1.3")), (Read::Copy, Read::Copy, Read::NotListed));
        assert!(root.files().join("a-note").exists() && root.files().join(":1.4").exists());
        drop(second);
        assert_eq!(first.remove_left().unwrap(), 0);
    }

    /// Killed at the test's end, a failed one's too.
    struct Child(libc::pid_t);

    impl Drop for Child {
        fn drop(&mut self) {
            // SAFETY: it is our child, not waited for yet.
            unsafe {
                libc::kill(self.0, libc::SIGKILL);
                libc::waitpid(self.0, std::ptr::null_mut(), 0);
            }
        }
    }

    /// The kernel's part: a process that is killed lets its lock go, with no line of ours run.
    #[test]
    fn a_killed_copys_file_goes_and_a_stopped_ones_stays() {
        let root = Root::new("killed");
        let first = root.list(":1.1").unwrap();
        let path = root.files().join(":1.2");
        std::fs::write(&path, "").unwrap();
        let file: OwnedFd = std::fs::File::open(&path).unwrap().into();
        lock(&file).unwrap();
        // SAFETY: the child calls nothing but pause, until it is killed below.
        let copy = unsafe { libc::fork() };
        if copy == 0 {
            loop {
                unsafe { libc::pause() };
            }
        }
        let copy = Child(copy);
        // The child's is now the only descriptor that holds the lock.
        drop(file);
        // SAFETY: `copy` is our child, not waited for yet.
        assert_eq!(unsafe { libc::kill(copy.0, libc::SIGSTOP) }, 0);
        assert_eq!(first.remove_left().unwrap(), 0);
        assert_eq!(first.look(":1.2"), Read::Copy);
        drop(copy);
        assert_eq!(first.remove_left().unwrap(), 1);
        assert_eq!(first.look(":1.2"), Read::NotListed);
    }

    thread_local! {
        /// What happens between a file's making and its locking, on this thread.
        static MADE: std::cell::RefCell<Option<Box<dyn FnMut()>>> = const { std::cell::RefCell::new(None) };
    }

    pub(super) fn made() {
        MADE.with_borrow_mut(|act| {
            if let Some(act) = act {
                act();
            }
        });
    }

    #[test]
    fn a_file_removed_before_it_is_locked_is_made_again_a_bounded_number_of_times() {
        let root = Root::new("moment");
        let owner = Arc::new(root.list(":1.1").unwrap());
        let count = std::rc::Rc::new(std::cell::Cell::new(0));
        let removing = |times: usize| {
            let (owner, count) = (Arc::clone(&owner), std::rc::Rc::clone(&count));
            count.set(0);
            MADE.set(Some(Box::new(move || {
                count.set(count.get() + 1);
                if count.get() <= times {
                    assert_eq!(owner.remove_left().unwrap(), 1);
                }
            })));
        };
        removing(2);
        let second = root.list(":1.2").unwrap();
        assert_eq!(count.get(), 3);
        assert_eq!(owner.look(":1.2"), Read::Copy);
        // It is this one that is locked.
        assert_eq!(owner.remove_left().unwrap(), 0);
        drop(second);
        removing(usize::MAX);
        assert!(why(root.list(":1.2")).contains("could not be made"));
        assert_eq!(count.get(), TRIES);
        // A removal that has the lock and has not taken the file away yet.
        let path = root.files().join(":1.2");
        let mut n = 0;
        MADE.set(Some(Box::new(move || {
            n += 1;
            if n == 1 {
                let file: OwnedFd = std::fs::File::open(&path).unwrap().into();
                lock(&file).unwrap();
                let path = path.clone();
                std::thread::spawn(move || {
                    std::thread::sleep(Duration::from_millis(4));
                    std::fs::remove_file(path).unwrap();
                    drop(file);
                });
            }
        })));
        let third = root.list(":1.2");
        MADE.set(None);
        assert!(third.is_ok(), "{}", why(third));
        assert_eq!(owner.remove_left().unwrap(), 0);
    }
}
