//! What a person chose in a dialog, looked at once more as they confirm it, and its folder held open
//! (Linux; desktop/portal/docs/file-dialogs.md, section 5).
//!
//! The app says what its dialog showed: the folder, and each item with its identity ([`crate::fs::Identity`]).
//! The folder is opened anew, and a choice is made only when every item is still what was shown. So a file that
//! was put in another's place is never handed over unseen.
//!
//! - Where nothing proves which item it is (a USB stick, a network folder), the choice goes on: "cannot tell"
//!   is not "changed".
//! - A link is never an item. Any program that can write in the folder could have put it there, to a file that
//!   it may not read itself.
//!
//! A disk may never answer. [`Looks`] has one look at a time for each, waits while it gets on, and gives it up
//! once it stands still.

use std::ffi::{CStr, CString, OsStr};
use std::fs::File;
use std::io;
use std::os::fd::{AsFd, AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{RecvTimeoutError, channel};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use super::{Choice, Item, There};
use crate::fs::{Identities, IdentityError, identify_entries};

/// A look that has done no item for so long stands still. The service has the same two bounds.
const STILL_AFTER: Duration = Duration::from_secs(5);
/// For one look, the wait for its turn included.
const WITHIN: Duration = Duration::from_secs(30);
/// Looks at one moment, each at a disk of its own. One that stands still keeps its place until the disk answers.
const MAX_LOOKS: usize = 4;
/// How often one who waits sees whether to go on.
const MOMENT: Duration = Duration::from_millis(50);

/// What the dialog knew of the folder or of an item in it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Shown {
    /// Its identity.
    Identified(Vec<u8>),
    /// Nothing had the name.
    Missing,
    /// It was there, and nothing proves which one it is.
    Unproven,
}

/// What the person confirmed. An empty name is the folder itself.
#[derive(Clone, Debug)]
pub struct Picked {
    pub folder: PathBuf,
    pub folder_shown: Shown,
    pub items: Vec<(Vec<u8>, Shown)>,
    /// Folders are chosen, not files.
    pub are_folders: bool,
    /// A name that nothing has may be chosen: a save.
    pub may_be_new: bool,
}

/// What a look came to. The numbers are places in [`Picked::items`].
#[derive(Debug)]
pub enum Looked {
    Same(Choice),
    /// Another item has the name by now, or none, or one where there was none.
    Changed(Vec<u32>),
    /// Items that no app can be given.
    NotAllowed(Vec<u32>),
    /// The folder is gone, is another one, or could not be opened.
    FolderUnavailable,
}

/// Looks at `picked`. It blocks for as long as the disk does. `goes_on` is asked before each item, and None is a
/// look that did not go on.
pub fn look(picked: &Picked, goes_on: impl Fn() -> bool) -> Option<Looked> {
    look_with(picked, goes_on, || ())
}

/// `meanwhile` runs between the two looks at each name: where the checks put something else in its place.
fn look_with(picked: &Picked, goes_on: impl Fn() -> bool, meanwhile: impl Fn()) -> Option<Looked> {
    // For reading: the volume's own number is not given to a descriptor that only leads to the folder. A link
    // to a folder leads into it.
    let options = libc::O_DIRECTORY | libc::O_CLOEXEC;
    let Ok(folder) = File::options().read(true).custom_flags(options).open(&picked.folder) else { return Some(Looked::FolderUnavailable) };
    let own = identify_entries(folder.as_fd(), std::iter::empty::<&OsStr>()).directory;
    if !is_same(&picked.folder_shown, &own) {
        return Some(Looked::FolderUnavailable);
    }
    let (mut items, mut changed, mut not_allowed) = (Vec::new(), Vec::new(), Vec::new());
    for (at, (name, shown)) in (0..).zip(&picked.items) {
        if !goes_on() {
            return None;
        }
        match look_at(&folder, name, shown, picked, &meanwhile) {
            Ok(item) => items.push(item),
            Err(Unfit::Changed) => changed.push(at),
            Err(Unfit::NotAllowed) => not_allowed.push(at),
        }
    }
    if !not_allowed.is_empty() {
        return Some(Looked::NotAllowed(not_allowed));
    }
    if !changed.is_empty() {
        return Some(Looked::Changed(changed));
    }
    // It leads to the folder and lists nothing.
    Some(match pin(&folder, c".", libc::O_DIRECTORY) {
        Ok(folder) => Looked::Same(Choice { folder: folder.into(), items }),
        Err(_) => Looked::FolderUnavailable,
    })
}

