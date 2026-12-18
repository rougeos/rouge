//! Bringing the table up to date from a list of changed folders (spec 33
//! section 4.1). In rounds of three steps, so that reading folders never
//! holds the table against queries:
//!
//! 1. `plan` (table read): the folders it knows whose change time differs;
//! 2. `fetch` (table read, reading the disk): list each of them again, and
//!    walk each new folder found in those listings;
//! 3. apply (table written, memory only, in slices of a few milliseconds
//!    so that a query never waits long): replace each folder's children,
//!    moving a known folder that turned up elsewhere (one entry changes, not
//!    everything below it), and dropping what is gone.
//!
//! A folder whose path in the table no longer leads to it (an ancestor was
//! moved in the same burst) is left for the next round, once the move is
//! applied. A catch-up that cannot finish (a folder never reached, a folder
//! that could not be read for a reason other than itself) says so, and the
//! caller then keeps its old generation and walks afresh (spec 33 section
//! 4.1): it is never taken for a finished one.

use crate::btrfs::Changed;
use crate::index::{Dir, Index, Node};
use crate::rules::Rules;
use crate::walk::{self, Failure, Listing};
use std::collections::{HashMap, HashSet, VecDeque};
use std::os::fd::RawFd;
use std::sync::RwLock;
use std::time::{Duration, Instant};

pub struct Planned {
    pub entry: u32,
    pub ino: u64,
    pub ctime: (i64, u32),
    pub rel: Vec<u8>,
}

/// The known folders among `changed` whose change time differs, except
/// those already brought up to date in this catch-up (`done`).
pub fn plan(ix: &Index, changed: &[Changed], done: &HashSet<u64>) -> Vec<Planned> {
    let mut out = Vec::new();
    for c in changed {
        if done.contains(&c.ino) {
            continue;
        }
        if let Some(e) = ix.dir_entry(c.ino) {
            if ix.alive(e) && ix.dir_info(e).map(|d| d.ctime) != Some(c.ctime) {
                out.push(Planned { entry: e, ino: c.ino, ctime: c.ctime, rel: ix.rel_path(e) });
            }
        }
    }
    out
}

/// What a folder of a listing is, decided while reading (the disk may be
/// asked here, never while the table is held for writing).
enum Verdict {
    /// A folder the table knows, found elsewhere: checked to be on this
    /// subvolume with that inode (a listing's inode number alone is not
    /// trusted: a nested subvolume's entry may carry another tree's number).
    Moved(u32),
    /// Walked: the nodes to add (a boundary is one node).
    Walked(Vec<Node>),
}

pub struct Fetched {
    entry: u32,
    ino: u64,
    listing: Listing,
    /// The folders of the listing that are not where the table has them.
    verdicts: HashMap<Vec<u8>, Verdict>,
}

pub struct Fetch {
    pub fetched: Vec<Fetched>,
    /// Planned folders that could not be reached by their path (for a next round).
    pub missed: Vec<u64>,
    /// Folders that could not be read for a reason that is not the folder itself.
    pub failed: Vec<String>,
}

