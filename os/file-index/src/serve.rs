//! The user's index service (spec 33 section 5): a user unit in the
//! session's `session.slice`, started with the session.
//!
//! At start: load the saved index if it belongs to this `user` subvolume
//! and to no later generation than the file system's, else walk `~/user`
//! and build it; then catch up through the root helper. While running:
//! answer queries on `$XDG_RUNTIME_DIR/rouge/file-index/query`
//! (SOCK_SEQPACKET, proto.rs) and status on `.../status` (Varlink), each
//! from the desktop or a system app only (peer.rs); catch up when the
//! launcher says it is shown (Prepare). At stop: save.
//!
//! One thread, the keeper, owns every change to the table (catch-ups,
//! picks, saves); queries only read it. Disk reads of a catch-up happen
//! under the read lock, so they never hold a query back; the write lock is
//! held only to apply what was read, in memory, a slice of about 2 ms at a
//! time.
//!
//! What is saved is always complete as of its generation (spec 33 section
//! 4.1): a walk that could not read a folder is never saved and the service
//! is not ready until a walk finishes; a catch-up that did not finish keeps
//! the old generation and walks afresh.

use crate::btrfs;
use crate::follow;
use crate::fsx::{self, Fd};
use crate::helper::{self, AskError};
use crate::index::{Index, Scratch};
use crate::peer;
use crate::proto::{self, Reply, Request, Row};
use crate::rules::Rules;
use crate::store::{Label, Store};
use crate::walk;
use std::collections::{HashMap, VecDeque};
use std::os::fd::RawFd;
use std::os::unix::ffi::OsStrExt;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{sync_channel, Receiver, RecvTimeoutError, SyncSender, TrySendError};
use std::sync::{Arc, Mutex, RwLock};
use std::time::{Duration, Instant};

pub const APPS_PATH: &str = "/usr/share/rouge/file-index/clients";
const STORE_REL: &[u8] = b"config/cache/rouge/file-index";
const MAX_CONNECTIONS: usize = 32;
/// Packets read from a connection before answering what came.
const BATCH: usize = 64;

#[derive(Default, Clone)]
pub struct Status {
    pub ready: bool,
    pub source: String,
    pub following: String,
    pub generation: u64,
    pub load_ms: u64,
    pub walk_ms: u64,
    pub build_ms: u64,
    pub catchups: u64,
    pub last_catchup_ms: u64,
    pub last_catchup: String,
    /// Why the last walk or catch-up did not finish, and what was done (empty: it did).
    pub unfinished: String,
    pub saved_bytes: u64,
    pub save_ms: u64,
    pub error: String,
}

enum Job {
    CatchUp(Option<(Arc<Conn>, u32)>),
    Pick(Vec<u8>),
    SaveAndExit,
}

struct Conn {
    fd: Fd,
}

struct Shared {
    ix: RwLock<Option<Index>>,
    status: Mutex<Status>,
    jobs: SyncSender<Job>,
    uid: u32,
    apps: Vec<String>,
    root_fd: RawFd,
    conns: AtomicUsize,
}

pub struct Config {
    pub home: PathBuf,
    pub root: PathBuf,
    pub runtime: PathBuf,
    pub rules: Rules,
    pub apps: Vec<String>,
    pub helper: Vec<u8>,
}

impl Config {
    pub fn from_env() -> Result<Config, String> {
        let home = PathBuf::from(std::env::var_os("HOME").ok_or("HOME is not set")?);
        let runtime = PathBuf::from(std::env::var_os("XDG_RUNTIME_DIR").ok_or("XDG_RUNTIME_DIR is not set")?).join("rouge/file-index");
        let rules = Rules::load(&std::env::var("ROUGE_FILE_INDEX_RULES").unwrap_or(crate::rules::DEFAULT_PATH.into()))?;
        let apps = std::fs::read_to_string(APPS_PATH)
            .map(|t| t.lines().map(|l| l.split('#').next().unwrap_or("").trim().to_string()).filter(|l| !l.is_empty()).collect())
            .unwrap_or_default();
        Ok(Config {
            root: home.join("user"),
            home,
            runtime,
            rules,
            apps,
            // The helper's socket can be pointed elsewhere for a test; the
            // helper itself decides whom it answers.
            helper: std::env::var("ROUGE_FILE_CHANGES_SOCKET").unwrap_or(helper::SOCKET.into()).into_bytes(),
        })
    }
}

fn now_ms(t: Instant) -> u64 {
    t.elapsed().as_millis() as u64
}

