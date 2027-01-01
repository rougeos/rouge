//! Both sides in one process, with nothing between them but the line: so a check says itself in which
//! order things come. What needs a program is in tests/engine.rs.
#![cfg(target_os = "linux")]

use std::collections::BTreeSet;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::os::fd::{FromRawFd, OwnedFd};
use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::SeqCst};

use kit_core::surface::{Cursor, Lent, Mods, Part, WheelPhase};

use super::*;
use crate::line::closing::let_go;
use crate::line::message::cursor_parts;
use crate::pace::PICTURE_EVERY;
use crate::line::message::{Cause, Ended, Want};
use crate::line::{Way, pair};
use crate::line::message::tests::{Chance, alone};
use crate::serve::{Served, UNHEARD as SAID};

/// A surface that shows nothing.
struct Nothing;

impl SurfaceHost for Nothing {
    fn attach(self: Arc<Self>, _client: Arc<dyn SurfaceClient>) -> Arc<dyn SurfaceHold> {
        self
    }
    fn size(&self) -> Option<SurfaceSize> {
        None
    }
    fn leave(&self, _client: &dyn SurfaceClient) {}
}

impl SurfaceHold for Nothing {
    fn present(&self, _layer: Layer, _frame: Frame<'_>, _lent: Option<Lent>) {}
    fn popup(&self, _rect: Option<[f32; 4]>) {}
    fn cursor(&self, _cursor: Cursor) {}
    fn focus_next(&self, _forward: bool) {}
    fn caret(&self, _caret: Option<Caret>) {}
    fn clear(&self) {}
    fn stop(&self) {}
    fn end(&self) {}
}

/// A surface that writes down what is done with it, by the number of the hold. Nobody may have the engine's
/// state meanwhile, as a surface gives pictures back.
struct Noted {
    engine: Arc<Shared>,
    said: Mutex<Vec<String>>,
    holds: AtomicU32,
    client: Mutex<Option<Arc<dyn SurfaceClient>>>,
    /// Run once, when a list is about to be put up.
    at_popup: Mutex<Option<Box<dyn FnOnce() + Send>>>,
    /// How often it was told that its producer shows another document.
    moves: AtomicU32,
}

struct NotedHold(Arc<Noted>, u32);

impl Noted {
    fn new(app: &Engine) -> Arc<Noted> {
        Arc::new(Noted { engine: app.0.clone(), said: Mutex::default(), holds: AtomicU32::new(0), client: Mutex::default(), at_popup: Mutex::default(), moves: AtomicU32::new(0) })
    }

    fn note(&self, hold: u32, what: &str) {
        assert!(self.engine.state.try_lock().is_ok(), "{hold} {what}: with the state held");
        self.said.lock().unwrap().push(format!("{hold} {what}"));
    }

    /// Since the last time.
    fn said(&self) -> Vec<String> {
        std::mem::take(&mut self.said.lock().unwrap())
    }
}

impl SurfaceHost for Noted {
    fn attach(self: Arc<Self>, client: Arc<dyn SurfaceClient>) -> Arc<dyn SurfaceHold> {
        *self.client.lock().unwrap() = Some(client);
        let hold = self.holds.fetch_add(1, SeqCst) + 1;
        self.note(hold, "attach");
        assert!(self.engine.lock().views.values().all(|v| v.page.is_none()), "the page was asked for already");
        Arc::new(NotedHold(self, hold))
    }
    fn size(&self) -> Option<SurfaceSize> {
        None
    }
    fn leave(&self, client: &dyn SurfaceClient) {
        let left = self.client.lock().unwrap().take_if(|c| std::ptr::addr_eq(Arc::as_ptr(c), client));
        self.note(self.holds.load(SeqCst), if left.is_some() { "left" } else { "left by nobody" });
    }
}

impl SurfaceHold for NotedHold {
    fn moved_on(&self) {
        self.0.moves.fetch_add(1, SeqCst);
    }
    fn present(&self, _layer: Layer, _frame: Frame<'_>, _lent: Option<Lent>) {
        self.0.note(self.1, "present");
    }
    fn popup(&self, rect: Option<[f32; 4]>) {
        if rect.is_some()
            && let Some(run) = { self.0.at_popup.lock().unwrap().take() }
        {
            run();
        }
        self.0.note(self.1, if rect.is_none() { "no popup" } else { "popup" });
    }
    fn cursor_picture(&self, picture: CursorPicture) {
        self.0.note(self.1, &format!("picture {}", picture.bgra()[0]));
    }
    fn cursor(&self, cursor: Cursor) {
        self.0.note(self.1, if cursor == Cursor::Default { "no cursor" } else { "cursor" });
    }
    fn focus_next(&self, _forward: bool) {
        self.0.note(self.1, "focus");
    }
    fn caret(&self, caret: Option<Caret>) {
        self.0.note(self.1, if caret.is_none() { "no caret" } else { "caret" });
    }
    fn clear(&self) {
        self.0.note(self.1, "clear");
    }
    fn copy(&self, text: String, then: Box<dyn FnOnce(bool) + Send>) {
        self.0.note(self.1, &format!("copy {text}"));
        // A clipboard that does not take what begins with "not".
        then(!text.starts_with("not"));
    }
    fn stop(&self) {
        self.0.note(self.1, "stop");
    }
    fn end(&self) {
        self.0.note(self.1, "end");
    }
}

/// With it go the buffers that a surface keeps for its producer.
impl Drop for NotedHold {
    fn drop(&mut self) {
        self.0.note(self.1, "gone");
    }
}

/// An app, and an engine that keeps every rule.
struct Both {
    app: Engine,
    engine: Served,
    /// The engine's pages, those that nobody has taken yet, and its newest numbers.
    pages: BTreeSet<u32>,
    on_offer: BTreeSet<u32>,
    questions: u64,
    offered: u32,
    /// What the engine was asked to do, but for what it does by itself here.
    done: Vec<ToEngine>,
}

impl Both {
    fn new() -> Both {
        Both::with_program(PathBuf::new())
    }

    /// With this as the engine's program, for a check that lets it be started.
    fn with_program(program: PathBuf) -> Both {
        let app = Engine::new(program, Box::new(|| None));
        let mut both = Both { app, engine: Served::new(Line::new(Way::new(pair().unwrap().0).unwrap())), pages: BTreeSet::new(), on_offer: BTreeSet::new(), questions: 0, offered: 0, done: vec![] };
        both.starts();
        both
    }

    /// A new engine, with numbers that begin again.
    fn starts(&mut self) {
        self.starts_as(vec![]);
    }

    /// A new engine that says in its hello that it `can`.
    fn starts_as(&mut self, can: Vec<String>) {
        let (ours, theirs) = pair().unwrap();
        self.engine = Served::new(Line::new(Way::new(theirs).unwrap()));
        (self.pages, self.on_offer, self.questions, self.offered) = (BTreeSet::new(), BTreeSet::new(), 0, 0);
        let mut s = self.app.0.lock();
        s.runs += 1;
        s.run = Some(Run::new(s.runs, Arc::new(Line::new(Way::new(ours).unwrap()))));
        drop(s);
        self.engine.line.send(ToApp::Hello { number: NUMBER, can }, vec![]).unwrap();
        self.app_reads().unwrap();
    }

    /// The engine is gone.
    fn stops(&self) {
        self.app.0.with(|s, after| self.app.0.stop(s, End::Closed, after));
    }

    fn open(&self) -> View {
        self.app.open(Arc::new(Nothing), ViewOptions::default(), Arc::new(|| {}))
    }

    /// The app takes all that is there.
    fn app_reads(&self) -> Result<(), End> {
        let Some((number, line)) = self.app.0.lock().run.as_ref().map(|r| (r.number, r.line.clone())) else { return Ok(()) };
        while let Some((message, files)) = line.try_next(&mut Vec::new())? {
            self.app.0.take(number, message, files, &mut Room::default())?;
        }
        Ok(())
    }

    /// And the engine, which does what it is asked.
    fn engine_reads(&mut self) {
        while let Some((message, _)) = self.engine.line.try_next(&mut Vec::new()).unwrap() {
            assert!(self.engine.keep(message));
        }
        for message in self.engine.hear() {
            match message {
                ToEngine::NewPage { page, .. } => _ = self.pages.insert(page),
                ToEngine::Close { page } => self.closes(page),
                ToEngine::StillThere { mark } => _ = self.engine.say(ToApp::Here { mark }, vec![]),
                message => self.done.push(message),
            }
        }
    }

    fn closes(&mut self, page: u32) {
        if self.pages.remove(&page) || self.on_offer.remove(&page) {
            assert!(self.engine.say(ToApp::Closed { page }, vec![]));
        }
    }

    fn offers(&mut self, opener: u32, address: String) -> bool {
        self.offered += 2;
        let page = self.offered;
        let is_said = self.engine.say(ToApp::Offered { page, opener, address, from_press: true }, vec![]);
        if is_said {
            self.on_offer.insert(page);
        }
        is_said
    }

    fn asks(&mut self, page: u32) -> bool {
        self.questions += 1;
        let asks = Asks::Permission { wants: vec![Want::Camera], origin: format!("https://{page}.example"), top: String::new() };
        self.engine.say(ToApp::Question { page, question: self.questions, asks }, vec![])
    }

