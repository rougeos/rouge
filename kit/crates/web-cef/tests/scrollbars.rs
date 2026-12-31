//! A trial: pictures and numbers of a page's scroll bars with whatever `KIT_WEB_FLAGS` says.

#![cfg(target_os = "linux")]

use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use kit_core::surface::{Button, Caret, Cursor, Frame, FrameHandle, Input, Layer, Lent, Mods, SurfaceClient, SurfaceHold, SurfaceHost, SurfaceSize, WheelPhase};
use kit_web::ViewOptions;
use kit_web::engine::{Engine, Event, View};

const W: u32 = 400;
const H: u32 = 300;
const SIZE: SurfaceSize = SurfaceSize { width: W as f32, height: H as f32, scale: 1.0 };

#[derive(Default)]
struct Shown {
    client: Mutex<Option<Arc<dyn SurfaceClient>>>,
    picture: Mutex<Vec<u8>>,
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
        if layer != Layer::Main {
            return;
        }
        if let FrameHandle::Bgra { data, stride } = frame.handle {
            let mut rgb = Vec::with_capacity((W * H * 3) as usize);
            for row in data.chunks(stride as usize).take(H as usize) {
                for p in row.chunks(4).take(W as usize) {
                    rgb.extend([p[2], p[1], p[0]]);
                }
            }
            *self.picture.lock().unwrap() = rgb;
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

const REPORT: &str = "<script>function tell(){const e=document.scrollingElement,b=document.getElementById('b');\
document.title='w='+innerWidth+' c='+e.clientWidth+' h='+e.clientHeight+' top='+Math.round(e.scrollTop)+' left='+Math.round(e.scrollLeft)\
+(b?' box='+(b.offsetWidth-b.clientWidth)+' btop='+Math.round(b.scrollTop):'')+' #'+(window.n=(window.n||0)+1)}</script>";

fn page(path: &str) -> String {
    let rows = |n: usize| (0..n).map(|i| format!("<p style='margin:0 0 8px'>Line {i} of a page that is long enough to scroll, and wide.</p>")).collect::<String>();
    let head = "<!doctype html><meta charset=utf-8><style>body{margin:0;font:14px sans-serif}</style>";
    let body = match path {
        "/light" => rows(60),
        "/dark" => format!("<style>:root{{color-scheme:dark}}</style>{}", rows(60)),
        "/darkbg" => format!("<style>body{{background:#111;color:#eee}}</style>{}", rows(60)),
        "/custom" => format!("<style>::-webkit-scrollbar{{width:14px;height:14px;background:#ff0}}::-webkit-scrollbar-thumb{{background:#f00}}</style>{}", rows(60)),
        "/standard" => format!("<style>html,#b{{scrollbar-color:#0a0 #fd0}}</style>{}", rows(60)),
        "/box" => format!("<div id=b style='width:220px;height:150px;overflow:auto;margin:20px;border:1px solid #888'>{}</div>", rows(30)),
        "/rtl" => format!("<body dir=rtl>{}", rows(60)),
        "/wide" => "<div style='width:1600px;height:100px;background:linear-gradient(90deg,#fff,#ccc)'>wide</div>".to_string(),
        _ => String::new(),
    };
    format!("{head}{body}{REPORT}")
}

fn serve() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            std::thread::spawn(move || {
                let mut request = [0; 4096];
                let read = stream.read(&mut request).unwrap_or(0);
                let line = String::from_utf8_lossy(&request[..read]).into_owned();
                let body = page(line.split_whitespace().nth(1).unwrap_or("/"));
                let _ = write!(stream, "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nCache-Control: no-store\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
            });
        }
    });
    port
}

struct Page {
    view: View,
    shown: Arc<Shown>,
    title: String,
    is_loading: bool,
    out: String,
    name: String,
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

