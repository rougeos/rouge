//! A reactive SQLite layer following specs/10-reactive-data.md:
//!
//! - one in-process synchronous connection in WAL mode; reads happen during render;
//! - every write goes through [`Db::write`], which publishes the changed tables once after
//!   commit (nothing on rollback, nothing if no row changed, cascades included);
//! - live queries declare their tables and are shared by key (SQL + params + tables);
//! - refresh is per table, rows are interned by (table, primary key) so unchanged rows and
//!   unchanged result lists keep their identity (`Arc` pointer), which lets views skip work.
//!
//! Extension beyond the reference pattern: [`Db::poll_external`] detects commits made by other
//! processes (`PRAGMA data_version` plus a trigger-maintained per-table version table), and
//! [`watch_external`] wakes the UI with inotify when the database files change.

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::collections::{BTreeSet, HashMap};
use std::marker::PhantomData;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use rusqlite::types::Value as SqlValue;
use rusqlite::{Connection, params_from_iter};

/// A typed table definition. Row types are plain Rust structs.
pub trait Table: 'static {
    const NAME: &'static str;
    /// Column list in the order `read` expects.
    const COLUMNS: &'static str;
    /// Tables a delete from this table cascades into.
    const CASCADES: &'static [&'static str] = &[];
    type Row: Clone + PartialEq + Send + Sync + std::fmt::Debug + 'static;
    fn pk(row: &Self::Row) -> i64;
    fn read(row: &rusqlite::Row<'_>) -> rusqlite::Result<Self::Row>;
}

/// The result of a live query: shared, identity-stable rows.
pub type Rows<T> = Arc<Vec<Arc<<T as Table>::Row>>>;

/// Compare by identity, for `memoize`: equal iff it is the same interned row (or list).
#[derive(Debug)]
pub struct Same<T: ?Sized>(pub Arc<T>);
impl<T: ?Sized> Clone for Same<T> {
    fn clone(&self) -> Self {
        Same(self.0.clone())
    }
}
impl<T: ?Sized> PartialEq for Same<T> {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}
impl<T: ?Sized> std::ops::Deref for Same<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}

/// A query on one table, with filters and ordering. Dependencies are declared, not parsed.
pub struct Query<T: Table> {
    filter: Vec<String>,
    params: Vec<SqlValue>,
    order: Option<String>,
    limit: Option<i64>,
    also: Vec<&'static str>,
    _t: PhantomData<T>,
}

impl<T: Table> Query<T> {
    pub fn all() -> Self {
        Self { filter: vec![], params: vec![], order: None, limit: None, also: vec![], _t: PhantomData }
    }
    /// `filter("done = ?", [0])`; filters are ANDed.
    pub fn filter(mut self, sql: &str, params: impl IntoIterator<Item = impl Into<SqlValue>>) -> Self {
        self.filter.push(sql.to_string());
        self.params.extend(params.into_iter().map(Into::into));
        self
    }
    pub fn by_pk(self, pk: i64) -> Self {
        self.filter("id = ?", [pk])
    }
    pub fn order_by(mut self, sql: &str) -> Self {
        self.order = Some(sql.to_string());
        self
    }
    pub fn limit(mut self, n: i64) -> Self {
        self.limit = Some(n);
        self
    }
    /// Also re-run when this table changes (e.g. a join or a subquery).
    pub fn depends_on(mut self, table: &'static str) -> Self {
        self.also.push(table);
        self
    }
    fn sql(&self) -> String {
        let mut s = format!("SELECT {} FROM {}", T::COLUMNS, T::NAME);
        if !self.filter.is_empty() {
            s.push_str(" WHERE ");
            s.push_str(&self.filter.join(" AND "));
        }
        if let Some(o) = &self.order {
            s.push_str(" ORDER BY ");
            s.push_str(o);
        }
        if let Some(l) = self.limit {
            s.push_str(&format!(" LIMIT {l}"));
        }
        s
    }
    fn tables(&self) -> Vec<&'static str> {
        let mut t = vec![T::NAME];
        t.extend(self.also.iter().copied());
        t.sort();
        t.dedup();
        t
    }
}

