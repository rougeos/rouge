//! Live SQLite queries for a GTK app, on the pattern of specs/10-reactive-data.md.
//!
//! - One connection, in process, synchronous, WAL mode, on the GTK main thread. Reads are plain
//!   function calls, so a component can read while it builds its view.
//! - Every write goes through [`Db::exec`] or [`Db::transaction`], which know the tables they
//!   touch. A write that changes no rows publishes nothing; a transaction publishes once, after
//!   commit; a rollback publishes nothing.
//! - A live query ([`Query`]) declares its tables. Equal queries (same SQL, parameters and tables)
//!   share one result and one re-run, however many places subscribe to them.
//! - Refresh is per table, re-render is per row: when tables change, every live query on them
//!   re-runs (in one read transaction). Each row is kept in a shared map keyed by table and
//!   primary key; a re-read row equal to the stored one keeps its `Rc` identity, and a result
//!   whose rows all kept their identity is not published at all.
//! - [`ListSync`] carries a result into a `gio::ListStore` of GObjects by key: unchanged rows are
//!   left alone, changed rows get their properties set (so only their bound widgets update),
//!   inserts and removals become one `splice` of the range that differs. A GTK `ListView` over
//!   that store is virtualised.
//! - Extension beyond the reference pattern: writes from other processes are detected with a
//!   `gio::FileMonitor` on the database folder (inotify, no polling, no thread) and
//!   `PRAGMA data_version`; every live query then re-runs, and identity keeping limits the
//!   update to the rows that changed.

use gtk::{gio, glib, prelude::*};
use rusqlite::{Connection, ToSql, types::Value};
use std::any::Any;
use std::cell::{Cell, RefCell};
use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::rc::{Rc, Weak};

pub use rusqlite;

/// A row type read from one table.
pub trait Row: PartialEq + 'static {
    const TABLE: &'static str;
    fn key(&self) -> i64;
    fn from_row(r: &rusqlite::Row) -> rusqlite::Result<Self>
    where
        Self: Sized;
}

/// A query result: shared rows, in order. Compared by identity with [`same`].
pub type Rows<T> = Rc<Vec<Rc<T>>>;

/// True when two results hold the same rows by identity.
pub fn same<T>(a: &Rows<T>, b: &Rows<T>) -> bool {
    Rc::ptr_eq(a, b) || (a.len() == b.len() && a.iter().zip(b.iter()).all(|(x, y)| Rc::ptr_eq(x, y)))
}

/// A query on a typed table, with its declared dependencies.
pub struct Query<T> {
    sql: String,
    params: Vec<Value>,
    tables: Vec<&'static str>,
    _t: std::marker::PhantomData<fn() -> T>,
}

impl<T: Row> Query<T> {
    /// `SELECT * FROM <table> <tail>` with parameters; depends on the row's table.
    pub fn select(tail: &str, params: Vec<Value>) -> Self {
        Query { sql: format!("SELECT * FROM {} {}", T::TABLE, tail), params, tables: vec![T::TABLE], _t: Default::default() }
    }
    /// Declare one more table this query depends on.
    pub fn also(mut self, table: &'static str) -> Self {
        self.tables.push(table);
        self
    }
    fn id(&self) -> String {
        format!("{}|{:?}|{:?}", self.sql, self.params, self.tables)
    }
}

impl<T> Clone for Query<T> {
    fn clone(&self) -> Self {
        Query { sql: self.sql.clone(), params: self.params.clone(), tables: self.tables.clone(), _t: Default::default() }
    }
}

type Listener<T> = Box<dyn Fn(&Rows<T>)>;

struct Live<T> {
    query: Query<T>,
    result: RefCell<Rows<T>>,
    listeners: RefCell<Vec<(u64, Listener<T>)>>,
}

