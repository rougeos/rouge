//! jsc-rune: the React-on-Rune app bundle on JavaScriptCore (Fedora's javascriptcoregtk-6.0,
//! with its JIT), embedded in the Rust host. The same design as opt/qjs: Rune on the main thread,
//! the engine on a second thread with a small event loop, the same `__host` functions and
//! prelude, the same shims. JavaScriptCore's embedding API evaluates classic scripts, so the
//! bundle is an IIFE (opt/dev/build-opt.mjs --target qjs --format iife).
//!
//!   jsc-rune --bundle dist-opt/app-jsc.js [--size 800x600] [-- rune flags...]

#[path = "../../qjs/src/common.rs"]
mod common;

use common::{Dbs, Msg, Socks};
use rune_react_host::embed;
use serde_json::{Value, json};
use std::cell::RefCell;
use std::ffi::{CStr, CString, c_char};
use std::io::Write;
use std::sync::Mutex;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::time::{Duration, Instant};

const PRELUDE: &str = include_str!("../../qjs/src/prelude.js");
// `__host` over the three native functions; dbAll and request return raw strings, the rest JSON.
const PRE: &str = r#"(() => {
  const raw = new Set(["dbAll", "request"]);
  const host = { now: () => __hostNow(), apply: (b) => __hostApply(b) };
  globalThis.__host = new Proxy(host, { get: (t, name) => t[name] ?? (t[name] = (...a) => {
    const r = __hostCall(name, JSON.stringify(a));
    return raw.has(name) ? r : JSON.parse(r);
  }) });
  globalThis.__hostTickJson = (s) => { const [e, l, w] = JSON.parse(s); __hostTick(e, l, w); return __hostNext(); };
})();"#;

unsafe extern "C" {
    fn rr_jsc_init() -> i32;
    fn rr_jsc_eval(code: *const c_char, len: std::ffi::c_long, uri: *const c_char) -> i32;
    fn rr_jsc_tick(msgs: *const c_char) -> f64;
    fn rr_jsc_gc();
}

struct St {
    start: Instant,
    tx: Sender<Msg>,
    dbs: RefCell<Dbs>,
    socks: Socks,
    next_watch: RefCell<u32>,
}

thread_local! {
    static ST: RefCell<Option<St>> = const { RefCell::new(None) };
}

#[unsafe(no_mangle)]
pub extern "C" fn rr_jsc_now() -> f64 {
    ST.with(|s| s.borrow().as_ref().map(|s| s.start.elapsed().as_secs_f64() * 1000.0).unwrap_or(0.0))
}

#[unsafe(no_mangle)]
pub extern "C" fn rr_jsc_apply(batch: *const c_char) -> f64 {
    let b = unsafe { CStr::from_ptr(batch) }.to_string_lossy();
    embed::apply(&b).map(|n| n as f64).unwrap_or_else(|e| { eprintln!("apply: {e}"); -1.0 })
}

#[unsafe(no_mangle)]
pub extern "C" fn rr_jsc_free(s: *mut c_char) {
    if !s.is_null() { drop(unsafe { CString::from_raw(s) }) }
}

#[unsafe(no_mangle)]
pub extern "C" fn rr_jsc_call(name: *const c_char, args: *const c_char) -> *mut c_char {
    let name = unsafe { CStr::from_ptr(name) }.to_string_lossy().into_owned();
    let args: Vec<Value> = serde_json::from_str(&unsafe { CStr::from_ptr(args) }.to_string_lossy()).unwrap_or_default();
    let out = ST.with(|s| {
        let s = s.borrow();
        let s = s.as_ref().expect("state");
        call(s, &name, &args)
    });
    CString::new(out.replace('\0', "")).unwrap_or_default().into_raw()
}

fn st(a: &[Value], i: usize) -> String {
    a.get(i).and_then(|v| v.as_str()).unwrap_or("").to_string()
}

fn num(a: &[Value], i: usize) -> f64 {
    a.get(i).and_then(|v| v.as_f64()).unwrap_or(0.0)
}

