//! Bringing the table up to date from a list of changed folders (spec 33
//! section 4.2). Three steps, so that the reading of folders never holds
//! the table against queries:
//!
//! 1. `plan` (table read): the folders it knows whose change time differs;
//! 2. `fetch` (table read, reading the disk): list each of them again, and
//!    walk each new folder found in those listings;
//! 3. `apply` (table written, memory only): replace each folder's children,
//!    moving a known folder that turned up elsewhere (one entry changes, not
//!    everything below it), and dropping what is gone.
//!
//! A folder whose path in the table no longer leads to it (an ancestor was
//! moved in the same burst) is left for the next round, once the move is
//! applied.

use crate::btrfs::Changed;
use crate::index::{Dir, Index, Node};
use crate::rules::Rules;
use crate::walk::{self, Listing};
use std::collections::{HashMap, HashSet};
use std::os::fd::RawFd;

pub struct Planned {
    pub entry: u32,
    pub ino: u64,
    pub rel: Vec<u8>,
}

pub fn plan(ix: &Index, changed: &[Changed]) -> Vec<Planned> {
    let mut out = Vec::new();
    for c in changed {
        if let Some(e) = ix.dir_entry(c.ino) {
            if ix.alive(e) && ix.dir_info(e).map(|d| d.ctime) != Some(c.ctime) {
                out.push(Planned { entry: e, ino: c.ino, rel: ix.rel_path(e) });
            }
        }
    }
    out
}

pub struct Fetched {
    entry: u32,
    listing: Listing,
    /// New folders of the listing, walked: by name; None if left out by a marker.
    walked: HashMap<Vec<u8>, Option<Vec<Node>>>,
}

/// Lists the planned folders. Returns what was read and the planned
/// folders that could not be reached by their path (left for a next round).
pub fn fetch(ix: &Index, root: RawFd, rules: &Rules, planned: Vec<Planned>, threads: usize) -> (Vec<Fetched>, Vec<u64>) {
    let mut out = Vec::new();
    let mut missed = Vec::new();
    for p in planned {
        let l = match walk::list(root, &p.rel) {
            Ok(l) if l.dir.ino == p.ino => l,
            _ => {
                missed.push(p.ino);
                continue;
            }
        };
        let mut walked = HashMap::new();
        for e in &l.entries {
            if !e.dir || rules.leaves_out(&e.name, true) || ix.dir_entry(e.ino).map(|x| ix.alive(x)).unwrap_or(false) {
                continue;
            }
            let mut rel = p.rel.clone();
            if !rel.is_empty() {
                rel.push(b'/');
            }
            rel.extend_from_slice(&e.name);
            if let Ok(w) = walk::walk(root, &rel, &e.name, rules, threads, true) {
                walked.insert(e.name.clone(), w);
            }
        }
        out.push(Fetched { entry: p.entry, listing: l, walked });
    }
    (out, missed)
}

#[derive(Default, Debug, Clone, Copy)]
pub struct Applied {
    pub folders: usize,
    pub added: usize,
    pub removed: usize,
    pub moved: usize,
}

