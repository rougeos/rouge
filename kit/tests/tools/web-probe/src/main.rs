//! web-probe: opens a window through the framework (core and Rune backend), places web views in
//! it as surface elements, drives them through the engine interface and the surfaces' input
//! path, and prints measurements. No real input and no window activation: input is injected
//! where the backend hands it to the producer (`RuneSurface::inject`), and the window opens
//! inactive (`--inspect-background`).
//!
//!   web-probe show [URL]       the browser-like scene, kept open (KIT_PROBE_SECONDS, default 60)
//!   web-probe measure          the measurements, then quit
//!   web-probe memory           the processes' memory with 1, 5 and 30 pages open
//!   web-probe latency          a key and a pointer move to the picture that shows it, 300 of each
//!   web-probe pages            the processes' memory with 0, 1 and 5 pages, and after the last closes
//!   web-probe cost             one page over the whole window: what scrolling a long page, an
//!                              animation and WebGL cost, and the memory
//!   web-probe states           what the engine says of a page: its address, a reload while another loads,
//!                              and more than an app takes
//!   web-probe scales           the pictures at every screen scale, and input there (run-linux.py)
//!   web-probe reading          one page over the whole window at 60 and at 120 pictures a second:
//!                              what the engine hands over, and what each frame costs (run-linux.py)
//!
//! KIT_WEB_ENGINE names the engine's program (crates/web-cef). KIT_INSPECT serves the inspect interface;
//! snapshots go to KIT_PROBE_OUT (default ./probe-out).
//! KIT_PROBE_COMPOSITOR names our compositor's control socket, for pictures of the screen too.

mod engine;
mod pages;
mod scales;
mod states;
mod sys;

use std::collections::VecDeque;
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use kit_backend_rune::surface::RuneSurface;
use kit_core::backend::{Backend, WindowSpec};
use kit_core::protocol::{Batch, Op, decode_batch};
use kit_core::surface::{self as ks, Frame, Input, Layer, SurfaceClient, SurfaceHold, SurfaceHost, SurfaceSize};
use kit_web::ViewOptions;
use kit_web::engine::Engine;
use serde_json::{Value, json};

use engine::{Page, Said};

fn backend() -> &'static kit_backend_rune::RuneBackend {
    &kit_backend_rune::BACKEND
}

// ---------------------------------------------------------------------------------------------
// A tap between the engine and the backend's surface: timestamps what the engine presents.

#[derive(Default)]
struct Log {
    presents: VecDeque<(Instant, Layer, u32, u32)>,
    /// What the main picture's frames were, how many of each.
    kinds: std::collections::BTreeMap<String, u32>,
    /// The file behind each of the main picture's dmabuf frames, in order: the producer's pool.
    buffers: Vec<u64>,
    events: Vec<(Instant, Said)>,
    cursors: Vec<ks::Cursor>,
    /// Set for `scales`, which reads the pictures: copying them takes time that the other modes measure.
    keeps_pixels: bool,
    /// The newest picture from memory of the page and of its list: width, height, BGRA rows.
    pixels: [Option<(u32, u32, Vec<u8>)>; 2],
    /// Where the page last said its list is, in points of the view.
    popup: Option<[f32; 4]>,
    /// Where text goes in the page, as it last said.
    caret: Option<ks::Caret>,
}

struct Tap {
    inner: Arc<dyn SurfaceHost>,
    log: Arc<(Mutex<Log>, Condvar)>,
}

impl SurfaceHost for Tap {
    fn attach(self: Arc<Self>, client: Arc<dyn SurfaceClient>) -> Arc<dyn SurfaceHold> {
        Arc::new(TapHold { inner: self.inner.clone().attach(client), log: self.log.clone() })
    }
    fn size(&self) -> Option<SurfaceSize> {
        self.inner.size()
    }
    fn leave(&self, client: &dyn SurfaceClient) {
        self.inner.leave(client)
    }
}

struct TapHold {
    inner: Arc<dyn SurfaceHold>,
    log: Arc<(Mutex<Log>, Condvar)>,
}