pub fn run(cfg: Config) -> Result<(), String> {
    // SAFETY: getuid cannot fail.
    let uid = unsafe { libc::getuid() };
    // Signals go to one thread, which asks the keeper to save and stop.
    // SAFETY: a signal set of our own, blocked before any thread starts.
    let mut set: libc::sigset_t = unsafe { std::mem::zeroed() };
    unsafe {
        libc::sigemptyset(&mut set);
        libc::sigaddset(&mut set, libc::SIGTERM);
        libc::sigaddset(&mut set, libc::SIGINT);
        libc::pthread_sigmask(libc::SIG_BLOCK, &set, std::ptr::null_mut());
    }
    std::fs::create_dir_all(&cfg.runtime).map_err(|e| format!("{}: {e}", cfg.runtime.display()))?;
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(&cfg.runtime, std::fs::Permissions::from_mode(0o700)).map_err(|e| e.to_string())?;
    let root = walk::open_root(cfg.root.as_os_str().as_bytes()).map_err(|e| format!("{}: {e}", cfg.root.display()))?;
    let root_fd = root.into_raw();
    let store = Store::open(cfg.home.as_os_str().as_bytes(), STORE_REL, root_fd);
    let (tx, rx) = sync_channel(64);
    let shared = Arc::new(Shared { ix: RwLock::new(None), status: Mutex::new(Status::default()), jobs: tx, uid, apps: cfg.apps.clone(), root_fd, conns: AtomicUsize::new(0) });
    {
        let mut s = shared.status.lock().unwrap();
        s.source = "starting".into();
        if let Err(e) = &store {
            s.error = format!("nothing is saved: {e}");
        }
    }
    // The sockets first, so the desktop can connect at once (answers say
    // "not ready" until the table is there).
    let q = proto::listen(cfg.runtime.join("query").as_os_str().as_bytes(), libc::SOCK_SEQPACKET, 0o600).map_err(|e| format!("query socket: {e}"))?;
    let v = proto::listen(cfg.runtime.join("status").as_os_str().as_bytes(), libc::SOCK_STREAM, 0o600).map_err(|e| format!("status socket: {e}"))?;
    {
        let sh = shared.clone();
        std::thread::spawn(move || accept_loop(q, sh, false));
        let sh = shared.clone();
        std::thread::spawn(move || accept_loop(v, sh, true));
        let sh = shared.clone();
        std::thread::spawn(move || {
            let mut sig = 0;
            // SAFETY: waits for one of the blocked signals.
            unsafe { libc::sigwait(&set, &mut sig) };
            // Blocking: the exit must get through, even behind other jobs.
            let _ = sh.jobs.send(Job::SaveAndExit);
        });
    }
    keeper(&cfg, root_fd, store.ok(), shared, rx);
    Ok(())
}

/// Whether a saved index may be used: this subvolume's, of this folder,
/// and of no generation later than the file system's now allows (a later
/// one is another file system's, or a copy from the future: its changes
/// since are unknown). The generation the kernel gives is that of the
/// transaction running, if one is: a save can record a transaction that a
/// power cut then lost, and the next one after the restart has that same
/// number. So one more than the file system's is still ours; anything
/// beyond is refused.
pub fn usable_save(label: &Label, saved_root: &[u8], uuid: [u8; 16], root: &[u8], fs_generation: u64) -> Result<(), &'static str> {
    if label.uuid != uuid {
        return Err("saved index of another subvolume");
    }
    if saved_root != root {
        return Err("saved index of another folder");
    }
    if label.generation > fs_generation.saturating_add(1) {
        return Err("saved index from a later generation than the file system's");
    }
    Ok(())
}

/// A walk of the whole folder, built. Err if any folder could not be read
/// for a reason that is not the folder itself: such a table is incomplete
/// and is never taken for the folder's.
pub fn walk_fresh(root_fd: RawFd, root: &[u8], rules: &Rules, picks: HashMap<Vec<u8>, u32>) -> Result<(Index, Option<u64>, u64, u64), String> {
    // The generation is read before the walk, so that every change the
    // walk might miss is in a later transaction.
    let g0 = btrfs::generation(root_fd).ok();
    let t = Instant::now();
    let w = walk::walk(root_fd, b"", b"", rules, walk::threads(), false).map_err(|e| format!("~/user: {e}"))?;
    if !w.failed.is_empty() {
        let (p, e) = &w.failed[0];
        return Err(format!("{} folders could not be read (first: {}: {e})", w.failed.len(), String::from_utf8_lossy(p)));
    }
    let walk_ms = now_ms(t);
    let t = Instant::now();
    let ix = Index::build(root.to_vec(), &w.nodes, picks, false);
    Ok((ix, g0, walk_ms, now_ms(t)))
}

/// The generation after a catch-up: the one read before it only if the
/// helper answered and every change was applied.
pub fn next_generation(old: Option<u64>, next: Option<u64>, helper_ok: bool, finished: bool) -> Option<u64> {
    if helper_ok && finished {
        next
    } else {
        old
    }
}

