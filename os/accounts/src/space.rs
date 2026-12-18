//! Folders sized to the space set aside for them (decision D155, spec 31,
//! spec 26 section 10).
//!
//! The rule: while a folder is open, the btrfs inside it is never larger
//! than the part of its image file that is allocated on the partition. The
//! image keeps a large apparent size; the LUKS2 data segment starts at
//! `DATA_OFFSET`, so inner byte `x` is image byte `DATA_OFFSET + x` (XTS keeps
//! sizes), and a file system of size `S` needs `[DATA_OFFSET, DATA_OFFSET+S)`
//! allocated. Then a full partition cannot reach inside an open folder: the
//! folder's own btrfs runs out first, and `write()` gets ENOSPC.
//!
//! Every change keeps the rule at every instant, in this order only:
//! - growing: allocate (in 1 MiB pieces), fsync the image, then grow the
//!   file system (`btrfs filesystem resize`, which commits);
//! - shrinking: shrink the file system (which commits), sync, then punch the
//!   image beyond the new end.
//! A kill or a power cut between two steps leaves either space allocated
//! beyond the file system (harmless, given back at the next resize or
//! sign-out) or nothing changed. No intent is needed: the image and the file
//! system themselves are the durable record, and every step is recomputed
//! from them. A closed folder may have holes inside its range (the trim at
//! sign-out makes them); the next sign-in allocates them before mounting.
//!
//! The locks (spec 26 section 10): the space lock for plans and allocations
//! from the partition; a lock per folder for its resizes, allocations and
//! punches (one at a time, across sign-ins too); the state mutex for the
//! list of watched folders, held only for moments. Order: user's lock,
//! space lock, folder lock, state mutex. A sign-out takes only its folder's
//! lock, waited for within its budget.
//!
//! The service's settings (environment of the unit, overridable by a
//! drop-in): `ROUGE_ACCOUNTS_RESERVE` (the system reserve, never given to
//! folders), `ROUGE_ACCOUNTS_MIN_FREE` (the least free space a sign-in must
//! be able to give a folder), `ROUGE_ACCOUNTS_SHRINK_SECONDS` (the time budget
//! of a shrink at sign-out or during a rebalance), `ROUGE_ACCOUNTS_TICK_MS`
//! (how often the partition is looked at).

use crate::steps::Res;
use std::collections::BTreeMap;
use std::fs::File;
use std::os::fd::AsRawFd;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, TryLockError};
use std::time::{Duration, Instant};

/// Where the LUKS2 data segment starts in the image (spec 26 section 6.5:
/// the segment must be at exactly this offset).
pub const DATA_OFFSET: u64 = 16 << 20;
/// Space is set aside in pieces of this size: one large `fallocate` leaked
/// about 256 MiB per sign-in on btrfs, 1 MiB pieces nothing (spec 31, E6).
pub const PIECE: u64 = 1 << 20;
/// The inner file system made at creation, at most.
pub const INITIAL_FS: u64 = 1 << 30;
/// The smallest inner file system the service makes or shrinks to (btrfs
/// with DUP metadata needs a few hundred MiB to be useful).
pub const MIN_FS: u64 = 256 << 20;

pub struct Settings {
    pub reserve: u64,
    pub min_free: u64,
    pub shrink_budget: Duration,
    pub tick: Duration,
}

fn env_size(name: &str) -> Option<u64> {
    let t = std::env::var(name).ok()?;
    let t = t.trim();
    let (num, mul) = match t.chars().last()? {
        'K' | 'k' => (&t[..t.len() - 1], 1u64 << 10),
        'M' | 'm' => (&t[..t.len() - 1], 1 << 20),
        'G' | 'g' => (&t[..t.len() - 1], 1 << 30),
        _ => (t, 1),
    };
    num.trim().parse::<u64>().ok().and_then(|n| n.checked_mul(mul))
}

/// The defaults are explained in spec 26 section 10.
pub fn settings() -> &'static Settings {
    static S: OnceLock<Settings> = OnceLock::new();
    S.get_or_init(|| Settings {
        reserve: env_size("ROUGE_ACCOUNTS_RESERVE").unwrap_or(DEFAULT_RESERVE),
        min_free: env_size("ROUGE_ACCOUNTS_MIN_FREE").unwrap_or(256 << 20),
        shrink_budget: Duration::from_secs(env_size("ROUGE_ACCOUNTS_SHRINK_SECONDS").unwrap_or(10)),
        tick: Duration::from_millis(env_size("ROUGE_ACCOUNTS_TICK_MS").unwrap_or(5000).max(200)),
    })
}

/// The system reserve by default: spec 26 section 10 says how it was sized.
pub const DEFAULT_RESERVE: u64 = 4 << 30;

/// The reserve on this partition: the setting, but never more than a
/// eighth of a small partition (the test machines have a few GiB).
pub fn reserve(partition: u64) -> u64 {
    settings().reserve.min(partition / 8) & !(PIECE - 1)
}

/// The band within which a folder is not resized (each resize costs a few
/// milliseconds; this keeps a busy system from resizing at every tick).
pub fn band(partition: u64) -> u64 {
    (partition / 200).clamp(64 << 20, 1 << 30) & !(PIECE - 1)
}

fn round_down(x: u64) -> u64 {
    x & !(PIECE - 1)
}

fn round_up(x: u64) -> u64 {
    x.div_ceil(PIECE) * PIECE
}

// --- the image file ----------------------------------------------------------

/// The holes of `f` within `[from, to)`, as ranges: the parts no extent
/// covers. Read with FIEMAP, not SEEK_HOLE: btrfs (and tmpfs) report space
/// set aside but never written as a hole to SEEK_HOLE.
pub fn holes(f: &File, from: u64, to: u64) -> Res<Vec<(u64, u64)>> {
    let mut out = Vec::new();
    let mut at = from;
    extents(f, from, to, &mut |logical, length, _flags| {
        if logical > at {
            out.push((at, logical.min(to)));
        }
        at = at.max(logical + length);
        at < to
    })?;
    if at < to {
        out.push((at, to));
    }
    Ok(out)
}

/// Bytes of `[from, to)` not allocated.
pub fn hole_bytes(f: &File, from: u64, to: u64) -> Res<u64> {
    Ok(holes(f, from, to)?.iter().map(|(a, b)| b - a).sum())
}

/// Allocate every hole of `[from, to)`, in pieces aligned to 1 MiB, then
/// fsync the file, so the allocation is durable before anything relies on
/// it. Returns the bytes newly allocated. A partition that runs out is an
/// error (`allocate_upto` stops there instead).
pub fn allocate(f: &File, from: u64, to: u64) -> Res<u64> {
    let (n, reached) = allocate_upto(f, from, to)?;
    if reached < to {
        return Err(format!("allocate {} MiB of the image: No space left on device (the partition filled meanwhile)", (to - reached) >> 20));
    }
    Ok(n)
}

/// The same, stopping at the first piece the partition has no room for
/// (btrfs's free-space figure counts space set aside since its last commit
/// as free, so a plan made from it can promise a little too much:
/// measured). Returns (bytes newly allocated, the end of the allocated
/// start of the range).
pub fn allocate_upto(f: &File, from: u64, to: u64) -> Res<(u64, u64)> {
    let mut n = 0;
    let mut reached = to;
    'outer: for (a, b) in holes(f, from, to)? {
        let mut p = a - a % PIECE;
        while p < b {
            let len = PIECE.min(to - p);
            // SAFETY: fallocate on an open descriptor; mode 0 allocates.
            if unsafe { libc::fallocate(f.as_raw_fd(), 0, p as libc::off_t, len as libc::off_t) } != 0 {
                let e = std::io::Error::last_os_error();
                if e.raw_os_error() == Some(libc::ENOSPC) {
                    reached = p.max(from);
                    break 'outer;
                }
                let _ = f.sync_all();
                return Err(format!("allocate {} MiB at {} MiB of the image: {e}", len >> 20, p >> 20));
            }
            n += len;
            p += PIECE;
        }
    }
    f.sync_all().map_err(|e| format!("fsync the image: {e}"))?;
    Ok((n, reached))
}

/// Give back `[from, to)` of the image (its size kept), then fsync.
pub fn punch(f: &File, from: u64, to: u64) -> Res<()> {
    if to <= from {
        return Ok(());
    }
    // SAFETY: fallocate on an open descriptor.
    let r = unsafe {
        libc::fallocate(f.as_raw_fd(), libc::FALLOC_FL_PUNCH_HOLE | libc::FALLOC_FL_KEEP_SIZE, from as libc::off_t, (to - from) as libc::off_t)
    };
    if r != 0 {
        return Err(format!("give back {} MiB of the image: {}", (to - from) >> 20, std::io::Error::last_os_error()));
    }
    f.sync_all().map_err(|e| format!("fsync the image: {e}"))
}

pub fn file_len(f: &File) -> Res<u64> {
    f.metadata().map(|m| m.len()).map_err(|e| format!("image size: {e}"))
}

/// Bytes the file takes on the partition.
pub fn allocated_bytes(f: &File) -> u64 {
    use std::os::unix::fs::MetadataExt;
    f.metadata().map(|m| m.blocks() * 512).unwrap_or(0)
}

/// The largest inner file system this image can hold.
pub fn max_fs(f: &File) -> Res<u64> {
    Ok(round_down(file_len(f)?.saturating_sub(DATA_OFFSET)))
}

const FS_IOC_GETFLAGS: libc::c_ulong = 0x8008_6601;
const FS_NOCOW_FL: libc::c_long = 0x0080_0000;

/// Checks at open (spec 31 section 2, the rules): the image is NOCOW, and
/// none of its extents is shared (a snapshot of the images' subvolume, a
/// reflink or a dedupe would share them, and every first write would then
/// need new space: measured, E2). Refused, not repaired: see spec 26
/// section 10.
pub fn check_image(f: &File) -> Res<()> {
    let mut flags: libc::c_long = 0;
    // SAFETY: FS_IOC_GETFLAGS writes one long.
    if unsafe { libc::ioctl(f.as_raw_fd(), FS_IOC_GETFLAGS, &mut flags) } != 0 {
        return Err(format!("read the image's flags: {}", std::io::Error::last_os_error()));
    }
    if flags & FS_NOCOW_FL == 0 {
        return Err(format!("{IMAGE_UNSAFE}: the image is not NOCOW (copied by hand?); an administrator must copy it into a new NOCOW file"));
    }
    if let Some(at) = first_shared(f)? {
        return Err(format!("{IMAGE_UNSAFE}: the image shares its blocks with another file from {} MiB (a snapshot of the images' subvolume, or a reflink copy); \
                            delete that snapshot or copy, then sign in again", at >> 20));
    }
    Ok(())
}

