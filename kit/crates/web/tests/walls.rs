//! The walls around a page's process, with a real engine (docs/web-view.md, "What shuts a page in"). No run
//! of the workflow has a real engine, so these are run by hand or in a job, each where it says:
//!
//!     KIT_WEB_ENGINE=... cargo test -p kit-web --test walls NAME -- --ignored --test-threads=1
#![cfg(target_os = "linux")]

use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use kit_core::surface::{Caret, Cursor, Frame, Layer, Lent, SurfaceClient, SurfaceHold, SurfaceHost, SurfaceSize};
use kit_web::ViewOptions;
use kit_web::engine::{Engine, Event, Standing, View};

const LIMIT: Duration = Duration::from_secs(60);

struct Screen {
    client: Mutex<Option<Arc<dyn SurfaceClient>>>,
    news: Sender<()>,
}

struct Hold(Arc<Screen>);

impl SurfaceHost for Screen {
    fn attach(self: Arc<Self>, client: Arc<dyn SurfaceClient>) -> Arc<dyn SurfaceHold> {
        *self.client.lock().unwrap() = Some(client);
        Arc::new(Hold(self))
    }
    fn size(&self) -> Option<SurfaceSize> {
        Some(SurfaceSize { width: 400.0, height: 300.0, scale: 1.0 })
    }
    fn leave(&self, _: &dyn SurfaceClient) {}
}

impl SurfaceHold for Hold {
    fn present(&self, _: Layer, _: Frame<'_>, _: Option<Lent>) {
        self.0.news.send(()).ok();
    }
    fn popup(&self, _: Option<[f32; 4]>) {}
    fn cursor(&self, _: Cursor) {}
    fn focus_next(&self, _: bool) {}
    fn caret(&self, _: Option<Caret>) {}
    fn clear(&self) {}
    fn stop(&self) {}
    fn end(&self) {}
}

/// A server on this computer only, whose one page says its name in its title. Its address.
fn serve(host: &str) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{host}:{}/", listener.local_addr().unwrap().port());
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            std::thread::spawn(move || {
                let mut lines = BufReader::new(stream.try_clone().unwrap()).lines();
                let asked = lines.next().and_then(Result::ok).unwrap_or_default();
                lines.by_ref().take_while(|l| l.as_ref().is_ok_and(|l| !l.is_empty())).for_each(drop);
                // `/hang` draws once and then never gives its process back.
                let body = if asked.starts_with("GET /hang") {
                    "<!doctype html><title>hung</title><body style=background:#cde>page<script>setTimeout(()=>{for(;;);},500)</script>"
                } else {
                    "<!doctype html><title>done</title><body style=background:#cde>page"
                };
                let head = format!("HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len());
                stream.write_all((head + body).as_bytes()).ok();
            });
        }
    });
    address
}

struct Page {
    view: View,
    news: Receiver<()>,
    title: String,
    pictures: bool,
}

fn open(engine: &Engine, address: &str) -> Page {
    let (news, told) = channel();
    let screen = Arc::new(Screen { client: Mutex::default(), news: news.clone() });
    let options = ViewOptions { url: address.into(), ..ViewOptions::default() };
    let view = engine.open(screen, options, Arc::new(move || _ = news.send(())));
    Page { view, news: told, title: String::new(), pictures: false }
}

impl Page {
    /// Waits for a title and a picture. `Err` is why there is none.
    fn until(&mut self, is: impl Fn(&Page) -> bool) -> Result<(), String> {
        let end = Instant::now() + LIMIT;
        loop {
            for event in self.view.hear() {
                match event {
                    Event::State(s) => {
                        if s.standing == Standing::Stopped {
                            return Err("stopped".into());
                        }
                        self.title = s.title;
                    }
                    Event::FirstPicture { .. } => self.pictures = true,
                    Event::LoadFailed { reason, .. } => return Err(reason),
                    _ => {}
                }
            }
            if is(self) {
                return Ok(());
            }
            let left = end.saturating_duration_since(Instant::now());
            if self.news.recv_timeout(left).is_err() {
                return Err(format!("nothing within {LIMIT:?}; the title is {:?}", self.title));
            }
        }
    }
}

/// The processes that draw pages: the engine's, by the thread that only such a one has.
fn page_processes() -> Vec<u32> {
    let all = std::fs::read_dir("/proc").unwrap().flatten().filter_map(|e| e.file_name().to_str()?.parse::<u32>().ok());
    all.filter(|pid| {
        let started_as = std::fs::read_to_string(format!("/proc/{pid}/cmdline")).unwrap_or_default();
        let Ok(threads) = std::fs::read_dir(format!("/proc/{pid}/task")) else { return false };
        started_as.contains("kit-web-engine") && threads.flatten().any(|t| std::fs::read_to_string(t.path().join("comm")).is_ok_and(|c| c.trim() == "Compositor"))
    })
    .collect()
}

