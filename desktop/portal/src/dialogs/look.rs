//! The last look at what Files sent, before the front end hears of it: each item through the folder
//! that Files holds open, following no link. A disk may never answer, so every look is on a thread
//! of its own, one at a time for each mount and device, and four in all.
use std::ffi::OsStr;
use std::fmt::Write;
use std::os::fd::{AsFd, AsRawFd, OwnedFd};
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use rustix::fs::{Access, AtFlags, FileType, Mode, OFlags, StatxFlags};
use rustix::io::Errno;
use zbus::zvariant::{self, DeserializeDict, Type};

use super::request::{Kind, is_name};

const MAX_ITEMS: usize = 1000;
/// All looks together. Each holds a thread, and one at a disk that is dead holds it until the disk
/// answers.
const MAX_LOOKS: usize = 4;

/// Which folder, the name in it, what is there, and its device and inode.
type Item = (u32, Vec<u8>, u32, u64, u64);

/// Files' answer, as it is on the bus.
#[derive(Debug, DeserializeDict, Type)]
#[zvariant(signature = "dict", crate = "zbus::zvariant")]
pub struct Answer {
    folders: Option<Vec<zvariant::OwnedFd>>,
    items: Option<Vec<Item>>,
    pub filter: Option<u32>,
}

/// What Files says is at a name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum There {
    Nothing,
    Item { device: u64, inode: u64 },
    /// On a file system whose numbers name nothing for long.
    Unnumbered,
}

/// What a person chose: items of one folder.
#[derive(Debug)]
pub struct Choice {
    folder: OwnedFd,
    items: Vec<(Vec<u8>, There)>,
    is_save: bool,
}

/// What the front end is told.
#[derive(Debug, PartialEq, Eq)]
pub struct Found {
    pub uris: Vec<String>,
    pub is_writable: bool,
}

