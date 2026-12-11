//! livedb: the smallest reactive-query layer that lets a SQLite database drive a
//! Dioxus UI directly, following the pattern in the reactive-data spec:
//!
//! - One connection, in process, synchronous, WAL mode. Reads run during render.
//! - Every write goes through [`LiveDb::transaction`] (or the one-shot helpers),
//!   which records the tables each write touched and publishes them once, after
//!   commit. A rollback, or a write that changed no rows, publishes nothing.
//! - Live queries declare their tables (the queried table plus any named with
//!   [`Query::depends_on`]). Equal queries (same SQL, parameters and tables)
//!   share one entry and one signal, reference counted across components.
//! - Refresh is per table: on publish, every live query depending on a changed
//!   table re-runs, all inside one read transaction. Rows are interned by
//!   `(table, primary key)`: a re-read row equal to the stored one keeps its
//!   `Rc`, and a result whose rows all kept identity keeps its own identity, so
//!   the signal is not written and nothing re-renders.
//! - Extension beyond the reference pattern: writes from other processes are
//!   detected with inotify on the database files, `PRAGMA data_version`, and a
//!   per-table version counter maintained by triggers, so they are also
//!   invalidated per table.

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::collections::{BTreeSet, HashMap};
use std::marker::PhantomData;
use std::ops::Deref;
use std::path::{Path, PathBuf};
use std::rc::{Rc, Weak};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use dioxus_native::prelude::*;
use futures_util::StreamExt;
pub use rusqlite;
use rusqlite::types::{ToSqlOutput, Value};
use rusqlite::{Connection, ToSql, params_from_iter};

// ---------------------------------------------------------------------------
// Schema as code
// ---------------------------------------------------------------------------

/// Column type to SQL declaration.
pub trait SqlCol {
    const DECL: &'static str;
}
impl SqlCol for i64 {
    const DECL: &'static str = "INTEGER NOT NULL DEFAULT 0";
}
impl SqlCol for f64 {
    const DECL: &'static str = "REAL NOT NULL DEFAULT 0";
}
impl SqlCol for bool {
    const DECL: &'static str = "INTEGER NOT NULL DEFAULT 0";
}
impl SqlCol for String {
    const DECL: &'static str = "TEXT NOT NULL DEFAULT ''";
}
impl SqlCol for Option<i64> {
    const DECL: &'static str = "INTEGER";
}
impl SqlCol for Option<String> {
    const DECL: &'static str = "TEXT";
}

/// A typed table. Implemented by the [`table!`] macro.
pub trait Table: Clone + PartialEq + 'static {
    const NAME: &'static str;
    /// Column names; the first is the integer primary key.
    const COLUMNS: &'static [&'static str];
    fn column_decls() -> Vec<String>;
    /// Tables a delete from this table can change through foreign-key actions.
    fn cascades_to() -> &'static [&'static str];
    fn pk(&self) -> i64;
    fn from_row(row: &rusqlite::Row) -> rusqlite::Result<Self>;
    fn values(&self) -> Vec<Value>;
}

/// Define a table: a row struct plus its [`Table`] impl. The first field is the
/// integer primary key. `=> "..."` appends a constraint to a column.
///
/// ```ignore
/// livedb::table! {
///     pub struct Task in "tasks" cascades_to ["ui_state"] {
///         id: i64,
///         title: String,
///         done: bool,
///     }
/// }
/// ```
#[macro_export]
macro_rules! table {
    (
        $(#[$m:meta])*
        $vis:vis struct $name:ident in $tbl:literal $(cascades_to [$($casc:literal),* $(,)?])? {
            $pk:ident : i64,
            $($col:ident : $ty:ty $(=> $extra:literal)?),* $(,)?
        }
    ) => {
        $(#[$m])*
        #[derive(Clone, Debug, PartialEq)]
        $vis struct $name {
            pub $pk: i64,
            $(pub $col: $ty,)*
        }
        impl $crate::Table for $name {
            const NAME: &'static str = $tbl;
            const COLUMNS: &'static [&'static str] = &[stringify!($pk) $(, stringify!($col))*];
            fn column_decls() -> Vec<String> {
                vec![
                    "INTEGER PRIMARY KEY".to_string()
                    $(, {
                        #[allow(unused_mut)]
                        let mut s = <$ty as $crate::SqlCol>::DECL.to_string();
                        $( s.push(' '); s.push_str($extra); )?
                        s
                    })*
                ]
            }
            fn cascades_to() -> &'static [&'static str] {
                &[$($($casc),*)?]
            }
            fn pk(&self) -> i64 { self.$pk }
            fn from_row(r: &$crate::rusqlite::Row) -> $crate::rusqlite::Result<Self> {
                #[allow(unused_mut, unused_variables)]
                let mut i = 0usize;
                Ok(Self {
                    $pk: r.get(0)?,
                    $($col: { i += 1; r.get(i)? },)*
                })
            }
            fn values(&self) -> Vec<$crate::rusqlite::types::Value> {
                vec![$crate::to_value(&self.$pk) $(, $crate::to_value(&self.$col))*]
            }
        }
    };
}

