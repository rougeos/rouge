//! The framework's side of the engine's program against the stand-in (src/bin/kit-web-stand-in.rs):
//! real processes, a real line, and a surface that only counts. What the stand-in's addresses mean is
//! written at its top.
#![cfg(any(target_os = "linux", target_os = "macos"))]

use std::collections::VecDeque;
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use kit_core::surface::{Button, Caret, Cursor, Frame, FrameHandle, Input, Key, Layer, Lent, Mods, Part, SurfaceClient, SurfaceHold, SurfaceHost, SurfaceSize, WheelPhase};
use kit_web::ViewOptions;
use kit_web::engine::{ANSWER, Engine, Event, GRACE, IDLE, PageState, SILENCE, Standing, View};
use kit_web::line::PROFILES;
use kit_web::line::message::{Answer, Asks, Profile};

/// Longer than anything here takes, so that a check that fails also ends.
const LIMIT: Duration = Duration::from_secs(30);
const MODS: Mods = Mods { shift: false, ctrl: false, alt: false, meta: false };

/// A surface that shows nothing, and gives a picture back when `keeps` newer ones came. A page's own list is
/// back at once.
struct Screen {
    shown: Mutex<Shown>,
    news: Sender<()>,
}

#[derive(Default)]
struct Shown {
    client: Option<Arc<dyn SurfaceClient>>,
    /// The hold that may put something on it.
    holder: u64,
    pictures: u32,
    blue: u8,
    size: (u32, u32),
    /// After how many pictures the last one was taken away.
    cleared: u32,
    lists: u32,
    popup: Option<[f32; 4]>,
    cursor: Cursor,
    caret: Option<Caret>,
    left: u32,
    keeps: usize,
    kept: VecDeque<Option<Lent>>,
    has_ended: bool,
}

struct Hold {
    screen: Arc<Screen>,
    number: u64,
}

impl Hold {
    /// Nothing for one that has ended.
    fn change(&self, f: impl FnOnce(&mut Shown)) {
        let mut s = self.screen.shown.lock().unwrap();
        if s.holder == self.number {
            f(&mut s);
        }
        drop(s);
        self.screen.news.send(()).ok();
    }
}

impl Shown {
    fn passes_to(&mut self, number: u64) {
        self.holder = number;
        (self.popup, self.cursor, self.caret) = Default::default();
    }
}

impl SurfaceHost for Screen {
    fn attach(self: Arc<Self>, client: Arc<dyn SurfaceClient>) -> Arc<dyn SurfaceHold> {
        static HOLDS: AtomicU64 = AtomicU64::new(1);
        let number = HOLDS.fetch_add(1, Ordering::Relaxed);
        let mut s = self.shown.lock().unwrap();
        s.client = Some(client);
        s.passes_to(number);
        drop(s);
        Arc::new(Hold { screen: self, number })
    }
    fn size(&self) -> Option<SurfaceSize> {
        Some(SurfaceSize { width: 40.0, height: 30.0, scale: 1.0 })
    }
    fn leave(&self, client: &dyn SurfaceClient) {
        let mut s = self.shown.lock().unwrap();
        if s.client.as_ref().is_some_and(|c| std::ptr::addr_eq(Arc::as_ptr(c), client)) {
            s.passes_to(0);
            s.has_ended = true;
        }
        drop(s);
        self.news.send(()).ok();
    }
}

impl SurfaceHold for Hold {
    fn present(&self, layer: Layer, frame: Frame<'_>, lent: Option<Lent>) {
        let blue = match frame.handle {
            FrameHandle::Bgra { data, .. } => data[0],
            #[cfg(target_os = "macos")]
            // SAFETY: a live surface, lent for this call.
            FrameHandle::IoSurface(surface) => unsafe { kit_web::line::Surface::hold(surface) }.rows(|rows| rows[0]).unwrap(),
            _ => panic!("the stand-in has no graphics card"),
        };
        let mut back = Vec::new();
        self.change(|s| {
            if layer == Layer::Popup {
                s.lists += 1;
                return back.push(lent);
            }
            (s.pictures, s.blue, s.size) = (s.pictures + 1, blue, (frame.width, frame.height));
            s.kept.push_back(lent);
            while s.kept.len() > s.keeps {
                back.extend(s.kept.pop_front());
            }
        });
    }
    fn popup(&self, rect: Option<[f32; 4]>) {
        self.change(|s| s.popup = rect);
    }
    fn cursor(&self, cursor: Cursor) {
        self.change(|s| s.cursor = cursor);
    }
    fn focus_next(&self, _forward: bool) {
        self.change(|s| s.left += 1);
    }
    fn caret(&self, caret: Option<Caret>) {
        self.change(|s| s.caret = caret);
    }
    fn clear(&self) {
        self.change(|s| s.cleared = s.pictures);
    }
    fn stop(&self) {
        self.change(|s| s.passes_to(0));
    }
    fn end(&self) {
        self.stop();
    }
}

struct Page {
    view: View,
    screen: Arc<Screen>,
    news: Receiver<()>,
    state: PageState,
    /// How many states it heard.
    states: u32,
    /// Everything but states, in order.
    heard: Vec<Event>,
}

fn screen() -> (Arc<Screen>, Receiver<()>) {
    let (news, told) = channel();
    (Arc::new(Screen { shown: Mutex::new(Shown { keeps: 1, ..Shown::default() }), news }), told)
}

fn wake(screen: &Arc<Screen>) -> Arc<dyn Fn() + Send + Sync> {
    let news = screen.news.clone();
    Arc::new(move || _ = news.send(()))
}

fn open(engine: &Engine, words: &str) -> Page {
    let (screen, news) = screen();
    let options = ViewOptions { url: format!("stand-in:{words}"), ..ViewOptions::default() };
    let view = engine.open(screen.clone(), options, wake(&screen));
    let state = view.state().unwrap();
    Page { view, screen, news, state, states: 0, heard: vec![] }
}

fn take(engine: &Engine, offer: u64) -> Option<Page> {
    let (screen, news) = screen();
    let view = engine.take(offer, screen.clone(), wake(&screen))?;
    let state = view.state().unwrap();
    Some(Page { view, screen, news, state, states: 0, heard: vec![] })
}

