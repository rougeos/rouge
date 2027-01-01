//! The last look at what Files sent, before the front end hears of it: each item through the folder
//! that Files holds open, following no link. A disk may never answer, so every look is on a thread
//! of its own.
use std::ffi::OsStr;
use std::fmt::Write;
use std::os::fd::{AsFd, AsRawFd, OwnedFd};
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use rustix::fs::{Access, AtFlags, FileType, Mode, OFlags, StatxAttributes, StatxFlags};
use rustix::io::Errno;
use zbus::zvariant::{self, DeserializeDict, Type};

use super::request::{Kind, is_name};

const MAX_ITEMS: usize = 1000;

/// Which folder, the name in it, what is there, and its device and inode.
type Item = (u32, Vec<u8>, u32, u64, u64);

/// Files' answer, as it is on the bus.
#[derive(Debug, DeserializeDict, Type)]
#[zvariant(signature = "dict", crate = "zbus::zvariant")]
pub struct Answer {
    folders: Option<Vec<zvariant::OwnedFd>>,
    items: Option<Vec<Item>>,
    pub filter: Option<u32>,
    /// What the person chose of saving and reading only, where the request offered it.
    pub access: Option<String>,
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
    /// The name of the folder itself is empty.
    items: Vec<(Vec<u8>, There)>,
    kind: Kind,
    /// The kernel's number of the mount it is on: what can stop answering as a whole.
    pub mount: u64,
}

/// What the front end is told.
#[derive(Debug, PartialEq, Eq)]
pub struct Found {
    pub uris: Vec<String>,
    /// Whether the person can write any of them. The app gets the rest too; the file system refuses a save to them.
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
            let is_itself = name.is_empty() && kind == Kind::OpenFolders;
            if folder != 0 || !(is_itself || is_name(&name)) {
                return Err("Files sent an item with no name, or in no folder");
            }
            items.push((name, there));
        }
        let folder = folder.into();
        Ok(Self { mount: mount(&folder), folder, items, kind })
    }

    /// Runs on a thread of its own. `files` is the folder that the person sees as Files.
    pub fn look(self, progress: &Progress, files: &Path) -> Result<Found, &'static str> {
        let path = path_of(&self.folder)?;
        // For a save the front end opens the folder, and for the rest what was chosen.
        if self.kind == Kind::Save && rustix::fs::access(link(&self.folder), Access::READ_OK).is_err() {
            return Err("the folder to save in cannot be read");
        }
        // Of the folder that is open, whatever led to it: nothing in a private one is handed out. A
        // move after this changes its path, which is looked at again at the end.
        if is_private(&self.folder, files) {
            return Err("what was chosen is one that no app is given");
        }
        progress.step();
        let (mut uris, mut is_writable) = (Vec::with_capacity(self.items.len()), false);
        for (name, there) in &self.items {
            if progress.is_stopped() {
                return Err("nobody waits for it any more");
            }
            // Joined with an empty name, a path gets a slash at its end.
            let address = if name.is_empty() { path.clone() } else { path.join(OsStr::from_bytes(name)) };
            is_writable |= self.is_writable(name, *there, &address, files)?;
            uris.push(uri(&address));
            progress.step();
        }
        // The addresses are of the folder as it is now, however long the items took.
        if path_of(&self.folder)? != path {
            return Err("the folder has another path than before");
        }
        Ok(Found { uris, is_writable })
    }

    /// Whether the person can write it. An error when it is not what was chosen, or not theirs to
    /// give.
    fn is_writable(&self, name: &[u8], there: There, address: &Path, files: &Path) -> Result<bool, &'static str> {
        let flags = OFlags::PATH | OFlags::NOFOLLOW | OFlags::CLOEXEC;
        let name = if name.is_empty() { b"." } else { name };
        let item = match rustix::fs::openat(&self.folder, OsStr::from_bytes(name), flags, Mode::empty()) {
            Ok(item) => item,
            Err(Errno::NOENT) if there == There::Nothing => {
                let access = Access::WRITE_OK | Access::EXEC_OK;
                return rustix::fs::access(link(&self.folder), access).map(|()| true).map_err(|_| "no file can be added to the folder");
            }
            Err(_) => return Err("a chosen file is gone, or cannot be reached"),
        };
        let found = rustix::fs::fstat(&item).map_err(|_| "a chosen file cannot be read")?;
        let (is_right, reading) = match (self.kind, FileType::from_raw_mode(found.st_mode)) {
            (Kind::OpenFolders, kind) => (kind == FileType::Directory, Access::READ_OK | Access::EXEC_OK),
            (Kind::OpenFiles | Kind::Save, kind) => (kind == FileType::RegularFile, Access::READ_OK),
        };
        if !is_right {
            return Err("a chosen item is no plain file, or no folder where one was asked for");
        }
        match there {
            There::Item { device, inode } if (device, inode) == (found.st_dev, found.st_ino) => {}
            There::Unnumbered if !has_lasting_numbers(&item) => {}
            _ => return Err("a chosen file is another one now, or a new name is taken"),
        }
        if self.kind == Kind::OpenFolders {
            if path_of(&item)? != address {
                return Err("a chosen folder has another path than before");
            }
            if !may_be_given(&item, address, files) {
                return Err("a chosen folder is one that no app is given");
            }
        }
        let is_writable = rustix::fs::access(link(&item), Access::WRITE_OK).is_ok();
        match self.kind {
            Kind::Save if !is_writable => Err("a file that is to be replaced cannot be written"),
            Kind::OpenFiles | Kind::OpenFolders if rustix::fs::access(link(&item), reading).is_err() => Err("a chosen item cannot be read"),
            _ => Ok(is_writable),
        }
    }
}

