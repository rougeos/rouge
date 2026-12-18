//! Reading folders: one listing, and a walk of a whole tree with a few
//! threads (spec 33 section 4.1). Names and types only, from getdents64;
//! no stat per file. Every folder is opened beneath the root's descriptor
//! with no link followed at any step and no mount crossed (fsx.rs), and its
//! inode, change time and device are read from the open folder.
//!
//! One subvolume only (spec 33 section 3.2): the root's. A folder on
//! another device (a nested subvolume, a snapshot made inside `~/user`, a
//! mount) is a boundary: its name is kept, nothing in it is read, and it has
//! no identity in the table (`Dir::BOUNDARY`), since its inode numbers are
//! another subvolume's.

use crate::fsx;
use crate::index::{Dir, Node, NONE};
use crate::rules::Rules;
use std::io;
use std::os::fd::RawFd;
use std::sync::{Condvar, Mutex};

pub struct Entry {
    pub name: Vec<u8>,
    pub dir: bool,
    pub ino: u64,
}

pub struct Listing {
    pub dir: Dir,
    pub dev: u64,
    pub entries: Vec<Entry>,
}

/// The inode numbers a btrfs folder entry has when it is not a folder of
/// this subvolume: 256, a subvolume's root (a nested subvolume or a
/// snapshot); 2, the empty stand-in a snapshot shows for a subvolume that
/// was nested in what it copied.
pub fn boundary_ino(ino: u64) -> bool {
    ino == crate::btrfs::SUBVOL_ROOT_INO || ino == 2
}

/// Names whose listing fails with EIO, or which show as on another device
/// (for the tests of what a walk does then).
#[cfg(test)]
static TEST_FAIL: Mutex<Vec<Vec<u8>>> = Mutex::new(Vec::new());
#[cfg(test)]
static TEST_OTHER_DEV: Mutex<Vec<Vec<u8>>> = Mutex::new(Vec::new());
/// Adds (`on`) or takes away names for the hooks above. Tests run in
/// parallel, each with its own names.
#[cfg(test)]
pub fn test_fail(names: &[&str], on: bool) {
    hook(&TEST_FAIL, names, on)
}
#[cfg(test)]
pub fn test_other_dev(names: &[&str], on: bool) {
    hook(&TEST_OTHER_DEV, names, on)
}
#[cfg(test)]
fn hook(list: &Mutex<Vec<Vec<u8>>>, names: &[&str], on: bool) {
    let mut g = list.lock().unwrap();
    for n in names {
        g.retain(|x| x != n.as_bytes());
        if on {
            g.push(n.as_bytes().to_vec());
        }
    }
}

/// Lists one folder, relative to the root's descriptor ("" is the root).
pub fn list(root: RawFd, rel: &[u8]) -> io::Result<Listing> {
    #[cfg(test)]
    {
        let last = rel.rsplit(|&b| b == b'/').next().unwrap_or(rel);
        if TEST_FAIL.lock().unwrap().iter().any(|n| n == last) {
            return Err(io::Error::from_raw_os_error(libc::EIO));
        }
    }
    let fd = fsx::open_dir(root, rel)?;
    let st = fsx::fstat(fd.raw())?;
    #[allow(unused_mut)]
    let mut dev = st.st_dev;
    #[cfg(test)]
    {
        let last = rel.rsplit(|&b| b == b'/').next().unwrap_or(rel);
        if TEST_OTHER_DEV.lock().unwrap().iter().any(|n| n == last) {
            dev ^= 0xFFFF;
        }
    }
    let dir = Dir { ino: st.st_ino, ctime: (st.st_ctime, st.st_ctime_nsec as u32) };
    let mut entries = Vec::new();
    let mut buf = vec![0u8; 32 * 1024];
    loop {
        // SAFETY: getdents64 writes at most buf.len() bytes into buf.
        let n = unsafe { libc::syscall(libc::SYS_getdents64, fd.raw(), buf.as_mut_ptr(), buf.len()) };
        if n < 0 {
            return Err(io::Error::last_os_error());
        }
        if n == 0 {
            break;
        }
        let mut off = 0usize;
        while off + 19 <= n as usize {
            let ino = u64::from_ne_bytes(buf[off..off + 8].try_into().unwrap());
            let reclen = u16::from_ne_bytes(buf[off + 16..off + 18].try_into().unwrap()) as usize;
            if reclen < 19 || off + reclen > n as usize {
                return Err(io::Error::other("a damaged folder listing"));
            }
            let mut dt = buf[off + 18];
            let raw = &buf[off + 19..off + reclen];
            let name = &raw[..raw.iter().position(|&c| c == 0).unwrap_or(raw.len())];
            off += reclen;
            if name == b"." || name == b".." || name.is_empty() {
                continue;
            }
            if dt == libc::DT_UNKNOWN {
                if let Ok(st) = fsx::stat_at(fd.raw(), name) {
                    if st.st_mode & libc::S_IFMT == libc::S_IFDIR {
                        dt = libc::DT_DIR;
                    }
                }
            }
            entries.push(Entry { name: name.to_vec(), dir: dt == libc::DT_DIR, ino });
        }
    }
    Ok(Listing { dir, dev, entries })
}