type Key = (String, String, Vec<&'static str>);
type Interned = HashMap<(&'static str, i64), Arc<dyn Any + Send + Sync>>;

struct Live {
    tables: Vec<&'static str>,
    result: Arc<dyn Any + Send + Sync>,
    rerun: Box<dyn Fn(&Connection, &mut Interned, &Arc<dyn Any + Send + Sync>) -> rusqlite::Result<(Arc<dyn Any + Send + Sync>, bool)>>,
    used: u64,
}

/// Counters, for the report.
#[derive(Clone, Debug, Default)]
pub struct DbStats {
    pub writes: u64,
    pub publishes: u64,
    pub query_runs: u64,
    pub results_changed: u64,
    pub results_kept: u64,
    pub last_refresh_ms: f64,
}

pub struct Db {
    conn: Connection,
    path: PathBuf,
    /// Tables touched by the current write, filled by SQLite's update hook.
    touched: Arc<Mutex<BTreeSet<String>>>,
    interned: RefCell<Interned>,
    queries: RefCell<HashMap<Key, Live>>,
    generation: Cell<u64>,
    /// Extension: cross-process change detection.
    data_version: Cell<i64>,
    table_versions: RefCell<HashMap<String, i64>>,
    pub stats: RefCell<DbStats>,
}

pub struct Writer<'a> {
    conn: &'a Connection,
    cascades: Vec<&'static str>,
}

impl Writer<'_> {
    /// Run any statement; returns the number of rows changed.
    pub fn execute(&mut self, sql: &str, params: impl IntoIterator<Item = impl Into<SqlValue>>) -> rusqlite::Result<usize> {
        let p: Vec<SqlValue> = params.into_iter().map(Into::into).collect();
        self.conn.execute(sql, params_from_iter(p))
    }
    pub fn insert<T: Table>(&mut self, columns: &str, values: impl IntoIterator<Item = impl Into<SqlValue>>) -> rusqlite::Result<i64> {
        let v: Vec<SqlValue> = values.into_iter().map(Into::into).collect();
        let marks = vec!["?"; v.len()].join(", ");
        self.conn.execute(&format!("INSERT INTO {} ({columns}) VALUES ({marks})", T::NAME), params_from_iter(v))?;
        Ok(self.conn.last_insert_rowid())
    }
    /// `update::<Tasks>(id, "title = ?", ["x"])`
    pub fn update<T: Table>(&mut self, pk: i64, set: &str, values: impl IntoIterator<Item = impl Into<SqlValue>>) -> rusqlite::Result<usize> {
        let mut v: Vec<SqlValue> = values.into_iter().map(Into::into).collect();
        v.push(pk.into());
        // Note: an UPDATE that sets the same values still counts as a change in SQLite; the
        // interning step later notices the row is equal and keeps its identity.
        self.conn.execute(&format!("UPDATE {} SET {set} WHERE id = ?", T::NAME), params_from_iter(v))
    }
    pub fn upsert<T: Table>(&mut self, columns: &str, values: impl IntoIterator<Item = impl Into<SqlValue>>, conflict: &str, set: &str) -> rusqlite::Result<usize> {
        let v: Vec<SqlValue> = values.into_iter().map(Into::into).collect();
        let marks = vec!["?"; v.len()].join(", ");
        self.conn.execute(
            &format!("INSERT INTO {} ({columns}) VALUES ({marks}) ON CONFLICT({conflict}) DO UPDATE SET {set}", T::NAME),
            params_from_iter(v),
        )
    }
    pub fn delete<T: Table>(&mut self, pk: i64) -> rusqlite::Result<usize> {
        let n = self.conn.execute(&format!("DELETE FROM {} WHERE id = ?", T::NAME), [pk])?;
        if n > 0 {
            self.cascades.extend_from_slice(T::CASCADES);
        }
        Ok(n)
    }
}