impl Choice {
    /// Whether the answer fits what was asked. Nothing is looked at yet.
    pub fn read(answer: Answer, kind: Kind, allows_several: bool) -> Result<Self, &'static str> {
        let [folder] = <[_; 1]>::try_from(answer.folders.unwrap_or_default()).map_err(|_| "Files sent no folder, or more than one")?;
        let sent = answer.items.unwrap_or_default();
        let most = if allows_several { MAX_ITEMS } else { 1 };
        if sent.is_empty() || sent.len() > most {
            return Err("Files sent nothing, or more than was asked for");
        }
        let mut items = Vec::with_capacity(sent.len());
        for (folder, name, there, device, inode) in sent {
            let there = match (there, device, inode) {
                (0, 0, 0) if kind == Kind::Save => There::Nothing,
                (1, ..) => There::Item { device, inode },
                (2, 0, 0) => There::Unnumbered,
                _ => return Err("Files sent an item that is not as agreed"),
            };
            if folder != 0 || !is_name(&name) {
                return Err("Files sent an item with no name, or in no folder");
            }
            items.push((name, there));
        }
        Ok(Self { folder: folder.into(), items, is_save: kind == Kind::Save })
    }

    /// Runs on a thread of its own.
    pub fn look(self, progress: &Progress, place: &Place) -> Result<Found, &'static str> {
        let device = rustix::fs::statx(&self.folder, "", AtFlags::EMPTY_PATH | AtFlags::STATX_DONT_SYNC, StatxFlags::TYPE)
            .map_err(|_| "the folder cannot be read")?;
        if !place.is_first_at((device.stx_dev_major, device.stx_dev_minor)) {
            return Err(BUSY);
        }
        let path = self.path()?;
        let (mut uris, mut is_writable) = (Vec::with_capacity(self.items.len()), true);
        for (name, there) in &self.items {
            if progress.is_stopped() {
                return Err("nobody waits for it any more");
            }
            is_writable &= self.is_writable(name, *there)?;
            uris.push(uri(&path.join(OsStr::from_bytes(name))));
            progress.step();
        }
        Ok(Found { uris, is_writable })
    }

    /// The kernel's own path of the open folder. It is taken only if it leads there.
    fn path(&self) -> Result<PathBuf, &'static str> {
        let open = rustix::fs::fstat(&self.folder).map_err(|_| "the folder cannot be read")?;
        if FileType::from_raw_mode(open.st_mode) != FileType::Directory || open.st_nlink == 0 {
            return Err("what Files sent open is no folder, or a deleted one");
        }
        let path = std::fs::read_link(link(&self.folder)).map_err(|_| "the folder has no path")?;
        let flags = OFlags::PATH | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC;
        let there = rustix::fs::open(&path, flags, Mode::empty()).and_then(rustix::fs::fstat).map_err(|_| "the folder's path leads nowhere")?;
        if (there.st_dev, there.st_ino) != (open.st_dev, open.st_ino) {
            return Err("the folder's path leads elsewhere");
        }
        Ok(path)
    }

    /// Whether the person can write it. An error when it is not what was chosen, or not theirs to
    /// give.
    fn is_writable(&self, name: &[u8], there: There) -> Result<bool, &'static str> {
        let flags = OFlags::PATH | OFlags::NOFOLLOW | OFlags::CLOEXEC;
        let item = match rustix::fs::openat(&self.folder, OsStr::from_bytes(name), flags, Mode::empty()) {
            Ok(_) if there == There::Nothing => return Err("a file has come to where a new one was to be saved"),
            Ok(item) => item,
            Err(Errno::NOENT) if there == There::Nothing => {
                let access = Access::WRITE_OK | Access::EXEC_OK;
                return rustix::fs::access(link(&self.folder), access).map(|()| true).map_err(|_| "no file can be added to the folder");
            }
            Err(_) => return Err("a chosen file is gone, or cannot be reached"),
        };
        let found = rustix::fs::fstat(&item).map_err(|_| "a chosen file cannot be read")?;
        if FileType::from_raw_mode(found.st_mode) != FileType::RegularFile {
            return Err("a chosen item is no plain file");
        }
        match there {
            There::Item { device, inode } if (device, inode) == (found.st_dev, found.st_ino) => {}
            There::Unnumbered if !has_lasting_numbers(&item) => {}
            _ => return Err("a chosen file is another one now"),
        }
        let is_writable = rustix::fs::access(link(&item), Access::WRITE_OK).is_ok();
        match self.is_save {
            true if !is_writable => Err("a file that is to be replaced cannot be written"),
            false if rustix::fs::access(link(&item), Access::READ_OK).is_err() => Err("a chosen file cannot be read"),
            _ => Ok(is_writable),
        }
    }
}

/// btrfs, ext4, XFS and tmpfs, by the numbers the kernel gives file systems. On these Files can
/// always say which item it means.
fn has_lasting_numbers(item: &OwnedFd) -> bool {
    rustix::fs::fstatfs(item).is_ok_and(|system| matches!(system.f_type, 0x9123_683E | 0xEF53 | 0x5846_5342 | 0x0102_1994))
}

/// A path that leads to what is open, whatever has its name now.
fn link(open: &impl AsFd) -> PathBuf {
    Path::new("/proc/self/fd").join(open.as_fd().as_raw_fd().to_string())
}

/// An address that means this path and no other: every byte that could mean something else in an
/// address is written as its number.
fn uri(path: &Path) -> String {
    let mut uri = String::from("file://");
    for byte in path.as_os_str().as_bytes() {
        match byte {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' | b'/' => uri.push(char::from(*byte)),
            _ => drop(write!(uri, "%{byte:02X}")),
        }
    }
    uri
}

/// How far a look is, for the side that waits for it.
#[derive(Debug, Default)]
pub struct Progress {
    done: AtomicU32,
    is_stopped: AtomicBool,
}

impl Progress {
    pub fn done(&self) -> u32 {
        self.done.load(Ordering::Relaxed)
    }

    /// It ends before its next item.
    pub fn stop(&self) {
        self.is_stopped.store(true, Ordering::Relaxed);
    }

