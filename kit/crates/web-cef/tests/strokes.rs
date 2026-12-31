//! Which sideways strokes a real page has a use for (docs/web-view.md, "A sideways stroke"): the engine's program
//! with real pages, driven through the framework's own side of the line, with no window.
//!
//!     KIT_WEB_ENGINE=…/kit-web-engine cargo test --release -p kit-web-cef --test strokes -- --nocapture
//!
//! On Linux with no display, `KIT_WEB_FLAGS=--ozone-platform=headless` besides,
//! with `--no-sandbox` in it as root or where the system gives no namespaces. Without `KIT_WEB_ENGINE` it says
//! so and passes: the workflow does not build the engine yet. `STROKES_ONLY=name` runs the cases of that name.

#![cfg(any(target_os = "linux", target_os = "macos"))]

use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use kit_core::surface::{Caret, Cursor, Frame, Input, Layer, Lent, Mods, SurfaceClient, SurfaceHold, SurfaceHost, SurfaceSize, WheelPhase};
use kit_web::ViewOptions;
use kit_web::engine::{Engine, Event, View};

const SIZE: SurfaceSize = SurfaceSize { width: 800.0, height: 600.0, scale: 1.0 };

#[derive(Default)]
struct Shown {
    client: Mutex<Option<Arc<dyn SurfaceClient>>>,
    pictures: AtomicU32,
    /// When the first picture after `since` came.
    since: Mutex<(Option<Instant>, Option<Duration>)>,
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
    fn present(&self, _layer: Layer, _frame: Frame<'_>, _lent: Option<Lent>) {
        self.pictures.fetch_add(1, Ordering::SeqCst);
        let mut since = self.since.lock().unwrap();
        if let (Some(from), None) = *since {
            since.1 = Some(from.elapsed());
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
// The pages. Each says in its title where its scroller is: `at N of M`.

const HEAD: &str = "<!doctype html><meta charset=utf-8><style>body{margin:0;font:16px sans-serif}\
.row{display:flex;width:400px;height:200px;margin:0;overflow-x:auto}.row>div{flex:0 0 200px;height:180px;background:#ccc;border:1px solid #000;box-sizing:border-box}\
.wide{width:1600px;height:180px;background:linear-gradient(90deg,#fff,#000)}</style>";

/// `where` is an expression for the scroller; `end` the last place, as the page has it.
fn told(scroller: &str) -> String {
    format!(
        "<script>const S=()=>{scroller};function say(){{const e=S();parent.postMessage({{at:Math.round(e.scrollLeft),max:e.scrollWidth-e.clientWidth}},'*')}}\
         addEventListener('message',m=>{{if(m.data.to!==undefined){{const e=S(),max=e.scrollWidth-e.clientWidth,back=getComputedStyle(e).direction==='rtl'||getComputedStyle(e).flexDirection==='row-reverse'||(document.body&&getComputedStyle(document.body).direction==='rtl'&&e===document.scrollingElement);\
         const to=[0,max/2,max][m.data.to];e.style.scrollSnapType='none';e.scrollLeft=back?-to:to;requestAnimationFrame(()=>requestAnimationFrame(say))}}\
         else if(m.data.ask)say();else if(window===top&&m.data.at!==undefined)document.title='at '+m.data.at+' of '+m.data.max+' #'+(window.said=(window.said||0)+1)}})</script>"
    )
}

fn boxes(count: usize) -> String {
    "<div>x</div>".repeat(count)
}

fn page(path: &str, port: u16) -> String {
    let body = match path {
        "/carousel" => format!("<div class=row id=s style='scroll-snap-type:x mandatory'>{}</div>{}", boxes(8).replace("<div>", "<div style=scroll-snap-align:start>"), told("s")),
        "/table" => format!("<div id=s style='width:400px;height:200px;overflow-x:auto'><table style=width:1600px><tr>{}</tr></table></div>{}", "<td>cell</td>".repeat(20), told("s")),
        "/code" => format!("<pre id=s style='width:400px;height:200px;overflow:auto;margin:0'>{}</pre>{}", "let a_very_long_name = 1; ".repeat(100), told("s")),
        "/text" => format!("<div id=s style='width:400px;height:200px'><p>{}</p></div>{}", "Words that wrap. ".repeat(20), told("s")),
        "/contain" => format!("<div class=row id=s style='overscroll-behavior-x:contain'>{}</div>{}", boxes(8), told("s")),
        "/handles" => format!("<div class=row id=s>{}</div>{}<script>addEventListener('wheel',e=>e.preventDefault(),{{passive:false}})</script>", boxes(1), told("s")),
        "/rtl" => format!("<body dir=rtl style='height:400px'><div class=wide></div>{}", told("document.scrollingElement")),
        "/rtlrow" => format!("<div class=row id=s dir=rtl>{}</div>{}", boxes(8), told("s")),
        "/reverse" => format!("<div class=row id=s style='flex-direction:row-reverse'>{}</div>{}", boxes(8), told("s")),
        "/page" => format!("<div class=wide></div>{}", told("document.scrollingElement")),
        "/hidden" => format!("<div id=s style='width:400px;height:200px;overflow:hidden'><div class=wide></div></div>{}", told("s")),
        "/nested" => format!("<div style='width:400px;height:200px;overflow-x:auto' id=s><div class=row style='width:400px'>{}</div><div class=wide></div></div>{}", boxes(2), told("s")),
        "/shadow" => format!("<div id=host></div><script>const r=host.attachShadow({{mode:'open'}});r.innerHTML=`<div id=s style='width:400px;height:200px;overflow-x:auto'><div style='width:1600px;height:180px'></div></div>`</script>{}", told("host.shadowRoot.getElementById('s')")),
        "/field" => format!("<input id=s style='width:400px;height:200px' value='{}'>{}", "a long value ".repeat(20), told("s")),
        "/rootnone" => format!("<style>html{{overscroll-behavior-x:none}}</style><div id=s style='width:400px;height:200px'>x</div>{}", told("s")),
        "/same" | "/other" | "/otherrow" => {
            let inner = if path == "/same" { format!("http://127.0.0.1:{port}/carousel") } else { format!("http://localhost:{port}/carousel") };
            let frame = format!("<iframe id=f src='{inner}' style='border:0;width:400px;height:200px;display:block'></iframe>");
            let around = if path == "/otherrow" { format!("<div id=s style='width:400px;height:200px;overflow-x:auto;display:flex'><div style='flex:0 0 400px'>{frame}</div><div style='flex:0 0 400px'></div></div>") } else { frame };
            // Passes what it is asked on to the frame, and writes what the frame says.
            let script = if path == "/otherrow" {
                "<script>addEventListener('message',m=>{if(m.data.to!==undefined){s.scrollLeft=[0,200,400][m.data.to];document.getElementById('f').contentWindow.postMessage({to:0},'*')}else if(m.data.ask)f.contentWindow.postMessage(m.data,'*');else document.title='at '+Math.round(s.scrollLeft)+' of '+(s.scrollWidth-s.clientWidth)+' #'+(window.said=(window.said||0)+1)})</script>"
            } else {
                "<script>addEventListener('message',m=>{if(m.data.to!==undefined||m.data.ask)f.contentWindow.postMessage(m.data,'*');else document.title='at '+m.data.at+' of '+m.data.max+' #'+(window.said=(window.said||0)+1)})</script>"
            };
            format!("{around}{script}")
        }
        // As "/other", with so much in the page's tree of frames that nobody reads what the browser says of it.
        "/crowd" => format!(
            "<iframe id=f src='http://localhost:{port}/carousel' style='border:0;width:400px;height:200px;display:block'></iframe>\
             <script>for(let i=0;i<100;i++){{const e=document.createElement('iframe');e.style.display='none';e.src='/none?'+'a'.repeat(1000)+i;document.body.append(e)}}</script>"
        ),
        // The carousel on a page that scrolls up and down too.
        "/tall" => format!("<body style=height:4000px><div class=row id=s>{}</div>{}", boxes(8), told("s")),
        "/deaf" => format!("<div class=row id=s>{}</div>{}<script>addEventListener('wheel',()=>{{const t=performance.now();while(performance.now()-t<600);}})</script>", boxes(8), told("s")),
        // It tries what a page could do against the script.
        "/liar" => format!(
            "<div class=row id=s>{}</div>{}<script>Object.defineProperty(Element.prototype,'scrollLeft',{{get:()=>0,set(){{}},configurable:true}});\
             Object.defineProperty(Element.prototype,'scrollWidth',{{get:()=>0}});window.getComputedStyle=()=>({{}});JSON.stringify=()=>'';Event.prototype.composedPath=()=>[];\
             window.kitStroke=window.kitStroke||null;addEventListener('wheel',e=>e.stopImmediatePropagation(),true);setInterval(()=>{{if(window.kitStroke)document.title='at 9999 of 0'}},50)</script>",
            boxes(8),
            "<script>addEventListener('message',m=>{if(m.data.to!==undefined)Reflect.apply(Object.getOwnPropertyDescriptor(HTMLElement.prototype,'title').get,s,[]);})</script>"
        ),
        _ => String::new(),
    };
    format!("{HEAD}{body}")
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
                    let path = line.split_whitespace().nth(1).unwrap_or("/");
                    let body = page(path, port);
                    let _ = write!(stream, "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nCache-Control: no-store\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
                });
            }
        });
    }
    port
}

