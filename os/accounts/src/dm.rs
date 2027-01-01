//! The device-mapper calls the account service makes itself, beyond what
//! libcryptsetup offers (spec 26 section 6.6): read a mapping's state,
//! replace its table with one that fails every I/O, rename it, and have the
//! kernel remove it once nothing holds it. Through the ioctls of
//! linux/dm-ioctl.h on /dev/mapper/control, so nothing else is needed at run
//! time. A table is read only as "status" (never "table"), so no key ever
//! reaches this process.

use crate::steps::Res;
use std::os::fd::AsRawFd;

/// sizeof(struct dm_ioctl).
const HDR: usize = 312;
/// sizeof(struct dm_target_spec).
const SPEC: usize = 40;
const NAME_MAX: usize = 127;

const LIST_DEVICES: u64 = 2;
const DEV_REMOVE: u64 = 4;
const DEV_RENAME: u64 = 5;
const DEV_SUSPEND: u64 = 6;
const TABLE_LOAD: u64 = 9;
const TABLE_STATUS: u64 = 12;

const SUSPEND_FLAG: u32 = 1 << 1;
const BUFFER_FULL_FLAG: u32 = 1 << 8;
const SKIP_LOCKFS_FLAG: u32 = 1 << 10;
const SECURE_DATA_FLAG: u32 = 1 << 15;
const DEFERRED_REMOVE: u32 = 1 << 17;

/// _IOWR(0xfd, nr, struct dm_ioctl).
fn cmd(nr: u64) -> u64 {
    (3 << 30) | ((HDR as u64) << 16) | (0xfd << 8) | nr
}

fn u32_at(b: &[u8], off: usize) -> u32 {
    u32::from_ne_bytes(b[off..off + 4].try_into().expect("4 bytes"))
}

fn u64_at(b: &[u8], off: usize) -> u64 {
    u64::from_ne_bytes(b[off..off + 8].try_into().expect("8 bytes"))
}

fn cstr_at(b: &[u8], off: usize, max: usize) -> String {
    let end = b[off..].iter().take(max).position(|&c| c == 0).map(|n| off + n).unwrap_or(off + max.min(b.len() - off));
    String::from_utf8_lossy(&b[off..end]).into_owned()
}

/// One ioctl on device `name` (empty: none), with `payload` after the
/// header and room for `out` bytes of answer. Returns the buffer, or the
/// errno.
fn call(nr: u64, name: &str, flags: u32, target_count: u32, payload: &[u8], out: usize) -> Result<Vec<u8>, std::io::Error> {
    if name.len() > NAME_MAX || name.contains('/') {
        return Err(std::io::Error::from_raw_os_error(libc::EINVAL));
    }
    let ctl = std::fs::OpenOptions::new().read(true).write(true).open("/dev/mapper/control")?;
    let mut room = payload.len().max(out);
    loop {
        let size = (HDR + room + 7) & !7;
        // u64 words: the kernel reads 8-byte fields from this buffer.
        let mut words = vec![0u64; size / 8];
        // SAFETY: a byte view of the words just allocated.
        let b = unsafe { std::slice::from_raw_parts_mut(words.as_mut_ptr().cast::<u8>(), size) };
        b[0..4].copy_from_slice(&4u32.to_ne_bytes());
        b[12..16].copy_from_slice(&(size as u32).to_ne_bytes());
        b[16..20].copy_from_slice(&(HDR as u32).to_ne_bytes());
        b[20..24].copy_from_slice(&target_count.to_ne_bytes());
        b[28..32].copy_from_slice(&flags.to_ne_bytes());
        b[48..48 + name.len()].copy_from_slice(name.as_bytes());
        b[HDR..HDR + payload.len()].copy_from_slice(payload);
        // SAFETY: the buffer holds `size` bytes, as data_size says.
        if unsafe { libc::ioctl(ctl.as_raw_fd(), cmd(nr) as _, b.as_mut_ptr()) } != 0 {
            return Err(std::io::Error::last_os_error());
        }
        if u32_at(b, 28) & BUFFER_FULL_FLAG != 0 {
            // A partial answer is never used (review L-c).
            if room >= (1 << 20) {
                return Err(std::io::Error::from_raw_os_error(libc::ENOBUFS));
            }
            room *= 4;
            continue;
        }
        return Ok(b.to_vec());
    }
}