impl SurfaceHold for TapHold {
    fn present(&self, layer: Layer, frame: Frame<'_>, lent: Option<ks::Lent>) {
        let now = Instant::now();
        {
            let mut l = self.log.0.lock().unwrap();
            l.presents.push_back((now, layer, frame.width, frame.height));
            if let ks::FrameHandle::Bgra { data, stride } = frame.handle && l.keeps_pixels {
                let row = frame.width as usize * 4;
                let pixels = data.chunks(stride as usize).take(frame.height as usize).flat_map(|r| &r[..row]).copied().collect();
                l.pixels[usize::from(layer == Layer::Popup)] = Some((frame.width, frame.height, pixels));
            }
            if layer == Layer::Main {
                let (kind, buffer) = described(&frame);
                *l.kinds.entry(kind).or_default() += 1;
                l.buffers.extend(buffer);
            }
            if l.presents.len() > 20000 {
                l.presents.pop_front();
            }
        }
        self.log.1.notify_all();
        self.inner.present(layer, frame, lent)
    }
    fn popup(&self, rect: Option<[f32; 4]>) {
        if rect.is_some() {
            self.log.0.lock().unwrap().popup = rect;
        }
        self.inner.popup(rect)
    }
    fn cursor(&self, c: ks::Cursor) {
        self.log.0.lock().unwrap().cursors.push(c);
        self.inner.cursor(c)
    }
    fn focus_next(&self, forward: bool) {
        self.inner.focus_next(forward)
    }
    fn caret(&self, caret: Option<ks::Caret>) {
        self.log.0.lock().unwrap().caret = caret;
        self.log.1.notify_all();
        self.inner.caret(caret)
    }
    fn clear(&self) {
        self.inner.clear()
    }
    fn stop(&self) {
        self.inner.stop()
    }
    fn end(&self) {
        self.inner.end()
    }
}

/// A frame's kind in words, and for a dmabuf the number of the file behind its first plane.
fn described(frame: &Frame<'_>) -> (String, Option<u64>) {
    let size = format!("{}x{}", frame.width, frame.height);
    match frame.handle {
        ks::FrameHandle::IoSurface(_) => (format!("IOSurface {size}"), None),
        ks::FrameHandle::Bgra { .. } => (format!("memory (drawn by the processor or read back) {size}"), None),
        ks::FrameHandle::Dmabuf { fourcc, modifier, planes } => {
            let name: String = fourcc.to_le_bytes().iter().map(|b| *b as char).collect();
            let file = planes.first().and_then(|p| std::fs::metadata(format!("/proc/self/fd/{}", p.fd)).ok());
            #[cfg(unix)]
            let file = file.map(|m| std::os::unix::fs::MetadataExt::ino(&m));
            (format!("dmabuf {name} modifier {modifier:#018x}, {} plane(s), {size}", planes.len()), file)
        }
    }
}

/// The fewest frames between two uses of one buffer: 1 would be the buffer we are showing,
/// written into at once.
fn soonest_reuse(buffers: &[u64]) -> Option<usize> {
    let mut last = std::collections::HashMap::new();
    buffers.iter().enumerate().filter_map(|(i, b)| last.insert(*b, i).map(|j| i - j)).min()
}