pub const IMAGE_UNSAFE: &str = "ImageShared";

/// The offset of the first shared extent, if any (FIEMAP).
pub fn first_shared(f: &File) -> Res<Option<u64>> {
    const SHARED: u32 = 0x2000;
    let mut found = None;
    extents(f, 0, u64::MAX, &mut |logical, _, flags| {
        if flags & SHARED != 0 {
            found = Some(logical);
        }
        found.is_none()
    })?;
    Ok(found)
}

/// Every extent of `f` that meets `[from, to)`, in order, given to `each`
/// (logical start, length, FIEMAP flags) until it returns false.
fn extents(f: &File, from: u64, to: u64, each: &mut dyn FnMut(u64, u64, u32) -> bool) -> Res<()> {
    const FS_IOC_FIEMAP: libc::c_ulong = 0xC020_660B;
    const N: usize = 512;
    const LAST: u32 = 0x1;
    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Ext {
        logical: u64,
        physical: u64,
        length: u64,
        r1: [u64; 2],
        flags: u32,
        r2: [u32; 3],
    }
    #[repr(C)]
    struct Map {
        start: u64,
        length: u64,
        flags: u32,
        mapped: u32,
        count: u32,
        reserved: u32,
        ext: [Ext; N],
    }
    let mut start = from;
    while start < to {
        // SAFETY: an all-zero fiemap is valid input.
        let mut m: Box<Map> = Box::new(unsafe { std::mem::zeroed() });
        m.start = start;
        m.length = to - start;
        m.count = N as u32;
        // SAFETY: FS_IOC_FIEMAP fills at most `count` extents.
        if unsafe { libc::ioctl(f.as_raw_fd(), FS_IOC_FIEMAP, &mut *m as *mut Map) } != 0 {
            return Err(format!("map the image's extents: {}", std::io::Error::last_os_error()));
        }
        if m.mapped == 0 {
            return Ok(());
        }
        for e in &m.ext[..m.mapped as usize] {
            if !each(e.logical, e.length, e.flags) || e.flags & LAST != 0 {
                return Ok(());
            }
        }
        let e = m.ext[m.mapped as usize - 1];
        start = e.logical + e.length;
    }
    Ok(())
}

// --- the inner file system ---------------------------------------------------

/// What the inner btrfs's superblock says (read through the open mapping,
/// before anything is mounted).
#[derive(Debug, Clone, Copy)]
pub struct Super {
    /// The device's size: the file system's size.
    pub size: u64,
    /// Bytes in use (data and metadata).
    pub used: u64,
    /// Bytes of the device in chunks.
    pub chunks: u64,
}

pub fn superblock(dev: &str) -> Res<Super> {
    use std::io::{Read, Seek, SeekFrom};
    let mut f = File::open(dev).map_err(|e| format!("{dev}: {e}"))?;
    let mut b = vec![0u8; 4096];
    f.seek(SeekFrom::Start(64 << 10)).and_then(|_| f.read_exact(&mut b)).map_err(|e| format!("read the folder's superblock: {e}"))?;
    parse_super(&b)
}

fn le(b: &[u8], at: usize) -> u64 {
    u64::from_le_bytes(b[at..at + 8].try_into().unwrap_or([0; 8]))
}

pub fn parse_super(b: &[u8]) -> Res<Super> {
    if b.len() < 240 || &b[64..72] != b"_BHRfS_M" {
        return Err("the folder holds no btrfs superblock".into());
    }
    if le(b, 136) != 1 || le(b, 201) != 1 {
        return Err("the folder's btrfs has more than one device".into());
    }
    Ok(Super { size: le(b, 209), used: le(b, 120), chunks: le(b, 217) })
}

/// The mounted file system's size and bytes in chunks (BTRFS_IOC_DEV_INFO
/// for device 1), from any directory on it.
pub fn dev_info(dir: &File) -> Res<(u64, u64)> {
    const BTRFS_IOC_DEV_INFO: libc::c_ulong = 0xD000_941E;
    let mut b = vec![0u8; 4096];
    b[..8].copy_from_slice(&1u64.to_le_bytes());
    // SAFETY: the ioctl reads and writes one 4096-byte argument.
    if unsafe { libc::ioctl(dir.as_raw_fd(), BTRFS_IOC_DEV_INFO, b.as_mut_ptr()) } != 0 {
        return Err(format!("the folder's device: {}", std::io::Error::last_os_error()));
    }
    Ok((le(&b, 32), le(&b, 24)))
}

/// (size, free) of the file system holding `dir`: what `df` shows there.
pub fn statfs(dir: &File) -> Res<(u64, u64)> {
    // SAFETY: a zeroed struct for the kernel to fill.
    let mut st: libc::statvfs = unsafe { std::mem::zeroed() };
    if unsafe { libc::fstatvfs(dir.as_raw_fd(), &mut st) } != 0 {
        return Err(format!("statvfs: {}", std::io::Error::last_os_error()));
    }
    Ok((st.f_blocks * st.f_frsize, st.f_bavail * st.f_frsize))
}

pub fn statfs_path(p: &str) -> Res<(u64, u64)> {
    statfs(&File::open(p).map_err(|e| format!("{p}: {e}"))?)
}

/// Resize the mounted file system that `dir` (a directory of a read-write
/// mount) is on to `size`, given up after `budget`: the `btrfs` program is
/// killed, and a shrink killed while it moves data stops and keeps the old
/// size (measured on kernel 7.2, spec 26 section 10). The program reaches
/// the file system through this process's descriptor (`/proc/PID/fd/N`),
/// never by a path that could name another mount (review 3, F7). The size
/// afterwards is read back by the caller, never assumed.
pub fn resize(dir: &File, size: u64, budget: Duration) -> Res<()> {
    let arg = format!("1:{size}");
    let at = format!("/proc/{}/fd/{}", std::process::id(), dir.as_raw_fd());
    let o = crate::util::run("btrfs", &["filesystem", "resize", &arg, &at], &[], budget)?;
    if o.code != 0 {
        return Err(format!("resize to {} MiB: {}", size >> 20, o.text()));
    }
    Ok(())
}

// --- the partition and the open folders --------------------------------------

/// An open folder, as the space manager knows it.
pub struct Open {
    /// The image, opened once at sign-in.
    pub image: File,
    /// A read-write directory of the folder's file system (its `user`
    /// subvolume's mount), for resizes, the trim and its free space. The
    /// service's only descriptor on the folder's mount: it lives in the
    /// watched list, and is borrowed only under the folder's lock for one
    /// step (review 3, F2).
    pub dir: File,
}

struct State {
    /// Each watched folder, with the identity of its registration.
    open: BTreeMap<String, (u64, Arc<Open>)>,
    /// The last level reported per user (and "" for the machine).
    levels: BTreeMap<String, &'static str>,
}

static STATE: Mutex<State> = Mutex::new(State { open: BTreeMap::new(), levels: BTreeMap::new() });

/// The space lock: every plan of the partition's free space, and every
/// allocation from it, is made under it, so that no two plans race for the
/// same free space. Taken after a user's lock and a folder's lock, never
/// before them; a sign-out never takes it before its folder is closed.
pub fn lock() -> MutexGuard<'static, ()> {
    SPACE.lock().unwrap_or_else(|e| e.into_inner())
}

static SPACE: Mutex<()> = Mutex::new(());

/// The same, given up after `wait`.
pub fn lock_within(wait: Duration) -> Option<MutexGuard<'static, ()>> {
    try_lock_for(&SPACE, wait)
}

/// The folder lock of `user`: every resize of that user's folder, every
/// allocation or punch over its range while it is open, its trim, and any
/// use of its open descriptor, are made under it, so they happen strictly
/// one at a time, across sign-ins too. The lock order (spec 26 section 10,
/// "The locks"): a user's lock, then a folder's lock, then the space lock,
/// then the state mutex. Whoever holds the space lock only ever tries a
/// folder's lock (never waits for one), so no wait can close a cycle.
pub fn folder_lock(user: &str) -> Arc<Mutex<()>> {
    static LOCKS: Mutex<BTreeMap<String, Arc<Mutex<()>>>> = Mutex::new(BTreeMap::new());
    LOCKS.lock().unwrap_or_else(|e| e.into_inner()).entry(user.to_string()).or_default().clone()
}

/// `m`, waited for at most `wait` (zero: tried once).
pub fn try_lock_for(m: &Mutex<()>, wait: Duration) -> Option<MutexGuard<'_, ()>> {
    let t0 = Instant::now();
    loop {
        match m.try_lock() {
            Ok(g) => return Some(g),
            Err(TryLockError::Poisoned(e)) => return Some(e.into_inner()),
            Err(TryLockError::WouldBlock) if t0.elapsed() < wait => std::thread::sleep(Duration::from_millis(10)),
            Err(TryLockError::WouldBlock) => return None,
        }
    }
}

/// The state mutex: held only for moments, never across a resize, a
/// subprocess or a wait for another lock.
fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn register(user: &str, image: File, dir: File) {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    let id = NEXT.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    state().open.insert(user.to_string(), (id, Arc::new(Open { image, dir })));
}

/// No longer watched: from here on the space manager neither resizes the
/// folder nor counts it (needs the state mutex only). Every close of a
/// folder calls it first (review 3, F3).
pub fn forget(user: &str) -> Option<Arc<Open>> {
    let mut s = state();
    s.levels.remove(user);
    s.open.remove(user).map(|(_, o)| o)
}

pub fn is_registered(user: &str) -> bool {
    state().open.contains_key(user)
}

/// The watched folders, but `except`: each user and the identity of its
/// registration. No descriptor is kept (review 3, F2).
fn listed(except: Option<&str>) -> Vec<(String, u64)> {
    state().open.iter().filter(|(u, _)| Some(u.as_str()) != except).map(|(u, (id, _))| (u.clone(), *id)).collect()
}

/// The registration `id` of `user`, if it is still the watched one.
fn fetch(user: &str, id: u64) -> Option<Arc<Open>> {
    state().open.get(user).filter(|(i, _)| *i == id).map(|(_, o)| o.clone())
}

/// Run `f` on the open folder of `user` (registration `id`), holding its
/// folder lock, if that lock is free now and the folder is still watched
/// as `id`; otherwise not (it is being resized or signed out: left for the
/// next tick). The folder's descriptors are borrowed for this one step and
/// let go before it returns.
fn with_folder<T>(user: &str, id: u64, f: impl FnOnce(&Open) -> T) -> Option<T> {
    let fl = folder_lock(user);
    let _f = try_lock_for(&fl, Duration::ZERO)?;
    let o = fetch(user, id)?;
    Some(f(&o))
}