fn keeper(cfg: &Config, root_fd: RawFd, store: Option<Store>, sh: Arc<Shared>, rx: Receiver<Job>) {
    let root = cfg.root.as_os_str().as_bytes().to_vec();
    let uuid = btrfs::subvol_uuid(root_fd).ok();
    let mut gen: Option<u64> = None;
    let mut dirty = false;
    // 1. The saved index, if it is this subvolume's.
    let t = Instant::now();
    if let (Some(st), Some(u)) = (&store, uuid) {
        match st.load() {
            Ok((ix, l)) => match usable_save(&l, &ix.root, u, &root, btrfs::generation(root_fd).unwrap_or(0)) {
                Ok(()) => {
                    gen = Some(l.generation);
                    *sh.ix.write().unwrap() = Some(ix);
                    let mut s = sh.status.lock().unwrap();
                    s.ready = true;
                    s.source = "loaded".into();
                    s.load_ms = now_ms(t);
                    s.generation = l.generation;
                }
                Err(why) => sh.status.lock().unwrap().source = format!("{why}: walked"),
            },
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => sh.status.lock().unwrap().error = format!("saved index not used: {e}"),
        }
    }
    // 2. Otherwise a walk, until one finishes; not ready meanwhile.
    let mut backoff = Duration::from_secs(1);
    while gen.is_none() && sh.ix.read().unwrap().is_none() {
        match walk_fresh(root_fd, &root, &cfg.rules, HashMap::new()) {
            Ok((ix, g0, walk_ms, build_ms)) => {
                *sh.ix.write().unwrap() = Some(ix);
                let mut s = sh.status.lock().unwrap();
                s.ready = true;
                if s.source == "starting" {
                    s.source = "walked".into();
                }
                s.unfinished.clear();
                s.walk_ms = walk_ms;
                s.build_ms = build_ms;
                s.generation = g0.unwrap_or(0);
                drop(s);
                gen = g0;
                save(&sh, &store, uuid, gen, false);
            }
            Err(e) => {
                sh.status.lock().unwrap().unfinished = format!("the walk did not finish, not ready, trying again in {} s: {e}", backoff.as_secs());
                match rx.recv_timeout(backoff) {
                    // Nothing is saved of an unfinished walk.
                    Ok(Job::SaveAndExit) | Err(RecvTimeoutError::Disconnected) => std::process::exit(0),
                    Ok(Job::CatchUp(Some((c, seq)))) => send_nowait(c.fd.raw(), &Reply::Prepared { seq }.encode()),
                    _ => {}
                }
                backoff = (backoff * 2).min(Duration::from_secs(60));
            }
        }
    }
    // 3. Following changes needs the generation (btrfs) and the helper.
    sh.status.lock().unwrap().following = if gen.is_some() && uuid.is_some() { "starting".into() } else { "stats of the hot folders only: not on btrfs".into() };
    let mut hot: Vec<u64> = Vec::new();
    catch_up(cfg, root_fd, &sh, &mut gen, &mut dirty, &mut hot);
    loop {
        let Ok(job) = rx.recv() else { return };
        let mut jobs = vec![job];
        while let Ok(j) = rx.try_recv() {
            jobs.push(j);
        }
        let mut waiting = Vec::new();
        let mut run = false;
        let mut exit = false;
        for j in jobs {
            match j {
                Job::CatchUp(w) => {
                    run = true;
                    if let Some(w) = w {
                        waiting.push(w);
                    }
                }
                Job::Pick(rel) => {
                    let mut g = sh.ix.write().unwrap();
                    if let Some(ix) = g.as_mut() {
                        if let Some(id) = ix.find_path(&rel) {
                            ix.pick(id);
                            dirty = true;
                        }
                    }
                }
                Job::SaveAndExit => exit = true,
            }
        }
        if run && !exit {
            catch_up(cfg, root_fd, &sh, &mut gen, &mut dirty, &mut hot);
            if needs_rebuild(&sh) {
                save(&sh, &store, uuid, gen, false);
            }
        }
        for (c, seq) in waiting {
            // Never waits on a client that does not read.
            send_nowait(c.fd.raw(), &Reply::Prepared { seq }.encode());
        }
        if exit {
            if dirty || sh.status.lock().unwrap().source == "loaded" {
                save(&sh, &store, uuid, gen, true);
            }
            std::process::exit(0);
        }
    }
}

fn send_nowait(fd: RawFd, p: &[u8]) {
    // SAFETY: sends p.len() bytes from p.
    unsafe { libc::send(fd, p.as_ptr().cast(), p.len(), libc::MSG_NOSIGNAL | libc::MSG_DONTWAIT) };
}

/// The folders a catch-up also checks itself, with one stat each, before
/// and besides the helper's answer: `~/user`, the folders directly in it,
/// and the folders that changed most recently. The helper's tree search
/// sees a change only once btrfs has committed it (every 30 s, or at a
/// sync); these stats see it at once, where new files usually land.
const HOT: usize = 256;

