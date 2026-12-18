//! The saved index (spec 33 section 3.4): one file, `index`, in
//! `~/config/cache/rouge/file-index/`, inside the user's encrypted folder.
//!
//! The folder is opened once, beneath the home folder with no link followed
//! at any step, and kept only if it is on the same btrfs file system as
//! `~/user` (so inside the encrypted folder, never in memory or elsewhere).
//! A save is written to a new file made there exclusively (no link
//! followed, mode 0600), synced, and renamed over the old one, so a save cut
//! short leaves the previous one. A load treats the file as hostile: opened
//! with no link followed and without blocking, a regular file of a bounded
//! size, every count checked against the bytes left before anything is
//! allocated, and every offset, name and list checked (index.rs) before the
//! table is used. A file that fails a check is not used: the folder is
//! walked again.

use crate::fsx::{self, Fd};
use crate::index::{Dir, Index, OwnedParts};
use std::collections::HashMap;
use std::io::{self, BufReader, BufWriter, Read, Write};
use std::os::fd::{FromRawFd, RawFd};

#[cfg(not(target_endian = "little"))]
compile_error!("the saved index is written in the machine's order, which is little-endian on every target");

const MAGIC: &[u8; 8] = b"RFIX\0\0\0\x02";
/// The largest saved index read: about ten times a million names'.
pub const MAX_BYTES: u64 = 1 << 30;
const NAME: &[u8] = b"index";
const NEW: &[u8] = b"index.new";

pub struct Label {
    pub uuid: [u8; 16],
    pub generation: u64,
}

fn bytes_of<T: Copy>(v: &[T]) -> &[u8] {
    // SAFETY: plain integers, viewed as their bytes.
    unsafe { std::slice::from_raw_parts(v.as_ptr().cast::<u8>(), std::mem::size_of_val(v)) }
}

fn put<T: Copy>(w: &mut impl Write, v: &[T]) -> io::Result<()> {
    w.write_all(&(v.len() as u64).to_le_bytes())?;
    w.write_all(bytes_of(v))
}

/// A reader that knows how many bytes the file still holds.
struct Bounded<R> {
    r: R,
    left: u64,
}

impl<R: Read> Bounded<R> {
    fn exact(&mut self, b: &mut [u8]) -> io::Result<()> {
        if (b.len() as u64) > self.left {
            return Err(io::Error::other("the file ends early"));
        }
        self.r.read_exact(b)?;
        self.left -= b.len() as u64;
        Ok(())
    }

    fn get<T: Copy + Default>(&mut self) -> io::Result<Vec<T>> {
        let mut b = [0u8; 8];
        self.exact(&mut b)?;
        let n = u64::from_le_bytes(b);
        let size = std::mem::size_of::<T>() as u64;
        // The count against the bytes the file still holds, before anything
        // is allocated.
        if n > self.left / size {
            return Err(io::Error::other("a section is larger than the rest of the file"));
        }
        let n = n as usize;
        let mut v: Vec<T> = Vec::new();
        v.try_reserve_exact(n).map_err(|_| io::Error::other("no memory for a section"))?;
        v.resize(n, T::default());
        // SAFETY: plain integers, filled from their bytes.
        let s = unsafe { std::slice::from_raw_parts_mut(v.as_mut_ptr().cast::<u8>(), n * size as usize) };
        self.exact(s)?;
        Ok(v)
    }
}

/// The folder the index is saved in, held open.
pub struct Store {
    dir: Fd,
}

impl Store {
    /// Opens `rel` (made if missing, mode 0700) beneath `home`, with no link
    /// followed at any step; kept only if it is on the same btrfs file
    /// system as the folder `root` (the user's `~/user`).
    pub fn open(home: &[u8], rel: &[u8], root: RawFd) -> Result<Store, String> {
        let home = fsx::openat2(libc::AT_FDCWD, home, libc::O_RDONLY | libc::O_DIRECTORY | libc::O_NOFOLLOW, 0, fsx::NO_LINKS).map_err(|e| format!("home: {e}"))?;
        let dir = mkdirs(home.raw(), rel)?;
        let (Ok(a), Ok(b)) = (crate::btrfs::fsid(dir.raw()), crate::btrfs::fsid(root)) else {
            return Err("the store is not on btrfs".into());
        };
        if a != b {
            return Err("the store is not on the same file system as ~/user".into());
        }
        Ok(Store { dir })
    }

