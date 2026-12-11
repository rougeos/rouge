//! livedb: the smallest reactive SQLite layer for GPUI, following specs/10-reactive-data.md.
//!
//! - One in-process, synchronous connection in WAL mode, held in a GPUI `Global`.
//! - Every write goes through [`write`] (a transaction wrapper). It records which tables a
//!   write touched (only when rows changed, plus declared cascades) and publishes them once,
//!   after commit. A rollback publishes nothing.
//! - Live queries declare their tables. A query is keyed by its SQL, parameters and tables;
//!   equal queries share one GPUI entity (one result, one subscription).
//! - [`use_query`] is the hook: called from `render`, it returns the current rows and,
//!   because GPUI records which entities a view reads while rendering, the view is
//!   invalidated when that query's entity is notified. The entity is kept alive by
//!   per-element state, so it is dropped (and unsubscribed) when the component stops rendering.
//! - Refresh is per table: every mounted query depending on a changed table re-runs, all in
//!   one read transaction. Rows are interned by (table, primary key): a re-read row equal to
//!   the stored one keeps its `Rc` identity, and a result whose rows all kept their identity
//!   keeps its own identity, so the entity is not notified and no view re-renders.
//! - Writes from other processes are detected by triggers that bump a per-table version
//!   counter, an inotify watch on the database files, and a comparison of those counters
//!   (see [`watch_external_writes`]). That part goes beyond the reference pattern.
use std::any::Any;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::marker::PhantomData;
use std::path::{Path, PathBuf};
use std::rc::{Rc, Weak};

use gpui::{App, AppContext, ElementId, Entity, Global, WeakEntity, Window};
use rusqlite::types::Value;
use rusqlite::{Connection, params_from_iter};

/// A row type bound to a table.
pub trait Record: Clone + PartialEq + 'static {
    const TABLE: &'static str;
    /// Columns selected for this record, in `from_row` order. The first is the primary key.
    const COLUMNS: &'static str;
    fn pk(&self) -> Value;
    fn from_row(row: &rusqlite::Row) -> rusqlite::Result<Self>;
}

/// Shared, immutable query result. Rows keep identity across refreshes when unchanged.
pub type Rows<R> = Rc<[Rc<R>]>;

/// A query built from a typed record, with filters and ordering. Its dependencies are its
/// own table plus any named with [`Query::depends_on`]; nothing is parsed out of SQL.
#[derive(Clone)]
pub struct Query<R: Record> {
    filters: Vec<String>,
    order: Option<String>,
    limit: Option<u64>,
    params: Vec<Value>,
    tables: BTreeSet<&'static str>,
    _record: PhantomData<R>,
}

impl<R: Record> Query<R> {
    pub fn all() -> Self {
        Self {
            filters: vec![],
            order: None,
            limit: None,
            params: vec![],
            tables: BTreeSet::from([R::TABLE]),
            _record: PhantomData,
        }
    }
    /// Add a `WHERE` clause with `?` placeholders, joined with AND.
    pub fn filter(mut self, clause: &str, params: impl IntoIterator<Item = Value>) -> Self {
        self.filters.push(format!("({clause})"));
        self.params.extend(params);
        self
    }
    pub fn order_by(mut self, order: &str) -> Self {
        self.order = Some(order.to_string());
        self
    }
    pub fn limit(mut self, n: u64) -> Self {
        self.limit = Some(n);
        self
    }
    pub fn depends_on(mut self, table: &'static str) -> Self {
        self.tables.insert(table);
        self
    }
    pub fn sql(&self) -> String {
        let mut sql = format!("SELECT {} FROM {}", R::COLUMNS, R::TABLE);
        if !self.filters.is_empty() {
            sql += " WHERE ";
            sql += &self.filters.join(" AND ");
        }
        if let Some(o) = &self.order {
            sql += " ORDER BY ";
            sql += o;
        }
        if let Some(l) = self.limit {
            sql += &format!(" LIMIT {l}");
        }
        sql
    }
    /// Identity of a query: compiled SQL, parameters and tables.
    pub fn key(&self) -> String {
        format!("{}|{:?}|{:?}", self.sql(), self.params, self.tables)
    }
}

/// The live result of one query: a GPUI entity, shared by every component using that query.
pub struct LiveQuery<R: Record> {
    pub rows: Rows<R>,
}

