//! Reading folders: one listing, and a walk of a whole tree with a few
//! threads (spec 33 section 4.1). Names and types only, from getdents64;
//! no stat per file. Each folder is opened relative to the root's
//! descriptor, without following a link at its last step, and its inode and
//! change time are read from the open folder.

use crate::index::{Dir, Node, NONE};
use crate::rules::Rules;
use std::ffi::CString;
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
    pub entries: Vec<Entry>,
}

struct Fd(RawFd);
impl Drop for Fd {
    fn drop(&mut self) {
        // SAFETY: a descriptor this module opened and owns.
        unsafe { libc::close(self.0) };
    }
}

fn open_dir(root: RawFd, rel: &[u8]) -> io::Result<Fd> {
    let c = CString::new(if rel.is_empty() { b".".to_vec() } else { rel.to_vec() }).map_err(|_| io::Error::from_raw_os_error(libc::EINVAL))?;
    let flags = libc::O_RDONLY | libc::O_DIRECTORY | libc::O_CLOEXEC | libc::O_NOFOLLOW;
    // SAFETY: a NUL-terminated path; the descriptor is owned by Fd.
    let mut fd = unsafe { libc::openat(root, c.as_ptr(), flags | libc::O_NOATIME) };
    if fd < 0 && io::Error::last_os_error().raw_os_error() == Some(libc::EPERM) {
        // O_NOATIME needs the owner; a folder of someone else's is read without it.
        fd = unsafe { libc::openat(root, c.as_ptr(), flags) };
    }
    if fd < 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(Fd(fd))
}

pub fn stat_dir(fd: RawFd) -> io::Result<Dir> {
    // SAFETY: fstat fills the struct given.
    let mut st: libc::stat = unsafe { std::mem::zeroed() };
    if unsafe { libc::fstat(fd, &mut st) } != 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(Dir { ino: st.st_ino, ctime: (st.st_ctime, st.st_ctime_nsec as u32) })
}

/// Lists one folder, relative to the root's descriptor ("" is the root).
pub fn list(root: RawFd, rel: &[u8]) -> io::Result<Listing> {
    let fd = open_dir(root, rel)?;
    let dir = stat_dir(fd.0)?;
    let mut entries = Vec::new();
    let mut buf = vec![0u8; 32 * 1024];
    loop {
        // SAFETY: getdents64 writes at most buf.len() bytes into buf.
        let n = unsafe { libc::syscall(libc::SYS_getdents64, fd.0, buf.as_mut_ptr(), buf.len()) };
        if n < 0 {
            return Err(io::Error::last_os_error());
        }
        if n == 0 {
            break;
        }
        let mut off = 0usize;
        while off < n as usize {
            let ino = u64::from_ne_bytes(buf[off..off + 8].try_into().unwrap());
            let reclen = u16::from_ne_bytes(buf[off + 16..off + 18].try_into().unwrap()) as usize;
            let mut dt = buf[off + 18];
            let raw = &buf[off + 19..off + reclen];
            let name = &raw[..raw.iter().position(|&c| c == 0).unwrap_or(raw.len())];
            off += reclen;
            if name == b"." || name == b".." {
                continue;
            }
            if dt == libc::DT_UNKNOWN {
                let c = CString::new(name).unwrap_or_default();
                // SAFETY: as above.
                let mut st: libc::stat = unsafe { std::mem::zeroed() };
                if unsafe { libc::fstatat(fd.0, c.as_ptr(), &mut st, libc::AT_SYMLINK_NOFOLLOW) } == 0 && st.st_mode & libc::S_IFMT == libc::S_IFDIR {
                    dt = libc::DT_DIR;
                }
            }
            entries.push(Entry { name: name.to_vec(), dir: dt == libc::DT_DIR, ino });
        }
    }
    Ok(Listing { dir, entries })
}

/// Whether a listing marks its folder as left out.
pub fn marked(rules: &Rules, l: &Listing) -> bool {
    l.entries.iter().any(|e| rules.is_marker(&e.name))
}