fn hot_changes(ix: &Index, root_fd: RawFd, hot: &[u64]) -> Vec<btrfs::Changed> {
    let mut inos: Vec<u64> = Vec::with_capacity(HOT + 64);
    if let Some(d) = ix.dir_info(0) {
        inos.push(d.ino);
    }
    for &c in ix.children(0) {
        if ix.alive(c) && ix.is_dir(c) {
            if let Some(d) = ix.dir_info(c) {
                inos.push(d.ino);
            }
        }
    }
    inos.extend_from_slice(hot);
    inos.sort_unstable();
    inos.dedup();
    let mut out = Vec::new();
    for ino in inos {
        let Some(e) = ix.dir_entry(ino) else { continue };
        let Ok(f) = fsx::open_dir(root_fd, &ix.rel_path(e)) else { continue };
        let Ok(st) = fsx::fstat(f.raw()) else { continue };
        if st.st_ino == ino {
            let ctime = (st.st_ctime, st.st_ctime_nsec as u32);
            if ix.dir_info(e).map(|d| d.ctime) != Some(ctime) {
                out.push(btrfs::Changed { ino, transid: 0, ctime });
            }
        }
    }
    out
}

fn catch_up(cfg: &Config, root_fd: RawFd, sh: &Shared, gen: &mut Option<u64>, dirty: &mut bool, hot: &mut Vec<u64>) {
    let t = Instant::now();
    // The generation now, before the search: whatever the search does not
    // see is in a later transaction, which the next search (from this one,
    // inclusive) covers.
    let next = btrfs::generation(root_fd).ok();
    let mut changed = {
        let g = sh.ix.read().unwrap();
        let Some(ix) = g.as_ref() else { return };
        hot_changes(ix, root_fd, hot)
    };
    let from_stats = changed.len();
    let mut helper_ok = false;
    let mut reported = 0;
    let mut why_not: Option<String> = None;
    if let (Some(since), Some(_)) = (*gen, next) {
        match helper::ask(&cfg.helper, since) {
            Ok(c) => {
                reported = c.len();
                changed.extend(c);
                helper_ok = true;
            }
            Err(AskError::OverLimit) => why_not = Some("more changes than the helper answers".into()),
            Err(e) => sh.status.lock().unwrap().following = format!("stats of the hot folders only: the helper: {e}"),
        }
    }
    let o = follow::catch_up(&sh.ix, root_fd, &cfg.rules, changed, 2).unwrap_or_default();
    if o.applied.folders > 0 {
        *dirty = true;
    }
    if why_not.is_none() && !o.unfinished.is_empty() {
        why_not = Some(o.unfinished.join("; "));
    }
    // Not finished: the old generation is kept, and the folder walked
    // afresh (outside any lock); the table is replaced only by a walk that
    // finished.
    let mut walked = String::new();
    if let Some(why) = &why_not {
        let picks = sh.ix.read().unwrap().as_ref().map(|ix| ix.picks.clone()).unwrap_or_default();
        match walk_fresh(root_fd, &cfg.root.as_os_str().as_bytes().to_vec(), &cfg.rules, picks) {
            Ok((ix, g0, walk_ms, _)) => {
                *sh.ix.write().unwrap() = Some(ix);
                *gen = g0;
                *dirty = true;
                walked = format!("the catch-up did not finish ({why}): walked afresh in {walk_ms} ms");
            }
            Err(e) => walked = format!("the catch-up did not finish ({why}), nor the walk afresh ({e}): the old generation is kept, tried again at the next catch-up"),
        }
    } else {
        *gen = next_generation(*gen, next, helper_ok, o.unfinished.is_empty());
    }
    // The most recently changed folders first.
    let mut touched = o.touched;
    touched.truncate(HOT);
    hot.retain(|x| !touched.contains(x));
    touched.extend(hot.iter().copied());
    touched.truncate(HOT);
    *hot = touched;
    let mut s = sh.status.lock().unwrap();
    s.catchups += 1;
    s.generation = gen.unwrap_or(0);
    s.last_catchup_ms = now_ms(t);
    s.unfinished = walked;
    if helper_ok {
        s.following = "catch-up through the root helper, and stats of the hot folders".into();
    }
    s.last_catchup = format!(
        "{} folders changed by stat, {reported} reported by the helper, {} listed again in {} rounds, {} added, {} removed, {} moved",
        from_stats, o.relisted, o.rounds, o.applied.added, o.applied.removed, o.applied.moved
    );
}

/// After a large catch-up, a fresh build (and a save) once the added
/// entries' plain lists or the removed entries grow past a quarter.
fn needs_rebuild(sh: &Shared) -> bool {
    let g = sh.ix.read().unwrap();
    g.as_ref().map(|ix| ix.overlay_len() > ix.list_len() / 4 || ix.slots() > (ix.len() + 1) * 5 / 4).unwrap_or(false)
}

