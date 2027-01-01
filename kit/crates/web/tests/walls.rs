//! The walls around a page's process, with a real engine (docs/web-view.md, "What shuts a page in"). No run
//! of the workflow has a real engine, so these are run by hand or in a job, each where it says:
//!
//!     KIT_WEB_ENGINE=... cargo test -p kit-web --test walls NAME -- --ignored --test-threads=1
#![cfg(target_os = "linux")]

use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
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

/// Where Chromium has a way: a development run on a system with namespaces, or a package with its helper. The
/// run has a session bus at a path.
///
/// What each look at a page's process holds, and what it does not:
///
/// - `Seccomp` and `NoNewPrivs`: a filter is on what it asks of the kernel, and it can gain no rights. Not what
///   the filter lets through.
/// - `NSpid`: it is in a space of processes under ours. Not which others it sees.
/// - The network's list: our own server is not in it. Not that it has no socket from before.
/// - A file of the person's: the app reads it, and nothing mounted in the page's tree of files holds it, under
///   any name. Not other files, a copy of it, or one that the page holds open already.
/// - The session bus: the app reaches it, and nothing mounted in the page's tree is it, or a socket from the
///   folder that it is from, as the bus that Flatpak makes for another sandbox of the app's is. Not a bus kept
///   elsewhere, or a connection that the page has already.
///
/// The kernel's list of a process's mounts is read for both, since a page's tree itself is closed to the app.
#[test]
#[ignore = "needs a real engine: KIT_WEB_ENGINE"]
fn a_pages_process_is_shut_in() {
    let engine = engine();
    let address = serve("127.0.0.1");
    let port: u16 = address.trim_end_matches('/').rsplit(':').next().unwrap().parse().unwrap();
    // Both are there for the app, so that a page that does not find them has not looked at nothing.
    let folder = std::env::var_os("XDG_DATA_HOME").or_else(|| std::env::var_os("HOME")).expect("HOME");
    let persons = PathBuf::from(folder).join(format!("kit-walls-{}", std::process::id()));
    std::fs::write(&persons, "the person's").unwrap();
    assert_eq!(std::fs::read_to_string(&persons).unwrap(), "the person's");
    let bus = session_bus();
    UnixStream::connect(&bus).unwrap_or_else(|e| panic!("the app does not reach the session bus at {bus:?}: {e}"));
    let (persons_held, bus_held) = (held_at(&persons), held_at(&bus));
    let bus_folder = bus_held.1.parent().expect("the folder that the bus is in").to_path_buf();
    let mut page = open(&engine, &address);
    page.until(|p| p.title == "done" && p.pictures).unwrap();
    let pages = page_processes();
    assert!(!pages.is_empty(), "no process that draws a page was found");
    for pid in pages {
        let theirs = mounts(&pid.to_string());
        let has_a_bus = holds(&theirs, &bus_held) || theirs.iter().any(|m| m.device == bus_held.0 && m.part.starts_with(&bus_folder));
        let found = (holds(&theirs, &persons_held), has_a_bus);
        assert_eq!(found, (false, false), "{pid}: has in its tree (a file of the person's, the session bus)");
        assert_eq!(status(pid, "Seccomp"), ["2"], "{pid}: no filter");
        assert_eq!(status(pid, "NoNewPrivs"), ["1"], "{pid}: may gain rights");
        assert!(status(pid, "NSpid").len() > 1, "{pid}: in our own space of processes");
        assert!(!sees_listener(&pid.to_string(), port), "{pid}: on our network");
    }
    assert!(sees_listener("self", port), "our own server is not listed, so the check says nothing");
    engine.quit();
    std::fs::remove_file(persons).ok();
}

/// Where the session bus of this run is.
fn session_bus() -> PathBuf {
    let address = std::env::var("DBUS_SESSION_BUS_ADDRESS").unwrap_or_default();
    let path = address.strip_prefix("unix:path=").and_then(|a| a.split([',', ';']).next());
    path.expect("DBUS_SESSION_BUS_ADDRESS: a session bus at a path").into()
}

/// A part of a filesystem, mounted in a tree of files.
struct Mount {
    device: String,
    /// Where in its filesystem that part is.
    part: PathBuf,
    at: PathBuf,
}

/// What is mounted in the tree of files that `who` has. A list that cannot be read fails the check.
fn mounts(who: &str) -> Vec<Mount> {
    let list = std::fs::read_to_string(format!("/proc/{who}/mountinfo")).unwrap_or_else(|e| panic!("{who}: its mounts cannot be read: {e}"));
    list.lines()
        .map(|line| {
            let mut fields = line.split(' ').skip(2).map(String::from);
            let mut next = || fields.next().expect("a line of mountinfo");
            Mount { device: next(), part: next().into(), at: next().into() }
        })
        .collect()
}

/// Which file of which filesystem the app has at `path`.
fn held_at(path: &Path) -> (String, PathBuf) {
    let path = path.canonicalize().unwrap();
    // The longest place holds it, and of two at one place the later.
    let mount = mounts("self").into_iter().filter(|m| path.starts_with(&m.at)).max_by_key(|m| m.at.as_os_str().len()).expect("a mount that holds it");
    (mount.device, mount.part.join(path.strip_prefix(&mount.at).unwrap()))
}

/// Whether one of `mounts` holds that file.
fn holds(mounts: &[Mount], (device, file): &(String, PathBuf)) -> bool {
    mounts.iter().any(|m| m.device == *device && file.starts_with(&m.part))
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
    let state = page.view.state().expect("the page's state");
    assert!(state.standing == Standing::Stopped);
    // The state says which address was refused, and why.
    assert_eq!(state.error.map(|e| (e.address, e.reason)), Some((address, why)));
    assert_eq!(page_processes(), Vec::<u32>::new());
    engine.quit();
}