enum Unfit {
    Changed,
    NotAllowed,
}

/// The item `name` of `folder`, if it is one an app can be given and still the one that was `shown`.
fn look_at(folder: &File, name: &[u8], shown: &Shown, picked: &Picked, meanwhile: &impl Fn()) -> Result<Item, Unfit> {
    let path = if name.is_empty() { c".".to_owned() } else { entry(name).ok_or(Unfit::NotAllowed)? };
    let found = match pin(folder, &path, libc::O_NOFOLLOW) {
        Ok(found) => found,
        Err(e) if e.raw_os_error() == Some(libc::ENOENT) => {
            let is_new = *shown == Shown::Missing && picked.may_be_new;
            return if is_new { Ok(Item { name: name.to_vec(), there: There::Nothing, device: 0, inode: 0 }) } else { Err(Unfit::Changed) };
        }
        Err(_) => return Err(Unfit::NotAllowed),
    };
    let facts = found.metadata().map_err(|_| Unfit::NotAllowed)?;
    if !(if picked.are_folders { facts.is_dir() } else { facts.is_file() }) {
        return Err(Unfit::NotAllowed);
    }
    meanwhile();
    let Identities { directory, mut entries } = identify_entries(folder.as_fd(), (!name.is_empty()).then(|| OsStr::from_bytes(name)));
    if !is_same(shown, &entries.pop().unwrap_or(directory)) {
        return Err(Unfit::Changed);
    }
    // The identity is the name's, and the numbers are those of what was opened before it. Its number is given to
    // no other item while it is open, so the same number again says that it is one item.
    if !pin(folder, &path, libc::O_NOFOLLOW).and_then(|again| again.metadata()).is_ok_and(|again| (again.dev(), again.ino()) == (facts.dev(), facts.ino())) {
        return Err(Unfit::Changed);
    }
    let (there, device, inode) = if has_lasting_numbers(&found) { (There::Item, facts.dev(), facts.ino()) } else { (There::Unnumbered, 0, 0) };
    Ok(Item { name: name.to_vec(), there, device, inode })
}

/// Whether it is the item that was shown, as far as can be told.
fn is_same(shown: &Shown, now: &Result<crate::fs::Identity, IdentityError>) -> bool {
    match (shown, now) {
        (Shown::Identified(shown), Ok(now)) => now.as_bytes() == shown,
        (Shown::Unproven, now) => !matches!(now, Err(IdentityError::Missing)),
        _ => false,
    }
}

/// What `path` in `folder` leads to, opened without its own open being run: a pipe or a device is not disturbed.
fn pin(folder: &File, path: &CStr, how: libc::c_int) -> io::Result<File> {
    // SAFETY: the path is NUL-terminated and lives through the call; the descriptor is the call's own, and is
    // owned here alone.
    unsafe {
        match libc::openat(folder.as_raw_fd(), path.as_ptr(), libc::O_PATH | libc::O_CLOEXEC | how) {
            -1 => Err(io::Error::last_os_error()),
            fd => Ok(File::from(OwnedFd::from_raw_fd(fd))),
        }
    }
}

fn entry(name: &[u8]) -> Option<CString> {
    super::is_name(name).then(|| CString::new(name).ok())?
}

/// Whether the device and the inode name an item for as long as it is there: btrfs, ext4, XFS and tmpfs, by their
/// types in `<linux/magic.h>`. The service has the same list.
fn has_lasting_numbers(file: &File) -> bool {
    let mut facts = std::mem::MaybeUninit::<libc::statfs>::uninit();
    // SAFETY: `fstatfs` writes one `statfs` to the pointer, or fails.
    if unsafe { libc::fstatfs(file.as_raw_fd(), facts.as_mut_ptr()) } != 0 {
        return false;
    }
    // SAFETY: the call succeeded, so it is filled. The types are 32-bit numbers in a wider field.
    let file_system = unsafe { facts.assume_init() }.f_type as u32;
    [0x9123_683E, 0xEF53, 0x5846_5342, 0x0102_1994].contains(&file_system)
}

