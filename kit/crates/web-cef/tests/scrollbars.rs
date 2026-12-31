//! A real page's scroll bars (docs/web-view.md, "Scroll bars"): the engine's program with real pages, its
//! pictures and the pages' own widths.
//!
//!     KIT_WEB_ENGINE=…/kit-web-engine KIT_WEB_FLAGS="--ozone-platform=headless --disable-gpu" \
//!         cargo test --release -p kit-web-cef --test scrollbars -- --nocapture
//!
//! With `--no-sandbox` in the flags besides, as root or where the system gives no namespaces. Without
//! `KIT_WEB_ENGINE` it says so and passes: the workflow does not build the engine yet. `SCROLLBARS_OUT=folder`
//! keeps the pictures there.

// macOS draws what the system's setting says, which a check cannot choose.
#![cfg(target_os = "linux")]

use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use kit_core::surface::{Button, Caret, Cursor, Frame, FrameHandle, Input, Layer, Lent, Mods, SurfaceClient, SurfaceHold, SurfaceHost, SurfaceSize, WheelPhase};
use kit_web::ViewOptions;
use kit_web::engine::{Engine, Event, View};

const W: usize = 400;
const H: usize = 300;
const SIZE: SurfaceSize = SurfaceSize { width: W as f32, height: H as f32, scale: 1.0 };
/// An engine that draws nothing for so long does not start here.
const START: f32 = 40.0;

type Picture = Vec<[u8; 3]>;

#[derive(Default)]
struct Shown {
    client: Mutex<Option<Arc<dyn SurfaceClient>>>,
    picture: Mutex<Picture>,
}

impl SurfaceHost for Shown {
    fn attach(self: Arc<Self>, client: Arc<dyn SurfaceClient>) -> Arc<dyn SurfaceHold> {
        *self.client.lock().unwrap() = Some(client);
        self
    }
    fn size(&self) -> Option<SurfaceSize> {
        Some(SIZE)
    }
    fn leave(&self, _client: &dyn SurfaceClient) {}
}

impl SurfaceHold for Shown {
    fn present(&self, layer: Layer, frame: Frame<'_>, _lent: Option<Lent>) {
        if let (Layer::Main, FrameHandle::Bgra { data, stride }) = (layer, frame.handle) {
            let rows = data.chunks(stride as usize).take(H);
            *self.picture.lock().unwrap() = rows.flat_map(|row| row.chunks(4).take(W).map(|p| [p[2], p[1], p[0]])).collect();
        }
    }
    fn popup(&self, _rect: Option<[f32; 4]>) {}
    fn cursor(&self, _cursor: Cursor) {}
    fn focus_next(&self, _forward: bool) {}
    fn caret(&self, _caret: Option<Caret>) {}
    fn clear(&self) {}
    fn stop(&self) {}
    fn end(&self) {}
}

// ---------------------------------------------------------------------------------------------
// The pages. Each says in its title how wide it is, how much of its box its bars take, and where it is.

const REPORT: &str = "<script>function tell(){const e=document.scrollingElement,b=document.getElementById('b');\
document.title=[innerWidth-e.clientWidth,b?b.offsetWidth-b.clientWidth:0,Math.round(b?b.scrollTop:e.scrollTop+e.scrollLeft),(window.n=(window.n||0)+1)].join(' ')}</script>";

fn page(path: &str, port: u16) -> String {
    let rows = |n: usize| (0..n).map(|i| format!("<p style='margin:0 40px 8px 0'>Line {i} of a page long enough to scroll.</p>")).collect::<String>();
    let boxed = |dir: &str| format!("<div id=b dir={dir} style='width:220px;height:150px;overflow:auto;margin:20px;border:1px solid #888'>{}</div>", rows(30));
    let body = match path {
        "/light" => rows(60),
        "/dark" => format!("<style>:root{{color-scheme:dark}}</style>{}", rows(60)),
        // Dark by its own colors, and says nothing of a scheme.
        "/darkbg" => format!("<style>body{{background:#111;color:#eee}}</style>{}", rows(60)),
        "/custom" => format!("<style>::-webkit-scrollbar{{width:14px;background:#ff0}}::-webkit-scrollbar-thumb{{background:#f00}}</style>{}", rows(60)),
        "/standard" => format!("<style>html{{scrollbar-color:#0a0 #fd0}}</style>{}", rows(60)),
        "/box" => boxed("ltr"),
        "/rtlbox" => boxed("rtl"),
        "/rtl" => format!("<body dir=rtl>{}", rows(60)),
        "/wide" => "<div style='width:1600px;height:100px;background:#ccc'></div>".into(),
        // Of another site, so a process of its own.
        "/frame" => format!("<iframe style='border:0;width:400px;height:300px;display:block' src='http://localhost:{port}/light'></iframe>"),
        _ => String::new(),
    };
    format!("<!doctype html><meta charset=utf-8><style>body{{margin:0;font:14px sans-serif}}</style>{body}{REPORT}")
}