/// Lists the planned folders, and decides what each folder in them is:
/// where the table has it already, moved there, or new (walked).
pub fn fetch(ix: &Index, root: RawFd, rules: &Rules, planned: Vec<Planned>, threads: usize) -> Fetch {
    let mut out = Fetch { fetched: Vec::new(), missed: Vec::new(), failed: Vec::new() };
    let root_dev = crate::fsx::fstat(root).map(|s| s.st_dev).unwrap_or(0);
    for p in planned {
        let l = match walk::list(root, &p.rel) {
            Ok(l) if l.dir.ino == p.ino && l.dev == root_dev => l,
            Ok(_) => {
                out.missed.push(p.ino);
                continue;
            }
            Err(e) => match walk::failure(&e) {
                Failure::Changed | Failure::Boundary => {
                    out.missed.push(p.ino);
                    continue;
                }
                // Not readable now: nothing in it can be known; it holds
                // nothing, with the change time reported, until it changes.
                Failure::Unreadable => Listing { dir: Dir { ino: p.ino, ctime: p.ctime }, dev: root_dev, entries: Vec::new() },
                Failure::Failed => {
                    out.failed.push(format!("{}: {e}", String::from_utf8_lossy(&p.rel)));
                    continue;
                }
            },
        };
        let mut verdicts = HashMap::new();
        let mut dir_fd: Option<crate::fsx::Fd> = None;
        for e in &l.entries {
            if !e.dir || rules.leaves_out(&e.name, true) {
                continue;
            }
            let known = if walk::boundary_ino(e.ino) { None } else { ix.dir_entry(e.ino).filter(|&x| ix.alive(x)) };
            if let Some(x) = known {
                if ix.parent_of(x) == p.entry && ix.raw_name(x) == e.name.as_slice() {
                    continue;
                }
                // Elsewhere in the table: a move, if it is that folder.
                if dir_fd.is_none() {
                    dir_fd = crate::fsx::open_dir(root, &p.rel).ok();
                }
                if let Some(st) = dir_fd.as_ref().and_then(|d| crate::fsx::stat_at(d.raw(), &e.name).ok()) {
                    if st.st_dev == root_dev && st.st_ino == e.ino && st.st_mode & libc::S_IFMT == libc::S_IFDIR {
                        verdicts.insert(e.name.clone(), Verdict::Moved(x));
                        continue;
                    }
                }
            }
            let mut rel = p.rel.clone();
            if !rel.is_empty() {
                rel.push(b'/');
            }
            rel.extend_from_slice(&e.name);
            match walk::walk(root, &rel, &e.name, rules, threads, true) {
                Ok(w) if w.failed.is_empty() => {
                    verdicts.insert(e.name.clone(), Verdict::Walked(w.nodes));
                }
                Ok(w) => out.failed.extend(w.failed.into_iter().map(|(p, e)| format!("{}: {e}", String::from_utf8_lossy(&p)))),
                Err(err) => match walk::failure(&err) {
                    // Gone or unreadable since the listing: added empty by apply.
                    Failure::Changed | Failure::Unreadable | Failure::Boundary => {}
                    Failure::Failed => out.failed.push(format!("{}: {err}", String::from_utf8_lossy(&rel))),
                },
            }
        }
        out.fetched.push(Fetched { entry: p.entry, ino: p.ino, listing: l, verdicts });
    }
    out
}

#[derive(Default, Debug, Clone, Copy)]
pub struct Applied {
    pub folders: usize,
    pub added: usize,
    pub removed: usize,
    pub moved: usize,
}

/// One round's changes, applied a slice at a time.
#[derive(Default)]
pub struct Applier {
    pub st: Applied,
    /// Folders that left a listing: removed at the end unless they turned
    /// up in another listing of the same round.
    left: Vec<u32>,
    seen_dirs: HashSet<u32>,
    /// Walked trees waiting to be added: (parent, nodes, entry of each node
    /// added so far).
    grafts: VecDeque<(u32, Vec<Node>, Vec<u32>)>,
    /// Folders brought up to date (their inode).
    pub done: Vec<u64>,
}