/// Convert anything `ToSql` to an owned SQLite value.
pub fn to_value<T: ToSql + ?Sized>(v: &T) -> Value {
    match v.to_sql().expect("value converts to SQL") {
        ToSqlOutput::Owned(v) => v,
        ToSqlOutput::Borrowed(v) => match v {
            rusqlite::types::ValueRef::Null => Value::Null,
            rusqlite::types::ValueRef::Integer(i) => Value::Integer(i),
            rusqlite::types::ValueRef::Real(f) => Value::Real(f),
            rusqlite::types::ValueRef::Text(t) => Value::Text(String::from_utf8_lossy(t).into_owned()),
            rusqlite::types::ValueRef::Blob(b) => Value::Blob(b.to_vec()),
        },
        _ => Value::Null,
    }
}

// ---------------------------------------------------------------------------
// Identity-carrying results
// ---------------------------------------------------------------------------

/// A row shared by every query that returned it. Equality is identity, so a
/// component taking a `RowRef` prop re-renders only when the row object changed,
/// which happens only when the row's data changed.
pub struct RowRef<T>(Rc<T>);

impl<T> Clone for RowRef<T> {
    fn clone(&self) -> Self {
        RowRef(self.0.clone())
    }
}
impl<T> PartialEq for RowRef<T> {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}
impl<T> Deref for RowRef<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}

/// A query result. Equality is identity: it keeps its identity when no row
/// changed.
pub struct Rows<T>(Rc<Vec<RowRef<T>>>);

impl<T> Clone for Rows<T> {
    fn clone(&self) -> Self {
        Rows(self.0.clone())
    }
}
impl<T> Default for Rows<T> {
    fn default() -> Self {
        Rows(Rc::new(Vec::new()))
    }
}
impl<T> PartialEq for Rows<T> {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}
impl<T> Deref for Rows<T> {
    type Target = [RowRef<T>];
    fn deref(&self) -> &[RowRef<T>] {
        &self.0
    }
}

/// Shared map of rows by `(table, primary key)`.
#[derive(Default)]
pub struct Interner {
    rows: HashMap<(&'static str, i64), Weak<dyn Any>>,
    inserts_since_prune: usize,
}

impl Interner {
    fn intern<T: Table>(&mut self, row: T, stats: &Stats) -> RowRef<T> {
        let key = (T::NAME, row.pk());
        if let Some(existing) = self.rows.get(&key).and_then(Weak::upgrade)
            && let Ok(existing) = existing.downcast::<T>()
            && *existing == row
        {
            stats.rows_reused.set(stats.rows_reused.get() + 1);
            return RowRef(existing);
        }
        stats.rows_new.set(stats.rows_new.get() + 1);
        let rc = Rc::new(row);
        let weak: Weak<dyn Any> = Rc::downgrade(&(rc.clone() as Rc<dyn Any>));
        self.rows.insert(key, weak);
        self.inserts_since_prune += 1;
        if self.inserts_since_prune > 4096 && self.inserts_since_prune > self.rows.len() / 2 {
            self.rows.retain(|_, w| w.strong_count() > 0);
            self.inserts_since_prune = 0;
        }
        RowRef(rc)
    }
}

// ---------------------------------------------------------------------------
// Queries
// ---------------------------------------------------------------------------

/// A live query: knows its key, its tables, and how to run itself.
pub trait LiveQuery: 'static {
    type Output: Clone + PartialEq + 'static;
    fn key(&self) -> String;
    fn tables(&self) -> Vec<&'static str>;
    /// Run the query. `prev` is the current result, so unchanged results can
    /// be returned as-is to keep their identity.
    fn run(
        &self,
        conn: &Connection,
        interner: &mut Interner,
        stats: &Stats,
        prev: Option<&Self::Output>,
    ) -> rusqlite::Result<Self::Output>;
}