fn serve() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let also = TcpListener::bind(("::1", port)).ok();
    for listener in [Some(listener), also].into_iter().flatten() {
        std::thread::spawn(move || {
            for mut stream in listener.incoming().flatten() {
                std::thread::spawn(move || {
                    let mut request = [0; 4096];
                    let read = stream.read(&mut request).unwrap_or(0);
                    let line = String::from_utf8_lossy(&request[..read]).into_owned();
                    let body = page(line.split_whitespace().nth(1).unwrap_or("/"), port);
                    let _ = write!(stream, "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nCache-Control: no-store\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
                });
            }
        });
    }
    port
}

// ---------------------------------------------------------------------------------------------

/// Where a page's bar is to be: a strip along one edge of the page or of its box, left, top, right, bottom.
struct Strip {
    area: [usize; 4],
    /// The edge of the page or box that the bar lies along, and whether the bar is upright.
    edge: usize,
    is_upright: bool,
}

/// What is drawn in a strip that is not its ground: how thick, how far from the edge, how long, and the color
/// in its middle.
#[derive(Debug)]
struct Bar {
    thick: usize,
    gap: usize,
    long: usize,
    color: [u8; 3],
    ground: [u8; 3],
}

fn bar(picture: &Picture, strip: &Strip) -> Option<Bar> {
    let [left, top, right, bottom] = strip.area;
    let ground = picture[top * W + left];
    let drawn: Vec<(usize, usize)> = (top..bottom).flat_map(|y| (left..right).map(move |x| (x, y))).filter(|&(x, y)| picture[y * W + x] != ground).collect();
    let span = |of: fn(&(usize, usize)) -> usize| Some((drawn.iter().map(of).min()?, drawn.iter().map(of).max()?));
    let ((x0, x1), (y0, y1)) = (span(|p| p.0)?, span(|p| p.1)?);
    let (thick, long) = if strip.is_upright { (x1 - x0 + 1, y1 - y0 + 1) } else { (y1 - y0 + 1, x1 - x0 + 1) };
    let low = if strip.is_upright { x0 } else { y0 };
    let high = if strip.is_upright { x1 } else { y1 };
    let gap = if strip.edge > high { strip.edge - high - 1 } else { low - strip.edge };
    Some(Bar { thick, gap, long, color: picture[(y0 + y1) / 2 * W + (x0 + x1) / 2], ground })
}

struct Page {
    view: View,
    shown: Arc<Shown>,
    title: String,
    is_loading: bool,
    name: &'static str,
}

impl Page {
    fn hear(&mut self) {
        for event in self.view.hear() {
            if let Event::State(state) = event {
                (self.title, self.is_loading) = (state.title, state.is_loading);
            }
        }
    }

