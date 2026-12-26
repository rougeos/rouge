//! web-probe: opens a window through the framework (core and Rune backend), places web views in
//! it as surface elements, drives them through the engine interface and the surfaces' input
//! path, and prints measurements. No real input and no window activation: input is injected
//! where the backend hands it to the producer (`RuneSurface::inject`), and the window opens
//! inactive (`--inspect-background`).
//!
//!   web-probe show [URL]       the browser-like scene, kept open (KIT_PROBE_SECONDS, default 60)
//!   web-probe measure          the measurements, then quit
//!
//! Needs the engine's environment (KIT_CEF_DIR, KIT_WEB_HELPER: crates/web-cef). KIT_INSPECT
//! serves the inspect interface; snapshots go to KIT_PROBE_OUT (default ./probe-out).
//! KIT_PROBE_COMPOSITOR names our compositor's control socket, for pictures of the screen too.

mod pages;
mod sys;

use std::collections::VecDeque;
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use kit_backend_rune::surface::RuneSurface;
use kit_core::backend::{Backend, WindowSpec};
use kit_core::protocol::{Batch, Op, decode_batch};
use kit_core::surface::{self as ks, Frame, Input, Layer, SurfaceClient, SurfaceHost, SurfaceSize};
use kit_web::{EngineConfig, ViewOptions, WebEngine, WebEvent, WebView};
use serde_json::{Value, json};

fn backend() -> &'static kit_backend_rune::RuneBackend {
    &kit_backend_rune::BACKEND
}

// ---------------------------------------------------------------------------------------------
// A tap between the engine and the backend's surface: timestamps what the engine presents.

#[derive(Default)]
struct Log {
    presents: VecDeque<(Instant, Layer, u32, u32)>,
    events: Vec<(Instant, WebEvent)>,
    cursors: Vec<ks::Cursor>,
}

struct Tap {
    inner: Arc<dyn SurfaceHost>,
    log: Arc<(Mutex<Log>, Condvar)>,
}

impl SurfaceHost for Tap {
    fn present(&self, layer: Layer, frame: Frame<'_>) {
        let now = Instant::now();
        {
            let mut l = self.log.0.lock().unwrap();
            l.presents.push_back((now, layer, frame.width, frame.height));
            if l.presents.len() > 20000 {
                l.presents.pop_front();
            }
        }
        self.log.1.notify_all();
        self.inner.present(layer, frame)
    }
    fn popup(&self, rect: Option<[f32; 4]>) {
        self.inner.popup(rect)
    }
    fn cursor(&self, c: ks::Cursor) {
        self.log.0.lock().unwrap().cursors.push(c);
        self.inner.cursor(c)
    }
    fn focus_next(&self, forward: bool) {
        self.inner.focus_next(forward)
    }
    fn caret(&self, rect: Option<[f32; 4]>) {
        self.inner.caret(rect)
    }
    fn attach(&self, client: Option<Arc<dyn SurfaceClient>>) {
        self.inner.attach(client)
    }
    fn size(&self) -> Option<SurfaceSize> {
        self.inner.size()
    }
}

struct Probe {
    engine: Arc<dyn WebEngine>,
    #[allow(clippy::type_complexity, reason = "a measuring tool's own list")]
    views: Vec<(String, Arc<dyn WebView>, Arc<(Mutex<Log>, Condvar)>, Arc<RuneSurface>)>,
    seq: u64,
    next_id: u32,
    pages: std::path::PathBuf,
    out: std::path::PathBuf,
    started: Instant,
}

fn url(p: &Probe, page: &str) -> String {
    format!("file://{}/{page}.html", p.pages.display())
}

impl Probe {
    fn submit(&mut self, ops: Value) {
        self.seq += 1;
        let b = json!({"seq": self.seq, "notify": false, "ops": ops}).to_string();
        let batch: Batch = decode_batch(&b).expect("batch");
        backend().submit(batch).expect("submit");
    }

    fn id(&mut self) -> u32 {
        self.next_id += 1;
        self.next_id
    }