impl Db {
    pub fn open(path: impl AsRef<Path>) -> rusqlite::Result<Self> {
        let mut conn = Connection::open(path.as_ref())?;
        conn.pragma_update(None, "journal_mode", "WAL")?;
        conn.pragma_update(None, "foreign_keys", "ON")?;
        conn.execute_batch("CREATE TABLE IF NOT EXISTS _kit_changes (tbl TEXT PRIMARY KEY, ver INTEGER NOT NULL)")?;
        let touched: Arc<Mutex<BTreeSet<String>>> = Default::default();
        let t = touched.clone();
        conn.update_hook(Some(move |_action, _db: &str, table: &str, _rowid| {
            if !table.starts_with("_kit") {
                t.lock().unwrap().insert(table.to_string());
            }
        }))?;
        let db = Self {
            conn,
            path: path.as_ref().to_path_buf(),
            touched,
            interned: Default::default(),
            queries: Default::default(),
            generation: Cell::new(0),
            data_version: Cell::new(0),
            table_versions: Default::default(),
            stats: Default::default(),
        };
        db.data_version.set(db.read_data_version());
        Ok(db)
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Schema setup and migrations (plain SQL here; the typed version is an open question).
    pub fn migrate(&self, sql: &str, watched: &[&str]) -> rusqlite::Result<()> {
        self.conn.execute_batch(sql)?;
        for t in watched {
            for op in ["INSERT", "UPDATE", "DELETE"] {
                self.conn.execute_batch(&format!(
                    "CREATE TRIGGER IF NOT EXISTS _kit_{t}_{op} AFTER {op} ON {t} BEGIN \
                     INSERT INTO _kit_changes(tbl, ver) VALUES ('{t}', 1) \
                     ON CONFLICT(tbl) DO UPDATE SET ver = ver + 1; END;"
                ))?;
            }
        }
        self.touched.lock().unwrap().clear();
        *self.table_versions.borrow_mut() = self.read_table_versions();
        Ok(())
    }

    /// The single write path. Publishes changed tables after commit; nothing on rollback.
    /// Returns whether any live query result changed.
    pub fn write<R>(&self, f: impl FnOnce(&mut Writer<'_>) -> rusqlite::Result<R>) -> rusqlite::Result<R> {
        self.touched.lock().unwrap().clear();
        self.conn.execute_batch("BEGIN IMMEDIATE")?;
        let mut w = Writer { conn: &self.conn, cascades: vec![] };
        match f(&mut w) {
            Ok(r) => {
                self.conn.execute_batch("COMMIT")?;
                let mut tables: BTreeSet<String> = std::mem::take(&mut *self.touched.lock().unwrap());
                tables.extend(w.cascades.iter().map(|s| s.to_string()));
                self.stats.borrow_mut().writes += 1;
                // Our own commit bumped the trigger versions: remember them, so the external
                // watcher does not refresh a second time for it.
                *self.table_versions.borrow_mut() = self.read_table_versions();
                if !tables.is_empty() {
                    self.publish(&tables);
                }
                Ok(r)
            }
            Err(e) => {
                let _ = self.conn.execute_batch("ROLLBACK");
                self.touched.lock().unwrap().clear();
                Err(e)
            }
        }
    }

    /// Re-run every live query that depends on one of `tables`, in one read transaction.
    fn publish(&self, tables: &BTreeSet<String>) -> bool {
        let t0 = Instant::now();
        let mut changed = false;
        let _ = self.conn.execute_batch("BEGIN");
        {
            let mut queries = self.queries.borrow_mut();
            let mut interned = self.interned.borrow_mut();
            for live in queries.values_mut() {
                if !live.tables.iter().any(|t| tables.contains(*t)) {
                    continue;
                }
                self.stats.borrow_mut().query_runs += 1;
                match (live.rerun)(&self.conn, &mut interned, &live.result) {
                    Ok((result, did_change)) => {
                        if did_change {
                            live.result = result;
                            changed = true;
                            self.stats.borrow_mut().results_changed += 1;
                        } else {
                            self.stats.borrow_mut().results_kept += 1;
                        }
                    }
                    Err(e) => eprintln!("kit db: query failed: {e}"),
                }
            }
            interned.retain(|_, row| Arc::strong_count(row) > 1);
        }
        let _ = self.conn.execute_batch("COMMIT");
        let mut s = self.stats.borrow_mut();
        s.publishes += 1;
        s.last_refresh_ms = t0.elapsed().as_secs_f64() * 1000.0;
        changed
    }

    /// Read a live query. Equal queries share one result. `None` subscribes to nothing.
    pub fn live<T: Table>(&self, query: Option<Query<T>>) -> Option<Rows<T>> {
        let query = query?;
        let key: Key = (query.sql(), format!("{:?}", query.params), query.tables());
        let generation = self.generation.get();
        if let Some(live) = self.queries.borrow_mut().get_mut(&key) {
            live.used = generation;
            return Some(live.result.clone().downcast::<Vec<Arc<T::Row>>>().unwrap());
        }
        let sql = key.0.clone();
        let params = query.params.clone();
        let rerun = move |conn: &Connection, interned: &mut Interned, prev: &Arc<dyn Any + Send + Sync>| {
            run_query::<T>(conn, &sql, &params, interned, prev.clone().downcast::<Vec<Arc<T::Row>>>().ok())
        };
        let empty: Arc<dyn Any + Send + Sync> = Arc::new(Vec::<Arc<T::Row>>::new());
        self.stats.borrow_mut().query_runs += 1;
        let (result, _) = rerun(&self.conn, &mut self.interned.borrow_mut(), &empty).ok()?;
        self.queries.borrow_mut().insert(
            key.clone(),
            Live { tables: key.2.clone(), result: result.clone(), rerun: Box::new(rerun), used: generation },
        );
        Some(result.downcast::<Vec<Arc<T::Row>>>().unwrap())
    }

    /// Mark the start of a render; queries not read before [`Db::end_render`] are dropped.
    pub fn begin_render(&self) {
        self.generation.set(self.generation.get() + 1);
    }
    pub fn end_render(&self) {
        let g = self.generation.get();
        self.queries.borrow_mut().retain(|_, l| l.used == g);
    }
    pub fn live_query_count(&self) -> usize {
        self.queries.borrow().len()
    }

    /// Plain synchronous read outside the live-query system.
    pub fn conn(&self) -> &Connection {
        &self.conn
    }

    // --- Extension: writes from other processes.

    fn read_data_version(&self) -> i64 {
        self.conn.query_row("PRAGMA data_version", [], |r| r.get(0)).unwrap_or(0)
    }

    fn read_table_versions(&self) -> HashMap<String, i64> {
        let mut out = HashMap::new();
        if let Ok(mut st) = self.conn.prepare("SELECT tbl, ver FROM _kit_changes") {
            if let Ok(rows) = st.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?))) {
                out.extend(rows.flatten());
            }
        }
        out
    }

    /// Check for commits by other connections. Returns whether any live result changed.
    pub fn poll_external(&self) -> bool {
        let v = self.read_data_version();
        if v == self.data_version.get() {
            return false;
        }
        self.data_version.set(v);
        let now = self.read_table_versions();
        let changed: BTreeSet<String> = {
            let before = self.table_versions.borrow();
            now.iter().filter(|(t, ver)| before.get(*t) != Some(ver)).map(|(t, _)| t.clone()).collect()
        };
        *self.table_versions.borrow_mut() = now;
        !changed.is_empty() && self.publish(&changed)
    }
}