    fn until(&mut self, seconds: f32, is_so: impl Fn(&Page) -> bool) -> bool {
        let end = Instant::now() + Duration::from_secs_f32(seconds);
        loop {
            self.hear();
            if is_so(self) {
                return true;
            }
            if Instant::now() > end {
                return false;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    fn rest(&mut self, ms: u64) {
        std::thread::sleep(Duration::from_millis(ms));
        self.hear();
    }

    fn input(&self, input: Input) {
        self.shown.client.lock().unwrap().clone().unwrap().input(input);
    }

    /// The picture now.
    fn picture(&self, what: &str) -> Picture {
        let picture = self.shown.picture.lock().unwrap().clone();
        if let Ok(out) = std::env::var("SCROLLBARS_OUT") {
            std::fs::create_dir_all(&out).unwrap();
            let mut file = std::fs::File::create(format!("{out}/{}-{what}.ppm", self.name)).unwrap();
            write!(file, "P6\n{W} {H}\n255\n").unwrap();
            file.write_all(picture.as_flattened()).unwrap();
        }
        picture
    }

    /// What the page says of itself: the width its bars take, the same of its box, and where it is.
    fn says(&mut self) -> [i32; 3] {
        self.title.clear();
        self.view.script("tell()");
        assert!(self.until(5.0, |p| !p.title.is_empty()), "{}: the page said nothing", self.name);
        let mut words = self.title.split(' ').map(|w| w.parse().unwrap_or(-1));
        std::array::from_fn(|_| words.next().unwrap_or(-1))
    }

    fn wheel(&mut self, [x, y]: [f32; 2], [dx, dy]: [f32; 2]) {
        let wheel = |dx, dy, phase| Input::Wheel { x, y, dx, dy, precise: true, phase, mods: Mods::default() };
        self.input(wheel(0.0, 0.0, WheelPhase::Began));
        for _ in 0..3 {
            self.input(wheel(dx, dy, WheelPhase::Moved));
            self.rest(16);
        }
        self.input(wheel(0.0, 0.0, WheelPhase::Ended));
    }

    fn move_to(&self, [x, y]: [f32; 2]) {
        self.input(Input::PointerMove { x, y, mods: Mods::default() });
    }

    fn button(&self, [x, y]: [f32; 2], down: bool) {
        self.input(Input::Button { x, y, button: Button::Primary, down, clicks: 1, mods: Mods::default() });
    }
}

/// Ours over `ground` (`--scroll-bar-thumb` in design/theme.css): black at 0.50 over a light page, white at 0.55
/// over a dark one. The engine's own are within a few steps of it.
fn is_our_color(bar: &Bar) -> bool {
    let is_light = bar.ground[0] > 128;
    let (ink, share) = if is_light { (0.0, 0.5) } else { (255.0, 0.55) };
    bar.color.iter().zip(bar.ground).all(|(&c, g)| (f32::from(c) - (f32::from(g) * (1.0 - share) + ink * share)).abs() <= 20.0)
}

#[test]
fn scroll_bars_of_real_pages() {
    let Some(program) = std::env::var_os("KIT_WEB_ENGINE") else {
        eprintln!("scrollbars: KIT_WEB_ENGINE is not set: nothing checked");
        return;
    };
    let port = serve();
    let engine = Engine::new(program.into(), Box::new(|| None));
    let side = Strip { area: [380, 0, W, H], edge: W, is_upright: true };
    let in_box = Strip { area: [222, 22, 241, 170], edge: 241, is_upright: true };
    let box_start = Strip { area: [21, 22, 40, 170], edge: 21, is_upright: true };
    let below = Strip { area: [0, 280, W, H], edge: H, is_upright: false };
    let mut failed = Vec::new();
    for name in ["light", "dark", "darkbg", "custom", "standard", "box", "rtlbox", "rtl", "wide", "frame"] {
        let strip = match name {
            "box" => &in_box,
            "rtlbox" => &box_start,
            "wide" => &below,
            _ => &side,
        };
        let shown = Arc::new(Shown::default());
        let view = engine.open(shown.clone(), ViewOptions { url: format!("http://127.0.0.1:{port}/{name}"), ..ViewOptions::default() }, Arc::new(|| {}));
        let mut page = Page { view, shown, title: String::new(), is_loading: true, name };
        assert!(page.until(START, |p| !p.is_loading && !p.shown.picture.lock().unwrap().is_empty()), "{name}: the engine drew no page in {START} s");
        page.rest(1500);
        let mut is = |what: &str, is_so: bool, seen: String| {
            println!("{} {name}.{what}: {seen}", if is_so { "PASS" } else { "FAIL" });
            if !is_so {
                failed.push(format!("{name}.{what}"));
            }
        };

        // The page's width: only a site's own bar takes any. A box keeps its border of 1 on each side.
        let [page_takes, box_takes, _] = page.says();
        let expected = [if name == "custom" { 14 } else { 0 }, if name.ends_with("box") { 2 } else { 0 }];
        is("width", [page_takes, box_takes] == expected, format!("the bars take {page_takes} of the page and {box_takes} of its box"));

        let rest = bar(&page.picture("rest"), strip);
        if name != "custom" {
            is("rest", rest.is_none(), format!("{rest:?}"));
        }

        // Over the box where there is one, else mid page.
        let at = if name.ends_with("box") { [100.0, 100.0] } else { [200.0, 150.0] };
        let by = if name == "wide" { [-30.0, 0.0] } else { [0.0, -30.0] };
        page.wheel(at, by);
        page.rest(250);
        let shown = bar(&page.picture("scrolled"), strip);
        let seen = format!("{shown:?}");
        is("thumb", shown.as_ref().is_some_and(|b| match name {
            "custom" => b.thick == 14 && b.color == [255, 255, 0],
            "standard" => b.color == [0, 0xaa, 0] && b.thick == 4,
            _ => b.thick == 4 && b.gap == 3 && b.long >= 17 && is_our_color(b),
        }), seen);
        if name == "custom" {
            continue;
        }

        page.rest(2500);
        let faded = bar(&page.picture("faded"), strip);
        is("fades", faded.is_none(), format!("{faded:?}"));
        // The pointer alone does not bring it back.
        let edge = match name {
            "box" => [236.0, 60.0],
            "rtlbox" => [25.0, 60.0],
            "wide" => [100.0, H as f32 - 5.0],
            _ => [W as f32 - 5.0, 60.0],
        };
        page.move_to(edge);
        page.rest(400);
        let alone = bar(&page.picture("alone"), strip);
        is("pointer-alone", alone.is_none(), format!("{alone:?}"));
        if name == "frame" {
            continue;
        }

        // Shown again, and dragged by 60.
        page.move_to(at);
        page.wheel(at, by);
        page.rest(200);
        page.move_to(edge);
        page.rest(400);
        page.picture("hover");
        let [_, _, from] = page.says();
        page.button(edge, true);
        for step in [15.0, 30.0, 45.0, 60.0] {
            page.move_to(if name == "wide" { [edge[0] + step, edge[1]] } else { [edge[0], edge[1] + step] });
            page.rest(30);
        }
        page.rest(200);
        let [_, _, to] = page.says();
        page.button(if name == "wide" { [edge[0] + 60.0, edge[1]] } else { [edge[0], edge[1] + 60.0] }, false);
        // The engine's bar on a right-to-left page stays at the right; the others are under the pointer.
        is("drag", to - from > 150, format!("from {from} to {to}"));
    }
    assert!(failed.is_empty(), "{failed:?}");
}
