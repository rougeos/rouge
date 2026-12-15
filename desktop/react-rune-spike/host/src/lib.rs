//! Rune host for React, loaded into Node or Bun as a Node-API addon.
//!
//! Threads: Rune owns the process's main thread (`run`, called by the launcher script, blocks
//! there until the window closes), because Rune builds its event loop on the main thread and on
//! macOS the window must live there. React runs in a worker thread, which calls `connect` and
//! then `apply` once per commit. Patches are parsed on the worker thread and handed to Rune's
//! `AppHandle::update_if` queue; events come back through a thread-safe function. Springs,
//! transitions, loops, hover and press states, scrolling, text editing and the bindings below
//! all run on the main thread, so they keep going while JavaScript is busy.

mod style;
mod tree;

use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::{Arc, Condvar, Mutex, OnceLock};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

#[cfg(feature = "napi")]
use napi::bindgen_prelude::*;
#[cfg(feature = "napi")]
use napi::threadsafe_function::{ThreadsafeFunction, ThreadsafeFunctionCallMode};
#[cfg(feature = "napi")]
use napi_derive::napi;
use rune::{App, AppHandle, AppSpec, Color, Cx, El, Live, Phase, ScrollSpec, Spring, Tx, col, el, row, text, text_input};
use serde_json::json;

use style::{Env, Inh, Style};
use tree::{Bind, Kind, Tree};

// ---------------------------------------------------------------------------------------------
// Shared between the threads

type Sink = Arc<dyn Fn(String) + Send + Sync>;

static SINK: Mutex<Option<Sink>> = Mutex::new(None);
static HANDLE: OnceLock<AppHandle<Host>> = OnceLock::new();
static READY: (Mutex<bool>, Condvar) = (Mutex::new(false), Condvar::new());

fn emit(v: serde_json::Value) {
    let s = SINK.lock().unwrap().clone();
    if let Some(s) = s { s(v.to_string()) }
}

fn now_ms() -> f64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs_f64() * 1000.0).unwrap_or(0.0)
}

/// Named shared values (scroll offsets, drags) and the live properties bound to them. Updated
/// from Rune's scroll and drag callbacks on the main thread; read by `request` from any thread.
#[derive(Default)]
struct Shared {
    values: HashMap<String, f32>,
    targets: HashMap<(u32, String), (Bind, Slot)>,
    offsets: HashMap<u32, Live<[f32; 2]>>,
    rects: HashMap<u32, Live<[f32; 4]>>,
    scrolls: HashMap<u32, [f32; 2]>,
}

#[derive(Clone)]
enum Slot {
    F(Live<f32>),
    Off(Live<[f32; 2]>),
}

static SHARED: OnceLock<Mutex<Shared>> = OnceLock::new();
fn shared() -> std::sync::MutexGuard<'static, Shared> {
    SHARED.get_or_init(Default::default).lock().unwrap()
}

fn interp(b: &Bind, v: f32) -> f32 {
    let [i0, i1] = b.i;
    let [o0, o1] = b.o;
    let mut t = if (i1 - i0).abs() < f32::EPSILON { 0.0 } else { (v - i0) / (i1 - i0) };
    if !b.extend { t = t.clamp(0.0, 1.0) }
    o0 + (o1 - o0) * t
}

impl Shared {
    /// A source moved: every bound property follows, in this frame, with no view run.
    fn set_value(&mut self, name: &str, v: f32, snap: bool) {
        self.values.insert(name.to_string(), v);
        for (b, slot) in self.targets.values() {
            if b.src != name { continue }
            let out = interp(b, v);
            match slot {
                Slot::F(l) => { if snap { l.snap(out); } else { l.set(out); } }
                Slot::Off(l) => {
                    let cur = l.get();
                    let next = if b.p == "x" { [out, cur[1]] } else { [cur[0], out] };
                    if snap { l.snap(next); } else { l.set(next); }
                }
            }
        }
    }
    fn offset(&mut self, id: u32) -> Live<[f32; 2]> {
        self.offsets.entry(id).or_insert_with(|| Live::new([0.0, 0.0])).clone()
    }
}