/// Saves a freshly built copy of the table (removed entries dropped, added
/// ones numbered in place, moved folders after their parents). With
/// `exiting`, the copy is not kept.
fn save(sh: &Shared, store: &Option<Store>, uuid: Option<[u8; 16]>, gen: Option<u64>, exiting: bool) {
    let (Some(st), Some(uuid), Some(generation)) = (store, uuid, gen) else { return };
    let t = Instant::now();
    let rebuilt = {
        let g = sh.ix.read().unwrap();
        let Some(ix) = g.as_ref() else { return };
        ix.needs_build().then(|| Index::build(ix.root.clone(), &ix.nodes(), ix.picks.clone(), false))
    };
    let res = match &rebuilt {
        Some(ix) => st.save(ix, &Label { uuid, generation }),
        None => st.save(sh.ix.read().unwrap().as_ref().unwrap(), &Label { uuid, generation }),
    };
    if !exiting {
        if let Some(ix) = rebuilt {
            *sh.ix.write().unwrap() = Some(ix);
        }
    }
    let mut s = sh.status.lock().unwrap();
    match res {
        Ok(n) => {
            s.saved_bytes = n;
            s.save_ms = now_ms(t);
        }
        Err(e) => s.error = format!("save: {e}"),
    }
}

/// Reads and drops what a refused peer already sent (16 packets at most,
/// never waiting), so that it reads the refusal and not a reset.
fn drain_nowait(fd: RawFd) {
    let mut b = [0u8; 2048];
    for _ in 0..16 {
        if !matches!(proto::recv(fd, &mut b, true), Ok(Some(_))) {
            break;
        }
    }
}

fn accept_loop(listen: RawFd, sh: Arc<Shared>, status: bool) {
    loop {
        // SAFETY: accept on our listening socket.
        let c = unsafe { libc::accept4(listen, std::ptr::null_mut(), std::ptr::null_mut(), libc::SOCK_CLOEXEC) };
        if c < 0 {
            let e = std::io::Error::last_os_error().raw_os_error();
            if matches!(e, Some(libc::EMFILE) | Some(libc::ENFILE) | Some(libc::ENOBUFS) | Some(libc::ENOMEM)) {
                std::thread::sleep(Duration::from_millis(100));
            }
            continue;
        }
        let conn = Conn { fd: Fd(c) };
        let who = peer::cred(c).map_err(|e| e.to_string()).and_then(|cr| peer::caller(&cr, sh.uid, &sh.apps));
        if let Err(e) = who {
            // Refused: a sandboxed app, another user, an environment. No
            // thread, no wait: one message, then closed.
            eprintln!("rouge-file-index: refused a connection: {e}");
            if !status {
                send_nowait(c, &Reply::Error { seq: 0, code: proto::E_BAD, message: "refused".into() }.encode());
                drain_nowait(c);
            }
            continue;
        }
        if sh.conns.fetch_add(1, Ordering::AcqRel) >= MAX_CONNECTIONS {
            sh.conns.fetch_sub(1, Ordering::AcqRel);
            if !status {
                send_nowait(c, &Reply::Error { seq: 0, code: proto::E_BUSY, message: "too many connections".into() }.encode());
            }
            continue;
        }
        // A client that stops reading: a send waits 2 s at most, then the
        // connection ends.
        proto::set_timeouts(c, if status { Some(Duration::from_secs(30)) } else { None }, Some(Duration::from_secs(2)));
        let conn = Arc::new(conn);
        let sh2 = sh.clone();
        let r = std::thread::Builder::new().spawn(move || {
            if status {
                varlink(&conn, &sh2)
            } else {
                queries(conn, &sh2)
            }
            sh2.conns.fetch_sub(1, Ordering::AcqRel);
        });
        if r.is_err() {
            sh.conns.fetch_sub(1, Ordering::AcqRel);
        }
    }
}

/// A row of an answer as it was built: what Open checks before it opens.
#[derive(Clone, Debug)]
pub struct KeptRow {
    path: Vec<u8>,
    rel: Vec<u8>,
    parent_rel: Vec<u8>,
    parent_ino: u64,
    name: Vec<u8>,
    dir: bool,
}

/// Opens a kept row if it still names the same file: its folder, found by
/// its path, has the inode it had; that folder holds the name; and it is a
/// folder or not as it was. The descriptor (O_PATH) is of what was checked.
pub fn open_row(root_fd: RawFd, r: &KeptRow) -> Option<Fd> {
    let d = fsx::open_dir(root_fd, &r.parent_rel).ok()?;
    if fsx::fstat(d.raw()).ok()?.st_ino != r.parent_ino {
        return None;
    }
    let f = fsx::openat2(d.raw(), &r.name, libc::O_PATH | libc::O_NOFOLLOW, 0, libc::RESOLVE_BENEATH | fsx::NO_LINKS).ok()?;
    let st = fsx::fstat(f.raw()).ok()?;
    ((st.st_mode & libc::S_IFMT == libc::S_IFDIR) == r.dir).then_some(f)
}

