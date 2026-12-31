//! Profiles with a real engine (docs/web-view.md, "Profiles"): what one stores no other sees, a named one is
//! there again, a private one leaves nothing on the disk. The pages come from a server of this file's, on this
//! computer only, and say in their titles what they find.
//!
//! No run of the workflow has a real engine, so these are run by hand or in a job:
//!
//!     KIT_WEB_ENGINE=$CEF_PATH/Release/kit-web-engine cargo test -p kit-web --test profiles -- --ignored --test-threads=1 --nocapture
//!
//! With no screen, `KIT_WEB_FLAGS=--ozone-platform=headless` on Linux,
//! with `--no-sandbox` in it as root or where the system gives no namespaces.
#![cfg(any(target_os = "linux", target_os = "macos"))]

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
#[cfg(target_os = "macos")]
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use kit_core::surface::{Button, Caret, Cursor, Edit, Frame, Input, Layer, Lent, Mods, SurfaceClient, SurfaceHold, SurfaceHost, SurfaceSize};
use kit_web::ViewOptions;
use kit_web::engine::{Engine, Event, SILENCE, Standing, View};
use kit_web::line::message::Profile;

const LIMIT: Duration = Duration::from_secs(60);
const MODS: Mods = Mods { shift: false, ctrl: false, alt: false, meta: false };

// ---------------------------------------------------------------------------------------------
// The server

/// Stores `v` in every place that a page has, or reads all of them, and says in the title what it found.
const PAGE: &str = r#"<!doctype html><meta charset="utf-8"><title>loading</title><script>
const q = new URLSearchParams(location.search), v = q.get('v');
const done = r => new Promise((ok, no) => { r.onsuccess = () => ok(r.result); r.onerror = () => no(r.error); });
const database = () => new Promise((ok, no) => {
  const r = indexedDB.open('kit', 1);
  r.onupgradeneeded = () => r.result.createObjectStore('s');
  r.onsuccess = () => ok(r.result); r.onerror = () => no(r.error);
});
(async () => {
  if (v) {
    document.cookie = `c=${v}; max-age=3600; path=/`;
    localStorage.setItem('l', v);
    const d = await database(), t = d.transaction('s', 'readwrite');
    t.objectStore('s').put(v, 'i');
    await new Promise(ok => t.oncomplete = ok);
    d.close();
    await (await caches.open('k')).put('/entry', new Response(v));
    await navigator.serviceWorker.register('/sw.js');
    await navigator.serviceWorker.ready;
  }
  const d = await database();
  const cookie = document.cookie.match(/c=([^;]*)/)?.[1];
  const local = localStorage.getItem('l');
  const indexed = await done(d.transaction('s').objectStore('s').get('i'));
  d.close();
  const entry = await caches.match('/entry');
  const cached = entry && await entry.text();
  const workers = (await navigator.serviceWorker.getRegistrations()).length;
  const http = await (await fetch('/counted')).text();
  document.title = ['done', cookie || '-', local || '-', indexed || '-', cached || '-', workers, http].join(' ');
})().catch(e => document.title = `failed ${e}`);
</script>"#;

/// For a page that is to be pressed: the title says "ready" once the page has painted. Chromium drops a press that
/// comes before that. A picture is no sign of it, as the first one can be of nothing.
macro_rules! ready_once_painted {
    () => {
        "new PerformanceObserver((l, o) => { if (l.getEntriesByName('first-contentful-paint').length) { o.disconnect(); document.title = 'ready'; } }).observe({ type: 'paint', buffered: true });"
    };
}

/// A link over the whole page that asks for a new window.
const LINK: &str = concat!(
    r#"<!doctype html><title>loading</title><a href="/page" target="_blank" style="position:fixed;inset:0;background:#ddd">open</a><script>"#,
    ready_once_painted!(),
    "</script>"
);

const FIELD: &str = r#"<!doctype html><title>loading</title><textarea id=t>alpha beta</textarea><script>
t.focus(); t.setSelectionRange(0, 5); document.title = 'ready';
</script>"#;