#[derive(Default, Clone, Copy)]
struct Stats {
    batches: u64,
    ops: u64,
    apply_us: f64,
    views: u64,
    view_us: f64,
    built: u64,
    last_view_us: f64,
    last_built: u64,
    last_apply_us: f64,
    last_ops: u64,
}
static STATS: Mutex<Stats> = Mutex::new(Stats {
    batches: 0, ops: 0, apply_us: 0.0, views: 0, view_us: 0.0, built: 0, last_view_us: 0.0, last_built: 0, last_apply_us: 0.0, last_ops: 0,
});

// ---------------------------------------------------------------------------------------------
// Rune state and view

#[derive(Default)]
pub struct Host {
    tree: Tree,
    built: std::cell::Cell<u64>,
    /// Per virtual list: (version, index -> child id).
    rows: std::cell::RefCell<HashMap<u32, (u64, HashMap<usize, u32>)>>,
    /// Test stand-in for the desktop portal's colour-scheme signal (request "appearance").
    dark_override: Option<bool>,
}

impl Host {
    fn apply_batch(&mut self, b: tree::Batch, tx: &mut Tx) -> bool {
        let t0 = Instant::now();
        let n = b.ops.len() as u64;
        let mut changed = false;
        for op in b.ops {
            match self.tree.apply(op) {
                Ok(c) => changed |= c,
                Err(e) => emit(json!({"t": "error", "message": e})),
            }
        }
        self.tree.flush_tx(tx);
        if b.notify {
            let seq = b.seq;
            tx.after_presented(move |_h: &mut Host, _o, _tx: &mut Tx| emit(json!({"t": "presented", "seq": seq, "ms": now_ms()})));
        }
        let us = t0.elapsed().as_secs_f64() * 1e6;
        let mut s = STATS.lock().unwrap();
        s.batches += 1;
        s.ops += n;
        s.apply_us += us;
        s.last_apply_us = us;
        s.last_ops = n;
        changed
    }

    fn row_for(&self, list: u32, i: usize) -> Option<u32> {
        let n = self.tree.nodes.get(&list)?;
        let mut rows = self.rows.borrow_mut();
        let entry = rows.entry(list).or_insert((u64::MAX, HashMap::new()));
        if entry.0 != n.ver {
            entry.1.clear();
            for c in &n.children {
                if let Some(ix) = self.tree.nodes.get(c).and_then(|c| c.props.index) { entry.1.insert(ix, *c); }
            }
            entry.0 = n.ver;
        }
        entry.1.get(&i).copied()
    }
}

fn role(r: &str) -> &'static str {
    match r {
        "button" => "button", "checkbox" => "checkbox", "switch" => "switch", "list" => "list", "listitem" => "listitem",
        "heading" => "heading", "link" => "link", "tab" => "tab", "tablist" => "tablist", "tabpanel" => "tabpanel",
        "textbox" => "textbox", "status" => "status", "dialog" => "dialog", "toolbar" => "toolbar", "region" => "region",
        "main" => "main", "navigation" => "navigation", "alert" => "alert", "separator" => "separator", "img" | "image" => "image",
        "radio" => "radio", "option" => "option", "listbox" => "listbox", "none" => "none", _ => "group",
    }
}

fn mix(a: u64, b: u64) -> u64 {
    (a ^ b.wrapping_mul(0x9E37_79B9_7F4A_7C15)).rotate_left(17).wrapping_mul(0xBF58_476D_1CE4_E5B9)
}

fn build(h: &Host, id: u32, inh: &Inh, env: Env) -> El {
    let Some(n) = h.tree.nodes.get(&id) else { return el() };
    if n.inputs_below == 0 && n.kind != Kind::VList {
        let ver = mix(mix(n.ver, env.bucket()), inh.hash());
        // The memo's id becomes the element's key, so it is the node's own key (testID or n{id}).
        rune::memo::memo_with_hash(n.key.clone(), ver, || build_inner(h, id, inh, env))
    } else {
        build_inner(h, id, inh, env)
    }
}

