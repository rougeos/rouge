//! Making a folder in an open directory and having it open (packages/fs/README.md): what a copy of a
//! folder needs, so that nothing it writes goes anywhere but into the folder it made.
//!
//! No system has one call for both (read in the source of Linux 7.4: `mkdirat` gives no descriptor,
//! and `open` refuses `O_CREAT` with `O_DIRECTORY`). So another program can take the new folder away
//! between the two and put another in its place. What was opened is looked at before it is given:
//!
//! - It is on the directory's own volume, reached through the same mount, and belongs to this user.
//! - It was not born before the call. Both times are of one clock, the coarse one that the kernel
//!   dates files by, so the folder just made is never the older one. That clock moves every few
//!   milliseconds: a folder made in the same step is not told apart.
//! - It is empty.
//!
//! What passes all three and is not the folder just made is an empty one of this user's, made in the
//! same few milliseconds: nothing of anyone's is in it. On a volume that keeps no date of birth, it can
//! also be an older empty one. If the clock is set back between the two calls, the right folder is
//! refused.
//!
//! Once the folder is made, whatever fails has an answer of its own, [`CreateFolderError::Unproven`]:
//! the folder may still be there, under its name or another. It is never removed here, since that goes
//! by name.
//!
//! Where no item can be proven (`identity.rs`), nothing could show later whose folder it is: refused
//! before anything is made. So is every call on macOS, where an app has no way to work from an open
//! folder.
//!
//! It blocks, as `std::fs` does.

use std::ffi::OsStr;
use std::fmt;
use std::fs::File;
use std::io;
use std::os::fd::BorrowedFd;

use super::entry_name;

/// Why there is no folder to give. Nothing was made in each case but [`CreateFolderError::Unproven`].
#[derive(Debug)]
pub enum CreateFolderError {
    /// An item has the name: a file, a folder, an empty one too, or a link, whatever it leads to.
    Exists,
    /// Nothing proves an item in this directory, or this system has no such operation.
    Unsupported,
    /// The name is not a single entry's: refused before any call.
    InvalidName,
    /// The file system does not take such a name; nothing was made.
    NameRefused,
    /// The volume is full, or the person's share of it.
    NoSpace,
    /// The system refused to make it for another reason (no permission, a directory that was removed,
    /// ...): its own error, which names no path.
    Other(io::Error),
    /// The folder was made and may still be there, but it is not shown to be the one that has the name.
    Unproven(Unproven),
}

/// What stopped a folder that was made from being given.
#[derive(Debug)]
pub enum Unproven {
    /// Another item has the name by now, or none has.
    OtherItem,
    /// The system refused to open it or to say what it is.
    Other(io::Error),
}

impl fmt::Display for CreateFolderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CreateFolderError::Exists => f.write_str("an item with that name exists"),
            CreateFolderError::Unsupported => f.write_str("no folder can be made and proven here"),
            CreateFolderError::InvalidName => f.write_str("the name is not a single entry's name"),
            CreateFolderError::NameRefused => f.write_str("this file system does not take such a name"),
            CreateFolderError::NoSpace => f.write_str("there is no room for the folder"),
            CreateFolderError::Other(e) => write!(f, "the folder was not made: {e}"),
            CreateFolderError::Unproven(Unproven::OtherItem) => f.write_str("the folder was made, and another item has its name"),
            CreateFolderError::Unproven(Unproven::Other(e)) => write!(f, "the folder was made, and could not be opened: {e}"),
        }
    }
}

impl std::error::Error for CreateFolderError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            CreateFolderError::Other(e) | CreateFolderError::Unproven(Unproven::Other(e)) => Some(e),
            _ => None,
        }
    }
}

/// Makes the folder `name` in `directory`, only if no entry has the name, and gives it open for
/// reading. `mode` is its permissions, less what the process's mask takes away.
pub fn create_folder(directory: BorrowedFd<'_>, name: &OsStr, mode: u32) -> Result<File, CreateFolderError> {
    let name = entry_name(name).ok_or(CreateFolderError::InvalidName)?;
    sys::create(directory, &name, mode, || ())
}