fn queries(c: Arc<Conn>, sh: &Shared) {
    let fd = c.fd.raw();
    let mut buf = vec![0u8; 2048];
    let mut scratch = Scratch::default();
    let mut kept: VecDeque<(u32, Vec<KeptRow>)> = VecDeque::new();
    loop {
        let mut reqs = Vec::new();
        match proto::recv(fd, &mut buf, false) {
            Ok(Some(n)) => reqs.push(Request::decode(&buf[..n])),
            _ => return,
        }
        while reqs.len() < BATCH {
            match proto::recv(fd, &mut buf, true) {
                Ok(Some(n)) => reqs.push(Request::decode(&buf[..n])),
                _ => break,
            }
        }
        // Only the last query of what has arrived is run.
        let last_query = reqs.iter().rposition(|r| matches!(r, Ok(Request::Query { .. })));
        for (i, r) in reqs.into_iter().enumerate() {
            let mut attach = None;
            let reply = match r {
                Err((seq, message)) => Some(Reply::Error { seq, code: proto::E_BAD, message }),
                Ok(Request::Query { seq, .. }) if kept.iter().any(|k| k.0 == seq) => Some(Reply::Error { seq, code: proto::E_REUSED, message: "this number is a kept answer's".into() }),
                Ok(Request::Query { seq, limit, text }) => {
                    if Some(i) != last_query {
                        continue;
                    }
                    Some(answer(sh, &mut scratch, &mut kept, seq, limit, &text))
                }
                Ok(Request::Open { seq, row }) => Some(match kept.iter().find(|k| k.0 == seq).and_then(|k| k.1.get(row as usize)) {
                    Some(k) => match open_row(sh.root_fd, k) {
                        Some(f) => {
                            let _ = sh.jobs.try_send(Job::Pick(k.rel.clone()));
                            attach = Some(f);
                            Reply::Opened { seq, row, path: k.path.clone() }
                        }
                        None => Reply::Gone { seq, row },
                    },
                    None => Reply::Gone { seq, row },
                }),
                Ok(Request::Prepare { seq }) => match sh.jobs.try_send(Job::CatchUp(Some((c.clone(), seq)))) {
                    Ok(()) => None,
                    Err(TrySendError::Full(_)) | Err(TrySendError::Disconnected(_)) => Some(Reply::Error { seq, code: proto::E_BUSY, message: "busy".into() }),
                },
            };
            if let Some(r) = reply {
                let sent = match attach {
                    Some(f) => proto::send_fd(fd, &r.encode(), f.raw(), 0),
                    None => proto::send(fd, &r.encode()),
                };
                if sent.is_err() {
                    return;
                }
            }
        }
    }
}

fn answer(sh: &Shared, scratch: &mut Scratch, kept: &mut VecDeque<(u32, Vec<KeptRow>)>, seq: u32, limit: u16, text: &str) -> Reply {
    let t = Instant::now();
    let g = sh.ix.read().unwrap();
    let Some(ix) = g.as_ref() else {
        return Reply::Answer { seq, flags: 0, total: 0, micros: t.elapsed().as_micros() as u32, rows: Vec::new() };
    };
    let a = ix.query(text, if limit == 0 { 50 } else { limit as usize }, scratch);
    let mut rows = Vec::with_capacity(a.rows.len());
    let mut keep = Vec::with_capacity(a.rows.len());
    for h in &a.rows {
        let rel = ix.rel_path(h.id);
        let mut path = ix.root.clone();
        path.push(b'/');
        path.extend_from_slice(&rel);
        let p = ix.parent_of(h.id);
        let dir = ix.is_dir(h.id);
        rows.push(Row { kind: h.kind as u8, dir, path: path.clone() });
        keep.push(KeptRow { path, rel, parent_rel: ix.rel_path(p), parent_ino: ix.dir_info(p).map(|d| d.ino).unwrap_or(0), name: ix.raw_name(h.id).to_vec(), dir });
    }
    drop(g);
    let mut flags = proto::A_READY;
    if a.fuzzy {
        flags |= proto::A_FUZZY;
    }
    if a.cut {
        flags |= proto::A_CUT;
    }
    if a.estimate {
        flags |= proto::A_ESTIMATE;
    }
    let reply = Reply::Answer { seq, flags, total: a.total, micros: t.elapsed().as_micros() as u32, rows };
    // Keep what was sent (a cut answer keeps only the rows that fit).
    if let Reply::Answer { rows, .. } = Reply::decode(&reply.encode()).unwrap_or(Reply::Gone { seq, row: 0 }) {
        keep.truncate(rows.len());
    }
    kept.push_back((seq, keep));
    while kept.len() > proto::KEPT_ANSWERS {
        kept.pop_front();
    }
    reply
}

// ---- status, over Varlink ----

pub const VARLINK_INTERFACE: &str = "org.rouge.FileIndex";