/// Counters for the README's measurements.
#[derive(Default, Clone, Debug)]
pub struct Stats {
    pub writes: u64,
    pub publishes: u64,
    pub query_runs: u64,
    pub notifies: u64,
    pub skipped_same_identity: u64,
    pub external_refreshes: u64,
    pub last_publish_us: u64,
}

type RunFn = Box<dyn Fn(&Connection, &mut Interner) -> rusqlite::Result<Box<dyn Any>>>;
type ApplyFn = Box<dyn Fn(Box<dyn Any>, &mut App) -> Applied>;

enum Applied {
    Notified,
    Unchanged,
    Gone,
}

struct Registered {
    tables: BTreeSet<&'static str>,
    entity: Box<dyn Any>, // WeakEntity<LiveQuery<R>>
    run: RunFn,
    apply: ApplyFn,
}

/// Rows interned by (table, primary key). Weak, so deleted rows are freed.
#[derive(Default)]
pub struct Interner {
    rows: HashMap<(&'static str, String), Weak<dyn Any>>,
}

impl Interner {
    fn intern<R: Record>(&mut self, row: R) -> Rc<R> {
        let key = (R::TABLE, format!("{:?}", row.pk()));
        if let Some(existing) = self.rows.get(&key).and_then(|w| w.upgrade())
            && let Ok(existing) = existing.downcast::<R>()
            && *existing == row
        {
            return existing;
        }
        let rc = Rc::new(row);
        let any: Rc<dyn Any> = rc.clone();
        self.rows.insert(key, Rc::downgrade(&any));
        rc
    }
    fn prune(&mut self) {
        self.rows.retain(|_, w| w.strong_count() > 0);
    }
}

struct Inner {
    conn: Connection,
    path: PathBuf,
    interner: Interner,
    queries: HashMap<String, Registered>,
    /// Foreign-key cascades: deleting from the key also changes the listed tables.
    cascades: BTreeMap<&'static str, Vec<&'static str>>,
    /// Last seen per-table version counters (maintained by triggers).
    versions: BTreeMap<String, i64>,
    stats: Stats,
}

#[derive(Clone)]
pub struct LiveDb(Rc<RefCell<Inner>>);
impl Global for LiveDb {}

/// Open the database, apply the schema and install change-tracking triggers for `tables`.
pub fn open(cx: &mut App, path: &Path, schema: &str, tables: &[&'static str], cascades: &[(&'static str, &'static str)]) -> anyhow::Result<()> {
    let conn = Connection::open(path)?;
    conn.pragma_update(None, "journal_mode", "wal")?;
    conn.pragma_update(None, "foreign_keys", "on")?;
    conn.pragma_update(None, "synchronous", "normal")?;
    conn.execute_batch(schema)?;
    conn.execute_batch("CREATE TABLE IF NOT EXISTS _livedb_versions (name TEXT PRIMARY KEY, version INTEGER NOT NULL DEFAULT 0)")?;
    for t in tables {
        conn.execute("INSERT OR IGNORE INTO _livedb_versions(name, version) VALUES (?1, 0)", [t])?;
        for op in ["INSERT", "UPDATE", "DELETE"] {
            conn.execute_batch(&format!(
                "CREATE TRIGGER IF NOT EXISTS _livedb_{t}_{op} AFTER {op} ON {t} BEGIN \
                 UPDATE _livedb_versions SET version = version + 1 WHERE name = '{t}'; END;"
            ))?;
        }
    }
    let mut cascade_map: BTreeMap<&'static str, Vec<&'static str>> = BTreeMap::new();
    for (from, to) in cascades {
        cascade_map.entry(*from).or_default().push(*to);
    }
    let mut inner = Inner {
        conn,
        path: path.to_path_buf(),
        interner: Interner::default(),
        queries: HashMap::new(),
        cascades: cascade_map,
        versions: BTreeMap::new(),
        stats: Stats::default(),
    };
    inner.versions = read_versions(&inner.conn)?;
    cx.set_global(LiveDb(Rc::new(RefCell::new(inner))));
    Ok(())
}

fn read_versions(conn: &Connection) -> rusqlite::Result<BTreeMap<String, i64>> {
    let mut stmt = conn.prepare_cached("SELECT name, version FROM _livedb_versions")?;
    let rows = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?;
    rows.collect()
}

pub fn stats(cx: &App) -> Stats {
    cx.global::<LiveDb>().0.borrow().stats.clone()
}

pub fn db_path(cx: &App) -> PathBuf {
    cx.global::<LiveDb>().0.borrow().path.clone()
}

/// A synchronous read outside the live-query system (for one-off reads in handlers).
pub fn read<T>(cx: &App, f: impl FnOnce(&Connection) -> rusqlite::Result<T>) -> rusqlite::Result<T> {
    let db = cx.global::<LiveDb>().0.clone();
    let inner = db.borrow();
    f(&inner.conn)
}

fn run_query<R: Record>(conn: &Connection, interner: &mut Interner, q: &Query<R>) -> rusqlite::Result<Vec<Rc<R>>> {
    let mut stmt = conn.prepare_cached(&q.sql())?;
    let rows = stmt.query_map(params_from_iter(q.params.iter()), |r| R::from_row(r))?;
    let mut out = Vec::new();
    for r in rows {
        out.push(interner.intern(r?));
    }
    Ok(out)
}

fn same_rows<R>(a: &[Rc<R>], b: &[Rc<R>]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| Rc::ptr_eq(x, y))
}

/// Get (or create) the shared live query entity for `q`.
pub fn live_query<R: Record>(cx: &mut App, q: &Query<R>) -> Entity<LiveQuery<R>> {
    let db = cx.global::<LiveDb>().0.clone();
    let key = q.key();
    {
        let inner = db.borrow();
        if let Some(reg) = inner.queries.get(&key)
            && let Some(weak) = reg.entity.downcast_ref::<WeakEntity<LiveQuery<R>>>()
            && let Some(entity) = weak.upgrade()
        {
            return entity;
        }
    }
    let rows: Rows<R> = {
        let mut inner = db.borrow_mut();
        let inner = &mut *inner;
        inner.stats.query_runs += 1;
        run_query(&inner.conn, &mut inner.interner, q).expect("live query failed").into()
    };
    let entity = cx.new(|_| LiveQuery { rows });
    let weak = entity.downgrade();
    let q_run = q.clone();
    let weak_apply = weak.clone();
    db.borrow_mut().queries.insert(
        key,
        Registered {
            tables: q.tables.clone(),
            entity: Box::new(weak),
            run: Box::new(move |conn, interner| Ok(Box::new(run_query(conn, interner, &q_run)?))),
            apply: Box::new(move |new, cx| {
                let Some(entity) = weak_apply.upgrade() else { return Applied::Gone };
                let new = *new.downcast::<Vec<Rc<R>>>().expect("type");
                entity.update(cx, |lq, cx| {
                    if same_rows(&lq.rows, &new) {
                        Applied::Unchanged
                    } else {
                        lq.rows = new.into();
                        cx.notify();
                        Applied::Notified
                    }
                })
            }),
        },
    );
    entity
}

/// The hook. Call from `render`; returns the rows and subscribes the calling view.
///
/// `slot` names the hook call within the component (like a hook's position in React).
/// Passing `None` creates no subscription.
pub fn use_query<R: Record>(window: &mut Window, cx: &mut App, slot: impl Into<ElementId>, q: Option<Query<R>>) -> Rows<R> {
    let Some(q) = q else { return Rc::from(Vec::new()) };
    // Per-element state keyed by slot + query key: holds the entity strongly while this
    // component keeps rendering, and is dropped (unsubscribing) when it stops.
    let key = q.key();
    let slot: ElementId = slot.into();
    // GPUI re-renders a cached view only when that view itself is notified; reading another
    // entity during render does not subscribe it. So the hook subscribes explicitly: when the
    // shared query entity is notified, notify the component that called the hook. The
    // subscription lives in the holder and is dropped with it.
    let view = window.current_view();
    let holder = window.use_keyed_state(ElementId::NamedChild(std::sync::Arc::new(slot), key.into()), cx, |_, cx| {
        let entity = live_query(cx, &q);
        let sub = cx.observe(&entity, move |_, _, cx| App::notify(cx, view));
        Holder(entity, sub)
    });
    let entity = holder.read(cx).0.clone();
    entity.read(cx).rows.clone()
}

/// Keeps the shared query alive and the subscription that re-renders the calling view.
pub struct Holder<R: Record>(pub Entity<LiveQuery<R>>, #[allow(dead_code)] gpui::Subscription);

/// A write transaction. Collects changed tables; they are published after commit.
pub struct Tx<'a> {
    tx: rusqlite::Transaction<'a>,
    changed: BTreeSet<&'static str>,
    cascades: &'a BTreeMap<&'static str, Vec<&'static str>>,
}

impl Tx<'_> {
    pub fn insert(&mut self, table: &'static str, cols: &[(&str, Value)]) -> rusqlite::Result<i64> {
        let names: Vec<&str> = cols.iter().map(|c| c.0).collect();
        let marks = vec!["?"; cols.len()].join(", ");
        let sql = format!("INSERT INTO {table} ({}) VALUES ({marks})", names.join(", "));
        let n = self.tx.execute(&sql, params_from_iter(cols.iter().map(|c| &c.1)))?;
        if n > 0 {
            self.changed.insert(table);
        }
        Ok(self.tx.last_insert_rowid())
    }
    pub fn upsert(&mut self, table: &'static str, key_col: &str, cols: &[(&str, Value)]) -> rusqlite::Result<()> {
        let names: Vec<&str> = cols.iter().map(|c| c.0).collect();
        let marks = vec!["?"; cols.len()].join(", ");
        let set: Vec<String> = names.iter().filter(|n| **n != key_col).map(|n| format!("{n} = excluded.{n}")).collect();
        let sql = format!(
            "INSERT INTO {table} ({}) VALUES ({marks}) ON CONFLICT({key_col}) DO UPDATE SET {} WHERE {}",
            names.join(", "),
            set.join(", "),
            // Skip no-op updates so an unchanged upsert changes no rows and publishes nothing.
            names.iter().filter(|n| **n != key_col).map(|n| format!("{n} IS NOT excluded.{n}")).collect::<Vec<_>>().join(" OR ")
        );
        let n = self.tx.execute(&sql, params_from_iter(cols.iter().map(|c| &c.1)))?;
        if n > 0 {
            self.changed.insert(table);
        }
        Ok(())
    }
    pub fn update(&mut self, table: &'static str, pk_col: &str, pk: Value, cols: &[(&str, Value)]) -> rusqlite::Result<usize> {
        let set: Vec<String> = cols.iter().map(|c| format!("{} = ?", c.0)).collect();
        let changed: Vec<String> = cols.iter().map(|c| format!("{} IS NOT ?", c.0)).collect();
        let sql = format!("UPDATE {table} SET {} WHERE {pk_col} = ? AND ({})", set.join(", "), changed.join(" OR "));
        let mut params: Vec<&Value> = cols.iter().map(|c| &c.1).collect();
        params.push(&pk);
        params.extend(cols.iter().map(|c| &c.1));
        let n = self.tx.execute(&sql, params_from_iter(params))?;
        if n > 0 {
            self.changed.insert(table);
        }
        Ok(n)
    }
    pub fn delete(&mut self, table: &'static str, pk_col: &str, pk: Value) -> rusqlite::Result<usize> {
        let n = self.tx.execute(&format!("DELETE FROM {table} WHERE {pk_col} = ?"), [pk])?;
        if n > 0 {
            self.changed.insert(table);
            if let Some(more) = self.cascades.get(table) {
                self.changed.extend(more.iter().copied());
            }
        }
        Ok(n)
    }
    /// Escape hatch: arbitrary SQL, with the tables it touches declared by the caller.
    pub fn execute(&mut self, sql: &str, params: &[Value], tables: &[&'static str]) -> rusqlite::Result<usize> {
        let n = self.tx.execute(sql, params_from_iter(params.iter()))?;
        if n > 0 {
            self.changed.extend(tables.iter().copied());
        }
        Ok(n)
    }
}

/// Run `f` in a write transaction; publish the changed tables after commit.
pub fn write<T>(cx: &mut App, f: impl FnOnce(&mut Tx) -> rusqlite::Result<T>) -> rusqlite::Result<T> {
    let db = cx.global::<LiveDb>().0.clone();
    let (result, changed) = {
        let mut inner = db.borrow_mut();
        let inner = &mut *inner;
        let tx = inner.conn.transaction()?;
        let mut w = Tx { tx, changed: BTreeSet::new(), cascades: &inner.cascades };
        let result = f(&mut w)?; // early return drops the transaction: rollback, nothing published
        let Tx { tx, changed, .. } = w;
        tx.commit()?;
        inner.stats.writes += 1;
        (result, changed)
    };
    if !changed.is_empty() {
        publish(cx, &changed);
    }
    Ok(result)
}

/// Re-run every live query depending on `tables` in one read transaction, then apply.
pub fn publish(cx: &mut App, tables: &BTreeSet<&'static str>) {
    let db = cx.global::<LiveDb>().0.clone();
    let started = std::time::Instant::now();
    let mut results: Vec<(String, Box<dyn Any>)> = Vec::new();
    {
        let mut inner = db.borrow_mut();
        let inner = &mut *inner;
        inner.stats.publishes += 1;
        inner.conn.execute_batch("BEGIN").expect("begin read");
        for (key, reg) in inner.queries.iter() {
            if reg.tables.iter().any(|t| tables.contains(t)) {
                inner.stats.query_runs += 1;
                match (reg.run)(&inner.conn, &mut inner.interner) {
                    Ok(r) => results.push((key.clone(), r)),
                    Err(e) => log::error!("livedb: query {key} failed: {e}"),
                }
            }
        }
        inner.conn.execute_batch("COMMIT").expect("commit read");
        if let Ok(v) = read_versions(&inner.conn) {
            inner.versions = v;
        }
    }
    let mut gone = Vec::new();
    for (key, result) in results {
        // Take the apply fn out so no RefCell borrow is held while GPUI runs observers.
        let apply = {
            let mut inner = db.borrow_mut();
            inner.queries.get_mut(&key).map(|r| std::mem::replace(&mut r.apply, Box::new(|_, _| Applied::Gone)))
        };
        let Some(apply) = apply else { continue };
        let outcome = apply(result, cx);
        let mut inner = db.borrow_mut();
        match outcome {
            Applied::Notified => inner.stats.notifies += 1,
            Applied::Unchanged => inner.stats.skipped_same_identity += 1,
            Applied::Gone => gone.push(key.clone()),
        }
        if let Some(r) = inner.queries.get_mut(&key) {
            r.apply = apply;
        }
    }
    let mut inner = db.borrow_mut();
    for key in gone {
        inner.queries.remove(&key);
    }
    inner.interner.prune();
    inner.stats.last_publish_us = started.elapsed().as_micros() as u64;
    if std::env::var("SPIKE_TRACE").is_ok() {
        eprintln!("livedb: publish {:?} took {:?} ({} live queries)", tables, started.elapsed(), inner.queries.len());
    }
}

/// Called when another process may have written: compare the trigger-maintained version
/// counters with the last seen ones and publish only the tables that changed.
pub fn check_external(cx: &mut App) {
    let db = cx.global::<LiveDb>().0.clone();
    let changed: BTreeSet<&'static str> = {
        let inner = db.borrow();
        let Ok(now) = read_versions(&inner.conn) else { return };
        let mut changed = BTreeSet::new();
        for reg in inner.queries.values() {
            for t in &reg.tables {
                if now.get(*t) != inner.versions.get(*t) {
                    changed.insert(*t);
                }
            }
        }
        changed
    };
    if !changed.is_empty() {
        db.borrow_mut().stats.external_refreshes += 1;
        publish(cx, &changed);
    }
}