    /// What the engine was told of its questions since the last time.
    fn answers(&mut self) -> Vec<(u64, Answer)> {
        self.engine_reads();
        self.done.drain(..).filter_map(|m| if let ToEngine::Answer { question, answer } = m { Some((question, answer)) } else { None }).collect()
    }
}

fn page_of(both: &Both, view: &View) -> Option<u32> {
    both.app.0.lock().views[&view.id].page
}

fn questions(events: &VecDeque<Event>) -> Vec<u64> {
    events.iter().filter_map(|e| if let Event::Question { question, .. } = e { Some(*question) } else { None }).collect()
}

/// So what one page left on the surface is not over the next one.
#[test]
fn each_page_has_a_hold_of_its_own() {
    let mut both = Both::new();
    let surface = Noted::new(&both.app);
    let view = both.app.open(surface.clone(), ViewOptions { url: "a:1".into(), ..ViewOptions::default() }, Arc::new(|| {}));
    assert_eq!(surface.said(), ["1 attach", "1 clear"]);
    both.engine_reads();
    view.go("a:2");
    view.reload();
    assert_eq!(surface.said(), ["1 no cursor"; 2], "a page that is there does these by itself, and keeps no pointer of the last");
    both.stops();
    assert_eq!(surface.said(), ["1 stop", "1 gone"], "with its engine");
    both.starts();
    view.reload();
    assert_eq!(surface.said(), ["2 attach"], "the last picture is of the same address");
    let closes = |both: &mut Both| {
        both.engine_reads();
        both.closes(page_of(both, &view).unwrap());
        both.app_reads().unwrap();
    };
    closes(&mut both);
    assert_eq!(surface.said(), ["2 stop", "2 gone"], "by itself");
    view.go("a:1");
    assert_eq!(surface.said(), ["3 attach"], "the same address");
    closes(&mut both);
    surface.said();
    view.go("a:2");
    assert_eq!(surface.said(), ["4 attach", "4 clear"], "another one");
    // Its own process is gone, and the engine keeps the page.
    let page = page_of(&both, &view).unwrap();
    let state = ToApp::State { page, life: Life::Crashed, address: None, title: String::new(), loading: false, can_back: false, can_forward: false, ended: None, shows_error: false };
    both.app.0.take(2, state, vec![], &mut Room::default()).unwrap();
    assert_eq!(surface.said(), ["4 no popup", "4 no cursor", "4 no caret"]);
    view.reload();
    assert!(surface.said() == ["4 no cursor"] && page_of(&both, &view) == Some(page));
    view.close();
    assert_eq!(surface.said(), ["4 gone", "4 left"]);
    view.go("a:3");
    view.reload();
    assert!(surface.said().is_empty(), "a view that was closed");
}

/// A surface keeps whoever draws on it, and with it all of the engine's state, also when the page is gone.
#[test]
fn a_view_that_is_closed_leaves_its_surface() {
    for has_page in [true, false] {
        let both = Both::new();
        let surface = Noted::new(&both.app);
        let view = both.app.open(surface.clone(), ViewOptions::default(), Arc::new(|| {}));
        let client = Arc::downgrade(&view.place().client);
        if !has_page {
            both.stops();
        }
        drop(view);
        assert!(client.upgrade().is_none(), "with a page: {has_page}");
    }
}

/// Whoever is told may call back at once, also from within a reload.
#[test]
fn an_app_may_ask_for_more_when_it_is_told() {
    let both = Both::new();
    let view: Arc<std::sync::OnceLock<View>> = Arc::default();
    let asks: Arc<AtomicBool> = Arc::default();
    let wake = {
        let (view, asks) = (Arc::downgrade(&view), asks.clone());
        Arc::new(move || {
            if asks.swap(false, SeqCst) {
                view.upgrade().unwrap().get().unwrap().go("a:2");
            }
        })
    };
    view.set(both.app.open(Arc::new(Nothing), ViewOptions::default(), wake)).ok();
    view.get().unwrap().hear();
    both.stops();
    view.get().unwrap().hear();
    asks.store(true, SeqCst);
    let (tell, told) = mpsc::channel();
    std::thread::spawn(move || {
        view.get().unwrap().reload();
        tell.send(()).ok();
    });
    assert_eq!(told.recv_timeout(Duration::from_secs(10)), Ok(()), "it waits for itself");
    assert!(!asks.load(SeqCst), "it was told");
}

#[test]
fn a_question_is_answered_by_whom_it_was_put_to() {
    let mut both = Both::new();
    let (a, b) = (both.open(), both.open());
    both.engine_reads();
    let (of_a, of_b) = (page_of(&both, &a).unwrap(), page_of(&both, &b).unwrap());
    assert!(both.asks(of_a) && both.asks(of_b));
    both.app_reads().unwrap();
    let (from_a, from_b) = (questions(&a.hear())[0], questions(&b.hear())[0]);
    a.answer(from_b, Answer::Allow);
    // The engine's own numbers mean nothing here.
    a.answer(1, Answer::Allow);
    a.answer(2, Answer::Allow);
    assert!(both.answers().is_empty());
    b.answer(from_b, Answer::Refuse);
    b.answer(from_b, Answer::Allow);
    assert_eq!(both.answers(), [(2, Answer::Refuse)]);

    // The engine is gone, and the next one's first question has the number of the old one's.
    both.stops();
    both.starts();
    a.reload();
    b.reload();
    both.engine_reads();
    let of_a = page_of(&both, &a).unwrap();
    assert!(both.asks(of_a));
    both.app_reads().unwrap();
    a.answer(from_a, Answer::Allow);
    assert!(both.answers().is_empty(), "an answer to a question of before");
    let again = questions(&a.hear())[0];
    a.answer(again, Answer::Allow);
    assert_eq!(both.answers(), [(1, Answer::Allow)]);
}

#[test]
fn what_a_page_leaves_is_not_the_next_ones() {
    for is_crash in [true, false] {
        let mut both = Both::new();
        let view = both.open();
        both.engine_reads();
        let page = page_of(&both, &view).unwrap();
        for n in 0..SAID - 1 {
            assert!(both.engine.say(ToApp::Visit { page, address: format!("a:{n}") }, vec![]));
        }
        assert!(both.asks(page));
        both.app_reads().unwrap();
        if is_crash {
            both.stops();
            both.starts();
        } else {
            both.closes(page);
            both.app_reads().unwrap();
        }
        view.reload();
        both.engine_reads();
        let page = page_of(&both, &view).unwrap();
        assert!(both.engine.say(ToApp::Visit { page, address: "b:0".into() }, vec![]));
        both.app_reads().unwrap();
        let heard = view.hear();
        assert_eq!(heard.iter().filter(|e| matches!(e, Event::Visit { .. })).count(), SAID, "what the page did is still heard");
        assert!(questions(&heard).is_empty(), "nobody waits for that answer");
        while let Some((message, _)) = both.engine.line.try_next(&mut Vec::new()).unwrap() {
            assert!(!matches!(message, ToEngine::Heard { count, .. } if count != 1), "only what this page said");
        }
    }
}

/// An engine that keeps the rules never meets a limit of the app's, whatever comes first.
#[test]
fn no_order_ends_an_engine_that_keeps_the_rules() {
    let (mut says, mut waits, mut reloads) = (0, 0, 0);
    for seed in 1..=10u64 {
        let mut chance = Chance(seed);
        let mut next = |most: usize| chance.below(most);
        let mut both = Both::new();
        let mut views: Vec<View> = (0..6).map(|_| both.open()).collect();
        let mut asked: Vec<(usize, u64)> = vec![];
        for step in 0..3000 {
            let view = next(views.len());
            let page = both.pages.iter().copied().nth(next(both.pages.len().max(1)));
            match (next(40), page) {
                (0..24, Some(page)) => {
                    let address = if next(3) == 0 { format!("a:{step}/{}", "x".repeat(31_000)) } else { format!("a:{step}") };
                    let is_said = match next(8) {
                        0 => both.asks(page),
                        1 => both.engine.say(ToApp::LoadFailed { page, address, reason: String::new() }, vec![]),
                        2 => {
                            let is_said = both.offers(page, address);
                            // Some close before anybody took them.
                            if next(2) == 0 {
                                both.closes(both.offered);
                            }
                            is_said
                        }
                        _ => both.engine.say(ToApp::Visit { page, address }, vec![]),
                    };
                    says += u32::from(is_said);
                    waits += u32::from(!is_said);
                }
                (24, Some(page)) => both.closes(page),
                (25, _) => {
                    views[view].reload();
                    reloads += 1;
                }
                (26, _) => views[view] = both.open(),
                (27, _) => {
                    if let Some((view, question)) = asked.pop() {
                        views[view].answer(question, Answer::Refuse);
                    }
                }
                (28..30, _) => {
                    for event in views[view].hear() {
                        match event {
                            Event::Question { question, .. } => asked.push((view, question)),
                            Event::Offered { offer, .. } => both.app.refuse(offer),
                            _ => {}
                        }
                    }
                }
                (30..35, _) => both.engine_reads(),
                _ => assert_eq!(both.app_reads(), Ok(()), "seed {seed}, step {step}"),
            }
        }
        assert!(both.engine.line.ended().is_none(), "seed {seed}");
    }
    assert!(says > 10_000 && waits > 100 && reloads > 400, "{says} said, {waits} not, {reloads} reloads: too few to say anything");
}

/// A question that nobody here can put is refused, and counts like any other thing that happened: the
/// engine takes the oldest off its count, so one that was not heard must stay on it.
#[test]
fn a_question_unknown_here_is_counted_in_its_turn() {
    let mut both = Both::new();
    let view = both.open();
    both.engine_reads();
    let page = page_of(&both, &view).unwrap();
    let takes = |message: ToApp| both.app.0.take(1, message, vec![], &mut Room::default()).unwrap();
    let heard = || {
        let mut counts: Vec<u32> = vec![];
        while let Some((message, _)) = both.engine.line.try_next(&mut Vec::new()).unwrap() {
            match message {
                ToEngine::Heard { count, .. } => counts.push(count),
                ToEngine::Answer { answer, .. } => assert!(answer == Answer::Refuse),
                _ => {}
            }
        }
        counts
    };
    takes(ToApp::Question { page, question: 1, asks: Asks::Unknown });
    assert_eq!(heard(), [1], "nothing would make the app listen");
    takes(ToApp::Visit { page, address: "a:1".into() });
    takes(ToApp::Question { page, question: 2, asks: Asks::Unknown });
    assert!(heard().is_empty(), "the visit is not heard yet");
    assert!(view.hear().len() >= 2);
    assert_eq!(heard(), [2]);
}

/// An offered page may close before anybody took it.
#[test]
fn an_offer_goes_with_its_page() {
    let mut both = Both::new();
    let view = both.open();
    both.engine_reads();
    let opener = page_of(&both, &view).unwrap();
    assert!(both.offers(opener, "a:b".into()));
    both.closes(both.offered);
    both.app_reads().unwrap();
    assert!(both.app.0.lock().run.as_ref().unwrap().offers.is_empty(), "they would grow without an end");
    let offer = view.hear().iter().find_map(|e| if let Event::Offered { offer, .. } = e { Some(*offer) } else { None }).unwrap();
    let surface = Noted::new(&both.app);
    assert!(both.app.take(offer, surface.clone(), Arc::new(|| {})).is_none());
    assert!(surface.said().is_empty(), "whoever has that surface keeps it");
}

/// A closes after B starts a download, opens C and closes itself, all before A's handler returns.
/// Taking B later delivers its events once. Refusing it releases everything the app cannot hear.
#[test]
fn a_download_and_child_wait_for_their_closed_page() {
    for (first, take) in [(true, true), (false, true), (true, false)] {
        let mut both = Both::new();
        let profile = Profile::parse("personal").unwrap();
        let a = both.app.open(Arc::new(Nothing), ViewOptions { profile: profile.clone(), ..ViewOptions::default() }, Arc::new(|| {}));
        both.engine_reads();
        assert!(both.offers(1, "a:b".into()));
        let request = ToApp::Download { page: 2, download: 1, address: "a:file".into(), name: "name".into() };
        if first {
            assert!(both.engine.say(request.clone(), vec![]));
        }
        assert!(both.offers(2, "a:c".into()));
        if !first {
            assert!(both.engine.say(request, vec![]));
        }
        both.closes(2);
        both.app_reads().unwrap();
        let id = a.hear().into_iter().find_map(|e| if let Event::Offered { offer, .. } = e { Some(offer) } else { None }).unwrap();
        a.close();
        if !take {
            both.app.refuse(id);
            both.engine_reads();
            assert!(both.done.contains(&ToEngine::Cancel { download: 1 }));
            assert!(both.on_offer.is_empty());
            assert!(both.app.0.lock().run.as_ref().unwrap().idle.is_some());
            continue;
        }
        let b = both.app.take(id, Arc::new(Nothing), Arc::new(|| {})).unwrap();
        assert!(b.state().unwrap().standing == Standing::Closed);
        let events = b.hear();
        assert_eq!(events.len(), 3);
        let Event::Download { download, .. } = events[usize::from(!first)] else { panic!("missing download") };
        let Event::Offered { offer, .. } = events[usize::from(first)] else { panic!("missing child") };
        assert!(matches!(events[2], Event::Closed));
        assert!(b.hear().is_empty());
        b.close();
        b.close();
        let c = both.app.take(offer, Arc::new(Nothing), Arc::new(|| {})).unwrap();
        assert!(c.state().unwrap().standing == Standing::Live);
        assert_eq!(both.app.0.lock().views[&c.id].options.profile, profile);
        c.close();
        let (tx, rx) = mpsc::channel();
        let path = "/chosen".to_owned();
        both.app.save(download, path.clone(), move |saved| tx.send(saved).unwrap());
        both.engine_reads();
        assert!(both.done.contains(&ToEngine::Save { download: 1, path }));
        assert!(both.app.0.lock().run.as_ref().unwrap().idle.is_none());
        if !first {
            // Answer the save and any earlier heartbeat, then let the engine fall silent.
            both.app_reads().unwrap();
            both.engine_reads();
            both.app_reads().unwrap();
            assert!(both.app.0.lock().run.as_ref().unwrap().asked.is_none());
            both.app.cancel(download);
            assert!(both.app.0.lock().run.as_ref().unwrap().asked.is_some(), "cancel asks for life even without a page");
            both.engine_reads();
            assert!(both.done.contains(&ToEngine::Cancel { download: 1 }));
        }
        let result = ToApp::Downloaded { download: 1, saved: first };
        assert!(both.engine.say(result.clone(), vec![]));
        both.app_reads().unwrap();
        assert_eq!(rx.try_recv().unwrap(), first);
        assert!(both.app.0.lock().run.as_ref().unwrap().idle.is_some());
        assert!(both.engine.say(result, vec![]));
        assert!(both.app_reads().is_err(), "a second result");
        assert!(rx.try_recv().is_err());
    }
}

#[test]
fn a_stopped_engine_fails_its_download_and_a_new_one_ignores_a_late_cancel() {
    let mut both = Both::new();
    let mut last = None;
    for _ in 0..2 {
        let a = both.open();
        both.engine_reads();
        assert!(both.engine.say(ToApp::Download { page: 1, download: 1, address: "a:file".into(), name: "name".into() }, vec![]));
        both.app_reads().unwrap();
        let id = a.hear().into_iter().find_map(|e| if let Event::Download { download, .. } = e { Some(download) } else { None }).unwrap();
        let (tx, rx) = mpsc::channel();
        both.app.save(id, "/chosen".into(), move |saved| tx.send(saved).unwrap());
        if let Some(previous) = last {
            assert_ne!(id, previous);
            both.app.cancel(previous);
            both.engine_reads();
            assert!(!both.done.contains(&ToEngine::Cancel { download: 1 }));
        }
        both.stops();
        assert!(!rx.try_recv().unwrap());
        last = Some(id);
        both.starts();
    }
}

/// What the app takes for a page's address: an address bar shows it.
#[test]
fn an_address_never_outlives_its_page() {
    let mut both = Both::new();
    let view = both.app.open(Arc::new(Nothing), ViewOptions { url: "https://asked.example/".into(), ..ViewOptions::default() }, Arc::new(|| {}));
    both.engine_reads();
    let page = page_of(&both, &view).unwrap();
    let says = |address: Option<&str>| {
        let state = ToApp::State { page, life: Life::Live, address: address.map(String::from), title: String::new(), loading: false, can_back: false, can_forward: false, ended: None, shows_error: false };
        both.app.0.take(1, state, vec![], &mut Room::default())
    };
    let shown = || view.state().unwrap().address;
    says(None).unwrap();
    assert_eq!(shown(), "https://asked.example/", "it has shown nothing yet");
    says(Some("https://a.example/")).unwrap();
    says(Some("")).unwrap();
    assert_eq!(shown(), "", "nobody can say it, and it is not the one before");
    assert!(says(None).is_err());
}

/// The failure and the state that says it is shown are two messages: in either order, and none of an old
/// failure is shown over a document.
#[test]
fn a_failure_is_shown_only_while_the_engine_says_that_it_is() {
    let mut both = Both::new();
    let view = both.open();
    both.engine_reads();
    let page = page_of(&both, &view).unwrap();
    let take = |message: ToApp| both.app.0.take(1, message, vec![], &mut Room::default()).unwrap();
    let state = |shows_error| take(ToApp::State { page, life: Life::Live, address: Some("a:".into()), title: String::new(), loading: false, can_back: false, can_forward: false, ended: None, shows_error });
    let fails = |at: &str| take(ToApp::LoadFailed { page, address: at.into(), reason: "no".into() });
    let shown = || view.state().unwrap().error.map(|e| e.address);
    state(false);
    fails("b:");
    assert_eq!(shown(), None, "not shown yet");
    state(true);
    assert_eq!(shown().as_deref(), Some("b:"));
    state(true);
    assert_eq!(shown().as_deref(), Some("b:"));
    // The newest one, over the same page of the engine's.
    fails("c:");
    assert_eq!(shown().as_deref(), Some("c:"));
    state(false);
    assert_eq!(shown(), None);
    fails("late:");
    assert_eq!(shown(), None);
    // The state first: its failure comes after.
    state(true);
    fails("d:");
    assert_eq!(shown().as_deref(), Some("d:"));
}

/// Both sides count a text the same way, and nothing that is too long goes without a word.
#[test]
fn what_is_too_long_is_said_or_comes_in_parts() {
    let quotes = |n: usize| "\"".repeat(n);
    // No program: were one started, this would have a page that stopped for another reason.
    let app = Engine::new(PathBuf::from("/nothing/here"), Box::new(|| None));
    let view = app.open(Arc::new(Nothing), ViewOptions { url: quotes(ADDRESS / 2 + 1), ..ViewOptions::default() }, Arc::new(|| {}));
    assert!(view.hear().contains(&Event::LoadFailed { address: String::new(), reason: TOO_LONG.into() }));
    assert!(view.state().unwrap().standing == Standing::Stopped);
    assert!(app.0.lock().runs == 0, "an engine without a page, which nobody would end");

    let mut both = Both::new();
    let view = both.open();
    both.engine_reads();
    view.go(&quotes(ADDRESS / 2 + 1));
    assert!(view.hear().contains(&Event::LoadFailed { address: String::new(), reason: TOO_LONG.into() }));
    assert_eq!(view.state().unwrap().error.unwrap().reason, TOO_LONG, "and the page says so");
    assert!(!view.script(&quotes(ADDRESS / 2 + 1)) && view.script(&quotes(ADDRESS / 2)));
    let client = Client { id: view.id, shared: both.app.0.clone() };
    let long = "é\"".repeat(TYPED);
    both.engine_reads();
    client.input(Input::Commit { text: long.clone() });
    both.engine_reads();
    let part = |to: usize| Part { from: 0, to, is_chosen: false };
    client.input(Input::Compose { text: long.clone(), cursor: usize::MAX, parts: [vec![part(TYPED * 2), part(0)], vec![part(1); LIST + 1]].concat() });
    client.input(Input::Commit { text: String::new() });
    both.engine_reads();
    let (mut typed, mut parts, mut composed) = (String::new(), 0, String::new());
    for message in both.done.drain(..) {
        match message {
            ToEngine::Input { input: Input::Commit { text }, .. } => (typed, parts) = (typed + &text, parts + 1),
            ToEngine::Input { input: Input::Compose { text, cursor, parts }, .. } => {
                assert!(cursor == text.chars().count() && parts == vec![part(1); LIST]);
                composed = text;
            }
            _ => {}
        }
    }
    assert!(typed == long && parts == 5, "{parts} parts");
    assert!(long.starts_with(&composed) && composed.len() > TYPED / 2);
}

/// A page whose view draws on a surface that writes down what it is told to copy, and the engine asked about it.
struct Copies {
    both: Both,
    surface: Arc<Noted>,
    view: View,
    page: u32,
}

impl Copies {
    fn new() -> Copies {
        let mut both = Both::new();
        let surface = Noted::new(&both.app);
        let view = both.app.open(surface.clone(), ViewOptions::default(), Arc::new(|| {}));
        both.engine_reads();
        let page = page_of(&both, &view).unwrap();
        surface.said();
        Copies { both, surface, view, page }
    }