/// At each press it asks for one window, at the first for one at an address too long to be told. The title says
/// how many it got of how many presses. A press it must be: Chromium gives a page no window without one.
const MANY: &str = concat!(
    r#"<!doctype html><title>loading</title><div style="position:fixed;inset:0;background:#ddd">open</div><script>
let presses = 0, windows = 0;
onclick = () => {
  const address = presses++ ? 'about:blank' : location.origin + '/' + 'a'.repeat(40000);
  if (window.open(address)) windows++;
  document.title = `got ${windows} of ${presses}`;
};
"#,
    ready_once_painted!(),
    "</script>"
);

/// Its address, without the `/` at the end.
fn serve() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://127.0.0.1:{}", listener.local_addr().unwrap().port());
    let counted = Arc::new(AtomicUsize::new(0));
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let counted = counted.clone();
            std::thread::spawn(move || answer(stream, &counted));
        }
    });
    address
}

fn answer(mut stream: TcpStream, counted: &AtomicUsize) {
    let mut lines = BufReader::new(stream.try_clone().unwrap()).lines();
    let Some(Ok(asked)) = lines.next() else { return };
    lines.take_while(|l| l.as_ref().is_ok_and(|l| !l.is_empty())).for_each(drop);
    let path = asked.split(' ').nth(1).unwrap_or_default().split('?').next().unwrap_or_default().to_owned();
    let (kind, kept, body) = match path.as_str() {
        "/sw.js" => ("text/javascript", "no-store", "".into()),
        "/link" => ("text/html", "no-store", LINK.into()),
        "/field" => ("text/html", "no-store", FIELD.into()),
        "/slow" => {
            std::thread::sleep(SILENCE + Duration::from_secs(2));
            ("text/html", "no-store", "<title>arrived</title>".into())
        }
        "/many" => ("text/html", "no-store", MANY.into()),
        // How often the server was asked: the same number again is the browser's own cache.
        "/counted" => ("text/plain", "max-age=3600", (counted.fetch_add(1, Ordering::SeqCst) + 1).to_string()),
        _ => ("text/html", "no-store", PAGE.to_owned()),
    };
    let head = format!("HTTP/1.1 200 OK\r\nContent-Type: {kind}; charset=utf-8\r\nCache-Control: {kept}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len());
    stream.write_all((head + &body).as_bytes()).ok();
}

// ---------------------------------------------------------------------------------------------
// A page of the app's, on a surface that shows nothing

struct Screen {
    client: Mutex<Option<Arc<dyn SurfaceClient>>>,
    news: Sender<()>,
    /// What was given to the clipboard, and what it is to be told.
    copied: Mutex<Option<Copied>>,
}

type Copied = (String, Box<dyn FnOnce(bool) + Send>);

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
    fn copy(&self, text: String, then: Box<dyn FnOnce(bool) + Send>) {
        *self.0.copied.lock().unwrap() = Some((text, then));
        self.0.news.send(()).ok();
    }
}

struct Page {
    view: View,
    screen: Arc<Screen>,
    news: Receiver<()>,
    title: String,
    /// The page that this one opened, on offer to the app.
    offered: Option<u64>,
    /// Every one so far.
    offers: Vec<u64>,
}

impl Page {
    fn until(&mut self, what: &str, is: impl Fn(&Page) -> bool) {
        let end = Instant::now() + LIMIT;
        loop {
            for event in self.view.hear() {
                match event {
                    Event::State(s) => {
                        assert!(s.standing != Standing::Stopped, "{what}: the page stopped");
                        self.title = s.title;
                    }
                    Event::LoadFailed { reason, .. } => panic!("{what}: {reason}"),
                    Event::Offered { offer, .. } => {
                        self.offered = Some(offer);
                        self.offers.push(offer);
                    }
                    _ => {}
                }
            }
            if is(self) {
                return;
            }
            let left = end.saturating_duration_since(Instant::now());
            assert!(self.news.recv_timeout(left).is_ok(), "{what}: not within {LIMIT:?}; the title is {:?}", self.title);
        }
    }

    /// What it found: cookie, local storage, indexed database, cache, service workers, and the server's count.
    fn found(&mut self) -> Vec<String> {
        self.until("what it found", |p| p.title.starts_with("done ") || p.title.starts_with("failed "));
        assert!(self.title.starts_with("done "), "{}", self.title);
        self.title.split(' ').skip(1).map(String::from).collect()
    }