/// The same, reading only (sizes and free space by ioctl, no lock needed:
/// a moment's descriptor).
fn peek<T>(user: &str, id: u64, f: impl FnOnce(&Open) -> T) -> Option<T> {
    let o = fetch(user, id)?;
    Some(f(&o))
}

/// The partition: (size, free) of the images' file system. Its
/// transaction is committed first (without flushing anyone's data): btrfs
/// counts space given back or set aside since its last commit only once
/// that commit is made (measured: a punch, and an allocation, were not
/// seen by statfs until then).
pub fn partition() -> Res<(u64, u64)> {
    commit_partition();
    statfs_path(crate::folder::IMAGES)
}

/// Commit the partition's running transaction and wait for it
/// (BTRFS_IOC_START_SYNC, then WAIT_SYNC): metadata only, no data flushed.
pub fn commit_partition() {
    const START_SYNC: libc::c_ulong = 0x8008_9418;
    const WAIT_SYNC: libc::c_ulong = 0x4008_9416;
    if let Ok(d) = File::open(crate::folder::IMAGES) {
        let mut id: u64 = 0;
        // SAFETY: both ioctls take one u64.
        unsafe {
            if libc::ioctl(d.as_raw_fd(), START_SYNC, &mut id) == 0 {
                libc::ioctl(d.as_raw_fd(), WAIT_SYNC, &id);
            }
        }
    }
}

// --- planning (pure, unit-tested) --------------------------------------------

/// One folder in a plan: its file system's size and free space.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Have {
    pub size: u64,
    pub free: u64,
    /// The most its file system may grow to (the image's capacity).
    pub max: u64,
}

/// The change of size each folder should get, with equal weights: the free
/// space of the partition above the reserve (`avail`, which may be
/// negative when the system has eaten into the reserve) plus what every
/// folder has free is divided equally; each folder is moved toward its
/// share, not within `band` of it. A folder never shrinks below its used
/// space plus `keep`, nor grows past its capacity. Grows never sum to more
/// than `avail` plus the shrinks.
///
/// Weights: give each folder a weight `w`, and its share is
/// `pool * w / sum(w)` instead of `pool / n` (nothing else changes).
pub fn plan(avail: i64, have: &[Have], band: u64, keep: u64) -> Vec<i64> {
    let n = have.len() as i64;
    if n == 0 {
        return Vec::new();
    }
    let pool = avail + have.iter().map(|h| h.free as i64).sum::<i64>();
    let fair = (pool.max(0) / n) & !(PIECE as i64 - 1);
    let mut d: Vec<i64> = have
        .iter()
        .map(|h| {
            let mut x = fair - h.free as i64;
            // Not below used + keep.
            x = x.max(-(h.free as i64 - keep as i64).max(0));
            // Not past the capacity.
            x = x.min(h.max as i64 - h.size as i64);
            let x = if x.unsigned_abs() < band { 0 } else { x };
            // Whole pieces, rounded toward zero.
            x.signum() * (x.unsigned_abs() & !(PIECE - 1)) as i64
        })
        .collect();
    // Grows limited to what exists.
    let mut budget = avail - d.iter().filter(|x| **x < 0).sum::<i64>();
    for x in d.iter_mut().filter(|x| **x > 0) {
        let g = (*x).min(budget.max(0)) & !(PIECE as i64 - 1);
        *x = if (g as u64) < band { 0 } else { g };
        budget -= *x;
    }
    d
}

/// The thresholds of spec 31 section 3, for "space you can still use" on a
/// partition of `size` bytes. Returns the level's name.
pub fn level(usable: u64, size: u64) -> &'static str {
    let gib = 1u64 << 30;
    if usable < FULL {
        "full"
    } else if usable < 512 << 20 {
        "urgent"
    } else if usable < (size / 20).min(2 * gib) {
        "warning"
    } else if usable < (size / 10).min(10 * gib) {
        "notice"
    } else {
        "ok"
    }
}

/// Below this, a folder counts as full (btrfs keeps a little room it does
/// not give to files; the spec's "0").
pub const FULL: u64 = 32 << 20;

// --- acting ------------------------------------------------------------------

fn grow_open(user: &str, o: &Open, by: u64) -> Res<u64> {
    let (size, _) = dev_info(&o.dir)?;
    let to = (size + by).min(max_fs(&o.image)?);
    if to <= size {
        return Ok(size);
    }
    let (_, reached) = allocate_upto(&o.image, DATA_OFFSET + size, DATA_OFFSET + to)?;
    let to = round_down(reached - DATA_OFFSET);
    if to <= size {
        return Ok(size);
    }
    resize(&o.dir, to, Duration::from_secs(60))?;
    let (now, _) = dev_info(&o.dir)?;
    eprintln!("{user:?}: grown from {} to {} MiB", size >> 20, now >> 20);
    Ok(now)
}

/// Shrink the open folder toward `to`, within `budget`, then give back
/// what lies beyond its new end once that end is committed (`sync`). Tries
/// larger targets when btrfs cannot fit its chunks (ENOSPC). Returns the
/// size it ended at. The caller holds the folder's lock.
pub fn shrink_open(user: &str, image: &File, dir: &File, to: u64, budget: Duration, sync: impl FnOnce() -> Res<()>) -> Res<u64> {
    let t0 = Instant::now();
    let (size, chunks) = dev_info(dir)?;
    let to = round_up(to.max(MIN_FS));
    if to < size {
        // The target, then halfway to the chunks' total, then just above
        // the chunks: each one easier for btrfs to reach.
        let mut tries = vec![to, round_up(to.max(chunks + (size - to.max(chunks)) / 2)), round_up(chunks + (256 << 20))];
        tries.dedup();
        for t in tries.into_iter().filter(|t| *t < size) {
            let left = budget.saturating_sub(t0.elapsed());
            if left < Duration::from_millis(100) {
                break;
            }
            match resize(dir, t, left) {
                Ok(()) => break,
                Err(e) => eprintln!("{user:?}: shrink to {} MiB: {e}", t >> 20),
            }
        }
    }
    // Committed before the punch: never the other way round.
    sync().map_err(|e| format!("sync after the shrink: {e}"))?;
    let (now, _) = dev_info(dir)?;
    punch(image, DATA_OFFSET + now, file_len(image)?)?;
    if now < size {
        eprintln!("{user:?}: shrunk from {} to {} MiB in {:.2} s", size >> 20, now >> 20, t0.elapsed().as_secs_f64());
    }
    Ok(now)
}

/// Rebalance the open folders (holding the space lock): shrinks first, then
/// grows from what is free. A folder being resized by someone else (its
/// sign-out) is left for the next tick. Logs crossings of the thresholds.
pub fn rebalance() -> Vec<String> {
    let _g = lock();
    rebalance_with(0)
}

/// The same, if the space lock can be had within `wait`; None otherwise.
pub fn rebalance_within(wait: Duration) -> Option<Vec<String>> {
    let _g = lock_within(wait)?;
    Some(rebalance_with(0))
}

/// Before something new takes `need` bytes of the partition (an account's
/// creation), with the space lock held by the caller across this and its
/// own allocation: the open folders give back what is over their share once
/// `need` is counted as taken.
pub fn make_room_locked(need: u64) -> Vec<String> {
    rebalance_with(need)
}

/// What the plan needs to know of each open folder (ioctls only, read
/// without the state mutex).
fn have_of(o: &Open) -> Have {
    match (dev_info(&o.dir), statfs(&o.dir), max_fs(&o.image)) {
        (Ok((size, _)), Ok((_, free)), Ok(max)) => Have { size, free, max },
        _ => Have { size: 0, free: 0, max: 0 },
    }
}

/// A shrink by the space manager: its commit is a plain `syncfs`.
fn shrink_watched(u: &str, o: &Open, to: u64) -> Res<u64> {
    shrink_open(u, &o.image, &o.dir, to, settings().shrink_budget, || crate::sys::syncfs(o.dir.as_raw_fd()).map_err(|e| e.to_string()))
}

fn rebalance_with(need: u64) -> Vec<String> {
    let mut done = Vec::new();
    let Ok((psize, pfree)) = partition() else { return done };
    let pfree = pfree.saturating_sub(need);
    let r = reserve(psize);
    let open = listed(None);
    let have: Vec<Have> = open.iter().map(|(u, id)| peek(u, *id, have_of).unwrap_or(Have { size: 0, free: 0, max: 0 })).collect();
    let avail = pfree as i64 - r as i64;
    let d = plan(avail, &have, band(psize), settings().min_free);
    for (i, (u, id)) in open.iter().enumerate().filter(|(i, _)| d[*i] < 0) {
        let to = have[i].size - d[i].unsigned_abs();
        match with_folder(u, *id, |o| shrink_watched(u, o, to)) {
            Some(Ok(n)) => done.push(format!("{u}: {} -> {} MiB", have[i].size >> 20, n >> 20)),
            Some(Err(e)) => done.push(format!("{u}: shrink failed: {e}")),
            None => done.push(format!("{u}: busy or signed out, not shrunk")),
        }
    }
    for (i, (u, id)) in open.iter().enumerate().filter(|(i, _)| d[*i] > 0) {
        // Recomputed: a shrink may have given back less than planned.
        let Ok((_, f)) = partition() else { break };
        let f = f.saturating_sub(need);
        let by = round_down((d[i] as u64).min((f as i64 - r as i64).max(0) as u64));
        if by < PIECE {
            continue;
        }
        match with_folder(u, *id, |o| grow_open(u, o, by)) {
            Some(Ok(n)) => done.push(format!("{u}: {} -> {} MiB", have[i].size >> 20, n >> 20)),
            Some(Err(e)) => done.push(format!("{u}: grow failed: {e}")),
            None => {}
        }
    }
    levels();
    done
}

/// The least free space a sign-in must give a folder whose file system can
/// be at most `max`: the setting, or a quarter of a small folder.
pub fn min_free_for(max: u64) -> u64 {
    settings().min_free.min(max / 4)
}

/// What a sign-in does to the folder's size once it is mounted.
#[derive(Debug)]
pub struct Plan {
    /// The file system as found (from its superblock).
    pub found: u64,
    /// Shrink to this first: the folder's file system is larger than what
    /// could be set aside (an image made before D155, or a folder whose
    /// shrink at sign-out was cut short).
    pub shrink_to: Option<u64>,
    /// Then grow to this.
    pub grow_to: u64,
    pub taken_back: Vec<String>,
    pub allocated: u64,
    pub seconds: f64,
}

