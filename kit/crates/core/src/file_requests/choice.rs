//! What a person chose in a dialog, looked at once more as they confirm it, and its folder held open
//! (Linux; desktop/portal/docs/file-dialogs.md, section 5).
//!
//! The app says what its dialog showed: the folder, and each item with its identity ([`crate::fs::Identity`]).
//! The folder is opened anew, and a choice is made only when every item is still what was shown. So a file that
//! was put in another's place is never handed over unseen.
//!
//! - Where nothing proves which item it is (a USB stick, a network folder), the choice goes on: "cannot tell"
//!   is not "changed". But one that nothing proved when it was shown, and that is proved now, is another one: a
//!   disk does not learn it.
//! - What the dialog holds open ([`crate::fs::hold_entries`]) must still be what has its name, also where nothing
//!   else proves which item it is (FAT, exFAT). Once it is let go, nothing is known of it, and the folder counts
//!   as gone. What is not held is compared by what was shown, alone.
//! - A link is never an item. Any program that can write in the folder could have put it there, to a file that
//!   it may not read itself.
//! - A folder is given with all that is in it, so not every folder can be ([`may_be_given`]): never an external disk
//!   as a whole, for one. The dialog is still open here and can say so.
//!
//! A disk may never answer. [`Looks`] has one look at a time for each, waits while it gets on, and gives it up
//! once it stands still.

use std::ffi::{CStr, CString, OsStr, OsString};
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
use crate::fs::{Held, IdentityError, Room, identify_entries, identify_pinned, is_refused, mount_of, room_to_save_over};
use crate::opens::FILES_FOLDER;

/// A look that has made no step for so long stands still: a step is the folder, or one item. The service counts
/// the same steps, with the same two bounds.
const STILL_AFTER: Duration = Duration::from_secs(5);
/// For one look, the wait for its turn included.
const WITHIN: Duration = Duration::from_secs(30);
/// Looks at one moment, each at a disk of its own. One that stands still keeps its place until the disk answers.
const MAX_LOOKS: usize = 4;
/// The links in one path, as the kernel has it.
const MAX_LINKS: usize = 40;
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
    /// What the person sees as Files ([`files_folder`]).
    pub files: PathBuf,
    /// A name that nothing has may be chosen: a save.
    pub may_be_new: bool,
    /// The folder and the items as the dialog holds them: the folder first, then the items in their order. None,
    /// or no place: that one is not held.
    pub held: Vec<Option<Held>>,
}

impl Picked {
    fn held(&self, place: usize) -> Option<&Held> {
        self.held.get(place)?.as_ref()
    }
}

/// The folder that the person sees as Files. Without an account's folder, one that is not there.
pub fn files_folder() -> PathBuf {
    let account = std::env::var_os("HOME").filter(|account| !account.is_empty());
    account.map_or_else(|| "/nowhere".into(), PathBuf::from).join(FILES_FOLDER)
}

/// What a look came to. The numbers are places in [`Picked::items`].
#[derive(Debug)]
pub enum Looked {
    Same(Choice),
    /// Another item has the name by now, or none, or one where there was none.
    Changed(Vec<u32>),
    /// Items that no app can be given.
    NotAllowed(Vec<u32>),
    /// Items to be opened that the person may not read.
    NotReadable(Vec<u32>),
    /// New names that the folder's volume must not be given (FAT, exFAT, NTFS).
    NameRefused(Vec<u32>),
    /// Files to be saved over, on NTFS, with too little room for it.
    NoRoom(Vec<u32>),
    /// The same, where the volume did not say how much room it has.
    RoomUnknown(Vec<u32>),
    /// The folder is gone, is another one, or could not be opened.
    FolderUnavailable,
}

/// Looks at `picked`. It blocks for as long as the disk does. `goes_on` is asked before the folder, before each
/// item and after the last, and None is a look that did not go on.
pub fn look(picked: &Picked, goes_on: impl Fn() -> bool) -> Option<Looked> {
    look_with(picked, goes_on, || (), &Volume { is_refused, room: room_to_save_over })
}

/// What a look asks of the folder's volume, by its descriptor. The checks stand in for one of another kind.
struct Volume {
    is_refused: fn(libc::c_int, &CStr) -> bool,
    room: fn(libc::c_int, u64) -> Room,
}