/// Whether a listing marks its folder as left out.
pub fn marked(rules: &Rules, l: &Listing) -> bool {
    l.entries.iter().any(|e| rules.is_marker(&e.name))
}

/// What a listing error means for a walk or a catch-up.
pub enum Failure {
    /// The folder is not there as listed any more (removed, replaced by a
    /// file or a link, renamed): a change of its parent, which a later
    /// catch-up sees. Kept empty.
    Changed,
    /// Not readable by the user: kept, empty; nothing more can be known.
    Unreadable,
    /// On another device: a boundary (a mount), kept by name only.
    Boundary,
    /// Anything else (an I/O error, no memory, no descriptor): the walk did
    /// not finish.
    Failed,
}

pub fn failure(e: &io::Error) -> Failure {
    match e.raw_os_error() {
        Some(libc::ENOENT) | Some(libc::ENOTDIR) | Some(libc::ELOOP) => Failure::Changed,
        Some(libc::EACCES) | Some(libc::EPERM) => Failure::Unreadable,
        Some(libc::EXDEV) => Failure::Boundary,
        _ => Failure::Failed,
    }
}

/// A walked tree, and the folders it could not read for a reason that is
/// not the folder itself (`Failure::Failed`): with any, the walk did not
/// finish and is not to be used as complete.
pub struct Walked {
    pub nodes: Vec<Node>,
    pub failed: Vec<(Vec<u8>, String)>,
}

fn boundary_node(parent: u32, name: &[u8]) -> Node {
    Node { parent, name: name.to_vec(), dir: Some(Dir::BOUNDARY), hidden: false }
}