/// A select over one typed table, with filters, ordering and a window.
pub struct Query<T: Table> {
    filters: Vec<String>,
    order: Option<String>,
    window: Option<(i64, i64)>,
    params: Vec<Value>,
    extra_tables: Vec<&'static str>,
    _t: PhantomData<T>,
}

impl<T: Table> Clone for Query<T> {
    fn clone(&self) -> Self {
        Query {
            filters: self.filters.clone(),
            order: self.order.clone(),
            window: self.window,
            params: self.params.clone(),
            extra_tables: self.extra_tables.clone(),
            _t: PhantomData,
        }
    }
}

impl<T: Table> Query<T> {
    pub fn all() -> Self {
        Query {
            filters: Vec::new(),
            order: None,
            window: None,
            params: Vec::new(),
            extra_tables: Vec::new(),
            _t: PhantomData,
        }
    }
    /// Add a `WHERE` clause (ANDed with the others), with `?` placeholders.
    pub fn filter(mut self, clause: &str, params: impl IntoIterator<Item = Value>) -> Self {
        self.filters.push(format!("({clause})"));
        self.params.extend(params);
        self
    }
    pub fn order_by(mut self, order: &str) -> Self {
        self.order = Some(order.to_string());
        self
    }
    /// `LIMIT limit OFFSET offset`.
    pub fn window(mut self, offset: i64, limit: i64) -> Self {
        self.window = Some((offset, limit));
        self
    }
    /// Declare an extra table this query depends on.
    pub fn depends_on(mut self, table: &'static str) -> Self {
        self.extra_tables.push(table);
        self
    }
    /// A query for the number of rows matching the same filters.
    pub fn count(self) -> Count<T> {
        Count(self)
    }

    fn where_sql(&self) -> String {
        if self.filters.is_empty() {
            String::new()
        } else {
            format!(" WHERE {}", self.filters.join(" AND "))
        }
    }

    pub fn sql(&self) -> String {
        let mut sql = format!("SELECT {} FROM {}{}", T::COLUMNS.join(", "), T::NAME, self.where_sql());
        if let Some(order) = &self.order {
            sql.push_str(" ORDER BY ");
            sql.push_str(order);
        }
        if let Some((offset, limit)) = self.window {
            sql.push_str(&format!(" LIMIT {limit} OFFSET {offset}"));
        }
        sql
    }

    fn all_tables(&self) -> Vec<&'static str> {
        let mut t = vec![T::NAME];
        t.extend(self.extra_tables.iter().copied());
        t.sort();
        t.dedup();
        t
    }
}

impl<T: Table> LiveQuery for Query<T> {
    type Output = Rows<T>;

    fn key(&self) -> String {
        format!("{}|{:?}|{}", self.sql(), self.params, self.all_tables().join(","))
    }

    fn tables(&self) -> Vec<&'static str> {
        self.all_tables()
    }

    fn run(
        &self,
        conn: &Connection,
        interner: &mut Interner,
        stats: &Stats,
        prev: Option<&Rows<T>>,
    ) -> rusqlite::Result<Rows<T>> {
        let mut stmt = conn.prepare_cached(&self.sql())?;
        let mut rows = stmt.query(params_from_iter(self.params.iter()))?;
        let mut out = Vec::new();
        while let Some(row) = rows.next()? {
            out.push(interner.intern(T::from_row(row)?, stats));
        }
        if let Some(prev) = prev
            && prev.len() == out.len()
            && prev.iter().zip(&out).all(|(a, b)| a == b)
        {
            return Ok(prev.clone());
        }
        Ok(Rows(Rc::new(out)))
    }
}

/// `SELECT count(*)` over a [`Query`]'s filters.
pub struct Count<T: Table>(Query<T>);

impl<T: Table> LiveQuery for Count<T> {
    type Output = i64;
    fn key(&self) -> String {
        format!("count|{}", self.0.key())
    }
    fn tables(&self) -> Vec<&'static str> {
        self.0.all_tables()
    }
    fn run(&self, conn: &Connection, _: &mut Interner, _: &Stats, _: Option<&i64>) -> rusqlite::Result<i64> {
        let sql = format!("SELECT count(*) FROM {}{}", T::NAME, self.0.where_sql());
        conn.prepare_cached(&sql)?
            .query_row(params_from_iter(self.0.params.iter()), |r| r.get(0))
    }
}

