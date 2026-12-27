//! Both sides in one process, with nothing between them but the line: so a check says itself in which
//! order things come. What needs a program is in tests/engine.rs.
#![cfg(target_os = "linux")]

use std::collections::BTreeSet;

use kit_core::surface::{Cursor, Lent};

use super::*;
use crate::line::message::Want;
use crate::line::message::tests::Chance;
use crate::serve::{Served, UNHEARD as SAID};

/// A surface that shows nothing.
struct Nothing;

impl SurfaceHost for Nothing {
    fn present(&self, _layer: Layer, _frame: Frame<'_>, _lent: Option<Lent>) {}
    fn popup(&self, _rect: Option<[f32; 4]>) {}
    fn cursor(&self, _cursor: Cursor) {}
    fn focus_next(&self, _forward: bool) {}
    fn caret(&self, _rect: Option<[f32; 4]>) {}
    fn attach(&self, _client: Option<Arc<dyn SurfaceClient>>) {}
    fn size(&self) -> Option<SurfaceSize> {
        None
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
        let app = Engine::new(PathBuf::new(), None);
        let mut both = Both { app, engine: Served::new(Line::new(pair().unwrap().0).unwrap()), pages: BTreeSet::new(), on_offer: BTreeSet::new(), questions: 0, offered: 0, done: vec![] };
        both.starts();
        both
    }

    /// A new engine, with numbers that begin again.
    fn starts(&mut self) {
        let (ours, theirs) = pair().unwrap();
        self.engine = Served::new(Line::new(theirs).unwrap());
        (self.pages, self.on_offer, self.questions, self.offered) = (BTreeSet::new(), BTreeSet::new(), 0, 0);
        let mut s = self.app.0.lock();
        s.runs += 1;
        s.run = Some(Run::new(s.runs, Arc::new(Line::new(ours).unwrap())));
        drop(s);
        self.engine.line.send(ToApp::Hello { number: NUMBER, can: vec![] }, vec![]).unwrap();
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
            self.app.0.take(number, message, files, &mut Vec::new())?;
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
                ToEngine::Close { page } => _ = self.closes(page),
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
    for seed in 1..=40u64 {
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
    assert!(says > 20_000 && waits > 1000 && reloads > 1000, "{says} said, {waits} not, {reloads} reloads: too few to say anything");
}

/// A question that nobody here can put is refused, and counts like any other thing that happened: the
/// engine takes the oldest off its count, so one that was not heard must stay on it.
#[test]
fn a_question_unknown_here_is_counted_in_its_turn() {
    let mut both = Both::new();
    let view = both.open();
    both.engine_reads();
    let page = page_of(&both, &view).unwrap();
    let takes = |message: ToApp| both.app.0.take(1, message, vec![], &mut Vec::new()).unwrap();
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
    let offer = view.hear().iter().find_map(|e| if let Event::Offered { offer, .. } = e { Some(*offer) } else { None }).unwrap();
    assert!(both.app.take(offer, Arc::new(Nothing), Arc::new(|| {})).is_none());
}

/// What the app takes for a page's address: an address bar shows it.
#[test]
fn an_address_never_outlives_its_page() {
    let mut both = Both::new();
    let view = both.app.open(Arc::new(Nothing), ViewOptions { url: "https://asked.example/".into(), ..ViewOptions::default() }, Arc::new(|| {}));
    both.engine_reads();
    let page = page_of(&both, &view).unwrap();
    let says = |address: Option<&str>| {
        let state = ToApp::State { page, life: Life::Live, address: address.map(String::from), title: String::new(), loading: false, can_back: false, can_forward: false };
        both.app.0.take(1, state, vec![], &mut Vec::new())
    };
    let shown = || view.state().unwrap().address;
    says(None).unwrap();
    assert_eq!(shown(), "https://asked.example/", "it has shown nothing yet");
    says(Some("https://a.example/")).unwrap();
    says(Some("")).unwrap();
    assert_eq!(shown(), "", "nobody can say it, and it is not the one before");
    assert!(says(None).is_err());
}

/// Both sides count a text the same way, and nothing that is too long goes without a word.
#[test]
fn what_is_too_long_is_said_or_comes_in_parts() {
    let quotes = |n: usize| "\"".repeat(n);
    // No program: were one started, this would have a page that stopped for another reason.
    let app = Engine::new(PathBuf::from("/nothing/here"), None);
    let view = app.open(Arc::new(Nothing), ViewOptions { url: quotes(ADDRESS / 2 + 1), ..ViewOptions::default() }, Arc::new(|| {}));
    assert!(view.hear().contains(&Event::LoadFailed { address: String::new(), reason: TOO_LONG.into() }));
    assert!(view.state().unwrap().standing == Standing::Stopped);
    assert!(app.0.lock().runs == 0, "an engine without a page, which nobody would end");

    let mut both = Both::new();
    let view = both.open();
    both.engine_reads();
    view.go(&quotes(ADDRESS / 2 + 1));
    assert!(view.hear().contains(&Event::LoadFailed { address: String::new(), reason: TOO_LONG.into() }));
    assert!(!view.script(&quotes(ADDRESS / 2 + 1)) && view.script(&quotes(ADDRESS / 2)));
    let client = Client { id: view.id, shared: both.app.0.clone() };
    let long = "é\"".repeat(TYPED);
    both.engine_reads();
    client.input(Input::Commit { text: long.clone() });
    both.engine_reads();
    client.input(Input::Compose { text: long.clone(), cursor: usize::MAX });
    client.input(Input::Commit { text: String::new() });
    both.engine_reads();
    let (mut typed, mut parts, mut composed) = (String::new(), 0, String::new());
    for message in both.done.drain(..) {
        match message {
            ToEngine::Input { input: Input::Commit { text }, .. } => (typed, parts) = (typed + &text, parts + 1),
            ToEngine::Input { input: Input::Compose { text, cursor }, .. } => {
                assert_eq!(cursor, text.chars().count());
                composed = text;
            }
            _ => {}
        }
    }
    assert!(typed == long && parts == 5, "{parts} parts");
    assert!(long.starts_with(&composed) && composed.len() > TYPED / 2);
}
