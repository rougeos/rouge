//! Items held open, to know later whether a name still leads to the same one (packages/fs/README.md).
//! A weaker proof than a lasting identity (`identity.rs`): it says nothing once the item is let go,
//! and nothing that can be kept. It is what a FAT or an exFAT stick can give.
//!
//! An item is held by a descriptor that only leads to it (`O_PATH | O_NOFOLLOW`: nothing of it is
//! read, no pipe or device is opened). While it is held the system keeps the item's number for it,
//! so what has that number on that mount is that item:
//!
//! - btrfs, ext4, XFS and the memory file system free a number only once nothing has the item open.
//! - FAT and exFAT have no numbers on the disk. The system makes one up for each item it has in
//!   memory, from a counter that skips every number in use (`iunique`), and an item that is removed
//!   stays in memory, under its number, for as long as it is held. So a new item never gets it, also
//!   where it is given the removed one's place on the disk (read in the sources of `fs/fat` and
//!   `fs/exfat`; `made_again_under_its_name_is_another_item` checks it).
//!
//! Compared are the mount, the device and the number. The mount says which volume, mounted when: a
//! held item keeps its mount, so no other mount gets its number meanwhile.
//!
//! **What is held keeps its volume busy.** [`release_held`] lets go of all of it on one volume.
//!
//! - macOS has no such descriptor. On APFS an item is held as its identity, which holds no volume
//!   busy; elsewhere nothing is held.
//!
//! It blocks, as `std::fs` does.

use std::collections::BTreeMap;
use std::ffi::{CStr, OsStr};
use std::fs::File;
use std::io;
use std::os::fd::{AsRawFd, BorrowedFd};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError, Weak};

use super::identity::IdentityError;
#[cfg(target_os = "linux")]
use super::identity::Unavailable;
use super::{entry_name, stat_at};

/// An item that is held, until it is released or the last clone is dropped.
#[derive(Debug, Clone)]
pub struct Held(Arc<Mutex<Option<Kept>>>);