fn build_inner(h: &Host, id: u32, inh: &Inh, env: Env) -> El {
    h.built.set(h.built.get() + 1);
    let n = &h.tree.nodes[&id];
    let p = &n.props;
    let mut st = Style::default();
    if let Some(t) = &p.tw { st.merge(t) }
    if let Some(s) = &p.style { st.merge(s) }
    let mut st = st.resolve(&env, p.disabled);
    let inh2 = inh.with(&st);
    // A one-line field with a fixed height and no vertical padding centres its text, as in CSS.
    if n.kind == Kind::Input && !p.multiline && st.pt.is_none() && st.pb.is_none() {
        if let Some(style::Len::Pt(hh)) = st.h {
            let ts = inh2.text_style();
            let line = if ts.line_height > 0.0 { ts.line_height } else { ts.size * 1.25 };
            let pad = ((hh - 2.0 * st.bw.unwrap_or(0.0) - line) / 2.0).max(0.0);
            st.pt = Some(pad);
            st.pb = Some(pad);
        }
    }
    let dark = env.dark;
    let mut e = match n.kind {
        Kind::View => if st.dir.as_deref() == Some("row") { row() } else { col() },
        Kind::Scroll => {
            let s = if p.horizontal { row().scroll_x() } else { col().scroll(ScrollSpec::default()) };
            let mut s = s.min_h(0.0);
            if p.scroll_value.is_some() || p.ev & 32 != 0 {
                let name = p.scroll_value.clone();
                let report = p.ev & 32 != 0;
                s = s.on_scroll_offset(move |pos| {
                    let mut sh = shared();
                    sh.scrolls.insert(id, pos.offset);
                    if let Some(name) = &name { sh.set_value(name, pos.offset[1], true) }
                    drop(sh);
                    if report { emit(json!({"t": "scroll", "id": id, "x": pos.offset[0], "y": pos.offset[1]})) }
                });
            }
            s
        }
        Kind::VList => {
            let count = p.count.unwrap_or(0);
            let est = p.estimate.unwrap_or(28.0);
            let inh3 = inh2.clone();
            let range = std::cell::Cell::new((usize::MAX, usize::MAX));
            let list = col().w_full().growth(rune::GrowthSpec::default())
                .virtual_rows(count, est,
                    move |h: &Host, i| -> Cow<'_, str> {
                        match h.row_for(id, i) { Some(c) => Cow::Owned(format!("r{c}")), None => Cow::Owned(format!("p{id}-{i}")) }
                    },
                    move |h: &Host, i| match h.row_for(id, i) {
                        Some(c) => build(h, c, &inh3, env),
                        None => el().h(est).w_full(),
                    })
                .virtual_rows_version(n.ver);
            col().scroll(ScrollSpec::default()).min_h(0.0)
                .on_scroll_offset(move |pos| {
                    shared().scrolls.insert(id, pos.offset);
                    let first = (pos.offset[1] / est).floor().max(0.0) as usize;
                    let last = ((pos.offset[1] + pos.viewport[1]) / est).ceil() as usize;
                    if range.get() != (first, last) {
                        range.set((first, last));
                        emit(json!({"t": "range", "id": id, "first": first, "last": last.min(count)}));
                    }
                })
                .child(list)
        }
        Kind::Text | Kind::Raw => {
            let e = text(p.text.clone().unwrap_or_default()).font(inh2.text_style());
            style::apply_text(e, &st, &inh2, dark)
        }
        Kind::Input => {
            let fallback;
            let edit = match h.tree.inputs.get(&id) { Some(i) => &i.edit, None => { fallback = rune::TextEdit::default(); &fallback } };
            let mut e = text_input(edit, inh2.text_style());
            e = style::apply_text(e, &st, &inh2, dark);
            if let Some(ph) = &p.placeholder {
                let c = inh2.color.as_ref().map(|c| c.resolve(dark)).unwrap_or(if dark { Color::WHITE } else { Color::BLACK });
                e = e.placeholder(ph.as_str(), c.alpha(0.45));
            }
            if p.secure { e = e.secure() }
            if !p.multiline { e = e.single_line() }
            e = e.on_edit_opt(rune::edit_access_opt(move |h: &mut Host| h.tree.inputs.get_mut(&id).map(|i| &mut i.edit)))
                .on_input_change(move |h: &mut Host, _tx: &mut Tx| {
                    if let Some((v, seq)) = h.tree.input_changed(id) { emit(json!({"t": "input", "id": id, "v": v, "seq": seq})) }
                });
            if p.ev & 4 != 0 {
                e = e.on_submit(move |h: &mut Host, tx: &mut Tx| {
                    if let Some(i) = h.tree.inputs.get(&id) { emit(json!({"t": "submit", "id": id, "v": i.edit.text, "seq": i.seq})) }
                    tx.live_only();
                });
            }
            if p.autofocus { e = e.autofocus() }
            e
        }
    };
    e = e.key(n.key.clone());
    if p.id.is_some() { e = e.test_id(n.key.clone()) }
    e = style::apply(e, &st, dark);
    if let Some([d, b]) = p.spring { e = e.motion(Spring::new(d, b)) }
    if p.layout && p.spring.is_none() && st.motion.is_none() { e = e.motion(Spring::new(0.45, 0.2)) }
    if let Some(m) = &p.matched { e = e.matched(m.clone()) }
    // UI-thread bindings
    if let Some(binds) = &p.bind {
        let mut sh = shared();
        let mut off: Option<Live<[f32; 2]>> = None;
        for b in binds {
            let k = (id, b.p.clone());
            let cur = sh.values.get(&b.src).copied().unwrap_or(0.0);
            let slot = match sh.targets.get(&k) {
                Some((old, slot)) if old == b => slot.clone(),
                _ => {
                    let slot = if b.p == "x" || b.p == "y" { Slot::Off(sh.offset(id)) } else { Slot::F(Live::new(interp(b, cur))) };
                    sh.targets.insert(k, (b.clone(), slot.clone()));
                    slot
                }
            };
            let smooth = Spring::new(0.35, 0.0);
            match (&slot, b.p.as_str()) {
                (Slot::F(l), "opacity") => e = e.live_opacity(l.smooth(smooth)),
                (Slot::F(l), "scale") => e = e.live_scale(l.smooth(smooth)),
                (Slot::F(l), "rotate") => e = e.live_rotation(l.smooth(smooth)),
                (Slot::F(l), "blur") => e = e.live_blur(l.smooth(smooth)),
                (Slot::Off(l), _) => off = Some(l.clone()),
                _ => {}
            }
        }
        drop(sh);
        if p.drag.is_none() && let Some(l) = off { e = e.live_offset(l.smooth(Spring::new(0.35, 0.0))) }
    }
    if let Some(d) = &p.drag {
        let live = shared().offset(id);
        let [sd, sb] = d.spring.unwrap_or([0.5, 0.35]);
        e = e.live_offset(live.smooth(Spring::new(sd, sb)));
        let axis = d.axis.clone();
        let name = d.value.clone();
        e = e.on_drag(move |_h: &mut Host, g: &mut rune::Drag, tx: &mut Tx| {
            let (dx, dy) = (if axis == "y" { 0.0 } else { g.dx }, if axis == "x" { 0.0 } else { g.dy });
            let mut sh = shared();
            match g.phase {
                Phase::Down | Phase::Move => {
                    live.snap([dx, dy]);
                    if let Some(n) = &name { sh.set_value(n, if axis == "y" { dy } else { dx }, true) }
                }
                Phase::Up => {
                    live.set([0.0, 0.0]);
                    if let Some(n) = &name { sh.set_value(n, 0.0, false) }
                }
            }
            tx.live_only();
        });
    }
    if p.ev & 128 != 0 || n.raw.contains_key("measure") {
        let live = shared().rects.entry(id).or_insert_with(|| Live::new([0.0; 4])).clone();
        e = e.drawn_rect_into(&live);
    }
    // Semantics and events
    if let Some(r) = &p.role { e = e.role(role(r)) }
    if let Some(l) = &p.label { e = e.label(l.clone()) }
    if let Some(c) = p.checked { e = e.checked(c) }
    if p.disabled { e = e.disabled(true) }
    if let Some(f) = p.focusable { e = e.focusable(f) }
    if p.ev & 1 != 0 {
        e = e.focusable(true).press_on_return().on_press(move |_h: &mut Host, tx: &mut Tx| {
            emit(json!({"t": "press", "id": id}));
            tx.live_only();
        });
    }
    if p.ev & 64 != 0 {
        e = e.on_double_press(move |_h: &mut Host, tx: &mut Tx| { emit(json!({"t": "dpress", "id": id})); tx.live_only(); });
    }
    if p.ev & 8 != 0 {
        e = e.on_focus_change(move |_h: &mut Host, on: bool, _tx: &mut Tx| emit(json!({"t": "focus", "id": id, "on": on})));
    }
    if p.ev & 16 != 0 {
        e = e.on_hover_change(move |_h: &mut Host, on: bool, tx: &mut Tx| { emit(json!({"t": "hover", "id": id, "on": on})); tx.live_only(); });
    }
    if matches!(n.kind, Kind::View | Kind::Scroll) {
        for &c in &n.children { e = e.child(build(h, c, &inh2, env)) }
    }
    e
}