// ---------------------------------------------------------------------------
// The database
// ---------------------------------------------------------------------------

/// Counters, for the demo's diagnostics and the README.
#[derive(Default)]
pub struct Stats {
    pub publishes: Cell<u64>,
    pub queries_rerun: Cell<u64>,
    pub results_changed: Cell<u64>,
    pub rows_reused: Cell<u64>,
    pub rows_new: Cell<u64>,
    pub external_changes: Cell<u64>,
    /// Tables the SQLite update hook saw change that no write declared.
    pub undeclared_tables: RefCell<BTreeSet<String>>,
    pub last_refresh_us: Cell<u64>,
}

trait ErasedEntry {
    fn tables(&self) -> &[&'static str];
    /// Re-run; returns true if the result changed.
    fn refresh(&self, db: &Inner) -> bool;
    fn dispose(&self);
    fn refs(&self) -> &Cell<usize>;
    fn into_any(self: Rc<Self>) -> Rc<dyn Any>;
}

pub struct Entry<Q: LiveQuery> {
    query: Q,
    tables: Vec<&'static str>,
    signal: Signal<Q::Output>,
    refs: Cell<usize>,
}

impl<Q: LiveQuery> ErasedEntry for Entry<Q> {
    fn tables(&self) -> &[&'static str] {
        &self.tables
    }
    fn refresh(&self, db: &Inner) -> bool {
        db.stats.queries_rerun.set(db.stats.queries_rerun.get() + 1);
        let prev = self.signal.peek().clone();
        let next = self
            .query
            .run(&db.conn, &mut db.interner.borrow_mut(), &db.stats, Some(&prev))
            .expect("live query failed");
        if next != prev {
            let mut signal = self.signal;
            signal.set(next);
            db.stats.results_changed.set(db.stats.results_changed.get() + 1);
            true
        } else {
            false
        }
    }
    fn dispose(&self) {
        self.signal.manually_drop();
    }
    fn refs(&self) -> &Cell<usize> {
        &self.refs
    }
    fn into_any(self: Rc<Self>) -> Rc<dyn Any> {
        self
    }
}

struct Inner {
    conn: Connection,
    path: PathBuf,
    entries: RefCell<HashMap<String, Rc<dyn ErasedEntry>>>,
    interner: RefCell<Interner>,
    /// Tables seen by SQLite's update hook during the current transaction.
    hook_tables: Arc<Mutex<BTreeSet<String>>>,
    data_version: Cell<i64>,
    versions: RefCell<HashMap<String, i64>>,
    stats: Stats,
}

/// Handle to the database. Cheap to clone; provide it as context.
#[derive(Clone)]
pub struct LiveDb(Rc<Inner>);

impl PartialEq for LiveDb {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl LiveDb {
    pub fn open(path: impl AsRef<Path>) -> rusqlite::Result<Self> {
        let path = path.as_ref().to_path_buf();
        let mut conn = Connection::open(&path)?;
        conn.pragma_update(None, "journal_mode", "WAL")?;
        conn.pragma_update(None, "foreign_keys", true)?;
        conn.pragma_update(None, "synchronous", "NORMAL")?;
        conn.busy_timeout(Duration::from_secs(2))?;
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS _livedb_versions (tbl TEXT PRIMARY KEY, v INTEGER NOT NULL DEFAULT 0)",
        )?;
        let hook_tables: Arc<Mutex<BTreeSet<String>>> = Default::default();
        {
            let hook_tables = hook_tables.clone();
            conn.update_hook(Some(move |_action, _db: &str, table: &str, _rowid| {
                if !table.starts_with("_livedb") {
                    hook_tables.lock().unwrap().insert(table.to_string());
                }
            }))?;
        }
        let db = LiveDb(Rc::new(Inner {
            conn,
            path,
            entries: Default::default(),
            interner: Default::default(),
            hook_tables,
            data_version: Cell::new(0),
            versions: Default::default(),
            stats: Stats::default(),
        }));
        db.snapshot_versions()?;
        Ok(db)
    }

