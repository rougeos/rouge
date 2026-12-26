//! The partition, by btrfs's ioctls (linux/btrfs.h, linux/btrfs_tree.h).

use crate::room::{Chunk, Disk, Note, State, Try};
use std::ffi::CString;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::os::fd::AsRawFd;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const SYNC: u64 = 0x9408;
const WAIT_SYNC: u64 = 0x4008_9416;
const START_SYNC: u64 = 0x8008_9418;
const SUBVOL_CREATE: u64 = 0x5000_940E;
const SNAP_DESTROY: u64 = 0x5000_940F;
const TREE_SEARCH: u64 = 0xD000_9411;
const INO_LOOKUP: u64 = 0xD000_9412;
const SUBVOL_GETFLAGS: u64 = 0x8008_9419;
const SUBVOL_SETFLAGS: u64 = 0x4008_941A;
const DEV_INFO: u64 = 0xD000_941E;
const FS_INFO: u64 = 0x8400_941F;

const RDONLY: u64 = 1 << 1;
const DATA: u64 = 1;
const METADATA: u64 = 4;
const ROOT_TREE: u64 = 1;
const CHUNK_TREE: u64 = 3;
const FIRST_FREE_OBJECTID: u64 = 256;
const FS_TREE: u64 = 5;
const ROOT_ITEM: u32 = 132;
const CHUNK_ITEM: u32 = 228;

/// Where the top level is mounted when the given mount is of a subvolume, in a
/// mount namespace of this process's own.
const PRIVATE: &str = "/run/rouge-metadata-room";
/// The folder of the anchors and of the filler, in the top level.
const FOLDER: &str = "metadata-room";
const FILLER: &str = "fill";
/// Beside the anchors: "version held wanted", and "free" after them if it was
/// for want of room, left by a limited run that got nowhere.
const NOTE: &str = "slow";
/// Files of filler in a piece, and the bytes each holds inside the metadata.
const PIECE: u64 = 512;
const VALUE: usize = 16000;

type Res<T> = Result<T, String>;

fn at<T>(what: impl std::fmt::Display, r: io::Result<T>) -> Res<T> {
    r.map_err(|e| format!("{what}: {e}"))
}

fn ioctl(f: &File, request: u64, arg: *mut u8) -> io::Result<()> {
    // SAFETY: every caller passes a buffer of the size its request encodes.
    match unsafe { libc::ioctl(f.as_raw_fd(), request as _, arg) } {
        -1 => Err(io::Error::last_os_error()),
        _ => Ok(()),
    }
}

fn get(b: &[u8], at: usize) -> u64 {
    u64::from_ne_bytes(b[at..at + 8].try_into().unwrap())
}

fn get32(b: &[u8], at: usize) -> u32 {
    u32::from_ne_bytes(b[at..at + 4].try_into().unwrap())
}

fn put(b: &mut [u8], at: usize, v: u64) {
    b[at..at + 8].copy_from_slice(&v.to_ne_bytes());
}

fn cstr(p: &Path) -> Res<CString> {
    CString::new(p.as_os_str().as_bytes()).map_err(|e| e.to_string())
}

fn folder(p: &Path) -> io::Result<File> {
    OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW)
        .open(p)
}

/// FS_INFO's answer: `max_id` at 0, `num_devices` at 8, `nodesize` at 32.
fn fs_info(f: &File) -> Res<[u8; 1024]> {
    let mut info = [0u8; 1024];
    at("FS_INFO", ioctl(f, FS_INFO, info.as_mut_ptr()))?;
    Ok(info)
}

/// DEV_INFO's answer for the file system's one device, whose id is the
/// highest there is: `bytes_used` at 24, `total_bytes` at 32, `path` at 3072.
fn dev_info(f: &File) -> Res<[u8; 4096]> {
    let info = fs_info(f)?;
    if get(&info, 8) != 1 {
        return Err("a file system of several devices is left alone".into());
    }
    let mut a = [0u8; 4096];
    put(&mut a, 0, get(&info, 0));
    at("DEV_INFO", ioctl(f, DEV_INFO, a.as_mut_ptr()))?;
    Ok(a)
}