fn no_device(e: &std::io::Error) -> bool {
    e.raw_os_error() == Some(libc::ENXIO)
}

/// What the kernel says of a mapping.
#[derive(Debug, Clone, PartialEq)]
pub struct State {
    /// The active table's target types, in order (empty: no table).
    pub targets: Vec<String>,
    /// The active table's length, in 512-byte sectors.
    pub sectors: u64,
    pub suspended: bool,
    pub open_count: i32,
    pub major: u32,
    pub minor: u32,
    /// The mapping's UUID (libcryptsetup's ends with the name it was
    /// made under; a rename keeps it).
    pub uuid: String,
}

impl State {
    /// Whether the active table is one target of type `t`.
    pub fn only(&self, t: &str) -> bool {
        self.targets.len() == 1 && self.targets[0] == t
    }
}

/// The mapping called `name`, if there is one.
pub fn state(name: &str) -> Res<Option<State>> {
    let b = match call(TABLE_STATUS, name, 0, 0, &[], 4096) {
        Ok(b) => b,
        Err(e) if no_device(&e) => return Ok(None),
        Err(e) => return Err(format!("device-mapper status of {name}: {e}")),
    };
    let count = u32_at(&b, 20) as usize;
    let flags = u32_at(&b, 28);
    let dev = u64_at(&b, 40);
    let start = u32_at(&b, 16) as usize;
    let mut targets = Vec::new();
    let mut sectors = 0u64;
    let mut at = start;
    for _ in 0..count.min(64) {
        if at + SPEC > b.len() {
            return Err(format!("device-mapper status of {name}: a truncated answer"));
        }
        sectors = sectors.max(u64_at(&b, at) + u64_at(&b, at + 8));
        targets.push(cstr_at(&b, at + 24, 16));
        // `next` is counted from the start of the data.
        let next = u32_at(&b, at + 20) as usize;
        if next == 0 {
            break;
        }
        at = start + next;
    }
    Ok(Some(State {
        targets,
        sectors,
        suspended: flags & SUSPEND_FLAG != 0,
        open_count: u32_at(&b, 24) as i32,
        // huge_encode_dev / new_encode_dev
        major: ((dev >> 8) & 0xfff) as u32,
        minor: ((dev & 0xff) | ((dev >> 12) & 0xfff00)) as u32,
        uuid: cstr_at(&b, 176, 129),
    }))
}

/// A node for the mapping, checked to be its device number: the kernel's
/// own /dev/dm-N (devtmpfs), or else /dev/mapper/`name` (made by udev, or
/// by libcryptsetup without it). What a mount is given: checked against the
/// device number, so a link in /dev/mapper that udev has not yet moved off a
/// retired mapping of the same name is never mounted.
pub fn node(name: &str) -> Res<String> {
    let s = state(name)?.ok_or_else(|| format!("{name}: no such mapping"))?;
    let want = (s.major, s.minor);
    let own = format!("/dev/dm-{}", s.minor);
    // Tests only, on a machine whose /dev is not the kernel's (T233).
    #[cfg(test)]
    if !tests::kernels_dev(&std::fs::read_to_string("/proc/self/mounts").unwrap_or_default()) {
        return tests::settled(&own, want, tests::QUIET, tests::END);
    }
    let link = format!("/dev/mapper/{name}");
    let mut seen = Vec::new();
    for (p, follow) in [(&own, false), (&link, true)] {
        match crate::sys::stat_path(p, follow) {
            Ok(st) if crate::sys::is_blk(&st) && (libc::major(st.st_rdev), libc::minor(st.st_rdev)) == want => return Ok(p.clone()),
            Ok(st) => seen.push(format!("{p} is {}:{}", libc::major(st.st_rdev), libc::minor(st.st_rdev))),
            Err(e) => seen.push(format!("{p}: {e}")),
        }
    }
    Err(format!("no node for {name} ({}:{}): {}", want.0, want.1, seen.join("; ")))
}

