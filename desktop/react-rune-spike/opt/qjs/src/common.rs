//! What an embedded-engine host provides besides the engine, shared by the QuickJS-ng host
//! (opt/qjs) and the JavaScriptCore host (opt/jsc): arguments, the JavaScript thread's messages,
//! process figures, SQLite, a folder watch and the probe socket.

use rusqlite::{Connection, types::Value as SqlValue};
use serde_json::{Map, Value};
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

/// What wakes the JavaScript thread.
pub enum Msg {
    /// A Rune event (JSON).
    Event(String),
    /// A line from a probe-socket connection.
    Line(u32, String),
    /// A file changed in a watched folder.
    Watch(u32, String),
}

pub fn epoch_ms() -> f64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs_f64() * 1000.0).unwrap_or(0.0)
}

/// `--bundle B --size WxH -- <rune flags>`, as dev/launch.mjs takes them.
pub struct Args {
    pub bundle: String,
    pub w: f32,
    pub h: f32,
    pub rune: Vec<String>,
}

pub fn args(default_bundle: &str) -> Args {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    let dd = argv.iter().position(|a| a == "--");
    let (own, rune) = match dd { Some(i) => (argv[..i].to_vec(), argv[i + 1..].to_vec()), None => (argv.clone(), vec![]) };
    let opt = |k: &str, d: &str| own.iter().position(|a| a == k).and_then(|i| own.get(i + 1).cloned()).unwrap_or_else(|| d.to_string());
    let size = opt("--size", "1000x760");
    let (w, h) = size.split_once('x').map(|(a, b)| (a.parse().unwrap_or(1000.0), b.parse().unwrap_or(760.0))).unwrap_or((1000.0, 760.0));
    Args { bundle: opt("--bundle", default_bundle), w, h, rune }
}

/// User and system CPU time of the process, in microseconds.
pub fn cpu_usage() -> [f64; 2] {
    // SAFETY: plain getrusage on this process.
    let mut ru: libc::rusage = unsafe { std::mem::zeroed() };
    unsafe { libc::getrusage(libc::RUSAGE_SELF, &mut ru) };
    [ru.ru_utime.tv_sec as f64 * 1e6 + ru.ru_utime.tv_usec as f64, ru.ru_stime.tv_sec as f64 * 1e6 + ru.ru_stime.tv_usec as f64]
}

pub fn rss() -> f64 {
    let s = std::fs::read_to_string("/proc/self/statm").unwrap_or_default();
    s.split_whitespace().nth(1).and_then(|x| x.parse::<f64>().ok()).unwrap_or(0.0) * 4096.0
}

pub fn cwd() -> String {
    std::env::current_dir().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default()
}

// ------------------------------------------------------------------------------- SQLite

/// Synchronous SQLite (rusqlite, bundled SQLite); rows and parameters cross as JSON.
#[derive(Default)]
pub struct Dbs(Vec<Connection>);

impl Dbs {
    pub fn open(&mut self, path: &str) -> Result<u32, String> {
        let c = Connection::open(path).map_err(|e| e.to_string())?;
        c.set_prepared_statement_cache_capacity(64);
        self.0.push(c);
        Ok((self.0.len() - 1) as u32)
    }
    pub fn exec(&self, h: u32, sql: &str) -> Result<(), String> {
        self.0[h as usize].execute_batch(sql).map_err(|e| e.to_string())
    }
    pub fn run(&self, h: u32, sql: &str, params: &str) -> Result<f64, String> {
        self.0[h as usize].prepare_cached(sql).and_then(|mut s| s.execute(rusqlite::params_from_iter(to_params(params))))
            .map(|n| n as f64).map_err(|e| e.to_string())
    }
    pub fn all(&self, h: u32, sql: &str, params: &str) -> Result<String, String> {
        query(&self.0[h as usize], sql, params).map_err(|e| e.to_string())
    }
}