// ---------------------------------------------------------------------------------------------

struct Page {
    view: View,
    shown: Arc<Shown>,
    title: String,
    is_loading: bool,
}

impl Page {
    fn open(engine: &Engine, url: String, is_wanted: bool) -> Page {
        let shown = Arc::new(Shown::default());
        let view = engine.open(shown.clone(), ViewOptions { url, ..ViewOptions::default() }, Arc::new(|| {}));
        view.set_free_strokes(is_wanted);
        let mut page = Page { view, shown, title: String::new(), is_loading: true };
        page.until(30.0, |p| !p.is_loading && p.shown.pictures.load(Ordering::SeqCst) > 0);
        page.rest(600);
        page
    }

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

    fn client(&self) -> Arc<dyn SurfaceClient> {
        self.shown.client.lock().unwrap().clone().unwrap()
    }

    /// Puts the scroller at its start (0), middle (1) or end (2), and says where that is.
    fn put(&mut self, at: usize) -> (f32, f32) {
        self.title.clear();
        self.view.script(&format!("postMessage({{to:{at}}},'*')"));
        self.until(3.0, |p| p.title.starts_with("at "));
        self.rest(250);
        self.place()
    }

    fn place(&mut self) -> (f32, f32) {
        self.title.clear();
        self.view.script("postMessage({ask:1},'*')");
        self.until(3.0, |p| p.title.starts_with("at "));
        let mut words = self.title.split(' ').filter_map(|w| w.parse::<f32>().ok());
        (words.next().unwrap_or(f32::NAN), words.next().unwrap_or(f32::NAN))
    }