fn status_json(sh: &Shared) -> serde_json::Value {
    let s = sh.status.lock().unwrap().clone();
    let (entries, memory, overlay) = match sh.ix.read().unwrap().as_ref() {
        Some(ix) => (ix.len(), ix.memory_bytes(), ix.overlay_len()),
        None => (0, 0, 0),
    };
    serde_json::json!({
        "ready": s.ready, "entries": entries, "source": s.source, "following": s.following,
        "generation": s.generation, "load_ms": s.load_ms, "walk_ms": s.walk_ms, "build_ms": s.build_ms,
        "catchups": s.catchups, "last_catchup_ms": s.last_catchup_ms, "last_catchup": s.last_catchup,
        "unfinished": s.unfinished,
        "memory_bytes": memory, "plain_list_entries": overlay, "saved_bytes": s.saved_bytes,
        "save_ms": s.save_ms, "error": s.error,
    })
}

fn write_all(fd: RawFd, mut b: &[u8]) -> bool {
    while !b.is_empty() {
        // SAFETY: writes from b.
        let n = unsafe { libc::send(fd, b.as_ptr().cast(), b.len(), libc::MSG_NOSIGNAL) };
        if n < 0 {
            if std::io::Error::last_os_error().raw_os_error() == Some(libc::EINTR) {
                continue;
            }
            return false;
        }
        b = &b[n as usize..];
    }
    true
}