/// The id of the subvolume that `f` is in.
fn subvolume_of(f: &File) -> io::Result<u64> {
    let mut a = [0u8; 4096];
    put(&mut a, 8, FIRST_FREE_OBJECTID);
    ioctl(f, INO_LOOKUP, a.as_mut_ptr())?;
    Ok(get(&a, 0))
}

/// The items of one type of `tree` with this objectid: (offset, item).
fn search(f: &File, tree: u64, objectid: u64, kind: u32) -> io::Result<Vec<(u64, Vec<u8>)>> {
    let mut found = vec![];
    let mut from = 0u64;
    loop {
        // struct btrfs_ioctl_search_key, 104 bytes, then the items.
        let mut b = [0u8; 4096];
        for (i, v) in [tree, objectid, objectid, from, u64::MAX, 0, u64::MAX]
            .into_iter()
            .enumerate()
        {
            put(&mut b, 8 * i, v);
        }
        b[56..60].copy_from_slice(&kind.to_ne_bytes());
        b[60..64].copy_from_slice(&kind.to_ne_bytes());
        b[64..68].copy_from_slice(&4096u32.to_ne_bytes());
        ioctl(f, TREE_SEARCH, b.as_mut_ptr())?;
        let n = get32(&b, 64);
        if n == 0 {
            return Ok(found);
        }
        let mut p = 104;
        let mut last = from;
        for _ in 0..n {
            // struct btrfs_ioctl_search_header, 32 bytes.
            let (object, offset, t, len) = (
                get(&b, p + 8),
                get(&b, p + 16),
                get32(&b, p + 24),
                get32(&b, p + 28) as usize,
            );
            if object == objectid && t == kind {
                found.push((offset, b[p + 32..p + 32 + len].to_vec()));
                last = offset;
            }
            p += 32 + len;
        }
        match last.checked_add(1) {
            Some(next) if next > from => from = next,
            _ => return Ok(found),
        }
    }
}

pub struct Partition {
    /// The top level's root folder.
    top: File,
    /// `FOLDER` in it, by path.
    room: PathBuf,
    nodesize: usize,
    files: u64,
    /// When the time the run was given is over.
    until: Option<Instant>,
}