/// The looks under way, each on a thread of its own: one at a time for each mount, and [`MAX_LOOKS`] in all.
pub struct Looks {
    under_way: Arc<UnderWay>,
    still_after: Duration,
    within: Duration,
}

impl Default for Looks {
    fn default() -> Looks {
        Looks { under_way: Arc::default(), still_after: STILL_AFTER, within: WITHIN }
    }
}

#[derive(Default)]
struct UnderWay {
    looks: Mutex<Vec<Arc<Look>>>,
    /// A look has ended.
    ended: Condvar,
}

impl UnderWay {
    fn looks(&self) -> MutexGuard<'_, Vec<Arc<Look>>> {
        self.looks.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

struct Look {
    mount: PathBuf,
    /// When it began, or last went on to an item.
    moved: Mutex<Instant>,
    /// Nobody waits for it any more.
    is_left: AtomicBool,
}

impl Look {
    fn stood_for(&self) -> Duration {
        self.moved.lock().unwrap_or_else(PoisonError::into_inner).elapsed()
    }
}

/// A look's place among those under way, given back as its thread ends.
pub struct Turn {
    look: Arc<Look>,
    under_way: Arc<UnderWay>,
}

impl Turn {
    /// The look goes on to its next item, unless nobody waits for it.
    pub fn goes_on(&self) -> bool {
        *self.look.moved.lock().unwrap_or_else(PoisonError::into_inner) = Instant::now();
        !self.look.is_left.load(Ordering::Relaxed)
    }
}

impl Drop for Turn {
    fn drop(&mut self) {
        self.under_way.looks().retain(|look| !Arc::ptr_eq(look, &self.look));
        self.under_way.ended.notify_all();
    }
}

impl Looks {
    /// `look` at the folder `at`, waited for as long as it gets on and `is_wanted`. None: the disk did not answer,
    /// an earlier look at it still waits, or it is not wanted any more.
    pub fn run<T: Send + 'static>(&self, at: &Path, is_wanted: impl Fn() -> bool, look: impl FnOnce(&Turn) -> T + Send + 'static) -> Option<T> {
        let until = Instant::now() + self.within;
        let mounts = std::fs::read("/proc/self/mountinfo").unwrap_or_default();
        let turn = self.turn(mount_of(at, &mounts), until, &is_wanted)?;
        let own = Arc::clone(&turn.look);
        let (tell, looked) = channel();
        let run = move || {
            let found = look(&turn);
            drop(turn);
            _ = tell.send(found);
        };
        std::thread::Builder::new().name("kit-pin".into()).spawn(run).ok()?;
        loop {
            match looked.recv_timeout(MOMENT.min(self.still_after)) {
                Ok(found) => return Some(found),
                Err(RecvTimeoutError::Timeout) if is_wanted() && !self.is_still(&own) && Instant::now() < until => {}
                Err(_) => {
                    own.is_left.store(true, Ordering::Relaxed);
                    return None;
                }
            }
        }
    }

    /// The turn for `mount`, waited for while the looks before it get on.
    fn turn(&self, mount: PathBuf, until: Instant, is_wanted: &impl Fn() -> bool) -> Option<Turn> {
        let mut looks = self.under_way.looks();
        loop {
            let before = looks.iter().find(|look| look.mount == mount);
            if before.is_none() && looks.len() < MAX_LOOKS {
                break;
            }
            // For its own disk, or for any place.
            let is_stuck = before.map_or_else(|| looks.iter().all(|look| self.is_still(look)), |look| self.is_still(look));
            if is_stuck || !is_wanted() || Instant::now() >= until {
                return None;
            }
            looks = self.under_way.ended.wait_timeout(looks, MOMENT).unwrap_or_else(PoisonError::into_inner).0;
        }
        let look = Arc::new(Look { mount, moved: Mutex::new(Instant::now()), is_left: AtomicBool::new(false) });
        looks.push(Arc::clone(&look));
        Some(Turn { look, under_way: Arc::clone(&self.under_way) })
    }