fn varlink(c: &Conn, sh: &Shared) {
    let fd = c.fd.raw();
    let mut msg = Vec::new();
    let mut buf = [0u8; 4096];
    loop {
        // SAFETY: reads into buf.
        let n = unsafe { libc::read(fd, buf.as_mut_ptr().cast(), buf.len()) };
        if n < 0 && std::io::Error::last_os_error().raw_os_error() == Some(libc::EINTR) {
            continue;
        }
        if n <= 0 {
            return;
        }
        msg.extend_from_slice(&buf[..n as usize]);
        if msg.len() > 64 * 1024 {
            return;
        }
        while let Some(z) = msg.iter().position(|&b| b == 0) {
            let one: Vec<u8> = msg.drain(..=z).collect();
            let req: serde_json::Value = serde_json::from_slice(&one[..one.len() - 1]).unwrap_or(serde_json::Value::Null);
            let method = req.get("method").and_then(|m| m.as_str()).unwrap_or("");
            let reply = match method {
                "org.rouge.FileIndex.Status" => serde_json::json!({ "parameters": status_json(sh) }),
                "org.varlink.service.GetInfo" => serde_json::json!({ "parameters": {
                    "vendor": "Rouge", "product": "rouge-file-index", "version": env!("CARGO_PKG_VERSION"),
                    "url": "", "interfaces": ["org.varlink.service", VARLINK_INTERFACE] } }),
                _ => serde_json::json!({ "error": "org.varlink.service.MethodNotFound", "parameters": { "method": method } }),
            };
            let mut out = serde_json::to_vec(&reply).unwrap_or_default();
            out.push(0);
            if !write_all(fd, &out) {
                return;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_saved_index_from_a_later_generation_is_refused() {
        let l = |generation| Label { uuid: [1; 16], generation };
        assert_eq!(usable_save(&l(100), b"/r", [1; 16], b"/r", 100), Ok(()));
        assert_eq!(usable_save(&l(90), b"/r", [1; 16], b"/r", 100), Ok(()));
        assert_eq!(usable_save(&l(101), b"/r", [1; 16], b"/r", 100), Ok(()));
        assert!(usable_save(&l(102), b"/r", [1; 16], b"/r", 100).is_err());
        assert!(usable_save(&l(u64::MAX), b"/r", [1; 16], b"/r", 100).is_err());
        assert!(usable_save(&l(90), b"/r", [2; 16], b"/r", 100).is_err());
        assert!(usable_save(&l(90), b"/x", [1; 16], b"/r", 100).is_err());
    }

    #[test]
    fn an_unfinished_walk_is_not_a_table() {
        let t = walk::tests::tmp("serve-walk");
        std::fs::create_dir_all(t.join("a/bad/x")).unwrap();
        std::fs::write(t.join("a/bad/x/f.txt"), b"").unwrap();
        let rules = Rules::parse(include_str!("../rules")).unwrap();
        let fd = walk::open_root(t.as_os_str().as_bytes()).unwrap();
        walk::test_fail(&["bad"], true);
        let r = walk_fresh(fd.raw(), b"/r", &rules, HashMap::new());
        walk::test_fail(&["bad"], false);
        assert!(r.is_err());
        assert!(walk_fresh(fd.raw(), b"/r", &rules, HashMap::new()).is_ok());
        let _ = std::fs::remove_dir_all(&t);
    }

    #[test]
    fn the_generation_moves_only_after_a_finished_catch_up() {
        assert_eq!(next_generation(Some(5), Some(9), true, true), Some(9));
        assert_eq!(next_generation(Some(5), Some(9), true, false), Some(5));
        assert_eq!(next_generation(Some(5), Some(9), false, true), Some(5));
    }

    fn shared(root_fd: RawFd, ix: Index) -> (Arc<Shared>, Receiver<Job>) {
        let (tx, rx) = sync_channel(64);
        // SAFETY: getuid cannot fail.
        let uid = unsafe { libc::getuid() };
        (Arc::new(Shared { ix: RwLock::new(Some(ix)), status: Mutex::new(Status::default()), jobs: tx, uid, apps: Vec::new(), root_fd, conns: AtomicUsize::new(0) }), rx)
    }

    fn ask(fd: RawFd, r: Request) -> (Reply, Option<Fd>) {
        proto::send(fd, &r.encode()).unwrap();
        let mut buf = vec![0u8; proto::MAX_PACKET];
        let (n, f) = proto::recv_fd(fd, &mut buf).unwrap();
        (Reply::decode(&buf[..n]).unwrap(), f)
    }

    #[test]
    fn open_gives_what_was_on_screen_or_gone() {
        let t = walk::tests::tmp("serve-open");
        std::fs::create_dir_all(t.join("Docs")).unwrap();
        std::fs::write(t.join("Docs/plan.txt"), b"one").unwrap();
        std::fs::write(t.join("Docs/planet.txt"), b"two").unwrap();
        let rules = Rules::parse(include_str!("../rules")).unwrap();
        let root = walk::open_root(t.as_os_str().as_bytes()).unwrap();
        let (ix, ..) = walk_fresh(root.raw(), t.as_os_str().as_bytes(), &rules, HashMap::new()).unwrap();
        let (sh, _rx) = shared(root.raw(), ix);
        let mut sv = [0; 2];
        // SAFETY: a socket pair, owned by the Fds.
        assert_eq!(unsafe { libc::socketpair(libc::AF_UNIX, libc::SOCK_SEQPACKET | libc::SOCK_CLOEXEC, 0, sv.as_mut_ptr()) }, 0);
        let me = Fd(sv[1]);
        let conn = Arc::new(Conn { fd: Fd(sv[0]) });
        let sh2 = sh.clone();
        let th = std::thread::spawn(move || queries(conn, &sh2));
        let (a, _) = ask(me.raw(), Request::Query { seq: 1, limit: 10, text: "plan.txt".into() });
        let Reply::Answer { rows, .. } = a else { panic!("{a:?}") };
        assert!(rows[0].path.ends_with(b"Docs/plan.txt"));
        let (b, _) = ask(me.raw(), Request::Query { seq: 2, limit: 10, text: "planet".into() });
        assert!(matches!(b, Reply::Answer { .. }));
        // A reused number is an error, not a second answer under it.
        let (e, _) = ask(me.raw(), Request::Query { seq: 1, limit: 10, text: "x".into() });
        assert!(matches!(e, Reply::Error { code: proto::E_REUSED, .. }), "{e:?}");
        // Both answers are kept: each row of each opens what it showed.
        let (o, f) = ask(me.raw(), Request::Open { seq: 1, row: 0 });
        assert!(matches!(o, Reply::Opened { .. }), "{o:?}");
        use std::os::unix::fs::MetadataExt;
        assert_eq!(fsx::fstat(f.unwrap().raw()).unwrap().st_ino, std::fs::metadata(t.join("Docs/plan.txt")).unwrap().ino());
        let (o, f) = ask(me.raw(), Request::Open { seq: 2, row: 0 });
        assert!(matches!(o, Reply::Opened { .. }));
        assert_eq!(fsx::fstat(f.unwrap().raw()).unwrap().st_ino, std::fs::metadata(t.join("Docs/planet.txt")).unwrap().ino());
        // Another file now under the name (the old one renamed away, a
        // folder put in its place): Gone, never the other file.
        std::fs::rename(t.join("Docs/plan.txt"), t.join("Docs/old.txt")).unwrap();
        std::fs::create_dir(t.join("Docs/plan.txt")).unwrap();
        let (o, f) = ask(me.raw(), Request::Open { seq: 1, row: 0 });
        assert!(matches!(o, Reply::Gone { .. }), "{o:?}");
        assert!(f.is_none());
        // The folder itself replaced by another of the same name: Gone.
        std::fs::rename(t.join("Docs"), t.join("Docs2")).unwrap();
        std::fs::create_dir_all(t.join("Docs")).unwrap();
        std::fs::write(t.join("Docs/planet.txt"), b"impostor").unwrap();
        let (o, _) = ask(me.raw(), Request::Open { seq: 2, row: 0 });
        assert!(matches!(o, Reply::Gone { .. }), "{o:?}");
        drop(me);
        th.join().unwrap();
        let _ = std::fs::remove_dir_all(&t);
    }
}