/// Watch the database files with inotify on a background thread; on any modification,
/// hop to the UI thread and run [`check_external`]. Costs nothing while nothing writes.
pub fn watch_external_writes(cx: &mut App) {
    let path = db_path(cx);
    let (tx, rx) = async_channel::bounded::<()>(1);
    std::thread::Builder::new()
        .name("livedb-watch".into())
        .spawn(move || {
            use inotify::{Inotify, WatchMask};
            let mut ino = Inotify::init().expect("inotify");
            let dir = path.parent().unwrap_or(Path::new(".")).to_path_buf();
            ino.watches().add(&dir, WatchMask::MODIFY | WatchMask::CLOSE_WRITE | WatchMask::MOVED_TO).expect("watch");
            let name = path.file_name().unwrap().to_string_lossy().to_string();
            let mut buf = [0u8; 4096];
            loop {
                let Ok(events) = ino.read_events_blocking(&mut buf) else { break };
                let relevant = events.into_iter().any(|e| e.name.map(|n| n.to_string_lossy().starts_with(&name)).unwrap_or(false));
                if relevant {
                    let _ = tx.try_send(()); // coalesce bursts
                }
            }
        })
        .expect("spawn watcher");
    cx.spawn(async move |cx| {
        while rx.recv().await.is_ok() {
            cx.update(check_external);
        }
    })
    .detach();
}
