//! Opening files and folders without being led elsewhere (spec 33 sections
//! 3.4 and 4): `openat2` with no symbolic link and no magic link followed,
//! beneath a folder's descriptor, never across a mount; a path longer than
//! one call takes is opened a part at a time.

use std::ffi::CString;
use std::io;
use std::os::fd::RawFd;

/// A descriptor this crate opened and owns.
pub struct Fd(pub RawFd);
impl Drop for Fd {
    fn drop(&mut self) {
        // SAFETY: a descriptor this crate opened, closed once.
        unsafe { libc::close(self.0) };
    }
}
impl Fd {
    pub fn raw(&self) -> RawFd {
        self.0
    }
    /// Gives the descriptor up to the caller, who then closes it.
    pub fn into_raw(self) -> RawFd {
        let f = self.0;
        std::mem::forget(self);
        f
    }
}

/// Beneath `dir`: no `..` above it, no symbolic or magic link, no mount crossed.
pub const BENEATH: u64 = libc::RESOLVE_BENEATH | libc::RESOLVE_NO_SYMLINKS | libc::RESOLVE_NO_MAGICLINKS | libc::RESOLVE_NO_XDEV;
/// From an absolute path: no symbolic or magic link (mounts may be crossed).
pub const NO_LINKS: u64 = libc::RESOLVE_NO_SYMLINKS | libc::RESOLVE_NO_MAGICLINKS;

/// The longest path given to one `openat2` call; a longer one is opened a
/// part at a time (PATH_MAX is 4096 with its NUL).
const CHUNK: usize = 3072;

/// `openat2(dir, path, flags, resolve)`; O_CLOEXEC always.
pub fn openat2(dir: RawFd, path: &[u8], flags: i32, mode: u32, resolve: u64) -> io::Result<Fd> {
    let c = CString::new(if path.is_empty() { b".".to_vec() } else { path.to_vec() }).map_err(|_| io::Error::from_raw_os_error(libc::EINVAL))?;
    // SAFETY: plain data.
    let mut how: libc::open_how = unsafe { std::mem::zeroed() };
    how.flags = (flags | libc::O_CLOEXEC) as u64;
    how.mode = if flags & libc::O_CREAT != 0 { mode as u64 } else { 0 };
    how.resolve = resolve;
    loop {
        // SAFETY: a NUL-terminated path and an open_how of the size given.
        let r = unsafe { libc::syscall(libc::SYS_openat2, dir, c.as_ptr(), &how as *const libc::open_how, std::mem::size_of::<libc::open_how>()) };
        if r >= 0 {
            return Ok(Fd(r as RawFd));
        }
        let e = io::Error::last_os_error();
        // EAGAIN: a rename elsewhere raced the lookup (RESOLVE_BENEATH); try again.
        if e.raw_os_error() != Some(libc::EAGAIN) && e.raw_os_error() != Some(libc::EINTR) {
            return Err(e);
        }
    }
}

/// Opens folder `rel` below `root` (`""` is the root itself) for listing:
/// beneath it, no link followed at any step, no mount crossed, without
/// updating its access time where the owner may do so. A path of any
/// length: a long one is opened a part at a time.
pub fn open_dir(root: RawFd, rel: &[u8]) -> io::Result<Fd> {
    let flags = libc::O_RDONLY | libc::O_DIRECTORY | libc::O_NOFOLLOW;
    let open = |dir: RawFd, p: &[u8]| -> io::Result<Fd> {
        match openat2(dir, p, flags | libc::O_NOATIME, 0, BENEATH) {
            // O_NOATIME needs the owner; a folder of someone else's is read without it.
            Err(e) if e.raw_os_error() == Some(libc::EPERM) => openat2(dir, p, flags, 0, BENEATH),
            r => r,
        }
    };
    if rel.len() <= CHUNK {
        return open(root, rel);
    }
    let mut cur: Option<Fd> = None;
    let mut rest = rel;
    while !rest.is_empty() {
        let cut = if rest.len() <= CHUNK {
            rest.len()
        } else {
            // The last '/' within the chunk; a single name is at most 255 bytes.
            match rest[..CHUNK].iter().rposition(|&b| b == b'/') {
                Some(i) if i > 0 => i,
                _ => return Err(io::Error::from_raw_os_error(libc::ENAMETOOLONG)),
            }
        };
        let base = cur.as_ref().map(|f| f.raw()).unwrap_or(root);
        cur = Some(open(base, &rest[..cut])?);
        rest = &rest[cut..];
        while rest.first() == Some(&b'/') {
            rest = &rest[1..];
        }
    }
    cur.ok_or_else(|| io::Error::from_raw_os_error(libc::EINVAL))
}