/// The kernel's own path of an open folder. It is taken only if it leads there.
fn path_of(folder: &OwnedFd) -> Result<PathBuf, &'static str> {
    let open = rustix::fs::fstat(folder).map_err(|_| "the folder cannot be read")?;
    if FileType::from_raw_mode(open.st_mode) != FileType::Directory {
        return Err("what Files sent open is no folder");
    }
    // Of a folder that is deleted, the kernel gives one that leads nowhere.
    let path = std::fs::read_link(link(folder)).map_err(|_| "the folder has no path")?;
    let flags = OFlags::PATH | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC;
    let there = rustix::fs::open(&path, flags, Mode::empty()).and_then(rustix::fs::fstat).map_err(|_| "the folder's path leads nowhere")?;
    if (there.st_dev, there.st_ino) != (open.st_dev, open.st_ino) {
        return Err("the folder's path leads elsewhere");
    }
    Ok(path)
}

/// Whether this open folder is in the account's folder (Home) and neither Files nor in it: Home
/// itself, the settings, the folders of apps, the Trash, and all that is in them. No app is given a
/// file, a folder or a new name there. By what it is, wherever it shows, so that no link, `..` or move
/// leads round it. Where that cannot be told, it is.
fn is_private(folder: &OwnedFd, files: &Path) -> bool {
    let id = |found: rustix::fs::Stat| (found.st_dev, found.st_ino);
    let up = |from: &OwnedFd| rustix::fs::openat(from, "..", OFlags::PATH | OFlags::DIRECTORY | OFlags::CLOEXEC, Mode::empty());
    let account = files.parent().and_then(|account| rustix::fs::stat(account).ok()).map(id);
    let (Some(account), Ok(mut here), Ok(mut above)) = (account, rustix::fs::fstat(folder).map(id), up(folder)) else { return true };
    // Not there, and nothing in the account's folder is in it.
    let files = rustix::fs::stat(files).ok().map(id);
    loop {
        if Some(here) == files {
            return false;
        }
        if here == account {
            return true;
        }
        let Ok(found) = rustix::fs::fstat(&above).map(id) else { return true };
        // The root is its own parent.
        if found == here {
            return false;
        }
        here = found;
        let Ok(parent) = up(&above) else { return true };
        above = parent;
    }
}