fn call(s: &St, name: &str, a: &[Value]) -> String {
    let ok = |v: Value| v.to_string();
    let res = |r: Result<Value, String>| match r { Ok(v) => v.to_string(), Err(e) => { eprintln!("{name}: {e}"); "null".into() } };
    match name {
        "epochMs" => ok(json!(common::epoch_ms())),
        "write" => {
            let t = st(a, 1);
            if num(a, 0) == 1.0 { let _ = std::io::stdout().write_all(t.as_bytes()); } else { let _ = std::io::stderr().write_all(t.as_bytes()); }
            "null".into()
        }
        "env" => ok(std::env::var(st(a, 0)).map(Value::from).unwrap_or(Value::Null)),
        "pid" => ok(json!(std::process::id())),
        "exit" => std::process::exit(num(a, 0) as i32),
        "cpuUsage" => ok(json!(common::cpu_usage())),
        "rss" => ok(json!(common::rss())),
        "readFile" => ok(std::fs::read_to_string(st(a, 0)).map(Value::from).unwrap_or(Value::Null)),
        "exists" => ok(json!(std::path::Path::new(&st(a, 0)).exists())),
        "unlink" => { let _ = std::fs::remove_file(st(a, 0)); "null".into() }
        "cwd" => ok(json!(common::cwd())),
        "heapBytes" => ok(json!(-1)),
        "gc" => { unsafe { rr_jsc_gc() }; "null".into() }
        "connect" => {
            let tx = Mutex::new(s.tx.clone());
            embed::set_sink(move |e| { let _ = tx.lock().unwrap().send(Msg::Event(e)); });
            ok(json!(embed::wait_ready(10)))
        }
        "request" => embed::request(&st(a, 0)).unwrap_or_else(|e| json!({ "error": e }).to_string()),
        "quit" => { embed::quit(); "null".into() }
        "dbOpen" => res(s.dbs.borrow_mut().open(&st(a, 0)).map(Value::from)),
        "dbExec" => res(s.dbs.borrow().exec(num(a, 0) as u32, &st(a, 1)).map(|_| Value::Null)),
        "dbRun" => res(s.dbs.borrow().run(num(a, 0) as u32, &st(a, 1), &st(a, 2)).map(Value::from)),
        "dbAll" => s.dbs.borrow().all(num(a, 0) as u32, &st(a, 1), &st(a, 2)).unwrap_or_else(|e| { eprintln!("dbAll: {e}"); "[]".into() }),
        "watch" => {
            let id = { let mut n = s.next_watch.borrow_mut(); *n += 1; *n };
            common::watch(st(a, 0), id, s.tx.clone());
            ok(json!(id))
        }
        "listen" => { common::listen(&st(a, 0), s.tx.clone(), s.socks.clone()); "null".into() }
        "sockWrite" => { common::sock_write(&s.socks, num(a, 0) as u32, &st(a, 1)); "null".into() }
        other => { eprintln!("jsc-rune: no host function {other}"); "null".into() }
    }
}

fn eval(code: &str, uri: &str) -> bool {
    let u = CString::new(uri).unwrap();
    unsafe { rr_jsc_eval(code.as_ptr() as *const c_char, code.len() as std::ffi::c_long, u.as_ptr()) == 0 }
}

fn main() {
    let launched = common::epoch_ms();
    let a = common::args("dist-opt/app-jsc.js");
    // SAFETY: no other thread exists yet.
    unsafe { std::env::set_var("RR_LAUNCHED_AT", format!("{}", launched as u64)) };
    let (tx, rx) = channel::<Msg>();
    let bundle = a.bundle.clone();
    std::thread::Builder::new()
        .name("jsc".into())
        .stack_size(8 << 20)
        .spawn(move || js_thread(bundle, tx, rx))
        .expect("js thread");
    let title = std::env::var("RR_TITLE").unwrap_or_else(|_| "React on Rune".into());
    embed::run(&title, a.w, a.h, a.rune);
    std::process::exit(0);
}

fn js_thread(bundle: String, tx: Sender<Msg>, rx: Receiver<Msg>) {
    let source = std::fs::read_to_string(&bundle).expect("read bundle");
    ST.with(|s| *s.borrow_mut() = Some(St { start: Instant::now(), tx, dbs: Default::default(), socks: Default::default(), next_watch: RefCell::new(0) }));
    unsafe { rr_jsc_init() };
    if !eval(PRE, "pre.js") || !eval(PRELUDE, "prelude.js") { std::process::exit(1) }
    if !eval(&source, &bundle) { std::process::exit(1) }
    let mut msgs: Vec<Msg> = Vec::new();
    loop {
        while let Ok(m) = rx.try_recv() {
            msgs.push(m);
        }
        let (e, l, w) = common::split(std::mem::take(&mut msgs));
        let j = CString::new(json!([e, l, w]).to_string().replace('\0', "")).unwrap();
        let next = unsafe { rr_jsc_tick(j.as_ptr()) };
        let got = if next < 0.0 { rx.recv().map_err(|_| RecvTimeoutError::Disconnected) } else { rx.recv_timeout(Duration::from_secs_f64(next / 1000.0)) };
        match got {
            Ok(m) => msgs.push(m),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }
}