fn run_query<T: Table>(
    conn: &Connection,
    sql: &str,
    params: &[SqlValue],
    interned: &mut Interned,
    prev: Option<Arc<Vec<Arc<T::Row>>>>,
) -> rusqlite::Result<(Arc<dyn Any + Send + Sync>, bool)> {
    let mut st = conn.prepare_cached(sql)?;
    let mut rows = st.query(params_from_iter(params.iter()))?;
    let mut out: Vec<Arc<T::Row>> = Vec::new();
    while let Some(r) = rows.next()? {
        let row = T::read(r)?;
        let key = (T::NAME, T::pk(&row));
        let existing = interned
            .get(&key)
            .and_then(|a| a.clone().downcast::<T::Row>().ok())
            .filter(|old| **old == row);
        let arc = match existing {
            Some(old) => old,
            None => {
                let new = Arc::new(row);
                interned.insert(key, new.clone());
                new
            }
        };
        out.push(arc);
    }
    if let Some(prev) = prev
        && prev.len() == out.len()
        && prev.iter().zip(&out).all(|(a, b)| Arc::ptr_eq(a, b))
    {
        return Ok((prev, false));
    }
    Ok((Arc::new(out), true))
}

/// Wake the UI when the database files change on disk (other processes' commits).
/// Runs on its own thread; `wake` should be cheap (the check itself happens on the UI thread).
pub fn watch_external(db_path: &Path, wake: impl Fn() + Send + 'static) -> std::io::Result<()> {
    use rustix::fs::inotify;
    let dir = db_path.parent().unwrap_or(Path::new(".")).to_path_buf();
    let name = db_path.file_name().unwrap().to_string_lossy().to_string();
    let fd = inotify::init(inotify::CreateFlags::CLOEXEC)?;
    inotify::add_watch(&fd, &dir, inotify::WatchFlags::MODIFY | inotify::WatchFlags::CLOSE_WRITE | inotify::WatchFlags::MOVED_TO)?;
    std::thread::Builder::new().name("kit-db-watch".into()).spawn(move || {
        let mut buf = [std::mem::MaybeUninit::<u8>::uninit(); 4096];
        let mut reader = inotify::Reader::new(&fd, &mut buf);
        loop {
            match reader.next() {
                Ok(ev) => {
                    let hit = ev
                        .file_name()
                        .map(|f| f.to_string_lossy().starts_with(&name))
                        .unwrap_or(false);
                    if hit {
                        wake();
                    }
                }
                Err(rustix::io::Errno::INTR) => continue,
                Err(_) => break,
            }
        }
    })?;
    Ok(())
}