    /// A folder given by its path, made if missing, with no check of where
    /// it is (the benchmark's and the tests' temporary folders).
    pub fn at(path: &std::path::Path) -> io::Result<Store> {
        std::fs::create_dir_all(path)?;
        use std::os::unix::ffi::OsStrExt;
        Ok(Store { dir: fsx::openat2(libc::AT_FDCWD, path.as_os_str().as_bytes(), libc::O_RDONLY | libc::O_DIRECTORY, 0, fsx::NO_LINKS)? })
    }

    /// Writes the index (which must be freshly built: no removed entries,
    /// no plain lists). Returns its size.
    pub fn save(&self, ix: &Index, label: &Label) -> io::Result<u64> {
        let d = self.dir.raw();
        let new = std::ffi::CString::new(NEW).unwrap();
        // A left-over (or planted) index.new is removed, never written through.
        // SAFETY: a name below our own folder's descriptor.
        if unsafe { libc::unlinkat(d, new.as_ptr(), 0) } != 0 && io::Error::last_os_error().raw_os_error() != Some(libc::ENOENT) {
            return Err(io::Error::last_os_error());
        }
        let fd = fsx::openat2(d, NEW, libc::O_WRONLY | libc::O_CREAT | libc::O_EXCL | libc::O_NOFOLLOW, 0o600, fsx::BENEATH)?;
        // SAFETY: the descriptor is given to the File, which closes it.
        let f = unsafe { std::fs::File::from_raw_fd(fd.into_raw()) };
        let mut w = BufWriter::with_capacity(1 << 20, f);
        w.write_all(MAGIC)?;
        w.write_all(&label.uuid)?;
        w.write_all(&label.generation.to_le_bytes())?;
        put(&mut w, &ix.root)?;
        let p = ix.parts();
        put(&mut w, p.folded)?;
        put(&mut w, p.raw)?;
        put(&mut w, p.f_at)?;
        put(&mut w, p.f_len)?;
        put(&mut w, p.r_at)?;
        put(&mut w, p.r_len)?;
        put(&mut w, p.parent)?;
        put(&mut w, p.flags)?;
        put(&mut w, p.depth)?;
        put(&mut w, p.mask)?;
        put(&mut w, p.keys)?;
        put(&mut w, p.at)?;
        put(&mut w, p.n)?;
        put(&mut w, p.blob)?;
        let mut ids = Vec::new();
        let mut inos = Vec::new();
        let mut secs = Vec::new();
        let mut nsecs = Vec::new();
        for (id, d) in ix.folders() {
            ids.push(id);
            inos.push(d.ino);
            secs.push(d.ctime.0);
            nsecs.push(d.ctime.1);
        }
        put(&mut w, &ids)?;
        put(&mut w, &inos)?;
        put(&mut w, &secs)?;
        put(&mut w, &nsecs)?;
        let mut picks = Vec::new();
        for (path, &c) in &ix.picks {
            picks.extend_from_slice(&c.to_le_bytes());
            picks.extend_from_slice(&(path.len() as u32).to_le_bytes());
            picks.extend_from_slice(path);
        }
        put(&mut w, &picks)?;
        w.write_all(MAGIC)?;
        let f = w.into_inner().map_err(|e| e.into_error())?;
        // On disk before the rename, so a power cut never leaves a renamed
        // file without its contents.
        f.sync_data()?;
        let size = f.metadata()?.len();
        drop(f);
        let name = std::ffi::CString::new(NAME).unwrap();
        // SAFETY: two names below our own folder's descriptor.
        if unsafe { libc::renameat(d, new.as_ptr(), d, name.as_ptr()) } != 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(size)
    }