impl Partition {
    pub fn open(mount: &Path, time: Option<Duration>) -> Res<Partition> {
        let until = time.map(|t| Instant::now() + t);
        let given = at(mount.display(), folder(mount))?;
        let is_top = at(mount.display(), given.metadata())?.ino() == FIRST_FREE_OBJECTID
            && at("not a btrfs mount", subvolume_of(&given))? == FS_TREE;
        let (top, root) = if is_top {
            (given, mount.to_owned())
        } else {
            let device = device(&given)?;
            drop(given);
            mount_top(&device)?;
            (at(PRIVATE, folder(Path::new(PRIVATE)))?, PathBuf::from(PRIVATE))
        };
        // One run at a time.
        // SAFETY: flock on a descriptor that stays open.
        if unsafe { libc::flock(top.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } != 0 {
            return Err("another run is at work".into());
        }
        let nodesize = get32(&fs_info(&top)?, 32) as usize;
        Ok(Partition {
            top,
            room: root.join(FOLDER),
            nodesize,
            files: 0,
            until,
        })
    }

    /// The anchors' folder, made if it is not there: root's alone.
    fn make_folder(&self) -> Res<File> {
        match fs::DirBuilder::new().mode(0o700).create(&self.room) {
            Err(e) if e.kind() != io::ErrorKind::AlreadyExists => return at(self.room.display(), Err(e)),
            _ => {}
        }
        at(self.room.display(), folder(&self.room))
    }

    /// Where the tree of the subvolume `f` lies, if it is one block.
    fn tree_block(&self, f: &File) -> Res<Option<u64>> {
        let id = at("INO_LOOKUP", subvolume_of(f))?;
        let items = at("TREE_SEARCH", search(&self.top, ROOT_TREE, id, ROOT_ITEM))?;
        // struct btrfs_root_item: bytenr at 176, level at 238.
        Ok(items
            .last()
            .filter(|(_, i)| i.len() > 238 && i[238] == 0)
            .map(|(_, i)| get(i, 176)))
    }

    /// Where the tree of the anchor at `path` lies, if it is one that counts:
    /// a read-only subvolume whose tree is one block.
    fn anchor_block(&self, path: &Path) -> Res<Option<u64>> {
        let f = at(path.display(), folder(path))?;
        if at(path.display(), f.metadata())?.ino() != FIRST_FREE_OBJECTID {
            return Ok(None);
        }
        let mut flags = [0u8; 8];
        at("SUBVOL_GETFLAGS", ioctl(&f, SUBVOL_GETFLAGS, flags.as_mut_ptr()))?;
        if get(&flags, 0) & RDONLY == 0 {
            return Ok(None);
        }
        self.tree_block(&f)
    }

    /// Keep the subvolume just made at `path` if its tree lies in one of
    /// `missing`. It is looked at before anything is committed, so that a
    /// miss costs no commit; and again once it is read-only and committed,
    /// and only then does it count. btrfs commits in SUBVOL_SETFLAGS itself:
    /// the commit after it is a guard against a kernel that does not.
    fn settle(&mut self, path: &Path, missing: &[Chunk]) -> io::Result<Option<u64>> {
        let wrong = |e: String| io::Error::other(e);
        let among = |block: Option<u64>| block.filter(|&b| missing.iter().any(|c| c.holds(b)));
        let f = folder(path)?;
        if among(self.tree_block(&f).map_err(wrong)?).is_none() {
            return Ok(None);
        }
        let mut flags = RDONLY.to_ne_bytes();
        ioctl(&f, SUBVOL_SETFLAGS, flags.as_mut_ptr())?;
        drop(f);
        self.commit_raw()?;
        Ok(among(self.anchor_block(path).map_err(wrong)?))
    }

    fn commit_raw(&self) -> io::Result<()> {
        let mut id = [0u8; 8];
        ioctl(&self.top, START_SYNC, id.as_mut_ptr())?;
        ioctl(&self.top, WAIT_SYNC, id.as_mut_ptr())
    }

    /// btrfs_ioctl_vol_args: the name from byte 8 on.
    fn subvolume(&self, folder: &File, request: u64, name: &str) -> io::Result<()> {
        let mut a = [0u8; 4096];
        a[8..8 + name.len()].copy_from_slice(name.as_bytes());
        ioctl(folder, request, a.as_mut_ptr())
    }

    fn delete(&self, folder: &File, name: &str) -> Res<()> {
        let path = self.room.join(name);
        if at(path.display(), fs::symlink_metadata(&path))?.ino() == FIRST_FREE_OBJECTID {
            at(
                format_args!("deleting anchor {name}"),
                self.subvolume(folder, SNAP_DESTROY, name),
            )
        } else {
            at(path.display(), fs::remove_dir_all(&path))
        }
    }

    fn file(&self, dir: &Path, n: u64, value: &[u8]) -> io::Result<()> {
        if n.is_multiple_of(8192) {
            fs::create_dir_all(dir.join((n / 8192).to_string()))?;
        }
        let f = File::create(dir.join((n / 8192).to_string()).join(n.to_string()))?;
        // SAFETY: a name ending in NUL and a buffer of the length given.
        match unsafe { libc::fsetxattr(f.as_raw_fd(), c"user.f".as_ptr(), value.as_ptr().cast(), value.len(), 0) } {
            0 => Ok(()),
            _ => Err(io::Error::last_os_error()),
        }
    }
}

/// The version of the system that runs: VERSION_ID of the boot image's
/// os-release, which systemd-stub leaves here; "-" where there is none. The
/// image's own files name no version.
fn system_version() -> String {
    let release = fs::read_to_string("/run/systemd/stub/os-release").unwrap_or_default();
    let version = release.lines().find_map(|l| l.strip_prefix("VERSION_ID="));
    let version = version
        .map(|v| v.trim_matches('"'))
        .filter(|v| !v.is_empty() && !v.contains(' '));
    version.unwrap_or("-").to_owned()
}

/// The partition's device, as btrfs names it.
fn device(f: &File) -> Res<PathBuf> {
    let a = dev_info(f)?;
    let path = &a[3072..];
    let end = path.iter().position(|&c| c == 0).unwrap_or(path.len());
    Ok(PathBuf::from(std::ffi::OsStr::from_bytes(&path[..end])))
}

/// The top level on `PRIVATE`, seen by this process alone and gone with it.
fn mount_top(device: &Path) -> Res<()> {
    let ok = |what: &str, r: libc::c_int| match r {
        0 => Ok(()),
        _ => at(what, Err(io::Error::last_os_error())),
    };
    match fs::DirBuilder::new().mode(0o700).create(PRIVATE) {
        Err(e) if e.kind() != io::ErrorKind::AlreadyExists => return at(PRIVATE, Err(e)),
        _ => {}
    }
    let (device, to) = (cstr(device)?, cstr(Path::new(PRIVATE))?);
    // SAFETY: the program has one thread; every string ends in NUL.
    unsafe {
        ok("unshare", libc::unshare(libc::CLONE_NEWNS))?;
        let private = libc::MS_REC | libc::MS_PRIVATE;
        ok(
            "mount /",
            libc::mount(
                std::ptr::null(),
                c"/".as_ptr(),
                std::ptr::null(),
                private,
                std::ptr::null(),
            ),
        )?;
        let flags = libc::MS_NOATIME | libc::MS_NOSUID | libc::MS_NODEV | libc::MS_NOEXEC;
        ok(
            "mounting the top level",
            libc::mount(
                device.as_ptr(),
                to.as_ptr(),
                c"btrfs".as_ptr(),
                flags,
                c"subvolid=5".as_ptr().cast(),
            ),
        )
    }
}

impl Disk for Partition {
    fn clear_filler(&mut self) -> Res<bool> {
        self.files = 0;
        match fs::remove_dir_all(self.room.join(FILLER)) {
            Ok(()) => Ok(true),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
            Err(e) => at("deleting the filler", Err(e)),
        }
    }

