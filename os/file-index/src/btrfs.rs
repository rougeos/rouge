//! The three btrfs questions the index asks (spec 33 section 4.2).
//!
//! - The file system's last committed generation (`BTRFS_IOC_FS_INFO`
//!   with the generation flag): unprivileged.
//! - The subvolume's UUID (`BTRFS_IOC_GET_SUBVOL_INFO`): unprivileged.
//!   A restore from history replaces the `user` subvolume, and a new UUID
//!   says that a saved index belongs to another one.
//! - The folders whose inode changed since a generation
//!   (`BTRFS_IOC_TREE_SEARCH_V2` with a minimum transaction id): needs
//!   `CAP_SYS_ADMIN`, so only the root helper (helper.rs) asks it.

use std::io;
use std::os::fd::RawFd;

const fn ioc(dir: u64, nr: u64, size: usize) -> u64 {
    (dir << 30) | ((size as u64) << 16) | (0x94 << 8) | nr
}
const IOC_READ: u64 = 2;
const IOC_RW: u64 = 3;

pub const SUPER_MAGIC: i64 = 0x9123683E;
/// The inode number of a subvolume's root folder.
pub const SUBVOL_ROOT_INO: u64 = 256;

const FS_INFO_SIZE: usize = 1024;
const FS_INFO_FLAG_GENERATION: u64 = 1 << 1;
const SUBVOL_INFO_SIZE: usize = 504;

/// The last committed generation of the file system holding `fd`.
pub fn generation(fd: RawFd) -> io::Result<u64> {
    let mut a = [0u8; FS_INFO_SIZE];
    a[48..56].copy_from_slice(&FS_INFO_FLAG_GENERATION.to_le_bytes());
    // SAFETY: the kernel reads and writes FS_INFO_SIZE bytes of `a`.
    let r = unsafe { libc::ioctl(fd, ioc(IOC_READ, 31, FS_INFO_SIZE) as _, a.as_mut_ptr()) };
    if r != 0 {
        return Err(io::Error::last_os_error());
    }
    let flags = u64::from_le_bytes(a[48..56].try_into().unwrap());
    if flags & FS_INFO_FLAG_GENERATION == 0 {
        return Err(io::Error::other("the kernel gave no generation"));
    }
    Ok(u64::from_le_bytes(a[56..64].try_into().unwrap()))
}

/// The UUID of the subvolume holding `fd`.
pub fn subvol_uuid(fd: RawFd) -> io::Result<[u8; 16]> {
    let mut a = [0u8; SUBVOL_INFO_SIZE];
    // SAFETY: as above.
    let r = unsafe { libc::ioctl(fd, ioc(IOC_READ, 60, SUBVOL_INFO_SIZE) as _, a.as_mut_ptr()) };
    if r != 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(a[296..312].try_into().unwrap())
}

/// The id of the btrfs file system holding `fd` (FS_INFO's fsid).
pub fn fsid(fd: RawFd) -> io::Result<[u8; 16]> {
    let mut a = [0u8; FS_INFO_SIZE];
    // SAFETY: the kernel reads and writes FS_INFO_SIZE bytes of `a`.
    let r = unsafe { libc::ioctl(fd, ioc(IOC_READ, 31, FS_INFO_SIZE) as _, a.as_mut_ptr()) };
    if r != 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(a[16..32].try_into().unwrap())
}

pub fn is_btrfs(fd: RawFd) -> bool {
    // SAFETY: fstatfs fills the struct given.
    let mut s: libc::statfs = unsafe { std::mem::zeroed() };
    unsafe { libc::fstatfs(fd, &mut s) == 0 && s.f_type as i64 == SUPER_MAGIC }
}

#[repr(C)]
#[derive(Default, Clone, Copy)]
struct SearchKey {
    tree_id: u64,
    min_objectid: u64,
    max_objectid: u64,
    min_offset: u64,
    max_offset: u64,
    min_transid: u64,
    max_transid: u64,
    min_type: u32,
    max_type: u32,
    nr_items: u32,
    unused: u32,
    unused1: u64,
    unused2: u64,
    unused3: u64,
    unused4: u64,
}
const BUF: usize = 256 * 1024;
#[repr(C)]
struct ArgsV2 {
    key: SearchKey,
    buf_size: u64,
    buf: [u8; BUF],
}
const INODE_ITEM: u32 = 1;

/// A folder whose inode was written in a transaction at or after the one asked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Changed {
    pub ino: u64,
    pub transid: u64,
    pub ctime: (i64, u32),
}