/// Every mapping's name.
pub fn names() -> Res<Vec<String>> {
    let b = call(LIST_DEVICES, "", 0, 0, &[], 16 << 10).map_err(|e| format!("device-mapper list: {e}"))?;
    let start = u32_at(&b, 16) as usize;
    let mut out = Vec::new();
    let mut at = start;
    // struct dm_name_list { u64 dev; u32 next; char name[]; }: an empty list
    // is one entry with dev 0.
    loop {
        // An entry past the answer's end is an error, never a short list
        // (review 5, F8).
        if at + 12 > b.len() {
            return Err("device-mapper list: a truncated answer".into());
        }
        if u64_at(&b, at) == 0 {
            break;
        }
        out.push(cstr_at(&b, at + 12, NAME_MAX + 1));
        let next = u32_at(&b, at + 8) as usize;
        // The whole list, whatever its length (review 6, item 8): `next`
        // always moves forward, and an entry past the end is an error.
        if next == 0 {
            break;
        }
        at += next;
    }
    Ok(out)
}

pub(crate) fn suspend(name: &str, on: bool) -> Res<()> {
    // Skip freezing the file system: it was flushed and shut down before
    // (spec 26 section 6.6); a freeze of a shut-down btrfs fails.
    let flags = if on { SUSPEND_FLAG | SKIP_LOCKFS_FLAG } else { 0 };
    call(DEV_SUSPEND, name, flags, 0, &[], 0)
        .map(|_| ())
        .map_err(|e| format!("{} {name}: {e}", if on { "suspend" } else { "resume" }))
}

/// Load (inactive) a table of one `error` target over `sectors`.
fn load_error(name: &str, sectors: u64) -> Res<()> {
    let mut p = vec![0u8; SPEC + 8];
    p[0..8].copy_from_slice(&0u64.to_ne_bytes());
    p[8..16].copy_from_slice(&sectors.to_ne_bytes());
    p[20..24].copy_from_slice(&((SPEC + 8) as u32).to_ne_bytes());
    p[24..29].copy_from_slice(b"error");
    call(TABLE_LOAD, name, SECURE_DATA_FLAG, 1, &p, 0).map(|_| ()).map_err(|e| format!("load an error table on {name}: {e}"))
}

pub(crate) fn rename(name: &str, to: &str) -> Res<()> {
    if to.len() > NAME_MAX || to.contains('/') {
        return Err(format!("{to:?}: not a mapping name"));
    }
    let mut p = to.as_bytes().to_vec();
    p.push(0);
    let renamed = call(DEV_RENAME, name, 0, 0, &p, 0).map(|_| ()).map_err(|e| format!("rename {name} to {to}: {e}"));
    crate::changed::ring();
    renamed
}

/// Remove the mapping now if nothing holds it, or else as soon as the last
/// holder lets go (the kernel's deferred removal).
fn remove_deferred(name: &str) -> Res<()> {
    let removed = call(DEV_REMOVE, name, DEFERRED_REMOVE, 0, &[], 0);
    crate::changed::ring();
    match removed {
        Ok(_) => Ok(()),
        Err(e) if no_device(&e) => Ok(()),
        Err(e) => Err(format!("remove {name}: {e}")),
    }
}

