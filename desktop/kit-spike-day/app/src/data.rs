//! The reactive data layer of specs/10-reactive-data.md, on Day's signals.
//!
//! - One in-process SQLite connection in WAL mode; reads are synchronous.
//! - Every write goes through `Db::write`, which names the tables it touches and, after a
//!   successful commit that changed rows, bumps one version signal per table. A rollback or a
//!   write that changed nothing publishes nothing.
//! - A live query is a `Memo` that reads the version signals of the tables it declares, so it
//!   re-runs only when one of them changes.
//! - Rows are kept in an identity map keyed by (table, primary key). A re-read row that is equal
//!   to the stored one keeps its `Rc`; a result whose rows all kept their identity keeps its own
//!   identity, and the memo's equality gate (pointer equality) then stops the update there.
//! - Writes from another process: a thread blocks on inotify for the database's directory and
//!   pokes the UI thread through a `Setter`; the UI thread compares `PRAGMA data_version` and, if
//!   another connection committed, bumps every table (it cannot know which tables changed).
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};

use day::prelude::*;
use day::reactive::{Effect, Memo};
use rusqlite::{Connection, params};

pub static ROW_BINDINGS_RUN: AtomicU64 = AtomicU64::new(0);
pub static QUERY_RUNS: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Debug, PartialEq)]
pub struct Task {
    pub id: i64,
    pub title: String,
    pub done: bool,
    pub position: i64,
}

/// A query result: equal when it is the same allocation, which is what identity keeping buys.
#[derive(Clone)]
pub struct Rows<T>(pub Rc<Vec<Rc<T>>>);
impl<T> PartialEq for Rows<T> {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

pub struct Db {
    conn: Connection,
    versions: HashMap<&'static str, Signal<u64>>,
    tasks: RefCell<HashMap<i64, Rc<Task>>>,
    data_version: Cell<i64>,
}

pub const TABLES: [&str; 2] = ["tasks", "ui_state"];

impl Db {
    /// Opens (and creates) the database. Call inside the root piece, so the version signals
    /// belong to the window's scope.
    pub fn open(path: &str) -> Rc<Db> {
        let conn = Connection::open(path).expect("open database");
        conn.execute_batch(
            "PRAGMA journal_mode=WAL;
             PRAGMA synchronous=NORMAL;
             CREATE TABLE IF NOT EXISTS tasks (
                 id INTEGER PRIMARY KEY, title TEXT NOT NULL, done INTEGER NOT NULL DEFAULT 0,
                 position INTEGER NOT NULL DEFAULT 0);
             CREATE TABLE IF NOT EXISTS ui_state (key TEXT PRIMARY KEY, value TEXT NOT NULL);",
        )
        .expect("schema");
        let n: i64 = conn.query_row("SELECT count(*) FROM tasks", [], |r| r.get(0)).unwrap();
        if n == 0 {
            for (i, t) in ["Read the Day docs", "Build the demo", "Measure it", "Write it up"]
                .iter()
                .enumerate()
            {
                conn.execute(
                    "INSERT INTO tasks (title, done, position) VALUES (?1, 0, ?2)",
                    params![t, i as i64 + 1],
                )
                .unwrap();
            }
        }
        let dv: i64 = conn.query_row("PRAGMA data_version", [], |r| r.get(0)).unwrap();
        let versions = TABLES.iter().map(|t| (*t, Signal::new(0u64))).collect();
        let db = Rc::new(Db {
            conn,
            versions,
            tasks: RefCell::new(HashMap::new()),
            data_version: Cell::new(dv),
        });
        watch_other_writers(db.clone(), path);
        db
    }

    fn version(&self, table: &str) -> u64 {
        self.versions[table].get()
    }

