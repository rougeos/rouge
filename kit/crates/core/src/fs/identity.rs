//! The lasting identity of an open directory and of entries in it (packages/fs/README.md), for an
//! app that remembers an item and later asks whether the item of that name is still the same one
//! (Files' selection, D517). A name, a kind and an inode number do not prove it: a number is used
//! again once its item is gone.
//!
//! An identity is opaque bytes, compared for equality only. It stays through an edit in place, a
//! rename and a restart, and it means something on this computer only. It is of the item, not of its
//! content, nor of its name: two hard links of one file have one identity. Nothing is opened, no
//! link is followed and nothing is changed.
//!
//! - Linux: the kernel's file handle (`name_to_handle_at`), which an ordinary process may ask for,
//!   and the volume's own UUID. A handle holds the item's number and the generation it was made in,
//!   and on btrfs its subvolume.
//! - macOS: the item's 64-bit number and its volume's UUID, on APFS, which does not use a number
//!   again. Not the date of birth: setting an old modification time moves it.
//!
//! Only on the file systems listed here ([`sys`]): any other answers [`Unavailable::FileSystem`] for
//! what is there, also when it gives a handle. FAT and exFAT make their numbers up at each mount,
//! and those of a file system that is another program (FUSE: a portal's documents) can be used again.
//!
//! It blocks, as `std::fs` does.

use std::ffi::{CStr, OsStr};
use std::fmt;
use std::io;
use std::os::fd::{AsRawFd, BorrowedFd};

/// What proves an item: equal for the same one, different for any other. The first byte says how the
/// rest was made, so that another way of making it never equals this one.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Identity(Vec<u8>);

impl Identity {
    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }
}

/// Why an item has no identity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unavailable {
    /// The file system cannot prove it, or is not one that is known to.
    FileSystem,
    /// Another volume is mounted at that name.
    OtherMount,
}

/// Why there is no identity for the directory or for an entry.
#[derive(Debug)]
pub enum IdentityError {
    /// There is no entry of that name in the directory.
    Missing,
    /// The item is there, or may be, and nothing proves which one it is.
    Unavailable(Unavailable),
    /// The name is not a single entry's: refused before any call.
    InvalidName,
    /// The system refused for another reason: its own error, which names no path.
    Other(io::Error),
}

impl fmt::Display for IdentityError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            IdentityError::Missing => f.write_str("the item is not there"),
            IdentityError::Unavailable(Unavailable::FileSystem) => f.write_str("this file system cannot prove which item it is"),
            IdentityError::Unavailable(Unavailable::OtherMount) => f.write_str("another volume is mounted at that name"),
            IdentityError::InvalidName => f.write_str("the name is not a single entry's name"),
            IdentityError::Other(e) => write!(f, "the item could not be identified: {e}"),
        }
    }
}

impl std::error::Error for IdentityError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            IdentityError::Other(e) => Some(e),
            _ => None,
        }
    }
}

/// The directory's identity, and one answer for each name, in the order given.
#[derive(Debug)]
pub struct Identities {
    pub directory: Result<Identity, IdentityError>,
    pub entries: Vec<Result<Identity, IdentityError>>,
}

/// Identifies `directory` and the entries `names` of it. Where the directory has no identity, no
/// entry has one either, for the same reason. One that is not there is [`IdentityError::Missing`]
/// there too: which item has a name needs a proof, and whether one has it does not.
pub fn identify_entries<N: AsRef<OsStr>>(directory: BorrowedFd<'_>, names: impl IntoIterator<Item = N>) -> Identities {
    let fd = directory.as_raw_fd();
    let volume = sys::Volume::of(fd);
    let is_missing = |name: &CStr| super::stat_at(fd, name).is_err_and(|e| e.raw_os_error() == Some(libc::ENOENT));
    let entries = names.into_iter().map(|name| {
        let name = super::entry_name(name.as_ref()).ok_or(IdentityError::InvalidName)?;
        match &volume {
            Ok(volume) => volume.identify(&name),
            Err(IdentityError::Unavailable(_)) if is_missing(&name) => Err(IdentityError::Missing),
            Err(e) => Err(again(e)),
        }
    });
    let entries = entries.collect();
    Identities { directory: volume.map(|v| v.opened), entries }
}