fn view(h: &Host, cx: &mut Cx<Host>) -> El {
    let t0 = Instant::now();
    h.built.set(0);
    let env = Env { dark: h.dark_override.unwrap_or_else(|| cx.system_dark()), width: cx.window_size().0 };
    let bg = if env.dark { Color::srgb(0x16171b) } else { Color::srgb(0xf4f5f8) };
    let inh = Inh::default();
    let mut root = col().key("rr-root").w_full().h_full().min_h(0.0).fill(bg);
    for &c in &h.tree.root { root = root.child(build(h, c, &inh, env)) }
    let us = t0.elapsed().as_secs_f64() * 1e6;
    let mut s = STATS.lock().unwrap();
    s.views += 1;
    s.view_us += us;
    s.built += h.built.get();
    s.last_view_us = us;
    s.last_built = h.built.get();
    root
}

fn poll(_h: &mut Host, _now: f64, _tx: &mut Tx) -> bool { false }

// ---------------------------------------------------------------------------------------------
// The four calls as a plain Rust API, for a host that embeds a JavaScript engine itself (the
// optimisation round's QuickJS-ng host and libnode launcher, `opt/`). The Node-API functions
// below are thin wrappers over these.

pub mod embed {
    use super::*;

    /// Open the window and run Rune's loop until it closes. Blocks. Rune requires the main
    /// thread, except on Linux with `RUNE_ANY_THREAD=1` and Rune patched by
    /// `opt/anythread/rune-any-thread.patch`.
    pub fn run(title: &str, width: f32, height: f32, args: Vec<String>) {
        let title: &'static str = Box::leak(title.to_string().into_boxed_str());
        let spec = AppSpec::<Host> { poll: Some(poll), ..AppSpec::new(title, (width, height), Host::default, view) };
        let app = App::new(spec).args(args);
        let _ = HANDLE.set(app.handle());
        {
            let (m, c) = &READY;
            *m.lock().unwrap() = true;
            c.notify_all();
        }
        app.run();
        emit(json!({"t": "closed"}));
    }