/// Make mapping `name` give nothing, whoever still holds it: its table is
/// replaced by one whose every I/O fails, which destroys the crypt target
/// and with it the volume key in the kernel (dm-crypt zeroes it as the old
/// table goes) and lets go of the loop device under it; then it is renamed
/// `to` (so the name is free for the next sign-in) and removed as soon as
/// nothing holds it. Each step is repeatable: an interruption anywhere is
/// finished by the next call (with `to` equal to `name` when it was already
/// renamed). Returns the state found.
pub fn retire(name: &str, to: &str) -> Res<Option<State>> {
    let Some(s) = state(name)? else { return Ok(None) };
    if !s.targets.is_empty() && !s.only("error") {
        if !s.suspended {
            suspend(name, true)?;
        }
        // On a failure, resumed (with its old table, or the error table if
        // that was loaded): never left suspended, where every I/O through a
        // holder's copy, and a sync of the whole system, would wait for ever
        // (review L-d).
        if let Err(e) = load_error(name, s.sectors) {
            let r = suspend(name, false);
            return Err(format!("{e}{}", r.err().map(|r| format!("; and {r}")).unwrap_or_default()));
        }
        if let Err(e) = suspend(name, false) {
            let r = suspend(name, false);
            return Err(format!("{e}{}", r.err().map(|r| format!("; resumed again: {r}")).unwrap_or_else(|| "; resumed on a second try".into())));
        }
    } else if s.suspended {
        suspend(name, false)?;
    }
    let after = state(name)?.ok_or_else(|| format!("{name}: gone while it was retired"))?;
    if !(after.targets.is_empty() || after.only("error")) || after.suspended {
        return Err(format!("{name}: still {:?} (suspended {}) after its table was replaced", after.targets, after.suspended));
    }
    let at = if to != name {
        rename(name, to)?;
        to
    } else {
        name
    };
    remove_deferred(at)?;
    Ok(Some(s))
}

/// Whether a mapping is one this service retired (`retired_name`).
pub fn is_retired(name: &str) -> bool {
    name.starts_with("home-") && name.contains(".retired-")
}