/// Identifies the item that is open as `file`, whatever its name leads to by now.
pub fn identify_open(file: BorrowedFd<'_>) -> Result<Identity, IdentityError> {
    sys::Volume::of(file.as_raw_fd()).map(|v| v.opened)
}

/// Identifies the item that is open as `item`, reached from the open `directory`. Unlike [`identify_open`] it does
/// for a descriptor that only leads there (`O_PATH`), of which the volume cannot be asked.
#[cfg(target_os = "linux")]
pub fn identify_pinned(directory: BorrowedFd<'_>, item: BorrowedFd<'_>) -> Result<Identity, IdentityError> {
    sys::Volume::of(directory.as_raw_fd())?.identify_pinned(item.as_raw_fd())
}

/// The volume of an open folder, asked once, for one who compares very many entries of it and of
/// folders below it: then each costs one call.
#[cfg(target_os = "linux")]
pub(super) struct OnVolume(sys::Volume);

#[cfg(target_os = "linux")]
impl OnVolume {
    pub(super) fn of(folder: BorrowedFd<'_>) -> Result<OnVolume, IdentityError> {
        sys::Volume::of(folder.as_raw_fd()).map(OnVolume)
    }

    /// The identity of the entry `name` of `directory`, which is on this volume through the same
    /// mount, or it is [`Unavailable::OtherMount`].
    pub(super) fn identify(&self, directory: BorrowedFd<'_>, name: &CStr) -> Result<Identity, IdentityError> {
        self.0.identify_in(directory.as_raw_fd(), name)
    }

    /// The same of an item held open, also by a descriptor that only leads there.
    pub(super) fn identify_held(&self, item: BorrowedFd<'_>) -> Result<Identity, IdentityError> {
        self.0.identify_pinned(item.as_raw_fd())
    }
}

/// The same reason again, for the next entry.
fn again(e: &IdentityError) -> IdentityError {
    match e {
        IdentityError::Missing => IdentityError::Missing,
        IdentityError::Unavailable(why) => IdentityError::Unavailable(*why),
        IdentityError::InvalidName => IdentityError::InvalidName,
        IdentityError::Other(e) => IdentityError::Other(io::Error::from_raw_os_error(e.raw_os_error().unwrap_or(libc::EIO))),
    }
}

/// What a system error from asking for an entry means.
fn classify(e: io::Error) -> IdentityError {
    match e.raw_os_error() {
        Some(libc::ENOENT) => IdentityError::Missing,
        // Two names of one number on Linux, two numbers on macOS.
        Some(code) if [libc::EOPNOTSUPP, libc::ENOTSUP, libc::ENOSYS].contains(&code) => IdentityError::Unavailable(Unavailable::FileSystem),
        _ => IdentityError::Other(e),
    }
}

#[cfg(target_os = "linux")]
mod sys {
    use super::{Identity, IdentityError, Unavailable, classify};
    use std::ffi::CStr;
    use std::io;

    /// btrfs, by its type in `<linux/magic.h>`.
    const BTRFS: u32 = 0x9123_683E;

    /// The file systems whose handle proves an item, by their types in `<linux/magic.h>`; read in
    /// the kernel's sources (each one's `encode_fh`).
    const PROVING: [u32; 4] = [
        // The subvolume, the number, and the transaction the item was made in. A number is given
        // again only after the highest ones are gone and the volume is mounted again, and then in a
        // later transaction.
        BTRFS,
        // ext4 (ext2 and ext3 with it): the number, given again at once, and a random generation.
        0xEF53,
        // XFS: the same.
        0x5846_5342,
        // tmpfs: the same, and a new UUID at each mount: an identity there ends with the mount.
        0x0102_1994,
    ];

    /// The first byte of an identity made here.
    const KIND: u8 = 1;