    /// Reads the saved index. Err if it is missing or fails any check.
    pub fn load(&self) -> io::Result<(Index, Label)> {
        let fd = fsx::openat2(self.dir.raw(), NAME, libc::O_RDONLY | libc::O_NOFOLLOW | libc::O_NONBLOCK, 0, fsx::BENEATH)?;
        let st = fsx::fstat(fd.raw())?;
        if st.st_mode & libc::S_IFMT != libc::S_IFREG {
            return Err(io::Error::other("not a regular file"));
        }
        let size = st.st_size as u64;
        if size > MAX_BYTES {
            return Err(io::Error::other("larger than any saved index"));
        }
        // SAFETY: the descriptor is given to the File, which closes it.
        let f = unsafe { std::fs::File::from_raw_fd(fd.into_raw()) };
        let mut r = Bounded { r: BufReader::with_capacity(1 << 20, f.take(size)), left: size };
        let mut m = [0u8; 8];
        r.exact(&mut m)?;
        if &m != MAGIC {
            return Err(io::Error::other("not a saved index of this version"));
        }
        let mut uuid = [0u8; 16];
        r.exact(&mut uuid)?;
        let mut g = [0u8; 8];
        r.exact(&mut g)?;
        let root: Vec<u8> = r.get()?;
        let p = OwnedParts {
            folded: r.get()?,
            raw: r.get()?,
            f_at: r.get()?,
            f_len: r.get()?,
            r_at: r.get()?,
            r_len: r.get()?,
            parent: r.get()?,
            flags: r.get()?,
            depth: r.get()?,
            mask: r.get()?,
            keys: r.get()?,
            at: r.get()?,
            n: r.get()?,
            blob: r.get()?,
        };
        let ids: Vec<u32> = r.get()?;
        let inos: Vec<u64> = r.get()?;
        let secs: Vec<i64> = r.get()?;
        let nsecs: Vec<u32> = r.get()?;
        if inos.len() != ids.len() || secs.len() != ids.len() || nsecs.len() != ids.len() {
            return Err(io::Error::other("folder records disagree"));
        }
        let dirs = (0..ids.len()).map(|i| (ids[i], Dir { ino: inos[i], ctime: (secs[i], nsecs[i]) })).collect();
        let pb: Vec<u8> = r.get()?;
        let mut picks = HashMap::new();
        let mut off = 0usize;
        while off < pb.len() {
            if pb.len() - off < 8 {
                return Err(io::Error::other("picks damaged"));
            }
            let c = u32::from_le_bytes(pb[off..off + 4].try_into().unwrap());
            let l = u32::from_le_bytes(pb[off + 4..off + 8].try_into().unwrap()) as usize;
            if l > pb.len() - off - 8 {
                return Err(io::Error::other("picks damaged"));
            }
            picks.insert(pb[off + 8..off + 8 + l].to_vec(), c);
            off += 8 + l;
        }
        r.exact(&mut m)?;
        if &m != MAGIC || r.left != 0 {
            return Err(io::Error::other("the file does not end where it should"));
        }
        let ix = Index::from_parts(root, p, dirs, picks).map_err(io::Error::other)?;
        Ok((ix, Label { uuid, generation: u64::from_le_bytes(g) }))
    }
}