    fn click(&self) {
        let client = self.screen.client.lock().unwrap().clone().unwrap();
        client.input(Input::Focus { on: true });
        for down in [true, false] {
            client.input(Input::Button { x: 50.0, y: 50.0, button: Button::Primary, down, clicks: 1, mods: MODS });
        }
    }
}

struct App {
    engine: Engine,
    server: String,
}

impl App {
    fn new(folder: &Path, server: &str) -> App {
        let program = PathBuf::from(std::env::var_os("KIT_WEB_ENGINE").expect("KIT_WEB_ENGINE: the real engine"));
        let folder = folder.to_str().unwrap().to_owned();
        App { engine: Engine::new(program, Box::new(move || Some(folder.clone()))), server: server.into() }
    }

    fn open(&self, profile: &str, path: &str) -> Page {
        let (news, told) = channel();
        let screen = Arc::new(Screen { client: Mutex::default(), news: news.clone(), copied: Mutex::default() });
        let options = ViewOptions { url: format!("{}{path}", self.server), profile: Profile::parse(profile).unwrap(), ..ViewOptions::default() };
        let view = self.engine.open(screen.clone(), options, Arc::new(move || _ = news.send(())));
        Page { view, screen, news: told, title: String::new(), offered: None, offers: Vec::new() }
    }

    /// The page that was offered, taken.
    fn take(&self, offer: u64) -> Page {
        let (news, told) = channel();
        let screen = Arc::new(Screen { client: Mutex::default(), news: news.clone(), copied: Mutex::default() });
        let view = self.engine.take(offer, screen.clone(), Arc::new(move || _ = news.send(()))).expect("still on offer");
        // What it did before it was taken may not be said again.
        let title = view.state().map(|s| s.title).unwrap_or_default();
        Page { view, screen, news: told, title, offered: None, offers: Vec::new() }
    }

    /// What a page of this profile finds there.
    fn read(&self, profile: &str) -> Vec<String> {
        self.open(profile, "/page").found()
    }

    fn write(&self, profile: &str, value: &str) -> Vec<String> {
        let found = self.open(profile, &format!("/page?v={value}")).found();
        assert_eq!(found[..5], [value, value, value, value, "1"], "{profile}: what it wrote");
        found
    }

    /// Ends the engine, and waits until no process of it is left.
    fn quit(self) {
        self.engine.quit();
        let end = Instant::now() + LIMIT;
        while !processes().is_empty() {
            assert!(Instant::now() < end, "the engine is still there");
            std::thread::sleep(Duration::from_millis(100));
        }
        drop(self.engine);
    }
}

/// The processes of the engine's program.
#[cfg(target_os = "linux")]
fn processes() -> Vec<u32> {
    // Some start themselves as `/proc/self/exe`, so it is the program that they run that counts.
    let program = std::fs::canonicalize(std::env::var_os("KIT_WEB_ENGINE").unwrap()).unwrap();
    let all = std::fs::read_dir("/proc").unwrap().flatten().filter_map(|e| e.file_name().to_str()?.parse::<u32>().ok());
    all.filter(|pid| std::fs::read_link(format!("/proc/{pid}/exe")).is_ok_and(|exe| exe == program)).collect()
}

/// The processes of the engine's program.
#[cfg(target_os = "macos")]
fn processes() -> Vec<u32> {
    let program = std::env::var("KIT_WEB_ENGINE").unwrap();
    let said = Command::new("ps").args(["axww", "-o", "pid=,state=,command="]).output().unwrap();
    String::from_utf8_lossy(&said.stdout)
        .lines()
        .filter_map(|line| {
            let mut words = line.split_whitespace();
            let (pid, state) = (words.next()?.parse().ok()?, words.next()?);
            (!state.starts_with('Z') && words.next()?.starts_with(&program)).then_some(pid)
        })
        .collect()
}

fn folder(name: &str) -> PathBuf {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("profiles-{}-{name}", std::process::id()));
    std::fs::remove_dir_all(&folder).ok();
    std::fs::create_dir_all(&folder).unwrap();
    folder
}