    /// `FS_IOC_GETFSUUID`, from `<linux/fs.h>` (Linux 6.9): `_IOR(0x15, 0, struct fsuuid2)`; not in
    /// the libc crate.
    const GET_UUID: u32 = 0x8011_1500;

    /// `struct fsuuid2`.
    #[repr(C)]
    struct FsUuid {
        len: u8,
        uuid: [u8; 16],
    }

    /// `BTRFS_IOC_FS_INFO`, from `<linux/btrfs.h>`: `_IOR(0x94, 31, struct btrfs_ioctl_fs_info_args)`,
    /// 1024 bytes with the UUID after two numbers of 64 bits; not in the libc crate either.
    const BTRFS_INFO: u32 = 0x8400_941F;

    /// `struct file_handle` with room for the longest.
    #[repr(C)]
    struct Handle {
        len: libc::c_uint,
        kind: libc::c_int,
        bytes: [u8; libc::MAX_HANDLE_SZ as usize],
    }

    pub struct Volume {
        pub opened: Identity,
        fd: libc::c_int,
        uuid: [u8; 16],
        mount: libc::c_int,
    }

    impl Volume {
        /// The volume the open item `fd` is on, through the mount it was opened by.
        pub fn of(fd: libc::c_int) -> Result<Volume, IdentityError> {
            let file_system = super::super::sys::file_system(fd).map_err(IdentityError::Other)?;
            if !PROVING.contains(&file_system) {
                return Err(IdentityError::Unavailable(Unavailable::FileSystem));
            }
            let uuid = uuid(fd, file_system)?;
            let (handle, mount) = handle(fd, c"", libc::AT_EMPTY_PATH).map_err(classify)?;
            Ok(Volume { opened: identity(&uuid, &handle), fd, uuid, mount })
        }

        pub fn identify(&self, name: &CStr) -> Result<Identity, IdentityError> {
            self.own(handle(self.fd, name, 0))
        }

        /// Of an entry of another folder of the volume.
        pub fn identify_in(&self, directory: libc::c_int, name: &CStr) -> Result<Identity, IdentityError> {
            self.own(handle(directory, name, 0))
        }

        pub fn identify_pinned(&self, item: libc::c_int) -> Result<Identity, IdentityError> {
            self.own(handle(item, c"", libc::AT_EMPTY_PATH))
        }

        fn own(&self, found: io::Result<(Handle, libc::c_int)>) -> Result<Identity, IdentityError> {
            let (handle, mount) = found.map_err(classify)?;
            // One call says both, so the UUID of this volume never goes with a handle of another.
            // The open directory holds its mount, whose number is not given again meanwhile.
            if mount != self.mount {
                return Err(IdentityError::Unavailable(Unavailable::OtherMount));
            }
            Ok(identity(&self.uuid, &handle))
        }
    }

    fn identity(uuid: &[u8; 16], handle: &Handle) -> Identity {
        let len = (handle.len as usize).min(handle.bytes.len());
        Identity([[KIND].as_slice(), uuid.as_slice(), &handle.kind.to_le_bytes(), &handle.bytes[..len]].concat())
    }

    /// The volume's own UUID. Without the call (a kernel before 6.9) or without a UUID there is no
    /// identity, never a handle that does not say whose it is.
    fn uuid(fd: libc::c_int, file_system: u32) -> Result<[u8; 16], IdentityError> {
        let uuid: [u8; 16] = if file_system == BTRFS {
            // btrfs has a UUID and does not answer the call for every file system: it leaves out
            // the UUID's length (Linux 6.9 to 7.4 at least). It says it by a call of its own.
            let mut info = [0_u8; 1024];
            ask(fd, BTRFS_INFO, &mut info)?;
            info[16..32].try_into().expect("16 bytes")
        } else {
            let mut answer = FsUuid { len: 0, uuid: [0; 16] };
            ask(fd, GET_UUID, &mut answer)?;
            if answer.len == 16 { answer.uuid } else { [0; 16] }
        };
        if uuid == [0; 16] { Err(IdentityError::Unavailable(Unavailable::FileSystem)) } else { Ok(uuid) }
    }