trait AnyLive {
    fn tables(&self) -> &[&'static str];
    fn refresh(&self, db: &Inner) -> rusqlite::Result<bool>;
    fn notify(&self);
    fn remove(&self, id: u64) -> bool;
    fn as_any(&self) -> &dyn Any;
}

impl<T: Row> AnyLive for Live<T> {
    fn tables(&self) -> &[&'static str] {
        &self.query.tables
    }
    fn refresh(&self, db: &Inner) -> rusqlite::Result<bool> {
        let new = db.run(&self.query)?;
        let changed = !same(&self.result.borrow(), &new);
        if changed {
            *self.result.borrow_mut() = new;
        }
        Ok(changed)
    }
    fn notify(&self) {
        let r = self.result.borrow().clone();
        for (_, l) in self.listeners.borrow().iter() {
            l(&r);
        }
    }
    fn remove(&self, id: u64) -> bool {
        let mut l = self.listeners.borrow_mut();
        l.retain(|(i, _)| *i != id);
        l.is_empty()
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// Counters, for tests and benchmarks.
#[derive(Default, Debug, Clone, Copy)]
pub struct Stats {
    pub publishes: u64,
    pub query_runs: u64,
    pub results_changed: u64,
    pub external_changes: u64,
}

struct Inner {
    conn: Connection,
    path: PathBuf,
    live: RefCell<HashMap<String, Rc<dyn AnyLive>>>,
    rows: RefCell<HashMap<(&'static str, i64), Box<dyn WeakRow>>>,
    pending: RefCell<Option<BTreeSet<&'static str>>>,
    data_version: Cell<i64>,
    next_id: Cell<u64>,
    stats: Cell<Stats>,
    monitor: RefCell<Option<gio::FileMonitor>>,
    scheduled: Cell<bool>,
}

impl Inner {
    fn run<T: Row>(&self, q: &Query<T>) -> rusqlite::Result<Rows<T>> {
        let mut s = self.stats.get();
        s.query_runs += 1;
        self.stats.set(s);
        let mut stmt = self.conn.prepare_cached(&q.sql)?;
        let params: Vec<&dyn ToSql> = q.params.iter().map(|v| v as &dyn ToSql).collect();
        let mut out = Vec::new();
        let mut map = self.rows.borrow_mut();
        let mut rows = stmt.query(params.as_slice())?;
        while let Some(r) = rows.next()? {
            let row = T::from_row(r)?;
            let k = (T::TABLE, row.key());
            // Keep the identity of a row that did not change.
            let kept = map
                .get(&k)
                .and_then(|b| b.as_any().downcast_ref::<Weak<T>>())
                .and_then(|w| w.upgrade())
                .filter(|old| **old == row);
            let rc = match kept {
                Some(old) => old,
                None => {
                    let rc = Rc::new(row);
                    map.insert(k, Box::new(Rc::downgrade(&rc)));
                    rc
                }
            };
            out.push(rc);
        }
        Ok(Rc::new(out))
    }
}

trait WeakRow {
    fn alive(&self) -> bool;
    fn as_any(&self) -> &dyn Any;
}

impl<T: 'static> WeakRow for Weak<T> {
    fn alive(&self) -> bool {
        self.strong_count() > 0
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// The app's one database connection. Cheap to clone.
#[derive(Clone)]
pub struct Db(Rc<Inner>);

/// Keeps a live query subscribed; dropping it unsubscribes.
pub struct Subscription {
    db: Weak<Inner>,
    key: String,
    id: u64,
}

impl Drop for Subscription {
    fn drop(&mut self) {
        if let Some(db) = self.db.upgrade() {
            let empty = db.live.borrow().get(&self.key).map(|l| l.remove(self.id)).unwrap_or(false);
            if empty {
                db.live.borrow_mut().remove(&self.key);
            }
        }
    }
}

impl Db {
    pub fn open(path: impl AsRef<Path>) -> rusqlite::Result<Db> {
        let path = path.as_ref().to_path_buf();
        let conn = Connection::open(&path)?;
        conn.pragma_update(None, "journal_mode", "WAL")?;
        conn.pragma_update(None, "synchronous", "NORMAL")?;
        conn.pragma_update(None, "foreign_keys", "ON")?;
        conn.busy_timeout(std::time::Duration::from_secs(2))?;
        let dv: i64 = conn.query_row("PRAGMA data_version", [], |r| r.get(0))?;
        Ok(Db(Rc::new(Inner {
            conn,
            path,
            live: Default::default(),
            rows: Default::default(),
            pending: Default::default(),
            data_version: Cell::new(dv),
            next_id: Cell::new(1),
            stats: Default::default(),
            monitor: Default::default(),
            scheduled: Cell::new(false),
        })))
    }

    /// Direct access, for schema set-up. Writes made here are not published.
    pub fn conn(&self) -> &Connection {
        &self.0.conn
    }

    pub fn stats(&self) -> Stats {
        self.0.stats.get()
    }

    /// A one-off synchronous read (no subscription).
    pub fn read<T: Row>(&self, q: &Query<T>) -> Rows<T> {
        self.0.run(q).expect("query")
    }

    /// A single scalar or row read through a closure, for small reads during view building.
    pub fn read_one<R>(&self, sql: &str, params: &[&dyn ToSql], f: impl FnOnce(&rusqlite::Row) -> rusqlite::Result<R>) -> Option<R> {
        self.0.conn.query_row(sql, params, f).ok()
    }

    /// Subscribe to a live query. Returns the current result and the subscription; `on_change`
    /// runs with each new result (only when at least one row changed identity).
    pub fn live<T: Row>(&self, q: Query<T>, on_change: impl Fn(&Rows<T>) + 'static) -> (Rows<T>, Subscription) {
        let key = q.id();
        let id = self.0.next_id.get();
        self.0.next_id.set(id + 1);
        let existing = self.0.live.borrow().get(&key).cloned();
        let entry: Rc<dyn AnyLive> = match existing {
            Some(e) => e,
            None => {
                let result = self.0.run(&q).expect("query");
                let e: Rc<dyn AnyLive> = Rc::new(Live { query: q, result: RefCell::new(result), listeners: Default::default() });
                self.0.live.borrow_mut().insert(key.clone(), e.clone());
                e
            }
        };
        let live = entry.as_any().downcast_ref::<Live<T>>().expect("same query, same type");
        live.listeners.borrow_mut().push((id, Box::new(on_change)));
        let current = live.result.borrow().clone();
        (current, Subscription { db: Rc::downgrade(&self.0), key, id })
    }

    /// One write statement. `tables` are the tables it touches (and cascades into).
    pub fn exec(&self, tables: &[&'static str], sql: &str, params: &[&dyn ToSql]) -> rusqlite::Result<usize> {
        let n = self.0.conn.execute(sql, params)?;
        if n > 0 {
            self.mark(tables);
        }
        Ok(n)
    }

    /// Run writes in one transaction; publish once after commit, nothing on rollback.
    pub fn transaction<R>(&self, f: impl FnOnce(&Db) -> rusqlite::Result<R>) -> rusqlite::Result<R> {
        let outer = self.0.pending.borrow().is_none();
        if outer {
            *self.0.pending.borrow_mut() = Some(BTreeSet::new());
            self.0.conn.execute_batch("BEGIN IMMEDIATE")?;
        }
        let r = f(self);
        if !outer {
            return r;
        }
        let tables = self.0.pending.borrow_mut().take().unwrap_or_default();
        match r {
            Ok(v) => {
                self.0.conn.execute_batch("COMMIT")?;
                self.publish(&tables.into_iter().collect::<Vec<_>>());
                Ok(v)
            }
            Err(e) => {
                let _ = self.0.conn.execute_batch("ROLLBACK");
                Err(e)
            }
        }
    }

    fn mark(&self, tables: &[&'static str]) {
        let mut p = self.0.pending.borrow_mut();
        match p.as_mut() {
            Some(set) => set.extend(tables.iter().copied()),
            None => {
                drop(p);
                self.publish(tables);
            }
        }
    }

    /// Re-run every live query on these tables (all in one read transaction), then notify the
    /// listeners of those whose result changed.
    pub fn publish(&self, tables: &[&'static str]) {
        let inner = &self.0;
        let mut s = inner.stats.get();
        s.publishes += 1;
        inner.stats.set(s);
        let affected: Vec<Rc<dyn AnyLive>> = inner
            .live
            .borrow()
            .values()
            .filter(|l| l.tables().iter().any(|t| tables.contains(t)))
            .cloned()
            .collect();
        if affected.is_empty() {
            return;
        }
        let _ = inner.conn.execute_batch("BEGIN DEFERRED");
        let changed: Vec<_> = affected.into_iter().filter(|l| l.refresh(inner).unwrap_or(false)).collect();
        let _ = inner.conn.execute_batch("COMMIT");
        if let Ok(dv) = inner.conn.query_row("PRAGMA data_version", [], |r| r.get::<_, i64>(0)) {
            inner.data_version.set(dv);
        }
        let mut s = inner.stats.get();
        s.results_changed += changed.len() as u64;
        inner.stats.set(s);
        for l in changed {
            l.notify();
        }
        // Forget rows nobody holds any more.
        if inner.rows.borrow().len() > 4096 {
            inner.rows.borrow_mut().retain(|_, b| b.alive());
        }
    }

    fn all_tables(&self) -> Vec<&'static str> {
        let mut t: Vec<&'static str> = self.0.live.borrow().values().flat_map(|l| l.tables().to_vec()).collect();
        t.sort();
        t.dedup();
        t
    }

    /// Detect writes made by other processes: watch the database folder (inotify through GIO, on
    /// the main loop), and on a change compare `PRAGMA data_version`. Our own commits do not
    /// change it, so we never re-publish our own writes.
    pub fn watch_external(&self) {
        let dir = self.0.path.parent().map(Path::to_path_buf).unwrap_or_else(|| ".".into());
        let name = self.0.path.file_name().unwrap().to_string_lossy().to_string();
        let monitor = gio::File::for_path(&dir)
            .monitor_directory(gio::FileMonitorFlags::NONE, gio::Cancellable::NONE)
            .expect("monitor database folder");
        monitor.set_rate_limit(0);
        let weak = Rc::downgrade(&self.0);
        monitor.connect_changed(move |_, file, _, _ev| {
            let Some(inner) = weak.upgrade() else { return };
            let fname = file.basename().map(|p| p.to_string_lossy().to_string()).unwrap_or_default();
            if !fname.starts_with(&name) || inner.scheduled.get() {
                return;
            }
            // Coalesce a burst of file events into one check, after GTK has handled input.
            inner.scheduled.set(true);
            let weak = Rc::downgrade(&inner);
            glib::idle_add_local_once(move || {
                let Some(inner) = weak.upgrade() else { return };
                inner.scheduled.set(false);
                let dv: i64 = inner.conn.query_row("PRAGMA data_version", [], |r| r.get(0)).unwrap_or(0);
                if dv != inner.data_version.get() {
                    inner.data_version.set(dv);
                    let mut s = inner.stats.get();
                    s.external_changes += 1;
                    inner.stats.set(s);
                    let db = Db(inner);
                    let all = db.all_tables();
                    db.publish(&all);
                }
            });
        });
        *self.0.monitor.borrow_mut() = Some(monitor);
    }
}

/// Keeps a `gio::ListStore` of GObjects in step with a live result, by row key.
pub struct ListSync<T, O> {
    pub store: gio::ListStore,
    prev: RefCell<Rows<T>>,
    objs: RefCell<HashMap<i64, O>>,
    make: Box<dyn Fn(&Rc<T>) -> O>,
    update: Box<dyn Fn(&O, &Rc<T>)>,
}

impl<T: Row, O: IsA<glib::Object> + Clone> ListSync<T, O> {
    pub fn new(make: impl Fn(&Rc<T>) -> O + 'static, update: impl Fn(&O, &Rc<T>) + 'static) -> Rc<Self> {
        Rc::new(ListSync {
            store: gio::ListStore::new::<O>(),
            prev: RefCell::new(Rc::new(Vec::new())),
            objs: Default::default(),
            make: Box::new(make),
            update: Box::new(update),
        })
    }

    fn obj_for(&self, row: &Rc<T>, old: Option<&Rc<T>>) -> O {
        let mut objs = self.objs.borrow_mut();
        match objs.get(&row.key()) {
            Some(o) => {
                if !old.is_some_and(|old| Rc::ptr_eq(old, row)) {
                    (self.update)(o, row);
                }
                o.clone()
            }
            None => {
                let o = (self.make)(row);
                objs.insert(row.key(), o.clone());
                o
            }
        }
    }

    /// Apply a new result. Returns (rows updated in place, rows spliced).
    pub fn set(&self, new: &Rows<T>) -> (usize, usize) {
        let prev = self.prev.borrow().clone();
        if same(&prev, new) {
            return (0, 0);
        }
        let n = prev.len().min(new.len());
        let mut start = 0;
        while start < n && prev[start].key() == new[start].key() {
            start += 1;
        }
        let mut end = 0;
        while end < n - start && prev[prev.len() - 1 - end].key() == new[new.len() - 1 - end].key() {
            end += 1;
        }
        let mut updated = 0;
        // Same key at the same place: update the object in place if the row changed.
        for i in (0..start).chain(new.len() - end..new.len()) {
            let j = if i < start { i } else { i + prev.len() - new.len() };
            if !Rc::ptr_eq(&prev[j], &new[i]) {
                (self.update)(&self.objs.borrow()[&new[i].key()], &new[i]);
                updated += 1;
            }
        }
        // The range that differs by key: one splice, reusing objects by key.
        let removed = prev.len() - start - end;
        let prev_by_key: HashMap<i64, &Rc<T>> = prev[start..prev.len() - end].iter().map(|r| (r.key(), r)).collect();
        let added: Vec<O> = new[start..new.len() - end].iter().map(|r| self.obj_for(r, prev_by_key.get(&r.key()).copied())).collect();
        if removed > 0 || !added.is_empty() {
            self.store.splice(start as u32, removed as u32, &added);
            let keep: std::collections::HashSet<i64> = new.iter().map(|r| r.key()).collect();
            self.objs.borrow_mut().retain(|k, _| keep.contains(k));
        }
        *self.prev.borrow_mut() = new.clone();
        (updated, added.len().max(removed))
    }
}