/// Walks the tree below `rel` (relative to the root's descriptor). Node 0
/// is the start folder itself, named `name`, with `parent` NONE. Returns
/// None if the start folder is itself left out by a marker (`markers_at_start`
/// false skips that check, as for the root). A folder that cannot be read
/// is kept, empty.
pub fn walk(root: RawFd, rel: &[u8], name: &[u8], rules: &Rules, threads: usize, markers_at_start: bool) -> io::Result<Option<Vec<Node>>> {
    let first = list(root, rel)?;
    if markers_at_start && marked(rules, &first) {
        return Ok(None);
    }
    struct Q {
        jobs: Vec<(u32, Vec<u8>)>,
        busy: usize,
    }
    let nodes = Mutex::new(vec![Node { parent: NONE, name: name.to_vec(), dir: Some(first.dir) }]);
    let drop_marked = Mutex::new(Vec::<u32>::new());
    let q = (Mutex::new(Q { jobs: Vec::new(), busy: 0 }), Condvar::new());
    let add = |parent: u32, prel: &[u8], l: Listing| -> Vec<(u32, Vec<u8>)> {
        let mut sub = Vec::new();
        let mut ns = nodes.lock().unwrap();
        for e in l.entries {
            if rules.leaves_out(&e.name, e.dir) {
                continue;
            }
            let idx = ns.len() as u32;
            ns.push(Node { parent, name: e.name.clone(), dir: if e.dir { Some(Dir { ino: e.ino, ctime: (0, 0) }) } else { None } });
            if e.dir {
                let mut p = prel.to_vec();
                if !p.is_empty() {
                    p.push(b'/');
                }
                p.extend_from_slice(&e.name);
                sub.push((idx, p));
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
                let Some((idx, prel)) = job else {
                    q.1.notify_all();
                    return;
                };
                let sub = match list(root, &prel) {
                    Ok(l) => {
                        let d = l.dir;
                        nodes.lock().unwrap()[idx as usize].dir = Some(d);
                        if marked(rules, &l) {
                            drop_marked.lock().unwrap().push(idx);
                            Vec::new()
                        } else {
                            add(idx, &prel, l)
                        }
                    }
                    // Gone since it was listed, or not readable: kept empty;
                    // a later change to its parent lists it again.
                    Err(_) => Vec::new(),
                };
                let mut g = q.0.lock().unwrap();
                g.jobs.extend(sub);
                g.busy -= 1;
                q.1.notify_all();
            });
        }
    });
    let mut nodes = nodes.into_inner().unwrap();
    let dropped = drop_marked.into_inner().unwrap();
    if !dropped.is_empty() {
        // A marked folder has no children (none were added): drop it, and
        // renumber the parents of the nodes after it.
        let mut gone = vec![false; nodes.len()];
        for d in dropped {
            gone[d as usize] = true;
        }
        let mut new_of = vec![NONE; nodes.len()];
        let mut out = Vec::with_capacity(nodes.len());
        for (i, nd) in nodes.into_iter().enumerate() {
            if gone[i] {
                continue;
            }
            new_of[i] = out.len() as u32;
            out.push(nd);
        }
        for nd in out.iter_mut() {
            if nd.parent != NONE {
                nd.parent = new_of[nd.parent as usize];
            }
        }
        nodes = out;
    }
    Ok(Some(nodes))
}

pub fn threads() -> usize {
    std::thread::available_parallelism().map(|n| n.get()).unwrap_or(2).min(8)
}

/// Opens the root folder (`~/user`) for the walks.
pub fn open_root(path: &[u8]) -> io::Result<RawFd> {
    let c = CString::new(path.to_vec()).map_err(|_| io::Error::from_raw_os_error(libc::EINVAL))?;
    // SAFETY: a NUL-terminated path.
    let fd = unsafe { libc::open(c.as_ptr(), libc::O_RDONLY | libc::O_DIRECTORY | libc::O_CLOEXEC) };
    if fd < 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(fd)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::ffi::OsStrExt;

    #[test]
    fn a_walk_leaves_out_hidden_names_rules_and_marked_folders() {
        let t = std::env::temp_dir().join(format!("rfi-walk-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&t);
        for d in ["a/b", "a/.hidden/x", "a/node_modules/p", "a/target/debug", "c"] {
            std::fs::create_dir_all(t.join(d)).unwrap();
        }
        for f in ["a/b/one.txt", "a/.hidden/x/two.txt", "a/node_modules/p/i.js", "a/target/CACHEDIR.TAG", "a/target/debug/o", "c/m.pyc", "c/keep.py", ".profile"] {
            std::fs::write(t.join(f), b"x").unwrap();
        }
        let rules = Rules::parse(include_str!("../rules")).unwrap();
        let fd = open_root(t.as_os_str().as_bytes()).unwrap();
        let nodes = walk(fd, b"", b"", &rules, 3, false).unwrap().unwrap();
        // SAFETY: the test's own descriptor.
        unsafe { libc::close(fd) };
        let mut names: Vec<String> = nodes.iter().skip(1).map(|n| String::from_utf8_lossy(&n.name).into_owned()).collect();
        names.sort();
        assert_eq!(names, ["a", "b", "c", "keep.py", "one.txt"]);
        for n in &nodes[1..] {
            assert!(n.parent != NONE && (n.parent as usize) < nodes.len());
        }
        let _ = std::fs::remove_dir_all(&t);
    }
}
