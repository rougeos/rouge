//! The user's index service (spec 33 section 5): a user unit in the
//! session's `session.slice`, started with the session.
//!
//! At start: load the saved index if it belongs to this `user` subvolume,
//! else walk `~/user` and build it; then catch up through the root helper.
//! While running: answer queries on `$XDG_RUNTIME_DIR/rouge/file-index/query`
//! (SOCK_SEQPACKET, proto.rs) and status on `.../status` (Varlink), each
//! from the desktop or a system app only (peer.rs); catch up when the
//! launcher says it is shown (Prepare). At stop: save.
//!
//! One thread, the keeper, owns every change to the table (catch-ups,
//! picks, saves); queries only read it. Disk reads of a catch-up happen
//! under the read lock, so they never hold a query back; the write lock is
//! held only to apply what was read, in memory.

use crate::btrfs;
use crate::follow;
use crate::helper;
use crate::index::{Index, Scratch};
use crate::peer::{self, Caller};
use crate::proto::{self, Reply, Request, Row};
use crate::rules::Rules;
use crate::store::{self, Label};
use crate::walk;
use std::collections::{HashMap, VecDeque};
use std::os::fd::RawFd;
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex, RwLock};
use std::time::Instant;

pub const APPS_PATH: &str = "/usr/share/rouge/file-index/clients";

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
    fd: RawFd,
}
impl Drop for Conn {
    fn drop(&mut self) {
        // SAFETY: the connection's own socket.
        unsafe { libc::close(self.fd) };
    }
}

struct Shared {
    ix: RwLock<Option<Index>>,
    status: Mutex<Status>,
    jobs: Mutex<Sender<Job>>,
    uid: u32,
    apps: Vec<String>,
}

pub struct Config {
    pub root: PathBuf,
    pub store: Option<PathBuf>,
    pub runtime: PathBuf,
    pub rules: Rules,
    pub apps: Vec<String>,
    pub helper: Vec<u8>,
}