    fn is_stopped(&self) -> bool {
        self.is_stopped.load(Ordering::Relaxed)
    }

    fn step(&self) {
        self.done.fetch_add(1, Ordering::Relaxed);
    }
}

pub const BUSY: &str = "a disk that does not answer is waited for already";

type Taken = Arc<Mutex<Vec<(u64, Option<(u32, u32)>)>>>;

/// Who looks where. A place is given back when its look ends, however it ends.
#[derive(Debug, Default)]
pub struct Places(Taken);

#[derive(Debug)]
pub struct Place {
    all: Taken,
    mount: u64,
}

impl Places {
    /// Asks the kernel and no disk. None when the same mount, or as many as may be, are waited for.
    pub fn take(&self, choice: &Choice) -> Option<Place> {
        self.take_at(mount(&choice.folder)?)
    }

    fn take_at(&self, mount: u64) -> Option<Place> {
        let mut taken = locked(&self.0);
        if taken.len() >= MAX_LOOKS || taken.iter().any(|(other, _)| *other == mount) {
            return None;
        }
        taken.push((mount, None));
        Some(Place { all: self.0.clone(), mount })
    }
}

impl Place {
    /// One device can be mounted at several places.
    fn is_first_at(&self, device: (u32, u32)) -> bool {
        let mut taken = locked(&self.all);
        if taken.iter().any(|(mount, other)| *mount != self.mount && *other == Some(device)) {
            return false;
        }
        for (mount, own) in taken.iter_mut() {
            if *mount == self.mount {
                *own = Some(device);
            }
        }
        true
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        locked(&self.all).retain(|(mount, _)| *mount != self.mount);
    }
}

fn locked<T>(shared: &Mutex<T>) -> MutexGuard<'_, T> {
    shared.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The kernel's number of the mount that something open is on.