#[cfg(target_os = "linux")]
mod sys {
    use super::super::{held, sys as platform};
    use super::{CreateFolderError, Unproven};
    use std::ffi::CStr;
    use std::fs::File;
    use std::io;
    use std::os::fd::{AsRawFd, BorrowedFd, FromRawFd};
    use std::os::unix::fs::MetadataExt;
    use std::time::{Duration, SystemTime};

    /// `meanwhile` runs between making the folder and opening it: where the checks put something else in
    /// its place.
    pub fn create(directory: BorrowedFd<'_>, name: &CStr, mode: u32, meanwhile: impl FnOnce()) -> Result<File, CreateFolderError> {
        let file_system = platform::file_system(directory.as_raw_fd()).map_err(CreateFolderError::Other)?;
        // Asked first: on NTFS nothing is held, and the caller then makes the folder by itself.
        if super::super::is_refused(directory.as_raw_fd(), name) {
            return Err(CreateFolderError::NameRefused);
        }
        // Where an item can be held, the folder that is made can be told from another.
        if !held::HOLDING.contains(&file_system) {
            return Err(CreateFolderError::Unsupported);
        }
        let mut before = file_time().map_err(CreateFolderError::Other)?;
        // FAT and exFAT date a new item in steps of 10 ms, rounded down.
        if matches!(file_system, held::MSDOS | held::EXFAT) {
            before -= Duration::from_nanos(u64::from(before.duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.subsec_nanos() % 10_000_000)));
        }
        // SAFETY: the name is NUL-terminated and lives through the call, and `directory` is borrowed for it.
        if unsafe { libc::mkdirat(directory.as_raw_fd(), name.as_ptr(), mode) } != 0 {
            return Err(refused(io::Error::last_os_error()));
        }
        meanwhile();
        open_made(directory, name, before).map_err(CreateFolderError::Unproven)
    }

    /// Why no folder was made.
    pub fn refused(e: io::Error) -> CreateFolderError {
        match e.raw_os_error() {
            Some(libc::EEXIST) => CreateFolderError::Exists,
            Some(libc::ENOSPC | libc::EDQUOT) => CreateFolderError::NoSpace,
            _ => CreateFolderError::Other(e),
        }
    }

    /// Opens the folder that was just made as `name`, no earlier than `before`.
    pub fn open_made(directory: BorrowedFd<'_>, name: &CStr, before: SystemTime) -> Result<File, Unproven> {
        let flags = libc::O_RDONLY | libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_CLOEXEC;
        // SAFETY: as for `mkdirat`.
        let fd = unsafe { libc::openat(directory.as_raw_fd(), name.as_ptr(), flags) };
        if fd < 0 {
            let e = io::Error::last_os_error();
            return Err(match e.raw_os_error() {
                // Nothing, a file or a link has the name.
                Some(libc::ENOENT | libc::ENOTDIR | libc::ELOOP) => Unproven::OtherItem,
                _ => Unproven::Other(e),
            });
        }
        // SAFETY: `fd` was just returned by openat and nothing else holds it.
        let folder = unsafe { File::from_raw_fd(fd) };
        let mount = |fd| held::mount_of(fd).map_err(Unproven::Other);
        if mount(folder.as_raw_fd())? != mount(directory.as_raw_fd())? {
            return Err(Unproven::OtherItem);
        }
        let facts = folder.metadata().map_err(Unproven::Other)?;
        // SAFETY: the call reads nothing and cannot fail.
        let is_own = facts.uid() == unsafe { libc::geteuid() };
        // An error is a volume that keeps no date of birth.
        let is_older = facts.created().is_ok_and(|born| born < before);
        if !is_own || is_older || !is_empty(&folder).map_err(Unproven::Other)? {
            return Err(Unproven::OtherItem);
        }
        Ok(folder)
    }

    /// Looked at through another opening, so that `folder` stays at its start.
    fn is_empty(folder: &File) -> io::Result<bool> {
        let mut entries = std::fs::read_dir(format!("/proc/self/fd/{}", folder.as_raw_fd()))?;
        Ok(entries.next().transpose()?.is_none())
    }

    /// The time that the kernel would give a file made now.
    pub fn file_time() -> io::Result<SystemTime> {
        let mut now = libc::timespec { tv_sec: 0, tv_nsec: 0 };
        // SAFETY: the call writes one `timespec` to the pointer, or fails.
        if unsafe { libc::clock_gettime(libc::CLOCK_REALTIME_COARSE, &raw mut now) } != 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(SystemTime::UNIX_EPOCH + Duration::new(now.tv_sec as u64, now.tv_nsec as u32))
    }
}