struct Probe {
    engine: Engine,
    #[allow(clippy::type_complexity, reason = "a measuring tool's own list")]
    views: Vec<(String, Page, Arc<(Mutex<Log>, Condvar)>, Arc<RuneSurface>)>,
    seq: u64,
    next_id: u32,
    /// The pictures a second asked of the engine (0: the engine's own, 60).
    rate: u32,
    /// For `scales` (Log).
    keeps_pixels: bool,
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
        log.0.lock().unwrap().keeps_pixels = self.keeps_pixels;
        let host = backend().surface(name).expect("surface");
        let tap = Arc::new(Tap { inner: host, log: log.clone() });
        let l2 = log.clone();
        let view = engine::open(&self.engine, tap, ViewOptions { url: url.into(), transparent, frame_rate: self.rate }, move |said| {
            l2.0.lock().unwrap().events.push((Instant::now(), said));
            l2.1.notify_all();
        });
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
        self.wait(i, timeout, |l| l.events.iter().any(|(_, e)| matches!(e, Said::FirstPicture { .. })));
        self.log(i).0.lock().unwrap().events.iter().find_map(|(_, e)| match e {
            Said::FirstPicture { ms } => Some(*ms),
            _ => None,
        })
    }

    fn title_since(&self, i: usize, since: Instant, prefix: &str, timeout: Duration) -> Option<(Instant, String)> {
        let p = prefix.to_string();
        let find = move |l: &Log| l.events.iter().find(|(t, e)| *t >= since && matches!(e, Said::Title(s) if s.starts_with(&p))).map(|(t, e)| (*t, if let Said::Title(s) = e { s.clone() } else { String::new() }));
        let f2 = find.clone();
        self.wait(i, timeout, move |l| f2(l).is_some());
        find(&self.log(i).0.lock().unwrap())
    }

    fn present_after(&self, i: usize, after: Instant, timeout: Duration) -> Option<Instant> {
        let find = move |l: &Log| l.presents.iter().find(|(t, ly, ..)| *t > after && *ly == Layer::Main).map(|p| p.0);
        self.wait(i, timeout, move |l| find(l).is_some());
        find(&self.log(i).0.lock().unwrap())
    }

    /// Milliseconds from `t` until the window's drawing that shows the picture made since then was
    /// submitted. Call it a while after the picture came. `None` when it was not one picture and one
    /// drawing: whose is whose is not known then.
    fn drawn_after(&self, i: usize, t: Instant) -> Option<f64> {
        let mut submits = self.views[i].3.take_stats().to_submit_ms;
        let end = Instant::now() + Duration::from_secs(1);
        while submits.is_empty() && Instant::now() < end {
            std::thread::sleep(Duration::from_millis(1));
            submits = self.views[i].3.take_stats().to_submit_ms;
        }
        let log = self.log(i).0.lock().unwrap();
        let mut came = log.presents.iter().filter(|(at, layer, ..)| *at > t && *layer == Layer::Main);
        match (came.next(), came.next(), &submits[..]) {
            (Some(picture), None, [submit]) => Some((picture.0 - t).as_secs_f64() * 1000.0 + submit),
            _ => None,
        }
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
    // The window is drawn some time after the engine's first frame (a renderer on the processor
    // takes its time to start): wait for it to have drawn one, then for that to be on screen.
    let end = Instant::now() + Duration::from_secs(20);
    while p.views[v].3.take_stats().to_submit_ms.is_empty() && Instant::now() < end {
        p.inject(v, Input::PointerMove { x: 1.0, y: 1.0, mods: ks::Mods::default() });
        std::thread::sleep(Duration::from_millis(100));
    }
    std::thread::sleep(Duration::from_millis(1500));
    p.snapshot("chart");
    for (t, e) in p.log(v).0.lock().unwrap().events.iter().take(8) {
        println!("  event +{:.0} ms {e:?}", ms(*t - t0));
    }

    // Animation: frame path latency and CPU.
    p.views[v].1.go(&url(p, "animate"));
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
    let fps: Vec<String> = p.log(v).0.lock().unwrap().events.iter().filter_map(|(_, e)| if let Said::Title(s) = e { s.starts_with("fps:").then(|| s.clone()) } else { None }).collect();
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
    p.views[v].1.go(&url(p, "input"));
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
    let titles: Vec<String> = p.log(v).0.lock().unwrap().events.iter().filter(|(tt, _)| *tt > t).filter_map(|(_, e)| if let Said::Title(s) = e { Some(s.clone()) } else { None }).collect();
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

fn reading(p: &mut Probe) {
    let ms = |d: Duration| d.as_secs_f64() * 1000.0;
    let secs: u64 = std::env::var("KIT_PROBE_SECONDS").ok().and_then(|s| s.parse().ok()).unwrap_or(10);
    p.submit(json!([
        ["c", 1, "view", {"tw": {"w": "full", "h": "full"}}], ["a", 0, 1, 0],
        ["c", 2, "surface", {"id": "page", "source": "page", "tw": {"w": "full", "h": "full"}}], ["a", 1, 2, 0]
    ]));
    let rates: Vec<u32> = std::env::var("KIT_PROBE_RATES").ok().map(|s| s.split(',').filter_map(|r| r.parse().ok()).collect()).unwrap_or_else(|| vec![60, 120]);
    for rate in rates {
        println!("== {rate} pictures a second asked of the engine");
        p.rate = rate;
        let v = p.open("page", &url(p, "moving"), false);
        let Some(first) = p.first_frame_ms(v, Duration::from_secs(20)) else {
            println!("NO FRAME in 20 s");
            p.views[v].1.close();
            continue;
        };
        println!("first frame after {first:.0} ms");
        std::thread::sleep(Duration::from_secs(3));
        let _ = p.views[v].3.take_stats();
        {
            let mut l = p.log(v).0.lock().unwrap();
            l.kinds.clear();
            l.buffers.clear();
        }
        let imports = || kit_backend_rune::surface::DMABUF_IMPORTS.load(std::sync::atomic::Ordering::Relaxed);
        let before = imports();
        let cpu0 = sys::cpu_tree();
        std::thread::sleep(Duration::from_secs(secs));
        let cpu1 = sys::cpu_tree();
        let mut st = p.views[v].3.take_stats();
        {
            let l = p.log(v).0.lock().unwrap();
            let frames: u32 = l.kinds.values().sum();
            println!("moving page: {:.1} frames a second from the engine", f64::from(frames) / secs as f64);
            println!("  dmabufs new to us: {} in all, {} of them while these {frames} frames came", imports(), imports() - before);
            for (kind, n) in &l.kinds {
                println!("  {n} x {kind}");
            }
            if !l.buffers.is_empty() {
                let pool: std::collections::BTreeSet<_> = l.buffers.iter().collect();
                println!("  buffers in the engine's pool: {}; soonest reuse of one: {:?} frames later", pool.len(), soonest_reuse(&l.buffers));
            }
            let rates: Vec<&String> = l.events.iter().filter_map(|(_, e)| if let Said::Title(s) = e { s.starts_with("fps:").then_some(s) } else { None }).collect();
            println!("  page's own animation frames: {:?}", &rates[rates.len().saturating_sub(4)..]);
        }
        println!("  frames the window drew: {}", st.to_submit_ms.len());
        summary("  time in present()", &mut st.present_ms);
        summary("  engine's frame to the start of our drawing", &mut st.to_draw_ms);
        summary("  our drawing's wait for a buffer of the screen's", &mut st.buffer_wait_ms);
        summary("  engine's frame to our submit", &mut st.to_submit_ms);
        summary("  engine's frame to the card done", &mut st.to_complete_ms);
        sys::print_cpu("  CPU", &cpu0, &cpu1, secs as f64);
        println!("  memory: {}", sys::footprint_tree());
        // The pointer's way: a wheel notch to the first frame after the page said it scrolled.
        p.views[v].1.go(&url(p, "input"));
        std::thread::sleep(Duration::from_millis(1500));
        let mut lat = Vec::new();
        for i in 0..30 {
            let dy = if i < 15 { -40.0 } else { 40.0 };
            let t = Instant::now();
            p.inject(v, Input::Wheel { x: 200.0, y: 300.0, dx: 0.0, dy, precise: false, phase: ks::WheelPhase::Moved, mods: ks::Mods::default() });
            if let Some(f) = p.present_after(v, t, Duration::from_secs(1)) {
                lat.push(ms(f - t));
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        summary("  wheel to the engine's next frame", &mut lat);
        p.views[v].1.close();
        std::thread::sleep(Duration::from_secs(1));
    }
}

/// The memory of all our processes with 1, 5 and 30 pages open, a browser's tabs: all of them
/// shown (a hidden page is not yet told to the engine).
fn memory(p: &mut Probe) {
    for page in ["small", "heavy"] {
        println!("== {page} page");
        let mut opened = Vec::new();
        for n in 1..=30 {
            let name = format!("{page}{n}");
            let id = p.id();
            p.submit(json!([["c", id, "surface", {"id": name, "source": name, "tw": {"abs": [20 * (n % 10), 20 * (n / 10)], "w": 640, "h": 480}}], ["a", 1, id, 0]]));
            let i = p.open(&name, &url(p, page), false);
            opened.push((i, id));
            if p.first_frame_ms(i, Duration::from_secs(30)).is_none() {
                println!("  view {n}: NO FRAME in 30 s");
            }
            p.title_since(i, Instant::now() - Duration::from_secs(60), page, Duration::from_secs(30));
            if [1, 5, 30].contains(&n) {
                std::thread::sleep(Duration::from_secs(5));
                println!("  {n} pages: {}", sys::footprint_tree());
            }
        }
        for (i, id) in opened {
            p.views[i].1.close();
            p.submit(json!([["d", 1, id]]));
            backend().drop_surface(&p.views[i].0);
        }
        std::thread::sleep(Duration::from_secs(3));
    }
}

const WEBGL: &str = r##"<!doctype html><html><body style="margin:0;background:#fff"><canvas id="c" width="800" height="600"></canvas><script>
const c=document.getElementById('c');
let kind='webgl2',g=c.getContext('webgl2');
if(!g){kind='webgl';g=c.getContext('webgl')}
if(!g){document.title='gl:none'}else{
const d=g.getExtension('WEBGL_debug_renderer_info');
const name=d?g.getParameter(d.UNMASKED_RENDERER_WEBGL):g.getParameter(g.RENDERER);
const s=(t,src)=>{const h=g.createShader(t);g.shaderSource(h,src);g.compileShader(h);return h};
const q=g.createProgram();
g.attachShader(q,s(g.VERTEX_SHADER,'attribute vec2 a;void main(){gl_Position=vec4(a,0.,1.);}'));
g.attachShader(q,s(g.FRAGMENT_SHADER,'precision mediump float;uniform float t;void main(){vec2 p=gl_FragCoord.xy*.02;float v=0.;for(int i=0;i<24;i++){v+=sin(p.x+t+float(i))*cos(p.y-t);p*=1.03;}gl_FragColor=vec4(.5+.02*v,.3,.6,1.);}'));
g.linkProgram(q);g.useProgram(q);
g.bindBuffer(g.ARRAY_BUFFER,g.createBuffer());
g.bufferData(g.ARRAY_BUFFER,new Float32Array([-1,-1,3,-1,-1,3]),g.STATIC_DRAW);
g.enableVertexAttribArray(0);g.vertexAttribPointer(0,2,g.FLOAT,false,0,0);
const u=g.getUniformLocation(q,'t');
document.title='gl:'+kind+':'+name;
let n=0,last=performance.now();
const f=now=>{g.uniform1f(u,now/1000);g.drawArrays(g.TRIANGLES,0,3);n++;
if(now-last>=1000){document.title='glfps:'+Math.round(n*1000/(now-last))+(g.isContextLost()?':lost':'');n=0;last=now}
requestAnimationFrame(f)};
requestAnimationFrame(f)}
</script></body></html>"##;

/// One page over the whole window: what a frame and the processor cost while it scrolls, animates
/// and draws with WebGL, and the memory.
fn cost(p: &mut Probe) {
    let ms = |d: Duration| d.as_secs_f64() * 1000.0;
    std::fs::write(p.pages.join("webgl.html"), WEBGL).expect("page");
    let id = p.id();
    p.submit(json!([["c", id, "surface", {"id": "page", "source": "page", "tw": {"w": "full", "h": "full"}}], ["a", 1, id, 0]]));
    let v = p.open("page", &url(p, "heavy"), false);
    println!("cost first frame: {:?} ms", p.first_frame_ms(v, Duration::from_secs(60)));
    std::thread::sleep(Duration::from_secs(5));
    println!("cost heavy memory: {}", sys::footprint_tree());
    let a = sys::cpu_tree();
    std::thread::sleep(Duration::from_secs(5));
    sys::print_cpu("cost heavy at rest, CPU", &a, &sys::cpu_tree(), 5.0);
    let mods = ks::Mods::default();
    let wheel = |dy: f32| Input::Wheel { x: 200.0, y: 300.0, dx: 0.0, dy, precise: false, phase: ks::WheelPhase::Moved, mods };
    let _ = p.views[v].3.take_stats();
    let a = sys::cpu_tree();
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(10) {
        let dy = if (start.elapsed().as_secs() / 2).is_multiple_of(2) { -40.0 } else { 40.0 };
        p.inject(v, wheel(dy));
        std::thread::sleep(Duration::from_millis(16));
    }
    let b = sys::cpu_tree();
    let times: Vec<Instant> = p.log(v).0.lock().unwrap().presents.iter().filter(|(t, ly, ..)| *t > start && *ly == Layer::Main).map(|x| x.0).collect();
    let mut gaps: Vec<f64> = times.windows(2).map(|w| ms(w[1] - w[0])).collect();
    println!("cost scrolling, frames in 10 s: {}", times.len());
    summary("cost scrolling, from a frame to the next", &mut gaps);
    let mut st = p.views[v].3.take_stats();
    summary("cost scrolling, callback to submit", &mut st.to_submit_ms);
    sys::print_cpu("cost scrolling, CPU", &a, &b, 10.0);
    println!("cost scrolled memory: {}", sys::footprint_tree());
    std::thread::sleep(Duration::from_secs(2));
    let mut lat = Vec::new();
    for i in 0..40 {
        let t = Instant::now();
        p.inject(v, wheel(if i < 20 { -40.0 } else { 40.0 }));
        if let Some(f) = p.present_after(v, t, Duration::from_secs(1)) {
            lat.push(ms(f - t));
        }
        std::thread::sleep(Duration::from_millis(150));
    }
    summary("cost one wheel step to its first frame", &mut lat);
    for page in ["animate", "webgl"] {
        let went = Instant::now();
        p.views[v].1.go(&url(p, page));
        if page == "webgl" {
            println!("cost webgl says: {:?}", p.title_since(v, went, "gl:", Duration::from_secs(20)).map(|x| x.1));
        }
        std::thread::sleep(Duration::from_secs(4));
        let t = Instant::now();
        let a = sys::cpu_tree();
        std::thread::sleep(Duration::from_secs(5));
        let b = sys::cpu_tree();
        let n = p.log(v).0.lock().unwrap().presents.iter().filter(|(at, ly, ..)| *at > t && *ly == Layer::Main).count();
        println!("cost {page}, frames in 5 s: {n}");
        sys::print_cpu(&format!("cost {page}, CPU"), &a, &b, 5.0);
        println!("cost {page} memory: {}", sys::footprint_tree());
    }
    let titles: Vec<String> = p.log(v).0.lock().unwrap().events.iter().filter_map(|(_, e)| if let Said::Title(s) = e { s.starts_with("glfps:").then(|| s.clone()) } else { None }).collect();
    println!("cost webgl's own rate: {:?}", &titles[titles.len().saturating_sub(4)..]);
}

/// A person's input to the picture that shows it. The waits between them differ, so that they fall
/// everywhere between two pictures of the engine's.
fn latency(p: &mut Probe) {
    let ms = |d: Duration| d.as_secs_f64() * 1000.0;
    let v = p.open("page", &url(p, "input"), false);
    println!("cold first frame: {:?} ms", p.first_frame_ms(v, Duration::from_secs(30)));
    std::thread::sleep(Duration::from_secs(4));
    let mods = ks::Mods::default();
    let pause = |i: u64| std::thread::sleep(Duration::from_micros(35_000 + i * 3_700 % 16_667));
    let (mut moves, mut moves_drawn) = (Vec::new(), Vec::new());
    for i in 0..300 {
        let x = if i % 2 == 0 { 80.0 } else { 500.0 };
        p.views[v].3.take_stats();
        let t = Instant::now();
        p.inject(v, Input::PointerMove { x, y: 60.0, mods });
        moves.extend(p.present_after(v, t, Duration::from_secs(1)).map(|f| ms(f - t)));
        pause(i);
        moves_drawn.extend(p.drawn_after(v, t));
    }
    p.inject(v, Input::Focus { on: true });
    for down in [true, false] {
        p.inject(v, Input::Button { x: 120.0, y: 190.0, button: ks::Button::Primary, down, clicks: 1, mods });
    }
    std::thread::sleep(Duration::from_millis(500));
    let (mut keys, mut keys_drawn) = (Vec::new(), Vec::new());
    for i in 0..300 {
        let c = char::from(b'a' + (i % 26) as u8).to_string();
        p.views[v].3.take_stats();
        let t = Instant::now();
        p.inject(v, Input::Key { key: ks::Key::Text(c.clone()), down: true, repeat: false, mods, native: 0, text: Some(c.clone()) });
        p.inject(v, Input::Key { key: ks::Key::Text(c), down: false, repeat: false, mods, native: 0, text: None });
        if let Some((seen, _)) = p.title_since(v, t, "key:", Duration::from_secs(1)) {
            keys.extend(p.present_after(v, seen, Duration::from_secs(1)).map(|f| ms(f - t)));
        }
        pause(i);
        keys_drawn.extend(p.drawn_after(v, t));
    }
    summary("move to the engine's picture", &mut moves);
    summary("move to our drawing with it", &mut moves_drawn);
    summary("key to the engine's picture", &mut keys);
    summary("key to our drawing with it", &mut keys_drawn);
    #[cfg(target_os = "linux")]
    {
        let (w, h) = p.log(v).0.lock().unwrap().presents.iter().rev().find(|(_, l, ..)| *l == Layer::Main).map_or((1, 1), |p| (p.2, p.3));
        summary(&format!("a picture of {w}x{h} into shared memory and out of it"), &mut engine::copies(w as usize * h as usize * 4));
    }
    println!("the pictures: {:?}", p.log(v).0.lock().unwrap().kinds);
}

/// Memory with 0, 1 and 5 pages, and how soon it is given back after the last one closed.
fn open_and_close(p: &mut Probe) {
    println!("  0 pages, no engine yet: {}", sys::footprint_tree());
    let mut opened = Vec::new();
    for n in 1..=5 {
        let name = format!("heavy{n}");
        let id = p.id();
        p.submit(json!([["c", id, "surface", {"id": name, "source": name, "tw": {"abs": [20 * n, 20], "w": 640, "h": 480}}], ["a", 1, id, 0]]));
        let i = p.open(&name, &url(p, "heavy"), false);
        opened.push((i, id));
        println!("  page {n}: first picture after {:?} ms", p.first_frame_ms(i, Duration::from_secs(30)));
        if n == 1 || n == 5 {
            std::thread::sleep(Duration::from_secs(5));
            println!("  {n} pages: {}", sys::footprint_tree());
        }
    }
    for (i, id) in opened {
        p.views[i].1.close();
        p.submit(json!([["d", 1, id]]));
        backend().drop_surface(&p.views[i].0);
    }
    let closed = Instant::now();
    for at in [1, 5, 9, 11, 12, 15, 20] {
        std::thread::sleep(Duration::from_secs(at).saturating_sub(closed.elapsed()));
        println!("  {at} s after the last closed: {}", sys::footprint_tree());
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
    let program = std::env::var_os("KIT_WEB_ENGINE").expect("KIT_WEB_ENGINE names the engine's program");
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
        let data_dir = out.join("profile").to_string_lossy().to_string();
        let mut p = Probe { engine: Engine::new(program.into(), Box::new(move || Some(data_dir.clone()))), views: Vec::new(), seq: 0, next_id: 0, rate: 0, keeps_pixels: mode == "scales", pages: pages_dir, out, started };
        match mode.as_str() {
            "reading" => {}
            "memory" | "pages" | "scales" | "cost" => p.submit(json!([["c", 1, "view", {"tw": {"w": "full", "h": "full"}}], ["a", 0, 1, 0]])),
            _ => scene(&mut p),
        }
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match mode.as_str() {
            "measure" => measure(&mut p),
            "reading" => reading(&mut p),
            "states" => states::states(&mut p),
            "scales" => {
                p.next_id = 100;
                scales::scales(&mut p)
            }
            "latency" => latency(&mut p),
            "cost" => {
                p.next_id = 100;
                cost(&mut p)
            }
            "pages" => {
                p.next_id = 100;
                open_and_close(&mut p)
            }
            "memory" => {
                p.next_id = 100;
                memory(&mut p)
            }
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
        p.engine.quit();
        backend().quit();
    });
    // The window's size in points, `WxH`.
    let window = std::env::var("KIT_PROBE_WINDOW").ok().and_then(|s| s.split_once('x').and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?))));
    let (width, height) = window.unwrap_or((1280.0, 860.0));
    let spec = WindowSpec {
        title: "web-probe".into(),
        width,
        height,
        inspect: std::env::var("KIT_INSPECT").ok(),
        backend_args: vec!["--inspect-background".into()],
        ..Default::default()
    };
    backend().run(spec);
    let _ = Op::Blur;
    std::process::exit(0);
}