impl Applier {
    /// Applies one folder's listing.
    pub fn listing(&mut self, ix: &mut Index, rules: &Rules, f: Fetched) {
        let e = f.entry;
        if !ix.alive(e) {
            self.done.push(f.ino);
            return;
        }
        self.st.folders += 1;
        if e != 0 && walk::marked(rules, &f.listing) {
            // Left out by a marker now: kept hidden, empty, so that the
            // marker's removal shows.
            if !ix.is_hidden(e) {
                self.st.removed += ix.children(e).iter().filter(|&&c| ix.alive(c)).count();
                ix.hide(e);
            }
            ix.set_dir(e, f.listing.dir);
            self.done.push(f.ino);
            return;
        }
        if ix.is_hidden(e) {
            ix.unhide(e);
        }
        let before: Vec<u32> = ix.children(e).to_vec();
        let mut by_name: HashMap<Vec<u8>, u32> = before.iter().filter(|&&c| ix.alive(c)).map(|&c| (ix.raw_name(c).to_vec(), c)).collect();
        let mut keep: HashSet<u32> = HashSet::new();
        let mut deferred = false;
        let mut verdicts = f.verdicts;
        for ent in &f.listing.entries {
            if rules.leaves_out(&ent.name, ent.dir) {
                continue;
            }
            if ent.dir {
                match verdicts.remove(&ent.name) {
                    // Where the table has it already.
                    None => match by_name.get(&ent.name) {
                        Some(&x) if ix.is_dir(x) && (ix.dir_info(x).map(|d| d.ino) == Some(ent.ino) || ix.dir_info(x).is_some_and(|d| d.is_boundary())) => {
                            keep.insert(x);
                            self.seen_dirs.insert(x);
                        }
                        _ => {
                            // Not walked (it went or could not be read since
                            // the listing): known by its name, empty, so that
                            // a change to it later lists it.
                            let d = if walk::boundary_ino(ent.ino) { Dir::BOUNDARY } else { Dir { ino: ent.ino, ctime: (0, 0) } };
                            let d = if ix.dir_entry(d.ino).is_some_and(|x| ix.alive(x)) { Dir::BOUNDARY } else { d };
                            ix.add(e, &ent.name, Some(d));
                            self.st.added += 1;
                        }
                    },
                    Some(Verdict::Moved(x)) => {
                        if !ix.alive(x) || is_below(ix, e, x) {
                            // It would move a folder below itself (a listing
                            // older than a move), or it went: this folder
                            // waits for the next round, and the folder is
                            // not dropped meanwhile.
                            deferred = true;
                            self.seen_dirs.insert(x);
                            continue;
                        }
                        // Another entry that had this name here is not
                        // kept, and goes below.
                        ix.move_to(x, e, &ent.name);
                        self.st.moved += 1;
                        keep.insert(x);
                        self.seen_dirs.insert(x);
                    }
                    Some(Verdict::Walked(nodes)) => {
                        self.st.added += nodes.len();
                        self.grafts.push_back((e, nodes, Vec::new()));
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
                self.st.added += 1;
            }
        }
        for c in before {
            if keep.contains(&c) || ix.parent_of(c) != e || !ix.alive(c) {
                continue;
            }
            if ix.is_dir(c) && !ix.dir_info(c).is_some_and(|d| d.is_boundary()) {
                self.left.push(c);
            } else {
                ix.remove(c);
                self.st.removed += 1;
            }
        }
        if !deferred {
            ix.set_dir(e, f.listing.dir);
            self.done.push(f.ino);
        }
    }

    /// Adds up to `budget` nodes of the waiting trees; false when none wait.
    pub fn graft_some(&mut self, ix: &mut Index, budget: usize) -> bool {
        let mut left = budget;
        while left > 0 {
            let Some((parent, nodes, ids)) = self.grafts.front_mut() else { return false };
            while ids.len() < nodes.len() && left > 0 {
                let i = ids.len();
                let n = &nodes[i];
                let p = if i == 0 { *parent } else { ids[n.parent as usize] };
                let id = if ix.alive(p) { ix.add_node(p, &n.name, n.dir, n.hidden) } else { crate::index::NONE };
                ids.push(id);
                left -= 1;
                if id == crate::index::NONE {
                    // Its folder went meanwhile: the rest of the tree with it.
                    ids.resize(nodes.len(), crate::index::NONE);
                }
            }
            if ids.len() == nodes.len() {
                self.grafts.pop_front();
            }
        }
        !self.grafts.is_empty()
    }

    /// The end of a round: folders that left a listing and turned up in none.
    pub fn finish(&mut self, ix: &mut Index) {
        for c in std::mem::take(&mut self.left) {
            if ix.alive(c) && !self.seen_dirs.contains(&c) {
                ix.remove(c);
                self.st.removed += 1;
            }
        }
    }
}

/// How long the table is held for writing at a time.
const SLICE: Duration = Duration::from_millis(2);
/// The pause between two slices, so that a query waiting for the table
/// gets it (a writer that takes the lock again at once starves readers:
/// measured, a query waited 226 ms behind a burst of 100,000 changes).
pub const GAP: Duration = Duration::from_micros(500);

/// Applies fetched listings to the table under `lock`, a slice at a time.
pub fn apply_sliced(lock: &RwLock<Option<Index>>, rules: &Rules, fetched: Vec<Fetched>) -> Option<Applier> {
    let mut ap = Applier::default();
    let mut it = fetched.into_iter().peekable();
    loop {
        let mut g = lock.write().unwrap();
        let ix = g.as_mut()?;
        let t = Instant::now();
        let mut more = true;
        while t.elapsed() < SLICE {
            if let Some(f) = it.next() {
                ap.listing(ix, rules, f);
            } else if !ap.graft_some(ix, 512) {
                more = false;
                break;
            }
        }
        if !more {
            ap.finish(ix);
            return Some(ap);
        }
        drop(g);
        std::thread::sleep(GAP);
    }
}

/// What a catch-up did.
#[derive(Default, Debug)]
pub struct Outcome {
    pub applied: Applied,
    pub relisted: usize,
    pub rounds: usize,
    /// The folders it brought up to date, most recent first (inodes).
    pub touched: Vec<u64>,
    /// Why it did not finish (empty: it finished).
    pub unfinished: Vec<String>,
}

const MAX_ROUNDS: usize = 64;

/// Brings the table under `lock` up to date with `changed`. None if there
/// is no table.
pub fn catch_up(lock: &RwLock<Option<Index>>, root: RawFd, rules: &Rules, mut changed: Vec<Changed>, threads: usize) -> Option<Outcome> {
    // One record per folder: the latest change time reported.
    changed.sort_by(|a, b| a.ino.cmp(&b.ino).then(b.ctime.cmp(&a.ctime)));
    changed.dedup_by_key(|c| c.ino);
    let mut out = Outcome::default();
    let mut done: HashSet<u64> = HashSet::new();
    loop {
        if out.rounds == MAX_ROUNDS {
            out.unfinished.push(format!("not finished in {MAX_ROUNDS} rounds"));
            break;
        }
        out.rounds += 1;
        let (f, planned) = {
            let g = lock.read().unwrap();
            let ix = g.as_ref()?;
            let planned = plan(ix, &changed, &done);
            if planned.is_empty() {
                break;
            }
            let n = planned.len();
            out.touched.extend(planned.iter().map(|p| p.ino));
            (fetch(ix, root, rules, planned, threads), n)
        };
        out.relisted += planned;
        if !f.failed.is_empty() {
            out.unfinished.extend(f.failed);
            break;
        }
        let missed = f.missed.len();
        let ap = apply_sliced(lock, rules, f.fetched)?;
        out.applied.folders += ap.st.folders;
        out.applied.added += ap.st.added;
        out.applied.removed += ap.st.removed;
        out.applied.moved += ap.st.moved;
        let progress = ap.done.len();
        done.extend(ap.done);
        if progress == 0 && missed > 0 {
            out.unfinished.push(format!("{missed} folders could not be reached by their path"));
            break;
        }
    }
    out.touched.reverse();
    Some(out)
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
            let Ok(m) = std::fs::metadata(&d) else { continue };
            out.push(Changed { ino: m.ino(), transid: 1, ctime: (m.ctime(), m.ctime_nsec() as u32) });
            let Ok(rd) = std::fs::read_dir(&d) else { continue };
            for e in rd {
                let e = e.unwrap();
                if e.file_type().unwrap().is_dir() {
                    stack.push(e.path());
                }
            }
        }
        out
    }