/// A sign-in's first half, holding the space lock, with the mapping open
/// (`dev`) and nothing mounted: check the image, take back space from the
/// open folders for this one's share, and allocate what the folder's file
/// system needs (its current size, and its growth) before it is mounted.
/// Refused with `NoDiskSpace` when the folder cannot be given at least
/// `min_free` of free space.
pub fn before_mount(user: &str, image: &File, dev: &str) -> Res<Plan> {
    let t0 = Instant::now();
    check_image(image)?;
    let sb = superblock(dev)?;
    let max = max_fs(image)?;
    // A damaged superblock must not make the service allocate past the
    // image's end, nor underflow below (review 2, finding 7).
    if sb.size > file_len(image)?.saturating_sub(DATA_OFFSET) || sb.size < PIECE {
        return Err(format!("the folder's file system says it is {} bytes, which its {} MiB image cannot hold: the folder is damaged",
                           sb.size, file_len(image)? >> 20));
    }
    let (psize, pfree) = partition()?;
    let (r, set) = (reserve(psize), settings());
    let holes_now = hole_bytes(image, DATA_OFFSET, DATA_OFFSET + sb.size)?;
    let min_free = min_free_for(max);
    let my_free = sb.size.saturating_sub(sb.used);
    // This folder's share, taking back from the open ones what is over
    // theirs (equal weights).
    let mut taken_back = Vec::new();
    let want = {
        let others = listed(Some(user));
        let mut have: Vec<Have> = others.iter().map(|(u, id)| peek(u, *id, have_of).unwrap_or(Have { size: 0, free: 0, max: 0 })).collect();
        have.push(Have { size: sb.size, free: my_free, max });
        let avail = pfree as i64 - r as i64 - holes_now as i64;
        let d = plan(avail, &have, band(psize), set.min_free);
        for (i, (u, id)) in others.iter().enumerate().filter(|(i, _)| d[*i] < 0) {
            let to = have[i].size - d[i].unsigned_abs();
            match with_folder(u, *id, |o| shrink_watched(u, o, to)) {
                Some(Ok(n)) => taken_back.push(format!("{u}: {} -> {} MiB", have[i].size >> 20, n >> 20)),
                Some(Err(e)) => taken_back.push(format!("{u}: shrink failed: {e}")),
                None => taken_back.push(format!("{u}: busy or signed out, not shrunk")),
            }
        }
        // What the plan gives this folder if it could have its share, and
        // at least enough for min_free.
        let mine = *d.last().unwrap_or(&0);
        mine.max(min_free as i64 - my_free as i64).max(0) as u64
    };
    let (_, pfree) = partition()?;
    let room = pfree as i64 - r as i64;
    let mut plan_ = Plan { found: sb.size, shrink_to: None, grow_to: sb.size, taken_back, allocated: 0, seconds: 0.0 };
    // Setting aside the folder's own file system, as it was at its last
    // sign-out, may draw on up to half the reserve: a user whose folder is
    // full must still be able to sign in and delete files. Growth comes only
    // from above the reserve. (Our choice; spec 26 section 15.)
    if pfree as i64 - (r / 2) as i64 >= holes_now as i64 {
        let grow = round_down(want.min((room - holes_now as i64).max(0) as u64).min(max.saturating_sub(sb.size)));
        if my_free + grow < min_free && grow > 0 {
            eprintln!("{user:?}: signed in with {} MiB free, less than {} MiB: the partition has no more above its reserve",
                      (my_free + grow) >> 20, min_free >> 20);
        }
        if my_free + grow < min_free.min(FULL) {
            return Err(format!("NoDiskSpace: the folder of {user} would have {} MiB free \
                                (the partition has {} MiB free above its reserve of {} MiB)",
                               (my_free + grow) >> 20, room.max(0) >> 20, r >> 20));
        }
        plan_.allocated = allocate(image, DATA_OFFSET, DATA_OFFSET + sb.size).map_err(|e| format!("NoDiskSpace: {e}"))?;
        let (more, reached) = allocate_upto(image, DATA_OFFSET + sb.size, DATA_OFFSET + sb.size + grow)?;
        plan_.allocated += more;
        plan_.grow_to = round_down(reached - DATA_OFFSET).max(sb.size);
    } else {
        // The file system is larger than what can be set aside: set aside
        // as much of its start as there is room for, then shrink it to that
        // once mounted, before the user can write (spec 26 section 10, the
        // upgrade path).
        let room = room.max(0) as u64;
        // The longest start of the range that `room` can complete: what is
        // already allocated costs nothing, each hole its length.
        let mut n = DATA_OFFSET + sb.size;
        let mut left = room;
        for (a, b) in holes(image, DATA_OFFSET, DATA_OFFSET + sb.size)? {
            if b - a > left {
                n = a + left;
                break;
            }
            left -= b - a;
        }
        let n = round_down(n.saturating_sub(DATA_OFFSET).min(sb.size.saturating_sub(PIECE)));
        let floor = (sb.used + min_free).max(MIN_FS);
        eprintln!("{user:?}: the file system ({} MiB, {} MiB in chunks, {} MiB used) is larger than what can be set aside; \
                   set aside {} MiB, to shrink it to once mounted \
                   ({} MiB free above the reserve, {} MiB of holes in its range)", sb.size >> 20, sb.chunks >> 20, sb.used >> 20, n >> 20,
                  room >> 20, holes_now >> 20);
        if n < floor {
            let need = hole_bytes(image, DATA_OFFSET, DATA_OFFSET + floor.min(sb.size))?;
            return Err(format!("NoDiskSpace: the folder of {user} needs {} MiB more set aside and the partition has {} MiB free above its reserve of {} MiB",
                               need >> 20, room >> 20, r >> 20));
        }
        let (more, reached) = allocate_upto(image, DATA_OFFSET, DATA_OFFSET + n)?;
        let n = round_down(reached - DATA_OFFSET);
        if n < floor {
            return Err(format!("NoDiskSpace: the folder of {user} needs {} MiB set aside; the partition filled meanwhile", floor >> 20));
        }
        plan_.allocated = more;
        plan_.shrink_to = Some(n);
        plan_.grow_to = n;
    }
    plan_.seconds = t0.elapsed().as_secs_f64();
    Ok(plan_)
}

/// A sign-in's second half, the file system mounted read-write at `path`:
/// the shrink, if planned (no time limit: until it is done, the folder is
/// not given to the user), then the growth. Returns the size it ends at.
pub fn after_mount(user: &str, plan: &Plan, image: &File, path: &str) -> Res<u64> {
    let dir = File::open(path).map_err(|e| format!("{path}: {e}"))?;
    if let Some(n) = plan.shrink_to {
        let t0 = Instant::now();
        resize(&dir, n, Duration::from_secs(3600))
            .map_err(|e| format!("NoDiskSpace: the folder of {user} could not be brought down to the {} MiB set aside for it: {e}", n >> 20))?;
        crate::sys::syncfs(dir.as_raw_fd()).map_err(|e| format!("sync after the shrink: {e}"))?;
        let (now, _) = dev_info(&dir)?;
        if now > n {
            return Err(format!("NoDiskSpace: the folder of {user} is still {} MiB after its shrink to {} MiB", now >> 20, n >> 20));
        }
        punch(image, DATA_OFFSET + now, file_len(image)?)?;
        eprintln!("{user:?}: brought from {} MiB under the rule at {} MiB in {:.1} s", plan.found >> 20, now >> 20, t0.elapsed().as_secs_f64());
    }
    let (size, _) = dev_info(&dir)?;
    if plan.grow_to > size {
        resize(&dir, plan.grow_to, Duration::from_secs(60))?;
        crate::sys::syncfs(dir.as_raw_fd()).map_err(|e| format!("sync after the growth: {e}"))?;
    }
    // The rule, checked before the folder is given to its user (review 2,
    // finding 7): every block of the mounted file system allocated.
    let (size, _) = dev_info(&dir)?;
    let gap = hole_bytes(image, DATA_OFFSET, DATA_OFFSET + size)?;
    if gap > 0 {
        return Err(format!("NoDiskSpace: {} MiB of the folder of {user} ({} MiB) are not set aside on the partition; it is not opened",
                           gap.div_ceil(PIECE), size >> 20));
    }
    Ok(size)
}

/// How long a sign-out waits for its folder's lock: a step of the space
/// manager on this folder (a shrink: 10 s and a sync; a grow: up to 60 s)
/// ends within it unless its storage has stalled.
pub const SIGNOUT_LOCK_WAIT: Duration = Duration::from_secs(60);

/// A sign-out, from the folder's last moment as watched to its close (spec
/// 26 sections 6.6 and 10), in this order and on this thread only:
/// 1. the folder is forgotten (the state mutex only);
/// 2. its lock is waited for, at most `SIGNOUT_LOCK_WAIT`: a step of the
///    space manager on it ends, and with it that step's descriptor (no other
///    code keeps one). The wait is counted against the flush's ceiling;
/// 3. the close begins (`folder::close_within`): its flush, with the stall
///    rule and the ceiling;
/// 4. only if the lock was had, the flush completed and the folder was
///    watched: the shrink (the `btrfs` program, killed at what is left of
///    `budget` and of the ceiling), the flush again (bounded the same way)
///    to commit it, the punch beyond the committed end, and the trim, all
///    through the folder's own descriptor; otherwise none of them, and the
///    folder keeps its size and its whole allocation;
/// 5. that descriptor is dropped: nothing of the service is on the mount
///    (no thread, program or descriptor), so the unmount that follows is
///    the plain last unmount whenever no one else holds the folder;
/// 6. the rest of the close, the folder's lock still held.
/// `before_unmount` runs between 5 and 6 (the test hook; it never fails
/// otherwise): if it fails, the close stops before anything is unmounted.
/// Returns what step 4 did, and the close.
pub fn sign_out(user: &str, budget: Duration, before_unmount: impl FnOnce() -> Res<()>) -> (serde_json::Value, Res<crate::folder::Closed>) {
    sign_out_with(user, budget, SIGNOUT_LOCK_WAIT, before_unmount)
}

