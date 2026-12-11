//! qjs-host: runs a React bundle on QuickJS-ng with the same Rust UI core as the Node addon.
//! Usage: qjs-host <bundle.mjs>
//!
//! The JS thread is this process's main thread: a loop that delivers UI events, runs due
//! timers and pending promise jobs, then sleeps until the next event or timer.

use react_blitz::core::{self, WindowOptions};
use rquickjs::{CatchResultExt, Context, Function, Module, Object, Runtime};
use rusqlite::{Connection, types::Value as SqlValue};
use serde_json::{Map, Value};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const SHIM: &str = include_str!("shim.js");

fn main() {
    let path = std::env::args().nth(1).expect("usage: qjs-host <bundle.mjs>");
    let source = std::fs::read_to_string(&path).expect("read bundle");
    let rt = Runtime::new().expect("runtime");
    rt.set_max_stack_size(4 * 1024 * 1024);
    let ctx = Context::full(&rt).expect("context");

    let (tx, rx) = channel::<String>();
    let ui: Rc<RefCell<Option<core::UiHandle>>> = Rc::default();
    let dbs: Rc<RefCell<Vec<Connection>>> = Rc::default();
    let start = Instant::now();

    ctx.with(|ctx| {
        let host = Object::new(ctx.clone()).unwrap();
        fn set<'js>(o: &Object<'js>, name: &str, func: Function<'js>) {
            o.set(name, func).unwrap();
        }
        let f = set;
        f(&host, "now", Function::new(ctx.clone(), move || start.elapsed().as_secs_f64() * 1000.0).unwrap());
        f(&host, "epochMs", Function::new(ctx.clone(), || {
            SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs_f64() * 1000.0
        }).unwrap());
        f(&host, "print", Function::new(ctx.clone(), |s: String| println!("{s}")).unwrap());
        f(&host, "eprint", Function::new(ctx.clone(), |s: String| eprintln!("{s}")).unwrap());
        f(&host, "env", Function::new(ctx.clone(), |k: String| std::env::var(k).ok()).unwrap());
        f(&host, "pid", Function::new(ctx.clone(), || std::process::id()).unwrap());
        f(&host, "exit", Function::new(ctx.clone(), |c: i32| -> () { std::process::exit(c) }).unwrap());
        {
            let ui = ui.clone();
            let tx = tx.clone();
            f(&host, "start", Function::new(ctx.clone(), move |title: String, w: u32, h: u32| {
                let tx = tx.clone();
                let sink: core::EventSink = Box::new(move |s| {
                    let _ = tx.send(s);
                });
                let handle = core::start_ui_thread(WindowOptions { title, width: w, height: h }, sink).expect("ui");
                *ui.borrow_mut() = Some(handle);
            }).unwrap());
        }
        {
            let ui = ui.clone();
            f(&host, "apply", Function::new(ctx.clone(), move |batch: String| {
                if let Some(u) = ui.borrow().as_ref() {
                    u.apply(batch);
                }
            }).unwrap());
        }
        {
            let ui = ui.clone();
            f(&host, "request", Function::new(ctx.clone(), move |req: String| -> String {
                ui.borrow().as_ref().map(|u| u.request(req).unwrap_or_default()).unwrap_or_default()
            }).unwrap());
        }
        {
            let dbs = dbs.clone();
            f(&host, "dbOpen", Function::new(ctx.clone(), move |path: String| -> u32 {
                let c = Connection::open(path).expect("open db");
                let mut d = dbs.borrow_mut();
                d.push(c);
                (d.len() - 1) as u32
            }).unwrap());
        }
        {
            let dbs = dbs.clone();
            f(&host, "dbExec", Function::new(ctx.clone(), move |h: u32, sql: String| {
                if let Err(e) = dbs.borrow()[h as usize].execute_batch(&sql) {
                    eprintln!("sqlite: {e}");
                }
            }).unwrap());
        }
        {
            let dbs = dbs.clone();
            f(&host, "dbRun", Function::new(ctx.clone(), move |h: u32, sql: String, params: String| -> f64 {
                let d = dbs.borrow();
                let c = &d[h as usize];
                let p = to_params(&params);
                match c.prepare_cached(&sql).and_then(|mut s| s.execute(rusqlite::params_from_iter(p))) {
                    Ok(n) => n as f64,
                    Err(e) => {
                        eprintln!("sqlite: {e}");
                        0.0
                    }
                }
            }).unwrap());
        }
        {
            let dbs = dbs.clone();
            f(&host, "dbAll", Function::new(ctx.clone(), move |h: u32, sql: String, params: String| -> String {
                let d = dbs.borrow();
                let c = &d[h as usize];
                let p = to_params(&params);
                let run = || -> rusqlite::Result<Vec<Value>> {
                    let mut s = c.prepare_cached(&sql)?;
                    let names: Vec<String> = s.column_names().into_iter().map(String::from).collect();
                    let mut rows = s.query(rusqlite::params_from_iter(p))?;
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
                    Ok(out)
                };
                match run() {
                    Ok(v) => Value::Array(v).to_string(),
                    Err(e) => {
                        eprintln!("sqlite: {e}");
                        "[]".into()
                    }
                }
            }).unwrap());
        }
        ctx.globals().set("__host", host).unwrap();
        ctx.eval::<(), _>(SHIM).catch(&ctx).expect("shim");
        let promise = Module::evaluate(ctx.clone(), path.clone(), source).catch(&ctx).expect("module");
        // Keep the module's top-level promise; errors surface when jobs run.
        ctx.globals().set("__mainPromise", promise).unwrap();
    });

    run_loop(&rt, &ctx, rx);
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

fn run_loop(_rt: &Runtime, ctx: &Context, rx: Receiver<String>) {
    let mut events: Vec<String> = Vec::new();
    loop {
        while let Ok(e) = rx.try_recv() {
            events.push(e);
        }
        ctx.with(|ctx| {
            let tick: Function = ctx.globals().get("__hostTick").unwrap();
            let batch = std::mem::take(&mut events);
            if let Err(e) = tick.call::<_, ()>((batch,)).catch(&ctx) {
                eprintln!("tick: {e}");
            }
        });
        ctx.with(|ctx| {
            // Drain the promise-job queue; a throwing job is reported and the rest still run.
            while let Err(e) = ctx.drain_jobs() {
                eprintln!("job error: {e:?}");
            }
        });
        let next: f64 = ctx.with(|ctx| {
            let f: Function = ctx.globals().get("__hostNext").unwrap();
            f.call(()).unwrap_or(-1.0)
        });
        let got = if next < 0.0 {
            rx.recv().map_err(|_| RecvTimeoutError::Disconnected)
        } else {
            rx.recv_timeout(Duration::from_secs_f64(next / 1000.0))
        };
        match got {
            Ok(e) => events.push(e),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => {
                if next < 0.0 {
                    break;
                }
            }
        }
    }
}