/// Whether an app may be given this open folder with all that is in it (docs/file-dialogs.md, 5): one
/// inside the person's Files, unless it is hidden there, a folder on an external disk, or a disk or a
/// share in /var/mnt and what is on it. Never Files as a whole, nor what is beside it in Home: the
/// settings, the keys, the folders of apps, the Trash. Never an external disk as a whole (D456). What
/// cannot be told is not given.
fn may_be_given(folder: &OwnedFd, path: &Path, files: &Path) -> bool {
    // Folders are compared, and not their paths: more than one can lead to the same. From each its
    // own parent is opened, so no name is followed.
    let id = |found: rustix::fs::Stat| (found.st_dev, found.st_ino);
    let up = |from: &OwnedFd| rustix::fs::openat(from, "..", OFlags::PATH | OFlags::DIRECTORY | OFlags::CLOEXEC, Mode::empty());
    let (Ok(files), Ok(mut here), Ok(mut above)) = (rustix::fs::stat(files).map(id), rustix::fs::fstat(folder).map(id), up(folder)) else { return false };
    // By what it is, wherever it shows. The path's own rule, below, has to agree.
    if here == files || is_a_disks_top(folder) != Some(false) {
        return false;
    }
    let mut name = std::fs::read_link(link(folder));
    loop {
        match rustix::fs::fstat(&above).map(id) {
            Ok(found) if found == files => return name.is_ok_and(|path| path.file_name().is_some_and(|name| !name.as_bytes().starts_with(b"."))),
            // The root is its own parent.
            Ok(found) if found == here => return is_on_disk(path),
            Ok(found) => (here, name) = (found, std::fs::read_link(link(&above))),
            Err(_) => return false,
        }
        let Ok(parent) = up(&above) else { return false };
        above = parent;
    }
}

/// Whether this open folder is the top of an external disk: the root of a mount that shows what is
/// mounted in /run/media, there or at any other place. None when that cannot be told. No disk is
/// asked.
fn is_a_disks_top(folder: &OwnedFd) -> Option<bool> {
    let found = rustix::fs::statx(folder, "", AtFlags::EMPTY_PATH | AtFlags::STATX_DONT_SYNC, StatxFlags::empty()).ok()?;
    if !found.stx_attributes_mask.contains(StatxAttributes::MOUNT_ROOT) {
        return None;
    }
    // A folder on a disk is not, and neither is a btrfs subvolume, which is no mount.
    if !found.stx_attributes.contains(StatxAttributes::MOUNT_ROOT) {
        return Some(false);
    }
    // Read as bytes: a mount's path need not be text.
    shows_a_disk(&std::fs::read("/proc/self/mountinfo").ok()?, mount(folder))
}

/// Of the kernel's list of mounts (proc_pid_mountinfo(5)): whether what the mount `id` shows is also
/// what a mount in /run/media shows. That is the same file system, from the same folder in it. None
/// when the list does not have `id`.
fn shows_a_disk(mounts: &[u8], id: u64) -> Option<bool> {
    // The mount's number, its file system, the folder in that which it shows, and where.
    let lines = mounts.split(|byte| *byte == b'\n').filter_map(|line| {
        let mut fields = line.split(|byte| *byte == b' ');
        let number = std::str::from_utf8(fields.next()?).ok()?.parse::<u64>().ok()?;
        let _parent = fields.next()?;
        Some((number, (fields.next()?, fields.next()?), fields.next()?))
    });
    let (_, shown, _) = lines.clone().find(|line| line.0 == id)?;
    let mut lines = lines;
    Some(lines.any(|(_, other, place)| other == shown && place.starts_with(b"/run/media/")))
}

/// Where the disks are that a person puts in, by the path: below a disk's own folder, which is by
/// account and name, and in /var/mnt by name alone.
fn is_on_disk(folder: &Path) -> bool {
    [("/run/media", 3), ("/var/mnt", 1)].into_iter().any(|(place, least)| folder.strip_prefix(place).is_ok_and(|rest| rest.components().count() >= least))
}