    fn run(ix: Index, fd: RawFd, rules: &Rules, root: &Path) -> (Index, Outcome) {
        let lock = RwLock::new(Some(ix));
        let o = catch_up(&lock, fd, rules, ctimes(root), 2).unwrap();
        (lock.into_inner().unwrap().unwrap(), o)
    }

    fn fresh(fd: RawFd, rules: &Rules) -> Vec<String> {
        let w = walk::walk(fd, b"", b"", rules, 2, false).unwrap();
        let ix = Index::build(b"/r".to_vec(), &w.nodes, HashMap::new(), false);
        all(&ix)
    }

    fn all(ix: &Index) -> Vec<String> {
        let mut v: Vec<String> = (1..ix.slots() as u32).filter(|&i| ix.alive(i) && !ix.is_hidden(i)).map(|i| String::from_utf8_lossy(&ix.rel_path(i)).into_owned()).collect();
        v.sort();
        v
    }

    fn start(t: &Path, rules: &Rules) -> (crate::fsx::Fd, Index) {
        let fd = walk::open_root(t.as_os_str().as_bytes()).unwrap();
        let w = walk::walk(fd.raw(), b"", b"", rules, 2, false).unwrap();
        let ix = Index::build(b"/r".to_vec(), &w.nodes, HashMap::new(), false);
        std::thread::sleep(Duration::from_millis(20));
        (fd, ix)
    }