pub fn apply(ix: &mut Index, rules: &Rules, fetched: Vec<Fetched>) -> Applied {
    let mut st = Applied::default();
    // Folders that left a listing: removed at the end unless they turned up
    // in another listing of the same round.
    let mut left: Vec<u32> = Vec::new();
    let mut seen_dirs: HashSet<u32> = HashSet::new();
    for f in fetched {
        let e = f.entry;
        if !ix.alive(e) {
            continue;
        }
        st.folders += 1;
        if e != 0 && walk::marked(rules, &f.listing) {
            ix.remove(e);
            st.removed += 1;
            continue;
        }
        ix.set_dir(e, f.listing.dir);
        let before: Vec<u32> = ix.children(e).to_vec();
        let mut by_name: HashMap<Vec<u8>, u32> = before.iter().map(|&c| (ix.raw_name(c).to_vec(), c)).collect();
        let mut keep: HashSet<u32> = HashSet::new();
        for ent in &f.listing.entries {
            if rules.leaves_out(&ent.name, ent.dir) {
                continue;
            }
            if ent.dir {
                if let Some(x) = ix.dir_entry(ent.ino).filter(|&x| ix.alive(x) && x != e) {
                    if ix.parent_of(x) != e || ix.raw_name(x) != ent.name.as_slice() {
                        // Unless it would move a folder below itself (a stale
                        // listing): then it waits for the next round.
                        if !is_below(ix, e, x) {
                            ix.move_to(x, e, &ent.name);
                            st.moved += 1;
                        }
                    }
                    keep.insert(x);
                    seen_dirs.insert(x);
                    continue;
                }
                if let Some(&x) = by_name.get(&ent.name) {
                    if ix.is_dir(x) && ix.dir_info(x).map(|d| d.ino) == Some(ent.ino) {
                        keep.insert(x);
                        continue;
                    }
                }
                match f.walked.get(&ent.name) {
                    Some(Some(nodes)) => {
                        st.added += graft(ix, e, nodes);
                    }
                    Some(None) => {} // left out by a marker
                    None => {
                        // Not walked (it appeared after the listing, or could
                        // not be read): known by its name, empty, so that a
                        // change to it later lists it.
                        ix.add(e, &ent.name, Some(Dir { ino: ent.ino, ctime: (0, 0) }));
                        st.added += 1;
                    }
                }
            } else {
                if let Some(&x) = by_name.get(&ent.name) {
                    if !ix.is_dir(x) {
                        keep.insert(x);
                        by_name.remove(&ent.name);
                        continue;
                    }
                }
                ix.add(e, &ent.name, None);
                st.added += 1;
            }
        }
        for c in before {
            if keep.contains(&c) || ix.parent_of(c) != e {
                continue;
            }
            if ix.is_dir(c) {
                left.push(c);
            } else {
                ix.remove(c);
                st.removed += 1;
            }
        }
    }
    for c in left {
        if ix.alive(c) && !seen_dirs.contains(&c) {
            ix.remove(c);
            st.removed += 1;
        }
    }
    st
}

fn is_below(ix: &Index, mut e: u32, x: u32) -> bool {
    while e != 0 && e != crate::index::NONE {
        if e == x {
            return true;
        }
        e = ix.parent_of(e);
    }
    false
}