const NOTHING: [&str; 5] = ["-", "-", "-", "-", "0"];

// ---------------------------------------------------------------------------------------------

/// A slow server, then an engine held during the same slow visit. Only the second stops the pages.
#[cfg(target_os = "linux")]
#[test]
#[ignore = "needs a real engine: KIT_WEB_ENGINE"]
fn a_slow_visit_and_an_engine_that_stops_answering() {
    let (server, folder) = (serve(), folder("recovery"));
    let app = App::new(&folder, &server);
    let mut work = app.open("work", "/field");
    let ready = |p: &Page| p.title == "ready" && !p.view.state().unwrap().is_loading;
    work.until("the field", ready);
    let mut private = app.open(":1", "/page");
    private.found();
    // Only our own direct child, never another app's engine or a page's process.
    let pid = || {
        let parent = format!("PPid:\t{}", std::process::id());
        processes().into_iter().find(|pid| {
            std::fs::read_to_string(format!("/proc/{pid}/status")).is_ok_and(|s| s.lines().any(|l| l == parent))
        }).expect("this app's engine")
    };
    let first = pid();
    let start = Instant::now();
    let mut slow = app.open("work", "/slow");
    slow.until("the slow response", |p| {
        assert!(p.view.state().unwrap().standing == Standing::Live);
        p.title == "arrived"
    });
    assert!(start.elapsed() > SILENCE);
    assert_eq!(pid(), first);
    eprintln!("slow page loaded after {:?} in the original engine", start.elapsed());
    drop(slow);

    work.view.go(&format!("{server}/slow"));
    work.until("the next visit is loading", |p| p.view.state().unwrap().is_loading);
    // SAFETY: only our child, which is still running.
    assert_eq!(unsafe { libc::kill(first as libc::pid_t, libc::SIGSTOP) }, 0);
    let start = Instant::now();
    private.view.script("document.title = 'late'");
    for standing in [Standing::Silent, Standing::Stopped] {
        for page in [&work, &private] {
            while !page.view.hear().iter().any(|e| matches!(e, Event::State(s) if s.standing == standing)) {
                page.news.recv_timeout(LIMIT.saturating_sub(start.elapsed())).expect("both pages are told");
            }
        }
        eprintln!("both pages {} after {:?}", if standing == Standing::Silent { "silent" } else { "stopped" }, start.elapsed());
    }
    let state = work.view.state().unwrap();
    assert!(!state.is_loading);
    assert_eq!(state.address, format!("{server}/field"));
    work.view.reload();
    work.until("the field again", ready);
    let next = pid();
    assert_ne!(next, first);
    assert!(!processes().contains(&first));
    assert!(private.view.state().unwrap().standing == Standing::Stopped);
    private.view.reload();
    assert_eq!(private.found()[..5], NOTHING);
    assert_eq!(pid(), next);
    app.quit();
    std::fs::remove_dir_all(folder).ok();
}

#[test]
#[ignore = "needs a real engine: KIT_WEB_ENGINE"]
fn two_profiles_share_nothing() {
    let (server, folder) = (serve(), folder("share"));
    let app = App::new(&folder, &server);
    // Kept open, so that the private stores live as long as this check looks at them.
    let mut named = app.open("a", "/page?v=of-a");
    let a = named.found();
    assert_eq!(a[..5], ["of-a", "of-a", "of-a", "of-a", "1"]);
    let mut private = app.open(":1", "/page?v=of-1");
    let one = private.found();
    assert_eq!(one[..5], ["of-1", "of-1", "of-1", "of-1", "1"]);
    let mut counts = HashMap::from([(a[5].clone(), "a"), (one[5].clone(), ":1")]);
    assert_eq!(counts.len(), 2, "the second took the first's answer out of its cache");
    for other in ["b", "default", ":2"] {
        let found = app.read(other);
        assert_eq!(found[..5], NOTHING, "{other}");
        assert_eq!(counts.insert(found[5].clone(), other), None, "{other}: another's cache");
    }
    // Each still has its own, the cache of what the server sent too.
    assert_eq!(app.read("a"), a);
    assert_eq!(app.read(":1"), one);
    app.quit();
    std::fs::remove_dir_all(folder).ok();
}