    #[test]
    fn a_catch_up_gives_the_same_table_as_a_fresh_walk() {
        let t = walk::tests::tmp("follow");
        for d in ["Docs/old", "Docs/keep", "Pics/2024", "Move/inner/deep", "gone/sub"] {
            std::fs::create_dir_all(t.join(d)).unwrap();
        }
        for f in ["Docs/old/a.txt", "Docs/keep/b.txt", "Pics/2024/c.jpg", "Move/inner/deep/d.txt", "gone/sub/e.txt", "top.txt"] {
            std::fs::write(t.join(f), b"x").unwrap();
        }
        let rules = Rules::parse(include_str!("../rules")).unwrap();
        let (fd, ix) = start(&t, &rules);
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
        let (ix, o) = run(ix, fd.raw(), &rules, &t);
        assert!(o.unfinished.is_empty(), "{:?}", o.unfinished);
        assert_eq!(all(&ix), fresh(fd.raw(), &rules));
        assert_eq!(names(&ix, "later"), ["Pics/Moved/inner/deep/later.txt"]);
        assert!(names(&ix, "debug").is_empty());
        assert!(names(&ix, "h.txt").is_empty());
        // Nothing changed: nothing planned.
        assert!(plan(&ix, &ctimes(&t), &HashSet::new()).is_empty());
        let _ = std::fs::remove_dir_all(&t);
    }

    #[test]
    fn a_chain_of_renamed_folders_is_followed_to_its_end() {
        // Seven nested folders, each renamed, and a file made in the
        // deepest: each round can reach one more level, so a catch-up that
        // stops after a fixed few rounds misses the deepest change.
        let t = walk::tests::tmp("chain");
        let old: Vec<String> = (0..7).map(|i| format!("old{i}")).collect();
        std::fs::create_dir_all(t.join(old.join("/"))).unwrap();
        let rules = Rules::parse(include_str!("../rules")).unwrap();
        let (fd, ix) = start(&t, &rules);
        for i in 0..7 {
            let parent: Vec<String> = (0..i).map(|j| format!("new{j}")).collect();
            let base = t.join(parent.join("/"));
            std::fs::rename(base.join(format!("old{i}")), base.join(format!("new{i}"))).unwrap();
        }
        let deepest: Vec<String> = (0..7).map(|j| format!("new{j}")).collect();
        std::fs::write(t.join(deepest.join("/")).join("bottom.txt"), b"x").unwrap();
        let (ix, o) = run(ix, fd.raw(), &rules, &t);
        assert!(o.unfinished.is_empty(), "{:?}", o.unfinished);
        assert!(o.rounds > 4, "{} rounds", o.rounds);
        assert_eq!(names(&ix, "bottom"), [format!("{}/bottom.txt", deepest.join("/"))]);
        assert_eq!(all(&ix), fresh(fd.raw(), &rules));
        let _ = std::fs::remove_dir_all(&t);
    }

    #[test]
    fn removing_a_marker_brings_the_folder_back() {
        let t = walk::tests::tmp("marker");
        std::fs::create_dir_all(t.join("proj/build/out")).unwrap();
        std::fs::write(t.join("proj/build/CACHEDIR.TAG"), b"x").unwrap();
        std::fs::write(t.join("proj/build/out/artifact.bin"), b"x").unwrap();
        let rules = Rules::parse(include_str!("../rules")).unwrap();
        let (fd, ix) = start(&t, &rules);
        assert!(names(&ix, "artifact").is_empty());
        assert!(names(&ix, "build").is_empty());
        std::fs::remove_file(t.join("proj/build/CACHEDIR.TAG")).unwrap();
        let (ix, o) = run(ix, fd.raw(), &rules, &t);
        assert!(o.unfinished.is_empty());
        assert_eq!(names(&ix, "artifact"), ["proj/build/out/artifact.bin"]);
        assert_eq!(names(&ix, "build"), ["proj/build"]);
        // And back out when the marker returns.
        std::thread::sleep(Duration::from_millis(20));
        std::fs::write(t.join("proj/build/CACHEDIR.TAG"), b"x").unwrap();
        let (ix, _) = run(ix, fd.raw(), &rules, &t);
        assert!(names(&ix, "artifact").is_empty());
        assert_eq!(all(&ix), fresh(fd.raw(), &rules));
        let _ = std::fs::remove_dir_all(&t);
    }

    #[test]
    fn a_folder_that_fails_to_read_leaves_the_catch_up_unfinished() {
        let t = walk::tests::tmp("unfin");
        std::fs::create_dir_all(t.join("a")).unwrap();
        let rules = Rules::parse(include_str!("../rules")).unwrap();
        let (fd, ix) = start(&t, &rules);
        std::fs::create_dir_all(t.join("a/flaky/x")).unwrap();
        walk::test_fail(&["flaky"], true);
        let (_, o) = run(ix, fd.raw(), &rules, &t);
        walk::test_fail(&["flaky"], false);
        assert!(!o.unfinished.is_empty());
        let _ = std::fs::remove_dir_all(&t);
    }
}