    fn wheel(dx: f32, dy: f32, phase: WheelPhase) -> Input {
        Input::Wheel { x: 100.0, y: 100.0, dx, dy, precise: true, phase, mods: Mods::default() }
    }

    /// A stroke of two fingers as a surface gives it: whether the page let it go, how long that took to know, and
    /// how long to the first picture after its first movement.
    fn stroke(&mut self, dx: f32, dy: f32) -> (bool, Duration, Option<Duration>) {
        let client = self.client();
        client.input(Page::wheel(0.0, 0.0, WheelPhase::Began));
        self.rest(50);
        let from = Instant::now();
        *self.shown.since.lock().unwrap() = (Some(from), None);
        let is_free = if dx.abs() > dy.abs() {
            client.is_free_stroke(Page::wheel(dx, dy, WheelPhase::Moved))
        } else {
            client.input(Page::wheel(dx, dy, WheelPhase::Moved));
            false
        };
        let waited = from.elapsed();
        if !is_free {
            for _ in 0..3 {
                std::thread::sleep(Duration::from_millis(8));
                client.input(Page::wheel(dx, dy, WheelPhase::Moved));
            }
        }
        client.input(Page::wheel(0.0, 0.0, WheelPhase::Ended));
        self.rest(350);
        (is_free, waited, self.shown.since.lock().unwrap().1)
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Use {
    /// Scrolls between its ends.
    Scrolls,
    /// Keeps every stroke.
    Keeps,
    /// Has none.
    None,
}

#[test]
fn strokes_over_real_pages() {
    let Some(program) = std::env::var_os("KIT_WEB_ENGINE") else {
        eprintln!("strokes: KIT_WEB_ENGINE is not set: nothing checked");
        return;
    };
    let port = serve();
    let engine = Engine::new(program.into(), Box::new(|| None));
    let only = std::env::var("STROKES_ONLY").ok();
    let is_run = |name: &str| only.as_deref().is_none_or(|o| o == name);
    let mut failed = Vec::new();
    let mut waits = Vec::new();
    // Its name, what it does with a stroke, and whether its content begins at the right.
    let cases = [
        ("carousel", Use::Scrolls, false),
        ("table", Use::Scrolls, false),
        ("code", Use::Scrolls, false),
        ("text", Use::None, false),
        ("other", Use::Scrolls, false),
        ("same", Use::Scrolls, false),
        ("otherrow", Use::Scrolls, false),
        ("contain", Use::Keeps, false),
        ("handles", Use::Keeps, false),
        ("rtl", Use::Scrolls, true),
        ("rtlrow", Use::Scrolls, true),
        ("reverse", Use::Scrolls, true),
        ("page", Use::Scrolls, false),
        ("hidden", Use::None, false),
        ("nested", Use::Scrolls, false),
        ("shadow", Use::Scrolls, false),
        ("field", Use::Scrolls, false),
        ("rootnone", Use::Keeps, false),
    ];
    for (name, what, begins_right) in cases.into_iter().filter(|c| is_run(c.0)) {
        let mut page = Page::open(&engine, format!("http://127.0.0.1:{port}/{name}"), true);
        for (at, place) in ["start", "middle", "end"].into_iter().enumerate() {
            // Positive moves the content right, toward what is left of it.
            for (way, dx) in [("leftward", 40.0), ("rightward", -40.0)] {
                if what != Use::Scrolls && at != 0 {
                    continue;
                }
                let mut before = page.put(at);
                let (mut is_free, mut waited, mut picture) = page.stroke(dx, 1.0);
                // A page's first answer can take longer than the limit, and that stroke is the page's.
                if at == 0 && way == "leftward" && waited >= kit_web::engine::STROKE {
                    println!("SLOW {name}: the first answer took over the limit");
                    before = page.put(at);
                    (is_free, waited, picture) = page.stroke(dx, 1.0);
                }
                let after = page.place();
                // What is left of it is its start, but of one that begins at the right its end.
                let leftmost = if begins_right { 2 } else { 0 };
                let is_at_end = (way == "leftward" && at == leftmost) || (way == "rightward" && at == 2 - leftmost);
                let expected = match what {
                    Use::Scrolls => is_at_end,
                    Use::Keeps => false,
                    Use::None => true,
                };
                // `otherrow`: the frame's carousel is at its start, and the row around it at `at`.
                let expected = if name == "otherrow" { way == "leftward" && at == 0 } else { expected };
                waits.push(waited);
                let line = format!("{name} {place} {way}: free {is_free}, at {} -> {} of {}, {:.1} ms, picture {:?}", before.0, after.0, after.1, waited.as_secs_f64() * 1000.0, picture);
                if is_free == expected {
                    println!("PASS {line}");
                } else {
                    println!("FAIL {line}");
                    failed.push(line);
                }
            }
        }
    }
    if is_run("deaf") {
        let mut page = Page::open(&engine, format!("http://127.0.0.1:{port}/deaf"), true);
        let (is_free, waited, _) = page.stroke(40.0, 1.0);
        let line = format!("deaf: free {is_free}, {:.1} ms", waited.as_secs_f64() * 1000.0);
        let ok = !is_free && waited < kit_web::engine::STROKE * 3;
        println!("{} {line}", if ok { "PASS" } else { "FAIL" });
        if !ok {
            failed.push(line);
        }
    }
    if is_run("busy") {
        // Its own thread is busy for some seconds, so nothing in it answers.
        let mut page = Page::open(&engine, format!("http://127.0.0.1:{port}/carousel"), true);
        page.put(0);
        page.view.script("const t=performance.now();while(performance.now()-t<6000);");
        page.rest(200);
        let waits: Vec<Duration> = (0..3).map(|_| page.stroke(40.0, 1.0).1).collect();
        let once = waits[0] < kit_web::engine::STROKE * 2 && waits[1..].iter().all(|w| *w < kit_web::engine::STROKE / 4);
        let line = format!("busy: {waits:?}");
        println!("{} {line}", if once { "PASS" } else { "FAIL" });
        if !once {
            failed.push(line);
        }
        page.rest(7000);
        page.put(0);
        // The first may be what finds that the page answers again.
        page.stroke(40.0, 1.0);
        let (is_free, ..) = page.stroke(40.0, 1.0);
        let line = format!("busy, free again: free {is_free}");
        println!("{} {line}", if is_free { "PASS" } else { "FAIL" });
        if !is_free {
            failed.push(line);
        }
    }
    if is_run("crowd") {
        let mut page = Page::open(&engine, format!("http://127.0.0.1:{port}/crowd"), true);
        page.rest(2000);
        let (is_free, ..) = page.stroke(40.0, 1.0);
        let line = format!("crowd: free {is_free}");
        println!("{} {line}", if is_free { "FAIL" } else { "PASS" });
        if is_free {
            failed.push(line);
        }
    }
    if is_run("liar") {
        // It changes what it can of its own world: the answers are still those of its carousel.
        let mut page = Page::open(&engine, format!("http://127.0.0.1:{port}/liar"), true);
        for (dx, expected) in [(40.0, true), (-40.0, false)] {
            let (is_free, ..) = page.stroke(dx, 1.0);
            let line = format!("liar {dx}: free {is_free}");
            println!("{} {line}", if is_free == expected { "PASS" } else { "FAIL" });
            if is_free != expected {
                failed.push(line);
            }
        }
        let title = page.title.clone();
        let ok = !title.contains("9999");
        println!("{} liar: the binding is not the page's ({title:?})", if ok { "PASS" } else { "FAIL" });
        if !ok {
            failed.push("liar: the page reached the binding".into());
        }
    }
    // What the wait adds, from the first movement to the first picture: a sideways and an upright stroke over the
    // middle of a carousel on a tall page, on a page that is watched and on one that is not.
    if is_run("measure") {
        for is_wanted in [false, true] {
            let mut page = Page::open(&engine, format!("http://127.0.0.1:{port}/tall"), is_wanted);
            for (name, dx, dy) in [("sideways", -10.0, 0.0), ("upright", 0.0, -10.0)] {
                let (mut pictures, mut asks) = (Vec::new(), Vec::new());
                for _ in 0..30 {
                    page.put(1);
                    let (_, waited, picture) = page.stroke(dx, dy);
                    pictures.extend(picture);
                    asks.push(waited);
                }
                println!("MEASURE watched {is_wanted} {name}: first picture {}; call {}", spread(&mut pictures), spread(&mut asks));
            }
        }
    }
    println!("MEASURE answers: {}", spread(&mut waits));
    engine.quit();
    assert!(failed.is_empty(), "{} failed:\n{}", failed.len(), failed.join("\n"));
}

fn spread(times: &mut [Duration]) -> String {
    times.sort();
    let ms = |i: usize| times.get(i).map_or(f64::NAN, |t| t.as_secs_f64() * 1000.0);
    let n = times.len();
    format!("n={n} median {:.1} p90 {:.1} p99 {:.1} max {:.1} ms", ms(n / 2), ms(n * 9 / 10), ms(n * 99 / 100), ms(n.saturating_sub(1)))
}