pub fn fstat(fd: RawFd) -> io::Result<libc::stat> {
    // SAFETY: fstat fills the struct given.
    let mut st: libc::stat = unsafe { std::mem::zeroed() };
    if unsafe { libc::fstat(fd, &mut st) } != 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(st)
}

/// `fstatat(dir, name)` without following a link.
pub fn stat_at(dir: RawFd, name: &[u8]) -> io::Result<libc::stat> {
    let c = CString::new(name.to_vec()).map_err(|_| io::Error::from_raw_os_error(libc::EINVAL))?;
    // SAFETY: as above.
    let mut st: libc::stat = unsafe { std::mem::zeroed() };
    if unsafe { libc::fstatat(dir, c.as_ptr(), &mut st, libc::AT_SYMLINK_NOFOLLOW) } != 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(st)
}

/// The mount a descriptor is on, as `/proc/self/fdinfo` gives it.
pub fn mount_id(fd: RawFd) -> io::Result<u64> {
    let t = std::fs::read_to_string(format!("/proc/self/fdinfo/{fd}"))?;
    t.lines()
        .find_map(|l| l.strip_prefix("mnt_id:"))
        .and_then(|v| v.trim().parse().ok())
        .ok_or_else(|| io::Error::other("no mnt_id in fdinfo"))
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use std::os::unix::ffi::OsStrExt;

    fn deep_name(i: usize) -> String {
        format!("{i:03}{}", "d".repeat(200))
    }

    /// The path of the tree `make_deep` makes.
    pub fn deep_rel(levels: usize) -> Vec<u8> {
        (0..levels).map(deep_name).collect::<Vec<_>>().join("/").into_bytes()
    }

    /// Makes `levels` nested folders of 203-byte names below `root` (far
    /// past PATH_MAX), one at a time; returns the deepest one's inode.
    pub fn make_deep(root: RawFd, levels: usize) -> u64 {
        let mut cur = openat2(root, b".", libc::O_RDONLY | libc::O_DIRECTORY, 0, 0).unwrap();
        for i in 0..levels {
            let c = CString::new(deep_name(i)).unwrap();
            // SAFETY: a NUL-terminated name below an open folder.
            unsafe { libc::mkdirat(cur.raw(), c.as_ptr(), 0o755) };
            cur = openat2(cur.raw(), deep_name(i).as_bytes(), libc::O_RDONLY | libc::O_DIRECTORY, 0, 0).unwrap();
        }
        fstat(cur.raw()).unwrap().st_ino
    }

    #[test]
    fn links_are_never_followed_and_long_paths_open() {
        let t = std::env::temp_dir().join(format!("rfi-fsx-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&t);
        std::fs::create_dir_all(t.join("a/b")).unwrap();
        std::os::unix::fs::symlink("/", t.join("a/up")).unwrap();
        std::os::unix::fs::symlink("b", t.join("a/side")).unwrap();
        let root = openat2(libc::AT_FDCWD, t.as_os_str().as_bytes(), libc::O_RDONLY | libc::O_DIRECTORY, 0, 0).unwrap();
        assert!(open_dir(root.raw(), b"a/b").is_ok());
        for bad in [&b"a/up"[..], b"a/side", b"a/side/x", b"../", b"a/../../etc"] {
            assert!(open_dir(root.raw(), bad).is_err(), "{}", String::from_utf8_lossy(bad));
        }
        // A tree deeper than PATH_MAX opens, a part at a time.
        let deep_ino = make_deep(root.raw(), 40);
        let deep = open_dir(root.raw(), &deep_rel(40)).unwrap();
        assert_eq!(fstat(deep.raw()).unwrap().st_ino, deep_ino);
        drop((root, deep));
        let _ = std::fs::remove_dir_all(&t);
    }
}