    fn anchors(&mut self, chunks: &[Chunk]) -> Res<(Vec<u64>, bool)> {
        let entries = match fs::read_dir(&self.room) {
            Ok(e) => e,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok((vec![], false)),
            Err(e) => return at(self.room.display(), Err(e)),
        };
        let mut names = vec![];
        for e in entries {
            let name = at(self.room.display(), e)?.file_name();
            if let Some(n) = name.to_str().and_then(|n| n.parse::<u32>().ok()) {
                names.push(n);
            }
        }
        names.sort_unstable();
        let (mut good, mut taken, mut removed) = (vec![], vec![], false);
        for n in names {
            let name = n.to_string();
            let chunk = self
                .anchor_block(&self.room.join(&name))?
                .and_then(|b| chunks.iter().find(|c| c.holds(b)).map(|c| (b, c.start)));
            match chunk {
                Some((block, start)) if !taken.contains(&start) => {
                    good.push(block);
                    taken.push(start);
                }
                _ => {
                    let f = self.make_folder()?;
                    self.delete(&f, &name)?;
                    removed = true;
                }
            }
        }
        Ok((good, removed))
    }

    fn commit(&mut self) -> Res<()> {
        at("commit", self.commit_raw())
    }

    fn state(&mut self) -> Res<State> {
        let dev = dev_info(&self.top)?;
        let (used, size) = (get(&dev, 24), get(&dev, 32));
        // struct btrfs_chunk: length at 0, type at 24.
        let mut chunks = vec![];
        for (start, item) in at(
            "TREE_SEARCH",
            search(&self.top, CHUNK_TREE, FIRST_FREE_OBJECTID, CHUNK_ITEM),
        )? {
            let kind = get(&item, 24);
            if kind & METADATA != 0 {
                if kind & DATA != 0 {
                    return Err("data and metadata share chunks here".into());
                }
                chunks.push(Chunk {
                    start,
                    length: get(&item, 0),
                });
            }
        }
        // SAFETY: a zeroed struct for the kernel to fill.
        let mut v: libc::statvfs = unsafe { std::mem::zeroed() };
        if unsafe { libc::fstatvfs(self.top.as_raw_fd(), &mut v) } != 0 {
            return at("statvfs", Err(io::Error::last_os_error()));
        }
        Ok(State {
            size,
            unallocated: size.saturating_sub(used),
            free: v.f_bavail as u64 * v.f_frsize as u64,
            chunks,
        })
    }