    /// Opens a web view drawing into the surface `name`.
    fn open(&mut self, name: &str, url: &str, transparent: bool) -> usize {
        let log: Arc<(Mutex<Log>, Condvar)> = Arc::default();
        let host = backend().surface(name).expect("surface");
        let tap = Arc::new(Tap { inner: host, log: log.clone() });
        let l2 = log.clone();
        let events = Arc::new(move |e: WebEvent| {
            l2.0.lock().unwrap().events.push((Instant::now(), e));
            l2.1.notify_all();
        });
        let view = self.engine.create(tap, ViewOptions { url: url.into(), transparent, frame_rate: 0 }, events).expect("view");
        self.views.push((name.into(), view, log, kit_backend_rune::surface::get(name)));
        self.views.len() - 1
    }

    fn log(&self, i: usize) -> &Arc<(Mutex<Log>, Condvar)> {
        &self.views[i].2
    }

    /// Waits until `pred` holds on view `i`'s log, or the timeout.
    fn wait(&self, i: usize, timeout: Duration, pred: impl Fn(&Log) -> bool) -> bool {
        let (m, c) = &**self.log(i);
        let g = c.wait_timeout_while(m.lock().unwrap(), timeout, |l| !pred(l)).unwrap();
        pred(&g.0)
    }

    fn first_frame_ms(&self, i: usize, timeout: Duration) -> Option<f64> {
        self.wait(i, timeout, |l| l.events.iter().any(|(_, e)| matches!(e, WebEvent::FirstFrame { .. })));
        self.log(i).0.lock().unwrap().events.iter().find_map(|(_, e)| match e {
            WebEvent::FirstFrame { ms } => Some(*ms),
            _ => None,
        })
    }

    fn title_since(&self, i: usize, since: Instant, prefix: &str, timeout: Duration) -> Option<(Instant, String)> {
        let p = prefix.to_string();
        let find = move |l: &Log| l.events.iter().find(|(t, e)| *t >= since && matches!(e, WebEvent::Title(s) if s.starts_with(&p))).map(|(t, e)| (*t, if let WebEvent::Title(s) = e { s.clone() } else { String::new() }));
        let f2 = find.clone();
        self.wait(i, timeout, move |l| f2(l).is_some());
        find(&self.log(i).0.lock().unwrap())
    }

    fn present_after(&self, i: usize, after: Instant, timeout: Duration) -> Option<Instant> {
        let find = move |l: &Log| l.presents.iter().find(|(t, ly, ..)| *t > after && *ly == Layer::Main).map(|p| p.0);
        self.wait(i, timeout, move |l| find(l).is_some());
        find(&self.log(i).0.lock().unwrap())
    }

    fn inject(&self, i: usize, input: Input) {
        self.views[i].3.inject(input)
    }

    fn snapshot(&self, name: &str) {
        if let Ok(sock) = std::env::var("KIT_PROBE_COMPOSITOR") {
            match sys::compositor_picture(&sock, &self.out.join(format!("{name}-screen.png"))) {
                Ok(()) => println!("screen {name}: saved"),
                Err(e) => println!("screen {name}: {e}"),
            }
        }
        let Ok(sock) = std::env::var("KIT_INSPECT") else { return };
        let path = self.out.join(format!("{name}.png"));
        match sys::inspect(&sock, &json!({"op": "snapshot", "path": path.to_string_lossy()})) {
            Ok(v) => println!("snapshot {name}: {v}"),
            Err(e) => println!("snapshot {name}: {e}"),
        }
    }
}

// ---------------------------------------------------------------------------------------------
// The scene: a browser-like window built from plain elements.