#[cfg(not(target_os = "linux"))]
mod sys {
    use super::CreateFolderError;
    use std::ffi::CStr;
    use std::fs::File;
    use std::os::fd::BorrowedFd;

    pub fn create(_directory: BorrowedFd<'_>, _name: &CStr, _mode: u32, _meanwhile: impl FnOnce()) -> Result<File, CreateFolderError> {
        Err(CreateFolderError::Unsupported)
    }
}

#[cfg(all(test, not(target_os = "linux")))]
mod tests {
    use super::super::tests::Scratch;
    use super::*;
    use std::os::fd::AsFd;

    #[test]
    fn there_is_no_such_operation_here_and_nothing_is_made() {
        let s = Scratch::new("folder");
        assert!(matches!(create_folder(s.dir().as_fd(), OsStr::new("a"), 0o700), Err(CreateFolderError::Unsupported)));
        assert!(s.names().is_empty());
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::super::tests::{Scratch, volumes};
    use super::super::{CopyControl, copy_without_replacing, identify_entries, identify_open};
    use super::*;
    use std::fs::{self, Permissions};
    use std::os::fd::{AsFd, AsRawFd};
    use std::os::unix::ffi::OsStrExt;
    use std::os::unix::fs::{MetadataExt, PermissionsExt, symlink};
    use std::path::Path;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::Duration;

    fn make(s: &Scratch, name: &[u8]) -> Result<File, CreateFolderError> {
        create_folder(s.dir().as_fd(), OsStr::from_bytes(name), 0o700)
    }

    /// Makes the folder `new` with something happening before it is opened.
    fn make_while(s: &Scratch, meanwhile: impl FnOnce()) -> Result<File, CreateFolderError> {
        sys::create(s.dir().as_fd(), c"new", 0o700, meanwhile)
    }

    fn number(path: &Path) -> u64 {
        fs::symlink_metadata(path).unwrap().ino()
    }

    #[test]
    fn a_folder_is_made_empty_with_its_permissions_and_is_open() {
        for v in volumes() {
            let s = Scratch::within(&v, "folder");
            let folder = make(&s, b"new").unwrap();
            assert_eq!(folder.metadata().unwrap().ino(), number(&s.path(b"new")));
            assert_eq!(folder.metadata().unwrap().mode() & 0o7777, 0o700);
            assert_eq!(s.names(), vec![b"new".to_vec()]);
            println!("{}: a date of birth {}", v.display(), folder.metadata().unwrap().created().is_ok());
            // As others may see it, as far as this process's mask lets them.
            fs::create_dir(s.path(b"plain")).unwrap();
            let open = create_folder(s.dir().as_fd(), OsStr::new("open"), 0o777).unwrap();
            assert_eq!(open.metadata().unwrap().mode(), fs::metadata(s.path(b"plain")).unwrap().mode());
        }
    }

    /// What a copy does next: a folder in it, a file in that one, and what each of them is.
    #[test]
    fn the_open_folder_is_where_the_next_ones_go() {
        for v in volumes() {
            let s = Scratch::within(&v, "nested");
            s.write(b"a", "content");
            let top = make(&s, b"top").unwrap();
            // Whatever has its name by now.
            fs::rename(s.path(b"top"), s.path(b"moved")).unwrap();
            let inner = create_folder(top.as_fd(), OsStr::from_bytes(b"caf\xe9"), 0o700).unwrap();
            let name = OsStr::new("a");
            copy_without_replacing(s.dir().as_fd(), name, None, inner.as_fd(), name, &CopyControl::default()).unwrap();
            let place = s.path(b"moved").join(OsStr::from_bytes(b"caf\xe9"));
            assert_eq!(fs::read_to_string(place.join("a")).unwrap(), "content");
            let known = identify_entries(top.as_fd(), [OsStr::from_bytes(b"caf\xe9")]).entries.pop().unwrap().unwrap();
            assert_eq!(known, identify_open(inner.as_fd()).unwrap());
        }
    }

    #[test]
    fn a_taken_name_is_refused_whatever_has_it() {
        for v in volumes() {
            let s = Scratch::within(&v, "taken");
            s.write(b"file", "theirs");
            fs::create_dir(s.path(b"empty")).unwrap();
            fs::create_dir(s.path(b"full")).unwrap();
            fs::write(s.path(b"full").join("inner"), "theirs").unwrap();
            symlink("empty", s.path(b"link")).unwrap();
            symlink("nowhere", s.path(b"broken")).unwrap();
            let before = s.names();
            for name in &before {
                let made = make(&s, name);
                assert!(matches!(made, Err(CreateFolderError::Exists)), "{:?}: {made:?}", OsStr::from_bytes(name));
            }
            assert_eq!(s.names(), before);
            assert_eq!(s.read(b"file").as_deref(), Some("theirs"));
            assert_eq!(fs::read_to_string(s.path(b"full").join("inner")).unwrap(), "theirs");
        }
    }

    #[test]
    fn a_name_that_is_not_one_entry_is_refused_before_any_call() {
        let s = Scratch::new("folder-names");
        for name in [&b""[..], b".", b"..", b"a/b", b"/a", b"a\0"] {
            assert!(matches!(make(&s, name), Err(CreateFolderError::InvalidName)), "{:?}", OsStr::from_bytes(name));
        }
        assert!(s.names().is_empty());
    }

    /// Another program takes the new folder away before it is open. What it put there is left as it is,
    /// and the new folder is left too: nobody removes it by its name.
    #[test]
    fn what_takes_the_place_of_the_new_folder_is_not_given() {
        type Put = fn(&Scratch);
        let cases: [(&str, Put); 5] = [
            ("an older empty folder", |s| fs::rename(s.path(b"older"), s.path(b"new")).unwrap()),
            ("a new folder with content", |s| {
                fs::create_dir(s.path(b"new")).unwrap();
                fs::write(s.path(b"new").join("inner"), "theirs").unwrap();
            }),
            ("a file", |s| s.write(b"new", "theirs")),
            ("a link to a folder", |s| symlink("away", s.path(b"new")).unwrap()),
            ("nothing", |_| ()),
        ];
        for v in volumes() {
            for (what, put) in cases {
                let s = Scratch::within(&v, "swapped");
                fs::create_dir(s.path(b"older")).unwrap();
                // More than a step of the clock that files are dated by.
                std::thread::sleep(Duration::from_millis(30));
                let mut theirs = None;
                let made = make_while(&s, || {
                    fs::rename(s.path(b"new"), s.path(b"away")).unwrap();
                    put(&s);
                    theirs = fs::symlink_metadata(s.path(b"new")).ok().map(|m| m.ino());
                });
                assert!(matches!(made, Err(CreateFolderError::Unproven(Unproven::OtherItem))), "{}: {what}: {made:?}", v.display());
                assert!(s.path(b"away").is_dir(), "{what}");
                assert_eq!(fs::symlink_metadata(s.path(b"new")).ok().map(|m| m.ino()), theirs, "{what}");
                if what == "a new folder with content" {
                    assert_eq!(fs::read_to_string(s.path(b"new").join("inner")).unwrap(), "theirs");
                }
            }
        }
    }

    /// The clock set back while the folder is made: it then looks older than the call.
    #[test]
    fn a_folder_older_than_the_call_is_refused_even_if_it_is_the_right_one() {
        for v in volumes() {
            let s = Scratch::within(&v, "clock");
            let folder = make(&s, b"new").unwrap();
            if folder.metadata().unwrap().created().is_err() {
                println!("{}: no date of birth", v.display());
                continue;
            }
            let later = sys::file_time().unwrap() + Duration::from_secs(1);
            let made = sys::open_made(s.dir().as_fd(), c"new", later);
            assert!(matches!(made, Err(Unproven::OtherItem)), "{made:?}");
            assert!(s.path(b"new").is_dir());
        }
    }

    /// A folder that cannot be opened once it was made is told apart from one that was not made.
    #[test]
    fn a_failure_after_the_folder_was_made_says_so() {
        // SAFETY: the call reads nothing and cannot fail.
        if unsafe { libc::geteuid() } == 0 {
            println!("skipped: no permission stops the system's own user");
            return;
        }
        for v in volumes() {
            let s = Scratch::within(&v, "after");
            let directory = s.dir();
            let allow = |mode| directory.set_permissions(Permissions::from_mode(mode)).unwrap();
            let made = sys::create(directory.as_fd(), c"new", 0o700, || allow(0o600));
            allow(0o700);
            let Err(CreateFolderError::Unproven(Unproven::Other(e))) = &made else { panic!("{made:?}") };
            assert_eq!(e.raw_os_error(), Some(libc::EACCES));
            assert_eq!(s.names(), vec![b"new".to_vec()]);
            // Refused before: nothing was made.
            allow(0o500);
            let refused = make(&s, b"second");
            allow(0o700);
            let Err(CreateFolderError::Other(e)) = &refused else { panic!("{refused:?}") };
            assert_eq!(e.raw_os_error(), Some(libc::EACCES));
            assert_eq!(s.names(), vec![b"new".to_vec()]);
        }
    }

    #[test]
    fn a_removed_directory_and_a_full_volume() {
        for v in volumes() {
            let s = Scratch::within(&v, "gone");
            let folder = make(&s, b"new").unwrap();
            fs::remove_dir(s.path(b"new")).unwrap();
            let made = create_folder(folder.as_fd(), OsStr::new("a"), 0o700);
            let Err(CreateFolderError::Other(e)) = &made else { panic!("{made:?}") };
            assert_eq!(e.raw_os_error(), Some(libc::ENOENT));
        }
        for full in [libc::ENOSPC, libc::EDQUOT] {
            assert!(matches!(sys::refused(io::Error::from_raw_os_error(full)), CreateFolderError::NoSpace));
        }
    }

    /// A container's own layers: refused before anything is made.
    #[test]
    fn where_nothing_proves_an_item_nothing_is_made() {
        let s = Scratch::new("unproven");
        let file_system = crate::fs::sys::file_system(s.dir().as_raw_fd()).unwrap();
        if crate::fs::held::HOLDING.contains(&file_system) {
            println!("skipped: the temporary folder can hold items");
            return;
        }
        assert!(matches!(make(&s, b"new"), Err(CreateFolderError::Unsupported)));
        assert!(s.names().is_empty());
    }

    /// A stick dates in coarser steps than the system's clock: a folder just made must not look older
    /// than the call. Many, so that some are made right after a step.
    #[test]
    fn on_a_stick_the_folder_made_is_given_every_time() {
        for v in crate::fs::tests::sticks() {
            let s = Scratch::within(&v, "stick-folders");
            for n in 0..500 {
                let name = format!("f{n}");
                make(&s, name.as_bytes()).unwrap_or_else(|e| panic!("{} {name}: {e}", v.display()));
                std::thread::sleep(Duration::from_micros(700));
            }
            println!("on a stick {}: 500 folders made", v.display());
        }
    }

    /// Another thread keeps putting an older folder, with content, in the place of the new one.
    #[test]
    fn a_folder_that_keeps_being_swapped_is_never_another_one() {
        const ROUNDS: usize = 10_000;
        /// `RENAME_EXCHANGE`, from `<linux/fs.h>`; not in the libc crate for Linux.
        const EXCHANGE: libc::c_uint = 2;
        for v in volumes() {
            let s = Scratch::within(&v, "race");
            fs::create_dir(s.path(b"other")).unwrap();
            fs::write(s.path(b"other").join("inner"), "theirs").unwrap();
            let theirs = number(&s.path(b"other"));
            std::thread::sleep(Duration::from_millis(30));
            let directory = s.dir();
            let (is_over, may_swap, is_idle) = (AtomicBool::new(false), AtomicBool::new(false), AtomicBool::new(false));
            let (mut given, mut refused, mut wrong) = (0, 0, None);
            std::thread::scope(|scope| {
                scope.spawn(|| {
                    let at = directory.as_raw_fd();
                    while !is_over.load(Ordering::SeqCst) {
                        if may_swap.load(Ordering::SeqCst) {
                            // SAFETY: both names are NUL-terminated, and the directory is open.
                            unsafe { libc::renameat2(at, c"new".as_ptr(), at, c"other".as_ptr(), EXCHANGE) };
                        } else {
                            is_idle.store(true, Ordering::SeqCst);
                            std::thread::yield_now();
                        }
                    }
                });
                // The rounds go on after one that went wrong, so that the other thread ends.
                for round in 0..ROUNDS {
                    may_swap.store(true, Ordering::SeqCst);
                    match create_folder(directory.as_fd(), OsStr::new("new"), 0o700) {
                        Ok(folder) if folder.metadata().is_ok_and(|m| m.ino() != theirs) => given += 1,
                        Err(CreateFolderError::Unproven(Unproven::OtherItem)) => refused += 1,
                        other => _ = wrong.get_or_insert(format!("round {round}: {other:?}")),
                    }
                    may_swap.store(false, Ordering::SeqCst);
                    // Said again only after the last swap has ended.
                    is_idle.store(false, Ordering::SeqCst);
                    while !is_idle.load(Ordering::SeqCst) {
                        std::thread::yield_now();
                    }
                    if number(&s.path(b"new")) == theirs {
                        fs::remove_dir(s.path(b"other")).unwrap();
                        fs::rename(s.path(b"new"), s.path(b"other")).unwrap();
                    } else {
                        fs::remove_dir(s.path(b"new")).unwrap();
                    }
                }
                is_over.store(true, Ordering::SeqCst);
            });
            println!("{}: {ROUNDS} rounds, the new folder given {given} times, another one refused {refused} times", v.display());
            assert_eq!(wrong, None);
            assert!(given > 0);
            assert_eq!(fs::read_to_string(s.path(b"other").join("inner")).unwrap(), "theirs");
        }
    }

    #[test]
    fn errors_name_no_path() {
        let refused = || io::Error::from_raw_os_error(libc::EACCES);
        for e in [CreateFolderError::Other(refused()), CreateFolderError::Unproven(Unproven::Other(refused()))] {
            let text = format!("{e} {e:?}");
            assert!(!text.contains('/') && text.contains("Permission denied"), "{text}");
        }
        for v in volumes() {
            let s = Scratch::within(&v, "a-private-name");
            s.write(b"a-private-name", "x");
            let e = make(&s, b"a-private-name").unwrap_err();
            assert!(!format!("{e} {e:?}").contains("a-private-name"), "{e:?}");
        }
    }
}
