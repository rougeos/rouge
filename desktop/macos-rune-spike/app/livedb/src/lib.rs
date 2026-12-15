//! A small live-query layer on the pattern of specs/10-reactive-data.md, shaped for Rune's model
//! (one owned state struct, a `view` that reruns after every change).
//!
//! - One connection, in process, WAL, synchronous reads.
//! - Every write goes through `LiveDb::write` / `LiveDb::transaction`, which name the tables they
//!   touch; tables are marked changed only when rows changed and only after commit.
//! - A `LiveQuery<R>` declares its tables. `LiveDb::refresh` re-runs the queries whose tables
//!   changed. Re-read rows that are equal to the stored ones keep their `Rc` (identity), and a
//!   result whose rows all kept identity keeps the list's `Rc` too, so a view can skip work with
//!   `Rc::ptr_eq` (used as the `memo` version in the app).
//! - Writes from other processes: an inotify thread watches the database files and wakes the UI;
//!   `PRAGMA data_version` tells whether another connection committed. Which tables changed is
//!   not known then, so every query re-runs (rows still keep identity).
//!
//! Not done here (the spec asks, the spike skipped): a shared row map across queries keyed by
//! table and primary key (each query keeps its own), cascades, typed query builders, migrations.

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::rc::Rc;

pub use rusqlite;
use rusqlite::{Connection, ToSql};

pub struct LiveDb {
    conn: Connection,
    path: PathBuf,
    dirty: RefCell<HashSet<&'static str>>,
    all_dirty: Cell<bool>,
    data_version: Cell<i64>,
    in_tx: Cell<bool>,
    tx_tables: RefCell<HashSet<&'static str>>,
}

impl LiveDb {
    pub fn open(path: impl AsRef<Path>) -> rusqlite::Result<Self> {
        let conn = Connection::open(path.as_ref())?;
        conn.pragma_update(None, "journal_mode", "WAL")?;
        conn.pragma_update(None, "synchronous", "NORMAL")?;
        conn.busy_timeout(std::time::Duration::from_secs(2))?;
        let dv = conn.query_row("PRAGMA data_version", [], |r| r.get(0))?;
        Ok(Self {
            conn,
            path: path.as_ref().to_path_buf(),
            dirty: RefCell::default(),
            all_dirty: Cell::new(false),
            data_version: Cell::new(dv),
            in_tx: Cell::new(false),
            tx_tables: RefCell::default(),
        })
    }

    pub fn path(&self) -> &Path { &self.path }

    /// Direct read access (synchronous, in the UI thread).
    pub fn conn(&self) -> &Connection { &self.conn }