fn scene(p: &mut Probe) {
    let style = |v: Value| json!({ "tw": v });
    let ops = json!([
        ["c", 1, "view", style(json!({"dir": "row", "w": "full", "h": "full", "gap": 12, "pt": 12, "pr": 12, "pb": 12, "pl": 12, "fill": "#e9e9ee"}))],
        ["a", 0, 1, 0],
        ["c", 2, "view", style(json!({"grow": 1, "h": "full", "gap": 8}))],
        ["a", 1, 2, 0],
        // toolbar: back, forward, reload, address field
        ["c", 3, "view", style(json!({"dir": "row", "gap": 6, "items": "center", "h": 32}))],
        ["a", 2, 3, 0],
        ["c", 4, "text", {"text": "◀", "tw": {"size": 15, "pl": 8, "pr": 8}}], ["a", 3, 4, 0],
        ["c", 5, "text", {"text": "▶", "tw": {"size": 15, "pl": 8, "pr": 8}}], ["a", 3, 5, 0],
        ["c", 6, "text", {"text": "⟳", "tw": {"size": 15, "pl": 8, "pr": 8}}], ["a", 3, 6, 0],
        ["c", 7, "input", {"id": "address", "value": "", "tw": {"grow": 1, "h": 28, "radius": 8, "fill": "#ffffff", "pl": 10, "size": 13}}], ["a", 3, 7, 0],
        // the page, in a rounded, clipped panel
        ["c", 8, "view", {"id": "panel", "measure": true, "tw": {"grow": 1, "w": "full", "radius": 14, "curve": "continuous", "clip": true, "bw": 1, "bc": "#00000022", "fill": "#ffffff"}}],
        ["a", 2, 8, 0],
        ["c", 9, "surface", {"id": "page", "source": "page", "label": "Web page", "tw": {"w": "full", "h": "full"}}],
        ["a", 8, 9, 0],
        // one of our popovers over the page
        ["c", 10, "view", {"id": "popover", "tw": {"abs": [40, 120], "w": 260, "pt": 14, "pr": 14, "pb": 14, "pl": 14, "radius": 12, "curve": "continuous", "fill": "#ffffffee", "shadow": [[0, 8, 24, 0, "#00000040", false]], "bw": 1, "bc": "#00000018"}}],
        ["a", 2, 10, 0],
        ["c", 11, "text", {"text": "Our popover, drawn above the web content", "tw": {"size": 13, "weight": 600, "color": "#1c1d22"}}], ["a", 10, 11, 0],
        // a second view beside it
        ["c", 12, "view", {"id": "side", "tw": {"w": 380, "h": "full", "radius": 14, "curve": "continuous", "clip": true, "fill": "#ffffff"}}],
        ["a", 1, 12, 0],
        ["c", 13, "surface", {"id": "page2", "source": "page2", "tw": {"w": "full", "h": "full"}}],
        ["a", 12, 13, 0]
    ]);
    p.next_id = 100;
    p.submit(ops);
}

fn median(v: &mut [f64]) -> f64 {
    if v.is_empty() {
        return f64::NAN;
    }
    v.sort_by(f64::total_cmp);
    v[v.len() / 2]
}

fn p95(v: &mut [f64]) -> f64 {
    if v.is_empty() {
        return f64::NAN;
    }
    v.sort_by(f64::total_cmp);
    v[((v.len() as f64) * 0.95).floor().min(v.len() as f64 - 1.0) as usize]
}

fn summary(name: &str, v: &mut [f64]) {
    println!("{name}: n={} median={:.2} p95={:.2} ms", v.len(), median(v), p95(v));
}

// ---------------------------------------------------------------------------------------------
// The measurements