    fn snap(&mut self, what: &str) {
        self.title.clear();
        self.view.script("tell()");
        self.until(3.0, |p| p.title.starts_with("w="));
        let picture = self.shown.picture.lock().unwrap().clone();
        println!("{} {what}: {}", self.name, self.title);
        let mut file = std::fs::File::create(format!("{}/{}-{what}.ppm", self.out, self.name)).unwrap();
        write!(file, "P6\n{W} {H}\n255\n").unwrap();
        file.write_all(&picture).unwrap();
    }

    fn wheel(&mut self, x: f32, y: f32, dx: f32, dy: f32) {
        let wheel = |dx, dy, phase| Input::Wheel { x, y, dx, dy, precise: true, phase, mods: Mods::default() };
        self.input(wheel(0.0, 0.0, WheelPhase::Began));
        for _ in 0..3 {
            self.input(wheel(dx, dy, WheelPhase::Moved));
            self.rest(16);
        }
        self.input(wheel(0.0, 0.0, WheelPhase::Ended));
    }

    fn move_to(&self, x: f32, y: f32) {
        self.input(Input::PointerMove { x, y, mods: Mods::default() });
    }

    fn button(&self, x: f32, y: f32, down: bool) {
        self.input(Input::Button { x, y, button: Button::Primary, down, clicks: 1, mods: Mods::default() });
    }
}

#[test]
fn scroll_bars_of_real_pages() {
    let Some(program) = std::env::var_os("KIT_WEB_ENGINE") else {
        eprintln!("scrollbars: KIT_WEB_ENGINE is not set: nothing checked");
        return;
    };
    let out = std::env::var("SCROLLBARS_OUT").unwrap();
    std::fs::create_dir_all(&out).unwrap();
    let port = serve();
    let engine = Engine::new(program.into(), Box::new(|| None));
    for name in ["light", "dark", "darkbg", "custom", "standard", "box", "rtl", "wide"] {
        let shown = Arc::new(Shown::default());
        let view = engine.open(shown.clone(), ViewOptions { url: format!("http://127.0.0.1:{port}/{name}"), ..ViewOptions::default() }, Arc::new(|| {}));
        let mut page = Page { view, shown, title: String::new(), is_loading: true, out: out.clone(), name: name.into() };
        assert!(page.until(40.0, |p| !p.is_loading && !p.shown.picture.lock().unwrap().is_empty()), "{name}: the engine drew no page in 40 s");
        page.rest(1500);
        page.snap("rest");
        // Over the box where there is one, else mid page.
        let (x, y) = if name == "box" { (100.0, 100.0) } else { (200.0, 150.0) };
        let (dx, dy) = if name == "wide" { (-30.0, 0.0) } else { (0.0, -30.0) };
        page.wheel(x, y, dx, dy);
        page.rest(250);
        page.snap("scrolled");
        page.rest(2500);
        page.snap("faded");
        // The pointer on the bar while it shows.
        let edge = match name {
            "box" => (20.0 + 220.0 - 4.0, 60.0),
            "rtl" => (4.0, 60.0),
            "wide" => (100.0, H as f32 - 4.0),
            _ => (W as f32 - 4.0, 60.0),
        };
        page.wheel(x, y, dx, dy);
        page.rest(200);
        page.move_to(edge.0, edge.1);
        page.rest(500);
        page.snap("hover");
        // Drag what is under the pointer, by 60 along the bar.
        page.button(edge.0, edge.1, true);
        let along = |by: f32| if name == "wide" { (edge.0 + by, edge.1) } else { (edge.0, edge.1 + by) };
        for by in [15.0, 30.0, 45.0, 60.0] {
            let (mx, my) = along(by);
            page.move_to(mx, my);
            page.rest(30);
        }
        page.rest(200);
        page.snap("dragged");
        let (mx, my) = along(60.0);
        page.button(mx, my, false);
        // Press far along the track.
        let (fx, fy) = match name {
            "box" => (edge.0, 150.0),
            "wide" => (W as f32 - 40.0, edge.1),
            _ => (edge.0, H as f32 - 30.0),
        };
        page.move_to(fx, fy);
        page.button(fx, fy, true);
        page.rest(60);
        page.button(fx, fy, false);
        page.rest(600);
        page.snap("pressed");
    }
}