    /// Create the table if missing, add columns that are missing (the smallest
    /// possible generated migration), and install the change-counter triggers
    /// used to detect writes from other processes.
    pub fn migrate<T: Table>(&self) -> rusqlite::Result<()> {
        let conn = &self.0.conn;
        let cols: Vec<String> = T::COLUMNS
            .iter()
            .zip(T::column_decls())
            .map(|(c, d)| format!("{c} {d}"))
            .collect();
        conn.execute_batch(&format!("CREATE TABLE IF NOT EXISTS {} ({})", T::NAME, cols.join(", ")))?;
        let existing: Vec<String> = conn
            .prepare(&format!("SELECT name FROM pragma_table_info('{}')", T::NAME))?
            .query_map([], |r| r.get(0))?
            .collect::<Result<_, _>>()?;
        for (c, d) in T::COLUMNS.iter().zip(T::column_decls()) {
            if !existing.iter().any(|e| e == c) {
                conn.execute_batch(&format!("ALTER TABLE {} ADD COLUMN {c} {d}", T::NAME))?;
            }
        }
        let t = T::NAME;
        conn.execute_batch(&format!(
            "INSERT OR IGNORE INTO _livedb_versions (tbl, v) VALUES ('{t}', 0);
             CREATE TRIGGER IF NOT EXISTS _livedb_{t}_i AFTER INSERT ON {t} BEGIN UPDATE _livedb_versions SET v = v + 1 WHERE tbl = '{t}'; END;
             CREATE TRIGGER IF NOT EXISTS _livedb_{t}_u AFTER UPDATE ON {t} BEGIN UPDATE _livedb_versions SET v = v + 1 WHERE tbl = '{t}'; END;
             CREATE TRIGGER IF NOT EXISTS _livedb_{t}_d AFTER DELETE ON {t} BEGIN UPDATE _livedb_versions SET v = v + 1 WHERE tbl = '{t}'; END;"
        ))?;
        self.snapshot_versions()
    }

    pub fn path(&self) -> &Path {
        &self.0.path
    }

    pub fn stats(&self) -> &Stats {
        &self.0.stats
    }

    pub fn live_query_count(&self) -> usize {
        self.0.entries.borrow().len()
    }

    /// Direct synchronous read, for code outside the reactive path.
    pub fn read<R>(&self, f: impl FnOnce(&Connection) -> rusqlite::Result<R>) -> rusqlite::Result<R> {
        f(&self.0.conn)
    }

    /// Run writes in one transaction. Changed tables are published once, after
    /// commit; on error the transaction rolls back and nothing is published.
    pub fn transaction<R>(&self, f: impl FnOnce(&Tx) -> rusqlite::Result<R>) -> rusqlite::Result<R> {
        let conn = &self.0.conn;
        conn.execute_batch("BEGIN IMMEDIATE")?;
        self.0.hook_tables.lock().unwrap().clear();
        let tx = Tx {
            conn,
            changed: RefCell::new(BTreeSet::new()),
        };
        match f(&tx) {
            Ok(r) => {
                conn.execute_batch("COMMIT")?;
                let declared = tx.changed.into_inner();
                let observed = std::mem::take(&mut *self.0.hook_tables.lock().unwrap());
                for t in &observed {
                    if !declared.iter().any(|d| d == t) {
                        self.0.stats.undeclared_tables.borrow_mut().insert(t.clone());
                    }
                }
                // Pick up any external commit that landed before ours, then
                // refresh the counters so the watcher does not re-publish our own
                // writes (own commits do not change data_version).
                self.check_external()?;
                self.snapshot_versions()?;
                self.publish(declared.iter().copied());
                Ok(r)
            }
            Err(e) => {
                let _ = conn.execute_batch("ROLLBACK");
                self.0.hook_tables.lock().unwrap().clear();
                Err(e)
            }
        }
    }

    pub fn insert<T: Table>(&self, cols: &[(&str, Value)]) -> rusqlite::Result<i64> {
        self.transaction(|tx| tx.insert::<T>(cols))
    }
    pub fn update<T: Table>(&self, pk: i64, cols: &[(&str, Value)]) -> rusqlite::Result<usize> {
        self.transaction(|tx| tx.update::<T>(pk, cols))
    }
    pub fn upsert<T: Table>(&self, row: &T) -> rusqlite::Result<usize> {
        self.transaction(|tx| tx.upsert(row))
    }
    pub fn delete<T: Table>(&self, pk: i64) -> rusqlite::Result<usize> {
        self.transaction(|tx| tx.delete::<T>(pk))
    }