    /// Where events go (one JSON string each); called from Rune's thread.
    pub fn set_sink(f: impl Fn(String) + Send + Sync + 'static) {
        let sink: Sink = Arc::new(f);
        *SINK.lock().unwrap() = Some(sink);
    }

    /// Wait until `run` has made the app (up to `secs`).
    pub fn wait_ready(secs: u64) -> bool {
        let (m, c) = &READY;
        let g = c.wait_timeout_while(m.lock().unwrap(), std::time::Duration::from_secs(secs), |r| !*r).unwrap();
        *g.0
    }

    /// One commit: parsed on the calling thread, applied on Rune's before its next frame.
    pub fn apply(batch: &str) -> std::result::Result<u32, String> {
        let b = tree::parse_batch(batch)?;
        let n = b.ops.len() as u32;
        let h = HANDLE.get().ok_or_else(|| "not running".to_string())?;
        h.update_if(move |host, tx| host.apply_batch(b, tx));
        Ok(n)
    }

    /// Synchronous reads (PROTOCOL.md), plus `{"op":"marks"}`: Rune's launch marks.
    pub fn request(json: &str) -> std::result::Result<String, String> {
        request_inner(json)
    }

    pub fn quit() {
        if let Some(h) = HANDLE.get() { h.quit() }
    }
}

/// C entry point for a native launcher (opt/libnode) that owns the process's main thread and
/// embeds the JavaScript runtime on another: it opens this same library (so it shares the state
/// above with the Node-API functions the script calls) and runs Rune here. `args` is a JSON array
/// of Rune's flags. Blocks until the window closes.
#[unsafe(no_mangle)]
pub extern "C" fn rune_react_run_main(title: *const std::ffi::c_char, width: f64, height: f64, args: *const std::ffi::c_char) {
    // SAFETY: the launcher passes NUL-terminated strings that outlive the call.
    let s = |p: *const std::ffi::c_char| if p.is_null() { String::new() } else { unsafe { std::ffi::CStr::from_ptr(p) }.to_string_lossy().into_owned() };
    let args: Vec<String> = serde_json::from_str(&s(args)).unwrap_or_default();
    embed::run(&s(title), width as f32, height as f32, args);
}

// ---------------------------------------------------------------------------------------------
// Node-API (the default feature)