/// Adds a walked tree (node 0 is the new folder) under `parent`.
fn graft(ix: &mut Index, parent: u32, nodes: &[Node]) -> usize {
    let mut id_of = vec![0u32; nodes.len()];
    id_of[0] = ix.add(parent, &nodes[0].name, nodes[0].dir);
    for (i, n) in nodes.iter().enumerate().skip(1) {
        id_of[i] = ix.add(id_of[n.parent as usize], &n.name, n.dir);
    }
    nodes.len()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::index::tests::names;
    use std::os::unix::ffi::OsStrExt;
    use std::path::Path;

    fn ctimes(root: &Path) -> Vec<Changed> {
        // Every folder, as the helper would report them (the tree search is
        // root-only; here the change times come from stat).
        let mut out = Vec::new();
        let mut stack = vec![root.to_path_buf()];
        while let Some(d) = stack.pop() {
            use std::os::unix::fs::MetadataExt;
            let m = std::fs::metadata(&d).unwrap();
            out.push(Changed { ino: m.ino(), transid: 1, ctime: (m.ctime(), m.ctime_nsec() as u32) });
            for e in std::fs::read_dir(&d).unwrap() {
                let e = e.unwrap();
                if e.file_type().unwrap().is_dir() {
                    stack.push(e.path());
                }
            }
        }
        out
    }

    fn catch_up(ix: &mut Index, fd: RawFd, rules: &Rules, root: &Path) {
        for _ in 0..3 {
            let p = plan(ix, &ctimes(root));
            if p.is_empty() {
                break;
            }
            let (f, _) = fetch(ix, fd, rules, p, 2);
            apply(ix, rules, f);
        }
    }

    fn fresh(fd: RawFd, rules: &Rules) -> Vec<String> {
        let nodes = walk::walk(fd, b"", b"", rules, 2, false).unwrap().unwrap();
        let ix = Index::build(b"/r".to_vec(), &nodes, HashMap::new(), false);
        all(&ix)
    }

    fn all(ix: &Index) -> Vec<String> {
        let mut v: Vec<String> = (1..ix.slots() as u32).filter(|&i| ix.alive(i)).map(|i| String::from_utf8_lossy(&ix.rel_path(i)).into_owned()).collect();
        v.sort();
        v
    }

    #[test]
    fn a_catch_up_gives_the_same_table_as_a_fresh_walk() {
        let t = std::env::temp_dir().join(format!("rfi-follow-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&t);
        for d in ["Docs/old", "Docs/keep", "Pics/2024", "Move/inner/deep", "gone/sub"] {
            std::fs::create_dir_all(t.join(d)).unwrap();
        }
        for f in ["Docs/old/a.txt", "Docs/keep/b.txt", "Pics/2024/c.jpg", "Move/inner/deep/d.txt", "gone/sub/e.txt", "top.txt"] {
            std::fs::write(t.join(f), b"x").unwrap();
        }
        let rules = Rules::parse(include_str!("../rules")).unwrap();
        let fd = walk::open_root(t.as_os_str().as_bytes()).unwrap();
        let nodes = walk::walk(fd, b"", b"", &rules, 2, false).unwrap().unwrap();
        let mut ix = Index::build(b"/r".to_vec(), &nodes, HashMap::new(), false);
        std::thread::sleep(std::time::Duration::from_millis(20));
        // The burst: new files and folders, deletions, renames, a folder
        // moved (with a change inside it), one left out by a marker, a
        // hidden one, a file replaced by a folder of the same name.
        std::fs::write(t.join("Docs/keep/new report.pdf"), b"x").unwrap();
        std::fs::create_dir_all(t.join("Docs/fresh/a/b")).unwrap();
        std::fs::write(t.join("Docs/fresh/a/b/f.txt"), b"x").unwrap();
        std::fs::remove_file(t.join("Docs/old/a.txt")).unwrap();
        std::fs::rename(t.join("Pics/2024/c.jpg"), t.join("Pics/2024/renamed.jpg")).unwrap();
        std::fs::rename(t.join("Move"), t.join("Pics/Moved")).unwrap();
        std::fs::write(t.join("Pics/Moved/inner/deep/later.txt"), b"x").unwrap();
        std::fs::remove_dir_all(t.join("gone")).unwrap();
        std::fs::create_dir_all(t.join("Docs/keep/target/debug")).unwrap();
        std::fs::write(t.join("Docs/keep/target/CACHEDIR.TAG"), b"x").unwrap();
        std::fs::create_dir_all(t.join("Docs/.hidden")).unwrap();
        std::fs::write(t.join("Docs/.hidden/h.txt"), b"x").unwrap();
        std::fs::remove_file(t.join("top.txt")).unwrap();
        std::fs::create_dir(t.join("top.txt")).unwrap();
        catch_up(&mut ix, fd, &rules, &t);
        let want = fresh(fd, &rules);
        assert_eq!(all(&ix), want);
        assert_eq!(names(&ix, "later"), ["Pics/Moved/inner/deep/later.txt"]);
        assert!(names(&ix, "debug").is_empty());
        assert!(names(&ix, "h.txt").is_empty());
        // Nothing changed: nothing planned.
        assert!(plan(&ix, &ctimes(&t)).is_empty());
        // SAFETY: the test's own descriptor.
        unsafe { libc::close(fd) };
        let _ = std::fs::remove_dir_all(&t);
    }
}