/// The same, with the wait for the folder's lock given.
pub fn sign_out_with(user: &str, budget: Duration, lock_wait: Duration, before_unmount: impl FnOnce() -> Res<()>)
    -> (serde_json::Value, Res<crate::folder::Closed>) {
    use serde_json::json;
    let watched = forget(user);
    let ts = Instant::now();
    let fl = folder_lock(user);
    let held = try_lock_for(&fl, lock_wait);
    let waited = ts.elapsed();
    let mut v = json!({"lock_seconds": waited.as_secs_f64(), "lock": held.is_some()});
    let c = crate::folder::close_within(user, waited, |flushed, deadline| {
        let o = watched;
        if held.is_none() || !flushed {
            v["skipped"] = json!(if held.is_none() { "the folder was being resized" } else { "the flush did not complete" });
            drop(o);
            return before_unmount();
        }
        let t0 = Instant::now();
        if let Some(o) = &o {
            let left = budget.min(deadline.saturating_duration_since(Instant::now()));
            let r = dev_info(&o.dir).and_then(|(size, _)| {
                let (_, free) = statfs(&o.dir)?;
                let sync = || match crate::folder::flush_until(user, deadline) {
                    Ok(true) => Ok(()),
                    Ok(false) => Err("the flush after the shrink did not complete; nothing punched".to_string()),
                    Err(e) => Err(e),
                };
                shrink_open(user, &o.image, &o.dir, size.saturating_sub(free) + SIGNOUT_MARGIN, left, sync).map(|n| (size, n))
            });
            match r {
                Ok((from, to)) => {
                    v["from"] = from.into();
                    v["to"] = to.into();
                }
                Err(e) => {
                    eprintln!("{user}: shrink at sign-out: {e}");
                    v["error"] = e.into();
                    v["seconds"] = t0.elapsed().as_secs_f64().into();
                    return before_unmount();
                }
            }
        }
        let trimmed = match &o {
            Some(o) => crate::folder::trim_fd(&o.dir),
            None => crate::folder::trim(user),
        };
        v["trimmed"] = trimmed.map_err(|e| eprintln!("{user}: {e}")).ok().into();
        v["seconds"] = t0.elapsed().as_secs_f64().into();
        // The service's descriptor on the mount, dropped before the unmount.
        drop(o);
        before_unmount()
    });
    drop(held);
    (v, c)
}

/// Kept free in a folder shrunk at sign-out, above what it uses.
pub const SIGNOUT_MARGIN: u64 = 128 << 20;

/// How long `adopt` and a sign-in wait for the folder's lock.
pub const FOLDER_WAIT: Duration = Duration::from_secs(30);

/// An open folder the space manager does not watch (the service restarted,
/// or a sign-out failed after the folder was forgotten, shrunk and trimmed,
/// which leaves holes in it): every block of its mounted file system
/// allocated again, then watched. Takes the folder's lock (at most
/// `FOLDER_WAIT`), then the space lock (at most `space_wait`, or for as
/// long as it takes). Returns the bytes newly allocated; an error leaves
/// the folder unwatched, and the caller must not hand it over.
pub fn adopt(user: &str, image: File, path: &str, space_wait: Option<Duration>) -> Res<u64> {
    let fl = folder_lock(user);
    let _f = try_lock_for(&fl, FOLDER_WAIT).ok_or("the folder is still being resized")?;
    let _g = match space_wait {
        None => lock(),
        Some(w) => lock_within(w).ok_or("the space lock is busy")?,
    };
    if is_registered(user) {
        return Ok(0);
    }
    let dir = File::open(path).map_err(|e| format!("{path}: {e}"))?;
    let (size, _) = dev_info(&dir)?;
    if size > file_len(&image)?.saturating_sub(DATA_OFFSET) {
        return Err(format!("the open file system ({} MiB) is larger than the image: not this folder's image", size >> 20));
    }
    let n = allocate(&image, DATA_OFFSET, DATA_OFFSET + size)?;
    register(user, image, dir);
    Ok(n)
}

fn shared_check() {
    let found: Vec<(String, u64)> = listed(None).iter().filter_map(|(u, id)| peek(u, *id, |o| first_shared(&o.image).ok().flatten()).flatten().map(|at| (u.clone(), at))).collect();
    for (u, at) in found {
        eprintln!("space: THE IMAGE OF {u:?} IS SHARED from {} MiB (a snapshot of the images' subvolume, or a reflink): \
                   its writes may need space that is not set aside; delete the snapshot or copy", at >> 20);
        crate::util::log_line("ops.log", &serde_json::json!({"t": crate::util::now_ns().to_string(), "event": "image_shared",
            "user": u, "at": at}).to_string());
    }
}

/// The numbers for one open folder and the machine (spec 31 section 3).
pub fn report() -> serde_json::Value {
    report_with(false)
}

/// With `check`, also the bytes of each open folder's file system that are
/// not allocated in its image (`rule_gap`: 0 when the rule holds).
pub fn report_with(check: bool) -> serde_json::Value {
    use serde_json::json;
    let (psize, pfree) = partition().unwrap_or((0, 0));
    let r = reserve(psize);
    let open = listed(None);
    let n = open.len().max(1) as u64;
    let above = pfree.saturating_sub(r);
    let mut users = serde_json::Map::new();
    let mut held = 0u64;
    for (u, id) in &open {
        let Some(o) = fetch(u, *id) else { continue };
        let (size, _) = dev_info(&o.dir).unwrap_or((0, 0));
        let (_, free) = statfs(&o.dir).unwrap_or((0, 0));
        let alloc = allocated_bytes(&o.image);
        held += alloc;
        let can_add = (above / n).min(max_fs(&o.image).unwrap_or(0).saturating_sub(size));
        let usable = free + can_add;
        let mut v = json!({"fs_size": size, "free": free, "image_allocated": alloc, "can_add": can_add,
                           "usable": usable, "level": level(usable, psize)});
        if check {
            v["rule_gap"] = match hole_bytes(&o.image, DATA_OFFSET, DATA_OFFSET + size) {
                Ok(n) => json!(n),
                Err(e) => json!(format!("unknown: {e}")),
            };
        }
        drop(o);
        users.insert(u.clone(), v);
    }
    for (u, v) in users.iter_mut() {
        let mine = v["image_allocated"].as_u64().unwrap_or(0);
        v["others_hold"] = json!(held - mine);
        let _ = u;
    }
    json!({"partition_size": psize, "partition_free": pfree, "reserve": r, "free_above_reserve": above,
           "band": band(psize), "min_free": settings().min_free, "open": users, "open_count": open.len(),
           "held_by_open_folders": held, "machine_level": if pfree < r { "below_reserve" } else { "ok" }})
}

/// Logs (service log and operations log) every change of level since the
/// last call.
fn levels() {
    let rep = report();
    let mut s = state();
    let mut changes = Vec::new();
    if let Some(open) = rep["open"].as_object() {
        for (u, v) in open {
            let l = match v["level"].as_str() {
                Some("ok") => "ok",
                Some("notice") => "notice",
                Some("warning") => "warning",
                Some("urgent") => "urgent",
                _ => "full",
            };
            // Not for a folder forgotten since the report (review 3, F8).
            if s.open.contains_key(u) && s.levels.get(u) != Some(&l) {
                s.levels.insert(u.clone(), l);
                changes.push((u.clone(), l, v["usable"].clone()));
            }
        }
    }
    let m = if rep["machine_level"] == "ok" { "ok" } else { "below_reserve" };
    if s.levels.get("") != Some(&m) {
        s.levels.insert(String::new(), m);
        changes.push((String::new(), m, rep["partition_free"].clone()));
    }
    drop(s);
    for (u, l, v) in changes {
        eprintln!("space: {} is now {l} ({v} bytes)", if u.is_empty() { "the machine".to_string() } else { format!("{u:?}") });
        crate::util::log_line("ops.log", &serde_json::json!({"t": crate::util::now_ns().to_string(), "event": "space_level",
            "user": u, "level": l, "bytes": v}).to_string());
    }
}