    /// Re-run every live query that depends on any of `tables`, in one read
    /// transaction. Results whose identity is unchanged are not written.
    pub fn publish<'a>(&self, tables: impl IntoIterator<Item = &'a str>) {
        let tables: BTreeSet<&str> = tables.into_iter().collect();
        if tables.is_empty() {
            return;
        }
        let stats = &self.0.stats;
        stats.publishes.set(stats.publishes.get() + 1);
        let affected: Vec<Rc<dyn ErasedEntry>> = self
            .0
            .entries
            .borrow()
            .values()
            .filter(|e| e.tables().iter().any(|t| tables.contains(t)))
            .cloned()
            .collect();
        if affected.is_empty() {
            return;
        }
        let start = std::time::Instant::now();
        let conn = &self.0.conn;
        let _ = conn.execute_batch("BEGIN DEFERRED");
        for entry in &affected {
            let changed = entry.refresh(&self.0);
            trace(|| format!("refresh tables={:?} refs={} changed={changed}", entry.tables(), entry.refs().get()));
        }
        let _ = conn.execute_batch("COMMIT");
        stats.last_refresh_us.set(start.elapsed().as_micros() as u64);
    }

    fn acquire<Q: LiveQuery>(&self, key: String, query: Q) -> Rc<Entry<Q>> {
        let existing = self.0.entries.borrow().get(&key).cloned();
        trace(|| format!("acquire {key} shared={}", existing.is_some()));
        if let Some(existing) = existing {
            existing.refs().set(existing.refs().get() + 1);
            return existing
                .into_any()
                .downcast::<Entry<Q>>()
                .unwrap_or_else(|_| panic!("two query types share the key {key}"));
        }
        let value = query
            .run(&self.0.conn, &mut self.0.interner.borrow_mut(), &self.0.stats, None)
            .expect("live query failed");
        let entry = Rc::new(Entry {
            tables: query.tables(),
            query,
            signal: Signal::new_in_scope(value, ScopeId::ROOT),
            refs: Cell::new(1),
        });
        self.0.entries.borrow_mut().insert(key, entry.clone() as Rc<dyn ErasedEntry>);
        entry
    }

    fn release(&self, key: &str) {
        let mut entries = self.0.entries.borrow_mut();
        let Some(entry) = entries.get(key) else { return };
        let refs = entry.refs().get() - 1;
        entry.refs().set(refs);
        trace(|| format!("release {key} refs={refs}"));
        if refs == 0 {
            let entry = entries.remove(key).unwrap();
            drop(entries);
            entry.dispose();
        }
    }

    // --- External writers -------------------------------------------------

    fn snapshot_versions(&self) -> rusqlite::Result<()> {
        let conn = &self.0.conn;
        let dv: i64 = conn.query_row("PRAGMA data_version", [], |r| r.get(0))?;
        self.0.data_version.set(dv);
        let mut versions = self.0.versions.borrow_mut();
        versions.clear();
        let mut stmt = conn.prepare_cached("SELECT tbl, v FROM _livedb_versions")?;
        for row in stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?)))? {
            let (t, v) = row?;
            versions.insert(t, v);
        }
        Ok(())
    }

    /// Check for commits by other connections and publish the tables whose
    /// counters moved. Cheap when nothing changed: one pragma.
    pub fn check_external(&self) -> rusqlite::Result<()> {
        let conn = &self.0.conn;
        let dv: i64 = conn.query_row("PRAGMA data_version", [], |r| r.get(0))?;
        if dv == self.0.data_version.get() {
            return Ok(());
        }
        let before = self.0.versions.borrow().clone();
        self.snapshot_versions()?;
        let after = self.0.versions.borrow().clone();
        let changed: Vec<&str> = after
            .iter()
            .filter(|(t, v)| before.get(*t) != Some(v))
            .map(|(t, _)| t.as_str())
            .collect();
        if !changed.is_empty() {
            let stats = &self.0.stats;
            stats.external_changes.set(stats.external_changes.get() + 1);
            self.publish(changed);
        }
        Ok(())
    }

    /// Watch the database files with inotify; returns a stream that yields
    /// whenever they change. The watcher thread lives as long as the stream.
    pub fn watch_files(&self) -> futures_channel::mpsc::UnboundedReceiver<()> {
        let (tx, rx) = futures_channel::mpsc::unbounded();
        let path = self.0.path.clone();
        std::thread::Builder::new()
            .name("livedb-watch".into())
            .spawn(move || {
                use inotify::{Inotify, WatchMask};
                let dir = path.parent().map(Path::to_path_buf).unwrap_or_else(|| ".".into());
                let dir = if dir.as_os_str().is_empty() { PathBuf::from(".") } else { dir };
                let name = path.file_name().unwrap().to_string_lossy().to_string();
                let mut inotify = Inotify::init().expect("inotify");
                inotify
                    .watches()
                    .add(&dir, WatchMask::MODIFY | WatchMask::CLOSE_WRITE | WatchMask::MOVED_TO | WatchMask::CREATE)
                    .expect("watch db dir");
                let mut buf = [0u8; 4096];
                loop {
                    let Ok(events) = inotify.read_events_blocking(&mut buf) else { return };
                    let mut hit = false;
                    for ev in events {
                        if let Some(n) = ev.name.and_then(|n| n.to_str())
                            && (n == name || n == format!("{name}-wal"))
                        {
                            hit = true;
                        }
                    }
                    if hit && tx.unbounded_send(()).is_err() {
                        return;
                    }
                }
            })
            .expect("spawn watcher");
        rx
    }
}