    /// What the person does, and what the engine was asked for it.
    fn person(&mut self, edit: Edit) -> Vec<Editing> {
        let client = self.view.place().client.clone();
        client.edit(edit);
        self.asked()
    }

    fn asked(&mut self) -> Vec<Editing> {
        self.both.engine_reads();
        self.both.done.drain(..).filter_map(|m| if let ToEngine::Edit { edit, .. } = m { Some(edit) } else { None }).collect()
    }

    /// The person's copy, and the ticket that the engine got for it.
    fn copy(&mut self) -> u64 {
        let [Editing::Copy { ticket }] = self.person(Edit::Copy)[..] else { panic!("no copy was asked") };
        ticket
    }

    /// The engine says it, whether anyone asked or not. What the surface was told to copy.
    fn answer(&mut self, page: u32, ticket: u64, text: &str, more: bool) -> Vec<String> {
        assert!(self.both.engine.say(ToApp::Copied { page, ticket, text: text.into(), more, too_long: false }, vec![]));
        self.both.app_reads().unwrap();
        self.copied()
    }

    fn copied(&self) -> Vec<String> {
        self.surface.said().into_iter().filter(|s| s.contains(" copy ")).collect()
    }
}

/// Nothing of a page gets to the clipboard but as the one answer to the person's own copy.
#[test]
fn a_page_gives_one_answer_to_one_press() {
    let mut c = Copies::new();
    let page = c.page;
    for ticket in 0..200 {
        assert!(c.answer(page, ticket, "unasked", false).is_empty(), "nobody asked: {ticket}");
    }
    let ticket = c.copy();
    assert!(c.answer(page, ticket + 1, "another ticket", false).is_empty());
    let other = c.both.open();
    c.both.engine_reads();
    let of_other = page_of(&c.both, &other).unwrap();
    assert!(c.answer(of_other, ticket, "another page", false).is_empty());
    assert!(c.answer(page, ticket, "one ", true).is_empty());
    assert_eq!(c.answer(page, ticket, "answer", false), ["1 copy one answer"]);
    assert!(c.answer(page, ticket, "a second", false).is_empty());
    let older = c.copy();
    let newer = c.copy();
    assert!(c.answer(page, older, "an older press", false).is_empty());
    assert_eq!(c.answer(page, newer, "the newer", false), ["1 copy the newer"]);
    let ticket = c.copy();
    c.both.app.0.lock().run.as_mut().unwrap().copying.as_mut().unwrap().until = Instant::now() - Duration::from_millis(1);
    assert!(c.answer(page, ticket, "too late", false).is_empty());
    let ticket = c.copy();
    assert!(c.answer(page, ticket, "", false).is_empty(), "nothing is selected: the clipboard stays");
    let ticket = c.copy();
    c.view.close();
    assert!(c.answer(page, ticket, "of a page that is closed", false).is_empty());
}

#[test]
fn a_password_gives_nothing() {
    let mut c = Copies::new();
    let page = c.page;
    let caret = |c: &mut Copies, is_secret| {
        assert!(c.both.engine.say(ToApp::Caret { page: c.page, place: Some([0.0; 4]), is_secret }, vec![]));
        c.both.app_reads().unwrap();
    };
    let before = c.copy();
    caret(&mut c, true);
    assert!(c.answer(page, before, "it moved into a password's field", false).is_empty());
    assert!(c.person(Edit::Copy).is_empty() && c.person(Edit::Cut).is_empty());
    assert!(c.answer(page, before, "secret", false).is_empty());
    caret(&mut c, false);
    let ticket = c.copy();
    assert_eq!(c.answer(page, ticket, "open", false), ["1 copy open"]);
}

/// A cut takes its text from the page only once the clipboard has it.
#[test]
fn a_cut_removes_what_the_clipboard_took_and_nothing_else() {
    let mut c = Copies::new();
    let page = c.page;
    for (text, is_removed) in [("yes", true), ("not taken", false), ("", false)] {
        let [Editing::Cut { ticket }] = c.person(Edit::Cut)[..] else { panic!() };
        c.answer(page, ticket, text, false);
        let want = if is_removed { vec![Editing::Delete { ticket }] } else { vec![] };
        assert_eq!(c.asked(), want, "{text:?}");
    }
    let ticket = c.copy();
    c.answer(page, ticket, "a copy", false);
    assert!(c.asked().is_empty(), "a copy removes nothing");
    assert_eq!(c.person(Edit::SelectAll), [Editing::SelectAll]);
    assert_eq!(c.person(Edit::Undo), [Editing::Undo]);
    assert_eq!(c.person(Edit::Redo), [Editing::Redo]);
}

/// Looks until it is so. Nothing sends by itself here: what waits at an end goes as that end reads.
fn until(what: &str, mut is_so: impl FnMut() -> bool) {
    let by = Instant::now() + Duration::from_secs(20);
    while !is_so() {
        assert!(Instant::now() < by, "it did not come: {what}");
        std::thread::sleep(Duration::from_millis(1));
    }
}

/// What is too long is not copied, not cut and not pasted: never a part of it.
#[test]
fn more_than_the_most_goes_neither_way() {
    let mut c = Copies::new();
    let page = c.page;
    for (length, is_taken) in [(CLIPPED, true), (CLIPPED + 1, false)] {
        let ticket = c.copy();
        c.both.engine.copied(page, ticket, &"a".repeat(length));
        let mut copied = Vec::new();
        if is_taken {
            until("the answer", || {
                c.both.engine_reads();
                c.both.app_reads().unwrap();
                copied = c.copied();
                !copied.is_empty()
            });
        } else {
            // Its one message, which says that it is too long.
            std::thread::sleep(Duration::from_millis(100));
            c.both.app_reads().unwrap();
            copied = c.copied();
        }
        assert_eq!(copied.first().map(|s| s.len() - "1 copy ".len()), is_taken.then_some(length));
    }
    let client = c.view.place().client.clone();
    let pasted = |c: &mut Copies| {
        c.both.engine_reads();
        c.both.done.drain(..).filter_map(|m| if let ToEngine::Input { input: Input::Commit { text }, .. } = m { Some(text) } else { None }).collect::<String>()
    };
    // A line break is two bytes on the line, so these fill its parts the worst.
    let most = "\n".repeat(CLIPPED / 2);
    client.paste(&most);
    let mut got = String::new();
    until("the paste", || {
        c.both.app_reads().unwrap();
        got += &pasted(&mut c);
        got.len() >= most.len()
    });
    assert!(got == most);
    client.paste(&(most + "a"));
    assert!(pasted(&mut c).is_empty());
    // An engine that sends more parts than that is no engine of ours.
    let ticket = c.copy();
    let part = "a".repeat(TYPED);
    for _ in 0..=CLIPPED / TYPED {
        assert!(c.both.engine.say(ToApp::Copied { page, ticket, text: part.clone(), more: true, too_long: false }, vec![]));
    }
    let mut end = Ok(());
    until("the end of the line", || {
        c.both.engine_reads();
        end = c.both.app_reads();
        end.is_err()
    });
    assert_eq!(end, Err(End::Broken("more than can be copied")));
    assert!(c.copied().is_empty());
}

/// An answer may come at any moment, also when the minder has just seen that there is none.
#[test]
fn an_engine_and_its_pages_fall_silent_in_one_go() {
    let mut both = Both::new();
    let view = both.open();
    both.engine_reads();
    let (shared, looked, id) = (both.app.0.clone(), both.app.0.clone(), view.id);
    let ((go, goes), (tell, told)) = (mpsc::channel(), mpsc::channel());
    let looks = std::thread::spawn(move || {
        // From before it falls silent until it has.
        while goes.recv().is_ok() {
            loop {
                let s = looked.lock();
                let is_silent = s.views[&id].state.standing == Standing::Silent;
                assert_eq!(s.run.as_ref().unwrap().is_silent, is_silent, "the engine, and its page");
                if is_silent {
                    break;
                }
            }
            tell.send(()).unwrap();
        }
    });
    for _ in 0..3000 {
        go.send(()).unwrap();
        drop(shared.fall_silent(shared.lock()));
        told.recv().expect("in one go");
        view.back();
        both.engine_reads();
        both.app_reads().unwrap();
        assert!(view.state().unwrap().standing == Standing::Live);
    }
    drop(go);
    looks.join().unwrap();
}

/// The next engine uses the same page and question numbers. Nothing still on its way from the old one counts.
#[test]
fn an_old_answer_cannot_wake_a_new_engine() {
    let mut both = Both::new();
    let view = both.open();
    let shared = both.app.0.clone();
    let old = shared.lock().runs;
    let page = page_of(&both, &view).unwrap();
    both.stops();
    both.starts();
    view.reload();
    assert_eq!(page_of(&both, &view), Some(page));
    drop(shared.fall_silent(shared.lock()));
    for late in [ToApp::Here { mark: 1 }, ToApp::Closed { page }] {
        shared.take(old, late, vec![], &mut Room::default()).unwrap();
    }
    assert!(view.state().unwrap().standing == Standing::Silent);
    both.engine_reads();
    both.app_reads().unwrap();
    assert!(view.state().unwrap().standing == Standing::Live);
    assert!(shared.lock().run.as_ref().unwrap().asked.is_none());
}

/// An app whose engine's program is not there. It counts the starts that got as far as asking for a folder.
fn counting() -> (Engine, Arc<AtomicU32>) {
    let starts: Arc<AtomicU32> = Arc::default();
    let count = starts.clone();
    let keeps = move || {
        count.fetch_add(1, SeqCst);
        None
    };
    (Engine::new(PathBuf::from("/nothing/here"), Box::new(keeps)), starts)
}

/// A program that ends only when `go` is dropped, as the one before.
fn slow_to_end(app: &Engine) -> (mpsc::Sender<()>, Arc<AtomicBool>) {
    let (go, waits) = mpsc::channel::<()>();
    let has_ended: Arc<AtomicBool> = Arc::default();
    let ended = has_ended.clone();
    let (tell, is_up) = mpsc::channel();
    app.0.lock().before = Some(std::thread::spawn(move || {
        // A thread's first memory takes up far more room for a moment, and a check counts what is left.
        std::hint::black_box(vec![0u8]);
        tell.send(()).unwrap();
        waits.recv().ok();
        ended.store(true, SeqCst);
    }));
    is_up.recv().unwrap();
    (go, has_ended)
}

fn minder_ends(app: &Engine) {
    let minder = app.0.lock().before.take().expect("the thread of the newest program");
    minder.join().unwrap();
}

#[test]
fn a_start_that_nobody_waits_for_any_more_starts_nothing() {
    for is_quit in [true, false] {
        let (app, starts) = counting();
        let (go, _) = slow_to_end(&app);
        let _view = app.open(Arc::new(Nothing), ViewOptions::default(), Arc::new(|| {}));
        if is_quit {
            app.quit();
        } else {
            app.0.with(|s, after| app.0.stop(s, End::Closed, after));
        }
        drop(go);
        minder_ends(&app);
        assert_eq!(starts.load(SeqCst), 0, "quit: {is_quit}");
    }
}

/// The same when it takes a while to have a folder.
#[test]
fn a_start_that_waited_for_its_folder_in_vain_starts_nothing() {
    let (asked, was_asked) = mpsc::channel();
    let (go, waits) = mpsc::channel::<()>();
    let waits = Mutex::new(waits);
    let keeps = move || {
        asked.send(()).ok();
        waits.lock().unwrap().recv().ok();
        None
    };
    let app = Engine::new(PathBuf::from("/nothing/here"), Box::new(keeps));
    let _view = app.open(Arc::new(Nothing), ViewOptions::default(), Arc::new(|| {}));
    was_asked.recv().unwrap();
    let line = app.0.lock().run.as_ref().unwrap().line.clone();
    app.quit();
    drop(go);
    minder_ends(&app);
    assert_eq!(line.ended(), Some(End::Closed), "it looked for its program");
}

#[test]
fn the_apps_variables_are_read_once() {
    alone("engine::tests::an_app_that_writes_its_variables");
}

/// In a process of its own, where no other thread reads one meanwhile.
#[test]
#[ignore = "started by the_apps_variables_are_read_once"]
fn an_app_that_writes_its_variables() {
    let app = Engine::new(PathBuf::from("/nothing/here"), Box::new(|| None));
    // SAFETY: this process runs this one test.
    unsafe { std::env::set_var("TMPDIR", "/nothing/here") };
    let (go, _) = slow_to_end(&app);
    let _view = app.open(Arc::new(Nothing), ViewOptions::default(), Arc::new(|| {}));
    let line = app.0.lock().run.as_ref().unwrap().line.clone();
    drop(go);
    minder_ends(&app);
    assert_eq!(line.ended(), Some(End::Broken("its program does not start")), "it had a folder");
}

/// Where the files go is asked at each start, as a folder that was good may be somebody else's by now.
/// Nobody waits for that.
#[test]
fn each_start_asks_for_its_folder_and_holds_up_nobody() {
    let (asked, was_asked) = mpsc::channel();
    let (go, waits) = mpsc::channel::<()>();
    let waits = Mutex::new(waits);
    let keeps = move || {
        asked.send(()).ok();
        waits.lock().unwrap().recv_timeout(Duration::from_secs(20)).ok();
        None
    };
    let app = Engine::new(PathBuf::from("/nothing/here"), Box::new(keeps));
    let (tell, news) = mpsc::channel();
    let view = app.open(Arc::new(Nothing), ViewOptions::default(), Arc::new(move || _ = tell.send(())));
    for n in 1..=3 {
        was_asked.recv_timeout(Duration::from_secs(10)).unwrap_or_else(|_| panic!("start {n}"));
        let start = Instant::now();
        assert!(view.state().unwrap().standing == Standing::Live);
        assert!(start.elapsed() < Duration::from_secs(10), "it waited for a folder");
        go.send(()).unwrap();
        while view.state().unwrap().standing != Standing::Stopped {
            view.hear();
            news.recv_timeout(Duration::from_secs(20)).expect("it stops");
        }
        view.reload();
    }
    go.send(()).unwrap();
}

/// A thread that cannot be made: no program is started by half, and the next start waits for the one
/// before, as both use the same folder.
#[test]
fn a_start_without_its_threads_changes_nothing() {
    alone("engine::tests::an_app_without_threads");
}

/// In a process of its own, as it takes the room for threads from all of it.
#[test]
#[ignore = "started by a_start_without_its_threads_changes_nothing"]
fn an_app_without_threads() {
    // Bytes that the process may still take. A thread takes 2 MiB.
    let room = |more: Option<u64>| {
        let pages: u64 = std::fs::read_to_string("/proc/self/statm").unwrap().split(' ').next().unwrap().parse().unwrap();
        // SAFETY: a question, and then a limit of this process, in a value that lives through both calls.
        unsafe {
            let mut limit: libc::rlimit = std::mem::zeroed();
            assert_eq!(libc::getrlimit(libc::RLIMIT_AS, &raw mut limit), 0);
            limit.rlim_cur = more.map_or(limit.rlim_max, |m| pages * libc::sysconf(libc::_SC_PAGESIZE) as u64 + m);
            assert_eq!(libc::setrlimit(libc::RLIMIT_AS, &raw const limit), 0);
        }
    };
    let (app, starts) = counting();
    let (go, has_ended) = slow_to_end(&app);
    // None, and only the one that minds the program.
    for more in [1 << 20, 3 << 20] {
        let before = app.0.lock().before.as_ref().unwrap().thread().id();
        room(Some(more));
        let view = app.open(Arc::new(Nothing), ViewOptions::default(), Arc::new(|| {}));
        room(None);
        assert!(view.state().unwrap().standing == Standing::Stopped && app.0.lock().run.is_none());
        let is_the_same = app.0.lock().before.as_ref().expect("the one before").thread().id() == before;
        assert_eq!(is_the_same, more == 1 << 20, "threads that were made");
    }
    drop(go);
    minder_ends(&app);
    assert!(has_ended.load(SeqCst), "the one before is waited for");
    assert_eq!(starts.load(SeqCst), 0);
}

/// Each engine that broke a rule may leave something that takes its time to close.
#[test]
fn no_engine_is_started_while_too_much_is_held_up() {
    alone("engine::tests::an_app_with_closings_held_up");
}

/// In a process of its own, as they are counted for all of it.
#[test]
#[ignore = "started by no_engine_is_started_while_too_much_is_held_up"]
fn an_app_with_closings_held_up() {
    /// Is closed when it is told, or nobody is left to tell.
    struct Held(mpsc::Receiver<()>);
    impl Drop for Held {
        fn drop(&mut self) {
            self.0.recv().ok();
        }
    }
    let within = |is_so: &dyn Fn() -> bool| {
        let since = Instant::now();
        while !is_so() {
            assert!(since.elapsed() < Duration::from_secs(20));
            std::thread::yield_now();
        }
    };
    let (app, starts) = counting();
    let mut ends: Vec<_> = (0..4)
        .map(|_| {
            let (end, held) = mpsc::channel();
            let_go(Held(held));
            end
        })
        .collect();
    within(&is_held_up);
    let view = app.open(Arc::new(Nothing), ViewOptions::default(), Arc::new(|| {}));
    assert!(view.state().unwrap().standing == Standing::Stopped && app.0.lock().run.is_none(), "at once");
    ends.pop();
    within(&|| !is_held_up());
    view.reload();
    minder_ends(&app);
    assert_eq!(starts.load(SeqCst), 1, "with one less it is");
}

/// One that was killed, and that the system does not give back: somebody traces it, and does not look.
#[test]
fn a_program_that_does_not_end_holds_nobody_up() {
    let mut c = Command::new(std::env::current_exe().unwrap());
    c.args(["--ignored", "--exact", "engine::tests::a_program_that_is_traced", "--nocapture"]).process_group(0);
    let mut program = c.stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    let (traces, said) = (program.stdin.take(), program.stdout.take().unwrap());
    assert!(BufReader::new(said).lines().map_while(Result::ok).any(|l| l.contains("traced: 0")));
    let ((tell, told), pid) = (mpsc::channel(), program.id() as libc::pid_t);
    std::thread::spawn(move || {
        crate::program::end(pid);
        tell.send(()).ok();
    });
    assert_eq!(told.recv_timeout(GRACE / 2), Err(mpsc::RecvTimeoutError::Timeout), "it is not given back");
    assert_eq!(told.recv_timeout(GRACE), Ok(()), "and not waited for");
    drop(traces);
    program.wait().ok();
}

#[test]
#[ignore = "started by a_program_that_does_not_end_holds_nobody_up"]
fn a_program_that_is_traced() {
    // SAFETY: system calls, and in the new process nothing else: it traces this one until its standard input
    // ends.
    unsafe {
        libc::prctl(libc::PR_SET_PTRACER, libc::PR_SET_PTRACER_ANY, 0, 0, 0);
        if libc::fork() == 0 {
            libc::setsid();
            let traces = libc::ptrace(libc::PTRACE_SEIZE, libc::getppid(), 0, 0);
            let said = if traces == 0 { c"\ntraced: 0\n" } else { c"\ntraced: no\n" };
            libc::write(1, said.as_ptr().cast(), said.count_bytes());
            libc::read(0, [0u8; 1].as_mut_ptr().cast(), 1);
            libc::_exit(0);
        }
    }
    std::thread::sleep(Duration::from_secs(60));
}

/// Notes whether nobody held the engine's state when it went.
struct Goes(Arc<Shared>, Arc<AtomicBool>);

impl Drop for Goes {
    fn drop(&mut self) {
        self.1.store(self.0.state.try_lock().is_ok(), SeqCst);
    }
}

/// What an app gives along may own anything, also something that calls back here when it goes.
#[test]
fn what_an_app_gave_along_goes_with_nothing_held() {
    let both = Both::new();
    let was_free: Arc<AtomicBool> = Arc::default();
    let goes = Goes(both.app.0.clone(), was_free.clone());
    let wake = Arc::new(move || _ = &goes);
    drop(both.app.open(Arc::new(Nothing), ViewOptions::default(), wake));
    assert!(was_free.load(SeqCst));
}

/// A surface that is laid out anew just after it was asked for its size.
struct Grows(Mutex<Option<Arc<dyn SurfaceClient>>>);

impl SurfaceHost for Grows {
    fn attach(self: Arc<Self>, client: Arc<dyn SurfaceClient>) -> Arc<dyn SurfaceHold> {
        *self.0.lock().unwrap() = Some(client);
        Arc::new(Nothing)
    }
    fn size(&self) -> Option<SurfaceSize> {
        let size = |width: f32| SurfaceSize { width, height: 10.0, scale: 1.0 };
        let client = self.0.lock().unwrap().take();
        let is_first = client.is_some();
        client.into_iter().for_each(|c| c.resized(size(20.0)));
        Some(size(if is_first { 10.0 } else { 20.0 }))
    }
    fn leave(&self, _client: &dyn SurfaceClient) {}
}

#[test]
fn a_view_has_the_newest_size_of_its_surface() {
    let both = Both::new();
    let view = both.app.open(Arc::new(Grows(Mutex::default())), ViewOptions::default(), Arc::new(|| {}));
    assert_eq!(both.app.0.lock().views[&view.id].size.width, 20.0);
}

#[test]
fn a_pages_end_is_written_once_for_each_stop_that_the_app_sees() {
    let mut both = Both::new();
    let view = both.open();
    both.engine_reads();
    let page = page_of(&both, &view).unwrap();
    let says = |life, ended| {
        let state = ToApp::State { page, life, address: None, title: String::new(), loading: false, can_back: false, can_forward: false, ended, shows_error: false };
        let mut after = After::default();
        let mut s = both.app.0.lock();
        let number = s.runs;
        s.take(&both.app.0, number, state, &mut after).unwrap();
        after.error
    };
    let killed = Some(Ended { cause: Cause::Killed, code: 9 });
    assert_eq!(says(Life::Crashed, killed).as_deref(), Some("a web page's process ended: killed, code 9"));
    assert_eq!(says(Life::Crashed, killed), None, "the same stop");
    assert_eq!(says(Life::Live, killed), None);
    assert_eq!(says(Life::Crashed, None), None, "an engine from before");
}

#[test]
fn an_engine_fills_no_journal() {
    let (mut journal, start) = (Journal::default(), Instant::now());
    let mut says = |after| journal.line(Ended { cause: Cause::Crashed, code: 11 }, start + Duration::from_secs(after));
    for n in 0..ENDED_LINES {
        assert_eq!(says(0).as_deref(), Some("a web page's process ended: crashed, code 11"), "{n}");
    }
    assert!(says(1).unwrap().starts_with("more web pages' processes ended"));
    assert_eq!((says(2), says(59)), (None, None));
    assert!(says(60).unwrap().ends_with("crashed, code 11"), "a new minute");
}

#[test]
fn pages_have_shared_textures_on_a_card_and_none_in_software() {
    let second = Duration::from_secs(1);
    let ask = |says: Painter| drawn_in_software(move || says, || true, second);
    assert!(!ask(Painter::Card), "a computer with a card is as before");
    assert!(ask(Painter::Software));
    // No backend says, so nothing changes and nothing waits.
    assert!(!ask(Painter::Unsaid));
    // The word comes a moment later.
    let asked = std::cell::Cell::new(0);
    let later = || {
        asked.set(asked.get() + 1);
        if asked.get() < 3 { Painter::NotYet } else { Painter::Card }
    };
    assert!(!drawn_in_software(later, || true, second));
    // It never comes.
    let from = Instant::now();
    assert!(drawn_in_software(|| Painter::NotYet, || true, Duration::from_millis(50)));
    assert!(from.elapsed() >= Duration::from_millis(50));
    // Nobody waits for the engine any more.
    let from = Instant::now();
    drawn_in_software(|| Painter::NotYet, || false, second);
    assert!(from.elapsed() < second);
}

#[test]
fn an_engine_that_someone_ended_is_not_started_once_more() {
    // As `waitpid` says them: a signal in the low bits, an exit code in the next.
    let exit = |code: i32| Some(code << 8);
    for signal in [libc::SIGKILL, libc::SIGTERM, libc::SIGINT, libc::SIGHUP] {
        assert!(is_by_force(Some(signal)), "{signal}");
    }
    assert!(is_by_force(None));
    for status in [Some(libc::SIGABRT), Some(libc::SIGTRAP), Some(libc::SIGSEGV), exit(0), exit(1)] {
        assert!(!is_by_force(status), "{status:?}");
    }
}

/// A page that no view shows is told so, once, also the one that a new engine makes for it. It loses what only
/// a shown page has: the keyboard, its list, cursor and caret.
#[test]
fn a_hidden_page_is_told_so_and_has_no_keyboard() {
    let mut both = Both::new();
    let surface = Noted::new(&both.app);
    let view = both.app.open(surface.clone(), ViewOptions::default(), Arc::new(|| {}));
    both.engine_reads();
    let page = page_of(&both, &view).unwrap();
    let client = surface.client.lock().unwrap().clone().unwrap();
    client.input(Input::Focus { on: true });
    both.engine_reads();
    both.done.clear();
    surface.said();
    view.show(false);
    view.show(false);
    both.engine_reads();
    assert!(both.done == [ToEngine::Input { page, input: Input::Focus { on: false } }, ToEngine::Show { page, on: false }]);
    assert_eq!(surface.said(), ["1 no popup", "1 no cursor", "1 no caret"]);
    both.done.clear();
    both.stops();
    both.starts();
    view.reload();
    both.engine_reads();
    let page = page_of(&both, &view).unwrap();
    assert!(both.done == [ToEngine::Show { page, on: false }], "told again, and no keyboard");
    both.done.clear();
    view.show(true);
    both.engine_reads();
    assert!(both.done == [ToEngine::Show { page, on: true }]);
}

/// What was on its way to a page stops when the page shows another document or is shown to nobody, and not when
/// it only rewrites its address.
#[test]
fn a_surface_is_told_when_its_page_moves_on() {
    let mut both = Both::new();
    let surface = Noted::new(&both.app);
    let view = both.app.open(surface.clone(), ViewOptions::default(), Arc::new(|| {}));
    both.engine_reads();
    let page = page_of(&both, &view).unwrap();
    let moved = || surface.moves.swap(0, SeqCst);
    moved();
    view.go("a:");
    assert_eq!(moved(), 1, "asked by the app");
    view.back();
    assert_eq!(moved(), 1, "back");
    view.stop();
    assert_eq!(moved(), 0);
    let says = |both: &Both, address: &str, loading| {
        let state = ToApp::State { page, life: Life::Live, address: Some(address.into()), title: String::new(), loading, can_back: false, can_forward: false, ended: None, shows_error: false };
        both.engine.line.send(state, vec![]).unwrap();
        both.app_reads().unwrap();
    };
    says(&both, "b:", true);
    assert_eq!(moved(), 1, "another document");
    says(&both, "b:", false);
    says(&both, "b:#further", false);
    assert_eq!(moved(), 0, "the same one");
    view.show(false);
    assert_eq!(moved(), 1, "hidden");
}

/// Where the system's momentum begins and ends are new values of the line: an engine is given them only when
/// its hello said that it takes them. No movement is lost to one that did not.
#[test]
fn only_an_engine_that_takes_the_ends_of_momentum_is_given_them() {
    use WheelPhase::{Momentum, MomentumBegan, MomentumEnded};
    for (can, given) in [
        (vec![], vec![(Momentum, -20.0), (Momentum, -10.0)]),
        (vec![crate::serve::MOMENTUM_ENDS.to_string()], vec![(MomentumBegan, -20.0), (Momentum, -10.0), (MomentumEnded, 0.0)]),
    ] {
        let mut both = Both::new();
        both.stops();
        both.starts_as(can);
        let surface = Noted::new(&both.app);
        let _view = both.app.open(surface.clone(), ViewOptions::default(), Arc::new(|| {}));
        both.engine_reads();
        let client = surface.client.lock().unwrap().clone().unwrap();
        both.done.clear();
        let mut heard = vec![];
        for (phase, dy) in [(MomentumBegan, -20.0), (Momentum, -10.0), (MomentumEnded, 0.0)] {
            client.input(Input::Wheel { x: 1.0, y: 1.0, dx: 0.0, dy, precise: true, phase, mods: Mods::default() });
            // Read one at a time: what waits on the line may be joined.
            both.engine_reads();
            heard.extend(both.done.drain(..).filter_map(|m| if let ToEngine::Input { input: Input::Wheel { dy, phase, .. }, .. } = m { Some((phase, dy)) } else { None }));
        }
        assert_eq!(heard, given);
    }
}

/// A view that wants to know of strokes, on a page that the engine has, and its surface's side of it.
fn watched(both: &mut Both) -> (View, Arc<Client>, u32) {
    let view = both.open();
    view.set_free_strokes(true);
    both.engine_reads();
    let page = page_of(both, &view).unwrap();
    assert!(both.done.drain(..).any(|m| m == ToEngine::Watch { page }));
    let client = view.place().client.clone();
    (view, client, page)
}

const MOVEMENT: Input = Input::Wheel { x: 4.0, y: 5.0, dx: 6.0, dy: 0.0, precise: true, phase: WheelPhase::Moved, mods: Mods { shift: false, ctrl: false, alt: false, meta: false } };

/// The drawing thread asks, and meanwhile the engine says what `says` makes of the question's number.
fn strokes(both: &mut Both, client: &Arc<Client>, wait: Duration, says: impl FnOnce(&mut Both, u32)) -> bool {
    both.app.0.lock().stroke_wait = Some(wait);
    let asks = client.clone();
    let asked = std::thread::spawn(move || asks.is_free_stroke(MOVEMENT));
    let stroke = loop {
        both.engine_reads();
        if let Some(stroke) = both.done.drain(..).find_map(|m| if let ToEngine::Stroke { stroke, .. } = m { Some(stroke) } else { None }) {
            break stroke;
        }
        std::thread::yield_now();
    };
    says(both, stroke);
    both.app_reads().unwrap();
    asked.join().unwrap()
}

#[test]
fn a_stroke_is_answered_once_by_its_own_page() {
    let mut both = Both::new();
    let (_view, client, page) = watched(&mut both);
    let (_other, _, other) = watched(&mut both);
    let long = Duration::from_secs(20);
    let short = Duration::from_millis(300);
    let says = |page: u32, stroke: u32, free: bool| move |both: &mut Both, of: u32| assert!(both.engine.say(ToApp::Stroke { page, stroke: of + stroke, free }, vec![]));
    // A page that was late is not waited for until it has answered: it does here.
    let catches_up = |both: &mut Both| _ = strokes(both, &client, short, says(page, 0, true));
    assert!(strokes(&mut both, &client, long, says(page, 0, true)));
    assert!(!strokes(&mut both, &client, long, says(page, 0, false)));
    assert!(!strokes(&mut both, &client, short, says(page, 1, true)), "an answer to another stroke");
    catches_up(&mut both);
    assert!(!strokes(&mut both, &client, short, says(other, 0, true)), "another page's answer");
    catches_up(&mut both);
    assert!(!strokes(&mut both, &client, short, |_, _| {}), "no answer");
    catches_up(&mut both);
    assert!(
        !strokes(&mut both, &client, long, move |both, stroke| {
            for free in [false, true, true] {
                assert!(both.engine.say(ToApp::Stroke { page, stroke, free }, vec![]));
            }
        }),
        "the first answer counts"
    );
    // Late, and nobody asked: neither is kept for the next one.
    let mut late = 0;
    assert!(!strokes(&mut both, &client, Duration::from_millis(1), |_, stroke| late = stroke));
    for stroke in [late, late + 1, late + 2] {
        assert!(both.engine.say(ToApp::Stroke { page, stroke, free: true }, vec![]));
    }
    both.app_reads().unwrap();
    assert!(!strokes(&mut both, &client, short, |_, _| {}), "one that nobody waited for");
    // A flood changes nothing, and ends nothing.
    for n in 0..5000 {
        assert!(both.engine.say(ToApp::Stroke { page, stroke: n, free: true }, vec![]));
        both.app_reads().unwrap();
    }
    assert!(strokes(&mut both, &client, long, says(page, 0, true)), "and it still answers");
}

#[test]
fn a_view_that_did_not_ask_waits_for_nothing() {
    let mut both = Both::new();
    let view = both.open();
    both.engine_reads();
    let page = page_of(&both, &view).unwrap();
    let client = view.place().client.clone();
    both.app.0.lock().stroke_wait = Some(Duration::from_secs(20));
    let from = Instant::now();
    assert!(!client.takes_free_strokes() && !client.is_free_stroke(MOVEMENT));
    assert!(from.elapsed() < Duration::from_secs(5));
    both.engine_reads();
    assert!(both.done.drain(..).eq([ToEngine::Input { page, input: MOVEMENT }]), "the page is given it as any wheel");
    view.set_free_strokes(true);
    assert!(client.takes_free_strokes());
    both.engine_reads();
    assert!(both.done.drain(..).eq([ToEngine::Watch { page }]));
    view.set_free_strokes(false);
    assert!(!client.takes_free_strokes());
}

/// The next engine is told to watch the page too.
#[test]
fn a_page_that_comes_back_is_watched_again() {
    let mut both = Both::new();
    let (view, _, _) = watched(&mut both);
    both.stops();
    both.starts();
    view.reload();
    both.engine_reads();
    let page = page_of(&both, &view).unwrap();
    assert!(both.done.drain(..).any(|m| m == ToEngine::Watch { page }));
}

/// An engine that says pictures of the pointer as fast as it likes. The app takes the first, then the newest
/// once the time between two is over, which the thread that minds the program sees to. The check holds that
/// time, so that how long its own threads stand still changes nothing.
#[test]
fn an_app_takes_a_pages_pictures_no_faster_than_it_allows() {
    // A program that says nothing and is over at once: the thread that minds it goes on until its run is gone.
    let mut both = Both::with_program(PathBuf::from("/bin/true"));
    let surface = Noted::new(&both.app);
    let view = both.app.open(surface.clone(), ViewOptions { url: "a:1".into(), ..ViewOptions::default() }, Arc::new(|| {}));
    both.engine_reads();
    let page = page_of(&both, &view).unwrap();
    surface.said();
    let app = both.app.0.clone();
    let mut time = Instant::now();
    *app.clock.lock().unwrap() = Some(time);
    let mut pass = || {
        time += PICTURE_EVERY;
        *app.clock.lock().unwrap() = Some(time);
    };
    let waits = || app.lock().views.values().any(|slot| slot.cursor_pace.deadline().is_some());
    let say = |shade: u8| {
        for part in cursor_parts(page, &CursorPicture::new(1, 1, [0, 0], 1.0, vec![shade; 4]).unwrap()) {
            assert!(both.engine.say(part, vec![]));
        }
        both.app_reads().unwrap();
    };
    say(1);
    say(2);
    say(3);
    assert_eq!(surface.said(), ["1 picture 1"]);
    let (number, line) = app.lock().run.as_ref().map(|run| (run.number, run.line.clone())).unwrap();
    let (_way, theirs) = way().unwrap();
    let minder = {
        let app = app.clone();
        std::thread::spawn(move || app.mind(number, &line, theirs, None))
    };
    std::thread::sleep(PICTURE_EVERY * 3);
    assert_eq!(surface.said(), [""; 0], "its time has not come");
    pass();
    let mut said = vec![];
    until("the one that waited", || {
        said.extend(surface.said());
        !said.is_empty()
    });
    assert_eq!(said, ["1 picture 3"], "the newest, and never the one before it");
    // One that waits is dropped by a cursor of ours that comes after it.
    say(4);
    assert!(waits() && surface.said().is_empty(), "it waits");
    assert!(both.engine.say(ToApp::Cursor { page, cursor: Cursor::Text }, vec![]));
    both.app_reads().unwrap();
    assert!(!waits());
    pass();
    std::thread::sleep(PICTURE_EVERY * 3);
    assert_eq!(surface.said(), ["1 cursor"], "and it never comes");
    app.lock().run = None;
    app.minder.notify_all();
    minder.join().unwrap();
}

/// A view on a page whose surface notes what it is told, and the engine's word of a picture of the pointer.
fn pointed() -> (Both, Arc<Noted>, View, u32) {
    let mut both = Both::new();
    let surface = Noted::new(&both.app);
    let view = both.app.open(surface.clone(), ViewOptions { url: "a:1".into(), ..ViewOptions::default() }, Arc::new(|| {}));
    both.engine_reads();
    let page = page_of(&both, &view).unwrap();
    surface.said();
    (both, surface, view, page)
}

fn says_picture(both: &Both, page: u32, shade: u8) {
    for part in cursor_parts(page, &CursorPicture::new(1, 1, [0, 0], 1.0, vec![shade; 4]).unwrap()) {
        assert!(both.engine.say(part, vec![]));
    }
    both.app_reads().unwrap();
}

/// A page that shows another document, or none, keeps no picture of the pointer: neither shown nor waiting.
#[test]
fn a_page_that_moves_on_or_stops_keeps_no_picture_of_the_pointer() {
    let (both, surface, view, page) = pointed();
    let app = both.app.0.clone();
    let mut time = Instant::now();
    *app.clock.lock().unwrap() = Some(time);
    let mut pass = || {
        time += PICTURE_EVERY;
        *app.clock.lock().unwrap() = Some(time);
    };
    let waits = || app.lock().views.values().any(|slot| slot.cursor_pace.deadline().is_some());
    let says = |life, address: Option<&str>| {
        let state = ToApp::State { page, life, address: address.map(String::from), title: String::new(), loading: address.is_some(), can_back: false, can_forward: false, ended: None, shows_error: false };
        assert!(both.engine.say(state, vec![]));
        both.app_reads().unwrap();
    };
    says_picture(&both, page, 1);
    says_picture(&both, page, 2);
    assert!(waits() && surface.said() == ["1 picture 1"]);
    // Another document, by the page's own doing.
    says(Life::Live, Some("b:"));
    assert_eq!(surface.said(), ["1 no cursor"]);
    assert!(!waits());
    // By the app's.
    pass();
    says_picture(&both, page, 3);
    says_picture(&both, page, 4);
    assert!(waits() && surface.said() == ["1 picture 3"]);
    // Whoever clears the pointer waits for whoever is telling of it.
    let telling = app.pointer.lock().unwrap();
    std::thread::scope(|scope| {
        scope.spawn(|| view.back());
        std::thread::sleep(PICTURE_EVERY);
        assert_eq!(surface.said(), [""; 0], "not in the middle of another's word");
        drop(telling);
    });
    assert_eq!(surface.said(), ["1 no cursor"]);
    assert!(!waits());
    // A page that stopped: none is taken of what it still says.
    says(Life::Crashed, Some("b:"));
    assert_eq!(surface.said(), ["1 no popup", "1 no cursor", "1 no caret"]);
    pass();
    says_picture(&both, page, 5);
    assert!(surface.said().is_empty() && !waits());
}

/// A picture that was taken for a surface before its pointer was cleared does not come after.
#[test]
fn a_surface_that_is_cleared_gets_no_picture_that_was_on_its_way() {
    let (both, surface, view, page) = pointed();
    let app = both.app.0.clone();
    let picture = CursorPicture::new(1, 1, [0, 0], 1.0, vec![7; 4]).unwrap();
    let (number, newest, hold) = {
        let s = app.lock();
        let slot = s.views.values().next().unwrap();
        (s.run.as_ref().unwrap().number, slot.pointer_number, slot.hold.clone().unwrap())
    };
    let telling = app.pointer.lock().unwrap();
    std::thread::scope(|scope| {
        scope.spawn(|| view.show(false));
        std::thread::sleep(PICTURE_EVERY);
        assert_eq!(surface.said(), [""; 0], "cleared only once the other word is told");
        drop(telling);
    });
    assert_eq!(surface.said(), ["1 no popup", "1 no cursor", "1 no caret"]);
    view.show(true);
    let telling = app.pointer.lock().unwrap();
    app.give_picture(number, page, &*hold, &picture, newest);
    drop(telling);
    assert_eq!(surface.said(), [""; 0]);
}

/// What an engine says of a page's list, cursor, caret and picture.
fn draws(both: &mut Both, page: u32) {
    assert!(both.engine.say(ToApp::Popup { page, place: Some([1.0, 2.0, 3.0, 4.0]) }, vec![]));
    assert!(both.engine.say(ToApp::Cursor { page, cursor: Cursor::Text }, vec![]));
    assert!(both.engine.say(ToApp::Caret { page, place: Some([1.0, 2.0, 3.0, 4.0]), is_secret: false }, vec![]));
    picture(both, page, Layer::Main, 1);
}

fn picture(both: &Both, page: u32, layer: Layer, picture: u64) {
    // SAFETY: a new block of memory, taken over at once.
    let file = unsafe { OwnedFd::from_raw_fd(libc::memfd_create(c"small".as_ptr(), libc::MFD_CLOEXEC)) };
    File::from(file.try_clone().unwrap()).set_len(4).unwrap();
    assert!(both.engine.say(ToApp::Picture(Picture { page, layer, picture, width: 1, height: 1, pixels: Pixels::Memory { stride: 4 } }), vec![file]));
}

#[test]
fn only_a_main_picture_given_to_the_surface_is_the_first() {
    let mut both = Both::new();
    let surface = Noted::new(&both.app);
    let seen = surface.clone();
    let view = both.app.open(surface.clone(), ViewOptions::default(), Arc::new(move || seen.note(1, "wake")));
    both.engine_reads();
    let page = page_of(&both, &view).unwrap();
    view.hear();
    surface.said();
    for (number, layer) in [(1, Layer::Popup), (2, Layer::Main), (3, Layer::Main)] {
        picture(&both, page, layer, number);
        both.app_reads().unwrap();
        let events = view.hear();
        if number == 2 {
            assert_eq!(surface.said(), ["1 present", "1 wake"]);
            assert!(matches!(events.front(), Some(Event::FirstPicture { .. })) && events.len() == 1);
        } else {
            assert_eq!(surface.said(), ["1 present"]);
            assert!(events.is_empty());
        }
        both.engine_reads();
    }
}

#[test]
fn what_was_on_its_way_does_not_reach_a_hidden_page() {
    let mut both = Both::new();
    let surface = Noted::new(&both.app);
    let view = both.app.open(surface.clone(), ViewOptions::default(), Arc::new(|| {}));
    both.engine_reads();
    let page = page_of(&both, &view).unwrap();
    view.show(false);
    both.engine_reads();
    surface.said();
    both.done.clear();
    draws(&mut both, page);
    both.app_reads().unwrap();
    assert_eq!(surface.said(), [""; 0]);
    both.engine_reads();
    assert!(both.done.contains(&ToEngine::PictureDone { page, picture: 1 }), "the picture is given back");
}

#[test]
fn a_page_that_is_hidden_while_it_is_told_is_cleared_again() {
    let mut both = Both::new();
    let surface = Noted::new(&both.app);
    let view = Arc::new(both.app.open(surface.clone(), ViewOptions::default(), Arc::new(|| {})));
    both.engine_reads();
    let page = page_of(&both, &view).unwrap();
    surface.said();
    let hidden = view.clone();
    *surface.at_popup.lock().unwrap() = Some(Box::new(move || hidden.show(false)));
    assert!(both.engine.say(ToApp::Popup { page, place: Some([1.0, 2.0, 3.0, 4.0]) }, vec![]));
    both.app_reads().unwrap();
    let said = surface.said();
    assert_eq!(said[said.len() - 3..], ["1 no popup", "1 no cursor", "1 no caret"], "{said:?}");
}

#[test]
fn a_page_that_did_not_answer_in_time_is_not_waited_for_again() {
    let mut both = Both::new();
    let (_view, client, page) = watched(&mut both);
    let (long, short) = (Duration::from_secs(20), Duration::from_millis(200));
    let says = move |both: &mut Both, stroke: u32| assert!(both.engine.say(ToApp::Stroke { page, stroke, free: true }, vec![]));
    assert!(!strokes(&mut both, &client, short, |_, _| {}));
    both.app.0.lock().stroke_wait = Some(long);
    let from = Instant::now();
    assert!(!client.is_free_stroke(MOVEMENT) && !client.is_free_stroke(MOVEMENT));
    assert!(from.elapsed() < Duration::from_secs(5), "waited again");
    // The engine is asked about each still, and an answer, however late, ends that.
    both.engine_reads();
    let asked: Vec<u32> = both.done.drain(..).filter_map(|m| if let ToEngine::Stroke { stroke, .. } = m { Some(stroke) } else { None }).collect();
    says(&mut both, *asked.last().unwrap());
    both.app_reads().unwrap();
    assert!(strokes(&mut both, &client, long, says), "it is waited for again");
    // And so does a new document.
    assert!(!strokes(&mut both, &client, short, |_, _| {}));
    let next = ToApp::State { page, life: Life::Live, address: Some("new:".into()), title: String::new(), loading: true, can_back: false, can_forward: false, ended: None, shows_error: false };
    assert!(both.engine.say(next, vec![]));
    both.app_reads().unwrap();
    assert!(strokes(&mut both, &client, long, says), "a new document");
}

#[test]
fn an_answer_after_the_deadline_is_not_used() {
    let mut both = Both::new();
    let (view, client, _) = watched(&mut both);
    both.app.0.lock().stroke_wait = Some(Duration::from_millis(300));
    let asked = std::thread::spawn(move || client.is_free_stroke(MOVEMENT));
    let stroke = loop {
        both.engine_reads();
        if let Some(stroke) = both.done.drain(..).find_map(|m| if let ToEngine::Stroke { stroke, .. } = m { Some(stroke) } else { None }) {
            break stroke;
        }
        std::thread::yield_now();
    };
    {
        // Held over the deadline, with the answer put there meanwhile.
        let mut s = both.app.0.lock();
        std::thread::sleep(Duration::from_millis(600));
        s.views.get_mut(&view.id).unwrap().asked = Some((stroke, Some(true)));
    }
    assert!(!asked.join().unwrap());
}

#[test]
fn a_stroke_that_is_waited_for_is_let_go_with_its_page() {
    for ends in ["closed", "gone", "stopped"] {
        let mut both = Both::new();
        let (view, client, page) = watched(&mut both);
        both.app.0.lock().stroke_wait = Some(Duration::from_secs(20));
        let asked = std::thread::spawn(move || client.is_free_stroke(MOVEMENT));
        loop {
            both.engine_reads();
            if both.done.drain(..).any(|m| matches!(m, ToEngine::Stroke { .. })) {
                break;
            }
            std::thread::yield_now();
        }
        let from = Instant::now();
        match ends {
            "closed" => view.close(),
            "gone" => {
                assert!(both.engine.say(ToApp::Closed { page }, vec![]));
                both.app_reads().unwrap();
            }
            _ => both.stops(),
        }
        assert!(!asked.join().unwrap());
        assert!(from.elapsed() < Duration::from_secs(5), "{ends}: it waited on");
    }
}

/// What steers a loader, a shell or the helper that shuts pages in never goes to the engine's program.
#[test]
fn nothing_that_steers_a_helper_goes_along() {
    for name in PASSED_ON {
        assert!(!name.starts_with("ZYPAK_") && !name.starts_with("CHROME_") && !["LD_PRELOAD", "LD_AUDIT", "IFS"].contains(&name), "{name}");
    }
}
