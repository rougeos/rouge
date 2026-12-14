//! SQLite for the spike's TSX: one connection in the app's process, synchronous reads and writes
//! (they run inside the TSX call), and a promise that resolves when another process commits to the
//! same database. The live-query layer itself (tables, row identity) is TSX: `src/db.ts`.
//!
//! The values cross as JSON strings: the module macro's supported argument types were not explored
//! in the time box, and JSON keeps the boundary to `String` and `f64`.

use std::{
    path::PathBuf,
    sync::{Mutex, OnceLock},
};

use inotify::{Inotify, WatchMask};
use nsh_core::prelude::*;
use rusqlite::{Connection, types::ValueRef};

#[native_module("kit-sqlite")]
fn native(registry: &mut Registry) {
    registry.module::<Sql>();
}

struct State {
    conn: Connection,
    file: String,
}

fn state() -> &'static Mutex<Option<State>> {
    static S: OnceLock<Mutex<Option<State>>> = OnceLock::new();
    S.get_or_init(|| Mutex::new(None))
}

/// The inotify instance on the database's directory, made once at `open` so that no change is
/// missed between two `wait_change` calls (the kernel queues events meanwhile).
fn watcher() -> &'static Mutex<Option<Inotify>> {
    static W: OnceLock<Mutex<Option<Inotify>>> = OnceLock::new();
    W.get_or_init(|| Mutex::new(None))
}

fn params_of(json: &str) -> Result<Vec<rusqlite::types::Value>, String> {
    if json.is_empty() {
        return Ok(vec![]);
    }
    let v: serde_json::Value = serde_json::from_str(json).map_err(|e| e.to_string())?;
    let arr = v.as_array().ok_or("params must be a JSON array")?;
    Ok(arr
        .iter()
        .map(|p| match p {
            serde_json::Value::Null => rusqlite::types::Value::Null,
            serde_json::Value::Bool(b) => rusqlite::types::Value::Integer(*b as i64),
            serde_json::Value::Number(n) => match n.as_i64() {
                Some(i) => rusqlite::types::Value::Integer(i),
                None => rusqlite::types::Value::Real(n.as_f64().unwrap_or(0.0)),
            },
            serde_json::Value::String(s) => rusqlite::types::Value::Text(s.clone()),
            other => rusqlite::types::Value::Text(other.to_string()),
        })
        .collect())
}

/// SQLite in the app's process.
#[module]
pub struct Sql;

#[module]
impl Sql {
    /// Opens the database (WAL mode): `path`, else `$APP_DB`, else `tasks.db` in the app's data
    /// directory. Returns the path opened.
    pub fn open(path: String) -> Result<String, String> {
        let file = if !path.is_empty() {
            PathBuf::from(path)
        } else if let Ok(p) = std::env::var("APP_DB")
            && !p.is_empty()
        {
            PathBuf::from(p)
        } else {
            let dir = nsh_core::data_dir().ok_or("no data directory")?;
            std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
            dir.join("tasks.db")
        };
        let conn = Connection::open(&file).map_err(|e| e.to_string())?;
        conn.execute_batch("PRAGMA journal_mode=WAL; PRAGMA synchronous=NORMAL; PRAGMA foreign_keys=ON;")
            .map_err(|e| e.to_string())?;
        let dir = file.parent().map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."));
        let ino = Inotify::init().map_err(|e| e.to_string())?;
        ino.watches()
            .add(&dir, WatchMask::MODIFY | WatchMask::CLOSE_WRITE | WatchMask::MOVED_TO | WatchMask::CREATE)
            .map_err(|e| e.to_string())?;
        *watcher().lock().unwrap() = Some(ino);
        let name = file.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        *state().lock().unwrap() = Some(State { conn, file: name });
        Ok(file.to_string_lossy().into_owned())
    }

    /// Runs a read and returns its rows as a JSON array of objects.
    pub fn query(sql: String, params: String) -> Result<String, String> {
        let guard = state().lock().unwrap();
        let st = guard.as_ref().ok_or("database not open")?;
        let mut stmt = st.conn.prepare_cached(&sql).map_err(|e| e.to_string())?;
        let names: Vec<String> = stmt.column_names().iter().map(|s| s.to_string()).collect();
        let ps = params_of(&params)?;
        let mut rows = stmt.query(rusqlite::params_from_iter(ps.iter())).map_err(|e| e.to_string())?;
        let mut out = String::with_capacity(4096);
        out.push('[');
        let mut first = true;
        while let Some(row) = rows.next().map_err(|e| e.to_string())? {
            if !first {
                out.push(',');
            }
            first = false;
            let mut obj = serde_json::Map::with_capacity(names.len());
            for (i, n) in names.iter().enumerate() {
                let v = match row.get_ref(i).map_err(|e| e.to_string())? {
                    ValueRef::Null => serde_json::Value::Null,
                    ValueRef::Integer(x) => serde_json::Value::from(x),
                    ValueRef::Real(x) => serde_json::Value::from(x),
                    ValueRef::Text(t) => serde_json::Value::from(String::from_utf8_lossy(t).into_owned()),
                    ValueRef::Blob(_) => serde_json::Value::Null,
                };
                obj.insert(n.clone(), v);
            }
            out.push_str(&serde_json::Value::Object(obj).to_string());
        }
        out.push(']');
        Ok(out)
    }

    /// Runs one write; returns the number of rows it changed.
    pub fn exec(sql: String, params: String) -> Result<f64, String> {
        let guard = state().lock().unwrap();
        let st = guard.as_ref().ok_or("database not open")?;
        let ps = params_of(&params)?;
        let n = st
            .conn
            .prepare_cached(&sql)
            .and_then(|mut s| s.execute(rusqlite::params_from_iter(ps.iter())))
            .map_err(|e| e.to_string())?;
        Ok(n as f64)
    }

    /// Runs several statements (schema, BEGIN / COMMIT / ROLLBACK).
    pub fn batch(sql: String) -> Result<bool, String> {
        let guard = state().lock().unwrap();
        let st = guard.as_ref().ok_or("database not open")?;
        st.conn.execute_batch(&sql).map_err(|e| e.to_string())?;
        Ok(true)
    }

    /// `PRAGMA data_version`: changes only when another connection commits.
    pub fn data_version() -> Result<f64, String> {
        let guard = state().lock().unwrap();
        let st = guard.as_ref().ok_or("database not open")?;
        st.conn
            .query_row("PRAGMA data_version", [], |r| r.get::<_, i64>(0))
            .map(|v| v as f64)
            .map_err(|e| e.to_string())
    }

    /// Resolves when the database's files change on disk (any writer, this process included); the
    /// caller then compares `data_version` to tell another process's commit from its own.
    pub async fn wait_change() -> Result<bool, String> {
        blocking(|| {
            let file = state().lock().unwrap().as_ref().map(|s| s.file.clone()).unwrap_or_default();
            let mut buf = [0u8; 4096];
            loop {
                let mut guard = watcher().lock().unwrap();
                let ino = guard.as_mut().ok_or("database not open")?;
                let events = ino.read_events_blocking(&mut buf).map_err(|e| e.to_string())?;
                for e in events {
                    if let Some(n) = e.name
                        && n.to_string_lossy().starts_with(&file)
                    {
                        return Ok(true);
                    }
                }
            }
        })
        .await
        .map_err(|e| format!("{e:?}"))?
    }
}