fn measure(p: &mut Probe) {
    let ms = |d: Duration| d.as_secs_f64() * 1000.0;
    // Cold engine: the first view's first frame, from asking for it.
    let t0 = Instant::now();
    let v = p.open("page", &url(p, "chart"), true);
    let cold = p.first_frame_ms(v, Duration::from_secs(30));
    println!("cold first frame: {cold:?} ms (view created {:.1} ms after the window was ready)", ms(t0 - p.started));
    let side = p.open("page2", &url(p, "heavy"), false);
    println!("warm first frame (second view, the heavy page): {:?} ms", p.first_frame_ms(side, Duration::from_secs(30)));
    std::thread::sleep(Duration::from_millis(1500));
    p.snapshot("chart");
    for (t, e) in p.log(v).0.lock().unwrap().events.iter().take(8) {
        println!("  event +{:.0} ms {e:?}", ms(*t - t0));
    }

    // Animation: frame path latency and CPU.
    p.views[v].1.navigate(&url(p, "animate"));
    std::thread::sleep(Duration::from_secs(2));
    let _ = p.views[v].3.take_stats();
    let cpu0 = sys::cpu_tree();
    std::thread::sleep(Duration::from_secs(5));
    let cpu1 = sys::cpu_tree();
    let mut st = p.views[v].3.take_stats();
    println!("animating page, 5 s:");
    summary("  callback to submit", &mut st.to_submit_ms);
    summary("  callback to GPU complete", &mut st.to_complete_ms);
    summary("  time in present()", &mut st.present_ms);
    let fps: Vec<String> = p.log(v).0.lock().unwrap().events.iter().filter_map(|(_, e)| if let WebEvent::Title(s) = e { s.starts_with("fps:").then(|| s.clone()) } else { None }).collect();
    println!("  page's own rAF rate: {:?}", &fps[fps.len().saturating_sub(4)..]);
    let n = p.log(v).0.lock().unwrap().presents.iter().filter(|(t, ..)| *t > Instant::now() - Duration::from_secs(5)).count();
    println!("  frames presented in the last 5 s: {n}");
    sys::print_cpu("  CPU while animating", &cpu0, &cpu1, 5.0);
    println!("  frames whose IOSurface arrived still in use by us: {}", kit_backend_rune::surface::REUSED_IN_USE.load(std::sync::atomic::Ordering::Relaxed));

    // Continuous resize: the side view's width changes every 16 ms for 2 s. The size goes to
    // the engine as layout would hand it (a locked screen draws nothing, so layout does not
    // run); the panel's style follows for the pictures.
    println!("resize:");
    let start = Instant::now();
    let mut sizes = Vec::new();
    while start.elapsed() < Duration::from_secs(2) {
        let t = start.elapsed().as_secs_f64();
        let w = (500.0 + 250.0 * (t * 3.0).sin()).round() as f32;
        p.submit(json!([["u", 12, {"tw": {"w": w, "h": "full", "radius": 14, "curve": "continuous", "clip": true, "fill": "#ffffff"}}]]));
        p.views[side].3.inject_layout(w, 836.0, 1.0);
        sizes.push((Instant::now(), w));
        std::thread::sleep(Duration::from_millis(16));
    }
    std::thread::sleep(Duration::from_millis(500));
    {
        let side_log = p.log(side).0.lock().unwrap();
        let mut lags = Vec::new();
        let mut frames_between = Vec::new();
        for (t, w) in &sizes {
            let want = *w as u32;
            if let Some((tp, ..)) = side_log.presents.iter().find(|(tp, ly, fw, _)| tp > t && *ly == Layer::Main && *fw == want) {
                lags.push(ms(*tp - *t));
                frames_between.push(side_log.presents.iter().filter(|(x, ly, ..)| x > t && x < tp && *ly == Layer::Main).count() as f64);
            }
        }
        println!("  width changes {}, matched by a frame of exactly that width: {}", sizes.len(), lags.len());
        summary("  change to matching frame", &mut lags);
        summary("  frames of an older size delivered in between", &mut frames_between);
    }
    // Device scale 2: the engine must deliver twice the pixels for the same points.
    p.views[side].3.inject_layout(380.0, 836.0, 2.0);
    let t = Instant::now();
    p.wait(side, Duration::from_secs(3), |l| l.presents.iter().any(|(x, ly, w, _)| *x > t && *ly == Layer::Main && *w == 760));
    let got = p.log(side).0.lock().unwrap().presents.iter().filter(|(x, ly, ..)| *x > t && *ly == Layer::Main).map(|(_, _, w, h)| (*w, *h)).next_back();
    println!("scale 2: asked 380x836 points, frame {got:?} pixels after {:.0} ms", ms(Instant::now() - t));
    p.views[side].3.inject_layout(380.0, 836.0, 1.0);
    p.snapshot("after-resize");

    // Input latency on the input page.
    p.views[v].1.navigate(&url(p, "input"));
    p.first_frame_ms(v, Duration::from_secs(5));
    std::thread::sleep(Duration::from_millis(1500));
    let mods = ks::Mods::default();
    let mut lat = Vec::new();
    for i in 0..40 {
        // In and out of the box whose :hover colour changes: each move repaints the page.
        let (x, y) = if i % 2 == 0 { (80.0, 60.0) } else { (500.0, 60.0) };
        let t = Instant::now();
        p.inject(v, Input::PointerMove { x, y, mods });
        if let Some(f) = p.present_after(v, t, Duration::from_secs(1)) {
            lat.push(ms(f - t));
        }
        std::thread::sleep(Duration::from_millis(80));
    }
    summary("pointer move to the frame with the hover change", &mut lat);
    p.snapshot("hover");
    let cur = p.log(v).0.lock().unwrap().cursors.clone();
    // The link: hand cursor.
    p.inject(v, Input::PointerMove { x: 60.0, y: 250.0, mods });
    std::thread::sleep(Duration::from_millis(300));
    println!("cursors asked for: before link {:?}, after {:?}", cur.last(), p.log(v).0.lock().unwrap().cursors.last());

    // Keys into the field.
    p.inject(v, Input::Focus { on: true });
    let t = Instant::now();
    p.inject(v, Input::Button { x: 120.0, y: 190.0, button: ks::Button::Primary, down: true, clicks: 1, mods });
    p.inject(v, Input::Button { x: 120.0, y: 190.0, button: ks::Button::Primary, down: false, clicks: 1, mods });
    println!("click in field: {:?}", p.title_since(v, t, "focus:", Duration::from_secs(2)).map(|x| x.1));
    let mut lat = Vec::new();
    for i in 0..30 {
        let c = char::from(b'a' + (i % 26) as u8).to_string();
        let t = Instant::now();
        p.inject(v, Input::Key { key: ks::Key::Text(c.clone()), down: true, repeat: false, mods, native: 0, text: Some(c.clone()) });
        p.inject(v, Input::Key { key: ks::Key::Text(c), down: false, repeat: false, mods, native: 0, text: None });
        if let Some((tt, _)) = p.title_since(v, t, "key:", Duration::from_secs(1))
            && let Some(f) = p.present_after(v, tt, Duration::from_secs(1))
        {
            lat.push(ms(f - t));
        }
        std::thread::sleep(Duration::from_millis(60));
    }
    summary("key to the next frame after the page saw the character", &mut lat);
    p.snapshot("typed");
    // Tab out of the page: focus goes to the next element of ours.
    let t = Instant::now();
    for _ in 0..4 {
        p.inject(v, Input::Key { key: ks::Key::Tab, down: true, repeat: false, mods, native: 0, text: None });
        p.inject(v, Input::Key { key: ks::Key::Tab, down: false, repeat: false, mods, native: 0, text: None });
        std::thread::sleep(Duration::from_millis(150));
    }
    let titles: Vec<String> = p.log(v).0.lock().unwrap().events.iter().filter(|(tt, _)| *tt > t).filter_map(|(_, e)| if let WebEvent::Title(s) = e { Some(s.clone()) } else { None }).collect();
    println!("tab presses, page saw: {titles:?}");

    // The select's popup: a second picture.
    let t = Instant::now();
    p.inject(v, Input::Button { x: 365.0, y: 190.0, button: ks::Button::Primary, down: true, clicks: 1, mods });
    p.inject(v, Input::Button { x: 365.0, y: 190.0, button: ks::Button::Primary, down: false, clicks: 1, mods });
    std::thread::sleep(Duration::from_millis(800));
    let popups = p.log(v).0.lock().unwrap().presents.iter().filter(|(tt, ly, ..)| *tt > t && *ly == Layer::Popup).count();
    println!("select popup frames: {popups}");
    p.snapshot("select-popup");
    p.inject(v, Input::Key { key: ks::Key::Escape, down: true, repeat: false, mods, native: 0, text: None });
    p.inject(v, Input::Key { key: ks::Key::Escape, down: false, repeat: false, mods, native: 0, text: None });

    // Wheel: latency, then CPU while scrolling continuously.
    let mut lat = Vec::new();
    for _ in 0..30 {
        let t = Instant::now();
        p.inject(v, Input::Wheel { x: 200.0, y: 300.0, dx: 0.0, dy: -40.0, precise: false, phase: ks::WheelPhase::Moved, mods });
        if let Some((tt, _)) = p.title_since(v, t, "scroll:", Duration::from_secs(1))
            && let Some(f) = p.present_after(v, tt, Duration::from_secs(1))
        {
            lat.push(ms(f - t));
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    summary("wheel to the next frame after the page scrolled", &mut lat);
    let cpu0 = sys::cpu_tree();
    let s0 = Instant::now();
    let mut k = 0u32;
    p.inject(v, Input::Wheel { x: 200.0, y: 300.0, dx: 0.0, dy: 0.0, precise: true, phase: ks::WheelPhase::Began, mods });
    while s0.elapsed() < Duration::from_secs(3) {
        k += 1;
        let dy = if (k / 90).is_multiple_of(2) { -6.0 } else { 6.0 };
        p.inject(v, Input::Wheel { x: 200.0, y: 300.0, dx: 0.0, dy, precise: true, phase: ks::WheelPhase::Moved, mods });
        std::thread::sleep(Duration::from_millis(16));
    }
    p.inject(v, Input::Wheel { x: 200.0, y: 300.0, dx: 0.0, dy: 0.0, precise: true, phase: ks::WheelPhase::Ended, mods });
    let cpu1 = sys::cpu_tree();
    sys::print_cpu("CPU while scrolling (trackpad deltas, 60 a second)", &cpu0, &cpu1, 3.0);
    p.snapshot("scrolled");

    // Memory and time to first frame of more views, small page then heavy page.
    if std::env::var_os("KIT_PROBE_SKIP_MEMORY").is_some() {
        return;
    }
    // The two views above are open throughout: view N below is the engine's (N+1)th.
    for page in ["small", "heavy"] {
        println!("more views, {page} page:");
        std::thread::sleep(Duration::from_secs(2));
        println!("  base: {}", sys::footprint_tree());
        let mut opened = Vec::new();
        for n in 2..=10 {
            let name = format!("{page}{n}");
            let id = p.id();
            p.submit(json!([["c", id, "surface", {"id": name, "source": name, "tw": {"abs": [20 * n, 600], "w": 320, "h": 200}}], ["a", 1, id, 0]]));
            let i = p.open(&name, &url(p, page), false);
            opened.push((i, id));
            let ff = p.first_frame_ms(i, Duration::from_secs(30));
            p.title_since(i, Instant::now() - Duration::from_secs(60), page, Duration::from_secs(30));
            std::thread::sleep(Duration::from_millis(1500));
            if [2, 5, 10].contains(&n) {
                println!("  view {n}: first frame {ff:?} ms; {}", sys::footprint_tree());
            } else {
                println!("  view {n}: first frame {ff:?} ms");
            }
        }
        for (i, id) in opened {
            p.views[i].1.close();
            p.submit(json!([["d", 1, id]]));
            backend().drop_surface(&p.views[i].0);
        }
    }
}

fn show(p: &mut Probe, first: &str) {
    let v = p.open("page", first, false);
    let side = p.open("page2", &url(p, "chart"), true);
    println!("first frames: {:?} {:?}", p.first_frame_ms(v, Duration::from_secs(30)), p.first_frame_ms(side, Duration::from_secs(30)));
    std::thread::sleep(Duration::from_secs(2));
    p.snapshot("show");
    let secs: u64 = std::env::var("KIT_PROBE_SECONDS").ok().and_then(|s| s.parse().ok()).unwrap_or(60);
    std::thread::sleep(Duration::from_secs(secs));
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mode = args.get(1).cloned().unwrap_or_else(|| "show".into());
    let out = std::path::PathBuf::from(std::env::var("KIT_PROBE_OUT").unwrap_or_else(|_| "probe-out".into()));
    let out = std::fs::canonicalize(".").unwrap().join(out);
    let pages_dir = out.join("pages");
    pages::write(&pages_dir).expect("pages");
    let first = args.get(2).cloned();
    backend().set_sink(Arc::new(|_e| {}));
    let t_launch = Instant::now();
    std::thread::spawn(move || {
        backend().wait_ready(Duration::from_secs(20)).expect("window");
        std::thread::sleep(Duration::from_millis(500));
        let started = Instant::now();
        println!("window ready after {:.0} ms", (started - t_launch).as_secs_f64() * 1000.0);
        let post = backend().post_ui().expect("post_ui");
        let data_dir = out.join("profile").to_string_lossy().to_string();
        let engine: Arc<dyn WebEngine> = kit_web_cef::engine(EngineConfig { post_ui: post, data_dir });
        let mut p = Probe { engine: engine.clone(), views: Vec::new(), seq: 0, next_id: 0, pages: pages_dir, out, started };
        scene(&mut p);
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match mode.as_str() {
            "measure" => measure(&mut p),
            _ => {
                let u = first.unwrap_or_else(|| url(&p, "input"));
                show(&mut p, &u)
            }
        }));
        if let Err(e) = r {
            println!("probe failed: {e:?}");
        }
        for (_, v, ..) in &p.views {
            v.close();
        }
        engine.shutdown();
        for (n, at) in kit_web_cef::MARKS.lock().unwrap().iter() {
            println!("mark {n}: +{:.1} ms", (*at - t_launch).as_secs_f64() * 1000.0);
        }
        backend().quit();
    });
    let spec = WindowSpec {
        title: "web-probe".into(),
        width: 1280.0,
        height: 860.0,
        inspect: std::env::var("KIT_INSPECT").ok(),
        backend_args: vec!["--inspect-background".into()],
        ..Default::default()
    };
    backend().run(spec);
    let _ = Op::Blur;
    std::process::exit(0);
}