impl Page {
    fn hear(&mut self) {
        for event in self.view.hear() {
            match event {
                Event::State(state) => (self.state, self.states) = (state, self.states + 1),
                event => self.heard.push(event),
            }
        }
    }

    /// Waits until it is so. Woken by news, never by a clock.
    fn until(&mut self, what: &str, mut is: impl FnMut(&Page) -> bool) {
        let end = Instant::now() + LIMIT;
        loop {
            self.hear();
            if is(self) {
                return;
            }
            let left = end.saturating_duration_since(Instant::now());
            assert!(self.news.recv_timeout(left).is_ok(), "{what}: not within {LIMIT:?}. Title {:?}, {} pictures", self.state.title, self.shown(|s| s.pictures));
        }
    }

    fn shown<R>(&self, f: impl FnOnce(&mut Shown) -> R) -> R {
        f(&mut self.screen.shown.lock().unwrap())
    }

    fn stands(&mut self, standing: Standing, what: &str) {
        self.until(what, |p| p.state.standing == standing);
    }

    /// One more try of a page that will stop again. That it was live meanwhile may never be heard: of the states
    /// that wait, only the newest is kept.
    fn stops_again(&mut self, what: &str) {
        let before = self.states;
        self.view.reload();
        self.until(what, |p| p.states > before && p.state.standing == Standing::Stopped);
    }

    /// Loaded and drawn. Gives back the pid of its engine.
    fn loaded(&mut self) -> i32 {
        self.until("loaded", |p| p.state.standing == Standing::Live && !p.state.is_loading && p.shown(|s| s.pictures) > 0);
        self.pid()
    }

    fn pid(&self) -> i32 {
        self.state.title.split(' ').next().and_then(|w| w.parse().ok()).unwrap_or_else(|| panic!("no pid in {:?}", self.state.title))
    }

    fn input(&self, input: Input) {
        let client = self.shown(|s| s.client.clone()).unwrap();
        client.input(input);
    }

    fn press(&self) {
        self.input(Input::Button { x: 1.0, y: 1.0, button: Button::Primary, down: true, clicks: 1, mods: MODS });
    }

    fn wheel(&self) {
        // Its beginning and end, so that no two are made one.
        self.input(Input::Wheel { x: 1.0, y: 1.0, dx: 0.0, dy: 1.0, precise: true, phase: WheelPhase::Began, mods: MODS });
    }

    fn key(&self, key: Key) {
        self.input(Input::Key { key, down: true, repeat: false, mods: MODS, native: 0, text: None });
    }

    fn offers(&self) -> Vec<u64> {
        self.heard.iter().filter_map(|e| if let Event::Offered { offer, .. } = e { Some(*offer) } else { None }).collect()
    }
}

