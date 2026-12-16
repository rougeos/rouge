//! ownhost: a host for the React layer's patch protocol on widely used libraries (winit, Taffy,
//! Parley, Vello / vello_cpu, AccessKit), loaded into Node or Bun as a Node-API addon with the
//! same surface as the Rune host: `run`, `connect`, `apply`, `request`, `quit`.
//!
//! Threads, as in the Rune host: the window loop owns the thread that calls `run` (the process's
//! main thread; macOS requires it), the app's JavaScript runs in a worker and calls `apply` once
//! per React commit. Batches are parsed on the JavaScript thread and handed to the loop through
//! a queue and a winit wake-up; events go back through a thread-safe function. Springs,
//! transitions, loops, hover and press states, scrolling, text editing and the UI-thread
//! bindings all run on the loop's thread, so they keep going while JavaScript is blocked.

mod anim;
mod app;
mod doc;
mod inspect;
mod paint;
mod proto;
mod semantics;
mod style;
mod text;

use std::collections::HashMap;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

#[cfg(feature = "napi")]
use napi::bindgen_prelude::*;
#[cfg(feature = "napi")]
use napi::threadsafe_function::{ThreadsafeFunction, ThreadsafeFunctionCallMode};
#[cfg(feature = "napi")]
use napi_derive::napi;
use serde_json::{Value, json};
use winit::event_loop::EventLoopProxy;

pub enum UserEvent {
    Wake,
    Inspect(String, Value, std::sync::mpsc::Sender<Value>),
    Appearance(Option<bool>),
    Ak(accesskit_winit::Event),
    Quit,
}

impl From<accesskit_winit::Event> for UserEvent {
    fn from(e: accesskit_winit::Event) -> Self {
        UserEvent::Ak(e)
    }
}

type Sink = Arc<dyn Fn(String) + Send + Sync>;

static SINK: Mutex<Option<Sink>> = Mutex::new(None);
static PROXY: OnceLock<Mutex<EventLoopProxy<UserEvent>>> = OnceLock::new();
static QUEUE: Mutex<Vec<proto::Batch>> = Mutex::new(Vec::new());
static READY: (Mutex<bool>, Condvar) = (Mutex::new(false), Condvar::new());

fn set_ready() {
    let (m, c) = &READY;
    *m.lock().unwrap() = true;
    c.notify_all();
}

fn wake(ev: UserEvent) -> bool {
    match PROXY.get() {
        Some(p) => p.lock().unwrap().send_event(ev).is_ok(),
        None => false,
    }
}

fn emit_all(out: Vec<Value>) {
    if out.is_empty() {
        return;
    }
    let s = SINK.lock().unwrap().clone();
    if let Some(s) = s {
        for v in out {
            s(v.to_string())
        }
    }
}

fn now_ms() -> f64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs_f64() * 1000.0).unwrap_or(0.0)
}

#[derive(Default, Clone, Copy)]
pub struct Stats {
    pub batches: u64,
    pub ops: u64,
    pub apply_us: f64,
    pub last_apply_us: f64,
    pub last_ops: u64,
    pub views: u64,
    pub view_us: f64,
    pub style_us: f64,
    pub layout_us: f64,
    pub encode_us: f64,
    pub raster_us: f64,
    pub frames: u64,
    pub frame: u64,
}

static STATS: Mutex<Stats> = Mutex::new(Stats {
    batches: 0, ops: 0, apply_us: 0.0, last_apply_us: 0.0, last_ops: 0, views: 0, view_us: 0.0, style_us: 0.0, layout_us: 0.0, encode_us: 0.0, raster_us: 0.0, frames: 0, frame: 0,
});

/// Values the loop publishes for synchronous reads from any thread.
#[derive(Default)]
pub struct Shared {
    pub values: HashMap<String, f32>,
    pub rects: HashMap<u32, [f32; 4]>,
    pub scrolls: HashMap<u32, [f32; 2]>,
}

static SHARED: OnceLock<Mutex<Shared>> = OnceLock::new();
fn shared() -> MutexGuard<'static, Shared> {
    SHARED.get_or_init(Default::default).lock().unwrap()
}

/// The calls as a plain Rust API (for an embedding host); the Node-API functions wrap these.
pub mod embed {
    use super::*;

