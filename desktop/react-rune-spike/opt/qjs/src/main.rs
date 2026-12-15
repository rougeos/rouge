//! qjs-rune: the React-on-Rune app bundle on QuickJS-ng, embedded in the Rust host.
//!
//!   qjs-rune --bundle dist-opt/app-qjs.mjs [--size 800x600] [-- rune flags...]
//!
//! Threads: Rune on the main thread (`rune_react_host::embed::run`, as macOS requires), the
//! JavaScript engine on a second thread with a small event loop: it delivers Rune's events,
//! probe-socket lines and file-watch events, runs due timers and promise jobs, then sleeps until
//! the next message or timer. What Node gave the app (fs, path, net, sqlite, process, timers) is
//! provided by `prelude.js` over the `__host` functions below and by the shims in `opt/qjs/shims`.

mod common;

use common::{Dbs, Msg, Socks};
use rquickjs::{CatchResultExt, Context, Ctx, Function, Module, Object, Runtime};
use rune_react_host::embed;
use std::cell::RefCell;
use std::io::Write;
use std::rc::Rc;
use std::sync::Mutex;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::time::{Duration, Instant};

const PRELUDE: &str = include_str!("prelude.js");

fn main() {
    let launched = common::epoch_ms();
    let a = common::args("dist-opt/app-qjs.mjs");
    // SAFETY: no other thread exists yet.
    unsafe { std::env::set_var("RR_LAUNCHED_AT", format!("{}", launched as u64)) };
    let (tx, rx) = channel::<Msg>();
    let bundle = a.bundle.clone();
    std::thread::Builder::new()
        .name("qjs".into())
        .stack_size(8 << 20)
        .spawn(move || js_thread(bundle, tx, rx))
        .expect("js thread");
    let title = std::env::var("RR_TITLE").unwrap_or_else(|_| "React on Rune".into());
    embed::run(&title, a.w, a.h, a.rune); // blocks until the window closes
    std::process::exit(0);
}

fn js_err(e: String) -> rquickjs::Error {
    rquickjs::Error::new_from_js_message("host", "call", e)
}