/// The stand-in, or a link to it under the name that makes it another engine.
fn engine_named(name: &str) -> Engine {
    let real = PathBuf::from(env!("CARGO_BIN_EXE_kit-web-stand-in"));
    let program = if name.is_empty() {
        real
    } else {
        let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("engines-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let link = folder.join(name);
        std::os::unix::fs::symlink(real, &link).unwrap();
        link
    };
    Engine::new(program, Box::new(|| Some(env!("CARGO_TARGET_TMPDIR").into())))
}

fn engine() -> Engine {
    engine_named("")
}

fn signal(pid: i32, signal: i32) {
    assert!(pid > 1);
    // SAFETY: a signal to one process, which this check started.
    assert_eq!(unsafe { libc::kill(pid, signal) }, 0);
}

/// What the process does: `T` stopped, `Z` ended and nobody has asked for its result yet. None when it is gone.
fn stands(pid: i32) -> Option<char> {
    let said = Command::new("ps").args(["-o", "state=", "-p", &pid.to_string()]).output().unwrap();
    String::from_utf8_lossy(&said.stdout).trim().chars().next()
}

fn is_gone(pid: i32) -> bool {
    stands(pid).is_none_or(|s| s == 'Z')
}

/// How long it took. A process cannot be waited for by one that did not start it, so this looks.
fn gone_after(pid: i32, limit: Duration, how: &str) -> Duration {
    let start = Instant::now();
    while !is_gone(pid) {
        assert!(start.elapsed() < limit, "{how}: the engine is still there after {limit:?}");
        std::thread::sleep(Duration::from_millis(5));
    }
    start.elapsed()
}

#[test]
fn a_page_loads_draws_and_takes_input() {
    let engine = engine();
    let mut p = open(&engine, "");
    p.loaded();
    assert!(p.state.address == "stand-in:" && p.shown(|s| s.size) == (40, 30));
    p.until("told of the first picture", |p| p.heard.iter().any(|event| matches!(event, Event::FirstPicture { .. })));
    assert!(matches!(p.heard[..], [Event::Visit { .. }, Event::FirstPicture { .. }]));
    p.wheel();
    p.press();
    p.key(Key::Enter);
    p.until("three steps", |p| p.shown(|s| s.blue) == 3);
    let client = p.shown(|s| s.client.clone()).unwrap();
    client.resized(SurfaceSize { width: 20.0, height: 10.0, scale: 2.0 });
    p.until("the new size", |p| p.shown(|s| s.size) == (40, 20));
    client.resized(SurfaceSize { width: f32::NAN, height: 1e9, scale: 0.0 });
    p.until("a size that no line takes is made one that it does", |p| p.shown(|s| s.size.1) > 20);
    p.view.go("stand-in:elsewhere");
    p.until("elsewhere", |p| p.state.address == "stand-in:elsewhere");
    p.view.go(&"x".repeat(40_000));
    p.until("an address that is too long", |p| p.heard.iter().any(|e| matches!(e, Event::LoadFailed { .. })));
    assert!(p.state.standing == Standing::Live);
    // The keyboard: only a page that has it gives it up.
    p.key(Key::Tab);
    p.input(Input::Focus { on: true });
    p.key(Key::Tab);
    p.key(Key::Tab);
    let steps = p.shown(|s| s.blue);
    p.until("three keys more", |p| p.shown(|s| s.blue) >= steps.wrapping_add(3).min(6));
    assert_eq!(p.shown(|s| s.left), 1);
    engine.quit();
}

#[test]
fn an_engine_that_is_gone_stops_its_pages_and_a_reload_brings_them_back() {
    type Ends = fn(&Page, i32);
    let ways: [(&str, Ends); 4] = [
        ("", |_, pid| signal(pid, libc::SIGKILL)),
        ("dies-on-wheel", |p, _| p.wheel()),
        ("asks,dies-on-press", |p, _| p.press()),
        ("animates", |_, pid| signal(pid, libc::SIGKILL)),
    ];
    for (words, end) in ways {
        let engine = engine();
        let (mut p, mut other) = (open(&engine, words), open(&engine, "other"));
        let pid = p.loaded();
        assert_eq!(other.loaded(), pid, "one engine for all");
        if words.starts_with("asks") {
            p.until("the question", |p| p.heard.iter().any(|e| matches!(e, Event::Question { .. })));
        }
        end(&p, pid);
        if words.contains("dies") {
            // Ended by itself soon after its start: one new engine by itself, and no second one.
            // What the first page asked is not the next one's.
            p.heard.clear();
            let back = |p: &Page| p.state.standing == Standing::Live && !p.state.is_loading && p.state.title.split(' ').next().is_some_and(|w| w.parse().is_ok_and(|new: i32| new != pid));
            p.until("back by itself", back);
            other.until("the other too", back);
            if words.starts_with("asks") {
                p.until("the question again", |p| p.heard.iter().any(|e| matches!(e, Event::Question { .. })));
            }
            end(&p, p.pid());
        }
        let pid = if words.contains("dies") { p.pid() } else { pid };
        p.stands(Standing::Stopped, "stopped");
        other.stands(Standing::Stopped, "and the other with it");
        let (address, pictures) = (format!("stand-in:{words}"), p.shown(|s| s.pictures));
        assert!(p.state.address == address && other.state.address == "stand-in:other" && other.pid() == pid, "what was known of them stays");
        // Input, answers and commands to a page that is not there do nothing.
        p.wheel();
        p.view.back();
        p.view.answer(1, Answer::Allow);
        std::thread::sleep(Duration::from_millis(300));
        p.hear();
        assert!(p.state.standing == Standing::Stopped && p.shown(|s| s.pictures) == pictures, "it does not start again by itself");
        p.view.reload();
        p.until("a picture after the reload", |p| p.shown(|s| s.pictures) > pictures && p.state.standing == Standing::Live && !p.state.is_loading);
        assert!(p.pid() != pid && p.state.address == address);
        other.hear();
        assert!(other.state.standing == Standing::Stopped, "each comes back by its own reload");
        other.view.reload();
        other.until("the other too", |o| o.state.standing == Standing::Live && !o.state.is_loading);
        assert_eq!(other.pid(), p.pid());
        engine.quit();
    }
    // One that is gone while it loads: each reload is one more try, and no more than one.
    let engine = engine();
    let mut p = open(&engine, "dies");
    p.stands(Standing::Stopped, "gone while it loads");
    // The one try that needs no reload.
    std::thread::sleep(Duration::from_millis(500));
    p.hear();
    p.stands(Standing::Stopped, "and gone again");
    for _ in 0..3 {
        p.stops_again("gone again");
    }
    engine.quit();
}

/// Its list, its cursor and its caret, however it ends. The next page begins without them, and without its
/// picture too when that one is of another address.
/// What a page that did not get to an address says (`PageState::error`), over the line from a real process.
#[test]
fn a_failed_address_stays_until_another_document_is_there() {
    let engine = engine();
    let mut p = open(&engine, "");
    let shown = |p: &Page| (p.state.address.clone(), p.state.error.as_ref().map(|e| e.address.clone()));
    let at = |words: &str| format!("stand-in:{words}");
    let failed = |of: &str| Some(format!("stand-in:{of}"));
    p.until("the first document", |p| p.state.address == at("") && !p.state.is_loading);
    assert!(p.state.error.is_none());

    // Over a document, and after the loadings that follow.
    p.view.go(&at("refuses"));
    p.until("refused", |p| p.state.error.is_some() && !p.state.is_loading);
    assert_eq!(shown(&p), (at(""), failed("refuses")));
    assert!(p.state.can_go_back);

    // Another view of the same engine page, and one that is hidden and shown, says the same.
    p.view.show(false);
    p.view.show(true);
    assert_eq!(p.view.state().unwrap().error.unwrap().address, at("refuses"));

    p.view.go(&at("shown"));
    p.until("corrected", |p| p.state.address == at("shown") && !p.state.is_loading);
    assert_eq!(shown(&p), (at("shown"), None));

    p.view.go(&at("refuses,again"));
    p.until("refused once more", |p| p.state.error.is_some() && !p.state.is_loading);
    p.view.stop();
    assert_eq!(p.view.state().unwrap().error.unwrap().address, at("refuses,again"), "stop");
    p.view.back();
    p.until("back", |p| p.state.error.is_none() && !p.state.is_loading);
    assert_eq!(shown(&p), (at("shown"), None));

    // One that another takes the place of on its way.
    p.view.go(&at("refuses"));
    p.view.go(&at("after"));
    p.until("the later one", |p| p.state.address == at("after") && !p.state.is_loading);
    assert_eq!(shown(&p), (at("after"), None));
}

/// A page that was opened at an address that is refused has no document: the asked address is both.
#[test]
fn a_first_address_that_is_refused_is_told() {
    let engine = engine();
    let mut p = open(&engine, "refuses");
    p.until("refused", |p| p.state.error.is_some() && !p.state.is_loading);
    assert_eq!(p.state.error.as_ref().unwrap().address, "stand-in:refuses");
    assert_eq!(p.state.address, "stand-in:refuses");
}

#[test]
fn what_a_page_had_open_goes_with_it() {
    let engine = engine();
    let mut p = open(&engine, "lists,crashes");
    let mut pid = p.loaded();
    let is_bare = |p: &Page| p.shown(|s| (s.popup, s.cursor, s.caret) == Default::default());
    for how in ["killed", "crashed", "killed, and then elsewhere"] {
        p.press();
        p.until("its list", |p| p.shown(|s| s.lists > 0 && s.popup.is_some() && s.cursor == Cursor::Text && s.caret.is_some()));
        if how == "crashed" {
            p.key(Key::Enter);
        } else {
            signal(pid, libc::SIGKILL);
        }
        p.stands(Standing::Stopped, how);
        p.until("nothing of it is left", is_bare);
        let shown = p.shown(|s| (s.pictures, std::mem::take(&mut s.lists)));
        assert!(shown.0 > 0 && p.shown(|s| s.cleared) == 0, "{how}: the last picture stays");
        if how.ends_with("elsewhere") {
            p.view.go("stand-in:other");
        } else {
            p.view.reload();
        }
        p.until("the next", |p| p.state.standing == Standing::Live && !p.state.is_loading && p.shown(|s| s.pictures) > shown.0);
        let cleared = if how.ends_with("elsewhere") { shown.0 } else { 0 };
        assert!(is_bare(&p) && p.shown(|s| s.cleared) == cleared, "{how}");
        assert_eq!(p.pid() == pid, how == "crashed");
        pid = p.pid();
    }
    engine.quit();
}

#[test]
fn a_page_says_where_it_takes_text_and_gets_what_is_composed() {
    let engine = engine();
    let mut p = open(&engine, "writes");
    p.loaded();
    for (y, is_secret) in [(1.0, false), (99.0, true)] {
        p.input(Input::Button { x: 5.0, y, button: Button::Primary, down: true, clicks: 1, mods: MODS });
        p.until("a caret", |p| p.shown(|s| s.caret) == Some(Caret { place: [5.0, y, 1.0, 16.0], is_secret }));
    }
    let chosen = Part { from: 0, to: 1, is_chosen: true };
    for (input, text) in [
        (Input::Compose { text: "にほ".into(), cursor: 2, parts: vec![chosen] }, "[|にほ]"),
        (Input::Commit { text: "日本".into() }, "[日本|]"),
        (Input::Compose { text: "´".into(), cursor: 1, parts: vec![] }, "[日本|´]"),
        (Input::Compose { text: String::new(), cursor: 0, parts: vec![] }, "[日本|]"),
    ] {
        p.input(input);
        p.until(text, |p| p.state.title.ends_with(text));
    }
    engine.quit();
}

#[test]
fn a_program_that_does_not_start_is_a_page_that_stopped() {
    let engine = Engine::new("/nowhere/engine".into(), Box::new(|| None));
    let mut p = open(&engine, "");
    p.stands(Standing::Stopped, "no program");
    p.stops_again("and says so again");
}

/// It says that it is there once it has started, and until then it is not asked whether it still is.
#[test]
fn an_engine_that_starts_slowly_has_the_time_to() {
    let engine = engine_named("slow-to-start");
    let start = Instant::now();
    let mut p = open(&engine, "");
    p.until("loaded", |p| {
        assert!(p.state.standing == Standing::Live, "after {:?}", start.elapsed());
        !p.state.is_loading && p.shown(|s| s.pictures) > 0
    });
    assert!(start.elapsed() > ANSWER);
    engine.quit();
}

/// What another part of the app starts at the same moment may take the room at the door (`line::ports`).
#[cfg(target_os = "macos")]
#[test]
fn a_program_that_found_no_room_is_started_once_more() {
    let engine = engine_named("crowded");
    open(&engine, "").loaded();
    engine.quit();
}

#[test]
fn an_engine_that_does_not_answer_is_said_to_and_holds_nothing_up() {
    let engine = engine();
    let (mut p, mut other) = (open(&engine, ""), open(&engine, "other"));
    let pid = p.loaded();
    other.loaded();
    // What it was asked before the step it has answered; what it was asked since, it may not have.
    let asked = Instant::now();
    p.wheel();
    p.until("one step", |p| p.shown(|s| s.blue) == 1);
    signal(pid, libc::SIGSTOP);
    let start = Instant::now();
    p.wheel();
    p.stands(Standing::Silent, "it does not answer");
    assert!(asked.elapsed() >= ANSWER && start.elapsed() < ANSWER + Duration::from_secs(1), "said after {:?}", start.elapsed());
    other.stands(Standing::Silent, "nor for the other page");
    // Whatever the app does meanwhile returns at once.
    let start = Instant::now();
    for _ in 0..10_000 {
        p.wheel();
        p.input(Input::PointerMove { x: 1.0, y: 1.0, mods: MODS });
    }
    assert!(start.elapsed() < Duration::from_secs(1), "20,000 inputs took {:?}", start.elapsed());
    let mut third = open(&engine, "third");
    third.stands(Standing::Silent, "a page that is opened now");
    signal(pid, libc::SIGCONT);
    p.stands(Standing::Live, "it answers again");
    third.loaded();
    p.key(Key::Enter);
    p.until("a key after that", |p| p.shown(|s| s.blue) >= 3);
    assert_eq!(p.shown(|s| s.blue), 3, "the wheel before the silence and the key after it, and nothing between");
    // The way out of one that never answers again: a reload ends it, and the next one starts when it is gone.
    // Not a reload of a page that was closed.
    signal(pid, libc::SIGSTOP);
    p.wheel();
    p.stands(Standing::Silent, "again");
    third.view.close();
    third.view.reload();
    p.hear();
    assert!(p.state.standing == Standing::Silent && !is_gone(pid), "a closed page ends no engine");
    p.view.reload();
    p.until("a new engine", |p| p.state.standing == Standing::Live && !p.state.is_loading);
    assert!(p.pid() != pid && is_gone(pid));
    other.stands(Standing::Stopped, "the other was in the old one");
    engine.quit();
}

#[test]
fn an_engine_that_never_answers_stops_and_each_page_can_reload() {
    let engine = engine();
    let mut page = open_in(&engine, "hangs,profile", "work");
    let pid = page.loaded();
    let start = Instant::now();
    page.press();
    page.stands(Standing::Silent, "held");
    // A page that never got its first document must also be able to offer Reload.
    let mut other = open_in(&engine, "profile", ":7");
    other.stands(Standing::Silent, "opened meanwhile");
    assert!(other.state.is_loading);
    page.stands(Standing::Stopped, "no answer");
    assert!(start.elapsed() >= SILENCE);
    other.stands(Standing::Stopped, "the engine was shared");
    assert!(!other.state.is_loading && other.state.address == "stand-in:profile");
    gone_after(pid, GRACE, "no answer");
    other.view.reload();
    assert_eq!(told(&mut other), ":7");
    assert_ne!(other.pid(), pid);
    page.hear();
    assert!(page.state.standing == Standing::Stopped, "only the requested page comes back");
    page.view.reload();
    assert_eq!(told(&mut page), "work");
    assert_eq!(page.pid(), other.pid());
    engine.quit();
    gone_after(page.pid(), GRACE + Duration::from_secs(1), "quit after recovery");
}

#[test]
fn a_picture_is_the_apps_until_it_gives_it_back() {
    let engine = engine();
    let mut p = open(&engine, "");
    p.shown(|s| s.keeps = usize::MAX);
    p.loaded();
    for _ in 0..10 {
        p.wheel();
    }
    // The title comes with each step, drawn or not.
    p.until("ten steps", |p| p.state.title.ends_with(" 10"));
    assert_eq!(p.shown(|s| s.pictures), 3, "never given back: three, and the engine is well");
    // Given back late, one at a time: what changed meanwhile is drawn once, as it is now.
    let first = p.shown(|s| s.kept.pop_front());
    drop(first);
    p.until("one more", |p| p.shown(|s| s.pictures) == 4);
    assert_eq!(p.shown(|s| s.blue), 10);
    let all = p.shown(|s| {
        s.keeps = 1;
        std::mem::take(&mut s.kept)
    });
    drop(all);
    p.wheel();
    p.until("and on", |p| p.shown(|s| s.blue) == 11);
    // Held past the page, and past the engine.
    let last = p.shown(|s| std::mem::take(&mut s.kept));
    p.view.close();
    engine.quit();
    drop(last);
}

#[test]
fn what_no_engine_may_do_ends_it_and_not_the_app() {
    for name in ["other-number", "junk", "a-strange-page"] {
        let engine = engine_named(name);
        open(&engine, "").stands(Standing::Stopped, name);
    }
    for words in ["visits-unheard", "a-fourth-picture", "a-large-picture"] {
        let engine = engine();
        let mut p = open(&engine, words);
        p.shown(|s| s.keeps = usize::MAX);
        // Not heard until it is over: an app that is busy. One that does not hear is told once, so this looks.
        let start = Instant::now();
        while p.view.state().is_some_and(|s| s.standing == Standing::Live) {
            assert!(start.elapsed() < LIMIT, "{words}: the engine went on");
            std::thread::sleep(Duration::from_millis(5));
        }
        p.stands(Standing::Stopped, words);
        assert!(p.heard.len() <= 70, "{words}");
        p.view.go("stand-in:");
        p.until("a page after that", |p| p.state.standing == Standing::Live && p.state.address == "stand-in:" && !p.state.is_loading);
        engine.quit();
    }
    // Fewer than are too many of one page, and too long together. Nobody hears them.
    let engine = engine();
    let mut quiet = open(&engine, "");
    let _pages: Vec<Page> = (0..5).map(|_| open(&engine, "far-unheard")).collect();
    quiet.stands(Standing::Stopped, "far-unheard");
    engine.quit();
}

/// What a page may do as often as it likes. Its engine stops it before a limit that would end the line, so
/// it gets no more than its own share, and the page beside it notices nothing.
#[test]
fn a_page_at_its_limits_takes_no_other_along() {
    let engine = engine();
    let mut other = open(&engine, "other");
    let pid = other.loaded();
    let mut steps = 0;
    // The engine has one thread, so when the other page took its step, the page is through with its doings.
    let mut lives_on = |what: &str| {
        steps += 1;
        other.wheel();
        other.until(what, |o| o.shown(|s| s.blue) == steps);
        assert!(other.state.standing == Standing::Live && other.pid() == pid, "{what}");
    };
    let count = |p: &Page, is: fn(&Event) -> bool| p.heard.iter().filter(|e| is(e)).count();

    let mut p = open(&engine, "asks-9");
    lives_on("nine questions");
    p.until("the ninth is refused unasked", |p| p.state.title.ends_with(r#" 0 "refuse""#));
    assert_eq!(count(&p, |e| matches!(e, Event::Question { .. })), 8);
    let first = p.heard.iter().find_map(|e| if let Event::Question { question, .. } = e { Some(*question) } else { None }).unwrap();
    p.view.answer(first, Answer::Allow);
    p.until("the first is answered", |p| p.state.title.contains("allow"));

    let mut p = open(&engine, "opens-9");
    p.loaded();
    for presses in 1..=2 {
        p.press();
        lives_on("nine windows");
        p.until("the press", |p| p.shown(|s| s.blue) == presses);
        p.hear();
        assert_eq!(p.offers().len(), 8 * presses as usize);
        p.offers().iter().for_each(|o| engine.refuse(*o));
    }

    let mut p = open(&engine, "visits");
    lives_on("a thousand visits");
    p.until("the newest visit", |p| p.heard.iter().any(|e| matches!(e, Event::Visit { address } if address == "stand-in:999")));
    assert_eq!(count(&p, |e| matches!(e, Event::Visit { .. })), 33, "what was on its way, and the newest");

    // Each says as much as it may by itself, which is too much together.
    let mut far: Vec<Page> = (0..9).map(|_| open(&engine, "far")).collect();
    lives_on("nine pages with long addresses");
    for p in &mut far {
        p.until("the newest of them", |p| p.heard.iter().any(|e| matches!(e, Event::Visit { address } if address.starts_with("stand-in:59/"))));
    }
    drop(far);

    let mut p = open(&engine, "flips");
    lives_on("a cursor and a title that flip");
    p.until("the last title", |p| p.state.title.ends_with(" 19999"));

    let mut p = open(&engine, "long");
    lives_on("what is long");
    p.until("a title cut", |p| p.state.title.ends_with('\u{e9}'));
    assert!((1000..=1024).contains(&p.state.title.len()));
    let own = "https://a.example:8080/";
    assert_eq!(p.state.address, own, "whose it is, and not a part of it");
    assert!(p.heard.contains(&Event::Visit { address: own.into() }));
    assert!(p.heard.iter().any(|e| matches!(e, Event::Download { address, name, .. } if address == own && name == ".._.._a_b")));

    // A person who types on while a page holds the engine's thread. The app says that the engine is silent,
    // and does not lose it.
    let mut p = open(&engine, "hangs");
    p.loaded();
    p.press();
    for _ in 0..2500 {
        p.wheel();
        p.key(Key::Enter);
    }
    p.stands(Standing::Silent, "held");
    other.stands(Standing::Silent, "held too, and there");
    engine.quit();
}

#[test]
fn a_newer_engine_is_understood() {
    let engine = engine_named("newer");
    let mut p = open(&engine, "");
    p.until("its state", |p| p.state.title == "newer");
    assert!(p.heard.is_empty(), "a question that nobody here can put is refused, not asked");
}

#[test]
fn a_page_closes_while_another_draws() {
    let engine = engine();
    let (mut a, mut b) = (open(&engine, "animates"), open(&engine, "animates"));
    let pid = a.loaded();
    b.loaded();
    a.until("both draw", |a| a.shown(|s| s.pictures) > 20);
    a.view.close();
    assert!(a.shown(|s| s.has_ended), "its surface refuses what is on its way by now");
    let (closed, others) = (a.shown(|s| s.pictures), b.shown(|s| s.pictures));
    b.until("the other goes on", |b| b.shown(|s| s.pictures) > others + 50);
    assert_eq!(a.shown(|s| s.pictures), closed, "nothing more, once close() had returned");
    assert!(b.state.standing == Standing::Live && b.pid() == pid);
    engine.quit();
}

#[test]
fn the_engine_ends_after_the_last_page() {
    let engine = engine();
    let (mut a, mut b) = (open(&engine, ""), open(&engine, ""));
    let pid = a.loaded();
    b.loaded();
    drop(a);
    std::thread::sleep(IDLE + Duration::from_secs(1));
    assert!(!is_gone(pid), "a page is left");
    drop(b);
    std::thread::sleep(IDLE / 2);
    let mut c = open(&engine, "");
    assert_eq!(c.loaded(), pid, "one within the time finds it there");
    std::thread::sleep(IDLE / 2 + Duration::from_secs(1));
    assert!(!is_gone(pid), "the count begins anew");
    drop(c);
    let after = gone_after(pid, IDLE + Duration::from_secs(1), "asked to end");
    assert!(after > IDLE - Duration::from_secs(1), "gone after {after:?}");
    // One that does not listen.
    let mut hung = open(&engine, "hangs");
    let next = hung.loaded();
    assert_ne!(next, pid);
    hung.press();
    drop(hung);
    std::thread::sleep(IDLE + Duration::from_secs(1));
    assert!(!is_gone(next), "asked to end, and it does not listen");
    // It is killed when its time is over, and the next one starts only then: both use the same folder.
    let start = Instant::now();
    open(&engine, "").loaded();
    assert!(is_gone(next), "two at once");
    assert!(start.elapsed() < GRACE, "after {:?}", start.elapsed());
    engine.quit();
}

/// Somebody in the app is told of its faults, of every kind, or nobody is.
#[cfg(target_os = "macos")]
fn looks_after_faults(is_on: bool) {
    unsafe extern "C" {
        static mach_task_self_: u32;
        fn mach_port_allocate(task: u32, right: u32, name: *mut u32) -> i32;
        fn mach_port_insert_right(task: u32, name: u32, right: u32, how: u32) -> i32;
        fn task_set_exception_ports(task: u32, kinds: u32, port: u32, how: i32, state: i32) -> i32;
    }
    let mut port = 0;
    // SAFETY: a new port of this process, with a right to send to it, for its own faults. EXCEPTION_DEFAULT, 1.
    unsafe {
        if is_on {
            assert_eq!((mach_port_allocate(mach_task_self_, 1, &raw mut port), mach_port_insert_right(mach_task_self_, port, port, 20)), (0, 0));
        }
        assert_eq!(task_set_exception_ports(mach_task_self_, (1 << 14) - 2, port, 1, 0), 0);
    }
}

#[test]
fn the_engine_gets_nothing_else_of_the_apps() {
    // A file that someone in the app left open for every program it starts.
    // SAFETY: a call with a path that lives through it.
    assert!(unsafe { libc::open(c"/etc/hosts".as_ptr(), libc::O_RDONLY) } > 2);
    #[cfg(target_os = "macos")]
    looks_after_faults(true);
    let engine = engine();
    let mut p = open(&engine, "itself");
    p.until("what it got", |p| p.state.title.starts_with("leads"));
    #[cfg(target_os = "macos")]
    looks_after_faults(false);
    let title = &p.state.title;
    let [leads, variables, files, faults] = title.split("; ").collect::<Vec<_>>()[..] else { panic!("{title}") };
    assert_eq!((leads, faults), ("leads true", "faults 0"));
    #[cfg(target_os = "linux")]
    let known = ["HOME", "XDG_CONFIG_HOME", "XDG_CACHE_HOME", "XDG_DATA_DIRS", "LANG", "LC_ALL", "LC_CTYPE", "TZ", "XDG_RUNTIME_DIR", "WAYLAND_DISPLAY", "LD_LIBRARY_PATH", "KIT_WEB_FLAGS"];
    #[cfg(target_os = "macos")]
    let known = ["HOME", "TMPDIR", "LANG", "LC_ALL", "LC_CTYPE", "TZ", "__CF_USER_TEXT_ENCODING", "KIT_WEB_FLAGS"];
    assert!(std::env::var_os("CARGO").is_some(), "there is something here that must not go along");
    for name in variables.split(' ').skip(1).filter(|n| !n.is_empty()) {
        assert!(known.contains(&name), "{name} went along");
    }
    for file in files.split(' ').skip(1) {
        let own = file == "/dev/null" || file.starts_with("socket:") || file.starts_with("anon_inode:") || file.ends_with("/fd");
        assert!(own, "{file} went along");
    }
    // Its end of the line, which is no file on a Mac.
    assert_eq!(files.matches("socket:").count(), usize::from(cfg!(target_os = "linux")), "{files}");
    engine.quit();
}

#[test]
fn a_question_is_answered_once() {
    let engine = engine();
    let mut p = open(&engine, "asks");
    p.until("the question", |p| p.heard.iter().any(|e| matches!(e, Event::Question { .. })));
    let (question, origin, top) = p.heard.iter().find_map(|e| if let Event::Question { question, asks: Asks::Permission { origin, top, .. } } = e { Some((*question, origin.clone(), top.clone())) } else { None }).unwrap();
    assert!(origin == "https://asks.example" && top == "https://top.example");
    p.view.answer(question, Answer::Allow);
    p.view.answer(question, Answer::Refuse);
    p.until("the answer", |p| p.state.title.contains("allow"));
    p.press();
    p.until("a step after that", |p| p.shown(|s| s.blue) == 1);
    p.hear();
    assert!(p.state.title.contains("allow") && !p.state.title.contains("refuse"), "{}", p.state.title);
    engine.quit();
}

/// A opens B; B is closed already when it is taken, and only then tells what it did: a visit, a
/// download, a page C that it opened, and its end. In each of the five orders that the browser's tabs
/// were proved with.
#[test]
fn offers_are_told_in_every_order() {
    for schedule in 0..5 {
        let engine = engine();
        let mut a = open(&engine, &format!("schedule-{schedule}"));
        a.loaded();
        a.press();
        // The step comes after all that is said of B now.
        a.until("the offer of B, and the step", |a| a.offers().len() == 1 && a.shown(|s| s.blue) == 1);
        let mut b = take(&engine, a.offers()[0]).unwrap();
        assert!(b.state.standing == Standing::Closed, "{schedule}: known when it is taken");
        assert!(take(&engine, a.offers()[0]).is_none(), "once");
        b.until("the offer of C", |b| b.offers().len() == 1);
        assert!(!b.heard.contains(&Event::Closed), "{schedule}: what comes after C waits for C");
        let mut c = take(&engine, b.offers()[0]).unwrap();
        assert!(c.state.standing == Standing::Live);
        b.until("the end of B", |b| b.heard.contains(&Event::Closed));
        c.until("the visit of C", |c| !c.heard.is_empty());
        let words: Vec<_> = b
            .heard
            .iter()
            .map(|e| match e {
                Event::Visit { address } if address == "stand-in:b" => "visit",
                Event::Download { name, .. } if name == "d" => "download",
                Event::Offered { from_press: false, .. } => "offer",
                Event::Closed => "closed",
                _ => "another",
            })
            .collect();
        let told = if schedule < 2 { ["visit", "download", "offer", "closed"] } else { ["visit", "offer", "download", "closed"] };
        assert_eq!(words, told, "{schedule}");
        assert!(matches!(&c.heard[..], [Event::Visit { address }] if address == "stand-in:c"), "{schedule}");
        a.hear();
        assert!(a.state.standing == Standing::Live && a.offers().len() == 1);
        engine.quit();
    }
}

#[test]
fn an_offer_that_nobody_can_answer_is_refused() {
    let engine = engine();
    let mut a = open(&engine, "opens");
    let pid = a.loaded();
    a.press();
    a.until("an offer", |a| a.offers().len() == 1);
    engine.refuse(a.offers()[0]);
    assert!(take(&engine, a.offers()[0]).is_none());
    a.press();
    a.until("another", |a| a.offers().len() == 2);
    let mut b = take(&engine, a.offers()[1]).unwrap();
    assert_eq!(b.loaded(), pid);
    // One that waits unheard when its opener's view goes: were it kept, the engine would never end.
    a.press();
    let end = Instant::now() + LIMIT;
    while a.shown(|s| s.blue) < 3 {
        assert!(a.news.recv_timeout(end.saturating_duration_since(Instant::now())).is_ok(), "the third press");
    }
    drop((a, b));
    gone_after(pid, IDLE + Duration::from_secs(1), "an offer unheard");
}

fn open_in(engine: &Engine, words: &str, profile: &str) -> Page {
    let (screen, news) = screen();
    let options = ViewOptions { url: format!("stand-in:{words}"), profile: Profile::parse(profile).unwrap(), ..ViewOptions::default() };
    let view = engine.open(screen.clone(), options, wake(&screen));
    let state = view.state().unwrap();
    Page { view, screen, news, state, states: 0, heard: vec![] }
}

/// The profile that the stand-in was told for the page.
fn told(p: &mut Page) -> String {
    p.until("its profile", |p| p.state.standing == Standing::Live && p.state.title.split(' ').nth(1).is_some_and(|w| w.parse::<u32>().is_err()));
    p.state.title.split(' ').nth(1).unwrap().into()
}

#[test]
fn a_page_keeps_its_profile() {
    let engine = engine();
    for profile in ["default", "work", ":0"] {
        let mut p = open_in(&engine, "profile", profile);
        assert_eq!(told(&mut p), profile);
    }
    engine.quit();
}

/// Also one that a page opened, and in the engine that comes after its own: a private page that went on in the
/// default one would leave on the disk what was to leave nothing.
#[test]
fn a_page_that_a_page_opens_has_its_openers_profile() {
    for profile in ["work", ":7"] {
        let engine = engine();
        let mut a = open_in(&engine, "opens", profile);
        a.loaded();
        a.press();
        a.until("an offer", |a| a.offers().len() == 1);
        let mut b = take(&engine, a.offers()[0]).unwrap();
        b.view.go("stand-in:profile");
        assert_eq!(told(&mut b), profile, "in the engine that offered it");
        signal(b.pid(), libc::SIGKILL);
        b.stands(Standing::Stopped, "killed");
        b.view.reload();
        b.until("back", |b| b.state.standing == Standing::Live && !b.state.is_loading);
        assert_eq!(told(&mut b), profile, "in a new engine");
        engine.quit();
    }
}

#[test]
fn there_is_an_end_to_profiles_that_are_open_at_once() {
    let engine = engine();
    let mut pages: Vec<Page> = (0..PROFILES).map(|n| open_in(&engine, "profile", &format!(":{n}"))).collect();
    assert_eq!(told(&mut pages[PROFILES - 1]), format!(":{}", PROFILES - 1));
    let refused = |p: &Page| p.heard.contains(&Event::LoadFailed { address: String::new(), reason: "too many profiles are open".into() });
    let mut more = open_in(&engine, "profile", "work");
    more.until("refused", refused);
    assert!(more.state.standing == Standing::Stopped);
    // One of a profile that is open already is no new one.
    let mut beside = open_in(&engine, "profile", ":1");
    assert_eq!(told(&mut beside), ":1");
    // The last page of a profile makes room.
    drop(pages.remove(0));
    more.view.reload();
    assert_eq!(told(&mut more), "work");
    // All of it in one engine, which is still there.
    assert_eq!(more.pid(), pages.last().unwrap().pid());
    engine.quit();
}

/// An app for the check below, which starts this file's program again for it.
#[test]
#[ignore = "started by nothing_is_left_when_the_app_is_gone"]
fn an_app_that_ends() {
    let how = std::env::var("KIT_TEST_ENDS").unwrap();
    let engine = Engine::new(PathBuf::from(env!("CARGO_BIN_EXE_kit-web-stand-in")), Box::new(|| None));
    let mut p = open(&engine, if how == "hung" { "hangs" } else { "animates" });
    let pid = p.loaded();
    match how.as_str() {
        "hung" => {
            // The wheel is answered and the press is not: the engine's thread is held by now.
            p.wheel();
            p.press();
            p.stands(Standing::Silent, "hung");
        }
        "stopped" => {
            signal(pid, libc::SIGSTOP);
            // The signal is sent now, and each thread stops when it gets to it. When an app goes, the
            // kernel ends the groups it leaves behind that are stopped, and only those.
            let mut status = 0;
            // SAFETY: waits for a child of this process, and writes `status`.
            assert_eq!(unsafe { libc::waitpid(pid, &raw mut status, libc::WUNTRACED) }, pid);
            assert!(libc::WIFSTOPPED(status));
        }
        _ => {}
    }
    println!("\nengine {pid}");
    std::io::stdin().read_line(&mut String::new()).unwrap();
    if how == "quits" {
        let start = Instant::now();
        engine.quit();
        assert!(start.elapsed() < Duration::from_millis(100));
    }
    std::process::exit(0);
}

#[test]
fn nothing_is_left_when_the_app_is_gone() {
    const WAYS: [&str; 5] = ["killed", "exits", "quits", "hung", "stopped"];
    let rounds: Vec<_> = (0..50)
        .map(|n| {
            let how = WAYS[n % WAYS.len()];
            std::thread::spawn(move || {
                let mut app = Command::new(std::env::current_exe().unwrap())
                    .args(["--ignored", "--exact", "an_app_that_ends", "--nocapture"])
                    .env("KIT_TEST_ENDS", how)
                    .stdin(Stdio::piped())
                    .stdout(Stdio::piped())
                    .spawn()
                    .unwrap();
                let pid = BufReader::new(app.stdout.take().unwrap()).lines().find_map(|l| l.unwrap().strip_prefix("engine ")?.parse().ok()).expect("the engine's pid");
                if how == "exits" || how == "quits" {
                    app.stdin.take().unwrap().write_all(b"\n").unwrap();
                } else {
                    app.kill().unwrap();
                }
                app.wait().unwrap();
                let after = gone_after(pid, Duration::from_secs(5), how);
                // Nor the folder made for it. One that is stopped is ended by the kernel, and cleans up nothing.
                let its = format!("kit-web-{}-", app.id());
                let left = std::fs::read_dir(std::env::temp_dir()).unwrap().filter(|f| f.as_ref().unwrap().file_name().to_string_lossy().starts_with(&its)).count();
                assert_eq!(left, usize::from(how == "stopped"), "{how}: folders");
                (how, after)
            })
        })
        .collect();
    let mut slowest = [Duration::ZERO; WAYS.len()];
    for round in rounds {
        let (how, after) = round.join().unwrap();
        let at = WAYS.iter().position(|w| *w == how).unwrap();
        slowest[at] = slowest[at].max(after);
    }
    println!("the slowest of ten each: {WAYS:?} {slowest:?}");
}

/// Without a folder of the app's: one for each program, made for the person alone and gone with it,
/// however it ends.
#[test]
fn a_folder_of_one_run_goes_with_it() {
    use std::os::unix::fs::PermissionsExt;
    let program = PathBuf::from(env!("CARGO_BIN_EXE_kit-web-stand-in"));
    let (a, b) = (Engine::new(program.clone(), Box::new(|| None)), Engine::new(program, Box::new(|| None)));
    let folder = |p: &mut Page| {
        p.loaded();
        PathBuf::from(p.state.title.split_once(' ').unwrap().1)
    };
    let (mut one, mut two) = (open(&a, "folder"), open(&b, "folder"));
    let (first, other) = (folder(&mut one), folder(&mut two));
    assert_ne!(first, other);
    assert_eq!(first.metadata().unwrap().permissions().mode() & 0o777, 0o700);
    let is_gone = |folder: &PathBuf, how: &str| {
        let start = Instant::now();
        while folder.exists() {
            assert!(start.elapsed() < LIMIT, "{how}: its folder is still there");
            std::thread::sleep(Duration::from_millis(5));
        }
    };
    // Killed: the app removes it, and the next program has another.
    signal(one.pid(), libc::SIGKILL);
    one.stands(Standing::Stopped, "killed");
    is_gone(&first, "killed");
    one.view.reload();
    one.until("back", |p| p.state.standing == Standing::Live && !p.state.is_loading);
    let next = folder(&mut one);
    assert!(next.exists() && other.exists());
    b.quit();
    is_gone(&other, "quit");
}