fn query(c: &Connection, sql: &str, params: &str) -> rusqlite::Result<String> {
    let mut s = c.prepare_cached(sql)?;
    let names: Vec<String> = s.column_names().into_iter().map(String::from).collect();
    let mut rows = s.query(rusqlite::params_from_iter(to_params(params)))?;
    let mut out = Vec::new();
    while let Some(r) = rows.next()? {
        let mut o = Map::new();
        for (i, n) in names.iter().enumerate() {
            let v: SqlValue = r.get(i)?;
            o.insert(n.clone(), match v {
                SqlValue::Null => Value::Null,
                SqlValue::Integer(i) => i.into(),
                SqlValue::Real(f) => f.into(),
                SqlValue::Text(t) => t.into(),
                SqlValue::Blob(_) => Value::Null,
            });
        }
        out.push(Value::Object(o));
    }
    Ok(Value::Array(out).to_string())
}

fn to_params(json: &str) -> Vec<SqlValue> {
    let v: Vec<Value> = serde_json::from_str(json).unwrap_or_default();
    v.into_iter()
        .map(|x| match x {
            Value::Null => SqlValue::Null,
            Value::Bool(b) => SqlValue::Integer(b as i64),
            Value::Number(n) => n.as_i64().map(SqlValue::Integer).unwrap_or(SqlValue::Real(n.as_f64().unwrap_or(0.0))),
            Value::String(s) => SqlValue::Text(s),
            other => SqlValue::Text(other.to_string()),
        })
        .collect()
}

// ------------------------------------------------------------------------------- watch and probe

/// Watch a folder (inotify) on a thread of its own; changes are posted to the JavaScript thread.
pub fn watch(dir: String, id: u32, tx: Sender<Msg>) {
    let tx = Mutex::new(tx);
    std::thread::Builder::new().name("js-watch".into()).spawn(move || {
        let Ok(mut ino) = inotify::Inotify::init() else { return };
        use inotify::WatchMask as M;
        if ino.watches().add(&dir, M::MODIFY | M::CREATE | M::CLOSE_WRITE | M::MOVED_TO).is_err() { return }
        let mut buf = [0u8; 4096];
        while let Ok(evs) = ino.read_events_blocking(&mut buf) {
            for e in evs {
                let name = e.name.map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                let _ = tx.lock().unwrap().send(Msg::Watch(id, name));
            }
        }
    }).ok();
}

pub type Socks = Arc<Mutex<HashMap<u32, UnixStream>>>;

/// A Unix-socket server: each line read is posted to the JavaScript thread with its connection.
pub fn listen(path: &str, tx: Sender<Msg>, socks: Socks) {
    let _ = std::fs::remove_file(path);
    let Ok(l) = UnixListener::bind(path) else { eprintln!("listen {path} failed"); return };
    let tx = Mutex::new(tx);
    std::thread::Builder::new().name("js-listen".into()).spawn(move || {
        let mut id = 0u32;
        for s in l.incoming().flatten() {
            id += 1;
            let my = id;
            if let Ok(w) = s.try_clone() { socks.lock().unwrap().insert(my, w); }
            let tx = tx.lock().unwrap().clone();
            std::thread::Builder::new().name("js-conn".into()).spawn(move || {
                for line in BufReader::new(s).lines().map_while(Result::ok) {
                    if tx.send(Msg::Line(my, line)).is_err() { break }
                }
            }).ok();
        }
    }).ok();
}

pub fn sock_write(socks: &Socks, id: u32, s: &str) {
    if let Some(w) = socks.lock().unwrap().get_mut(&id) { let _ = w.write_all(s.as_bytes()); }
}

/// Split a batch of messages into what `__hostTick(events, lines, watches)` takes.
pub fn split(batch: Vec<Msg>) -> (Vec<String>, Vec<Vec<String>>, Vec<Vec<String>>) {
    let (mut ev, mut lines, mut watch) = (Vec::new(), Vec::new(), Vec::new());
    for m in batch {
        match m {
            Msg::Event(s) => ev.push(s),
            Msg::Line(id, l) => lines.push(vec![id.to_string(), l]),
            Msg::Watch(id, f) => watch.push(vec![id.to_string(), f]),
        }
    }
    (ev, lines, watch)
}