/// `meanwhile` runs after an item was opened, and before its name is looked at again: where the checks put something
/// else in its place.
fn look_with(picked: &Picked, goes_on: impl Fn() -> bool, meanwhile: impl Fn(), volume: &Volume) -> Option<Looked> {
    if !goes_on() {
        return None;
    }
    // For reading: the volume's own number is not given to a descriptor that only leads to the folder. A link
    // to a folder leads into it.
    let options = libc::O_DIRECTORY | libc::O_CLOEXEC;
    let Ok(folder) = File::options().read(true).custom_flags(options).open(&picked.folder) else { return Some(Looked::FolderUnavailable) };
    let own = identify_entries(folder.as_fd(), std::iter::empty::<&OsStr>()).directory;
    if !is_same(&picked.folder_shown, &own) || picked.held(0).is_some_and(|held| !held.is_open_file(&folder)) {
        return Some(Looked::FolderUnavailable);
    }
    // Of the folder that is open, whatever led to it: nothing in a private one is handed out.
    if is_private(&folder, &picked.files) {
        return Some(Looked::NotAllowed((0..).zip(&picked.items).map(|(at, _)| at).collect()));
    }
    let (mut items, mut changed, mut not_allowed, mut not_readable, mut refused) = (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
    // The files that a save replaces, and their bytes together.
    let (mut replaced, mut bytes) = (Vec::new(), 0_u64);
    for (at, (name, shown)) in (0..).zip(&picked.items) {
        if !goes_on() {
            return None;
        }
        match look_at(&folder, name, shown, picked.held(at as usize + 1), picked, &meanwhile, volume) {
            Ok((item, size)) => {
                if let Some(size) = size {
                    replaced.push(at);
                    bytes = bytes.saturating_add(size);
                }
                items.push(item);
            }
            Err(Unfit::NameRefused) => refused.push(at),
            Err(Unfit::Released) => return Some(Looked::FolderUnavailable),
            Err(Unfit::Changed) => changed.push(at),
            Err(Unfit::NotAllowed) => not_allowed.push(at),
            Err(Unfit::NotReadable) => not_readable.push(at),
        }
    }
    if !goes_on() {
        return None;
    }
    if !not_allowed.is_empty() {
        return Some(Looked::NotAllowed(not_allowed));
    }
    if !changed.is_empty() {
        return Some(Looked::Changed(changed));
    }
    if !not_readable.is_empty() {
        return Some(Looked::NotReadable(not_readable));
    }
    if !refused.is_empty() {
        return Some(Looked::NameRefused(refused));
    }
    if !replaced.is_empty() {
        match (volume.room)(folder.as_raw_fd(), bytes) {
            Room::Enough => {}
            Room::Short => return Some(Looked::NoRoom(replaced)),
            Room::Unknown => return Some(Looked::RoomUnknown(replaced)),
        }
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
    /// The person may not read it.
    NotReadable,
    /// A new item would have a name that the volume must not be given.
    NameRefused,
    /// What the dialog held of it was let go: nothing can be said of it.
    Released,
}

/// The item `name` of `folder`, if it is one an app can be given and still the one that was `shown`, and the size of
/// a file that a save will replace.
fn look_at(folder: &File, name: &[u8], shown: &Shown, held: Option<&Held>, picked: &Picked, meanwhile: &impl Fn(), volume: &Volume) -> Result<(Item, Option<u64>), Unfit> {
    // Before the name is looked at: at an eject it may be gone, and that is not a change.
    if held.is_some_and(Held::is_released) {
        return Err(Unfit::Released);
    }
    let path = if name.is_empty() { c".".to_owned() } else { entry(name).ok_or(Unfit::NotAllowed)? };
    let found = match pin(folder, &path, libc::O_NOFOLLOW) {
        Ok(found) => found,
        Err(e) if e.raw_os_error() == Some(libc::ENOENT) => {
            let is_new = *shown == Shown::Missing && picked.may_be_new;
            return if !is_new {
                Err(Unfit::Changed)
            } else if (volume.is_refused)(folder.as_raw_fd(), &path) {
                Err(Unfit::NameRefused)
            } else {
                Ok((Item { name: name.to_vec(), there: There::Nothing, device: 0, inode: 0 }, None))
            };
        }
        Err(_) => return Err(Unfit::NotAllowed),
    };
    let facts = found.metadata().map_err(|_| Unfit::NotAllowed)?;
    if !(if picked.are_folders { facts.is_dir() } else { facts.is_file() }) {
        return Err(Unfit::NotAllowed);
    }
    // A save reads nothing of what it replaces.
    let is_unreadable = !picked.may_be_new && is_refused_to_read(&found, facts.is_dir());
    if picked.are_folders && !path_of(&found).is_ok_and(|path| may_be_given(&found, &path, &picked.files)) {
        // Where a folder that cannot be entered is, cannot be told either.
        return Err(if is_unreadable { Unfit::NotReadable } else { Unfit::NotAllowed });
    }
    meanwhile();
    // Of what is open, and not of what has its name: another item can have that for just this moment.
    if !is_same(shown, &identify_pinned(folder.as_fd(), found.as_fd())) {
        return Err(Unfit::Changed);
    }
    if let Some(held) = held.filter(|held| !held.is_open_file(&found)) {
        // Let go of during this look, or another item.
        return Err(if held.is_released() { Unfit::Released } else { Unfit::Changed });
    }
    meanwhile();
    // Its number is given to no other item while it is open, so what has the name now is the same one.
    if !pin(folder, &path, libc::O_NOFOLLOW).and_then(|again| again.metadata()).is_ok_and(|again| (again.dev(), again.ino()) == (facts.dev(), facts.ino())) {
        return Err(Unfit::Changed);
    }
    if is_unreadable {
        return Err(Unfit::NotReadable);
    }
    let (there, device, inode) = if has_lasting_numbers(&found) { (There::Item, facts.dev(), facts.ino()) } else { (There::Unnumbered, 0, 0) };
    Ok((Item { name: name.to_vec(), there, device, inode }, picked.may_be_new.then_some(facts.len())))
}

/// Whether the person may not read this open item: its bytes, or a folder's names and what is in it. Asked and not
/// tried, so nothing is opened. A failure of any other kind is no refusal: the service looks again, and has the last
/// word.
fn is_refused_to_read(item: &File, is_folder: bool) -> bool {
    let how = if is_folder { libc::R_OK | libc::X_OK } else { libc::R_OK };
    // SAFETY: the path is NUL-terminated, and the call keeps nothing.
    let answer = unsafe { libc::syscall(libc::SYS_faccessat2, item.as_raw_fd(), c"".as_ptr(), how, libc::AT_EMPTY_PATH | libc::AT_EACCESS) };
    answer != 0 && io::Error::last_os_error().raw_os_error() == Some(libc::EACCES)
}

/// The kernel's own path of what is open.
fn path_of(open: &File) -> io::Result<PathBuf> {
    std::fs::read_link(format!("/proc/self/fd/{}", open.as_raw_fd()))
}

/// Whether this open folder is in the account's folder (Home) and neither Files nor in it: Home itself, the settings,
/// the folders of apps, the Trash, and all that is in them. No app is given a file, a folder or a new name there. By
/// what it is, wherever it shows, so that no link, `..` or move leads round it. Where that cannot be told, it is.
fn is_private(folder: &File, files: &Path) -> bool {
    let id = |facts: std::fs::Metadata| (facts.dev(), facts.ino());
    let up = |from: &File| pin(from, c"..", libc::O_DIRECTORY);
    let account = files.parent().and_then(|account| std::fs::metadata(account).ok()).map(id);
    let (Some(account), Ok(mut here)) = (account, folder.metadata().map(id)) else { return true };
    // Not there, and nothing in the account's folder is in it.
    let files = std::fs::metadata(files).ok().map(id);
    let mut above = match up(folder) {
        Ok(above) => above,
        Err(_) => return true,
    };
    loop {
        if Some(here) == files {
            return false;
        }
        if here == account {
            return true;
        }
        let Ok(found) = above.metadata().map(id) else { return true };
        // The root is its own parent.
        if found == here {
            return false;
        }
        here = found;
        let Ok(parent) = up(&above) else { return true };
        above = parent;
    }
}

/// Whether an app may be given this open folder with all that is in it: one inside the person's Files, unless it is
/// hidden there, a folder on an external disk, or a disk or a share in /var/mnt and what is on it. Never Files as a
/// whole, nor what is beside it in Home: the settings, the keys, the folders of apps, the Trash. Never an external
/// disk as a whole (D456). What cannot be told is not given.
///
/// The service has the same list, and the last word (desktop/portal/docs/file-dialogs.md, section 5).
fn may_be_given(folder: &File, path: &Path, files: &Path) -> bool {
    // Folders are compared, and not their paths: more than one can lead to the same. From each its own parent is
    // opened, so no name is followed.
    let id = |facts: std::fs::Metadata| (facts.dev(), facts.ino());
    let up = |from: &File| pin(from, c"..", libc::O_DIRECTORY);
    let (Ok(files), Ok(mut here), Ok(mut above)) = (std::fs::metadata(files).map(id), folder.metadata().map(id), up(folder)) else { return false };
    // By what it is, wherever it shows. The path's own rule, below, has to agree.
    if here == files || is_a_disks_top(folder) != Some(false) {
        return false;
    }
    let mut last = Ok(path.to_owned());
    loop {
        match above.metadata().map(id) {
            Ok(found) if found == files => return last.is_ok_and(|path| path.file_name().is_some_and(|name| !name.as_bytes().starts_with(b"."))),
            // The root is its own parent.
            Ok(found) if found == here => return is_on_disk(path),
            Ok(found) => (here, last) = (found, path_of(&above)),
            Err(_) => return false,
        }
        let Ok(parent) = up(&above) else { return false };
        above = parent;
    }
}

/// Whether this open folder is the top of an external disk: the root of a mount that shows what is mounted in
/// /run/media, there or at any other place. None when that cannot be told. The kernel alone is asked, and no disk:
/// one that does not answer holds nothing up here.
fn is_a_disks_top(folder: &File) -> Option<bool> {
    let mut facts = std::mem::MaybeUninit::<libc::statx>::uninit();
    let how = libc::AT_EMPTY_PATH | libc::AT_STATX_DONT_SYNC;
    // SAFETY: the path is NUL-terminated, and `statx` writes one `statx` to the pointer, or fails.
    if unsafe { libc::statx(folder.as_raw_fd(), c"".as_ptr(), how, 0, facts.as_mut_ptr()) } != 0 {
        return None;
    }
    // SAFETY: the call succeeded, so it is filled.
    let facts = unsafe { facts.assume_init() };
    let is_root = libc::STATX_ATTR_MOUNT_ROOT as u64;
    if facts.stx_attributes_mask & is_root == 0 {
        return None;
    }
    // A folder on a disk is not, and neither is a btrfs subvolume, which is no mount.
    if facts.stx_attributes & is_root == 0 {
        return Some(false);
    }
    // Read as bytes: a mount's path need not be text.
    shows_a_disk(&std::fs::read("/proc/self/mountinfo").ok()?, mount_of(folder.as_raw_fd()).ok()?)
}

/// Of the kernel's list of mounts (proc_pid_mountinfo(5)): whether what the mount `id` shows is also what a mount in
/// /run/media shows. That is the same file system, from the same folder in it. None when the list does not have `id`.
fn shows_a_disk(mounts: &[u8], id: u64) -> Option<bool> {
    // The mount's number, its file system, the folder in that which it shows, and where.
    let lines = mounts.split(|&byte| byte == b'\n').filter_map(|line| {
        let mut fields = line.split(|&byte| byte == b' ');
        let number = std::str::from_utf8(fields.next()?).ok()?.parse::<u64>().ok()?;
        let _parent = fields.next()?;
        Some((number, (fields.next()?, fields.next()?), fields.next()?))
    });
    let (_, shown, _) = lines.clone().find(|line| line.0 == id)?;
    let mut lines = lines;
    Some(lines.any(|(_, other, place)| other == shown && place.starts_with(b"/run/media/")))
}

/// Where the disks are that a person puts in, by the path: below a disk's own folder, which is by account and name,
/// and in /var/mnt by name alone.
fn is_on_disk(folder: &Path) -> bool {
    [("/run/media", 3), ("/var/mnt", 1)].into_iter().any(|(place, least)| folder.strip_prefix(place).is_ok_and(|rest| rest.components().count() >= least))
}

/// Whether it is the item that was shown, as far as can be told.
fn is_same(shown: &Shown, now: &Result<crate::fs::Identity, IdentityError>) -> bool {
    match (shown, now) {
        (Shown::Identified(shown), Ok(now)) => now.as_bytes() == shown,
        (Shown::Unproven, now) => matches!(now, Err(IdentityError::Unavailable(_))),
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
    /// When it began, or last made a step.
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
    /// The look goes on to its next step, unless nobody waits for it.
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
    ///
    /// The turn is that of the disk the folder is on. Each link on the way there is read in the turn of its own.
    pub fn run<T: Send + 'static>(&self, at: &Path, is_wanted: impl Fn() -> bool, look: impl FnOnce(&Turn) -> T + Send + 'static) -> Option<T> {
        let until = Instant::now() + self.within;
        let mut way = Way::to(at, Mounts::read(&std::fs::read("/proc/self/mountinfo").unwrap_or_default()));
        let mut look = look;
        loop {
            let turn = self.turn(way.mount().into(), until, &is_wanted)?;
            let own = Arc::clone(&turn.look);
            let (tell, looked) = channel();
            let run = move || {
                let found = if way.follow(&turn.look.mount) { Ok(look(&turn)) } else { Err((way, look)) };
                drop(turn);
                _ = tell.send(found);
            };
            std::thread::Builder::new().name("kit-pin".into()).spawn(run).ok()?;
            let found = loop {
                match looked.recv_timeout(MOMENT.min(self.still_after)) {
                    Ok(found) => break found,
                    Err(RecvTimeoutError::Timeout) if is_wanted() && !self.is_still(&own) && Instant::now() < until => {}
                    Err(_) => {
                        own.is_left.store(true, Ordering::Relaxed);
                        return None;
                    }
                }
            };
            match found {
                Ok(found) => return Some(found),
                Err(next) => (way, look) = next,
            }
        }
    }

    /// The turn for `mount`, waited for while the looks before it get on.
    fn turn(&self, mount: PathBuf, until: Instant, is_wanted: &impl Fn() -> bool) -> Option<Turn> {
        let mut looks = self.under_way.looks();
        loop {
            if !is_wanted() || Instant::now() >= until {
                return None;
            }
            let before = looks.iter().find(|look| look.mount == mount);
            if before.is_none() && looks.len() < MAX_LOOKS {
                break;
            }
            // For its own disk, or for any place.
            let is_stuck = before.map_or_else(|| looks.iter().all(|look| self.is_still(look)), |look| self.is_still(look));
            if is_stuck {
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

/// Where each mount begins, from the kernel's list of them (proc_pid_mountinfo(5)): no disk is asked. The paths have
/// no link in them.
struct Mounts(Vec<PathBuf>);

impl Mounts {
    fn read(list: &[u8]) -> Mounts {
        Mounts(list.split(|&b| b == b'\n').filter_map(|line| line.split(|&b| b == b' ').nth(4)).map(unescaped).collect())
    }

    /// The one that `path` is on, as it is written.
    fn of(&self, path: &Path) -> &Path {
        self.0.iter().filter(|point| path.starts_with(point)).max_by_key(|point| point.as_os_str().len()).map_or(Path::new("/"), PathBuf::as_path)
    }
}

/// The way to a folder, whose path may lead through links to another disk than the one it begins on. A link is
/// read from the disk that has it, and nothing is asked of the disk that it leads to.
///
/// Several mounts of one disk are several disks here: four that do not answer take every place there is.
struct Way {
    mounts: Mounts,
    /// So far, without a link.
    known: PathBuf,
    /// The names after it, the next one last.
    rest: Vec<OsString>,
    links: usize,
}

impl Way {
    fn to(path: &Path, mounts: Mounts) -> Way {
        let mut way = Way { mounts, known: PathBuf::new(), rest: Vec::new(), links: 0 };
        way.enter(path);
        way
    }

    fn enter(&mut self, path: &Path) {
        self.known = self.mounts.of(path).into();
        let names: Vec<_> = path.strip_prefix(&self.known).unwrap_or(path).components().map(|name| name.as_os_str().to_owned()).collect();
        self.rest.extend(names.into_iter().rev());
    }

    fn mount(&self) -> &Path {
        self.mounts.of(&self.known)
    }

    /// Goes on over the mount `on`, the one it is at. True: it ends there. False: it leads to another, which is
    /// where it is now.
    fn follow(&mut self, on: &Path) -> bool {
        while let Some(name) = self.rest.pop() {
            let next = if name == ".." { self.known.parent().unwrap_or(&self.known).into() } else { self.known.join(name) };
            // What is mounted at a name is no link, and to ask would be to ask its disk.
            let is_asked = self.mounts.of(&next) == on && self.links < MAX_LINKS;
            match is_asked.then(|| std::fs::read_link(&next).ok()).flatten() {
                Some(target) => {
                    self.links += 1;
                    self.enter(&self.known.join(target));
                }
                None => self.known = next,
            }
            if self.mount() != on {
                return false;
            }
        }
        true
    }
}

/// A blank, a tab, a line break and a backslash are written as `\` and three octal digits.
fn unescaped(mut text: &[u8]) -> PathBuf {
    let mut path = Vec::new();
    while let Some((&first, rest)) = text.split_first() {
        let code = rest.first_chunk::<3>().filter(|_| first == b'\\').and_then(|digits| u8::from_str_radix(std::str::from_utf8(digits).ok()?, 8).ok());
        path.push(code.unwrap_or(first));
        text = if code.is_some() { &rest[3..] } else { rest };
    }
    PathBuf::from(OsString::from_vec(path))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fs::{Holds, Identities, NTFS, Ticket, hold_entries, room_in, windows_refuses};
    use std::fs;
    use std::process::Command;
    use std::sync::mpsc::channel;

    const REAL: Volume = Volume { is_refused, room: room_to_save_over };

    /// A volume that takes names and has room as NTFS does, with `free` bytes.
    fn ntfs(free: Option<u64>) -> impl Fn(&Picked) -> Looked {
        // A function pointer takes no closure that holds anything, so the free bytes come by a thread's own cell.
        thread_local!(static FREE: std::cell::Cell<Option<u64>> = const { std::cell::Cell::new(None) });
        FREE.set(free);
        let is_refused = |_, name: &CStr| windows_refuses(NTFS, name.to_bytes());
        let room = |_, replaced| room_in(FREE.get(), replaced);
        move |picked| look_with(picked, || true, || (), &Volume { is_refused, room }).expect("it goes on")
    }

    #[test]
    fn a_new_name_that_the_volume_must_not_have_is_said() {
        let scratch = Scratch::new("names");
        // Put there by other means: the stand-in is of the rules, not of the disk.
        scratch.write("old?.txt");
        let mut picked = scratch.shown(&["a", "what?.txt", "old?.txt", "con.txt"]);
        picked.may_be_new = true;
        let look = ntfs(Some(u64::MAX));
        assert!(matches!(look(&picked), Looked::NameRefused(items) if items == [1, 3]));
        // One that is there already can be saved over, whatever it is called.
        let mut old = scratch.shown(&["old?.txt"]);
        old.may_be_new = true;
        same(look(&old));
    }

    #[test]
    fn a_save_over_a_file_looks_for_room() {
        let scratch = Scratch::new("room");
        fs::write(scratch.0.join("a"), vec![0; 3 << 20]).expect("a file");
        fs::write(scratch.0.join("b"), vec![0; 2 << 20]).expect("a file");
        let mut picked = scratch.shown(&["a", "new", "b"]);
        picked.may_be_new = true;
        // Both files that are replaced, and what is kept free beside them.
        assert!(matches!(ntfs(Some((5 << 20) + (8 << 20) - 1))(&picked), Looked::NoRoom(items) if items == [0, 2]));
        same(ntfs(Some((5 << 20) + (8 << 20)))(&picked));
        assert!(matches!(ntfs(None)(&picked), Looked::RoomUnknown(items) if items == [0, 2]));
        // Nothing is replaced: a file that is only opened, or a new one.
        same(ntfs(Some(0))(&scratch.shown(&["a"])));
        let mut new = scratch.shown(&["new"]);
        new.may_be_new = true;
        same(ntfs(Some(0))(&new));
    }

    /// A look to its end.
    fn look(picked: &Picked) -> Looked {
        super::look(picked, || true).expect("it goes on")
    }

    fn known(now: Result<crate::fs::Identity, IdentityError>) -> Shown {
        match now {
            Ok(identity) => Shown::Identified(identity.as_bytes().to_vec()),
            Err(IdentityError::Missing) => Shown::Missing,
            Err(_) => Shown::Unproven,
        }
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
        fn shown<N: AsRef<OsStr>>(&self, names: &[N]) -> Picked {
            let folder = File::open(&self.0).expect("the folder");
            let Identities { directory, entries } = identify_entries(folder.as_fd(), names);
            let items = names.iter().map(|name| name.as_ref().as_bytes().to_vec()).zip(entries.into_iter().map(known)).collect();
            // So that the folder itself can be given too.
            let home = self.0.parent().expect("its place").into();
            Picked { folder: self.0.clone(), folder_shown: known(directory), items, are_folders: false, files: home, may_be_new: false, held: Vec::new() }
        }

        /// `picked`, of this folder, with the folder and the items held where the disk keeps them.
        fn held(&self, picked: &Picked) -> Picked {
            let folder = File::open(&self.0).expect("the folder");
            let ticket = Ticket::new(folder.as_fd()).expect("a place in line");
            let names = picked.items.iter().map(|(name, _)| OsStr::from_bytes(name));
            let Holds { directory, entries } = hold_entries(&ticket, folder.as_fd(), names);
            let held = std::iter::once(directory).chain(entries).map(Result::ok).collect();
            Picked { held, ..picked.clone() }
        }

        /// Whether this disk proves which item is which. On one that does not, what depends on it is not checked.
        fn proves(&self) -> bool {
            matches!(self.shown(&[""; 0]).folder_shown, Shown::Identified(_))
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
        assert_eq!(same(look(&scratch.shown(&[OsStr::from_bytes(name)]))).items[0].name, name);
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

    /// Also where nothing proves which file it is: its number says it, the first one being open.
    #[test]
    fn on_any_disk_a_file_put_there_during_the_look_is_said() {
        for scratch in anywhere("race") {
            let path = scratch.write("a");
            let replace = || fs::rename(scratch.write("other"), &path).expect("replaced");
            assert_eq!(changed(look_with(&scratch.shown(&["a"]), || true, replace, &REAL).expect("it goes on")), [0]);
            assert_eq!(same(look(&scratch.shown(&["a"]))).items.len(), 1);
        }
    }

    #[test]
    fn a_file_that_gives_its_name_back_for_a_moment_is_not_the_one_that_was_shown() {
        let scratch = Scratch::new("swap");
        let (path, aside, between) = (scratch.write("a"), scratch.0.join("aside"), scratch.0.join("between"));
        let picked = scratch.shown(&["a"]);
        // Another has the name as the look begins and as it ends, and not in between.
        fs::rename(&path, &aside).expect("moved");
        scratch.write("a");
        let swap = || {
            for (from, to) in [(&path, &between), (&aside, &path), (&between, &aside)] {
                fs::rename(from, to).expect("moved");
            }
        };
        if scratch.proves() {
            assert_eq!(changed(look_with(&picked, || true, swap, &REAL).expect("it goes on")), [0]);
        }
    }

    #[test]
    fn what_cannot_be_read_is_said_and_a_save_over_it_is_not_held_up() {
        use std::os::unix::fs::PermissionsExt;
        // SAFETY: it only answers.
        assert_ne!(unsafe { libc::geteuid() }, 0, "root reads everything: run this as a person");
        let scratch = Scratch::new("unreadable");
        let set = |name: &str, mode| fs::set_permissions(scratch.0.join(name), fs::Permissions::from_mode(mode)).expect("a mode");
        let unreadable = |looked: Looked| if let Looked::NotReadable(items) = looked { items } else { panic!("{looked:?}") };
        for (name, mode) in [("open", 0o600), ("closed", 0o000), ("write-only", 0o200)] {
            scratch.write(name);
            set(name, mode);
        }
        let files = scratch.shown(&["open", "closed", "write-only"]);
        assert_eq!(unreadable(look(&files)), [1, 2]);
        assert_eq!(same(look(&scratch.shown(&["open"]))).items.len(), 1);
        assert_eq!(same(look(&Picked { may_be_new: true, ..files })).items.len(), 3);
        // A folder is read when its names are, and what is in it.
        for (name, mode) in [("folder", 0o700), ("no-names", 0o300), ("no-way-in", 0o600)] {
            fs::create_dir(scratch.0.join(name)).expect("a folder");
            set(name, mode);
        }
        let folders = Picked { are_folders: true, ..scratch.shown(&["folder", "no-names", "no-way-in"]) };
        assert_eq!(unreadable(look(&folders)), [1, 2]);
        // What changed is said first: it is another item that would be read.
        let mut gone = scratch.shown(&["closed", "open"]);
        fs::remove_file(scratch.0.join("open")).expect("removed");
        gone.items.swap(0, 1);
        assert_eq!(changed(look(&gone)), [0]);
        set("no-names", 0o700);
        set("no-way-in", 0o700);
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
        // Home is not given as a whole. A file needs no such leave.
        let home = Picked { files: scratch.0.clone(), ..picked };
        assert_eq!(not_allowed(look(&home)), [1, 2]);
        assert_eq!(same(look(&Picked { files: scratch.0.clone(), ..scratch.shown(&["file"]) })).items.len(), 1);
    }

    /// The service's own check of its list has the same cases (desktop/portal/src/dialogs/look.rs).
    #[test]
    fn only_folders_that_are_the_persons_are_given() {
        let account = Scratch::new("account");
        let home = account.0.join("files");
        for folder in ["files/Photos/.git", "files/.hidden/in it", "config/keys", "apps/org.example.App"] {
            fs::create_dir_all(account.0.join(folder)).expect("a folder");
        }
        let open = |path: &Path| File::options().read(true).custom_flags(libc::O_PATH | libc::O_DIRECTORY).open(path).expect("a folder");
        let given = |folder: &File, home: &Path| may_be_given(folder, &path_of(folder).expect("its path"), home);
        let is_given = |path: &Path, home: &Path| given(&open(path), home);
        for (folder, expected) in [
            ("files/Photos", true),
            ("files/Photos/.git", true),
            ("files/.hidden", false),
            ("files/.hidden/in it", false),
            ("files", false),
            (".", false),
            ("config", false),
            ("config/keys", false),
            ("apps/org.example.App", false),
        ] {
            assert_eq!(is_given(&account.0.join(folder), &home), expected, "{folder}");
        }
        for folder in ["/", "/usr", "/usr/share", "/etc", "/proc", "/tmp"] {
            assert!(!is_given(Path::new(folder), &home), "{folder}");
        }
        assert!(!is_given(&home.join("Photos"), &account.0.join("no home")), "with no Home, nothing is in it");
        // Home can also be reached through a disk that is mounted a second time, or be on one.
        assert!(!may_be_given(&open(&home), Path::new("/run/media/anna/DISK/files"), &home), "Home itself, whatever its path");
        assert!(may_be_given(&open(&account.0), Path::new("/run/media/anna/DISK/folder"), &home), "on a disk");
        assert!(!may_be_given(&open(&account.0), Path::new("/run/media/anna/DISK"), &home), "a disk's own place");
        // The account's folder can have a link above it, as /home is one to /var/home.
        let beside = Scratch::new("beside");
        std::os::unix::fs::symlink(&account.0, beside.0.join("home")).expect("a link");
        assert!(is_given(&home.join("Photos"), &beside.0.join("home/files")) && !is_given(&home, &beside.0.join("home/files")));
        // What is open is judged, and not the name that it had.
        let photos = open(&home.join("Photos"));
        fs::rename(home.join("Photos"), home.join(".Photos")).expect("moved");
        assert!(!given(&photos, &home), "it is a hidden one now");
    }

    /// Home as it is laid out: `files`, and beside it what no app is given. A link in Files leads to each of those,
    /// and `..` does.
    #[test]
    fn nothing_of_home_outside_files_is_handed_out() {
        let account = Scratch::new("private");
        let home = account.0.join("files");
        for folder in ["files/Trips", "apps/org.example.App", "config/desktop", "trash/files/Old", "trash/info"] {
            fs::create_dir_all(account.0.join(folder)).expect("a folder");
        }
        let chosen = |folder: &Path, names: &[&str], may_be_new| {
            // A `Scratch` takes its folder away with it: not this one.
            let it = std::mem::ManuallyDrop::new(Scratch(folder.into()));
            let picked = it.shown(names);
            look(&Picked { files: home.clone(), may_be_new, ..picked })
        };
        let places = ["", "apps", "apps/org.example.App", "config", "config/desktop", "trash", "trash/files", "trash/files/Old", "trash/info"];
        for (at, place) in places.into_iter().enumerate() {
            let place = account.0.join(place);
            fs::write(place.join("secret"), "secret").expect("a file");
            let link = home.join(format!("way{at}"));
            std::os::unix::fs::symlink(&place, &link).expect("a link");
            let dots = home.join("Trips/../..").join(place.strip_prefix(&account.0).expect("below"));
            for path in [&place, &link, &dots] {
                assert_eq!(not_allowed(chosen(path, &["secret"], false)), [0], "{path:?}");
                assert_eq!(not_allowed(chosen(path, &["secret", "new"], true)), [0, 1], "{path:?}, saved");
                let folder = Picked { folder: path.clone(), folder_shown: Shown::Unproven, items: vec![(Vec::new(), Shown::Unproven)], are_folders: true, files: home.clone(), may_be_new: false, held: Vec::new() };
                assert!(!matches!(look(&folder), Looked::Same(_)), "{path:?}, as a folder");
            }
        }

        // What is in Files is given as ever, and no longer once it is in the Trash.
        let trips = home.join("Trips");
        fs::write(trips.join("map"), "map").expect("a file");
        same(chosen(&trips, &["map"], false));
        same(chosen(&home, &["new"], true));
        fs::rename(&trips, account.0.join("trash/files/Trips")).expect("moved");
        assert_eq!(not_allowed(chosen(&account.0.join("trash/files/Trips"), &["map"], false)), [0]);
    }

    #[test]
    fn a_path_of_a_disk_is_below_its_own_folder() {
        for yes in ["/run/media/anna/STICK/DCIM", "/run/media/anna/STICK/DCIM/a", "/var/mnt/nas", "/var/mnt/nas/a"] {
            assert!(is_on_disk(Path::new(yes)), "{yes}");
        }
        for no in ["/", "/run", "/run/media", "/run/media/anna", "/run/media/anna/STICK", "/run/mediator/anna/STICK/a", "/var/mnt", "/var/lib/a/b"] {
            assert!(!is_on_disk(Path::new(no)), "{no}");
        }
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
        // The kernel's own files prove nothing.
        let picked = Picked { folder: "/proc/self".into(), folder_shown: Shown::Unproven, items: vec![(b"status".to_vec(), Shown::Unproven)], are_folders: false, files: "/usr/nowhere".into(), may_be_new: false, held: Vec::new() };
        assert_eq!(same(look(&picked)).items[0].there, There::Unnumbered);
        // What is proved now was not there when nothing could be: another disk, or another item.
        let scratch = Scratch::new("unproven");
        scratch.write("a");
        let shown = scratch.shown(&["a"]);
        if scratch.proves() {
            assert_eq!(changed(look(&Picked { items: vec![(b"a".to_vec(), Shown::Unproven)], ..shown.clone() })), [0]);
            assert!(matches!(look(&Picked { folder_shown: Shown::Unproven, ..shown }), Looked::FolderUnavailable));
        }
    }

    fn sticks() -> Vec<PathBuf> {
        let sticks = std::env::var_os("KIT_FS_STICKS").unwrap_or_default();
        std::env::split_paths(&sticks).filter(|p| !p.as_os_str().is_empty()).collect()
    }

    /// One folder on each disk at hand, whether or not it proves an item: in memory, in the temporary folder (a
    /// container's does not), and on the sticks a runner mounts (tests/ci/fs-volumes.sh).
    fn anywhere(tag: &str) -> Vec<Scratch> {
        let others = std::iter::once(std::env::temp_dir()).chain(sticks()).map(|place| Scratch::within(place, &format!("{tag}-any")));
        std::iter::once(Scratch::new(tag)).chain(others).collect()
    }

    #[test]
    fn on_any_disk_a_new_name_is_free_until_something_has_it() {
        for scratch in anywhere("free") {
            println!("a new name in {}", scratch.0.display());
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
    fn on_any_disk_what_is_held_must_still_have_its_name() {
        for scratch in anywhere("held") {
            scratch.write("a");
            scratch.write("b");
            let shown = scratch.shown(&["a", "b"]);
            let picked = scratch.held(&shown);
            if !picked.held.iter().all(Option::is_some) {
                // A stick keeps what is held: without it nothing would be checked there.
                assert!(!sticks().iter().any(|stick| scratch.0.starts_with(stick)), "not held in {}", scratch.0.display());
                println!("nothing is held in {}", scratch.0.display());
                continue;
            }
            println!("held in {}", scratch.0.display());
            assert_eq!(same(look(&picked)).items.len(), 2);
            // Another file takes the name, for an Open and for a Save over a file.
            fs::rename(scratch.write("new"), scratch.0.join("b")).expect("replaced");
            for may_be_new in [false, true] {
                assert_eq!(changed(look(&Picked { may_be_new, ..picked.clone() })), [1]);
            }
            // What is not held is compared by what was shown, alone.
            let mut partly = picked.clone();
            partly.held[2] = None;
            for without in [shown, partly] {
                if scratch.proves() {
                    assert_eq!(changed(look(&without)), [1]);
                } else {
                    assert_eq!(same(look(&without)).items.len(), 2);
                }
            }
            // One that was let go says nothing: the folder counts as gone, and no file as changed.
            for place in [0, 2] {
                scratch.write("b");
                let picked = scratch.held(&scratch.shown(&["a", "b"]));
                picked.held[place].as_ref().expect("held").release();
                assert!(matches!(look(&picked), Looked::FolderUnavailable), "{place}");
                fs::remove_file(scratch.0.join("b")).expect("removed");
                assert!(matches!(look(&picked), Looked::FolderUnavailable), "{place}");
            }
            // Another folder under the same name is not the one that is held.
            let inner = Scratch(scratch.0.join("inner"));
            fs::create_dir(&inner.0).expect("a folder");
            inner.write("a");
            let picked = inner.held(&inner.shown(&["a"]));
            fs::rename(&inner.0, scratch.0.join("moved")).expect("moved");
            fs::create_dir(&inner.0).expect("another folder");
            inner.write("a");
            assert!(matches!(look(&picked), Looked::FolderUnavailable));
        }
    }

    #[test]
    fn a_disks_top_is_told_from_the_kernels_list() {
        let list = b"1 0 8:1 / / rw - ext4 a rw\n2 1 8:2 / /run/media/anna/My\\040Stick rw - vfat b rw\n3 1 8:2 / /home/a/Stick rw - vfat b rw\n\
            4 1 8:2 /DCIM /home/a/DCIM rw - vfat b rw\n5 1 0:7 / /var/mnt/\xff rw - nfs d rw\n6 1 0:9 /@disk /run/media/anna/B rw - btrfs e rw\n7 1 0:9 /@disk /mnt rw - btrfs e rw\n";
        for (id, expected) in [(1, Some(false)), (2, Some(true)), (3, Some(true)), (4, Some(false)), (5, Some(false)), (6, Some(true)), (7, Some(true)), (8, None), (0, None)] {
            assert_eq!(shows_a_disk(list, id), expected, "{id}");
        }
    }

    /// The disks are real mounts, in a user and a mount namespace of their own, in which the test runs itself again.
    /// Where a system refuses that, the test says UNJUDGED; with KIT_MOUNTS set (tests/ci/fs-volumes.sh), it fails.
    #[test]
    fn an_external_disk_is_never_given_whole() {
        const INSIDE: &str = "KIT_IN_A_NAMESPACE";
        if std::env::var_os(INSIDE).is_none() {
            let namespace = ["--user", "--map-root-user", "--mount"];
            if !Command::new("unshare").args(namespace).arg("true").status().is_ok_and(|status| status.success()) {
                assert!(std::env::var_os("KIT_MOUNTS").is_none(), "no namespace of its own can be made");
                // Past the test runner, which keeps what a test prints.
                let said = format_args!("UNJUDGED an_external_disk_is_never_given_whole: no namespace of its own can be made here\n");
                _ = std::io::Write::write_fmt(&mut std::io::stderr(), said);
                return;
            }
            let module = module_path!().split_once("::").map_or("", |(_, module)| module);
            let name = format!("{module}::an_external_disk_is_never_given_whole");
            let run = Command::new("unshare").args(namespace).arg(std::env::current_exe().expect("this program")).args(["--exact", &name, "--nocapture"]).env(INSIDE, "1").output().expect("it runs");
            let said = String::from_utf8_lossy(&run.stdout);
            assert!(run.status.success() && said.contains("1 passed"), "{said}{}", String::from_utf8_lossy(&run.stderr));
            return;
        }

        let mount = |arguments: &[&str], place: &Path| {
            fs::create_dir_all(place).expect("a folder to mount on");
            assert!(Command::new("mount").args(arguments).arg(place).status().is_ok_and(|status| status.success()), "mount {arguments:?} {place:?}");
        };
        let account = Scratch::new("disks");
        let home = account.0.join("files");
        fs::create_dir(&home).expect("Home");
        let at = |place: &str| place.strip_prefix("~/").map_or_else(|| PathBuf::from(place), |rest| home.join(rest));
        let open = |path: &Path| File::options().read(true).custom_flags(libc::O_PATH | libc::O_DIRECTORY).open(path).expect("a folder");
        let is_given = |path: &Path| {
            let folder = open(path);
            may_be_given(&folder, &path_of(&folder).expect("its path"), &home)
        };
        let mut asked = 0;
        for line in include_str!("disk-folders.txt").lines().filter(|line| !line.is_empty() && !line.starts_with('#')) {
            match line.split(' ').collect::<Vec<_>>()[..] {
                ["tmpfs", place] => mount(&["-t", "tmpfs", "none"], &at(place)),
                ["dir", place] => fs::create_dir(at(place)).expect("a folder"),
                ["bind", from, to] => mount(&["--bind", from], &at(to)),
                [word @ ("yes" | "no"), place] => {
                    assert_eq!(is_given(&at(place)), word == "yes", "{place}");
                    asked += 1;
                }
                _ => panic!("{line}"),
            }
        }
        assert!(asked > 10);

        // A btrfs subvolume on a disk is a folder of it, where a volume with one is given (tests/ci/fs-volumes.sh).
        if let Ok(volume) = std::env::var("KIT_FS_SUBVOLUME") {
            let (volume, subvolume) = volume.split_once(':').expect("a volume and a subvolume of it");
            let disk = Path::new("/run/media/anna/BTRFS");
            mount(&["--bind", volume], disk);
            assert_ne!(fs::metadata(disk.join(subvolume)).expect("the subvolume").dev(), fs::metadata(disk).expect("the disk").dev());
            assert!(!is_given(disk) && is_given(&disk.join(subvolume)));
        }

        // The whole look: the disk is not allowed, and a file at its top is opened and saved as before.
        let stick = Scratch(PathBuf::from("/run/media/anna/STICK"));
        stick.write("file");
        let mut folders = stick.shown(&[""; 0]);
        folders.items.push((Vec::new(), folders.folder_shown.clone()));
        folders.are_folders = true;
        folders.files.clone_from(&home);
        assert_eq!(not_allowed(look(&folders)), [0]);
        let mut folders = stick.shown(&["DCIM"]);
        folders.are_folders = true;
        folders.files.clone_from(&home);
        assert_eq!(same(look(&folders)).items.len(), 1);
        let mut files = stick.shown(&["file", "new"]);
        files.files.clone_from(&home);
        files.may_be_new = true;
        assert_eq!(same(look(&files)).items.len(), 2);
    }

    #[test]
    fn a_mount_is_found_from_the_kernels_list() {
        let list = b"1 0 8:1 / / rw - ext4 a rw\n2 1 0:5 / /run/media/a\\040b rw - vfat b rw\n3 1 0:6 / /home rw - btrfs c rw\n4 3 0:7 / /home/a\\134b rw - nfs d rw\n";
        for (path, mount) in [("/etc", "/"), ("/home", "/home"), ("/homes", "/"), ("/home/x/y", "/home"), ("/run/media/a b/c", "/run/media/a b"), ("/home/a\\b/c", "/home/a\\b")] {
            assert_eq!(Mounts::read(list).of(Path::new(path)), Path::new(mount), "{path}");
        }
        assert_eq!(Mounts::read(b"").of(Path::new("/a")), Path::new("/"));
    }

    #[test]
    fn a_way_goes_through_links_from_disk_to_disk() {
        let scratch = Scratch::new("way");
        let at = |path: &str| scratch.0.join(path);
        fs::create_dir_all(at("disk/user")).expect("folders");
        // What it leads to is not there: it is never asked. Nor is a mount for a link at its own place: `stick` has
        // one here, to be seen if it is read.
        for (link, to) in [("disk/user/share", at("share/deep")), ("disk/near", "../share/b".into()), ("home", "disk/user".into()), ("disk/loop", "loop".into()), ("stick", "home".into())] {
            std::os::unix::fs::symlink(to, at(link)).expect("a link");
        }
        let way = |path: &str| {
            let mut way = Way::to(&at(path), Mounts(vec!["/".into(), at("disk"), at("share"), at("stick")]));
            let mut turns = vec![way.mount().to_path_buf()];
            while !way.follow(turns.last().expect("one")) {
                turns.push(way.mount().into());
            }
            (turns, way.known)
        };
        let root = PathBuf::from("/");
        assert_eq!(way("disk/user/a"), (vec![at("disk")], at("disk/user/a")));
        assert_eq!(way("disk/user/share/a"), (vec![at("disk"), at("share")], at("share/deep/a")));
        assert_eq!(way("home/share"), (vec![root.clone(), at("disk"), at("share")], at("share/deep")));
        assert_eq!(way("disk/near"), (vec![at("disk"), root.clone(), at("share")], at("share/b")));
        assert_eq!(way("disk/user/../../x"), (vec![at("disk"), root.clone()], at("x")));
        assert_eq!(way("disk/../stick/a"), (vec![at("disk"), root, at("stick")], at("stick/a")));
        assert_eq!(way("disk/loop/a"), (vec![at("disk")], at("disk/loop/a")));
    }

    #[test]
    fn a_disk_behind_a_link_does_not_hold_up_the_one_that_has_the_link() {
        let scratch = Scratch::new("behind");
        let link = scratch.0.join("link");
        std::os::unix::fs::symlink(OTHER, &link).expect("a link");
        let looks = looks(STEP * 5, STEP * 100);
        let (answer, disk) = channel::<()>();
        assert!(looks.run(&link, || true, move |_| disk.recv()).is_none());
        assert_eq!(looks.run(&scratch.0, || true, |_| 1), Some(1));
        assert!(looks.run(Path::new(OTHER), || true, |_| ()).is_none());
        drop(answer);
    }

    #[test]
    fn a_look_says_each_of_its_steps_and_ends_at_the_one_that_nobody_waits_for() {
        let scratch = Scratch::new("left");
        scratch.write("a");
        scratch.write("b");
        let shown = scratch.shown(&["a", "b"]);
        let steps = std::cell::Cell::new(0);
        let until = |last: u32| {
            steps.set(0);
            let looked = super::look(&shown, || steps.replace(steps.get() + 1) + 1 < last);
            (looked.is_some(), steps.get())
        };
        // The folder, each item, and the end of the last.
        assert_eq!(until(9), (true, 4));
        for last in 1..=4 {
            assert_eq!(until(last), (false, last));
        }
        // It is not wanted before the folder is opened.
        assert!(super::look(&Picked { folder: "/not/there".into(), ..shown.clone() }, || false).is_none());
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
        // And it takes no place, where one is free.
        assert!(looks.turn("/free".into(), Instant::now() + STEP * 100, &|| false).is_none());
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