    /// One write. `tables` are the tables it touches; they are published when rows changed.
    pub fn write(&self, sql: &str, params: &[&dyn ToSql], tables: &[&'static str]) -> rusqlite::Result<usize> {
        let n = self.conn.execute(sql, params)?;
        if n > 0 {
            if self.in_tx.get() {
                self.tx_tables.borrow_mut().extend(tables);
            } else {
                self.dirty.borrow_mut().extend(tables);
            }
        }
        Ok(n)
    }

    /// A transaction: changed tables are published once, after commit; a rollback publishes nothing.
    pub fn transaction<T>(&self, f: impl FnOnce(&Self) -> rusqlite::Result<T>) -> rusqlite::Result<T> {
        self.conn.execute_batch("BEGIN IMMEDIATE")?;
        self.in_tx.set(true);
        let r = f(self);
        self.in_tx.set(false);
        let tables: Vec<_> = self.tx_tables.borrow_mut().drain().collect();
        match r {
            Ok(v) => {
                self.conn.execute_batch("COMMIT")?;
                self.dirty.borrow_mut().extend(tables);
                Ok(v)
            }
            Err(e) => {
                let _ = self.conn.execute_batch("ROLLBACK");
                Err(e)
            }
        }
    }

    /// Whether another connection has committed since we last looked; if so, every query is stale.
    pub fn check_external(&self) -> bool {
        let dv: i64 = self.conn.query_row("PRAGMA data_version", [], |r| r.get(0)).unwrap_or(0);
        if dv != self.data_version.get() {
            self.data_version.set(dv);
            self.all_dirty.set(true);
            true
        } else {
            false
        }
    }

    /// Takes the set of changed tables (None = nothing changed; `all` = unknown tables changed).
    pub fn take_changes(&self) -> Option<Changes> {
        let all = self.all_dirty.replace(false);
        let tables: HashSet<_> = self.dirty.borrow_mut().drain().collect();
        if !all && tables.is_empty() { None } else { Some(Changes { all, tables }) }
    }

    /// Watch the database files from a thread; `wake` is called after each change on disk
    /// (including our own commits, which `check_external` then ignores).
    #[cfg(target_os = "macos")]
    pub fn watch(&self, wake: impl Fn() + Send + 'static) {
        // macOS port: no inotify. A kqueue thread watches the database file and its -wal file
        // for writes; it blocks in kevent, so it costs no wake-ups while nothing is written.
        let path = self.path.clone();
        std::thread::Builder::new().name("livedb-watch".into()).spawn(move || unsafe {
            let kq = libc::kqueue();
            if kq < 0 { return }
            let wal = PathBuf::from(format!("{}-wal", path.display()));
            let mut fds = Vec::new();
            for p in [&path, &wal] {
                let Ok(c) = std::ffi::CString::new(p.as_os_str().as_encoded_bytes()) else { continue };
                let fd = libc::open(c.as_ptr(), libc::O_EVTONLY);
                if fd < 0 { continue }
                let ev = libc::kevent { ident: fd as usize, filter: libc::EVFILT_VNODE,
                    flags: libc::EV_ADD | libc::EV_CLEAR, fflags: libc::NOTE_WRITE | libc::NOTE_EXTEND,
                    data: 0, udata: std::ptr::null_mut() };
                libc::kevent(kq, &ev, 1, std::ptr::null_mut(), 0, std::ptr::null());
                fds.push(fd);
            }
            let mut out: [libc::kevent; 4] = std::mem::zeroed();
            loop {
                let n = libc::kevent(kq, std::ptr::null(), 0, out.as_mut_ptr(), 4, std::ptr::null());
                if n < 0 { return }
                if n > 0 { wake() }
            }
        }).expect("watch thread");
    }

    #[cfg(not(target_os = "macos"))]
    pub fn watch(&self, wake: impl Fn() + Send + 'static) {
        let path = self.path.clone();
        std::thread::Builder::new().name("livedb-watch".into()).spawn(move || {
            use inotify::{Inotify, WatchMask};
            let Ok(mut ino) = Inotify::init() else { return };
            let dir = match path.parent() { Some(p) if !p.as_os_str().is_empty() => p.to_path_buf(), _ => PathBuf::from(".") };
            let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            if ino.watches().add(&dir, WatchMask::MODIFY | WatchMask::CLOSE_WRITE).is_err() { return }
            let mut buf = [0u8; 4096];
            loop {
                let Ok(events) = ino.read_events_blocking(&mut buf) else { return };
                let hit = events.into_iter().any(|e| e.name.is_some_and(|n| n.to_string_lossy().starts_with(&name)));
                if hit { wake() }
            }
        }).expect("watch thread");
    }
}

pub struct Changes {
    pub all: bool,
    pub tables: HashSet<&'static str>,
}

impl Changes {
    pub fn touches(&self, tables: &[&'static str]) -> bool {
        self.all || tables.iter().any(|t| self.tables.contains(t))
    }
}

/// A row type read from a query.
pub trait Row: PartialEq + Sized {
    fn id(&self) -> i64;
    fn from_row(r: &rusqlite::Row) -> rusqlite::Result<Self>;
}

/// A query with declared tables, its current rows and their identities.
pub struct LiveQuery<R: Row> {
    sql: String,
    params: Vec<rusqlite::types::Value>,
    tables: &'static [&'static str],
    rows: Rc<Vec<Rc<R>>>,
    by_id: HashMap<i64, Rc<R>>,
    /// Bumped whenever `rows` gets a new identity; usable as a `memo` version.
    pub revision: u64,
}

impl<R: Row> LiveQuery<R> {
    pub fn new(sql: impl Into<String>, params: Vec<rusqlite::types::Value>, tables: &'static [&'static str]) -> Self {
        Self { sql: sql.into(), params, tables, rows: Rc::new(Vec::new()), by_id: HashMap::new(), revision: 0 }
    }

    pub fn rows(&self) -> &Rc<Vec<Rc<R>>> { &self.rows }

    /// Change the query (filter, ordering); it re-runs on the next `run`.
    pub fn set(&mut self, sql: impl Into<String>, params: Vec<rusqlite::types::Value>) {
        self.sql = sql.into();
        self.params = params;
    }

    /// Re-runs if `changes` touch this query's tables. Returns whether the result changed identity.
    pub fn refresh(&mut self, db: &LiveDb, changes: &Changes) -> bool {
        if !changes.touches(self.tables) { return false }
        self.run(db)
    }

    /// Runs the query now, keeping the identity of rows that did not change.
    pub fn run(&mut self, db: &LiveDb) -> bool {
        let mut stmt = match db.conn.prepare_cached(&self.sql) { Ok(s) => s, Err(e) => { eprintln!("livedb: {e}"); return false } };
        let params = rusqlite::params_from_iter(self.params.iter());
        let fresh: Vec<R> = match stmt.query_map(params, |r| R::from_row(r)).and_then(|it| it.collect()) {
            Ok(v) => v,
            Err(e) => { eprintln!("livedb: {e}"); return false }
        };
        let mut same = fresh.len() == self.rows.len();
        let mut next = Vec::with_capacity(fresh.len());
        let mut by_id = HashMap::with_capacity(fresh.len());
        for (i, row) in fresh.into_iter().enumerate() {
            let rc = match self.by_id.get(&row.id()) {
                Some(old) if **old == row => old.clone(),
                _ => Rc::new(row),
            };
            if same && !Rc::ptr_eq(&rc, &self.rows[i]) { same = false }
            by_id.insert(rc.id(), rc.clone());
            next.push(rc);
        }
        self.by_id = by_id;
        if same { return false }
        self.rows = Rc::new(next);
        self.revision += 1;
        true
    }
}
