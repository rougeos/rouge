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
                lines.by_ref().take_while(|l| l.as_ref().is_ok_and(|l| !l.is_empty())).for_each(drop);
                let body = "<!doctype html><title>done</title><body style=background:#cde>page";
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
    let mut page = open(&engine, &serve("127.0.0.1"));
    page.until(|p| p.title == "done" && p.pictures).unwrap();
    let pages = page_processes();
    assert!(!pages.is_empty(), "no process that draws a page was found");
    for pid in pages {
        assert_eq!(status(pid, "Seccomp"), ["2"], "{pid}: no filter");
        assert_eq!(status(pid, "NoNewPrivs"), ["1"], "{pid}: may gain rights");
        assert!(status(pid, "NSpid").len() > 1, "{pid}: in our own space of processes");
        let net = |who: &str| std::fs::read_link(format!("/proc/{who}/ns/net")).ok();
        // Unreadable from here is another's too.
        assert_ne!(net(&pid.to_string()), net("self"), "{pid}: on our network");
    }
    engine.quit();
}

/// In a package that gives no way: no helper, a helper that gets no smaller sandbox, or an engine updated under
/// the open app.
#[test]
#[ignore = "needs a real engine in a package that gives it no way: KIT_WEB_ENGINE"]
fn a_package_with_no_way_shows_no_page() {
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
    assert!(why.contains("shut pages in"), "{why}");
    assert!(page.view.state().is_some_and(|s| s.standing == Standing::Stopped));
    assert_eq!(page_processes(), Vec::<u32>::new());
    engine.quit();
}