/// The loop that keeps the rule as conditions change: every tick, the
/// partition's free space is compared with the reserve, and the open
/// folders are rebalanced when it moved by more than the band.
pub fn start_loop() {
    let _ = std::thread::Builder::new().name("space".into()).spawn(|| for n in 0u64.. {
        std::thread::sleep(settings().tick);
        // About once a minute: has anything shared an open folder's image
        // (a snapshot of @homes, a reflink)? Then the rule no longer holds
        // for it; nothing the service can do makes it hold again while it
        // is open, so it is said loudly (spec 26 section 10).
        if n % (60_000 / settings().tick.as_millis().max(1) as u64).max(1) == 0 {
            shared_check();
        }
        let done = rebalance();
        if !done.is_empty() {
            eprintln!("space: rebalanced: {done:?}");
            crate::util::log_line("ops.log", &serde_json::json!({"t": crate::util::now_ns().to_string(), "event": "rebalance",
                "result": done}).to_string());
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    const M: u64 = 1 << 20;
    const G: u64 = 1 << 30;

    fn h(size: u64, free: u64) -> Have {
        Have { size, free, max: 1000 * G }
    }

    #[test]
    fn one_folder_gets_everything_above_the_reserve() {
        assert_eq!(plan(10 * G as i64, &[h(2 * G, G)], 64 * M, 256 * M), vec![10 * G as i64]);
        // Within the band: nothing.
        assert_eq!(plan(32 * M as i64, &[h(2 * G, G)], 64 * M, 256 * M), vec![0]);
        // The reserve eaten into by 1 GiB: the folder gives 1 GiB back.
        assert_eq!(plan(-(G as i64), &[h(4 * G, 3 * G)], 64 * M, 256 * M), vec![-(G as i64)]);
        // It cannot give what it does not have free (keeps 256 MiB).
        assert_eq!(plan(-(4 * G as i64), &[h(4 * G, G)], 64 * M, 256 * M), vec![-(768 * M as i64)]);
    }

    #[test]
    fn two_folders_share_equally() {
        // A holds 20 GiB free, B arrives with 1 GiB free and nothing else is
        // free: each should end with 10.5 GiB free.
        let d = plan(0, &[h(30 * G, 20 * G), h(2 * G, G)], 64 * M, 256 * M);
        assert_eq!(d, vec![-((19 * G / 2) as i64), (19 * G / 2) as i64]);
        // Grows never exceed what is free plus what was taken back.
        let d = plan(G as i64, &[h(10 * G, 100 * M), h(10 * G, 100 * M)], 64 * M, 256 * M);
        assert!(d.iter().sum::<i64>() <= G as i64, "{d:?}");
        assert_eq!(d, vec![512 * M as i64, 512 * M as i64]);
    }

    #[test]
    fn the_capacity_bounds_growth() {
        let d = plan(10 * G as i64, &[Have { size: G, free: 500 * M, max: 2 * G }], 64 * M, 256 * M);
        assert_eq!(d, vec![G as i64]);
    }

    #[test]
    fn levels_follow_spec_31() {
        let p = 100 * G;
        assert_eq!(level(20 * G, p), "ok");
        assert_eq!(level(9 * G, p), "notice");
        assert_eq!(level(G, p), "warning");
        assert_eq!(level(100 * M, p), "urgent");
        assert_eq!(level(M, p), "full");
        // A small partition: percentages win.
        assert_eq!(level(900 * M, 10 * G), "notice");
        assert_eq!(level(400 * M, 10 * G), "urgent");
    }

    #[test]
    fn a_superblock_is_parsed() {
        let mut b = vec![0u8; 4096];
        b[64..72].copy_from_slice(b"_BHRfS_M");
        b[120..128].copy_from_slice(&(5 * M).to_le_bytes());
        b[136..144].copy_from_slice(&1u64.to_le_bytes());
        b[201..209].copy_from_slice(&1u64.to_le_bytes());
        b[209..217].copy_from_slice(&G.to_le_bytes());
        b[217..225].copy_from_slice(&(300 * M).to_le_bytes());
        let s = parse_super(&b).unwrap();
        assert_eq!((s.size, s.used, s.chunks), (G, 5 * M, 300 * M));
        b[64] = 0;
        assert!(parse_super(&b).is_err());
    }

    #[test]
    fn holes_are_found_and_allocated_in_pieces() {
        let d = crate::store::temp_dir("space-holes");
        let p = d.join("img");
        let f = std::fs::OpenOptions::new().read(true).write(true).create(true).truncate(true).open(&p).unwrap();
        f.set_len(64 * M).unwrap();
        if let Err(e) = hole_bytes(&f, 0, M) {
            // tmpfs has no FIEMAP: run with TMPDIR on a disk file system.
            eprintln!("skipped: {e}");
            return;
        }
        assert_eq!(hole_bytes(&f, 0, 64 * M).unwrap(), 64 * M);
        let n = allocate(&f, 3 * M + 5, 10 * M).unwrap();
        assert!(n >= 7 * M, "{n}");
        assert_eq!(hole_bytes(&f, 3 * M, 10 * M).unwrap(), 0);
        punch(&f, 4 * M, 6 * M).unwrap();
        // Some file systems (tmpfs) report holes exactly, others in blocks.
        assert_eq!(hole_bytes(&f, 3 * M, 10 * M).unwrap(), 2 * M);
        std::fs::remove_dir_all(&d).unwrap();
    }
}

/// Root-only tests on the real kernel (libcryptsetup, dm-crypt, btrfs): a
/// small btrfs mounted at the images' path in a private mount namespace.
/// Run: sudo unshare -m --propagation private <test binary> --ignored space::root
#[cfg(test)]
mod root {
    use super::*;
    use crate::folder::{self, Disk};
    use crate::mounts;
    use crate::steps::{Images, Kdf, VolumeKey};
    use std::io::Write;
    use std::path::PathBuf;
    const M: u64 = 1 << 20;

    fn sh(c: &str) -> bool {
        std::process::Command::new("/bin/sh").args(["-c", c]).status().unwrap().success()
    }

    fn out(c: &str) -> String {
        String::from_utf8_lossy(&std::process::Command::new("/bin/sh").args(["-c", c]).output().unwrap().stdout).into_owned()
    }

    /// Lines of the kernel log about loop devices or btrfs errors.
    fn kernel_errors() -> usize {
        out("dmesg | grep -ciE 'critical space|I/O error|BTRFS (error|critical)|forced readonly|Transaction aborted' || true").trim().parse().unwrap_or(0)
    }

    /// The service's paths in this namespace, and a btrfs of `size` at the
    /// images' path. Returns the scratch folder.
    fn setup(tag: &str, size: &str) -> PathBuf {
        let base = crate::store::temp_dir(tag);
        for p in [folder::HOMES, "/run/rouge/accounts", folder::IMAGES] {
            std::fs::create_dir_all(p).unwrap();
        }
        for p in [folder::HOMES, "/run/rouge/accounts"] {
            assert!(sh(&format!("mount -t tmpfs tmpfs {p}")));
        }
        let h = base.join("part.img");
        assert!(sh(&format!("truncate -s {size} {h} && mkfs.btrfs -q -f {h} && mount -o loop {h} {i}", h = h.display(), i = folder::IMAGES)));
        base
    }

    /// Undoes `setup` when dropped, even after a failed assertion.
    struct Torn(PathBuf);

    impl Drop for Torn {
        fn drop(&mut self) {
            teardown(&self.0);
        }
    }

    fn teardown(base: &PathBuf) {
        let open: Vec<String> = std::mem::take(&mut state().open).into_keys().collect();
        for u in open {
            let _ = folder::close(&u);
        }
        for n in crate::dm::names().unwrap_or_default().into_iter().filter(|n| n.starts_with("home-")) {
            sh(&format!("umount -l /home/* 2>/dev/null; dmsetup remove --force {n}"));
        }
        sh("umount /usr/bin/btrfs /usr/sbin/btrfs 2>/dev/null");
        sh(&format!("umount -l {} {} /run/rouge/accounts", folder::IMAGES, folder::HOMES));
        let _ = std::fs::remove_dir_all(base);
    }

    fn disk() -> Disk {
        Disk { home: PathBuf::from(folder::IMAGES) }
    }

    fn create(user: &str, size: u64) -> VolumeKey {
        let d = disk();
        let vk = VolumeKey::new(crate::store::random(64).unwrap());
        d.begin(user, size).unwrap();
        let keys = d.format(user, vk.bytes()).unwrap();
        keys.add_slot(0, vk.bytes(), b"pw", Kdf::Fast).unwrap();
        drop(keys);
        let mut rec = crate::record::sample(user);
        rec.uid = 1000;
        d.populate(user, &rec, b"pw").unwrap();
        d.commit(user).unwrap();
        vk
    }

    /// What op_signin does, without the service.
    fn sign_in(user: &str, vk: &VolumeKey) -> Res<Plan> {
        let dev = disk().device(user)?;
        dev.activate_with_key(&folder::new_dm_name(user)?, vk)?;
        let fl = folder_lock(user);
        let r = (|| {
            let _held = try_lock_for(&fl, FOLDER_WAIT).ok_or("Busy")?;
            let plan = {
                let _g = lock();
                before_mount(user, dev.image(), &crate::dm::node(&folder::dm_name(user)?)?)?
            };
            let top = folder::mount_top(user)?;
            let s = after_mount(user, &plan, dev.image(), &top.to_string_lossy());
            let a = s.and_then(|_| folder::attach(user));
            folder::unmount_top(user)?;
            a?;
            let path = format!("{}/user", folder::home_of(user));
            register(user, dev.image().try_clone().unwrap(), File::open(&path).unwrap());
            Ok(plan)
        })();
        if r.is_err() {
            let _ = folder::close(user);
        }
        r
    }

    /// What signout_locked does to the space and the close, then the
    /// rebalance after it.
    fn sign_out(user: &str) -> folder::Closed {
        let (v, c) = super::sign_out(user, Duration::from_secs(10), || Ok(()));
        eprintln!("{user}: signed out: {v}");
        let c = c.unwrap();
        rebalance();
        c
    }

    /// The watched folder of `user`.
    fn opened(user: &str) -> Arc<Open> {
        state().open[user].1.clone()
    }

    /// The close was the plain one: nothing held the folder, nothing was
    /// detached, shut down or retired, and nothing may be lost.
    fn plain(c: &folder::Closed) {
        assert!(c.retired.is_none() && !c.shut_down && c.detached.is_empty() && !c.data_may_be_lost && c.not_shut_down.is_none(),
                "the close took the held path: {c:?}");
    }

    /// The rule, checked: the open folder's file system is entirely
    /// allocated in its image.
    fn rule_holds(user: &str) {
        let o = opened(user);
        let (size, _) = dev_info(&o.dir).unwrap();
        let h = hole_bytes(&o.image, DATA_OFFSET, DATA_OFFSET + size).unwrap();
        assert_eq!(h, 0, "{user}: {} MiB of its {} MiB file system are not allocated", h >> 20, size >> 20);
    }

    /// The service's `btrfs` (in this private mount namespace only)
    /// replaced by one that, once the returned flag file exists, removes it
    /// and leaves a process holding the program's output open for `secs`
    /// seconds: the resize itself is done at once, but the service sees the
    /// program's end only then (a slow shrink, as the service sees it, that
    /// no time limit on the program can cut). Undone by the teardown.
    fn slow_btrfs(base: &std::path::Path, secs: u32) -> PathBuf {
        let real = base.join("btrfs.real");
        let flag = base.join("slow");
        let w = base.join("btrfs.slow");
        assert!(sh(&format!("cp /usr/sbin/btrfs {}", real.display())));
        std::fs::write(&w, format!("#!/bin/sh\nif [ -e {f} ]; then rm -f {f}; (sleep {secs}) & fi\nexec {r} \"$@\"\n",
                                   f = flag.display(), r = real.display())).unwrap();
        assert!(sh(&format!("chmod 755 {w}; for p in /usr/bin/btrfs /usr/sbin/btrfs; do [ -e $p ] && mount --bind {w} $p; done; true", w = w.display())));
        flag
    }

    fn fill_partition() {
        assert!(sh(&format!("mkdir -p {i}/.fill; i=0; while fallocate -l 64M {i}/.fill/b$i 2>/dev/null; do i=$((i+1)); done; \
                             while fallocate -l 1M {i}/.fill/m$i 2>/dev/null; do i=$((i+1)); done; \
                             i=0; while head -c 4096 /dev/zero > {i}/.fill/s$i 2>/dev/null; do i=$((i+1)); [ $i -gt 20000 ] && break; done; sync; true",
                            i = folder::IMAGES)));
    }

    /// Removes the fill, then waits (up to 60 s) for btrfs to drop the
    /// chunks it emptied, so the free space is back.
    fn unfill() {
        assert!(sh(&format!("rm -rf {}/.fill; sync", folder::IMAGES)));
        let t0 = Instant::now();
        let mut last = 0;
        while t0.elapsed() < Duration::from_secs(60) {
            std::thread::sleep(Duration::from_secs(2));
            sh(&format!("btrfs filesystem sync {}", folder::IMAGES));
            let f = partition().unwrap().1;
            if f == last {
                break;
            }
            last = f;
        }
        eprintln!("unfilled: {} MiB free after {:.0} s", last >> 20, t0.elapsed().as_secs_f64());
    }

    /// Writes `path` until ENOSPC (or `max`), fsyncing every 16 MiB.
    /// Returns (bytes accepted, the error that stopped it).
    fn write_until_full(path: &str, max: u64) -> (u64, Option<i32>) {
        let mut f = std::fs::File::create(path).unwrap();
        let chunk: Vec<u8> = (0..M as u32).map(|i| (i.wrapping_mul(2654435761) >> 13) as u8).collect();
        let mut n = 0;
        while n < max {
            match f.write(&chunk) {
                Ok(k) => n += k as u64,
                Err(e) => return (n, e.raw_os_error()),
            }
            if n % (16 * M) == 0 {
                if let Err(e) = f.sync_all() {
                    return (n, e.raw_os_error());
                }
            }
        }
        (n, None)
    }

    fn same_content(path: &str, n: u64) -> bool {
        let b = std::fs::read(path).unwrap();
        let chunk: Vec<u8> = (0..M as u32).map(|i| (i.wrapping_mul(2654435761) >> 13) as u8).collect();
        b.len() as u64 >= n - n % M && b.chunks(M as usize).all(|c| c == &chunk[..c.len()])
    }

    // D155, the new Part C in miniature: the partition full (data and
    // metadata) while a folder is open. A large write gets ENOSPC from
    // write(); syncfs and the sign-out succeed; nothing written is lost;
    // the kernel logs no loop or btrfs error.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs"]
    fn a_full_partition_cannot_reach_an_open_folder() {
        let base = setup("d155-full", "3G");
        let _torn = Torn(base.clone());
        let k0 = kernel_errors();
        let vk = create("pa", 3 << 30);
        let p = sign_in("pa", &vk).unwrap();
        eprintln!("signed in: {p:?}");
        rule_holds("pa");
        let (_, pfree) = partition().unwrap();
        let (psize, _) = partition().unwrap();
        assert!(pfree <= reserve(psize) + band(psize) + 64 * M, "the free space above the reserve was not given: {} MiB free", pfree >> 20);
        let home = folder::home_of("pa");
        std::fs::write(format!("{home}/user/known"), b"known").unwrap();
        fill_partition();
        let (n, err) = write_until_full(&format!("{home}/user/big"), 8 << 30);
        eprintln!("wrote {} MiB, stopped by {err:?}", n >> 20);
        assert_eq!(err, Some(libc::ENOSPC), "the write did not stop with ENOSPC");
        let d = File::open(format!("{home}/user")).unwrap();
        crate::sys::syncfs(d.as_raw_fd()).expect("syncfs after the folder filled");
        assert_eq!(statfs(&d).map(|_| ()), Ok(()));
        drop(d);
        rule_holds("pa");
        let c = sign_out("pa");
        assert!(!c.data_may_be_lost && c.flush_error.is_none(), "{c:?}");
        unfill();
        sign_in("pa", &vk).unwrap();
        assert_eq!(std::fs::read(format!("{home}/user/known")).unwrap(), b"known");
        assert!(same_content(&format!("{home}/user/big"), n), "the accepted write was not kept");
        sign_out("pa");
        assert_eq!(kernel_errors(), k0, "the kernel logged loop or btrfs errors: {}", out("dmesg | tail -20"));
    }

    // Two folders: the second sign-in takes back from the first; both write
    // to their limit with the partition full; one signs out; the other can
    // then use the space.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs"]
    fn two_folders_share_and_hand_back() {
        let base = setup("d155-two", "4G");
        let _torn = Torn(base.clone());
        let k0 = kernel_errors();
        let va = create("ta", 4 << 30);
        sign_in("ta", &va).unwrap();
        // Made while the first folder holds the free space: its 1 GiB comes
        // from the reserve, which the loop then takes back.
        let vb = create("tb", 4 << 30);
        rebalance();
        let a0 = dev_info(&opened("ta").dir).unwrap().0;
        let p = sign_in("tb", &vb).unwrap();
        eprintln!("b signed in: {p:?}");
        rule_holds("ta");
        rule_holds("tb");
        let a1 = dev_info(&opened("ta").dir).unwrap().0;
        let fa = statfs(&opened("ta").dir).unwrap().1;
        let fb = statfs(&opened("tb").dir).unwrap().1;
        eprintln!("a: {} -> {} MiB; free a {} MiB, b {} MiB", a0 >> 20, a1 >> 20, fa >> 20, fb >> 20);
        assert!(fa.abs_diff(fb) <= 3 * band(4 << 30), "not shared equally: a {} MiB free, b {} MiB", fa >> 20, fb >> 20);
        fill_partition();
        let (na, ea) = write_until_full(&format!("{}/user/a", folder::home_of("ta")), 8 << 30);
        let (nb, eb) = write_until_full(&format!("{}/user/b", folder::home_of("tb")), 8 << 30);
        eprintln!("a wrote {} MiB ({ea:?}), b {} MiB ({eb:?})", na >> 20, nb >> 20);
        assert_eq!((ea, eb), (Some(libc::ENOSPC), Some(libc::ENOSPC)));
        assert!(nb > 64 * M && na > 64 * M);
        unfill();
        // a deletes what it wrote and signs out: what it held goes to b.
        assert!(same_content(&format!("{}/user/a", folder::home_of("ta")), na));
        std::fs::remove_file(format!("{}/user/a", folder::home_of("ta"))).unwrap();
        let c = sign_out("ta");
        assert!(!c.data_may_be_lost, "{c:?}");
        // b now gets what a gave back (the rebalance after the sign-out).
        let (_, freeb) = statfs(&opened("tb").dir).unwrap();
        assert!(freeb > 512 * M, "b was not given the space a gave back: {} MiB free", freeb >> 20);
        let (nb2, eb2) = write_until_full(&format!("{}/user/b2", folder::home_of("tb")), 512 * M);
        assert_eq!((nb2, eb2), (512 * M, None));
        rule_holds("tb");
        sign_out("tb");
        sign_in("tb", &vb).unwrap();
        assert!(same_content(&format!("{}/user/b", folder::home_of("tb")), nb));
        assert!(same_content(&format!("{}/user/b2", folder::home_of("tb")), nb2));
        sign_out("tb");
        assert_eq!(kernel_errors(), k0, "{}", out("dmesg | tail -20"));
    }

    // An image in the format made before D155: its file system as large as
    // the image, sparse. It opens, is brought under the rule, and keeps
    // its files.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs"]
    fn an_old_sparse_image_is_brought_under_the_rule() {
        let base = setup("d155-old", "6G");
        let _torn = Torn(base.clone());
        let vk = create("oa", 6 << 30);
        sign_in("oa", &vk).unwrap();
        let home = folder::home_of("oa");
        let (s0, _) = {
            let o = opened("oa");
            assert!(sh(&format!("btrfs filesystem resize max {}/user", folder::home_of("oa"))));
            dev_info(&o.dir).unwrap()
        };
        // Data that does not compress, scattered over the file system.
        let known: Vec<u8> = (0..300u32 << 20).map(|i| (i.wrapping_mul(2654435761) >> 7) as u8).collect();
        std::fs::write(format!("{home}/user/known"), &known).unwrap();
        // Close it as the old service did: trimmed, no shrink.
        let o = forget("oa").unwrap();
        let (size, _) = dev_info(&o.dir).unwrap();
        drop(o);
        folder::trim("oa").unwrap();
        folder::close("oa").unwrap();
        let img = disk().image("oa").unwrap();
        let old_alloc = allocated_bytes(&img);
        eprintln!("old format: file system {} MiB (was {} MiB), image holds {} MiB", size >> 20, s0 >> 20, old_alloc >> 20);
        assert!(size >= (6 << 30) - DATA_OFFSET - 64 * M);
        // Most of the partition taken, so the whole cannot be set aside.
        assert!(sh(&format!("mkdir -p {i}/.fill && fallocate -l 3G {i}/.fill/big && sync", i = folder::IMAGES)));
        let t0 = Instant::now();
        let p = sign_in("oa", &vk).unwrap();
        eprintln!("upgraded in {:.2} s: {p:?}", t0.elapsed().as_secs_f64());
        assert!(p.shrink_to.is_some());
        rule_holds("oa");
        assert!(std::fs::read(format!("{home}/user/known")).unwrap() == known, "the known file changed");
        sign_out("oa");
        unfill();
        sign_in("oa", &vk).unwrap();
        rule_holds("oa");
        sign_out("oa");
        assert!(sh("true"));
    }

    // Review 2, finding 1: another user's long hold of the space lock (an
    // upgrade's shrink, a stalled rebalance) does not hold up a sign-out:
    // it shrinks and closes, plainly, while the lock is held. With a867dc5's
    // sign-out, which took the space lock to forget the folder, this waited
    // the whole 45 s.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs"]
    fn a_sign_out_does_not_wait_for_the_space_lock() {
        let base = setup("d155-lockwait", "3G");
        let _torn = Torn(base.clone());
        let vk = create("la", 3 << 30);
        sign_in("la", &vk).unwrap();
        let home = folder::home_of("la");
        std::fs::write(format!("{home}/user/known"), b"known").unwrap();
        let (tx, rx) = std::sync::mpsc::channel();
        let holder = std::thread::spawn(move || {
            let _g = lock();
            tx.send(()).unwrap();
            std::thread::sleep(Duration::from_secs(45));
        });
        rx.recv().unwrap();
        let t0 = Instant::now();
        let (v, c) = super::sign_out("la", Duration::from_secs(10), || Ok(()));
        let took = t0.elapsed();
        eprintln!("signed out in {:.1} s with the space lock held elsewhere: {v}", took.as_secs_f64());
        assert!(took < Duration::from_secs(30), "the sign-out waited {:.1} s for the space lock", took.as_secs_f64());
        assert!(v["to"].as_u64().unwrap() < v["from"].as_u64().unwrap(), "not shrunk: {v}");
        plain(&c.unwrap());
        holder.join().unwrap();
        sign_in("la", &vk).unwrap();
        rule_holds("la");
        assert_eq!(std::fs::read(format!("{home}/user/known")).unwrap(), b"known");
        sign_out("la");
    }

    // Review 2, finding 1's caution: a sign-out never resizes, reads the size
    // of, or punches a folder while another resize of it is in progress. It
    // waits for that resize (its folder lock), then reads the size it ended
    // at; if the lock is not had in time, it does nothing to the space (no
    // shrink, punch or trim), the folder closes at its size, plainly, and
    // the next sign-in finds it whole.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs"]
    fn a_sign_out_never_overlaps_a_resize_of_its_folder() {
        let base = setup("d155-overlap", "3G");
        let _torn = Torn(base.clone());
        let vk = create("ra", 3 << 30);
        sign_in("ra", &vk).unwrap();
        let home = folder::home_of("ra");
        let known: Vec<u8> = (0..64u32 << 20).map(|i| (i.wrapping_mul(2654435761) >> 7) as u8).collect();
        std::fs::write(format!("{home}/user/known"), &known).unwrap();
        // A resize of the folder in progress (as the space manager makes
        // one): a real shrink under the folder lock, held 4 s more.
        let size0 = dev_info(&opened("ra").dir).unwrap().0;
        let (tx, rx) = std::sync::mpsc::channel();
        let resizer = std::thread::spawn(move || {
            let fl = folder_lock("ra");
            let _f = fl.lock().unwrap();
            let n = {
                let o = opened("ra");
                tx.send(()).unwrap();
                shrink_watched("ra", &o, size0 - (256 << 20)).unwrap()
            };
            std::thread::sleep(Duration::from_secs(4));
            n
        });
        rx.recv().unwrap();
        let (v, c) = super::sign_out("ra", Duration::from_secs(10), || Ok(()));
        let n = resizer.join().unwrap();
        eprintln!("the other resize ended at {} MiB; the sign-out: {v}", n >> 20);
        assert!(v["lock_seconds"].as_f64().unwrap() >= 3.5, "the sign-out did not wait for the resize in progress: {v}");
        assert_eq!(v["from"].as_u64(), Some(n), "the sign-out read a size other than the one the resize ended at: {v}");
        plain(&c.unwrap());
        sign_in("ra", &vk).unwrap();
        rule_holds("ra");
        assert!(std::fs::read(format!("{home}/user/known")).unwrap() == known, "the known file changed");
        // Now the folder's lock held past the sign-out's wait (here 3 s):
        // the sign-out leaves the space alone.
        let img = opened("ra").image.try_clone().unwrap();
        let (tx, rx) = std::sync::mpsc::channel();
        let holder = std::thread::spawn(move || {
            let fl = folder_lock("ra");
            let _f = fl.lock().unwrap();
            tx.send(()).unwrap();
            std::thread::sleep(Duration::from_secs(8));
        });
        rx.recv().unwrap();
        let before = allocated_bytes(&img);
        let (v, c) = sign_out_with("ra", Duration::from_secs(10), Duration::from_secs(3), || Ok(()));
        eprintln!("with the folder lock held past the wait: {v}");
        assert_eq!(v["lock"], serde_json::json!(false), "{v}");
        assert!(v.get("from").is_none() && v.get("trimmed").is_none(), "the sign-out shrank or trimmed while another resize held the folder: {v}");
        assert_eq!(allocated_bytes(&img), before, "the sign-out punched the image while another resize held the folder");
        plain(&c.unwrap());
        holder.join().unwrap();
        sign_in("ra", &vk).unwrap();
        rule_holds("ra");
        assert!(std::fs::read(format!("{home}/user/known")).unwrap() == known, "the known file changed");
        sign_out("ra");
    }

    // Review 3, F1: a sign-out whose shrink is slow (here the `btrfs`
    // program's end is seen 40 s late, with nothing moving under the folder)
    // ends with the plain last unmount when nobody else holds the folder:
    // nothing detached, shut down or retired, nothing reported lost. On
    // 0b8bf16 the shrink ran in a thread given up after 20 s without
    // movement, whose descriptor on the mount sent the close down the
    // held-folder path.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs"]
    fn a_slow_shrink_at_sign_out_ends_in_a_plain_unmount() {
        let base = setup("d155-slow", "3G");
        let _torn = Torn(base.clone());
        let vk = create("sa", 3 << 30);
        sign_in("sa", &vk).unwrap();
        let home = folder::home_of("sa");
        let known: Vec<u8> = (0..32u32 << 20).map(|i| (i.wrapping_mul(2654435761) >> 7) as u8).collect();
        std::fs::write(format!("{home}/user/known"), &known).unwrap();
        let flag = slow_btrfs(&base, 40);
        std::fs::write(&flag, b"").unwrap();
        let t0 = Instant::now();
        let (v, c) = super::sign_out("sa", Duration::from_secs(10), || Ok(()));
        eprintln!("signed out in {:.1} s: {v}", t0.elapsed().as_secs_f64());
        assert!(!flag.exists(), "the slow program was not run: {v}");
        assert!(t0.elapsed() >= Duration::from_secs(35), "the shrink was not slow: {v}");
        plain(&c.unwrap());
        sign_in("sa", &vk).unwrap();
        rule_holds("sa");
        assert!(std::fs::read(format!("{home}/user/known")).unwrap() == known, "the known file changed");
        sign_out("sa");
    }

    // Review 3, F2: a step of the space manager on another folder (here a
    // shrink of "ka" whose program's end is seen 40 s late) does not keep a
    // descriptor on a folder signing out ("kb"), whose close is then plain.
    // On 0b8bf16 the rebalance held every open folder's descriptor for its
    // whole pass.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs"]
    fn a_rebalance_elsewhere_does_not_hold_a_folder_signing_out() {
        let base = setup("d155-elsewhere", "4G");
        let _torn = Torn(base.clone());
        let va = create("ka", 4 << 30);
        sign_in("ka", &va).unwrap();
        let vb = create("kb", 4 << 30);
        sign_in("kb", &vb).unwrap();
        std::fs::write(format!("{}/user/known", folder::home_of("kb")), b"known").unwrap();
        let flag = slow_btrfs(&base, 40);
        std::fs::write(&flag, b"").unwrap();
        // Room for something as large as the partition: both folders are
        // to give back what they can, "ka" first.
        let pass = std::thread::spawn(|| {
            let _g = lock();
            make_room_locked(4 << 30)
        });
        let t0 = Instant::now();
        while flag.exists() && t0.elapsed() < Duration::from_secs(30) {
            std::thread::sleep(Duration::from_millis(100));
        }
        assert!(!flag.exists(), "the pass did not start its first shrink");
        std::thread::sleep(Duration::from_secs(2));
        let (v, c) = super::sign_out("kb", Duration::from_secs(10), || Ok(()));
        eprintln!("kb signed out while the pass shrank ka: {v}");
        assert!(!pass.is_finished(), "the pass ended before the sign-out: the test proves nothing");
        plain(&c.unwrap());
        let done = pass.join().unwrap();
        eprintln!("the pass: {done:?}");
        sign_in("kb", &vb).unwrap();
        assert_eq!(std::fs::read(format!("{}/user/known", folder::home_of("kb"))).unwrap(), b"known");
        sign_out("kb");
        sign_out("ka");
    }

    // Review 3, F3: a close by anyone (the start-up's or a sign-in's
    // clearing of a close cut short) stops the folder being watched first,
    // so no registration outlives it, and its own descriptor does not send
    // the close down the held-folder path. On 0b8bf16 only the sign-out
    // forgot the folder.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs"]
    fn any_close_forgets_the_folder() {
        let base = setup("d155-forget", "3G");
        let _torn = Torn(base.clone());
        let vk = create("ma", 3 << 30);
        sign_in("ma", &vk).unwrap();
        assert!(is_registered("ma"));
        let c = folder::close("ma").unwrap();
        assert!(!is_registered("ma"), "still watched after its close");
        plain(&c);
        sign_in("ma", &vk).unwrap();
        rule_holds("ma");
        sign_out("ma");
    }

    // Review 2, finding 2: a sign-out that fails after the folder was
    // forgotten, flushed, shrunk and trimmed, before anything is unmounted,
    // leaves it open with holes and unwatched; `adopt` (on that error path
    // and in the sign-in's already-open branch) allocates every block of
    // its file system again and watches it.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs"]
    fn a_folder_left_open_by_a_failed_sign_out_is_given_its_space_again() {
        let base = setup("d155-readopt", "3G");
        let _torn = Torn(base.clone());
        let vk = create("fa", 3 << 30);
        sign_in("fa", &vk).unwrap();
        let home = folder::home_of("fa");
        let path = format!("{home}/user");
        std::fs::write(format!("{path}/gone"), vec![7u8; 200 << 20]).unwrap();
        std::fs::write(format!("{path}/known"), b"known").unwrap();
        assert!(sh(&format!("sync; rm {path}/gone; sync")));
        let (v, c) = super::sign_out("fa", Duration::from_secs(10), || Err("stopped here".into()));
        eprintln!("the failed sign-out: {v} {c:?}");
        assert!(c.is_err() && v.get("trimmed").is_some());
        assert!(!is_registered("fa") && !folder::is_closing("fa").unwrap() && mounts::is_mounted(&home));
        let img = disk().image("fa").unwrap();
        let (size, _) = dev_info(&File::open(&path).unwrap()).unwrap();
        let gap = hole_bytes(&img, DATA_OFFSET, DATA_OFFSET + size).unwrap();
        eprintln!("left open, unwatched: {} MiB of its {} MiB not allocated", gap >> 20, size >> 20);
        assert!(gap > 0, "the trim left no holes: the test does not reach the state it is about");
        let n = adopt("fa", img, &path, None).unwrap();
        assert!(n >= gap, "adopt allocated {} MiB of {} MiB of holes", n >> 20, gap >> 20);
        assert!(is_registered("fa"));
        rule_holds("fa");
        assert_eq!(adopt("fa", disk().image("fa").unwrap(), &path, None), Ok(0));
        plain(&sign_out("fa"));
        sign_in("fa", &vk).unwrap();
        rule_holds("fa");
        assert_eq!(std::fs::read(format!("{path}/known")).unwrap(), b"known");
        sign_out("fa");
    }

    // Space over many cycles (E6's check, briefly here; the VM runs it at
    // scale): sign in, write a little, sign out; the partition's used space
    // follows the image's.
    #[test]
    #[ignore = "root, private mount namespace, dm-crypt and btrfs"]
    fn no_space_leaks_over_cycles() {
        let base = setup("d155-cycles", "4G");
        let _torn = Torn(base.clone());
        let vk = create("ca", 4 << 30);
        let used = || {
            let (s, f) = partition().unwrap();
            s - f
        };
        let mut first = None;
        for i in 0..30 {
            sign_in("ca", &vk).unwrap();
            rule_holds("ca");
            std::fs::write(format!("{}/user/f{}", folder::home_of("ca"), i % 5), vec![i as u8; 8 << 20]).unwrap();
            sign_out("ca");
            let img = allocated_bytes(&disk().image("ca").unwrap());
            let u = used();
            eprintln!("cycle {i}: partition used {} MiB, image {} MiB", u >> 20, img >> 20);
            let gap = u as i64 - img as i64;
            first.get_or_insert(gap);
            assert!(gap - first.unwrap() < 64 * M as i64, "the partition's use grew {} MiB beyond the image's", (gap - first.unwrap()) >> 20);
        }
    }
}