/// Main thread: open the window and run Rune's loop until it closes. Blocks.
#[cfg(feature = "napi")]
#[napi]
pub fn run(title: String, width: f64, height: f64, args: Vec<String>) -> Result<()> {
    embed::run(&title, width as f32, height as f32, args);
    Ok(())
}

/// Linux only, with Rune patched for it (opt/anythread): run Rune's loop on a new native thread
/// and return at once, so the app's JavaScript stays on the process's main thread (no worker, no
/// second isolate). Sets RUNE_ANY_THREAD for the patched Rune.
#[cfg(feature = "napi")]
#[napi]
pub fn run_on_thread(title: String, width: f64, height: f64, args: Vec<String>) -> Result<()> {
    // SAFETY: set before the thread that reads it starts.
    unsafe { std::env::set_var("RUNE_ANY_THREAD", "1") };
    std::thread::Builder::new()
        .name("rune-ui".into())
        .spawn(move || embed::run(&title, width as f32, height as f32, args))
        .map_err(|e| Error::from_reason(e.to_string()))?;
    Ok(())
}

#[cfg(feature = "napi")]
type EventFn = ThreadsafeFunction<String, (), String, Status, false>;

/// Worker thread: register the event callback and wait (up to 10 s) for the window.
#[cfg(feature = "napi")]
#[napi]
pub fn connect(on_event: Function<String, ()>) -> Result<()> {
    let tsfn: EventFn = on_event.build_threadsafe_function().callee_handled::<false>().build()?;
    embed::set_sink(move |s: String| { tsfn.call(s, ThreadsafeFunctionCallMode::NonBlocking); });
    if !embed::wait_ready(10) { return Err(Error::from_reason("the Rune window did not start")) }
    Ok(())
}

/// Worker thread: one React commit. Parsed here, applied on the main thread before its next
/// frame. Returns the number of ops.
#[cfg(feature = "napi")]
#[napi]
pub fn apply(batch: String) -> Result<u32> {
    embed::apply(&batch).map_err(Error::from_reason)
}

/// Any thread, synchronous: values the main thread publishes without a round trip.
///   {"op":"stats"} | {"op":"rect","id":N} | {"op":"scroll","id":N} | {"op":"value","name":S}
#[cfg(feature = "napi")]
#[napi]
pub fn request(json: String) -> Result<String> {
    request_inner(&json).map_err(Error::from_reason)
}

fn request_inner(json: &str) -> std::result::Result<String, String> {
    let v: serde_json::Value = serde_json::from_str(json).map_err(|e| e.to_string())?;
    let id = v.get("id").and_then(|x| x.as_u64()).unwrap_or(0) as u32;
    let out = match v.get("op").and_then(|o| o.as_str()).unwrap_or("") {
        "stats" => {
            let s = *STATS.lock().unwrap();
            json!({"batches": s.batches, "ops": s.ops, "applyUs": s.apply_us, "views": s.views, "viewUs": s.view_us,
                "built": s.built, "lastViewUs": s.last_view_us, "lastBuilt": s.last_built, "lastApplyUs": s.last_apply_us, "lastOps": s.last_ops})
        }
        "rect" => json!(shared().rects.get(&id).map(|l| l.get())),
        "scroll" => json!(shared().scrolls.get(&id)),
        "value" => json!(shared().values.get(v.get("name").and_then(|n| n.as_str()).unwrap_or(""))),
        "appearance" => {
            // Re-runs the Rust view only: dark: variants and light-dark() tokens resolve there.
            let dark = v.get("dark").and_then(|d| d.as_bool());
            if let Some(h) = HANDLE.get() { h.update_if(move |s: &mut Host, _tx: &mut Tx| { s.dark_override = dark; true }) }
            json!(true)
        }
        // Rune's own launch marks (rune::marks), as wall-clock ms (opt/: the start-up breakdown).
        "marks" => {
            let (now, wall) = (Instant::now(), now_ms());
            let m: serde_json::Map<String, serde_json::Value> = rune::marks::marks().into_iter()
                .map(|(n, at)| (n.to_string(), json!(wall - now.saturating_duration_since(at).as_secs_f64() * 1000.0)))
                .collect();
            serde_json::Value::Object(m)
        }
        o => return Err(format!("unknown request {o}")),
    };
    Ok(out.to_string())
}

/// Close the window (the launcher then exits the process).
#[cfg(feature = "napi")]
#[napi]
pub fn quit() {
    embed::quit()
}