fn js_thread(bundle: String, tx: Sender<Msg>, rx: Receiver<Msg>) {
    let source = std::fs::read_to_string(&bundle).expect("read bundle");
    let rt = Runtime::new().expect("runtime");
    rt.set_max_stack_size(4 << 20);
    let ctx = Context::full(&rt).expect("context");
    let start = Instant::now();
    let dbs: Rc<RefCell<Dbs>> = Rc::default();
    let socks: Socks = Default::default();

    ctx.with(|ctx| {
        let host = Object::new(ctx.clone()).unwrap();
        macro_rules! f {
            ($name:expr, $func:expr) => {
                host.set($name, Function::new(ctx.clone(), $func).unwrap()).unwrap();
            };
        }
        f!("now", move || start.elapsed().as_secs_f64() * 1000.0);
        f!("epochMs", common::epoch_ms);
        f!("write", |fd: i32, s: String| {
            if fd == 1 { let _ = std::io::stdout().write_all(s.as_bytes()); } else { let _ = std::io::stderr().write_all(s.as_bytes()); }
        });
        f!("env", |k: String| std::env::var(k).ok());
        f!("pid", std::process::id);
        f!("exit", |c: i32| -> () { std::process::exit(c) });
        f!("cpuUsage", || -> Vec<f64> { common::cpu_usage().to_vec() });
        f!("rss", common::rss);
        f!("readFile", |p: String| -> Option<String> { std::fs::read_to_string(p).ok() });
        f!("exists", |p: String| std::path::Path::new(&p).exists());
        f!("unlink", |p: String| { let _ = std::fs::remove_file(p); });
        f!("cwd", common::cwd);
        f!("heapBytes", |ctx: Ctx| -> f64 {
            // SAFETY: the runtime of the current context, on its own thread.
            unsafe {
                let rt = rquickjs::qjs::JS_GetRuntime(ctx.as_raw().as_ptr());
                let mut u: rquickjs::qjs::JSMemoryUsage = std::mem::zeroed();
                rquickjs::qjs::JS_ComputeMemoryUsage(rt, &mut u);
                u.memory_used_size as f64
            }
        });
        f!("gc", |ctx: Ctx| unsafe { rquickjs::qjs::JS_RunGC(rquickjs::qjs::JS_GetRuntime(ctx.as_raw().as_ptr())) });
        // The Rune host's calls (PROTOCOL.md); `run` is the main thread's, above.
        {
            let tx = tx.clone();
            f!("connect", move || -> rquickjs::Result<()> {
                let tx = Mutex::new(tx.clone());
                embed::set_sink(move |s| { let _ = tx.lock().unwrap().send(Msg::Event(s)); });
                if embed::wait_ready(10) { Ok(()) } else { Err(js_err("the Rune window did not start".into())) }
            });
        }
        f!("apply", |batch: String| -> f64 { embed::apply(&batch).map(|n| n as f64).unwrap_or_else(|e| { eprintln!("apply: {e}"); -1.0 }) });
        f!("request", |req: String| -> String { embed::request(&req).unwrap_or_else(|e| format!("{{\"error\":{:?}}}", e)) });
        f!("quit", embed::quit);
        {
            let dbs = dbs.clone();
            f!("dbOpen", move |path: String| -> rquickjs::Result<f64> { dbs.borrow_mut().open(&path).map(|h| h as f64).map_err(js_err) });
        }
        {
            let dbs = dbs.clone();
            f!("dbExec", move |h: u32, sql: String| -> rquickjs::Result<()> { dbs.borrow().exec(h, &sql).map_err(js_err) });
        }
        {
            let dbs = dbs.clone();
            f!("dbRun", move |h: u32, sql: String, p: String| -> rquickjs::Result<f64> { dbs.borrow().run(h, &sql, &p).map_err(js_err) });
        }
        {
            let dbs = dbs.clone();
            f!("dbAll", move |h: u32, sql: String, p: String| -> rquickjs::Result<String> { dbs.borrow().all(h, &sql, &p).map_err(js_err) });
        }
        {
            let tx = tx.clone();
            let next = Rc::new(RefCell::new(0u32));
            f!("watch", move |dir: String| -> f64 {
                let id = { let mut n = next.borrow_mut(); *n += 1; *n };
                common::watch(dir, id, tx.clone());
                id as f64
            });
        }
        {
            let (tx, socks) = (tx.clone(), socks.clone());
            f!("listen", move |path: String| common::listen(&path, tx.clone(), socks.clone()));
        }
        {
            let socks = socks.clone();
            f!("sockWrite", move |id: u32, s: String| common::sock_write(&socks, id, &s));
        }
        ctx.globals().set("__host", host).unwrap();
        ctx.eval::<(), _>(PRELUDE).catch(&ctx).expect("prelude");
        match Module::evaluate(ctx.clone(), bundle.clone(), source).catch(&ctx) {
            Ok(p) => ctx.globals().set("__mainPromise", p).unwrap(),
            Err(e) => { eprintln!("bundle: {e}"); std::process::exit(1) }
        }
    });
    run_loop(&ctx, rx);
}

fn run_loop(ctx: &Context, rx: Receiver<Msg>) {
    let mut msgs: Vec<Msg> = Vec::new();
    loop {
        while let Ok(m) = rx.try_recv() {
            msgs.push(m);
        }
        let batch = common::split(std::mem::take(&mut msgs));
        ctx.with(|ctx| {
            let tick: Function = ctx.globals().get("__hostTick").unwrap();
            if let Err(e) = tick.call::<_, ()>(batch).catch(&ctx) {
                eprintln!("tick: {e}");
            }
            // Drain the promise-job queue; a throwing job is reported and the rest still run.
            while let Err(e) = ctx.drain_jobs() {
                eprintln!("job error: {e:?}");
            }
        });
        let next: f64 = ctx.with(|ctx| {
            let f: Function = ctx.globals().get("__hostNext").unwrap();
            f.call(()).unwrap_or(-1.0)
        });
        let got = if next < 0.0 { rx.recv().map_err(|_| RecvTimeoutError::Disconnected) } else { rx.recv_timeout(Duration::from_secs_f64(next / 1000.0)) };
        match got {
            Ok(m) => msgs.push(m),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }
}