    /// Open the window and run the loop until it closes. Blocks. `args` takes Rune's
    /// `--inspect-socket PATH`, so the React proof's scripts work unchanged.
    pub fn run(title: &str, width: f32, height: f32, args: Vec<String>) {
        if let Some(i) = args.iter().position(|a| a == "--inspect-socket")
            && let Some(p) = args.get(i + 1)
        {
            inspect::serve(p.clone());
        }
        app::run(title, width as f64, height as f64);
        emit_all(vec![json!({"t": "closed"})]);
    }

    pub fn set_sink(f: impl Fn(String) + Send + Sync + 'static) {
        *SINK.lock().unwrap() = Some(Arc::new(f));
    }

    pub fn wait_ready(secs: u64) -> bool {
        let (m, c) = &READY;
        let g = c.wait_timeout_while(m.lock().unwrap(), std::time::Duration::from_secs(secs), |r| !*r).unwrap();
        *g.0
    }

    pub fn apply(batch: &str) -> std::result::Result<u32, String> {
        let b = proto::parse_batch(batch)?;
        let n = b.ops.len() as u32;
        QUEUE.lock().unwrap().push(b);
        wake(UserEvent::Wake);
        Ok(n)
    }

    pub fn request(json: &str) -> std::result::Result<String, String> {
        request_inner(json)
    }

    pub fn quit() {
        wake(UserEvent::Quit);
    }
}

fn request_inner(json: &str) -> std::result::Result<String, String> {
    let v: Value = serde_json::from_str(json).map_err(|e| e.to_string())?;
    let id = v.get("id").and_then(|x| x.as_u64()).unwrap_or(0) as u32;
    let out = match v.get("op").and_then(|o| o.as_str()).unwrap_or("") {
        "stats" => {
            let s = *STATS.lock().unwrap();
            json!({"batches": s.batches, "ops": s.ops, "applyUs": s.apply_us, "views": s.views, "viewUs": s.view_us,
                "styleUs": s.style_us, "layoutUs": s.layout_us, "encodeUs": s.encode_us, "rasterUs": s.raster_us,
                "frames": s.frames, "lastApplyUs": s.last_apply_us, "lastOps": s.last_ops})
        }
        "rect" => json!(shared().rects.get(&id)),
        "scroll" => json!(shared().scrolls.get(&id)),
        "value" => json!(shared().values.get(v.get("name").and_then(|n| n.as_str()).unwrap_or(""))),
        "appearance" => {
            wake(UserEvent::Appearance(v.get("dark").and_then(|d| d.as_bool())));
            json!(true)
        }
        "marks" => json!({}),
        o => return Err(format!("unknown request {o}")),
    };
    Ok(out.to_string())
}

#[cfg(feature = "napi")]
#[napi]
pub fn run(title: String, width: f64, height: f64, args: Vec<String>) -> Result<()> {
    embed::run(&title, width as f32, height as f32, args);
    Ok(())
}

/// Linux: run the loop on a new native thread and return, so the app's JavaScript can stay on
/// the process's main thread (no worker, no second isolate). winit's `with_any_thread`.
#[cfg(feature = "napi")]
#[napi]
pub fn run_on_thread(title: String, width: f64, height: f64, args: Vec<String>) -> Result<()> {
    // SAFETY: set before the thread that reads it starts.
    unsafe { std::env::set_var("OWNHOST_ANY_THREAD", "1") };
    std::thread::Builder::new()
        .name("ownhost-ui".into())
        .spawn(move || embed::run(&title, width as f32, height as f32, args))
        .map_err(|e| Error::from_reason(e.to_string()))?;
    Ok(())
}

#[cfg(feature = "napi")]
type EventFn = ThreadsafeFunction<String, (), String, Status, false>;

#[cfg(feature = "napi")]
#[napi]
pub fn connect(on_event: Function<String, ()>) -> Result<()> {
    let tsfn: EventFn = on_event.build_threadsafe_function().callee_handled::<false>().build()?;
    embed::set_sink(move |s: String| {
        tsfn.call(s, ThreadsafeFunctionCallMode::NonBlocking);
    });
    if !embed::wait_ready(10) {
        return Err(Error::from_reason("the window did not start"));
    }
    Ok(())
}

#[cfg(feature = "napi")]
#[napi]
pub fn apply(batch: String) -> Result<u32> {
    embed::apply(&batch).map_err(Error::from_reason)
}

#[cfg(feature = "napi")]
#[napi]
pub fn request(json: String) -> Result<String> {
    request_inner(&json).map_err(Error::from_reason)
}

#[cfg(feature = "napi")]
#[napi]
pub fn quit() {
    embed::quit()
}