/// Limits on one search: past either, the caller is told to walk afresh.
#[derive(Clone, Copy)]
pub struct Limits {
    pub folders: usize,
    pub time: std::time::Duration,
}

/// Why a search stopped before its end.
#[derive(Debug)]
pub enum SearchError {
    Io(io::Error),
    /// More folders, or more time, than the limits allow.
    OverLimit,
}

/// The folders of the subvolume holding `fd` whose inode item was written
/// in transaction `since` or later (root only). The search skips, without
/// reading them, all parts of the tree older than `since`. A folder whose
/// inode was only rewritten for its access time comes back too: the caller
/// compares change times.
///
/// Every item, of every type, in a part of the tree newer than `since`
/// comes back from the kernel: its keys are compared as (object, type,
/// offset) together, so a range of types is not a filter on the type. The
/// kernel's buffer is fixed; what grows is the list kept, bounded here.
pub fn changed_folders(fd: RawFd, since: u64, lim: Limits) -> Result<Vec<Changed>, SearchError> {
    let started = std::time::Instant::now();
    let mut out = Vec::new();
    let layout = std::alloc::Layout::new::<ArgsV2>();
    // SAFETY: ArgsV2 is plain data and zero is a valid value of every field;
    // allocated on the heap directly (never 256 KiB on the stack), owned by
    // the Box.
    let mut a: Box<ArgsV2> = unsafe {
        let p = std::alloc::alloc_zeroed(layout) as *mut ArgsV2;
        if p.is_null() {
            std::alloc::handle_alloc_error(layout);
        }
        Box::from_raw(p)
    };
    let mut key = SearchKey {
        tree_id: 0,
        max_objectid: u64::MAX,
        max_offset: u64::MAX,
        min_transid: since,
        max_transid: u64::MAX,
        min_type: 0,
        max_type: u32::MAX,
        ..Default::default()
    };
    let req = ioc(IOC_RW, 17, std::mem::size_of::<SearchKey>() + 8);
    loop {
        key.nr_items = u32::MAX;
        a.key = key;
        a.buf_size = BUF as u64;
        // SAFETY: the kernel writes at most buf_size bytes after the header.
        let r = unsafe { libc::ioctl(fd, req as _, &mut *a as *mut ArgsV2) };
        if r != 0 {
            return Err(SearchError::Io(io::Error::last_os_error()));
        }
        if started.elapsed() > lim.time || out.len() > lim.folders {
            return Err(SearchError::OverLimit);
        }
        let n = a.key.nr_items;
        if n == 0 {
            break;
        }
        let mut off = 0usize;
        let (mut lo, mut lt, mut lf) = (0u64, 0u32, 0u64);
        for _ in 0..n {
            if off + 32 > BUF {
                return Err(SearchError::Io(io::Error::other("a damaged search answer")));
            }
            let h = &a.buf[off..off + 32];
            let objectid = u64::from_ne_bytes(h[8..16].try_into().unwrap());
            let offset = u64::from_ne_bytes(h[16..24].try_into().unwrap());
            let typ = u32::from_ne_bytes(h[24..28].try_into().unwrap());
            let len = u32::from_ne_bytes(h[28..32].try_into().unwrap()) as usize;
            if len > BUF - off - 32 {
                return Err(SearchError::Io(io::Error::other("a damaged search answer")));
            }
            let d = &a.buf[off + 32..off + 32 + len];
            if typ == INODE_ITEM && len >= 136 {
                let transid = u64::from_le_bytes(d[8..16].try_into().unwrap());
                let mode = u32::from_le_bytes(d[52..56].try_into().unwrap());
                if transid >= since && mode & libc::S_IFMT == libc::S_IFDIR {
                    let s = i64::from_le_bytes(d[124..132].try_into().unwrap());
                    let ns = u32::from_le_bytes(d[132..136].try_into().unwrap());
                    out.push(Changed { ino: objectid, transid, ctime: (s, ns) });
                }
            }
            off += 32 + len;
            lo = objectid;
            lt = typ;
            lf = offset;
        }
        // Go on after the last key returned.
        key.min_objectid = lo;
        key.min_type = lt;
        key.min_offset = lf;
        if lf < u64::MAX {
            key.min_offset += 1;
        } else if lt < u32::MAX {
            key.min_offset = 0;
            key.min_type += 1;
        } else if lo < u64::MAX {
            key.min_offset = 0;
            key.min_type = 0;
            key.min_objectid += 1;
        } else {
            break;
        }
    }
    Ok(out)
}