fn mount(open: &OwnedFd) -> Option<u64> {
    let text = std::fs::read_to_string(format!("/proc/self/fdinfo/{}", open.as_raw_fd())).ok()?;
    text.lines().find_map(|line| line.strip_prefix("mnt_id:"))?.trim().parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::os::unix::fs::{MetadataExt, PermissionsExt, symlink};

    /// A folder of the test's own, taken away again.
    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str) -> Self {
            let path = std::env::temp_dir().join(format!("rouge-portal-{}-{name}", std::process::id()));
            fs::create_dir(&path).expect("a new folder");
            Self(path.canonicalize().expect("its path"))
        }

        fn file(&self, name: &str) -> PathBuf {
            let path = self.0.join(name);
            fs::write(&path, name).expect("a file");
            path
        }

        fn open(&self) -> OwnedFd {
            rustix::fs::open(&self.0, OFlags::PATH | OFlags::DIRECTORY, Mode::empty()).expect("the folder")
        }

        fn look(&self, kind: Kind, items: &[(&[u8], There)]) -> Result<Found, &'static str> {
            let choice = Choice { folder: self.open(), items: items.iter().map(|(name, there)| (name.to_vec(), *there)).collect(), is_save: kind == Kind::Save };
            let places = Places::default();
            let place = places.take(&choice).expect("a place");
            choice.look(&Progress::default(), &place)
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn there(path: &Path) -> There {
        let found = fs::symlink_metadata(path).expect("a file");
        There::Item { device: found.dev(), inode: found.ino() }
    }

    fn is_root() -> bool {
        fs::metadata("/proc/self").is_ok_and(|own| own.uid() == 0)
    }

    #[test]
    fn plain_files_are_given_in_order() {
        let folder = Folder::new("order");
        let [b, a] = ["b #1?%.txt", "a"].map(|name| folder.file(name));
        let found = folder.look(Kind::Open, &[(b"b #1?%.txt", there(&b)), (b"a", there(&a))]).expect("both");
        let start = uri(&folder.0);
        assert_eq!(found, Found { uris: vec![format!("{start}/b%20%231%3F%25.txt"), format!("{start}/a")], is_writable: true });
    }

    #[test]
    fn an_address_means_one_path() {
        assert_eq!(uri(Path::new(OsStr::from_bytes(b"/a/\xff\n:&=\xc3\xa9"))), "file:///a/%FF%0A%3A%26%3D%C3%A9");
    }

    #[test]
    fn what_is_not_the_chosen_file_is_refused() {
        let folder = Folder::new("wrong");
        let file = folder.file("file");
        fs::create_dir(folder.0.join("folder")).expect("a folder");
        symlink(&file, folder.0.join("link")).expect("a link");
        symlink("/nowhere", folder.0.join("dead")).expect("a link");
        rustix::fs::mknodat(rustix::fs::CWD, folder.0.join("pipe"), FileType::Fifo, Mode::RUSR, 0).expect("a pipe");
        for name in ["folder", "link", "dead", "pipe"] {
            let there = there(&folder.0.join(name));
            assert!(folder.look(Kind::Open, &[(name.as_bytes(), there)]).is_err(), "{name}");
            assert!(folder.look(Kind::Save, &[(name.as_bytes(), there)]).is_err(), "{name}");
            assert!(folder.look(Kind::Save, &[(name.as_bytes(), There::Nothing)]).is_err(), "{name}");
        }
        let other = there(&folder.file("other"));
        for wrong in [other, There::Nothing] {
            assert!(folder.look(Kind::Open, &[(b"file", wrong)]).is_err(), "{wrong:?}");
            assert!(folder.look(Kind::Save, &[(b"file", wrong)]).is_err(), "{wrong:?}");
        }
        assert!(folder.look(Kind::Open, &[(b"gone", other)]).is_err());
        // One of two that is wrong takes the other with it.
        assert!(folder.look(Kind::Open, &[(b"file", there(&file)), (b"gone", other)]).is_err());
    }

    #[test]
    fn a_name_for_a_new_file_must_be_free() {
        let folder = Folder::new("new");
        assert!(folder.look(Kind::Save, &[(b"new", There::Nothing)]).is_ok_and(|found| found.uris.len() == 1));
        folder.file("new");
        assert!(folder.look(Kind::Save, &[(b"new", There::Nothing)]).is_err());
    }

    #[test]
    fn rights_are_the_persons() {
        if is_root() {
            return; // Every file is root's to read and write.
        }
        let folder = Folder::new("rights");
        let file = folder.file("file");
        let item = [(b"file".as_slice(), there(&file))];
        let with = |mode| fs::set_permissions(&file, fs::Permissions::from_mode(mode)).expect("its rights");
        with(0o400);
        assert!(folder.look(Kind::Open, &item).is_ok_and(|found| !found.is_writable));
        assert!(folder.look(Kind::Save, &item).is_err());
        with(0o000);
        assert!(folder.look(Kind::Open, &item).is_err());
        with(0o600);
        fs::set_permissions(&folder.0, fs::Permissions::from_mode(0o500)).expect("its rights");
        assert!(folder.look(Kind::Save, &item).is_ok());
        assert!(folder.look(Kind::Save, &[(b"new", There::Nothing)]).is_err());
        fs::set_permissions(&folder.0, fs::Permissions::from_mode(0o700)).expect("its rights");
    }

    #[test]
    fn the_folder_is_followed_and_not_its_name() {
        let folder = Folder::new("moved");
        let file = folder.file("file");
        let choice = Choice { folder: folder.open(), items: vec![(b"file".to_vec(), there(&file))], is_save: false };
        let moved = Folder(folder.0.with_extension("away"));
        fs::rename(&folder.0, &moved.0).expect("moved");
        fs::create_dir(&folder.0).expect("another one");
        let places = Places::default();
        let place = places.take(&choice).expect("a place");
        let found = choice.look(&Progress::default(), &place).expect("the file");
        assert_eq!(found.uris, [uri(&moved.0.join("file"))]);

        let deleted = Folder::new("deleted");
        let choice = Choice { folder: deleted.open(), items: vec![(b"new".to_vec(), There::Nothing)], is_save: true };
        fs::remove_dir(&deleted.0).expect("deleted");
        drop(place);
        let place = places.take(&choice).expect("a place");
        assert!(choice.look(&Progress::default(), &place).is_err());
    }

    #[test]
    fn a_look_that_nobody_waits_for_ends() {
        let folder = Folder::new("stopped");
        let choice = Choice { folder: folder.open(), items: vec![(b"new".to_vec(), There::Nothing)], is_save: true };
        let (places, progress) = (Places::default(), Progress::default());
        let place = places.take(&choice).expect("a place");
        progress.stop();
        assert!(choice.look(&progress, &place).is_err());
        assert_eq!(progress.done(), 0);
    }

    #[test]
    fn places_are_one_a_mount_and_four_in_all() {
        let places = Places::default();
        let first = places.take_at(1).expect("a place");
        assert!(places.take_at(1).is_none());
        let others: Vec<_> = (2..=4).map(|mount| places.take_at(mount).expect("a place")).collect();
        assert!(places.take_at(5).is_none());
        // The same device at two mounts.
        assert!(first.is_first_at((8, 1)) && first.is_first_at((8, 1)));
        assert!(others.iter().all(|other| !other.is_first_at((8, 1)) && other.is_first_at((8, 2)) == (other.mount == 2)));
        drop(first);
        assert!(others.iter().any(|other| other.is_first_at((8, 1))));
        assert!(places.take_at(1).is_some());
    }

    fn answer(folders: usize, items: Vec<(u32, &[u8], u32, u64, u64)>) -> Answer {
        let folder = || zvariant::OwnedFd::from(rustix::fs::open("/", OFlags::PATH, Mode::empty()).expect("a folder"));
        let items = items.into_iter().map(|(folder, name, there, device, inode)| (folder, name.to_vec(), there, device, inode)).collect();
        Answer { folders: Some((0..folders).map(|_| folder()).collect()), items: Some(items), filter: None }
    }

    #[test]
    fn an_answer_that_does_not_fit_is_refused() {
        let good: (u32, &[u8], u32, u64, u64) = (0, b"a", 1, 5, 6);
        let is_taken = |folders, items, kind, allows_several| Choice::read(answer(folders, items), kind, allows_several).is_ok();
        assert!(is_taken(1, vec![good], Kind::Open, false) && is_taken(1, vec![good], Kind::Save, false));
        assert!(is_taken(1, vec![good; 1000], Kind::Open, true) && !is_taken(1, vec![good; 1001], Kind::Open, true));
        assert!(!is_taken(1, vec![good; 2], Kind::Open, false) && !is_taken(1, vec![good; 2], Kind::Save, false));
        assert!(!is_taken(1, vec![], Kind::Open, true) && !is_taken(0, vec![good], Kind::Open, true) && !is_taken(2, vec![good], Kind::Open, true));
        assert!(is_taken(1, vec![(0, b"a", 0, 0, 0)], Kind::Save, false) && !is_taken(1, vec![(0, b"a", 0, 0, 0)], Kind::Open, false));
        assert!(is_taken(1, vec![(0, b"a", 2, 0, 0)], Kind::Open, false) && is_taken(1, vec![(0, b"a", 2, 0, 0)], Kind::Save, false));
        for wrong in [(1, b"a".as_slice(), 1, 5, 6), (0, b"", 1, 5, 6), (0, b"..", 1, 5, 6), (0, b"a/b", 1, 5, 6), (0, b"a\0", 1, 5, 6), (0, b"a", 3, 0, 0), (0, b"a", 0, 5, 6), (0, b"a", 2, 5, 6)] {
            assert!(!is_taken(1, vec![wrong], Kind::Save, false), "{wrong:?}");
        }
        assert!(Choice::read(Answer { folders: None, items: None, filter: None }, Kind::Open, true).is_err());
    }
}