    /// One `ioctl` that fills `answer`, whose size its number says.
    fn ask<T>(fd: libc::c_int, request: u32, answer: &mut T) -> Result<(), IdentityError> {
        assert_eq!(size_of::<T>(), ((request >> 16) & 0x3FFF) as usize);
        // SAFETY: the call reads and writes at most the size in its number, which is the answer's.
        if unsafe { libc::ioctl(fd, request as _, std::ptr::from_mut(answer)) } == 0 {
            return Ok(());
        }
        let e = io::Error::last_os_error();
        Err(if e.raw_os_error() == Some(libc::ENOTTY) { IdentityError::Unavailable(Unavailable::FileSystem) } else { classify(e) })
    }

    /// The handle of what `path` from `directory` leads to, a link at its end not followed, and the
    /// mount it was reached through.
    fn handle(directory: libc::c_int, path: &CStr, flags: libc::c_int) -> io::Result<(Handle, libc::c_int)> {
        let mut handle = Handle { len: libc::MAX_HANDLE_SZ as libc::c_uint, kind: 0, bytes: [0; libc::MAX_HANDLE_SZ as usize] };
        let mut mount = 0;
        // SAFETY: the path is NUL-terminated and lives through the call. `Handle` starts as
        // `struct file_handle` does and has the room its length says; the call writes within it,
        // and the mount's number to the other pointer.
        let r = unsafe { libc::name_to_handle_at(directory, path.as_ptr(), (&raw mut handle).cast(), &raw mut mount, flags) };
        if r == 0 { Ok((handle, mount)) } else { Err(io::Error::last_os_error()) }
    }
}

#[cfg(target_vendor = "apple")]
mod sys {
    use super::{Identity, IdentityError, Unavailable, classify};
    use std::ffi::CStr;
    use std::io;

    /// The first byte of an identity made here.
    const KIND: u8 = 2;

    pub struct Volume {
        pub opened: Identity,
        fd: libc::c_int,
        uuid: [u8; 16],
        device: u32,
    }

    impl Volume {
        /// The volume the open item `fd` is on.
        pub fn of(fd: libc::c_int) -> Result<Volume, IdentityError> {
            if !is_apfs(fd).map_err(IdentityError::Other)? {
                return Err(IdentityError::Unavailable(Unavailable::FileSystem));
            }
            // A volume's attribute is asked for together with `ATTR_VOL_INFO` (getattrlist(2)).
            let uuid: [u8; 16] = attributes(fd, None, 0, libc::ATTR_VOL_INFO | libc::ATTR_VOL_UUID).map_err(classify)?;
            let (device, number) = item(fd, None).map_err(classify)?;
            Ok(Volume { opened: identity(&uuid, number), fd, uuid, device })
        }

        pub fn identify(&self, name: &CStr) -> Result<Identity, IdentityError> {
            let (device, number) = item(self.fd, Some(name)).map_err(classify)?;
            if device != self.device {
                return Err(IdentityError::Unavailable(Unavailable::OtherMount));
            }
            Ok(identity(&self.uuid, number))
        }
    }

    fn identity(uuid: &[u8; 16], number: u64) -> Identity {
        Identity([[KIND].as_slice(), uuid.as_slice(), &number.to_le_bytes()].concat())
    }