/// btrfs, ext4, XFS and tmpfs, by the numbers the kernel gives file systems. On these Files can
/// always say which item it means, and it has to where the file system does not say which it is.
fn has_lasting_numbers(item: &OwnedFd) -> bool {
    rustix::fs::fstatfs(item).map_or(true, |system| matches!(system.f_type, 0x9123_683E | 0xEF53 | 0x5846_5342 | 0x0102_1994))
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

/// How far a look is, for the side that waits for it: the folder is one step, and each item. Files
/// counts its own look in the same way.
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

/// Asks the kernel, and no disk. All whose mount is not known count as one.
fn mount(open: &OwnedFd) -> u64 {
    let text = std::fs::read_to_string(format!("/proc/self/fdinfo/{}", open.as_raw_fd())).unwrap_or_default();
    text.lines().find_map(|line| line.strip_prefix("mnt_id:")?.trim().parse().ok()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::os::unix::fs::{MetadataExt, PermissionsExt, symlink};
    use std::process::Command;

    /// A folder of the test's own, taken away again.
    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str) -> Self {
            Self::at(&std::env::temp_dir(), name)
        }

        fn at(place: &Path, name: &str) -> Self {
            let path = place.join(format!("rouge-portal-{}-{name}", std::process::id()));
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
            let items = items.iter().map(|(name, there)| (name.to_vec(), *there)).collect();
            Choice { folder: self.open(), items, kind, mount: 0 }.look(&Progress::default(), &self.0)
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
        let items = vec![(b"b #1?%.txt".to_vec(), there(&b)), (b"a".to_vec(), there(&a))];
        let progress = Progress::default();
        let found = Choice { folder: folder.open(), items, kind: Kind::OpenFiles, mount: 0 }.look(&progress, &folder.0).expect("both");
        assert_eq!(progress.done(), 3, "the folder is a step, and each item");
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
            assert!(folder.look(Kind::OpenFiles, &[(name.as_bytes(), there)]).is_err(), "{name}");
            assert!(folder.look(Kind::Save, &[(name.as_bytes(), there)]).is_err(), "{name}");
            assert!(folder.look(Kind::Save, &[(name.as_bytes(), There::Nothing)]).is_err(), "{name}");
        }
        let other = there(&folder.file("other"));
        for wrong in [other, There::Nothing] {
            assert!(folder.look(Kind::OpenFiles, &[(b"file", wrong)]).is_err(), "{wrong:?}");
            assert!(folder.look(Kind::Save, &[(b"file", wrong)]).is_err(), "{wrong:?}");
        }
        assert!(folder.look(Kind::OpenFiles, &[(b"gone", other)]).is_err());
        // One of two that is wrong takes the other with it.
        assert!(folder.look(Kind::OpenFiles, &[(b"file", there(&file)), (b"gone", other)]).is_err());
    }

    #[test]
    fn a_file_system_with_lasting_numbers_has_them_said() {
        let folder = Folder::at(Path::new("/dev/shm"), "numbers");
        let file = folder.file("file");
        assert!(folder.look(Kind::OpenFiles, &[(b"file", there(&file))]).is_ok());
        assert!(folder.look(Kind::OpenFiles, &[(b"file", There::Unnumbered)]).is_err());
        assert!(!has_lasting_numbers(&rustix::fs::open("/proc/self/status", OFlags::PATH, Mode::empty()).expect("a file")));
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
        assert!(folder.look(Kind::OpenFiles, &item).is_ok_and(|found| !found.is_writable));
        assert!(folder.look(Kind::Save, &item).is_err());
        let beside = folder.file("beside");
        let both = [item[0], (b"beside".as_slice(), there(&beside))];
        assert!(folder.look(Kind::OpenFiles, &both).is_ok_and(|found| found.is_writable && found.uris.len() == 2), "one that is read-only takes the right from the other");
        with(0o000);
        assert!(folder.look(Kind::OpenFiles, &item).is_err());
        with(0o600);
        fs::set_permissions(&folder.0, fs::Permissions::from_mode(0o500)).expect("its rights");
        assert!(folder.look(Kind::Save, &item).is_ok());
        assert!(folder.look(Kind::Save, &[(b"new", There::Nothing)]).is_err());
        // The front end reads the folder for a save, and not the file.
        fs::set_permissions(&folder.0, fs::Permissions::from_mode(0o300)).expect("its rights");
        assert!(folder.look(Kind::Save, &item).is_err() && folder.look(Kind::Save, &[(b"new", There::Nothing)]).is_err());
        assert!(folder.look(Kind::OpenFiles, &item).is_ok());
        fs::set_permissions(&folder.0, fs::Permissions::from_mode(0o700)).expect("its rights");
        with(0o200);
        assert!(folder.look(Kind::Save, &item).is_ok());
    }

    #[test]
    fn a_folder_is_given_with_the_persons_rights() {
        let home = Folder::new("folders");
        let photos = home.0.join("Photos");
        fs::create_dir_all(photos.join("2026")).expect("folders");
        home.file("file");
        symlink(&photos, home.0.join("link")).expect("a link");
        let item = |name: &str| (name.as_bytes().to_vec(), there(&home.0.join(name)));
        let look = |folder: &Path, items| {
            let folder = rustix::fs::open(folder, OFlags::PATH | OFlags::DIRECTORY, Mode::empty()).expect("the folder");
            Choice { folder, items, kind: Kind::OpenFolders, mount: 0 }.look(&Progress::default(), &home.0)
        };
        let address = uri(&photos);
        assert_eq!(look(&home.0, vec![item("Photos")]), Ok(Found { uris: vec![address.clone()], is_writable: true }));
        assert_eq!(look(&photos, vec![(Vec::new(), there(&photos))]), Ok(Found { uris: vec![address], is_writable: true }), "itself, with no slash at its end");
        for wrong in ["file", "link"] {
            assert!(look(&home.0, vec![item(wrong)]).is_err(), "{wrong}");
        }
        assert!(look(&photos, vec![(Vec::new(), there(&home.0))]).is_err(), "another one than Files says");
        assert!(look(&home.0, vec![item("Photos"), (Vec::new(), there(&home.0))]).is_err(), "Home takes the other with it");
        if is_root() {
            return; // Every folder is root's to read and write.
        }
        for (mode, expected) in [(0o500, Some(false)), (0o300, None), (0o600, None), (0o700, Some(true))] {
            fs::set_permissions(&photos, fs::Permissions::from_mode(mode)).expect("its rights");
            assert_eq!(look(&home.0, vec![item("Photos")]).ok().map(|found| found.is_writable), expected, "{mode:o}");
        }
    }

    fn is_given(path: &Path, home: &Path) -> bool {
        let folder = rustix::fs::open(path, OFlags::PATH | OFlags::DIRECTORY, Mode::empty());
        folder.is_ok_and(|folder| may_be_given(&folder, &path_of(&folder).expect("its path"), home))
    }

    #[test]
    fn only_folders_that_are_the_persons_are_given() {
        let account = Folder::new("account");
        let home = account.0.join("files");
        for folder in ["files/Photos/.git", "files/.hidden/in it", "config/keys", "apps/org.example.App"] {
            fs::create_dir_all(account.0.join(folder)).expect("a folder");
        }
        for (folder, expected) in [
            ("files/Photos", true),
            ("files/Photos/.git", true),
            ("files/.hidden", false),
            ("files/.hidden/in it", false),
            ("files", false),
            ("", false),
            ("config", false),
            ("config/keys", false),
            ("apps/org.example.App", false),
            ("not there", false),
        ] {
            let path = account.0.components().chain(Path::new(folder).components()).collect::<PathBuf>();
            assert_eq!(is_given(&path, &home), expected, "{folder}");
        }
        for folder in ["/", "/usr", "/usr/share", "/etc", "/proc", "/tmp"] {
            assert!(!is_given(Path::new(folder), &home), "{folder}");
        }
        // Home can also be reached through a disk that is mounted a second time.
        let twice = rustix::fs::open(&home, OFlags::PATH | OFlags::DIRECTORY, Mode::empty()).expect("Home");
        assert!(!may_be_given(&twice, Path::new("/run/media/anna/DISK/files"), &home), "Home itself, whatever its path");
        // The account's folder can have a link above it, as /home is one to /var/home.
        let beside = Folder::new("beside");
        symlink(&account.0, beside.0.join("home")).expect("a link");
        assert!(is_given(&home.join("Photos"), &beside.0.join("home/files")) && !is_given(&home, &beside.0.join("home/files")));
        assert!(!is_given(&home.join("Photos"), &account.0.join("no home")), "with no Home, nothing is in it");
    }

    #[test]
    fn the_open_folder_is_judged_and_not_its_name() {
        let account = Folder::new("judged");
        let (home, config, photos) = (account.0.join("files"), account.0.join("config"), account.0.join("files/Photos"));
        for folder in [config.join("keys"), photos.clone(), home.join("keys")] {
            fs::create_dir_all(folder).expect("a folder");
        }
        let open = |path: &Path| rustix::fs::open(path, OFlags::PATH | OFlags::DIRECTORY, Mode::empty()).expect("a folder");
        let (keys, given) = (open(&config.join("keys")), open(&photos));
        fs::rename(&config, account.0.join("away")).expect("moved");
        symlink(&home, &config).expect("a link");
        assert!(!may_be_given(&keys, &config.join("keys"), &home), "its name leads into Home now");
        assert!(may_be_given(&given, &photos, &home));
        fs::rename(&photos, home.join(".Photos")).expect("moved");
        assert!(!may_be_given(&given, &photos, &home), "it is a hidden one now");
        let chosen = there(&home.join("keys"));
        let choice = Choice { folder: open(&home), items: Vec::new(), kind: Kind::OpenFolders, mount: 0 };
        assert_eq!(choice.is_writable(b"keys", chosen, &home.join("keys"), &home), Ok(true));
        assert!(choice.is_writable(b"keys", chosen, &photos, &home).is_err(), "it is not at that address");
    }

    /// Home as it is laid out: `files`, and beside it what no app is given. A link in Files leads to
    /// each of those, and `..` does.
    #[test]
    fn nothing_of_home_outside_files_is_handed_out() {
        let account = Folder::new("private");
        let home = account.0.join("files");
        for folder in ["files/Trips", "apps/org.example.App", "config/desktop", "trash/files/Old", "trash/info"] {
            fs::create_dir_all(account.0.join(folder)).expect("a folder");
        }
        let open = |path: &Path| rustix::fs::open(path, OFlags::PATH | OFlags::DIRECTORY, Mode::empty()).expect("a folder");
        let look = |folder: OwnedFd, kind, name: &str, there| {
            let choice = Choice { folder, items: vec![(name.as_bytes().to_vec(), there)], kind, mount: 0 };
            choice.look(&Progress::default(), &home).map(|found| found.uris)
        };
        let private = Err("what was chosen is one that no app is given");
        let places = [("", "Home"), ("apps", "apps"), ("apps/org.example.App", "an app"), ("config", "settings"), ("config/desktop", "in settings"),
            ("trash", "the Trash"), ("trash/files", "its files"), ("trash/files/Old", "a folder in it"), ("trash/info", "its records")];
        for (at, (place, what)) in places.into_iter().enumerate() {
            let place = account.0.join(place);
            let file = place.join("secret");
            fs::write(&file, "secret").expect("a file");
            let link = home.join(format!("way{at}"));
            symlink(&place, &link).expect("a link");
            let dots = home.join("Trips/../..").join(place.strip_prefix(&account.0).expect("below"));
            for path in [&place, &link, &dots] {
                assert_eq!(look(open(path), Kind::OpenFiles, "secret", there(&file)), private, "{what}: {path:?}");
                assert_eq!(look(open(path), Kind::Save, "secret", there(&file)), private, "{what}, saved over: {path:?}");
                assert_eq!(look(open(path), Kind::Save, "new", There::Nothing), private, "{what}, a new name: {path:?}");
                assert!(look(open(path), Kind::OpenFolders, "", there(&place)).is_err(), "{what}, as a folder: {path:?}");
            }
        }

        // What is in Files is given as ever, and no longer once it is in the Trash.
        let trips = home.join("Trips");
        let file = trips.join("map");
        fs::write(&file, "map").expect("a file");
        let chosen = there(&file);
        assert!(look(open(&trips), Kind::OpenFiles, "map", chosen).is_ok());
        assert!(look(open(&home), Kind::Save, "new", There::Nothing).is_ok());
        let held = open(&trips);
        fs::rename(&trips, account.0.join("trash/files/Trips")).expect("moved");
        assert_eq!(look(held, Kind::OpenFiles, "map", chosen), private, "moved to the Trash between the looks");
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
    fn a_disks_top_is_told_from_the_kernels_list() {
        let list = b"1 0 8:1 / / rw - ext4 a rw\n2 1 8:2 / /run/media/anna/My\\040Stick rw - vfat b rw\n3 1 8:2 / /home/a/Stick rw - vfat b rw\n\
            4 1 8:2 /DCIM /home/a/DCIM rw - vfat b rw\n5 1 0:7 / /var/mnt/\xff rw - nfs d rw\n6 1 0:9 /@disk /run/media/anna/B rw - btrfs e rw\n7 1 0:9 /@disk /mnt rw - btrfs e rw\n";
        for (id, expected) in [(1, Some(false)), (2, Some(true)), (3, Some(true)), (4, Some(false)), (5, Some(false)), (6, Some(true)), (7, Some(true)), (8, None), (0, None)] {
            assert_eq!(shows_a_disk(list, id), expected, "{id}");
        }
    }

    /// The disks are real mounts, in a user and a mount namespace of their own, in which the test
    /// runs itself again. Where a system refuses that, the test says UNJUDGED; with
    /// ROUGE_PORTAL_MOUNTS set, as in the workflow, it fails.
    #[test]
    fn an_external_disk_is_never_given_whole() {
        const INSIDE: &str = "ROUGE_PORTAL_IN_A_NAMESPACE";
        if std::env::var_os(INSIDE).is_none() {
            let namespace = ["--user", "--map-root-user", "--mount"];
            if !Command::new("unshare").args(namespace).arg("true").status().is_ok_and(|status| status.success()) {
                assert!(std::env::var_os("ROUGE_PORTAL_MOUNTS").is_none(), "no namespace of its own can be made");
                // Past the test runner, which keeps what a test prints.
                let said = format_args!("UNJUDGED an_external_disk_is_never_given_whole: no namespace of its own can be made here\n");
                let _ = std::io::Write::write_fmt(&mut std::io::stderr(), said);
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
        let account = Folder::new("disks");
        let home = account.0.join("files");
        fs::create_dir(&home).expect("Files");
        let at = |place: &str| place.strip_prefix("~/").map_or_else(|| PathBuf::from(place), |rest| home.join(rest));
        let mut asked = 0;
        for line in include_str!("../../../../kit/crates/core/src/file_requests/disk-folders.txt").lines().filter(|line| !line.is_empty() && !line.starts_with('#')) {
            match line.split(' ').collect::<Vec<_>>()[..] {
                ["tmpfs", place] => mount(&["-t", "tmpfs", "none"], &at(place)),
                ["dir", place] => fs::create_dir(at(place)).expect("a folder"),
                ["bind", from, to] => mount(&["--bind", from], &at(to)),
                [word @ ("yes" | "no"), place] => {
                    assert_eq!(is_given(&at(place), &home), word == "yes", "{place}");
                    asked += 1;
                }
                _ => panic!("{line}"),
            }
        }
        assert!(asked > 10);
        let stick = Path::new("/run/media/anna/STICK");
        let file = stick.join("file");
        fs::write(&file, "file").expect("a file");

        // The whole look: the folder is refused, and a file at the top is opened and saved as before.
        let look = |kind, name: &[u8], there| {
            let folder = rustix::fs::open(stick, OFlags::PATH | OFlags::DIRECTORY, Mode::empty()).expect("the disk");
            Choice { folder, items: vec![(name.to_vec(), there)], kind, mount: 0 }.look(&Progress::default(), &home)
        };
        assert_eq!(look(Kind::OpenFolders, b"", there(stick)), Err("a chosen folder is one that no app is given"));
        assert!(look(Kind::OpenFolders, b"DCIM", there(&stick.join("DCIM"))).is_ok());
        let found = Ok(Found { uris: vec![uri(&file)], is_writable: true });
        assert_eq!(look(Kind::OpenFiles, b"file", there(&file)), found);
        assert_eq!(look(Kind::Save, b"file", there(&file)), found);
        assert!(look(Kind::Save, b"new", There::Nothing).is_ok());
    }

    #[test]
    fn the_folder_is_followed_and_not_its_name() {
        let folder = Folder::new("moved");
        let file = folder.file("file");
        let choice = Choice { folder: folder.open(), items: vec![(b"file".to_vec(), there(&file))], kind: Kind::OpenFiles, mount: 0 };
        let moved = Folder(folder.0.with_extension("away"));
        fs::rename(&folder.0, &moved.0).expect("moved");
        fs::create_dir(&folder.0).expect("another one");
        let found = choice.look(&Progress::default(), Path::new("/usr/nowhere")).expect("the file");
        assert_eq!(found.uris, [uri(&moved.0.join("file"))]);

        let deleted = Folder::new("deleted");
        let choice = Choice { folder: deleted.open(), items: vec![(b"new".to_vec(), There::Nothing)], kind: Kind::Save, mount: 0 };
        fs::remove_dir(&deleted.0).expect("deleted");
        assert!(choice.look(&Progress::default(), Path::new("/usr/nowhere")).is_err());
    }

    #[test]
    fn the_addresses_are_of_where_the_folder_is_at_the_end() {
        let folder = Folder::new("moves");
        let away = folder.0.with_extension("away");
        let item = (b"file".to_vec(), there(&folder.file("file")));
        // Moved after the look's first step and before its last: seldom at the first try.
        let is_seen = (0..200).any(|_| {
            let progress = Progress::default();
            let choice = Choice { folder: folder.open(), items: vec![item.clone(); MAX_ITEMS], kind: Kind::OpenFiles, mount: 0 };
            let (found, is_during) = std::thread::scope(|threads| {
                let look = threads.spawn(|| choice.look(&progress, Path::new("/usr/nowhere")));
                while progress.done() == 0 {
                    std::hint::spin_loop();
                }
                fs::rename(&folder.0, &away).expect("moved");
                let is_during = progress.done() <= MAX_ITEMS as u32;
                (look.join().expect("its end"), is_during)
            });
            fs::rename(&away, &folder.0).expect("moved back");
            assert!(!is_during || found == Err("the folder has another path than before"), "{:?}", found.map(|found| found.uris.first().cloned()));
            is_during
        });
        assert!(is_seen, "it was never moved in time");
    }

    #[test]
    fn a_look_that_nobody_waits_for_ends() {
        let folder = Folder::new("stopped");
        let choice = Choice { folder: folder.open(), items: vec![(b"new".to_vec(), There::Nothing)], kind: Kind::Save, mount: 0 };
        let progress = Progress::default();
        progress.stop();
        assert!(choice.look(&progress, Path::new("/usr/nowhere")).is_err());
        assert_eq!(progress.done(), 1, "the folder, and no item");
    }

    #[test]
    fn a_mount_has_a_number() {
        let numbers = ["/", "/", "/proc"].map(|path| mount(&rustix::fs::open(path, OFlags::PATH, Mode::empty()).expect("a folder")));
        assert!(numbers[0] != 0 && numbers[0] == numbers[1] && numbers[0] != numbers[2], "{numbers:?}");
    }

    fn answer(folders: usize, items: Vec<(u32, &[u8], u32, u64, u64)>) -> Answer {
        let folder = || zvariant::OwnedFd::from(rustix::fs::open("/", OFlags::PATH, Mode::empty()).expect("a folder"));
        let items = items.into_iter().map(|(folder, name, there, device, inode)| (folder, name.to_vec(), there, device, inode)).collect();
        Answer { folders: Some((0..folders).map(|_| folder()).collect()), items: Some(items), filter: None, access: None }
    }

    #[test]
    fn an_answer_that_does_not_fit_is_refused() {
        let good: (u32, &[u8], u32, u64, u64) = (0, b"a", 1, 5, 6);
        let is_taken = |folders, items, kind, allows_several| Choice::read(answer(folders, items), kind, allows_several).is_ok();
        assert!(is_taken(1, vec![good], Kind::OpenFiles, false) && is_taken(1, vec![good], Kind::Save, false));
        assert!(is_taken(1, vec![good; 1000], Kind::OpenFiles, true) && !is_taken(1, vec![good; 1001], Kind::OpenFiles, true));
        assert!(!is_taken(1, vec![good; 2], Kind::OpenFiles, false) && !is_taken(1, vec![good; 2], Kind::Save, false));
        assert!(!is_taken(1, vec![], Kind::OpenFiles, true) && !is_taken(0, vec![good], Kind::OpenFiles, true) && !is_taken(2, vec![good], Kind::OpenFiles, true));
        assert!(is_taken(1, vec![(0, b"a", 0, 0, 0)], Kind::Save, false) && !is_taken(1, vec![(0, b"a", 0, 0, 0)], Kind::OpenFiles, false));
        assert!(is_taken(1, vec![(0, b"a", 2, 0, 0)], Kind::OpenFiles, false) && is_taken(1, vec![(0, b"a", 2, 0, 0)], Kind::Save, false));
        assert!(is_taken(1, vec![(0, b"", 1, 5, 6)], Kind::OpenFolders, false) && !is_taken(1, vec![(0, b"", 1, 5, 6)], Kind::OpenFiles, false), "the folder itself");
        assert!(!is_taken(1, vec![(0, b"a", 0, 0, 0)], Kind::OpenFolders, false) && !is_taken(1, vec![(0, b"..", 1, 5, 6)], Kind::OpenFolders, false));
        for wrong in [(1, b"a".as_slice(), 1, 5, 6), (0, b"", 1, 5, 6), (0, b"..", 1, 5, 6), (0, b"a/b", 1, 5, 6), (0, b"a\0", 1, 5, 6), (0, b"a", 3, 0, 0), (0, b"a", 0, 5, 6), (0, b"a", 2, 5, 6)] {
            assert!(!is_taken(1, vec![wrong], Kind::Save, false), "{wrong:?}");
        }
        assert!(Choice::read(Answer { folders: None, items: None, filter: None, access: None }, Kind::OpenFiles, true).is_err());
    }
}