    fn is_still(&self, look: &Look) -> bool {
        look.stood_for() >= self.still_after
    }
}

/// Where the mount that `path` is on begins, from the kernel's list of them (proc_pid_mountinfo(5)), so that no
/// disk is asked. A link in the path is not followed: the look then takes another mount's turn.
fn mount_of(path: &Path, mounts: &[u8]) -> PathBuf {
    let points = mounts.split(|&b| b == b'\n').filter_map(|line| line.split(|&b| b == b' ').nth(4)).map(unescaped);
    points.filter(|point| path.starts_with(point)).max_by_key(|point| point.as_os_str().len()).unwrap_or_else(|| "/".into())
}

/// A blank, a tab, a line break and a backslash are written as `\` and three octal digits.
fn unescaped(mut text: &[u8]) -> PathBuf {
    let mut path = Vec::new();
    while let Some((&first, rest)) = text.split_first() {
        let code = rest.first_chunk::<3>().filter(|_| first == b'\\').and_then(|digits| u8::from_str_radix(std::str::from_utf8(digits).ok()?, 8).ok());
        path.push(code.unwrap_or(first));
        text = if code.is_some() { &rest[3..] } else { rest };
    }
    PathBuf::from(std::ffi::OsString::from_vec(path))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::sync::mpsc::channel;

    /// A look to its end.
    fn look(picked: &Picked) -> Looked {
        super::look(picked, || true).expect("it goes on")
    }

    /// A folder of a test's own, in memory where there is such a place: that proves which item is which.
    struct Scratch(PathBuf);

    impl Scratch {
        fn new(tag: &str) -> Scratch {
            let memory = PathBuf::from("/dev/shm");
            Scratch::within(if memory.is_dir() { memory } else { std::env::temp_dir() }, tag)
        }

        fn within(place: PathBuf, tag: &str) -> Scratch {
            let path = place.join(format!("kit-choice-{tag}-{}", std::process::id()));
            _ = fs::remove_dir_all(&path);
            fs::create_dir(&path).expect("a folder");
            Scratch(path)
        }

        fn write(&self, name: &str) -> PathBuf {
            let path = self.0.join(name);
            fs::write(&path, name).expect("a file");
            path
        }

        /// What a dialog that shows these names now would know.
        fn shown(&self, names: &[&str]) -> Picked {
            let folder = File::open(&self.0).expect("the folder");
            let known = |now: Result<crate::fs::Identity, IdentityError>| match now {
                Ok(identity) => Shown::Identified(identity.as_bytes().to_vec()),
                Err(IdentityError::Missing) => Shown::Missing,
                Err(_) => Shown::Unproven,
            };
            let Identities { directory, entries } = identify_entries(folder.as_fd(), names.iter().map(OsStr::new));
            let items = names.iter().map(|name| name.as_bytes().to_vec()).zip(entries.into_iter().map(known)).collect();
            Picked { folder: self.0.clone(), folder_shown: known(directory), items, are_folders: false, may_be_new: false }
        }

        /// Whether this disk proves which item is which. On one that does not, what depends on it is not checked.
        fn proves(&self) -> bool {
            matches!(self.shown(&[]).folder_shown, Shown::Identified(_))
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            _ = fs::remove_dir_all(&self.0);
        }
    }

    fn changed(looked: Looked) -> Vec<u32> {
        if let Looked::Changed(items) = looked { items } else { panic!("{looked:?}") }
    }

    fn not_allowed(looked: Looked) -> Vec<u32> {
        if let Looked::NotAllowed(items) = looked { items } else { panic!("{looked:?}") }
    }

    fn same(looked: Looked) -> Choice {
        if let Looked::Same(choice) = looked { choice } else { panic!("{looked:?}") }
    }

    #[test]
    fn a_choice_that_is_as_shown_is_held() {
        let scratch = Scratch::new("same");
        let facts = fs::metadata(scratch.write("b")).expect("facts");
        scratch.write("a");
        let choice = same(look(&scratch.shown(&["b", "a"])));
        assert_eq!(choice.items.iter().map(|item| item.name.as_slice()).collect::<Vec<_>>(), [b"b", b"a"]);
        let numbers = if choice.items[0].there == There::Item { (facts.dev(), facts.ino()) } else { (0, 0) };
        assert_eq!((choice.items[0].device, choice.items[0].inode), numbers);
        assert!(!has_lasting_numbers(&File::open("/proc").expect("the kernel's own")));
        // The folder leads there and lists nothing.
        let folder = File::from(choice.folder);
        let own = fs::metadata(&scratch.0).expect("facts");
        assert_eq!((folder.metadata().expect("facts").dev(), folder.metadata().expect("facts").ino()), (own.dev(), own.ino()));
        // SAFETY: the call takes a descriptor and a flag, and gives a number.
        assert_ne!(unsafe { libc::fcntl(folder.as_raw_fd(), libc::F_GETFL) } & libc::O_PATH, 0);
    }

    #[test]
    fn names_that_are_not_text_are_kept() {
        let scratch = Scratch::new("bytes");
        let name = b"a\xff b";
        fs::write(scratch.0.join(OsStr::from_bytes(name)), "").expect("a file");
        let mut picked = scratch.shown(&[]);
        picked.items = vec![(name.to_vec(), Shown::Unproven)];
        assert_eq!(same(look(&picked)).items[0].name, name);
    }

    #[test]
    fn what_became_another_file_is_said() {
        let scratch = Scratch::new("changed");
        for name in ["a", "b", "c", "d"] {
            scratch.write(name);
        }
        let mut picked = scratch.shown(&["a", "b", "c", "d", "new"]);
        picked.may_be_new = true;
        fs::remove_file(scratch.0.join("b")).expect("removed");
        fs::rename(scratch.write("other"), scratch.0.join("c")).expect("replaced");
        // Written in place, it is the same file.
        scratch.write("d");
        scratch.write("new");
        assert_eq!(changed(look(&picked)), if scratch.proves() { vec![1, 2, 4] } else { vec![1, 4] });
        // Taken as it is now, all but the one that is gone can be chosen.
        let mut again = scratch.shown(&["a", "c", "d", "new"]);
        again.may_be_new = true;
        assert_eq!(same(look(&again)).items.len(), 4);
    }

    #[test]
    fn a_new_name_is_chosen_only_in_a_save() {
        let scratch = Scratch::new("new");
        let mut picked = scratch.shown(&["new"]);
        assert_eq!(changed(look(&picked)), [0]);
        picked.may_be_new = true;
        let item = &same(look(&picked)).items[0];
        assert_eq!((item.there, item.device, item.inode), (There::Nothing, 0, 0));
        // One that was there and is gone is not a new one.
        picked.items[0].1 = Shown::Unproven;
        assert_eq!(changed(look(&picked)), [0]);
    }

    #[test]
    fn a_file_put_there_during_the_look_is_said() {
        let scratch = Scratch::new("race");
        let path = scratch.write("a");
        let mut picked = scratch.shown(&["a"]);
        // Also where nothing proves which file it is: its number says it, the first one being open.
        for shown in [picked.items[0].1.clone(), Shown::Unproven] {
            picked.items[0].1 = shown;
            let replace = || fs::rename(scratch.write("other"), &path).expect("replaced");
            assert_eq!(changed(look_with(&picked, || true, replace).expect("it goes on")), [0]);
            picked = scratch.shown(&["a"]);
        }
        assert_eq!(same(look(&picked)).items.len(), 1);
    }

    #[test]
    fn what_no_app_can_be_given_is_said_before_what_changed() {
        let scratch = Scratch::new("kinds");
        scratch.write("file");
        std::os::unix::fs::symlink("file", scratch.0.join("link")).expect("a link");
        fs::create_dir(scratch.0.join("folder")).expect("a folder");
        let pipe = CString::new(scratch.0.join("pipe").as_os_str().as_bytes()).expect("a path");
        // SAFETY: the path is NUL-terminated and lives through the call.
        assert_eq!(unsafe { libc::mkfifo(pipe.as_ptr(), 0o600) }, 0);
        let mut picked = scratch.shown(&["file", "link", "folder", "pipe", "gone"]);
        for name in ["", "..", "folder/a"] {
            picked.items.push((name.into(), Shown::Unproven));
        }
        assert_eq!(not_allowed(look(&picked)), [1, 2, 3, 5, 6, 7]);
        // Folders are chosen as folders, the one that is shown too.
        let mut picked = scratch.shown(&["folder"]);
        picked.items.push((Vec::new(), picked.folder_shown.clone()));
        picked.are_folders = true;
        assert_eq!(same(look(&picked)).items.len(), 2);
        picked.items.push((b"file".to_vec(), Shown::Unproven));
        assert_eq!(not_allowed(look(&picked)), [2]);
    }

    #[test]
    fn a_folder_that_is_gone_or_another_one_gives_nothing() {
        let scratch = Scratch::new("folder");
        let inner = Scratch(scratch.0.join("inner"));
        fs::create_dir(&inner.0).expect("a folder");
        inner.write("a");
        let picked = inner.shown(&["a"]);
        std::os::unix::fs::symlink("inner", scratch.0.join("link")).expect("a link");
        assert_eq!(same(look(&Picked { folder: scratch.0.join("link"), ..picked.clone() })).items.len(), 1);
        fs::rename(&inner.0, scratch.0.join("moved")).expect("moved");
        assert!(matches!(look(&picked), Looked::FolderUnavailable));
        fs::create_dir(&inner.0).expect("another folder");
        inner.write("a");
        if inner.proves() {
            assert!(matches!(look(&picked), Looked::FolderUnavailable));
        }
        assert!(matches!(look(&Picked { folder: inner.0.join("a"), ..picked }), Looked::FolderUnavailable));
    }

    #[test]
    fn where_nothing_proves_an_item_the_choice_goes_on() {
        let scratch = Scratch::new("unproven");
        scratch.write("a");
        let mut picked = scratch.shown(&["a"]);
        (picked.folder_shown, picked.items[0].1) = (Shown::Unproven, Shown::Unproven);
        assert_eq!(same(look(&picked)).items.len(), 1);
    }

    /// Also where nothing proves an item: in a container's temporary folder, and on the sticks a runner mounts
    /// (tests/ci/fs-volumes.sh).
    #[test]
    fn on_any_disk_a_new_name_is_free_until_something_has_it() {
        let sticks = std::env::var_os("KIT_FS_STICKS").unwrap_or_default();
        let sticks = std::env::split_paths(&sticks).filter(|p| !p.as_os_str().is_empty());
        for place in std::iter::once(std::env::temp_dir()).chain(sticks) {
            println!("a new name in {}", place.display());
            let scratch = Scratch::within(place, "any-disk");
            scratch.write("gone");
            let mut picked = scratch.shown(&["new", "gone"]);
            picked.may_be_new = true;
            fs::remove_file(scratch.0.join("gone")).expect("removed");
            assert_eq!(changed(look(&picked)), [1]);
            picked.items.pop();
            assert_eq!(same(look(&picked)).items[0].there, There::Nothing);
            scratch.write("new");
            assert_eq!(changed(look(&picked)), [0]);
        }
    }

    #[test]
    fn a_mount_is_found_from_the_kernels_list() {
        let list = b"1 0 8:1 / / rw - ext4 a rw\n2 1 0:5 / /run/media/a\\040b rw - vfat b rw\n3 1 0:6 / /home rw - btrfs c rw\n4 3 0:7 / /home/a\\134b rw - nfs d rw\n";
        for (path, mount) in [("/etc", "/"), ("/home", "/home"), ("/homes", "/"), ("/home/x/y", "/home"), ("/run/media/a b/c", "/run/media/a b"), ("/home/a\\b/c", "/home/a\\b")] {
            assert_eq!(mount_of(Path::new(path), list), Path::new(mount), "{path}");
        }
        assert_eq!(mount_of(Path::new("/a"), b""), Path::new("/"));
    }

    #[test]
    fn a_look_ends_before_the_next_item_when_nobody_waits() {
        let scratch = Scratch::new("left");
        scratch.write("a");
        scratch.write("b");
        let left = std::cell::Cell::new(1);
        assert!(super::look(&scratch.shown(&["a", "b"]), || left.replace(0) > 0).is_none() && left.get() == 0);
    }

    const STEP: Duration = Duration::from_millis(100);

    fn looks(still_after: Duration, within: Duration) -> Looks {
        Looks { under_way: Arc::default(), still_after, within }
    }

    /// There is one of these in every process, and it is not the disk of `/`.
    const OTHER: &str = "/proc";

    #[test]
    fn a_disk_that_does_not_answer_holds_up_no_other() {
        let looks = looks(STEP * 5, STEP * 100);
        let (answer, disk) = channel::<()>();
        let began = Instant::now();
        assert!(looks.run(Path::new("/"), || true, move |_| disk.recv()).is_none());
        assert!((STEP * 5..STEP * 50).contains(&began.elapsed()));
        // The next there is refused at once.
        let began = Instant::now();
        assert!(looks.run(Path::new("/"), || true, |_| ()).is_none() && began.elapsed() < STEP * 4);
        assert_eq!(looks.run(Path::new(OTHER), || true, |_| 1), Some(1));
        // Once it has answered, it is looked at again.
        answer.send(()).expect("it waits");
        while !looks.under_way.looks().is_empty() {
            std::thread::sleep(MOMENT / 50);
        }
        assert_eq!(looks.run(Path::new("/"), || true, |_| 2), Some(2));
    }

    #[test]
    fn a_look_that_gets_on_is_waited_for_and_so_is_the_one_before() {
        let looks = looks(STEP * 5, STEP * 100);
        let slow = |turn: &Turn| (0..10).all(|_| (std::thread::sleep(STEP), turn.goes_on()).1);
        let (began, waits) = channel();
        std::thread::scope(|scope| {
            // Twice as long as one may stand still.
            let first = scope.spawn(|| looks.run(Path::new("/"), || true, move |turn| (began.send(()).is_ok(), slow(turn))));
            waits.recv().expect("it began");
            assert_eq!(looks.run(Path::new("/"), || true, |_| 3), Some(3));
            assert_eq!(first.join().expect("no panic"), Some((true, true)));
        });
    }

    #[test]
    fn a_look_has_an_end_however_it_gets_on() {
        let looks = looks(STEP * 5, STEP * 10);
        let (tell, end) = channel();
        let endless = move |turn: &Turn| {
            while turn.goes_on() {
                std::thread::sleep(MOMENT / 10);
            }
            _ = tell.send(());
        };
        let began = Instant::now();
        assert!(looks.run(Path::new("/"), || true, endless).is_none());
        assert!((STEP * 10..STEP * 50).contains(&began.elapsed()));
        // It hears that nobody waits.
        assert!(end.recv_timeout(STEP * 50).is_ok());
    }

    #[test]
    fn what_is_not_wanted_any_more_is_not_waited_for() {
        let looks = looks(STEP * 50, STEP * 100);
        let (answer, disk) = channel::<()>();
        let began = Instant::now();
        let is_wanted = || began.elapsed() < STEP;
        assert!(looks.run(Path::new("/"), is_wanted, move |_| disk.recv()).is_none());
        // Nor is its turn.
        assert!(looks.run(Path::new("/"), is_wanted, |_| ()).is_none());
        assert!(began.elapsed() < STEP * 40);
        drop(answer);
    }

    #[test]
    fn no_more_than_a_few_looks_at_one_moment() {
        let looks = looks(STEP * 5, STEP * 100);
        let own = |at: usize| looks.turn(format!("/{at}").into(), Instant::now() + STEP * 100, &|| true);
        let mut turns: Vec<Turn> = (0..MAX_LOOKS).map(|at| own(at).expect("a turn")).collect();
        // Another disk's look waits for a place while one gets on, and not when all stand still.
        std::thread::scope(|scope| {
            let next = scope.spawn(|| own(MAX_LOOKS).is_some());
            std::thread::sleep(STEP);
            assert!(!next.is_finished());
            turns.pop();
            assert!(next.join().expect("no panic"));
        });
        turns.push(own(MAX_LOOKS).expect("a turn"));
        std::thread::sleep(STEP * 6);
        let began = Instant::now();
        assert!(own(MAX_LOOKS + 1).is_none() && began.elapsed() < STEP * 4);
    }
}