    fn is_apfs(fd: libc::c_int) -> io::Result<bool> {
        let mut stat = std::mem::MaybeUninit::<libc::statfs>::uninit();
        // SAFETY: `fstatfs` writes one `statfs` to the pointer, or fails.
        if unsafe { libc::fstatfs(fd, stat.as_mut_ptr()) } != 0 {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: the call succeeded, so it is filled.
        let name = unsafe { stat.assume_init() }.f_fstypename;
        Ok(name.iter().map(|&c| c as u8).take_while(|&c| c != 0).eq(*b"apfs"))
    }

    /// The device and the number of what `attributes` is about.
    fn item(fd: libc::c_int, name: Option<&CStr>) -> io::Result<(u32, u64)> {
        let both: [u8; 12] = attributes(fd, name, libc::ATTR_CMN_DEVID | libc::ATTR_CMN_FILEID, 0)?;
        let (device, number) = both.split_at(4);
        Ok((u32::from_ne_bytes(device.try_into().expect("4 bytes")), u64::from_ne_bytes(number.try_into().expect("8 bytes"))))
    }

    /// What the call writes: its length, itself counted, then the attributes.
    #[repr(C)]
    struct Answer<const N: usize> {
        len: u32,
        bytes: [u8; N],
    }

    /// Attributes of the open item `fd`, or of its entry `name`, a link not followed: `N` bytes, in
    /// the order of getattrlist(2).
    fn attributes<const N: usize>(fd: libc::c_int, name: Option<&CStr>, common: libc::attrgroup_t, volume: libc::attrgroup_t) -> io::Result<[u8; N]> {
        let mut list = libc::attrlist {
            bitmapcount: libc::ATTR_BIT_MAP_COUNT,
            reserved: 0,
            commonattr: common,
            volattr: volume,
            dirattr: 0,
            fileattr: 0,
            forkattr: 0,
        };
        let mut answer = Answer { len: 0, bytes: [0; N] };
        let (list, bytes, size) = ((&raw mut list).cast(), (&raw mut answer).cast(), size_of::<Answer<N>>());
        // SAFETY: the name is NUL-terminated; it and the list live through the call, which writes at
        // most the size given to the answer.
        let r = unsafe {
            match name {
                Some(name) => libc::getattrlistat(fd, name.as_ptr(), list, bytes, size, libc::c_ulong::from(libc::FSOPT_NOFOLLOW)),
                None => libc::fgetattrlist(fd, list, bytes, size, 0),
            }
        };
        if r != 0 {
            return Err(io::Error::last_os_error());
        }
        // A volume that leaves one out answers with fewer bytes.
        if answer.len as usize == size_of::<Answer<N>>() { Ok(answer.bytes) } else { Err(io::Error::from_raw_os_error(libc::ENOTSUP)) }
    }
}

#[cfg(not(any(target_os = "linux", target_vendor = "apple")))]
mod sys {
    use super::{Identity, IdentityError, Unavailable};
    use std::ffi::CStr;

    pub struct Volume {
        pub opened: Identity,
    }

    impl Volume {
        pub fn of(_fd: libc::c_int) -> Result<Volume, IdentityError> {
            Err(IdentityError::Unavailable(Unavailable::FileSystem))
        }