    fn fill(&mut self) -> Res<bool> {
        self.make_folder()?;
        let dir = self.room.join(FILLER);
        // An item must fit in one tree block.
        let value = vec![0x5a; VALUE.min(self.nodesize.saturating_sub(384))];
        for _ in 0..PIECE {
            match self.file(&dir, self.files, &value) {
                Ok(()) => self.files += 1,
                Err(e) if e.raw_os_error() == Some(libc::ENOSPC) => return Ok(false),
                Err(e) => return at("filler", Err(e)),
            }
        }
        Ok(true)
    }

    fn try_anchor(&mut self, missing: &[Chunk]) -> Res<Try> {
        let room = self.make_folder()?;
        let name = (1u32..)
            .map(|n| n.to_string())
            .find(|n| fs::symlink_metadata(self.room.join(n)).is_err())
            .expect("a number is free");
        let full = |e: &io::Error| e.raw_os_error() == Some(libc::ENOSPC);
        match self.subvolume(&room, SUBVOL_CREATE, &name) {
            Err(e) if full(&e) => return Ok(Try::NoRoom),
            r => at("making an anchor", r)?,
        }
        match self.settle(&self.room.join(&name), missing) {
            Ok(Some(block)) => Ok(Try::Held(block)),
            Ok(None) => {
                self.delete(&room, &name)?;
                Ok(Try::Missed)
            }
            // Left as it is: the next look at the anchors deletes it.
            Err(e) if full(&e) => Ok(Try::NoRoom),
            Err(e) => at("making an anchor", Err(e)),
        }
    }

    fn reclaim(&mut self) -> Res<()> {
        at("SYNC", ioctl(&self.top, SYNC, std::ptr::null_mut()))
    }

    fn out_of_time(&mut self) -> bool {
        self.until.is_some_and(|t| Instant::now() >= t)
    }

    fn limited(&self) -> bool {
        self.until.is_some()
    }

    fn note(&mut self) -> Res<Option<Note>> {
        let path = self.room.join(NOTE);
        match fs::read_to_string(&path) {
            Ok(s) => {
                let mut words = s.split_whitespace();
                let Some(version) = words.next() else {
                    return Ok(None);
                };
                let n: Result<Vec<u64>, _> = words.map(str::parse).collect();
                let (held, want, free) = match n.as_deref() {
                    Ok(&[held, want]) => (held, want, None),
                    Ok(&[held, want, free]) => (held, want, Some(free)),
                    _ => return Ok(None),
                };
                Ok(Some(Note {
                    held,
                    want,
                    free,
                    this_version: version == system_version(),
                }))
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(e) => at(path.display(), Err(e)),
        }
    }

    fn set_note(&mut self, note: Option<Note>) -> Res<()> {
        let path = self.room.join(NOTE);
        match note {
            Some(Note { held, want, free, .. }) => {
                self.make_folder()?;
                let free = free.map(|f| format!(" {f}")).unwrap_or_default();
                // The data too: a commit writes none.
                let write = || {
                    let mut f = File::create(&path)?;
                    f.write_all(format!("{} {held} {want}{free}\n", system_version()).as_bytes())?;
                    f.sync_all()
                };
                at(path.display(), write())?;
            }
            None => match fs::remove_file(&path) {
                Err(e) if e.kind() != io::ErrorKind::NotFound => return at(path.display(), Err(e)),
                _ => {}
            },
        }
        self.commit()
    }
}