/// Opens each component of `rel` below `base` in turn (made if missing,
/// 0700), beneath it, with no link followed. Mounts may be crossed (the
/// `config` subvolume is mounted at `~/config`).
fn mkdirs(base: RawFd, rel: &[u8]) -> Result<Fd, String> {
    let resolve = libc::RESOLVE_BENEATH | libc::RESOLVE_NO_SYMLINKS | libc::RESOLVE_NO_MAGICLINKS;
    let flags = libc::O_RDONLY | libc::O_DIRECTORY | libc::O_NOFOLLOW;
    let mut cur = fsx::openat2(base, b".", flags, 0, resolve).map_err(|e| e.to_string())?;
    for part in rel.split(|&b| b == b'/').filter(|p| !p.is_empty()) {
        if part == b"." || part == b".." {
            return Err("not a plain path".into());
        }
        let next = match fsx::openat2(cur.raw(), part, flags, 0, resolve) {
            Ok(f) => f,
            Err(e) if e.raw_os_error() == Some(libc::ENOENT) => {
                let c = std::ffi::CString::new(part).map_err(|_| "NUL in a path")?;
                // SAFETY: a name below an open folder.
                if unsafe { libc::mkdirat(cur.raw(), c.as_ptr(), 0o700) } != 0 && io::Error::last_os_error().raw_os_error() != Some(libc::EEXIST) {
                    return Err(format!("{}: {}", String::from_utf8_lossy(part), io::Error::last_os_error()));
                }
                fsx::openat2(cur.raw(), part, flags, 0, resolve).map_err(|e| format!("{}: {e}", String::from_utf8_lossy(part)))?
            }
            Err(e) => return Err(format!("{}: {e}", String::from_utf8_lossy(part))),
        };
        cur = next;
    }
    Ok(cur)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::index::tests::{names, tree};
    use std::os::unix::fs::{FileTypeExt, PermissionsExt};

    fn sample() -> Index {
        let nodes = tree(&["Documents/Résumé.pdf", "Documents/taxes/receipt.pdf", "report.txt", "a/b/"]);
        let mut picks = HashMap::new();
        picks.insert(b"report.txt".to_vec(), 3);
        Index::build(b"/home/u/user".to_vec(), &nodes, picks, false)
    }

    #[test]
    fn saved_and_loaded_answers_the_same_and_damage_is_refused() {
        let d = crate::walk::tests::tmp("store");
        let s = Store::at(&d).unwrap();
        let ix = sample();
        s.save(&ix, &Label { uuid: [7; 16], generation: 42 }).unwrap();
        let (back, label) = s.load().unwrap();
        assert_eq!(label.generation, 42);
        assert_eq!(label.uuid, [7; 16]);
        assert_eq!(back.len(), ix.len());
        assert_eq!(names(&back, "resume"), ["Documents/Résumé.pdf"]);
        assert_eq!(names(&back, "re")[0], "report.txt");
        assert_eq!(back.picks.get(&b"report.txt".to_vec()), Some(&3));
        // Every cut is refused; every flipped byte is refused or loads a
        // table whose checks all passed and which answers without a panic.
        let full = std::fs::read(d.join("index")).unwrap();
        for cut in [0, 7, 30, full.len() / 2, full.len() - 1] {
            std::fs::write(d.join("index"), &full[..cut]).unwrap();
            assert!(s.load().is_err());
        }
        let mut extra = full.clone();
        extra.push(0);
        std::fs::write(d.join("index"), &extra).unwrap();
        assert!(s.load().is_err(), "trailing bytes");
        for i in 0..full.len() {
            let mut b = full.clone();
            b[i] ^= 0xA5;
            std::fs::write(d.join("index"), &b).unwrap();
            if let Ok((ix, _)) = s.load() {
                for q in ["re", "receipt", "r", "résumé", "xyzzy"] {
                    let _ = names(&ix, q);
                }
            }
        }
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn a_count_larger_than_its_bytes_is_refused() {
        // A list that claims u32::MAX entries: refused at load, never
        // allocated at the first query.
        let ix = sample();
        let p = ix.parts();
        let mut o = OwnedParts {
            folded: p.folded.to_vec(),
            raw: p.raw.to_vec(),
            f_at: p.f_at.to_vec(),
            f_len: p.f_len.to_vec(),
            r_at: p.r_at.to_vec(),
            r_len: p.r_len.to_vec(),
            parent: p.parent.to_vec(),
            flags: p.flags.to_vec(),
            depth: p.depth.to_vec(),
            mask: p.mask.to_vec(),
            keys: p.keys.to_vec(),
            at: p.at.to_vec(),
            n: p.n.to_vec(),
            blob: p.blob.to_vec(),
        };
        o.n[0] = u32::MAX;
        let dirs: Vec<(u32, Dir)> = ix.folders().collect();
        assert!(Index::from_parts(ix.root.clone(), o, dirs, HashMap::new()).is_err());
        // A section count past the end of the file: refused before allocating.
        let d = crate::walk::tests::tmp("store-count");
        let s = Store::at(&d).unwrap();
        let mut b = MAGIC.to_vec();
        b.extend_from_slice(&[0; 24]);
        b.extend_from_slice(&(1u64 << 60).to_le_bytes());
        std::fs::write(d.join("index"), &b).unwrap();
        assert!(s.load().is_err());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn a_name_with_a_slash_or_dot_dot_is_refused() {
        let d = crate::walk::tests::tmp("store-names");
        let s = Store::at(&d).unwrap();
        let ix = Index::build(b"/r".to_vec(), &tree(&["abc/"]), HashMap::new(), false);
        s.save(&ix, &Label { uuid: [1; 16], generation: 1 }).unwrap();
        let full = std::fs::read(d.join("index")).unwrap();
        for bad in [&b"../"[..], b"a/c", b"..."] {
            let mut b = full.clone();
            let at = b.windows(3).position(|w| w == b"abc").unwrap();
            // The raw names section holds "abc"; the folded one, before it, too.
            let at = at + 3 + b[at + 3..].windows(3).position(|w| w == b"abc").map(|x| x).unwrap_or(0);
            b[at..at + 3].copy_from_slice(bad);
            std::fs::write(d.join("index"), &b).unwrap();
            if bad != b"..." {
                assert!(s.load().is_err(), "{}", String::from_utf8_lossy(bad));
            }
        }
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn links_and_pipes_are_never_followed_or_waited_on() {
        let d = crate::walk::tests::tmp("store-links");
        let outside = crate::walk::tests::tmp("store-outside");
        std::fs::write(outside.join("victim"), b"untouched").unwrap();
        let s = Store::at(&d).unwrap();
        // A link planted at index.new: the save does not write through it.
        std::os::unix::fs::symlink(outside.join("victim"), d.join("index.new")).unwrap();
        s.save(&sample(), &Label { uuid: [1; 16], generation: 1 }).unwrap();
        assert_eq!(std::fs::read(outside.join("victim")).unwrap(), b"untouched");
        let m = std::fs::symlink_metadata(d.join("index")).unwrap();
        assert!(m.file_type().is_file());
        assert_eq!(m.permissions().mode() & 0o777, 0o600);
        // The index itself a link to a good index elsewhere: refused.
        std::fs::rename(d.join("index"), outside.join("good")).unwrap();
        std::os::unix::fs::symlink(outside.join("good"), d.join("index")).unwrap();
        assert!(s.load().is_err());
        // A pipe: refused at once, never read (a read would wait for ever).
        std::fs::remove_file(d.join("index")).unwrap();
        let c = std::ffi::CString::new(d.join("index").as_os_str().as_encoded_bytes()).unwrap();
        // SAFETY: makes a FIFO at a path of the test's own folder.
        assert_eq!(unsafe { libc::mkfifo(c.as_ptr(), 0o600) }, 0);
        assert!(std::fs::symlink_metadata(d.join("index")).unwrap().file_type().is_fifo());
        let (tx, rx) = std::sync::mpsc::channel();
        let s2 = Store::at(&d).unwrap();
        std::thread::spawn(move || tx.send(s2.load().is_err()).unwrap());
        assert_eq!(rx.recv_timeout(std::time::Duration::from_secs(5)), Ok(true));
        let _ = std::fs::remove_dir_all(&d);
        let _ = std::fs::remove_dir_all(&outside);
    }
}