/// Walks the tree below `rel` (relative to the root's descriptor). Node 0
/// is the start folder itself, named `name`, with `parent` NONE. With
/// `markers_at_start`, a start folder left out by a marker comes back as
/// one hidden node; a start folder on another device as one boundary node.
/// A folder marked as left out is kept hidden (no children), so that the
/// removal of its marker is seen.
pub fn walk(root: RawFd, rel: &[u8], name: &[u8], rules: &Rules, threads: usize, markers_at_start: bool) -> io::Result<Walked> {
    let root_dev = fsx::fstat(root)?.st_dev;
    let first = match list(root, rel) {
        Ok(l) => l,
        Err(e) if !rel.is_empty() && matches!(failure(&e), Failure::Boundary) => {
            return Ok(Walked { nodes: vec![boundary_node(NONE, name)], failed: Vec::new() });
        }
        Err(e) => return Err(e),
    };
    if !rel.is_empty() && first.dev != root_dev {
        return Ok(Walked { nodes: vec![boundary_node(NONE, name)], failed: Vec::new() });
    }
    if markers_at_start && marked(rules, &first) {
        return Ok(Walked { nodes: vec![Node { parent: NONE, name: name.to_vec(), dir: Some(first.dir), hidden: true }], failed: Vec::new() });
    }
    struct Q {
        jobs: Vec<(u32, Vec<u8>, u64)>,
        busy: usize,
    }
    let nodes = Mutex::new(vec![Node { parent: NONE, name: name.to_vec(), dir: Some(first.dir), hidden: false }]);
    let failed = Mutex::new(Vec::<(Vec<u8>, String)>::new());
    let q = (Mutex::new(Q { jobs: Vec::new(), busy: 0 }), Condvar::new());
    let add = |parent: u32, prel: &[u8], l: Listing| -> Vec<(u32, Vec<u8>, u64)> {
        let mut sub = Vec::new();
        let mut ns = nodes.lock().unwrap();
        for e in l.entries {
            if rules.leaves_out(&e.name, e.dir) {
                continue;
            }
            let idx = ns.len() as u32;
            if e.dir && boundary_ino(e.ino) {
                ns.push(boundary_node(parent, &e.name));
                continue;
            }
            ns.push(Node { parent, name: e.name.clone(), dir: if e.dir { Some(Dir { ino: e.ino, ctime: (0, 0) }) } else { None }, hidden: false });
            if e.dir {
                let mut p = prel.to_vec();
                if !p.is_empty() {
                    p.push(b'/');
                }
                p.extend_from_slice(&e.name);
                sub.push((idx, p, e.ino));
            }
        }
        sub
    };
    let sub = add(0, rel, first);
    q.0.lock().unwrap().jobs.extend(sub);
    let threads = threads.max(1);
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| loop {
                let job = {
                    let mut g = q.0.lock().unwrap();
                    loop {
                        if let Some(j) = g.jobs.pop() {
                            g.busy += 1;
                            break Some(j);
                        }
                        if g.busy == 0 {
                            break None;
                        }
                        g = q.1.wait(g).unwrap();
                    }
                };
                let Some((idx, prel, ino)) = job else {
                    q.1.notify_all();
                    return;
                };
                let sub = match list(root, &prel) {
                    // Another device: a boundary, nothing in it read.
                    Ok(l) if l.dev != root_dev => {
                        nodes.lock().unwrap()[idx as usize].dir = Some(Dir::BOUNDARY);
                        Vec::new()
                    }
                    // Replaced since it was listed: kept empty, as listed;
                    // its parent's change shows it to a catch-up.
                    Ok(l) if l.dir.ino != ino => Vec::new(),
                    Ok(l) => {
                        let d = l.dir;
                        if marked(rules, &l) {
                            let mut ns = nodes.lock().unwrap();
                            ns[idx as usize].dir = Some(d);
                            ns[idx as usize].hidden = true;
                            Vec::new()
                        } else {
                            nodes.lock().unwrap()[idx as usize].dir = Some(d);
                            add(idx, &prel, l)
                        }
                    }
                    Err(e) => {
                        match failure(&e) {
                            Failure::Changed => {}
                            // Kept, empty, by its own inode (read without
                            // reading the folder), so that a change to it is
                            // seen; on another device, a boundary.
                            Failure::Unreadable => {
                                let st = fsx::openat2(root, &prel, libc::O_PATH | libc::O_DIRECTORY | libc::O_NOFOLLOW, 0, fsx::BENEATH).and_then(|f| fsx::fstat(f.raw()));
                                nodes.lock().unwrap()[idx as usize].dir = Some(match st {
                                    Ok(st) if st.st_dev == root_dev => Dir { ino: st.st_ino, ctime: (st.st_ctime, st.st_ctime_nsec as u32) },
                                    _ => Dir::BOUNDARY,
                                });
                            }
                            Failure::Boundary => nodes.lock().unwrap()[idx as usize].dir = Some(Dir::BOUNDARY),
                            Failure::Failed => failed.lock().unwrap().push((prel.clone(), e.to_string())),
                        }
                        Vec::new()
                    }
                };
                let mut g = q.0.lock().unwrap();
                g.jobs.extend(sub);
                g.busy -= 1;
                q.1.notify_all();
            });
        }
    });
    Ok(Walked { nodes: nodes.into_inner().unwrap(), failed: failed.into_inner().unwrap() })
}

pub fn threads() -> usize {
    std::thread::available_parallelism().map(|n| n.get()).unwrap_or(2).min(8)
}

