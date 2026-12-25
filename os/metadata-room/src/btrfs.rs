//! The partition, by btrfs's ioctls (linux/btrfs.h, linux/btrfs_tree.h).

use crate::room::{Chunk, Disk, State};
use std::ffi::CString;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::os::fd::AsRawFd;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};

const SYNC: u64 = 0x9408;
const WAIT_SYNC: u64 = 0x4008_9416;
const START_SYNC: u64 = 0x8008_9418;
const SUBVOL_CREATE: u64 = 0x5000_940E;
const SNAP_DESTROY: u64 = 0x5000_940F;
const TREE_SEARCH: u64 = 0xD000_9411;
const INO_LOOKUP: u64 = 0xD000_9412;
const SPACE_INFO: u64 = 0xC010_9414;
const SUBVOL_GETFLAGS: u64 = 0x8008_9419;
const SUBVOL_SETFLAGS: u64 = 0x4008_941A;
const DEV_INFO: u64 = 0xD000_941E;
const FS_INFO: u64 = 0x8400_941F;

const RDONLY: u64 = 1 << 1;
const DATA: u64 = 1;
const METADATA: u64 = 4;
const GLOBAL_RESERVE: u64 = 1 << 49;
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

/// A folder, without touching its access time.
fn folder(p: &Path) -> io::Result<File> {
    OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_NOATIME)
        .open(p)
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
}

impl Partition {
    pub fn open(mount: &Path) -> Res<Partition> {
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
        let mut info = [0u8; 1024];
        at("FS_INFO", ioctl(&top, FS_INFO, info.as_mut_ptr()))?;
        if get(&info, 8) != 1 {
            return Err("a file system of several devices is left alone".into());
        }
        let nodesize = get32(&info, 32) as usize;
        Ok(Partition {
            top,
            room: root.join(FOLDER),
            nodesize,
            files: 0,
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

    /// Where the tree of the anchor at `path` lies, if it is one that counts:
    /// a read-only subvolume whose tree is one block.
    fn root_block(&self, path: &Path) -> Res<Option<u64>> {
        let f = at(path.display(), folder(path))?;
        if at(path.display(), f.metadata())?.ino() != FIRST_FREE_OBJECTID {
            return Ok(None);
        }
        let mut flags = [0u8; 8];
        at("SUBVOL_GETFLAGS", ioctl(&f, SUBVOL_GETFLAGS, flags.as_mut_ptr()))?;
        if get(&flags, 0) & RDONLY == 0 {
            return Ok(None);
        }
        let id = at("INO_LOOKUP", subvolume_of(&f))?;
        let items = at("TREE_SEARCH", search(&self.top, ROOT_TREE, id, ROOT_ITEM))?;
        // struct btrfs_root_item: bytenr at 176, level at 238.
        Ok(items
            .last()
            .filter(|(_, i)| i.len() > 238 && i[238] == 0)
            .map(|(_, i)| get(i, 176)))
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

/// The partition's device, as btrfs names it.
fn device(f: &File) -> Res<PathBuf> {
    let mut a = [0u8; 4096];
    put(&mut a, 0, 1);
    at("DEV_INFO", ioctl(f, DEV_INFO, a.as_mut_ptr()))?;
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

    fn anchors(&mut self, chunks: &[Chunk]) -> Res<Vec<u64>> {
        let entries = match fs::read_dir(&self.room) {
            Ok(e) => e,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(vec![]),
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
        let (mut good, mut taken) = (vec![], vec![]);
        for n in names {
            let name = n.to_string();
            let chunk = self
                .root_block(&self.room.join(&name))?
                .and_then(|b| chunks.iter().find(|c| c.holds(b)).map(|c| (b, c.start)));
            match chunk {
                Some((block, start)) if !taken.contains(&start) => {
                    good.push(block);
                    taken.push(start);
                }
                _ => {
                    let f = self.make_folder()?;
                    self.delete(&f, &name)?;
                }
            }
        }
        Ok(good)
    }

    fn commit(&mut self) -> Res<()> {
        let mut id = [0u8; 8];
        at("START_SYNC", ioctl(&self.top, START_SYNC, id.as_mut_ptr()))?;
        at("WAIT_SYNC", ioctl(&self.top, WAIT_SYNC, id.as_mut_ptr()))
    }

    fn state(&mut self) -> Res<State> {
        let mut dev = [0u8; 4096];
        put(&mut dev, 0, 1);
        at("DEV_INFO", ioctl(&self.top, DEV_INFO, dev.as_mut_ptr()))?;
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
        // struct btrfs_ioctl_space_args: slots, count, then (flags, total, used).
        let mut spaces = [0u8; 16 + 16 * 24];
        put(&mut spaces, 0, 16);
        at("SPACE_INFO", ioctl(&self.top, SPACE_INFO, spaces.as_mut_ptr()))?;
        let (mut total, mut in_use) = (0u64, 0u64);
        for s in spaces[16..].as_chunks::<24>().0.iter().take(get(&spaces, 8) as usize) {
            let (flags, t, u) = (get(s, 0), get(s, 8), get(s, 16));
            if flags & GLOBAL_RESERVE != 0 {
                in_use += t;
            } else if flags & METADATA != 0 {
                total += t;
                in_use += u;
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
            metadata_free: total.saturating_sub(in_use),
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

    fn try_anchor(&mut self, missing: &[Chunk]) -> Res<Option<u64>> {
        let room = self.make_folder()?;
        let name = (1u32..)
            .map(|n| n.to_string())
            .find(|n| fs::symlink_metadata(self.room.join(n)).is_err())
            .expect("a number is free");
        at("making an anchor", self.subvolume(&room, SUBVOL_CREATE, &name))?;
        let anchor = self.room.join(&name);
        // Written out, then read-only, then committed: only then does its tree
        // stay where it is. A commit alone leaves the files' bytes to be
        // written, and its tree to move, later.
        for i in 0..3 {
            let mut f = at("anchor", File::create(anchor.join(i.to_string())))?;
            at("anchor", f.write_all(b"anchor").and_then(|()| f.sync_all()))?;
        }
        let mut flags = RDONLY.to_ne_bytes();
        let f = at("anchor", folder(&anchor))?;
        at("SUBVOL_SETFLAGS", ioctl(&f, SUBVOL_SETFLAGS, flags.as_mut_ptr()))?;
        drop(f);
        self.commit()?;
        match self
            .root_block(&anchor)?
            .filter(|&b| missing.iter().any(|c| c.holds(b)))
        {
            Some(block) => Ok(Some(block)),
            None => {
                self.delete(&room, &name)?;
                Ok(None)
            }
        }
    }

    fn reclaim(&mut self) -> Res<()> {
        at("SYNC", ioctl(&self.top, SYNC, std::ptr::null_mut()))
    }
}