#[test]
#[ignore = "needs a real engine: KIT_WEB_ENGINE"]
fn a_named_profile_is_there_after_a_restart() {
    let (server, folder) = (serve(), folder("restart"));
    let app = App::new(&folder, &server);
    let work = app.write("work", "of-work");
    let default = app.write("default", "of-default");
    app.write(":1", "of-private");
    app.quit();
    let app = App::new(&folder, &server);
    assert_eq!(app.read("work"), work);
    assert_eq!(app.read("default"), default);
    assert_eq!(app.read("other")[..5], NOTHING);
    assert_eq!(app.read(":1")[..5], NOTHING);
    app.quit();
    std::fs::remove_dir_all(folder).ok();
}

/// Every file under `folder` that has `mark` in its name or its bytes, one byte a letter or two.
fn holding(folder: &Path, mark: &str) -> Vec<PathBuf> {
    let wide: Vec<u8> = mark.encode_utf16().flat_map(u16::to_le_bytes).collect();
    let has = |all: &[u8], part: &[u8]| all.windows(part.len()).any(|w| w == part);
    let mut found = Vec::new();
    let mut next = vec![folder.to_owned()];
    while let Some(at) = next.pop() {
        for entry in std::fs::read_dir(at).unwrap().flatten() {
            let path = entry.path();
            let kind = entry.file_type().unwrap();
            if entry.file_name().to_string_lossy().contains(mark) {
                found.push(path.clone());
            }
            if kind.is_dir() {
                next.push(path);
            } else if kind.is_file() && std::fs::read(&path).is_ok_and(|all| has(&all, mark.as_bytes()) || has(&all, &wide)) {
                found.push(path);
            }
        }
    }
    found
}

#[test]
#[ignore = "needs a real engine: KIT_WEB_ENGINE"]
fn a_private_profile_is_gone_with_its_last_page_and_leaves_nothing_on_the_disk() {
    let (server, folder) = (serve(), folder("private"));
    let app = App::new(&folder, &server);
    // Keeps the engine, and shows that the search below finds what is on the disk.
    let mut keeper = app.open("kept", "/page?v=KEPTMARK7319");
    keeper.found();
    let mut private = app.open(":1", "/page?v=SECRETMARK5824&path=SECRETPATH9157");
    private.found();
    let mut second = app.open(":1", "/page");
    assert_eq!(second.found()[0], "SECRETMARK5824", "two pages of one private profile");
    drop(private);
    assert_eq!(app.read(":1")[0], "SECRETMARK5824", "a page of it is still there");
    drop(second);
    // The engine closes its pages in its own time, and nobody is told of one that the app closed.
    std::thread::sleep(Duration::from_secs(3));
    assert_eq!(app.read(":1")[..5], NOTHING, "gone with its last page");
    // And once more one that is open at the end.
    let mut last = app.open(":2", "/page?v=SECRETMARK5824&path=SECRETPATH9157");
    last.found();
    app.quit();
    assert!(!holding(&folder, "KEPTMARK7319").is_empty(), "the search finds nothing of the named profile either");
    for mark in ["SECRETMARK5824", "SECRETPATH9157"] {
        assert_eq!(holding(&folder, mark), Vec::<PathBuf>::new(), "{mark}");
    }
    std::fs::remove_dir_all(folder).ok();
}

#[test]
#[ignore = "needs a real engine: KIT_WEB_ENGINE"]
fn a_page_opened_by_another_sees_its_openers() {
    let (server, folder) = (serve(), folder("opener"));
    let app = App::new(&folder, &server);
    let mut keep = app.open(":1", "/page?v=of-1");
    keep.found();
    app.write("a", "of-a");
    for (profile, value) in [("a", "of-a"), (":1", "of-1"), ("b", "-")] {
        let mut page = app.open(profile, "/link");
        page.until("the link, painted", |p| p.title == "ready");
        page.click();
        page.until("the page that the link opens, on offer", |p| p.offered.is_some());
        assert_eq!(app.take(page.offered.unwrap()).found()[0], value, "{profile}");
    }
    app.quit();
    std::fs::remove_dir_all(folder).ok();
}