#[derive(Debug)]
struct Kept {
    place: Place,
    /// The mount, for [`release_held`].
    mount: u64,
    /// What keeps the number: None on macOS, where the identity is the proof.
    _pin: Option<Pin>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Place {
    /// The mount, the device and the number: true only while the item is pinned.
    Number(u64, u64, u64),
    #[cfg_attr(target_os = "linux", allow(dead_code))]
    Identity(super::Identity),
}

/// Which item an operation means, where another can have come under its name.
#[derive(Debug, Clone, Copy)]
pub enum Item<'a> {
    /// The lasting identity it had ([`identify_entries`]).
    ///
    /// [`identify_entries`]: super::identify_entries
    Identity(&'a [u8]),
    /// The one that is held. Released, it proves nothing.
    Held(&'a Held),
}

/// How the held item compares with what has a name now.
#[derive(Debug)]
pub enum Still {
    Same,
    /// Another item has the name, or nothing proves which one does.
    Other,
    /// No entry has the name.
    Missing,
    /// The item was let go: nothing is known of it any more.
    Released,
    /// The system could not say: its own error, which names no path.
    Failed(io::Error),
}

/// The answers for the directory and for each name, in the order given.
#[derive(Debug)]
pub struct Holds {
    pub directory: Result<Held, IdentityError>,
    pub entries: Vec<Result<Held, IdentityError>>,
}

impl Held {
    fn state(&self) -> MutexGuard<'_, Option<Kept>> {
        lock(&self.0)
    }

    /// One that was let go already: it proves nothing.
    pub fn released() -> Held {
        Held(Arc::new(Mutex::new(None)))
    }

    pub fn release(&self) {
        // Closed after the lock is free: the last close of a removed file can take a while.
        let item = self.state().take();
        drop(item);
    }

    /// Whether what has `name` in `directory` now is the held item; without a name, whether the open
    /// `directory` itself is.
    pub fn is_at(&self, directory: BorrowedFd<'_>, name: Option<&OsStr>) -> Still {
        let name = match name.map(entry_name) {
            None => None,
            Some(Some(name)) => Some(name),
            // No entry has a name that is none.
            Some(None) => return Still::Missing,
        };
        // Kept locked through the look, so that a release does not free the number in between.
        let state = self.state();
        let Some(item) = state.as_ref() else {
            return Still::Released;
        };
        let found = match &item.place {
            Place::Number(..) => number(directory.as_raw_fd(), name.as_deref()),
            Place::Identity(_) => identity(directory, name.as_deref()),
        };
        match found {
            Ok(found) if found == item.place => Still::Same,
            Ok(_) => Still::Other,
            Err(e) if e.raw_os_error() == Some(libc::ENOENT) => Still::Missing,
            Err(e) => Still::Failed(e),
        }
    }

    /// Whether it was let go, by its holder or by a release of its volume.
    pub fn is_released(&self) -> bool {
        self.state().is_none()
    }

    /// Whether the open `file` is the held item: false once it is released.
    pub fn is_open_file(&self, file: &File) -> bool {
        let state = self.state();
        let found = match state.as_ref().map(|item| &item.place) {
            None => return false,
            Some(Place::Number(..)) => opened(file.as_raw_fd()),
            Some(Place::Identity(_)) => super::identify_open(std::os::fd::AsFd::as_fd(file)).map(Place::Identity).map_err(|_| io::ErrorKind::Other.into()),
        };
        found.is_ok_and(|found| state.as_ref().is_some_and(|item| item.place == found))
    }
}

/// The mount, the device and the number of what has `name` in `directory`, or of the directory.
// `st_dev` and `st_ino` have other types on macOS.
#[allow(clippy::unnecessary_cast)]
fn number(directory: libc::c_int, name: Option<&CStr>) -> io::Result<Place> {
    let stat = stat_at(directory, name.unwrap_or(c"."))?;
    // An entry with a volume mounted on it shows that volume's device and number: never the held ones.
    Ok(Place::Number(mount_of(directory)?, stat.st_dev as u64, stat.st_ino as u64))
}

/// The same of an open descriptor.
// `st_dev` and `st_ino` have other types on macOS.
#[allow(clippy::unnecessary_cast)]
fn opened(fd: libc::c_int) -> io::Result<Place> {
    let mut stat = std::mem::MaybeUninit::<libc::stat>::uninit();
    // SAFETY: the call writes one `stat` to the pointer, or fails.
    if unsafe { libc::fstat(fd, stat.as_mut_ptr()) } != 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: the call succeeded, so it is filled.
    let stat = unsafe { stat.assume_init() };
    Ok(Place::Number(mount_of(fd)?, stat.st_dev as u64, stat.st_ino as u64))
}

fn identity(directory: BorrowedFd<'_>, name: Option<&CStr>) -> io::Result<Place> {
    let found = match name {
        None => super::identify_open(directory),
        Some(name) => {
            use std::os::unix::ffi::OsStrExt;
            let name = OsStr::from_bytes(name.to_bytes());
            super::identify_entries(directory, [name]).entries.pop().expect("one answer for one name")
        }
    };
    found.map(Place::Identity).map_err(|e| match e {
        IdentityError::Missing => io::Error::from_raw_os_error(libc::ENOENT),
        IdentityError::Other(e) => e,
        _ => io::Error::from_raw_os_error(libc::ENOTSUP),
    })
}

/// The mount that an open descriptor was reached through. Asked of the system's own list of the
/// process's descriptors, so that no file system is asked: it answers for one whose disk is gone.
#[cfg(target_os = "linux")]
pub(crate) fn mount_of(fd: libc::c_int) -> io::Result<u64> {
    let info = std::fs::read_to_string(format!("/proc/self/fdinfo/{fd}"))?;
    let mount = info.lines().find_map(|l| l.strip_prefix("mnt_id:")?.trim().parse().ok());
    mount.ok_or_else(|| io::Error::from_raw_os_error(libc::ENOSYS))
}

/// Without mounts that can be told apart, the device.
#[cfg(not(target_os = "linux"))]
pub(super) fn mount_of(fd: libc::c_int) -> io::Result<u64> {
    let mut stat = std::mem::MaybeUninit::<libc::stat>::uninit();
    // SAFETY: the call writes one `stat` to the pointer, or fails.
    if unsafe { libc::fstat(fd, stat.as_mut_ptr()) } != 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: the call succeeded, so it is filled.
    Ok(unsafe { stat.assume_init() }.st_dev as u64)
}

/// The file systems that keep a held item's number, by their types in `<linux/magic.h>` (above).
#[cfg(target_os = "linux")]
pub(super) const HOLDING: [u32; 6] = [
    0x9123_683E, // btrfs
    0xEF53,      // ext4
    0x5846_5342, // XFS
    0x0102_1994, // tmpfs
    MSDOS,       // FAT
    EXFAT,
];
#[cfg(target_os = "linux")]
pub(super) const MSDOS: u32 = 0x4d44;
#[cfg(target_os = "linux")]
pub(super) const EXFAT: u32 = 0x2011_BAB0;
/// The kernel's `ntfs3` driver (`fs/ntfs3/super.c`), which the base mounts NTFS with. Nothing is held
/// there; the rules for names and room know it by this.
#[cfg(target_os = "linux")]
pub(crate) const NTFS: u32 = 0x7366_746E;

/// What the holds of a process share. The app has one; the checks that release a volume or reach the
/// limit have their own, so that they leave the other checks' holds alone.
struct Holder {
    registry: Mutex<Registry>,
    made: Condvar,
    /// The descriptors that holds keep open now.
    pins: AtomicUsize,
}

static PROCESS: Holder = Holder::new();

/// A descriptor of a held item, counted.
#[derive(Debug)]
struct Pin(#[allow(dead_code)] File, &'static AtomicUsize);

impl Drop for Pin {
    fn drop(&mut self) {
        self.1.fetch_sub(1, Ordering::Relaxed);
    }
}

/// Holds take half of the process's descriptors at most, so that the app can still open its files.
fn most_pins() -> usize {
    let mut limit = libc::rlimit { rlim_cur: 0, rlim_max: 0 };
    // SAFETY: the call writes one `rlimit` to the pointer, or fails.
    if unsafe { libc::getrlimit(libc::RLIMIT_NOFILE, &raw mut limit) } != 0 {
        return 256;
    }
    usize::try_from(limit.rlim_cur / 2).unwrap_or(usize::MAX)
}

/// Every hold, and what a release needs to know of the ones still being made.
struct Registry {
    held: Vec<Weak<Mutex<Option<Kept>>>>,
    /// The next ticket.
    next: u64,
    /// The calls being made, by ticket, each with its mount.
    making: BTreeMap<u64, u64>,
    /// For each mount that was released, the ticket of that moment: a hold asked for before it is
    /// not made.
    released: BTreeMap<u64, u64>,
}

impl Holder {
    const fn new() -> Holder {
        Holder {
            registry: Mutex::new(Registry { held: Vec::new(), next: 0, making: BTreeMap::new(), released: BTreeMap::new() }),
            made: Condvar::new(),
            pins: AtomicUsize::new(0),
        }
    }

    fn ticket(&'static self, directory: BorrowedFd<'_>) -> io::Result<Ticket> {
        // Asked of the process's own list of descriptors, so no disk is waited for.
        let mount = mount_of(directory.as_raw_fd())?;
        let mut registry = lock(&self.registry);
        let number = registry.next;
        registry.next += 1;
        registry.making.insert(number, mount);
        Ok(Ticket { number, mount, holder: self })
    }

    /// What was asked for on this mount before `ticket` was taken is waited for.
    fn release(&self, ticket: Ticket) {
        let (at, mount) = (ticket.number, ticket.mount);
        let mut registry = lock(&self.registry);
        // A release holds nothing: no other waits for it.
        registry.making.remove(&at);
        let latest = registry.released.entry(mount).or_insert(at);
        *latest = at.max(*latest);
        let held: Vec<_> = registry.held.iter().filter_map(Weak::upgrade).map(Held).collect();
        drop(registry);
        for held in held {
            let item = {
                let mut state = held.state();
                if state.as_ref().is_some_and(|item| item.mount == mount) { state.take() } else { None }
            };
            drop(item);
        }
        // A call that is under way has its directory open until it ends: waited for.
        let mut registry = lock(&self.registry);
        while registry.making.range(..at).any(|(_, &m)| m == mount) {
            registry = self.made.wait(registry).unwrap_or_else(PoisonError::into_inner);
        }
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A place in line for one call of [`hold_entries`] or [`release_held`]: taken when the call is asked for, which can be
/// on another thread than the one that makes it, and dropped once it holds no descriptor of the
/// volume but those of its holds.
pub struct Ticket {
    number: u64,
    /// The mount of the directory the call is about.
    mount: u64,
    holder: &'static Holder,
}

impl Ticket {
    /// For a call about the open `directory`. It asks no disk and waits for none.
    pub fn new(directory: BorrowedFd<'_>) -> io::Result<Ticket> {
        PROCESS.ticket(directory)
    }
}

impl Drop for Ticket {
    fn drop(&mut self) {
        lock(&self.holder.registry).making.remove(&self.number);
        self.holder.made.notify_all();
    }
}

/// Lets go of every item that this process holds on the volume that `ticket` was taken for, also of
/// one that a call with an earlier ticket is still about to hold. When it returns, holds keep that
/// mount busy no longer. It works for a mount that was detached, or whose disk is gone.
pub fn release_held(ticket: Ticket) {
    PROCESS.release(ticket);
}

/// Holds `directory`, the one that `ticket` was taken for, and the entries `names` of it. Each answer is as [`identify_entries`] would
/// give: a hold, or why there is none. An item past the limit of the process is `EMFILE`.
///
/// Hold only what an action is about, and let go when it ends.
///
/// [`identify_entries`]: super::identify_entries
pub fn hold_entries<N: AsRef<OsStr>>(ticket: &Ticket, directory: BorrowedFd<'_>, names: impl IntoIterator<Item = N>) -> Holds {
    hold_at_most(most_pins(), ticket, directory, names)
}

fn hold_at_most<N: AsRef<OsStr>>(most: usize, ticket: &Ticket, directory: BorrowedFd<'_>, names: impl IntoIterator<Item = N>) -> Holds {
    let fd = directory.as_raw_fd();
    let volume = Volume::of(directory, ticket.mount);
    let is_missing = |name: &CStr| stat_at(fd, name).is_err_and(|e| e.raw_os_error() == Some(libc::ENOENT));
    let entries = names.into_iter().map(|name| {
        let name = entry_name(name.as_ref()).ok_or(IdentityError::InvalidName)?;
        match &volume {
            Ok(volume) => volume.hold(most, ticket, &name),
            Err(IdentityError::Unavailable(_)) if is_missing(&name) => Err(IdentityError::Missing),
            Err(e) => Err(again(e)),
        }
    });
    let entries = entries.collect();
    let directory = volume.and_then(|volume| volume.hold(most, ticket, c"."));
    Holds { directory, entries }
}

fn again(e: &IdentityError) -> IdentityError {
    match e {
        IdentityError::Missing => IdentityError::Missing,
        IdentityError::Unavailable(why) => IdentityError::Unavailable(*why),
        IdentityError::InvalidName => IdentityError::InvalidName,
        IdentityError::Other(e) => IdentityError::Other(io::Error::from_raw_os_error(e.raw_os_error().unwrap_or(libc::EIO))),
    }
}

struct Volume<'a> {
    directory: BorrowedFd<'a>,
    mount: u64,
}

impl<'a> Volume<'a> {
    fn of(directory: BorrowedFd<'a>, mount: u64) -> Result<Volume<'a>, IdentityError> {
        #[cfg(target_os = "linux")]
        {
            let file_system = super::sys::file_system(directory.as_raw_fd()).map_err(IdentityError::Other)?;
            if !HOLDING.contains(&file_system) {
                return Err(IdentityError::Unavailable(Unavailable::FileSystem));
            }
        }
        // Where the identity is the proof, it says whether there is one.
        #[cfg(not(target_os = "linux"))]
        super::identify_open(directory)?;
        Ok(Volume { directory, mount })
    }

    /// Holds the entry `name`, "." for the directory itself. The item is opened without the lock,
    /// which a disk that sleeps would keep from every other call. Whether its mount was released since
    /// the call was asked for is looked at under it: a release that comes later waits for this call,
    /// so what is opened in between is either written down or let go.
    fn hold(&self, most: usize, ticket: &Ticket, name: &CStr) -> Result<Held, IdentityError> {
        let is_released = |registry: &Registry| registry.released.get(&self.mount).is_some_and(|&at| ticket.number < at);
        if is_released(&lock(&ticket.holder.registry)) {
            return Ok(Held::released());
        }
        let (place, pin) = self.pin(most, &ticket.holder.pins, name)?;
        let mut registry = lock(&ticket.holder.registry);
        if is_released(&registry) {
            drop(registry);
            drop(pin);
            return Ok(Held::released());
        }
        let held = Held(Arc::new(Mutex::new(Some(Kept { place, mount: self.mount, _pin: pin }))));
        if registry.held.len() == registry.held.capacity() {
            registry.held.retain(|held| held.strong_count() > 0);
        }
        registry.held.push(Arc::downgrade(&held.0));
        Ok(held)
    }

    #[cfg(target_os = "linux")]
    fn pin(&self, most: usize, pins: &'static AtomicUsize, name: &CStr) -> Result<(Place, Option<Pin>), IdentityError> {
        use std::os::fd::FromRawFd;
        let refused = |e: io::Error| if e.raw_os_error() == Some(libc::ENOENT) { IdentityError::Missing } else { IdentityError::Other(e) };
        if pins.load(Ordering::Relaxed) >= most {
            return Err(IdentityError::Other(io::Error::from_raw_os_error(libc::EMFILE)));
        }
        let flags = libc::O_PATH | libc::O_NOFOLLOW | libc::O_CLOEXEC;
        // SAFETY: the name is NUL-terminated and lives through the call, and the directory is borrowed.
        let fd = unsafe { libc::openat(self.directory.as_raw_fd(), name.as_ptr(), flags) };
        if fd < 0 {
            return Err(refused(io::Error::last_os_error()));
        }
        pins.fetch_add(1, Ordering::Relaxed);
        // SAFETY: `fd` was just returned by openat and nothing else holds it.
        let pin = Pin(unsafe { File::from_raw_fd(fd) }, pins);
        let place = opened(fd).map_err(IdentityError::Other)?;
        // Read from what was opened: a volume mounted on the name is another one.
        if !matches!(place, Place::Number(mount, ..) if mount == self.mount) {
            return Err(IdentityError::Unavailable(Unavailable::OtherMount));
        }
        Ok((place, Some(pin)))
    }

    #[cfg(not(target_os = "linux"))]
    fn pin(&self, _most: usize, _pins: &'static AtomicUsize, name: &CStr) -> Result<(Place, Option<Pin>), IdentityError> {
        use std::os::unix::ffi::OsStrExt;
        let identity = if name == c"." {
            super::identify_open(self.directory)?
        } else {
            let name = OsStr::from_bytes(name.to_bytes());
            super::identify_entries(self.directory, [name]).entries.pop().expect("one answer for one name")?
        };
        Ok((Place::Identity(identity), None))
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{Scratch, sticks, volumes};
    use super::*;
    use std::fs;
    use std::os::fd::AsFd;
    use std::os::unix::ffi::OsStrExt;
    use std::path::{Path, PathBuf};
    use std::time::Instant;

    /// Where holding works here: the temporary folder and the memory file system, if they can, and
    /// the sticks of a runner.
    fn places() -> Vec<PathBuf> {
        let mut places = volumes();
        places.extend(sticks());
        places
    }

    fn hold(s: &Scratch, name: &str) -> Held {
        hold_entries(&Ticket::new(s.dir().as_fd()).unwrap(), s.dir().as_fd(), [name]).entries.pop().unwrap().unwrap_or_else(|e| panic!("{name}: {e}"))
    }

    fn at(held: &Held, s: &Scratch, name: &str) -> &'static str {
        match held.is_at(s.dir().as_fd(), Some(OsStr::new(name))) {
            Still::Same => "same",
            Still::Other => "other",
            Still::Missing => "missing",
            Still::Released => "released",
            Still::Failed(e) => panic!("{e}"),
        }
    }

    #[test]
    fn a_held_item_stays_through_an_edit_and_a_rename() {
        for v in places() {
            let s = Scratch::within(&v, "held");
            s.write(b"a", "one");
            fs::create_dir(s.path(b"d")).unwrap();
            let (a, d) = (hold(&s, "a"), hold(&s, "d"));
            fs::write(s.path(b"a"), "two, and much longer than it was before").unwrap();
            assert_eq!(at(&a, &s, "a"), "same");
            fs::rename(s.path(b"a"), s.path(b"b")).unwrap();
            assert_eq!((at(&a, &s, "b"), at(&a, &s, "a"), at(&d, &s, "b")), ("same", "missing", "other"), "{}", v.display());
            fs::rename(s.path(b"b"), s.path(b"d").join("c")).unwrap();
            let folder = File::open(s.path(b"d")).unwrap();
            assert!(matches!(a.is_at(folder.as_fd(), Some(OsStr::new("c"))), Still::Same), "{}", v.display());
            assert!(matches!(d.is_at(folder.as_fd(), None), Still::Same));
            assert!(matches!(d.is_at(s.dir().as_fd(), None), Still::Other));
        }
    }

    /// Deleted and made again, round after round, and replaced by another: also where the new file
    /// gets the removed one's place on the disk, which a stick gives to the next one.
    #[test]
    fn made_again_under_its_name_is_another_item() {
        for v in places() {
            let s = Scratch::within(&v, "held-again");
            let mut before = Vec::new();
            for round in 0..200 {
                s.write(b"a", "the same");
                let held = hold(&s, "a");
                assert_eq!(at(&held, &s, "a"), "same");
                for earlier in &before {
                    assert_eq!(at(earlier, &s, "a"), "other", "{} round {round}", v.display());
                }
                fs::remove_file(s.path(b"a")).unwrap();
                assert_eq!(at(&held, &s, "a"), "missing");
                // Some stay held, others not: a number let go may come again, a held one may not.
                if round % 2 == 0 {
                    before.push(held);
                }
            }
            s.write(b"a", "one");
            let a = hold(&s, "a");
            s.write(b"a.new", "two");
            fs::rename(s.path(b"a.new"), s.path(b"a")).unwrap();
            assert_eq!(at(&a, &s, "a"), "other", "{}", v.display());
        }
    }

    #[test]
    fn released_is_an_answer_of_its_own() {
        for v in places() {
            let s = Scratch::within(&v, "released");
            s.write(b"a", "a");
            let held = hold(&s, "a");
            let copy = held.clone();
            held.release();
            assert_eq!((at(&held, &s, "a"), at(&copy, &s, "a"), at(&held, &s, "none")), ("released", "released", "released"));
            assert!(!held.is_open_file(&File::open(s.path(b"a")).unwrap()));
        }
    }

    /// The release of a volume reaches what is held on it, and what was asked for before it but not
    /// held yet; not what is asked for after it, nor another volume. It does not wait for a call on
    /// another one.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_volume_is_released_whole() {
        static OWN: Holder = Holder::new();
        // The memory file system is the other volume, so the first is one that is not it.
        let shm = mount_of(File::open("/dev/shm").unwrap().as_raw_fd()).unwrap();
        let first = volumes().into_iter().find(|v| mount_of(File::open(v).unwrap().as_raw_fd()).unwrap() != shm);
        let s = Scratch::within(&first.expect("a volume beside /dev/shm"), "volume-release");
        s.write(b"a", "a");
        let elsewhere = Scratch::within(Path::new("/dev/shm"), "volume-release-other");
        elsewhere.write(b"a", "a");
        let ticket = |s: &Scratch| OWN.ticket(s.dir().as_fd()).unwrap();
        let hold_in = |ticket: &Ticket, s: &Scratch| hold_entries(ticket, s.dir().as_fd(), ["a"]).entries.pop().unwrap().unwrap();
        let (a, b) = (hold_in(&ticket(&s), &s), hold_in(&ticket(&elsewhere), &elsewhere));
        // A call on the other volume that does not end, and one on this volume.
        let (stuck, early) = (ticket(&elsewhere), ticket(&s));
        let now = ticket(&s);
        std::thread::scope(|scope| {
            let release = scope.spawn(|| OWN.release(now));
            // It waits for the call that has its ticket already.
            std::thread::sleep(std::time::Duration::from_millis(200));
            assert!(!release.is_finished(), "a hold that is being made was not waited for");
            let late = hold_in(&early, &s);
            assert_eq!(at(&late, &s, "a"), "released", "asked for before the release, made after it");
            drop(early);
            let start = Instant::now();
            while !release.is_finished() && start.elapsed() < std::time::Duration::from_secs(10) {
                std::thread::yield_now();
            }
            let is_done = release.is_finished();
            drop(stuck);
            assert!(is_done, "the release waited for a call on another volume");
        });
        assert_eq!(at(&a, &s, "a"), "released");
        assert_eq!(at(&b, &elsewhere, "a"), "same", "another volume's hold");
        assert_eq!(at(&hold_in(&ticket(&s), &s), &s, "a"), "same", "asked for after the release");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn past_the_limit_an_item_is_refused_and_files_still_open() {
        static OWN: Holder = Holder::new();
        let s = Scratch::within(&volumes()[0], "limit");
        for name in ["a", "b", "c"] {
            s.write(name.as_bytes(), "x");
        }
        let holds = hold_at_most(2, &OWN.ticket(s.dir().as_fd()).unwrap(), s.dir().as_fd(), ["a", "b", "c"]);
        assert!(holds.entries[0].is_ok() && holds.entries[1].is_ok(), "{:?}", holds.entries);
        let refused = |answer: &Result<Held, IdentityError>| matches!(answer, Err(IdentityError::Other(e)) if e.raw_os_error() == Some(libc::EMFILE));
        assert!(refused(&holds.entries[2]), "{:?}", holds.entries[2]);
        File::open(s.path(b"c")).unwrap();
        drop(holds);
        assert_eq!(OWN.pins.load(Ordering::Relaxed), 0, "what was let go counts no more");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn what_cannot_be_held_is_unavailable_or_missing() {
        let d = File::open("/proc/self").unwrap();
        let Holds { directory, entries } = hold_entries(&Ticket::new(d.as_fd()).unwrap(), d.as_fd(), ["status", "none", ".."]);
        assert!(matches!(directory, Err(IdentityError::Unavailable(Unavailable::FileSystem))), "{directory:?}");
        assert!(matches!(entries[0], Err(IdentityError::Unavailable(Unavailable::FileSystem))), "{entries:?}");
        assert!(matches!(entries[1], Err(IdentityError::Missing)), "{entries:?}");
        assert!(matches!(entries[2], Err(IdentityError::InvalidName)), "{entries:?}");
        // `/dev/shm` is a volume of its own in `/dev`.
        if super::super::sys::file_system(File::open("/dev").unwrap().as_raw_fd()).unwrap() == 0x0102_1994 {
            let dev = File::open("/dev").unwrap();
            let mounted = hold_entries(&Ticket::new(dev.as_fd()).unwrap(), dev.as_fd(), ["shm"]).entries.pop().unwrap();
            assert!(matches!(mounted, Err(IdentityError::Unavailable(Unavailable::OtherMount))), "{mounted:?}");
        }
    }

    /// Reported, not judged: what many held items cost.
    #[test]
    fn many_items() {
        for v in places() {
            let s = Scratch::within(&v, "held-many");
            let names: Vec<String> = (0..10_000).map(|i| format!("p{i}.jpg")).collect();
            for n in &names {
                File::create_new(s.path(n.as_bytes())).unwrap();
            }
            for count in [1_000, 10_000] {
                let start = Instant::now();
                static OWN: Holder = Holder::new();
                let holds = hold_entries(&OWN.ticket(s.dir().as_fd()).unwrap(), s.dir().as_fd(), &names[..count]);
                let held = start.elapsed();
                let made = holds.entries.iter().filter(|e| e.is_ok()).count();
                let start = Instant::now();
                drop(holds);
                println!(
                    "held {count} on {}: {made} in {} us, let go in {} us, at most {} at once",
                    v.display(),
                    held.as_micros(),
                    start.elapsed().as_micros(),
                    most_pins()
                );
            }
        }
    }

    #[test]
    fn a_name_that_is_not_text_is_held() {
        for v in volumes() {
            let s = Scratch::within(&v, "held-bytes");
            let raw: &[u8] = b"caf\xe9";
            if File::create_new(s.path(raw)).is_err() {
                continue;
            }
            let name = OsStr::from_bytes(raw);
            let held = hold_entries(&Ticket::new(s.dir().as_fd()).unwrap(), s.dir().as_fd(), [name]).entries.pop().unwrap().unwrap();
            assert!(matches!(held.is_at(s.dir().as_fd(), Some(name)), Still::Same));
        }
    }

    /// What each operation does on a FAT and on an exFAT stick, with the item held. On the runner's
    /// images only (`KIT_FS_STICKS`, tests/ci/fs-volumes.sh).
    #[cfg(target_os = "linux")]
    #[test]
    fn every_operation_on_a_stick() {
        use crate::fs::{
            CopyControl, CopyError, CreateFolderError, Item, LinkTarget, MoveError, RenameError, Side, TrashError, copy_open_without_replacing,
            copy_without_replacing, create_folder, linked_folders, move_to_trash, move_without_replacing, open_regular_file, put_back,
            rename_without_replacing,
        };
        use std::io::Read;
        use std::time::{Duration, SystemTime};

        for v in sticks() {
            let s = Scratch::within(&v, "operations");
            let (dir, name) = (s.dir(), OsStr::new);
            let file_system = super::super::sys::file_system(dir.as_raw_fd()).unwrap();
            let fat = file_system == MSDOS;
            let on = if fat { "FAT" } else { "exFAT" };
            let say = |line: &str| println!("on a stick {on}: {line}");
            let errno = |e: &io::Error| e.raw_os_error();
            let names = |folder: &Path| {
                let mut all: Vec<String> = fs::read_dir(folder).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
                all.sort();
                all
            };

            // A new folder.
            let inner = create_folder(dir.as_fd(), name("inner"), 0o700).unwrap();
            assert!(matches!(create_folder(dir.as_fd(), name("INNER"), 0o700), Err(CreateFolderError::Exists)));
            say("new folder: made, and `exists` for the same name in another case");

            // Rename: never over another; a held item follows; a case change is measured.
            s.write(b"a.txt", "a");
            s.write(b"b.txt", "b");
            let a = hold(&s, "a.txt");
            assert!(matches!(rename_without_replacing(dir.as_fd(), name("a.txt"), name("b.txt")), Err(RenameError::Exists)));
            assert!(matches!(rename_without_replacing(dir.as_fd(), name("a.txt"), name("B.TXT")), Err(RenameError::Exists)));
            rename_without_replacing(dir.as_fd(), name("a.txt"), name("c.txt")).unwrap();
            assert_eq!(at(&a, &s, "c.txt"), "same");
            say("rename: done, `exists` over a name in any case, the held item is the same after");
            // A change of case alone, which takes two steps here: of a file, a folder, a name as
            // long as the disk takes, and with the second name taken.
            let change = |from: &str, to: &str| rename_without_replacing(dir.as_fd(), name(from), name(to));
            change("c.txt", "C.txt").unwrap();
            assert_eq!(names(&s.path(b"")), ["C.txt", "b.txt", "inner"]);
            assert_eq!(at(&a, &s, "C.txt"), "same");
            change("inner", "Inner").unwrap();
            assert_eq!(names(&s.path(b"")), ["C.txt", "Inner", "b.txt"]);
            change("Inner", "inner").unwrap();
            s.write(b"C.txt.renaming", "kept");
            change("C.txt", "c.txt").unwrap();
            assert_eq!(names(&s.path(b"")), ["C.txt.renaming", "b.txt", "c.txt", "inner"]);
            assert_eq!(fs::read(s.path(b"C.txt.renaming")).unwrap(), b"kept");
            fs::remove_file(s.path(b"C.txt.renaming")).unwrap();
            let long = "x".repeat(251);
            let (lower, upper) = (format!("{long}.txt"), format!("{long}.TXT"));
            s.write(lower.as_bytes(), "long");
            change(&lower, &upper).unwrap();
            assert!(names(&s.path(b"")).contains(&upper), "{:?}", names(&s.path(b"")));
            fs::remove_file(s.path(upper.as_bytes())).unwrap();
            // The second step fails, over another item: the old name is back.
            let stopped = super::super::through_spare(dir.as_raw_fd(), c"c.txt", c"b.txt");
            assert!(matches!(stopped, Err(RenameError::Exists)), "{stopped:?}");
            assert_eq!(names(&s.path(b"")), ["b.txt", "c.txt", "inner"]);
            say("case only: done for a file, a folder and a name of 255, the held item the same; a second step that fails leaves the old name");

            // Move, with the held item and the held folder.
            let to = hold_entries(&Ticket::new(dir.as_fd()).unwrap(), dir.as_fd(), ["inner"]);
            let folder = to.entries[0].as_ref().unwrap();
            assert!(matches!(folder.is_at(inner.as_fd(), None), Still::Same));
            move_without_replacing(dir.as_fd(), name("c.txt"), Some(Item::Held(&a)), inner.as_fd(), name("moved.txt")).unwrap();
            assert!(matches!(a.is_at(inner.as_fd(), Some(name("moved.txt"))), Still::Same));
            let again = move_without_replacing(dir.as_fd(), name("moved.txt"), Some(Item::Held(&a)), inner.as_fd(), name("x"));
            assert!(matches!(again, Err(MoveError::Missing)), "{again:?}");
            let other = move_without_replacing(dir.as_fd(), name("b.txt"), Some(Item::Held(&a)), inner.as_fd(), name("x"));
            assert!(matches!(other, Err(MoveError::OtherItem)), "{other:?}");
            move_without_replacing(inner.as_fd(), name("moved.txt"), Some(Item::Held(&a)), dir.as_fd(), name("a.txt")).unwrap();
            say("move: done with the held item; `missing`, and `otherItem` for another one");

            // Copy, of the held item only.
            let odd = SystemTime::UNIX_EPOCH + Duration::new(1_600_000_001, 0);
            File::options().write(true).open(s.path(b"b.txt")).unwrap().set_modified(odd).unwrap();
            let b = hold(&s, "b.txt");
            let copy = |from: &str, item: &Held, to: &str, control: &CopyControl| {
                copy_without_replacing(dir.as_fd(), name(from), Some(Item::Held(item)), inner.as_fd(), name(to), control)
            };
            assert!(matches!(copy("b.txt", &a, "wrong", &CopyControl::new()), Err(CopyError::OtherItem)));
            assert_eq!(copy("b.txt", &b, "copy.txt", &CopyControl::new()).unwrap().bytes, 1);
            let copied = fs::metadata(s.path(b"inner/copy.txt")).unwrap().modified().unwrap();
            let off = copied.duration_since(odd).unwrap_or_else(|e| e.duration());
            assert!(off <= Duration::from_secs(2), "{off:?}");
            assert!(matches!(copy("b.txt", &b, "COPY.txt", &CopyControl::new()), Err(CopyError::Exists(Some(_)))));
            let stopped = CopyControl::new();
            stopped.cancel();
            assert!(matches!(copy("b.txt", &b, "never", &stopped), Err(CopyError::Canceled)));
            let open = copy_open_without_replacing(File::open(s.path(b"b.txt")).unwrap(), Some(Item::Held(&b)), inner.as_fd(), name("open.txt"), &CopyControl::new());
            assert!(open.is_ok(), "{open:?}");
            assert_eq!(names(&s.path(b"inner")), ["copy.txt", "open.txt"], "no temporary is left");
            say(&format!("copy: done, `exists`, `otherItem`, `canceled` with nothing left; a date of an odd second is off by {off:?}"));

            // A file of more than 4 GB: on FAT said before anything is written.
            let big = Scratch::new("big");
            File::create_new(big.path(b"film")).unwrap().set_len(5 << 30).unwrap();
            let result = copy_without_replacing(big.dir().as_fd(), name("film"), None, inner.as_fd(), name("film"), &CopyControl::new());
            match (fat, &result) {
                (true, Err(CopyError::Other(Side::Destination, e))) if errno(e) == Some(libc::EFBIG) => say("5 GB: `failed` EFBIG, before any data"),
                // The image is small: exFAT takes such a file and runs out of room.
                (false, Err(CopyError::NoSpace)) => say("5 GB: taken, and `noSpace` on this small image"),
                _ => panic!("{on}: 5 GB: {result:?}"),
            }
            assert_eq!(names(&s.path(b"inner")), ["copy.txt", "open.txt"]);

            // Names that the disk does not take. Each is first shown to be refused by the system.
            let mut bad = vec!["a*b", "a?b", "a<b", "a>b", "a|b", "a\"b", "a:b", "a\\b", "a\u{1}b"];
            for one in &bad {
                let made = File::create_new(s.path(one.as_bytes()));
                assert_eq!(made.as_ref().err().and_then(errno), Some(libc::EINVAL), "{on} {one:?}: {made:?}");
            }
            // Dots at the end are dropped by both, a space by FAT.
            bad.push("dot.");
            if fat {
                bad.push("space ");
            }
            for one in &bad {
                let renamed = rename_without_replacing(dir.as_fd(), name("b.txt"), name(one));
                assert!(matches!(renamed, Err(RenameError::NameRefused(_))), "{on} rename {one:?}: {renamed:?}");
                let moved = move_without_replacing(dir.as_fd(), name("b.txt"), None, inner.as_fd(), name(one));
                assert!(matches!(moved, Err(MoveError::NameRefused(_))), "{on} move {one:?}: {moved:?}");
                let control = CopyControl::new();
                let copied = copy("b.txt", &b, one, &control);
                assert!(matches!(copied, Err(CopyError::NameRefused(_))), "{on} copy {one:?}: {copied:?}");
                assert_eq!(control.progress().1, 0, "{on} copy {one:?}: refused before the first byte");
                let made = create_folder(dir.as_fd(), name(one), 0o700);
                assert!(matches!(made, Err(CreateFolderError::NameRefused)), "{on} folder {one:?}: {made:?}");
            }
            if !fat {
                rename_without_replacing(dir.as_fd(), name("b.txt"), name("space ")).unwrap();
                assert!(names(&s.path(b"")).contains(&"space ".to_string()));
                rename_without_replacing(dir.as_fd(), name("space "), name("b.txt")).unwrap();
            }
            assert_eq!(names(&s.path(b"")), ["a.txt", "b.txt", "inner"], "nothing new under a refused name");
            say("a name the disk does not take: `invalidName` with `reason` from rename, move, copy and new folder");

            // A name that is not text, as the system answers for it on a disk mounted as a desktop does.
            let raw = OsStr::from_bytes(b"caf\xe9");
            let made = File::create_new(s.path(b"caf\xe9"));
            let why = made.as_ref().err().and_then(errno);
            assert!(matches!(why, Some(libc::EINVAL | libc::EOVERFLOW)), "{on}: {made:?}");
            let renamed = rename_without_replacing(dir.as_fd(), name("b.txt"), raw);
            assert!(matches!(renamed, Err(RenameError::NameRefused(_))), "{renamed:?}");
            let moved = move_without_replacing(dir.as_fd(), name("b.txt"), None, inner.as_fd(), raw);
            assert!(matches!(moved, Err(MoveError::NameRefused(_))), "{moved:?}");
            let copied = copy_without_replacing(dir.as_fd(), name("b.txt"), None, inner.as_fd(), raw, &CopyControl::new());
            assert!(matches!(copied, Err(CopyError::NameRefused(_))), "{copied:?}");
            say(&format!("a name that is not text: the system says {why:?} to making it; `invalidName` with `reason`"));

            // The Trash: none until somebody makes its folders.
            let b = hold(&s, "b.txt");
            let none = move_to_trash(dir.as_fd(), name("b.txt"), Some(Item::Held(&b)), inner.as_fd(), name("b.txt"), "2026-02-03T04:05:06");
            assert!(matches!(none, Err(TrashError::NoTrash)), "{none:?}");
            let trash = create_folder(dir.as_fd(), name(".Trash"), 0o700).unwrap();
            drop(create_folder(trash.as_fd(), name("files"), 0o700).unwrap());
            drop(create_folder(trash.as_fd(), name("info"), 0o700).unwrap());
            let there = move_to_trash(dir.as_fd(), name("b.txt"), Some(Item::Held(&b)), trash.as_fd(), name("b.txt"), "2026-02-03T04:05:06").unwrap();
            let files = File::open(s.path(b".Trash/files")).unwrap();
            assert!(matches!(b.is_at(files.as_fd(), Some(&there)), Still::Same));
            put_back(trash.as_fd(), &there, Some(Item::Held(&b)), dir.as_fd(), name("b.txt")).unwrap();
            assert_eq!(at(&b, &s, "b.txt"), "same");
            say("Trash: `noTrash` without its folders; with them there and back, the held item the same");

            // Open, and links, of which there are none.
            let mut text = String::new();
            open_regular_file(dir.as_fd(), name("b.txt")).unwrap().read_to_string(&mut text).unwrap();
            assert_eq!(text, "b");
            let link = std::os::unix::fs::symlink("b.txt", s.path(b"link"));
            assert_eq!(link.as_ref().err().and_then(errno), Some(libc::EPERM), "{link:?}");
            let targets = linked_folders(s.dir().into(), vec!["b.txt".into()], s.dir().into(), Default::default());
            assert_eq!(targets, [LinkTarget::Other]);
            say("open: the file; a link cannot be made (EPERM), and `linkedFolders` answers `other`");

            // The names of old devices, which other systems keep for themselves.
            let refused: Vec<_> = ["aux", "con", "con.txt", "com1", "lpt1", "nul", "prn"]
                .iter()
                .filter_map(|one| File::create_new(s.path(one.as_bytes())).err().map(|e| (*one, e.raw_os_error())))
                .collect();
            let kernel = fs::read_to_string("/proc/sys/kernel/osrelease").unwrap();
            say(&format!("names of old devices, on Linux {}: refused {refused:?}", kernel.trim()));
        }
    }

    /// A volume that this check mounts, ejects and mounts again itself, so it needs the rights to
    /// (`KIT_FS_OWN`: images, each with the folder to mount it on, `IMAGE=FOLDER` in a list as in
    /// `PATH`; tests/ci/fs-volumes.sh runs it in a container that has them).
    #[cfg(target_os = "linux")]
    #[test]
    fn a_volume_of_its_own() {
        use crate::fs::{CopyControl, CopyError, CreateFolderError, MoveError, RenameError, copy_without_replacing, create_folder, move_without_replacing, rename_without_replacing};
        use std::os::unix::ffi::OsStringExt;

        let list = std::env::var_os("KIT_FS_OWN").unwrap_or_default();
        for pair in std::env::split_paths(&list).filter(|p| !p.as_os_str().is_empty()) {
            let pair = pair.into_os_string().into_string().unwrap();
            let (image, folder) = pair.split_once('=').expect("IMAGE=FOLDER");
            let mount = |options: &str| {
                let status = std::process::Command::new("mount").args(["-o", &format!("loop{options}"), image, folder]).status().unwrap();
                assert!(status.success(), "mount {image}: {status}");
            };
            let at_folder = std::ffi::CString::new(std::ffi::OsString::from(folder).into_vec()).unwrap();
            let unmount = |flags: libc::c_int| {
                // SAFETY: the path is NUL-terminated and lives through the call.
                let r = unsafe { libc::umount2(at_folder.as_ptr(), flags) };
                if r == 0 { None } else { io::Error::last_os_error().raw_os_error() }
            };
            let open = || File::open(folder).unwrap();
            let held = |name: &str| {
                let directory = open();
                let holds = hold_entries(&Ticket::new(directory.as_fd()).unwrap(), directory.as_fd(), [name]);
                (holds.entries.into_iter().next().unwrap().unwrap(), holds.directory.unwrap())
            };
            let still = |held: &Held, name: &str| match held.is_at(open().as_fd(), Some(OsStr::new(name))) {
                Still::Failed(e) => panic!("{e}"),
                still => format!("{still:?}"),
            };

            mount("");
            fs::write(format!("{folder}/a"), "a").unwrap();

            // What is held keeps the volume busy, and nothing else of a hold does.
            let (a, directory) = held("a");
            assert_eq!(unmount(0), Some(libc::EBUSY), "the hold is real");
            let opened = open();
            release_held(Ticket::new(opened.as_fd()).unwrap());
            drop(opened);
            assert_eq!(unmount(0), None, "after the release");
            mount("");
            assert_eq!(still(&a, "a"), "Released");
            drop(directory);
            let (a, directory) = held("a");
            drop((a, directory));
            assert_eq!(unmount(0), None, "after the holds are dropped");
            println!("on a mount {folder}: held, the unmount is EBUSY; released or dropped, it succeeds");

            // Detached and mounted again while held: the same file system in memory, another mount.
            mount("");
            let (a, _directory) = held("a");
            let old = open();
            assert_eq!(unmount(libc::MNT_DETACH), None);
            mount("");
            assert_eq!(still(&a, "a"), "Other", "another mount is another volume");
            assert!(matches!(a.is_at(old.as_fd(), Some(OsStr::new("a"))), Still::Same), "the detached one");
            release_held(Ticket::new(old.as_fd()).unwrap());
            assert_eq!(still(&a, "a"), "Released", "released through the detached mount");
            drop(old);
            assert_eq!(unmount(0), None);
            println!("on a mount {folder}: mounted again, a held item is `other`; a detached mount is released");

            // Read only.
            mount(",ro");
            let directory = open();
            let erofs = |e: &io::Error| e.raw_os_error() == Some(libc::EROFS);
            let name = OsStr::new;
            let renamed = rename_without_replacing(directory.as_fd(), name("a"), name("b"));
            assert!(matches!(&renamed, Err(RenameError::Other(e)) if erofs(e)), "{renamed:?}");
            let moved = move_without_replacing(directory.as_fd(), name("a"), None, directory.as_fd(), name("b"));
            assert!(matches!(&moved, Err(MoveError::Other(e)) if erofs(e)), "{moved:?}");
            let copied = copy_without_replacing(directory.as_fd(), name("a"), None, directory.as_fd(), name("b"), &CopyControl::new());
            assert!(matches!(&copied, Err(CopyError::Other(_, e)) if erofs(e)), "{copied:?}");
            let made = create_folder(directory.as_fd(), name("b"), 0o700);
            assert!(matches!(&made, Err(CreateFolderError::Other(e)) if erofs(e)), "{made:?}");
            drop(directory);
            assert_eq!(unmount(0), None);
            println!("on a mount {folder}: read only, rename, move, copy and new folder are `failed` EROFS");
        }
    }
}