        pub fn identify(&self, _name: &CStr) -> Result<Identity, IdentityError> {
            Err(IdentityError::Unavailable(Unavailable::FileSystem))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{Scratch, volumes};
    use super::*;
    use std::collections::HashSet;
    use std::fs::{self, File};
    use std::os::fd::AsFd;
    use std::os::unix::ffi::OsStrExt;
    use std::os::unix::fs::{MetadataExt, PermissionsExt, symlink};
    use std::time::Instant;

    fn one(s: &Scratch, name: &[u8]) -> Result<Identity, IdentityError> {
        identify_entries(s.dir().as_fd(), [OsStr::from_bytes(name)]).entries.pop().unwrap()
    }

    fn known(s: &Scratch, name: &[u8]) -> Identity {
        one(s, name).unwrap_or_else(|e| panic!("{:?}: {e}", OsStr::from_bytes(name)))
    }

    #[test]
    fn an_item_keeps_its_identity_and_no_other_has_it() {
        for v in volumes() {
            let s = Scratch::within(&v, "keeps");
            s.write(b"a", "one");
            s.write(b"b", "one");
            let a = known(&s, b"a");
            let b = known(&s, b"b");
            assert_ne!(a, b);
            // Edited in place, renamed, moved to a folder, unreadable.
            fs::write(s.path(b"a"), "two, and longer").unwrap();
            assert_eq!(known(&s, b"a"), a);
            fs::rename(s.path(b"a"), s.path(b"c")).unwrap();
            assert_eq!(known(&s, b"c"), a);
            fs::set_permissions(s.path(b"c"), fs::Permissions::from_mode(0o000)).unwrap();
            assert_eq!(known(&s, b"c"), a);
            // A modification time before the file was made, as unpacking an archive sets.
            File::open(s.path(b"b")).unwrap().set_modified(std::time::UNIX_EPOCH).unwrap();
            assert_eq!(known(&s, b"b"), b);
            fs::create_dir(s.path(b"d")).unwrap();
            fs::rename(s.path(b"c"), s.path(b"d").join("c")).unwrap();
            let d = File::open(s.path(b"d")).unwrap();
            assert_eq!(identify_entries(d.as_fd(), ["c"]).entries.pop().unwrap().unwrap(), a);
            // Another link of the same file is the same item.
            fs::hard_link(s.path(b"d").join("c"), s.path(b"e")).unwrap();
            assert_eq!(known(&s, b"e"), a);
            // The folder itself, as itself and as an entry.
            let as_itself = identify_entries(d.as_fd(), [""; 0]).directory.unwrap();
            assert_eq!(known(&s, b"d"), as_itself);
        }
    }

    #[test]
    fn an_open_item_is_identified_whatever_has_its_name() {
        for v in volumes() {
            let s = Scratch::within(&v, "open");
            s.write(b"a", "one");
            let a = known(&s, b"a");
            let file = File::open(s.path(b"a")).unwrap();
            assert_eq!(identify_open(file.as_fd()).unwrap(), a);
            s.write(b"b", "two");
            fs::rename(s.path(b"b"), s.path(b"a")).unwrap();
            assert_eq!(identify_open(file.as_fd()).unwrap(), a, "its name is another's, and it has none");
            assert_ne!(known(&s, b"a"), a);
            assert_eq!(identify_open(s.dir().as_fd()).unwrap(), identify_entries(s.dir().as_fd(), [""; 0]).directory.unwrap());
        }
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_descriptor_that_only_leads_to_an_item_identifies_it() {
        use std::os::unix::fs::OpenOptionsExt;
        let pinned = |path: &std::path::Path| File::options().read(true).custom_flags(libc::O_PATH | libc::O_NOFOLLOW).open(path).unwrap();
        for v in volumes() {
            let s = Scratch::within(&v, "pinned");
            s.write(b"a", "one");
            let (a, file) = (known(&s, b"a"), pinned(&s.path(b"a")));
            s.write(b"b", "two");
            fs::rename(s.path(b"b"), s.path(b"a")).unwrap();
            assert_eq!(identify_pinned(s.dir().as_fd(), file.as_fd()).unwrap(), a, "its name is another's");
        }
        let shm = identify_pinned(File::open("/dev").unwrap().as_fd(), pinned("/dev/shm".as_ref()).as_fd());
        assert!(matches!(shm, Err(IdentityError::Unavailable(Unavailable::OtherMount))), "{shm:?}");
    }

    #[test]
    fn a_save_that_replaces_the_file_makes_another_item() {
        for v in volumes() {
            let s = Scratch::within(&v, "replaced");
            s.write(b"a", "one");
            let a = known(&s, b"a");
            s.write(b"a.new", "two");
            fs::rename(s.path(b"a.new"), s.path(b"a")).unwrap();
            assert_ne!(known(&s, b"a"), a);
        }
    }

    /// The case an inode number alone does not tell: on ext4 it is given again at once.
    #[test]
    fn a_file_made_again_under_its_name_is_another_item() {
        for v in volumes() {
            let s = Scratch::within(&v, "again");
            let (mut identities, mut numbers) = (HashSet::new(), HashSet::new());
            let rounds = 500;
            for _ in 0..rounds {
                s.write(b"a", "the same");
                numbers.insert(fs::symlink_metadata(s.path(b"a")).unwrap().ino());
                identities.insert(known(&s, b"a"));
                fs::remove_file(s.path(b"a")).unwrap();
            }
            println!("{}: {rounds} files made again, {} numbers, {} identities", v.display(), numbers.len(), identities.len());
            assert_eq!(identities.len(), rounds, "{}", v.display());
        }
    }

    #[test]
    fn a_link_a_pipe_and_a_folder_are_identified_unopened() {
        for v in volumes() {
            let s = Scratch::within(&v, "kinds");
            s.write(b"file", "x");
            symlink("file", s.path(b"link")).unwrap();
            symlink("nowhere", s.path(b"dangling")).unwrap();
            fs::create_dir(s.path(b"folder")).unwrap();
            let pipe = std::ffi::CString::new(s.path(b"pipe").as_os_str().as_bytes()).unwrap();
            // SAFETY: the path is NUL-terminated and lives through the call.
            assert_eq!(unsafe { libc::mkfifo(pipe.as_ptr(), 0o600) }, 0);
            // An open of the pipe would wait for a writer: it is identified, so it was not opened.
            let names: [&[u8]; 5] = [b"file", b"link", b"dangling", b"folder", b"pipe"];
            let all: HashSet<Identity> = names.iter().map(|n| known(&s, n)).collect();
            assert_eq!(all.len(), names.len(), "each is an item of its own, the link not its file");
        }
    }

    #[test]
    fn one_answer_for_each_name_in_order() {
        for v in volumes() {
            let s = Scratch::within(&v, "mixed");
            s.write(b"a", "a");
            s.write(b"b", "b");
            let names: [&[u8]; 9] = [b"b", b"none", b"", b".", b"..", b"x/y", b"a\0b", b"a", b"b"];
            let e = identify_entries(s.dir().as_fd(), names.map(OsStr::from_bytes)).entries;
            assert_eq!(e.len(), names.len());
            assert!(matches!(e[1], Err(IdentityError::Missing)), "{:?}", e[1]);
            for one in &e[2..7] {
                assert!(matches!(one, Err(IdentityError::InvalidName)), "{one:?}");
            }
            assert_eq!(*e[7].as_ref().unwrap(), known(&s, b"a"));
            assert_eq!(e[0].as_ref().unwrap(), e[8].as_ref().unwrap());
        }
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn names_that_are_not_text() {
        for v in volumes() {
            let s = Scratch::within(&v, "bytes");
            let raw: [&[u8]; 2] = [b"caf\xe9", b"caf\xe8"];
            // A folder shared from a Mac with a build machine does not keep such names.
            if File::create_new(s.path(raw[0])).is_err() || s.names() != [raw[0].to_vec()] {
                println!("{}: does not keep names that are not text", v.display());
                continue;
            }
            s.write(raw[1], "x");
            assert_ne!(known(&s, raw[0]), known(&s, raw[1]));
        }
    }

    #[test]
    fn the_open_folder_is_asked_not_its_path() {
        for v in volumes() {
            let s = Scratch::within(&v, "handle");
            fs::create_dir(s.path(b"d")).unwrap();
            fs::write(s.path(b"d").join("a"), "a").unwrap();
            let d = File::open(s.path(b"d")).unwrap();
            let before = identify_entries(d.as_fd(), ["a"]);
            // Another folder takes the path.
            fs::rename(s.path(b"d"), s.path(b"moved")).unwrap();
            fs::create_dir(s.path(b"d")).unwrap();
            fs::write(s.path(b"d").join("a"), "a").unwrap();
            let after = identify_entries(d.as_fd(), ["a"]);
            assert_eq!(before.directory.as_ref().unwrap(), after.directory.as_ref().unwrap());
            assert_eq!(before.entries[0].as_ref().unwrap(), after.entries[0].as_ref().unwrap());
            assert_ne!(known(&s, b"d"), before.directory.unwrap());
        }
    }

    /// Linux: `/proc` is no volume at all. A file system that is not listed says so for every entry it has.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_file_system_that_is_not_listed_is_unavailable() {
        let d = File::open("/proc/self").unwrap();
        let Identities { directory, entries } = identify_entries(d.as_fd(), ["status", "none", ".."]);
        assert!(matches!(directory, Err(IdentityError::Unavailable(Unavailable::FileSystem))), "{directory:?}");
        assert!(matches!(entries[0], Err(IdentityError::Unavailable(Unavailable::FileSystem))), "{entries:?}");
        assert!(matches!(entries[1], Err(IdentityError::Missing)), "{entries:?}");
        assert!(matches!(entries[2], Err(IdentityError::InvalidName)), "{entries:?}");
    }

    /// Whether or not the disk proves an item. A container's temporary folder is on one that does not, and so are
    /// the sticks a runner mounts (tests/ci/fs-volumes.sh).
    #[test]
    fn a_name_that_is_not_there_is_missing_on_any_disk() {
        let sticks = std::env::var_os("KIT_FS_STICKS").unwrap_or_default();
        let sticks = std::env::split_paths(&sticks).filter(|p| !p.as_os_str().is_empty());
        for v in volumes().into_iter().chain([std::env::temp_dir()]).chain(sticks) {
            let s = Scratch::within(&v, "missing");
            s.write(b"a", "a");
            let _ = symlink("nowhere", s.path(b"dangling"));
            let Identities { directory, entries } = identify_entries(s.dir().as_fd(), ["a", "none", "dangling"]);
            println!("{}: {}", v.display(), directory.as_ref().map_or_else(ToString::to_string, |_| "proves an item".into()));
            assert_eq!(entries[0].is_ok(), directory.is_ok(), "{entries:?}");
            assert!(matches!(entries[1], Err(IdentityError::Missing)), "{entries:?}");
            // The link is there, whatever it leads to. FAT has none.
            assert_eq!(matches!(entries[2], Err(IdentityError::Missing)), s.names().len() == 1, "{entries:?}");
            fs::remove_file(s.path(b"a")).unwrap();
            assert!(matches!(one(&s, b"a"), Err(IdentityError::Missing)));
        }
    }

    /// `/dev/shm` is a volume of its own in `/dev`, which is one that gives identities; on macOS
    /// `/dev` is one in the system's.
    #[test]
    fn a_name_where_another_volume_is_mounted_is_unavailable() {
        let (folder, name) = if cfg!(target_os = "linux") { ("/dev", "shm") } else { ("/", "dev") };
        let Identities { directory, entries } = identify_entries(File::open(folder).unwrap().as_fd(), [name]);
        directory.unwrap_or_else(|e| panic!("{folder}: {e}"));
        assert!(matches!(entries[0], Err(IdentityError::Unavailable(Unavailable::OtherMount))), "{entries:?}");
    }

    #[test]
    fn a_descriptor_that_is_not_a_folder() {
        let s = Scratch::within(&volumes()[0], "not-a-folder");
        s.write(b"a", "a");
        let e = identify_entries(File::open(s.path(b"a")).unwrap().as_fd(), ["b"]).entries;
        assert!(matches!(&e[0], Err(IdentityError::Other(e)) if e.raw_os_error() == Some(libc::ENOTDIR)), "{e:?}");
    }

    /// Reported, not judged: what 1, 100 and 12,000 names cost.
    #[test]
    fn many_names() {
        for v in volumes() {
            let s = Scratch::within(&v, "many");
            let names: Vec<String> = (0..12_000).map(|i| format!("Item {i}.txt")).collect();
            for n in &names {
                File::create_new(s.path(n.as_bytes())).unwrap();
            }
            let d = s.dir();
            for count in [1, 100, 12_000] {
                let start = Instant::now();
                let e = identify_entries(d.as_fd(), &names[..count]).entries;
                println!("{}: {count} names in {} us", v.display(), start.elapsed().as_micros());
                assert_eq!(e.into_iter().map(Result::unwrap).collect::<HashSet<_>>().len(), count);
            }
        }
    }
}