/// Not a check: the memory that a second open profile takes beside a second page of the same one.
#[cfg(target_os = "linux")]
#[test]
#[ignore = "needs a real engine: KIT_WEB_ENGINE"]
fn what_a_second_profile_costs() {
    // Shared pages are divided among those that share them, so the sum is what all of them take.
    let taken = || -> u64 {
        let of = |pid: u32| std::fs::read_to_string(format!("/proc/{pid}/smaps_rollup")).ok();
        let pss = |all: String| all.lines().find_map(|l| l.strip_prefix("Pss:")?.split_whitespace().next()?.parse::<u64>().ok());
        processes().into_iter().filter_map(|pid| pss(of(pid)?)).sum()
    };
    for round in 0..3 {
        for (what, second) in [("same profile", "first"), ("second named profile", "second"), ("private profile", ":1")] {
            let (server, folder) = (serve(), folder("memory"));
            let app = App::new(&folder, &server);
            let mut one = app.open("first", "/page");
            one.found();
            std::thread::sleep(Duration::from_secs(8));
            let before = taken();
            let mut two = app.open(second, "/page");
            two.found();
            std::thread::sleep(Duration::from_secs(8));
            println!("round {round}, second page in the {what}: {} KiB, after {before} KiB", taken() as i64 - before as i64);
            app.quit();
            std::fs::remove_dir_all(folder).ok();
        }
    }
}

#[test]
#[ignore = "needs a real engine: KIT_WEB_ENGINE"]
fn a_cut_removes_what_was_copied_and_nothing_else() {
    let (server, folder) = (serve(), folder("cut"));
    let app = App::new(&folder, &server);
    // Whether another word is selected before the clipboard has answered, and what the field then holds.
    for (moves, left) in [(true, "alpha beta"), (false, " beta")] {
        let mut page = app.open("default", "/field");
        let client = page.screen.client.lock().unwrap().clone().unwrap();
        client.input(Input::Focus { on: true });
        page.until("the field", |p| p.title == "ready");
        std::thread::sleep(Duration::from_millis(500));
        client.edit(Edit::Cut);
        page.until("the text", |p| p.screen.copied.lock().unwrap().is_some());
        if moves {
            page.view.script("t.setSelectionRange(6, 10); document.title = 'moved'");
            page.until("the other word", |p| p.title == "moved");
        }
        let (text, then) = page.screen.copied.lock().unwrap().take().unwrap();
        assert_eq!(text, "alpha");
        then(true);
        std::thread::sleep(Duration::from_secs(1));
        page.view.script("document.title = 'left ' + JSON.stringify(t.value)");
        page.until("what is left", |p| p.title.starts_with("left "));
        assert_eq!(page.title, format!("left \"{left}\""), "another word selected: {moves}");
    }
    app.quit();
    std::fs::remove_dir_all(folder).ok();
}

#[test]
#[ignore = "needs a real engine: KIT_WEB_ENGINE"]
fn a_page_gets_no_more_windows_than_may_wait() {
    let (server, folder) = (serve(), folder("many"));
    let app = App::new(&folder, &server);
    let mut page = app.open("default", "/many");
    page.until("the page, painted", |p| p.title == "ready");
    // The window that each press gets: none for the address that is too long, then eight that wait for the app,
    // and none past them.
    for (press, windows) in (1..).zip([0, 1, 2, 3, 4, 5, 6, 7, 8, 8, 8]) {
        page.click();
        let title = format!("got {windows} of {press}");
        page.until(&title, |p| p.title == title && p.offers.len() == windows);
    }
    std::thread::sleep(Duration::from_secs(1));
    page.until("no more offers", |_| true);
    assert_eq!(page.offers.len(), 8, "one past the limit was offered");
    // The limit is of those that wait: with one of them answered there is room for one.
    app.engine.refuse(page.offers[0]);
    std::thread::sleep(Duration::from_secs(1));
    page.click();
    page.until("room for one", |p| p.title == "got 9 of 12" && p.offers.len() == 9);
    app.quit();
    std::fs::remove_dir_all(folder).ok();
}