    fn publish(&self, tables: &[&'static str]) {
        day::reactive::batch(|| {
            for t in tables {
                self.versions[t].update(|v| *v += 1);
            }
        });
    }

    /// The one write path: a transaction, then one publication per touched table if any row
    /// changed. `f` returns the number of rows it changed.
    pub fn write(
        &self,
        tables: &[&'static str],
        f: impl FnOnce(&Connection) -> rusqlite::Result<usize>,
    ) -> rusqlite::Result<usize> {
        self.conn.execute_batch("BEGIN IMMEDIATE")?;
        match f(&self.conn) {
            Ok(n) => {
                self.conn.execute_batch("COMMIT")?;
                if n > 0 {
                    self.publish(tables);
                }
                Ok(n)
            }
            Err(e) => {
                let _ = self.conn.execute_batch("ROLLBACK");
                Err(e)
            }
        }
    }

    /// Another connection committed if `data_version` moved.
    fn check_external(&self) {
        let dv: i64 = self
            .conn
            .query_row("PRAGMA data_version", [], |r| r.get(0))
            .unwrap_or(0);
        let old = self.data_version.replace(dv);
        if std::env::var_os("DEMO_TRACE").is_some() {
            eprintln!("trace external check: data_version {old} -> {dv}");
        }
        if dv != old {
            self.publish(&TABLES);
        }
    }

    /// Live query on `tasks`, ordered, with an optional title filter. Depends on `tasks` only.
    pub fn live_tasks(self: &Rc<Self>, filter: impl Fn() -> String + 'static) -> Memo<Rows<Task>> {
        let db = self.clone();
        let last: RefCell<Option<Rows<Task>>> = RefCell::new(None);
        Memo::new(move || {
            db.version("tasks");
            let pat = filter();
            QUERY_RUNS.fetch_add(1, Ordering::Relaxed);
            let mut stmt = db
                .conn
                .prepare_cached(
                    "SELECT id, title, done, position FROM tasks
                     WHERE (?1 = '' OR title LIKE '%' || ?1 || '%') ORDER BY position, id",
                )
                .unwrap();
            let mut cache = db.tasks.borrow_mut();
            let rows: Vec<Rc<Task>> = stmt
                .query_map([pat], |r| {
                    Ok(Task {
                        id: r.get(0)?,
                        title: r.get(1)?,
                        done: r.get::<_, i64>(2)? != 0,
                        position: r.get(3)?,
                    })
                })
                .unwrap()
                .map(|t| {
                    let t = t.unwrap();
                    match cache.get(&t.id) {
                        Some(old) if **old == t => old.clone(),
                        _ => {
                            let rc = Rc::new(t);
                            cache.insert(rc.id, rc.clone());
                            rc
                        }
                    }
                })
                .collect();
            let mut last = last.borrow_mut();
            if let Some(prev) = last.as_ref() {
                if prev.0.len() == rows.len()
                    && prev.0.iter().zip(&rows).all(|(a, b)| Rc::ptr_eq(a, b))
                {
                    return prev.clone();
                }
            }
            let out = Rows(Rc::new(rows));
            *last = Some(out.clone());
            out
        })
    }

    pub fn ui_get(self: &Rc<Self>, key: &'static str) -> Memo<Option<String>> {
        let db = self.clone();
        Memo::new(move || {
            db.version("ui_state");
            db.conn
                .query_row("SELECT value FROM ui_state WHERE key = ?1", [key], |r| r.get(0))
                .ok()
        })
    }

    // Domain writes: plain functions over the wrapper.
    pub fn add_task(&self, title: &str) {
        let _ = self.write(&["tasks"], |c| {
            c.execute(
                "INSERT INTO tasks (title, position)
                 VALUES (?1, (SELECT coalesce(max(position), 0) + 1 FROM tasks))",
                [title],
            )
        });
    }
    pub fn toggle_task(&self, id: i64) {
        let _ = self.write(&["tasks"], |c| {
            c.execute("UPDATE tasks SET done = 1 - done WHERE id = ?1", [id])
        });
    }
    pub fn delete_task(&self, id: i64) {
        let _ = self.write(&["tasks"], |c| c.execute("DELETE FROM tasks WHERE id = ?1", [id]));
    }
}

/// Block on inotify in a thread; wake the UI thread only when the database files change.
fn watch_other_writers(db: Rc<Db>, path: &str) {
    let poke = Signal::new(0u64);
    let setter = poke.setter();
    let path = std::path::PathBuf::from(path);
    let dir = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| ".".into());
    let name = path.file_name().unwrap().to_string_lossy().into_owned();
    std::thread::Builder::new()
        .name("db-watch".into())
        .spawn(move || {
            let Ok(mut ino) = inotify::Inotify::init() else { return };
            if ino
                .watches()
                .add(&dir, inotify::WatchMask::MODIFY | inotify::WatchMask::CLOSE_WRITE)
                .is_err()
            {
                return;
            }
            let mut buf = [0u8; 4096];
            let n = AtomicU64::new(0);
            loop {
                let Ok(events) = ino.read_events_blocking(&mut buf) else { return };
                let mut ours = false;
                for e in events {
                    if let Some(f) = e.name {
                        if f.to_string_lossy().starts_with(&name) {
                            ours = true;
                        }
                    }
                }
                if ours {
                    setter.set(n.fetch_add(1, Ordering::Relaxed) + 1);
                }
            }
        })
        .expect("watch thread");
    Effect::new(move || {
        if poke.get() == 0 {
            return;
        }
        db.check_external();
        // inotify can report the first WAL write of another process's transaction before its
        // commit frame lands; look once more shortly after.
        let db = db.clone();
        day::task(async move {
            day::sleep(30).await;
            db.check_external();
        });
    });
}