fn status(pid: u32, field: &str) -> Vec<String> {
    let status = std::fs::read_to_string(format!("/proc/{pid}/status")).unwrap_or_default();
    let line = status.lines().find_map(|l| l.strip_prefix(field)?.strip_prefix(':')).unwrap_or_default();
    line.split_whitespace().map(String::from).collect()
}

fn engine() -> Engine {
    let program = PathBuf::from(std::env::var_os("KIT_WEB_ENGINE").expect("KIT_WEB_ENGINE: the real engine"));
    Engine::new(program, Box::new(|| None))
}

/// Where Chromium has a way: a development run on a system with namespaces, or a package with its helper.
#[test]
#[ignore = "needs a real engine: KIT_WEB_ENGINE"]
fn a_pages_process_is_shut_in() {
    let engine = engine();
    let address = serve("127.0.0.1");
    let port: u16 = address.trim_end_matches('/').rsplit(':').next().unwrap().parse().unwrap();
    let mut page = open(&engine, &address);
    page.until(|p| p.title == "done" && p.pictures).unwrap();
    let pages = page_processes();
    assert!(!pages.is_empty(), "no process that draws a page was found");
    for pid in pages {
        assert_eq!(status(pid, "Seccomp"), ["2"], "{pid}: no filter");
        assert_eq!(status(pid, "NoNewPrivs"), ["1"], "{pid}: may gain rights");
        assert!(status(pid, "NSpid").len() > 1, "{pid}: in our own space of processes");
        assert!(!sees_listener(&pid.to_string(), port), "{pid}: on our network");
    }
    assert!(sees_listener("self", port), "our own server is not listed, so the check says nothing");
    engine.quit();
}

/// Whether the server at `port` is among the sockets of the network that `who` is in. A list that cannot be
/// read says nothing, so it fails the check.
fn sees_listener(who: &str, port: u16) -> bool {
    let list = std::fs::read_to_string(format!("/proc/{who}/net/tcp")).unwrap_or_else(|e| panic!("{who}: its network cannot be read: {e}"));
    list.lines().any(|l| l.contains(&format!(" 0100007F:{port:04X} ")))
}

/// Waits until `is`, for at most `limit`.
fn within(limit: Duration, what: &str, mut is: impl FnMut() -> bool) {
    let end = Instant::now() + limit;
    while !is() {
        assert!(Instant::now() < end, "not within {limit:?}: {what}");
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// A page's process that ends is told at once, and a page that never gives its process back ends when closed.
#[test]
#[ignore = "needs a real engine: KIT_WEB_ENGINE"]
fn a_pages_process_ends_and_is_told() {
    let engine = engine();
    let address = serve("127.0.0.1");
    let mut page = open(&engine, &address);
    page.until(|p| p.title == "done" && p.pictures).unwrap();
    let first = page_processes();
    for pid in &first {
        // SAFETY: a signal to a process that this check found among the engine's.
        unsafe { libc::kill(*pid as libc::pid_t, libc::SIGKILL) };
    }
    within(Duration::from_secs(10), "the page was told that its process ended", || {
        page.view.hear();
        page.view.state().is_some_and(|s| s.standing == Standing::Stopped && !s.is_loading)
    });
    drop(page);
    let mut hung = open(&engine, &(address + "hang"));
    hung.until(|p| p.title == "hung" && p.pictures).unwrap();
    std::thread::sleep(Duration::from_secs(1));
    let busy = page_processes();
    assert!(!busy.is_empty(), "no process that draws a page was found");
    drop(hung);
    within(Duration::from_secs(40), "the hung page's process ended", || busy.iter().all(|pid| !page_processes().contains(pid)));
    let began = Instant::now();
    engine.quit();
    println!("quit took {:?}", began.elapsed());
}

/// Where there is no way: a package with no helper, or with one that gets no smaller sandbox, an engine updated
/// under the open app, or a run outside a package with no namespaces that did not ask for open pages.
/// `KIT_WEB_WHY` holds words of the reason that this run is to get.
#[test]
#[ignore = "needs a real engine where there is no way: KIT_WEB_ENGINE and KIT_WEB_WHY"]
fn with_no_way_no_page_is_shown() {
    let want = std::env::var("KIT_WEB_WHY").expect("KIT_WEB_WHY: words of the reason");
    let engine = engine();
    let address = serve("127.0.0.1");
    let page = open(&engine, &address);
    let end = Instant::now() + LIMIT;
    let why = loop {
        let heard = page.view.hear();
        assert!(!page.pictures && !heard.iter().any(|e| matches!(e, Event::FirstPicture { .. })), "a page was drawn");
        if let Some(reason) = heard.into_iter().find_map(|e| match e {
            Event::LoadFailed { reason, .. } => Some(reason),
            _ => None,
        }) {
            break reason;
        }
        assert!(page.news.recv_timeout(end.saturating_duration_since(Instant::now())).is_ok(), "nothing was told within {LIMIT:?}");
    };
    assert!(why.contains(&want), "{why}");
    assert!(page.view.state().is_some_and(|s| s.standing == Standing::Stopped));
    assert_eq!(page_processes(), Vec::<u32>::new());
    engine.quit();
}