// ---------------------------------------------------------------------------
// Writes
// ---------------------------------------------------------------------------

/// The write wrapper inside a transaction. Each method marks the tables it
/// changed, only when it changed at least one row.
pub struct Tx<'a> {
    conn: &'a Connection,
    changed: RefCell<BTreeSet<&'static str>>,
}

impl Tx<'_> {
    fn mark(&self, n: usize, tables: &[&'static str]) {
        if n > 0 {
            self.changed.borrow_mut().extend(tables.iter().copied());
        }
    }

    pub fn insert<T: Table>(&self, cols: &[(&str, Value)]) -> rusqlite::Result<i64> {
        let names: Vec<&str> = cols.iter().map(|(c, _)| *c).collect();
        let marks = vec!["?"; cols.len()].join(", ");
        let sql = format!("INSERT INTO {} ({}) VALUES ({marks})", T::NAME, names.join(", "));
        let n = self
            .conn
            .prepare_cached(&sql)?
            .execute(params_from_iter(cols.iter().map(|(_, v)| v)))?;
        self.mark(n, &[T::NAME]);
        Ok(self.conn.last_insert_rowid())
    }

    /// Update columns of one row. Columns already equal are filtered out in SQL,
    /// so an update that changes nothing publishes nothing.
    pub fn update<T: Table>(&self, pk: i64, cols: &[(&str, Value)]) -> rusqlite::Result<usize> {
        let set: Vec<String> = cols.iter().map(|(c, _)| format!("{c} = ?")).collect();
        let differs: Vec<String> = cols.iter().map(|(c, _)| format!("{c} IS NOT ?")).collect();
        let sql = format!(
            "UPDATE {} SET {} WHERE {} = ? AND ({})",
            T::NAME,
            set.join(", "),
            T::COLUMNS[0],
            differs.join(" OR ")
        );
        let mut params: Vec<&Value> = cols.iter().map(|(_, v)| v).collect();
        let pkv = Value::Integer(pk);
        params.push(&pkv);
        params.extend(cols.iter().map(|(_, v)| v));
        let n = self.conn.prepare_cached(&sql)?.execute(params_from_iter(params))?;
        self.mark(n, &[T::NAME]);
        Ok(n)
    }

    /// Insert or replace a whole row; an unchanged row is left alone.
    pub fn upsert<T: Table>(&self, row: &T) -> rusqlite::Result<usize> {
        let cols = T::COLUMNS;
        let marks = vec!["?"; cols.len()].join(", ");
        let set: Vec<String> = cols[1..].iter().map(|c| format!("{c} = excluded.{c}")).collect();
        let differs: Vec<String> = cols[1..]
            .iter()
            .map(|c| format!("{t}.{c} IS NOT excluded.{c}", t = T::NAME))
            .collect();
        let sql = format!(
            "INSERT INTO {t} ({}) VALUES ({marks}) ON CONFLICT({}) DO UPDATE SET {} WHERE {}",
            cols.join(", "),
            cols[0],
            set.join(", "),
            if differs.is_empty() { "0".to_string() } else { differs.join(" OR ") },
            t = T::NAME,
        );
        let n = self.conn.prepare_cached(&sql)?.execute(params_from_iter(row.values()))?;
        self.mark(n, &[T::NAME]);
        Ok(n)
    }

    /// Delete one row; also marks the tables its foreign keys cascade into.
    pub fn delete<T: Table>(&self, pk: i64) -> rusqlite::Result<usize> {
        let sql = format!("DELETE FROM {} WHERE {} = ?", T::NAME, T::COLUMNS[0]);
        let n = self.conn.prepare_cached(&sql)?.execute([pk])?;
        self.mark(n, &[T::NAME]);
        self.mark(n, T::cascades_to());
        Ok(n)
    }

    /// Escape hatch: any statement, with its tables declared by the caller.
    pub fn execute(&self, sql: &str, params: &[Value], tables: &[&'static str]) -> rusqlite::Result<usize> {
        let n = self.conn.prepare_cached(sql)?.execute(params_from_iter(params))?;
        self.mark(n, tables);
        Ok(n)
    }
}

// ---------------------------------------------------------------------------
// Hooks
// ---------------------------------------------------------------------------

/// Open the database, provide it as context for the whole app, and start
/// watching for writes from other processes.
pub fn use_livedb_provider(open: impl FnOnce() -> LiveDb) -> LiveDb {
    let db = use_context_provider(open);
    use_hook(|| {
        let db = db.clone();
        let mut changes = db.watch_files();
        spawn(async move {
            while changes.next().await.is_some() {
                // Coalesce bursts of file events into one check.
                while changes.try_recv().is_ok() {}
                if let Err(e) = db.check_external() {
                    eprintln!("livedb: external check failed: {e}");
                }
            }
        })
    });
    db
}

pub fn use_livedb() -> LiveDb {
    use_context::<LiveDb>()
}

fn trace(msg: impl FnOnce() -> String) {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *ON.get_or_init(|| std::env::var_os("LIVEDB_TRACE").is_some()) {
        eprintln!("livedb: {}", msg());
    }
}

/// Subscribe this component to a live query. `None` subscribes to nothing.
/// The read is synchronous: a new query runs during this render, so there is
/// never a frame showing a stale or empty result.
pub fn use_live<Q: LiveQuery>(query: Option<Q>) -> Option<Q::Output> {
    let db = use_livedb();
    let slot: Rc<RefCell<Option<(String, Rc<Entry<Q>>)>>> = use_hook(|| Rc::new(RefCell::new(None)));
    {
        let slot = slot.clone();
        let db = db.clone();
        use_drop(move || {
            if let Some((key, _)) = slot.borrow_mut().take() {
                db.release(&key);
            }
        });
    }
    let key = query.as_ref().map(LiveQuery::key);
    let mut current = slot.borrow_mut();
    if current.as_ref().map(|(k, _)| k) != key.as_ref() {
        let old = current.take();
        *current = query.zip(key).map(|(q, k)| {
            let entry = db.acquire(k.clone(), q);
            (k, entry)
        });
        // Release after acquiring, so an entry shared with the old key survives.
        if let Some((k, _)) = old {
            db.release(&k);
        }
    }
    current.as_ref().map(|(_, e)| e.signal.read().clone())
}

/// Rows of a typed query.
pub fn use_query<T: Table>(query: Option<Query<T>>) -> Rows<T> {
    use_live(query).unwrap_or_default()
}

/// The first row of a query, if any.
pub fn use_query_one<T: Table>(query: Option<Query<T>>) -> Option<RowRef<T>> {
    use_query(query.map(|q| q.window(0, 1))).first().cloned()
}

/// Row count of a query.
pub fn use_count<T: Table>(query: Option<Query<T>>) -> i64 {
    use_live(query.map(Query::count)).unwrap_or(0)
}

/// A future that completes after `d`, without an async runtime: a thread sleeps
/// and then completes a oneshot.
pub fn sleep(d: Duration) -> impl std::future::Future<Output = ()> {
    let (tx, rx) = futures_channel::oneshot::channel::<()>();
    std::thread::spawn(move || {
        std::thread::sleep(d);
        let _ = tx.send(());
    });
    async move {
        let _ = rx.await;
    }
}