/// Opens the root folder (`~/user`) for the walks: an absolute path, no
/// symbolic or magic link followed at any step.
pub fn open_root(path: &[u8]) -> io::Result<fsx::Fd> {
    fsx::openat2(libc::AT_FDCWD, path, libc::O_RDONLY | libc::O_DIRECTORY | libc::O_NOFOLLOW, 0, fsx::NO_LINKS)
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use std::os::unix::ffi::OsStrExt;

    pub fn tmp(tag: &str) -> std::path::PathBuf {
        let t = std::env::temp_dir().join(format!("rfi-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&t);
        std::fs::create_dir_all(&t).unwrap();
        t
    }

    fn names_of(w: &Walked) -> Vec<String> {
        let mut v: Vec<String> = w.nodes.iter().skip(1).filter(|n| !n.hidden).map(|n| String::from_utf8_lossy(&n.name).into_owned()).collect();
        v.sort();
        v
    }

    #[test]
    fn a_walk_leaves_out_hidden_names_rules_and_marked_folders() {
        let t = tmp("walk");
        for d in ["a/b", "a/.hidden/x", "a/node_modules/p", "a/target/debug", "c"] {
            std::fs::create_dir_all(t.join(d)).unwrap();
        }
        for f in ["a/b/one.txt", "a/.hidden/x/two.txt", "a/node_modules/p/i.js", "a/target/CACHEDIR.TAG", "a/target/debug/o", "c/m.pyc", "c/keep.py", ".profile"] {
            std::fs::write(t.join(f), b"x").unwrap();
        }
        let rules = Rules::parse(include_str!("../rules")).unwrap();
        let fd = open_root(t.as_os_str().as_bytes()).unwrap();
        let w = walk(fd.raw(), b"", b"", &rules, 3, false).unwrap();
        assert!(w.failed.is_empty());
        assert_eq!(names_of(&w), ["a", "b", "c", "keep.py", "one.txt"]);
        // The marked folder is kept, hidden, with nothing below it.
        let target = w.nodes.iter().position(|n| n.name == b"target").unwrap() as u32;
        assert!(w.nodes[target as usize].hidden);
        assert!(!w.nodes.iter().any(|n| n.parent == target));
        for n in &w.nodes[1..] {
            assert!(n.parent != NONE && (n.parent as usize) < w.nodes.len());
        }
        let _ = std::fs::remove_dir_all(&t);
    }

    #[test]
    fn a_tree_deeper_than_path_max_is_walked_whole() {
        let t = tmp("deep");
        let fd = open_root(t.as_os_str().as_bytes()).unwrap();
        crate::fsx::tests::make_deep(fd.raw(), 30);
        let deepest = crate::fsx::tests::deep_rel(30);
        std::fs::write(t.join("x"), b"").unwrap();
        // A file at the bottom, made through the deepest folder's descriptor.
        let d = crate::fsx::open_dir(fd.raw(), &deepest).unwrap();
        let c = std::ffi::CString::new("bottom-file.txt").unwrap();
        // SAFETY: creates a file below an open folder.
        let f = unsafe { libc::openat(d.raw(), c.as_ptr(), libc::O_CREAT | libc::O_WRONLY | libc::O_CLOEXEC, 0o644) };
        assert!(f >= 0);
        unsafe { libc::close(f) };
        let rules = Rules::parse(include_str!("../rules")).unwrap();
        let w = walk(fd.raw(), b"", b"", &rules, 2, false).unwrap();
        assert!(w.failed.is_empty(), "{:?}", w.failed);
        assert!(w.nodes.iter().any(|n| n.name == b"bottom-file.txt"));
        let _ = std::fs::remove_dir_all(&t);
    }

    #[test]
    fn a_folder_that_cannot_be_read_makes_the_walk_unfinished() {
        let t = tmp("fail");
        std::fs::create_dir_all(t.join("a/broken/inner")).unwrap();
        std::fs::write(t.join("a/broken/inner/f.txt"), b"").unwrap();
        let rules = Rules::parse(include_str!("../rules")).unwrap();
        let fd = open_root(t.as_os_str().as_bytes()).unwrap();
        test_fail(&["broken"], true);
        let w = walk(fd.raw(), b"", b"", &rules, 2, false);
        test_fail(&["broken"], false);
        let w = w.unwrap();
        assert_eq!(w.failed.len(), 1);
        assert_eq!(w.failed[0].0, b"a/broken");
        let _ = std::fs::remove_dir_all(&t);
    }

    #[test]
    fn a_folder_on_another_device_is_a_boundary() {
        let t = tmp("bound");
        std::fs::create_dir_all(t.join("Nested/inside")).unwrap();
        std::fs::write(t.join("Nested/inside/secret.txt"), b"").unwrap();
        std::fs::write(t.join("plain.txt"), b"").unwrap();
        let rules = Rules::parse(include_str!("../rules")).unwrap();
        let fd = open_root(t.as_os_str().as_bytes()).unwrap();
        test_other_dev(&["Nested"], true);
        let w = walk(fd.raw(), b"", b"", &rules, 2, false);
        let alone = walk(fd.raw(), b"Nested", b"Nested", &rules, 2, true);
        test_other_dev(&["Nested"], false);
        let w = w.unwrap();
        let n = w.nodes.iter().find(|n| n.name == b"Nested").unwrap();
        assert_eq!(n.dir, Some(Dir::BOUNDARY));
        assert!(!w.nodes.iter().any(|n| n.name == b"inside" || n.name == b"secret.txt"));
        let alone = alone.unwrap();
        assert_eq!(alone.nodes.len(), 1);
        assert_eq!(alone.nodes[0].dir, Some(Dir::BOUNDARY));
        // Two boundaries never share an identity with the root (inode 256).
        assert!(boundary_ino(256) && boundary_ino(2) && !boundary_ino(257));
        let _ = std::fs::remove_dir_all(&t);
    }
}