impl Config {
    /// From the session: `~/user`, `~/config/cache/rouge/file-index` (only
    /// if it is on btrfs: never in memory or anywhere outside the folder),
    /// `$XDG_RUNTIME_DIR/rouge/file-index`.
    pub fn from_env() -> Result<Config, String> {
        let home = std::env::var_os("HOME").ok_or("HOME is not set")?;
        let home = PathBuf::from(home);
        let runtime = PathBuf::from(std::env::var_os("XDG_RUNTIME_DIR").ok_or("XDG_RUNTIME_DIR is not set")?).join("rouge/file-index");
        let rules = Rules::load(&std::env::var("ROUGE_FILE_INDEX_RULES").unwrap_or(crate::rules::DEFAULT_PATH.into()))?;
        let apps = std::fs::read_to_string(APPS_PATH)
            .map(|t| t.lines().map(|l| l.split('#').next().unwrap_or("").trim().to_string()).filter(|l| !l.is_empty()).collect())
            .unwrap_or_default();
        Ok(Config {
            root: home.join("user"),
            store: Some(home.join("config/cache/rouge/file-index")),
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

/// Whether `dir` (made if missing) is on btrfs, so inside a user's folder
/// and not in memory.
fn store_usable(dir: &PathBuf) -> bool {
    use std::os::unix::fs::DirBuilderExt;
    if std::fs::DirBuilder::new().recursive(true).mode(0o700).create(dir).is_err() {
        return false;
    }
    match std::fs::File::open(dir) {
        Ok(f) => {
            use std::os::fd::AsRawFd;
            btrfs::is_btrfs(f.as_raw_fd())
        }
        Err(_) => false,
    }
}

pub fn run(cfg: Config) -> Result<(), String> {
    use std::os::unix::ffi::OsStrExt;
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
    let root_fd = walk::open_root(cfg.root.as_os_str().as_bytes()).map_err(|e| format!("{}: {e}", cfg.root.display()))?;
    let store = cfg.store.clone().filter(store_usable);
    let (tx, rx) = channel();
    let shared = Arc::new(Shared { ix: RwLock::new(None), status: Mutex::new(Status::default()), jobs: Mutex::new(tx), uid, apps: cfg.apps.clone() });
    {
        let mut s = shared.status.lock().unwrap();
        s.source = "starting".into();
        if store.is_none() {
            s.error = "the store is not on btrfs: nothing is saved".into();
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
            let _ = sh.jobs.lock().unwrap().send(Job::SaveAndExit);
        });
    }
    keeper(&cfg, root_fd, store, shared, rx);
    Ok(())
}

fn label_of(root_fd: RawFd) -> Option<[u8; 16]> {
    btrfs::subvol_uuid(root_fd).ok()
}

fn keeper(cfg: &Config, root_fd: RawFd, store: Option<PathBuf>, sh: Arc<Shared>, rx: Receiver<Job>) {
    let uuid = label_of(root_fd);
    let mut gen: Option<u64> = None;
    let mut dirty = false;
    // 1. The saved index, if it is this subvolume's.
    let t = Instant::now();
    if let (Some(dir), Some(u)) = (&store, uuid) {
        match store::load(dir) {
            Ok((ix, l)) if l.uuid == u && ix.root == std::os::unix::ffi::OsStrExt::as_bytes(cfg.root.as_os_str()) => {
                gen = Some(l.generation);
                *sh.ix.write().unwrap() = Some(ix);
                let mut s = sh.status.lock().unwrap();
                s.ready = true;
                s.source = "loaded".into();
                s.load_ms = now_ms(t);
                s.generation = l.generation;
            }
            Ok(_) => sh.status.lock().unwrap().source = "saved index of another subvolume: walked".into(),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => sh.status.lock().unwrap().error = format!("saved index not used: {e}"),
        }
    }
    // 2. Otherwise a walk. The generation is read before it, so that every
    //    change the walk might miss is in a later transaction.
    if gen.is_none() {
        let g0 = btrfs::generation(root_fd).ok();
        let t = Instant::now();
        let nodes = match walk::walk(root_fd, b"", b"", &cfg.rules, walk::threads(), false) {
            Ok(Some(n)) => n,
            _ => vec![crate::index::Node { parent: crate::index::NONE, name: Vec::new(), dir: Some(Default::default()) }],
        };
        let walk_ms = now_ms(t);
        let t = Instant::now();
        let ix = Index::build(std::os::unix::ffi::OsStrExt::as_bytes(cfg.root.as_os_str()).to_vec(), &nodes, HashMap::new(), false);
        let build_ms = now_ms(t);
        drop(nodes);
        *sh.ix.write().unwrap() = Some(ix);
        {
            let mut s = sh.status.lock().unwrap();
            s.ready = true;
            if s.source == "starting" {
                s.source = "walked".into();
            }
            s.walk_ms = walk_ms;
            s.build_ms = build_ms;
            s.generation = g0.unwrap_or(0);
        }
        gen = g0;
        save(&sh, &store, uuid, gen, false);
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
                        if let Some(id) = find(ix, &rel) {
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
            let _ = proto::send(c.fd, &Reply::Prepared { seq }.encode());
        }
        if exit {
            if dirty || sh.status.lock().unwrap().source == "loaded" {
                save(&sh, &store, uuid, gen, true);
            }
            std::process::exit(0);
        }
    }
}

fn find(ix: &Index, rel: &[u8]) -> Option<u32> {
    let mut cur = 0u32;
    for part in rel.split(|&b| b == b'/') {
        cur = *ix.children(cur).iter().find(|&&c| ix.alive(c) && ix.raw_name(c) == part)?;
    }
    (cur != 0).then_some(cur)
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
        let rel = ix.rel_path(e);
        let c = std::ffi::CString::new(if rel.is_empty() { b".".to_vec() } else { rel }).unwrap_or_default();
        // SAFETY: fstatat fills the struct given; no link is followed.
        let mut st: libc::stat = unsafe { std::mem::zeroed() };
        if unsafe { libc::fstatat(root_fd, c.as_ptr(), &mut st, libc::AT_SYMLINK_NOFOLLOW) } == 0 && st.st_ino == ino {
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
    if let (Some(since), Some(_)) = (*gen, next) {
        match helper::ask_at(&cfg.helper, root_fd, since) {
            Ok(c) => {
                reported = c.len();
                changed.extend(c);
                helper_ok = true;
            }
            Err(e) => sh.status.lock().unwrap().following = format!("stats of the hot folders only: the helper: {e}"),
        }
    }
    let mut total = follow::Applied::default();
    let mut relisted = 0;
    let mut touched: Vec<u64> = Vec::new();
    for _round in 0..4 {
        let (fetched, _missed) = {
            let g = sh.ix.read().unwrap();
            let Some(ix) = g.as_ref() else { return };
            let planned = follow::plan(ix, &changed);
            if planned.is_empty() {
                break;
            }
            relisted += planned.len();
            touched.extend(planned.iter().map(|p| p.ino));
            follow::fetch(ix, root_fd, &cfg.rules, planned, 2)
        };
        let mut g = sh.ix.write().unwrap();
        let Some(ix) = g.as_mut() else { return };
        let a = follow::apply(ix, &cfg.rules, fetched);
        total.added += a.added;
        total.removed += a.removed;
        total.moved += a.moved;
        total.folders += a.folders;
        if a.folders == 0 {
            break;
        }
    }
    if total.folders > 0 {
        *dirty = true;
    }
    // The most recently changed folders first.
    touched.truncate(HOT);
    hot.retain(|x| !touched.contains(x));
    touched.extend(hot.iter().copied());
    touched.truncate(HOT);
    *hot = touched;
    if helper_ok {
        *gen = next;
    }
    let mut s = sh.status.lock().unwrap();
    s.catchups += 1;
    s.generation = gen.unwrap_or(0);
    s.last_catchup_ms = now_ms(t);
    if helper_ok {
        s.following = "catch-up through the root helper, and stats of the hot folders".into();
    }
    s.last_catchup = format!(
        "{} folders changed by stat, {reported} reported by the helper, {relisted} listed again, {} added, {} removed, {} moved",
        from_stats, total.added, total.removed, total.moved
    );
}

/// After a large catch-up, a fresh build (and a save) once the added
/// entries' plain lists or the removed entries grow past a quarter.
fn needs_rebuild(sh: &Shared) -> bool {
    let g = sh.ix.read().unwrap();
    g.as_ref().map(|ix| ix.overlay_len() > ix.list_len() / 4 || ix.slots() > (ix.len() + 1) * 5 / 4).unwrap_or(false)
}

/// Saves a freshly built copy of the table (removed entries dropped, added
/// ones numbered in place). With `exiting`, the copy is not kept.
fn save(sh: &Shared, store: &Option<PathBuf>, uuid: Option<[u8; 16]>, gen: Option<u64>, exiting: bool) {
    let (Some(dir), Some(uuid), Some(generation)) = (store, uuid, gen) else { return };
    let t = Instant::now();
    let rebuilt = {
        let g = sh.ix.read().unwrap();
        let Some(ix) = g.as_ref() else { return };
        if ix.overlay_len() == 0 && ix.slots() == ix.len() + 1 {
            None
        } else {
            Some(Index::build(ix.root.clone(), &ix.nodes(), ix.picks.clone(), false))
        }
    };
    let res = match &rebuilt {
        Some(ix) => store::save(dir, ix, &Label { uuid, generation }),
        None => store::save(dir, sh.ix.read().unwrap().as_ref().unwrap(), &Label { uuid, generation }),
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

fn accept_loop(listen: RawFd, sh: Arc<Shared>, status: bool) {
    loop {
        // SAFETY: accept on our listening socket.
        let c = unsafe { libc::accept4(listen, std::ptr::null_mut(), std::ptr::null_mut(), libc::SOCK_CLOEXEC) };
        if c < 0 {
            continue;
        }
        let conn = Arc::new(Conn { fd: c });
        let who = peer::cred(c).map_err(|e| e.to_string()).and_then(|cr| peer::caller(&cr, sh.uid, &sh.apps));
        match who {
            Ok(w) => {
                let sh = sh.clone();
                std::thread::spawn(move || if status { varlink(conn, sh) } else { queries(conn, sh, w) });
            }
            Err(e) => {
                // Refused: a sandboxed app, another user, an environment.
                eprintln!("rouge-file-index: refused a connection: {e}");
                if !status {
                    let _ = proto::send(c, &Reply::Error { seq: 0, code: 1, message: "refused".into() }.encode());
                    // Read what the peer sent before closing (for a second at
                    // most), so that it reads the refusal and not a reset.
                    std::thread::spawn(move || {
                        let tv = libc::timeval { tv_sec: 1, tv_usec: 0 };
                        // SAFETY: a receive timeout on the connection's own socket.
                        unsafe { libc::setsockopt(conn.fd, libc::SOL_SOCKET, libc::SO_RCVTIMEO, (&tv as *const libc::timeval).cast(), std::mem::size_of::<libc::timeval>() as _) };
                        let mut b = [0u8; 2048];
                        while let Ok(Some(_)) = proto::recv(conn.fd, &mut b, false) {}
                    });
                }
            }
        }
    }
}

fn queries(c: Arc<Conn>, sh: Arc<Shared>, _who: Caller) {
    let mut buf = vec![0u8; 2048];
    let mut scratch = Scratch::default();
    let mut kept: VecDeque<(u32, Vec<(Vec<u8>, Vec<u8>)>)> = VecDeque::new();
    loop {
        let mut reqs = Vec::new();
        match proto::recv(c.fd, &mut buf, false) {
            Ok(Some(n)) => reqs.push(Request::decode(&buf[..n])),
            _ => return,
        }
        while let Ok(Some(n)) = proto::recv(c.fd, &mut buf, true) {
            reqs.push(Request::decode(&buf[..n]));
        }
        // Only the last query of what has arrived is run.
        let last_query = reqs.iter().rposition(|r| matches!(r, Ok(Request::Query { .. })));
        for (i, r) in reqs.into_iter().enumerate() {
            let reply = match r {
                Err((seq, message)) => Some(Reply::Error { seq, code: 2, message }),
                Ok(Request::Query { seq, limit, text }) => {
                    if Some(i) != last_query {
                        continue;
                    }
                    Some(answer(&sh, &mut scratch, &mut kept, seq, limit, &text))
                }
                Ok(Request::Open { seq, row }) => Some(match kept.iter().find(|k| k.0 == seq).and_then(|k| k.1.get(row as usize)) {
                    Some((path, rel)) => {
                        let _ = sh.jobs.lock().unwrap().send(Job::Pick(rel.clone()));
                        Reply::Opened { seq, row, path: path.clone() }
                    }
                    None => Reply::Gone { seq, row },
                }),
                Ok(Request::Prepare { seq }) => {
                    let _ = sh.jobs.lock().unwrap().send(Job::CatchUp(Some((c.clone(), seq))));
                    None
                }
            };
            if let Some(r) = reply {
                if proto::send(c.fd, &r.encode()).is_err() {
                    return;
                }
            }
        }
    }
}

fn answer(sh: &Shared, scratch: &mut Scratch, kept: &mut VecDeque<(u32, Vec<(Vec<u8>, Vec<u8>)>)>, seq: u32, limit: u16, text: &str) -> Reply {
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
        rows.push(Row { kind: h.kind as u8, dir: ix.is_dir(h.id), path: path.clone() });
        keep.push((path, rel));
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
        "memory_bytes": memory, "plain_list_entries": overlay, "saved_bytes": s.saved_bytes,
        "save_ms": s.save_ms, "error": s.error,
    })
}

fn varlink(c: Arc<Conn>, sh: Arc<Shared>) {
    let mut msg = Vec::new();
    let mut buf = [0u8; 4096];
    loop {
        // SAFETY: reads into buf.
        let n = unsafe { libc::read(c.fd, buf.as_mut_ptr().cast(), buf.len()) };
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
                "org.rouge.FileIndex.Status" => serde_json::json!({ "parameters": status_json(&sh) }),
                "org.varlink.service.GetInfo" => serde_json::json!({ "parameters": {
                    "vendor": "Rouge", "product": "rouge-file-index", "version": env!("CARGO_PKG_VERSION"),
                    "url": "", "interfaces": ["org.varlink.service", VARLINK_INTERFACE] } }),
                _ => serde_json::json!({ "error": "org.varlink.service.MethodNotFound", "parameters": { "method": method } }),
            };
            let mut out = serde_json::to_vec(&reply).unwrap_or_default();
            out.push(0);
            // SAFETY: writes out.
            if unsafe { libc::write(c.fd, out.as_ptr().cast(), out.len()) } != out.len() as isize {
                return;
            }
        }
    }
}