/// The name a retired mapping of `name` gets: unique, and recognisable at
/// the next start.
pub fn retired_name(name: &str) -> String {
    format!("{name}.retired-{}", crate::util::now_ns())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    /// How long a node must stay the same one to be taken (seen: taken away
    /// up to 7 ms after it was made), and the longest wait for that.
    pub(super) const QUIET: Duration = Duration::from_millis(250);
    pub(super) const END: Duration = Duration::from_secs(20);

    /// Whether /dev, by this mount list, is the kernel's own: there a mapped
    /// device's node is made and removed by the time the call that asked for
    /// it returns.
    pub(super) fn kernels_dev(mounts: &str) -> bool {
        // The last mount on /dev is the one that is seen.
        let kind = mounts.lines().rev().find_map(|l| {
            let mut f = l.split(' ').skip(1);
            (f.next() == Some("/dev")).then(|| f.next()).flatten()
        });
        kind == Some("devtmpfs")
    }

    /// The node `path` of device `want`, once it has been the same node for
    /// `quiet` (T233). A build machine that is itself a container (OrbStack)
    /// has its /dev kept by the host, which makes and removes a mapping's node
    /// some milliseconds after the kernel: the late removal of the last
    /// mapping of this number takes the node of the next one, whoever made it.
    /// Where the host makes none for `quiet`, it is made here.
    pub(super) fn settled(path: &str, want: (u32, u32), quiet: Duration, end: Duration) -> Res<String> {
        use std::os::unix::fs::{FileTypeExt, MetadataExt};
        let start = Instant::now();
        // The node seen, and since when; and since when none is.
        let mut same = None;
        let mut absent = None;
        let (mut taken, mut seen) = (0, String::from("nothing was there"));
        while start.elapsed() < end {
            let now = Instant::now();
            match std::fs::symlink_metadata(path) {
                Ok(m) if m.file_type().is_block_device() && (libc::major(m.rdev()), libc::minor(m.rdev())) == want => {
                    absent = None;
                    let node = (m.ino(), m.ctime(), m.ctime_nsec());
                    match same {
                        Some((n, since)) if n == node => {
                            if now.duration_since(since) >= quiet {
                                return Ok(path.to_string());
                            }
                        }
                        _ => same = Some((node, now)),
                    }
                }
                found => {
                    taken += u32::from(same.take().is_some());
                    match found {
                        Ok(m) => seen = format!("it is {}:{}", libc::major(m.rdev()), libc::minor(m.rdev())),
                        Err(e) => {
                            seen = e.to_string();
                            if now.duration_since(*absent.get_or_insert(now)) >= quiet {
                                let p = std::ffi::CString::new(path).map_err(|e| e.to_string())?;
                                // SAFETY: mknod with a valid path. A failure
                                // shows at the next look.
                                unsafe { libc::mknod(p.as_ptr(), libc::S_IFBLK | 0o600, libc::makedev(want.0, want.1)) };
                            }
                        }
                    }
                }
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        Err(format!(
            "the machine's fault, not the code's: {path} ({}:{}) did not stay for {quiet:?} within {end:?} \
             (taken away {taken} times; {seen}). This /dev is not the kernel's: something else makes and removes its nodes",
            want.0, want.1
        ))
    }

    #[test]
    fn a_dev_is_the_kernels_only_as_a_devtmpfs() {
        assert!(kernels_dev("udev /dev devtmpfs rw 0 0\ndevpts /dev/pts devpts rw 0 0\n"));
        assert!(!kernels_dev("none /dev tmpfs rw 0 0\ndevtmpfs /dev/fuse devtmpfs rw 0 0\n"));
        assert!(!kernels_dev("udev /dev devtmpfs rw 0 0\nnone /dev tmpfs rw 0 0\n"));
        assert!(!kernels_dev(""));
    }

    /// A node of no device (252:250), in a folder of the test's own.
    fn stand_in(tag: &str) -> (std::path::PathBuf, String) {
        let d = crate::store::temp_dir(tag);
        let path = d.join("node").to_string_lossy().into_owned();
        (d, path)
    }

    fn make(path: &str) {
        let p = std::ffi::CString::new(path).unwrap();
        // SAFETY: mknod with a valid path.
        unsafe { libc::mknod(p.as_ptr(), libc::S_IFBLK | 0o600, libc::makedev(252, 250)) };
    }

    // Task T233: the node that was there is taken away, late, as on the build
    // machine; what is given back is one that stays.
    #[test]
    #[ignore = "needs root (accounts-root.yml)"]
    fn a_node_taken_away_late_is_waited_out() {
        let (d, path) = stand_in("dm-late");
        make(&path);
        std::thread::scope(|s| {
            let other = s.spawn(|| {
                std::thread::sleep(Duration::from_millis(100));
                std::fs::remove_file(&path).unwrap();
            });
            assert_eq!(settled(&path, (252, 250), Duration::from_millis(400), Duration::from_secs(10)), Ok(path.clone()));
            other.join().unwrap();
        });
        assert!(std::fs::symlink_metadata(&path).is_ok(), "given back, and not there");
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    #[ignore = "needs root (accounts-root.yml)"]
    fn a_node_that_never_stays_is_the_machines_fault() {
        let (d, path) = stand_in("dm-never");
        let done = std::sync::atomic::AtomicBool::new(false);
        let said = std::thread::scope(|s| {
            s.spawn(|| {
                while !done.load(std::sync::atomic::Ordering::Relaxed) {
                    make(&path);
                    std::thread::sleep(Duration::from_millis(20));
                    let _ = std::fs::remove_file(&path);
                }
            });
            let said = settled(&path, (252, 250), Duration::from_millis(200), Duration::from_secs(1));
            done.store(true, std::sync::atomic::Ordering::Relaxed);
            said
        });
        let said = said.unwrap_err();
        assert!(said.starts_with("the machine's fault") && said.contains("taken away"), "{said}");
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn the_ioctl_numbers_are_linuxs() {
        // DM_DEV_SUSPEND and DM_TABLE_STATUS as the kernel headers give them.
        assert_eq!(cmd(DEV_SUSPEND), 0xC138FD06);
        assert_eq!(cmd(TABLE_STATUS), 0xC138FD0C);
        assert!(is_retired(&retired_name("home-u1")));
        assert!(!is_retired("home-u1"));
        assert!(retired_name("home-abcdefghijklmnopqrstuvwxyz01234").len() <= NAME_MAX);
    }
}
