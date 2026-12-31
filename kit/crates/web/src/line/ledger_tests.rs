use super::super::message::tests::Chance;
use super::super::message::{Asks, Life, Want};
use super::super::{Picture, Pixels};
use super::*;
use Verdict::{Leave, Take};

fn greeted() -> Ledger {
    let mut l = Ledger::default();
    assert_eq!(l.take(&ToApp::Hello { number: NUMBER, can: vec![] }), Ok(Take));
    l
}

fn state(page: u32) -> ToApp {
    ToApp::State { page, life: Life::Live, address: Some(String::new()), title: String::new(), loading: false, can_back: false, can_forward: false, ended: None, shows_error: false }
}

fn picture(page: u32, layer: Layer, picture: u64) -> ToApp {
    ToApp::Picture(Picture { page, layer, picture, width: 1, height: 1, pixels: Pixels::Memory { stride: 4 } })
}

fn question(page: u32, question: u64) -> ToApp {
    ToApp::Question { page, question, asks: Asks::Permission { wants: vec![Want::Camera], origin: String::new(), top: String::new() } }
}

fn offer(opener: u32, page: u32) -> ToApp {
    ToApp::Offered { page, opener, address: String::new(), from_press: true }
}

fn visit(page: u32) -> ToApp {
    ToApp::Visit { page, address: String::new() }
}

fn download(page: u32, download: u64) -> ToApp {
    ToApp::Download { page, download, address: String::new(), name: String::new() }
}

#[test]
fn the_hello_comes_first_and_once() {
    // The framework asks for its first page before the program has said anything.
    let mut l = Ledger::default();
    let page = l.open().unwrap();
    assert_eq!(l.take(&state(page)), Err(End::Broken("a message before the hello")));
    assert_eq!(Ledger::default().take(&ToApp::Hello { number: NUMBER + 1, can: vec![] }), Err(End::OtherNumber(NUMBER + 1)));
    assert!(greeted().take(&ToApp::Hello { number: NUMBER, can: vec![] }).is_err());
}

#[test]
fn a_page_is_spoken_of_from_its_opening_to_its_closed() {
    let mut l = greeted();
    assert!(l.take(&state(1)).is_err(), "before it was asked for");
    let mut l2 = greeted();
    let page = l2.open().unwrap();
    assert_eq!(l2.take(&state(page)), Ok(Take));
    assert!(l2.close(page));
    assert!(!l2.close(page), "the engine is told once");
    assert_eq!(l2.pages(), 0);
    assert_eq!(l2.take(&state(page)), Ok(Leave), "sent before the engine knew");
    assert_eq!(l2.take(&picture(page, Layer::Main, 1)), Ok(Leave));
    assert_eq!(l2.take(&visit(page)), Ok(Take), "it did happen");
    assert_eq!(l2.take(&ToApp::Closed { page }), Ok(Take));
    assert!(l2.take(&ToApp::Closed { page }).is_err(), "its last word came");
    let mut l3 = greeted();
    let page = l3.open().unwrap();
    assert_eq!(l3.take(&ToApp::Closed { page }), Ok(Take), "it may close by itself");
    assert!(!l3.close(page), "and then there is nothing left to close");
    assert!(l3.take(&state(page)).is_err());
    assert_ne!(l3.open(), Some(page), "no number is used twice");
}

/// The order of the browser's tabs (web-view-component.md, 2.3): A opens B, which visits, downloads,
/// opens C and closes itself before anyone took it.
#[test]
fn an_offer_is_told_after_it_was_taken() {
    let mut l = greeted();
    let a = l.open().unwrap();
    let (b, c) = (2, 4);
    assert_eq!(l.take(&offer(a, b)), Ok(Take));
    assert_eq!(l.take(&state(b)), Ok(Take), "how it is now, so that its taker knows it closed");
    let mut held = greeted();
    let opener = held.open().unwrap();
    assert_eq!(held.take(&offer(opener, b)), Ok(Take));
    assert_eq!(held.take(&download(b, 1)), Ok(Take));
    assert_eq!(held.take(&offer(b, c)), Ok(Take));
    assert_eq!(held.take(&ToApp::Closed { page: b }), Ok(Take));
    assert!(held.adopt(c));
    assert!(l.adopt(b));
    assert!(!l.adopt(b), "an offer is answered once");
    for m in [visit(b), download(b, 1), offer(b, c), ToApp::Closed { page: b }] {
        assert_eq!(l.take(&m), Ok(Take));
    }
    assert!(l.adopt(c), "its opener is gone, the offer stands");
    assert_eq!(l.take(&visit(c)), Ok(Take));
    // What an engine must not do with a page that nobody has taken.
    for (what, m) in [("visit", visit(6)), ("picture", picture(6, Layer::Main, 1)), ("question", question(6, 1))] {
        let mut l = greeted();
        let a = l.open().unwrap();
        assert_eq!(l.take(&offer(a, 6)), Ok(Take));
        assert!(l.take(&m).is_err(), "{what}");
    }
    let mut l2 = greeted();
    let opener = l2.open().unwrap();
    assert_eq!(l2.take(&offer(opener, 6)), Ok(Take));
    assert_eq!(l2.take(&ToApp::Closed { page: 6 }), Ok(Take), "it may close before anybody took it");
    assert!(!l2.adopt(6), "and is on offer no more");
    for (what, page) in [("one of ours", 7), ("used before", 4), ("lower", 2), ("none", 0)] {
        assert!(l.take(&offer(a, page)).is_err(), "{what}");
    }
    assert!(l.close(a));
    assert_eq!(l.take(&offer(a, 10)), Ok(Take), "sent before the engine knew that its opener closes");
    assert!(l.close(10), "refused");
    assert!(!l.adopt(10));
}

#[test]
fn a_picture_is_ours_until_we_say_done() {
    let mut l = greeted();
    let page = l.open().unwrap();
    for n in 1..=LENT as u64 {
        assert_eq!(l.take(&picture(page, Layer::Main, n)), Ok(Take));
    }
    assert_eq!(l.take(&picture(page, Layer::Popup, 10)), Ok(Take), "the page's own list has room of its own");
    assert!(l.done(page, 1), "late or not, it is said");
    assert!(!l.done(page, 1), "and once");
    assert!(!l.done(page, 99), "never lent");
    assert_eq!(l.take(&picture(page, Layer::Main, 11)), Ok(Take));
    assert!(l.take(&picture(page, Layer::Main, 12)).is_err(), "a fourth while three are ours");
    let mut l = greeted();
    let page = l.open().unwrap();
    assert_eq!(l.take(&picture(page, Layer::Main, 5)), Ok(Take));
    assert!(l.take(&picture(page, Layer::Main, 5)).is_err(), "the same number again");
    let mut l = greeted();
    let page = l.open().unwrap();
    assert_eq!(l.take(&picture(page, Layer::Main, 1)), Ok(Take));
    l.close(page);
    assert!(!l.done(page, 1), "a closed page has them all back");
}

#[test]
fn an_answer_belongs_to_a_question() {
    let mut l = greeted();
    let page = l.open().unwrap();
    assert!(!l.answer(1));
    assert_eq!(l.take(&question(page, 1)), Ok(Take));
    assert!(l.answer(1));
    assert!(!l.answer(1), "once");
    assert!(l.take(&question(page, 1)).is_err(), "no number is used twice");
    let mut l = greeted();
    let page = l.open().unwrap();
    assert_eq!(l.take(&question(page, 1)), Ok(Take));
    l.close(page);
    assert!(!l.answer(1), "nobody asks any more");
    assert_eq!(l.take(&question(page, 2)), Ok(Leave));
    assert!(!l.answer(2));
    let mut l = greeted();
    let page = l.open().unwrap();
    for n in 1..=QUESTIONS as u64 {
        assert_eq!(l.take(&question(page, n)), Ok(Take));
    }
    let other = l.open().unwrap();
    assert_eq!(l.take(&question(other, 100)), Ok(Take), "each page has its own");
    assert!(l.take(&question(page, 101)).is_err(), "too many");
    // The other way round: the framework asks.
    let mut l = greeted();
    assert!(l.take(&ToApp::Here { mark: 1 }).is_err(), "nobody asked");
    let mut l = greeted();
    let mark = l.ask().unwrap();
    assert_eq!(l.ask(), None, "one at a time");
    assert_eq!(l.take(&ToApp::Here { mark }), Ok(Take));
    let next = l.ask().unwrap();
    assert!(l.take(&ToApp::Here { mark }).is_err() && next != mark, "an old answer to a new question");
}

#[test]
fn there_is_an_end_to_pages_and_offers() {
    let mut l = greeted();
    let a = l.open().unwrap();
    for n in 1..=OFFERS as u32 {
        assert_eq!(l.take(&offer(a, n * 2)), Ok(Take));
    }
    let b = l.open().unwrap();
    assert_eq!(l.take(&offer(b, 998)), Ok(Take), "each page has its own");
    assert!(l.take(&offer(a, 1000)).is_err());
    let mut l = greeted();
    for _ in 0..PAGES {
        assert!(l.open().is_some());
    }
    assert_eq!(l.open(), None);
    // Those that pages opened at the same time still come, a few of each.
    for n in 0..PAGES as u32 {
        assert_eq!(l.take(&offer(n * 2 + 1, n * 2 + 2)), Ok(Take));
    }
    assert!(l.take(&offer(1, 5000)).is_err());
}

/// Messages of every kind with any numbers, and the framework's own calls between them. After a
/// broken rule the line is over, so each round starts anew.
#[test]
fn no_order_of_messages_goes_past_a_limit() {
    let mut chance = Chance(0x1056);
    let (mut taken, mut ended) = (0, 0);
    for _ in 0..4000 {
        let mut l = greeted();
        l.open();
        for _ in 0..200 {
            let page = chance.below(12) as u32;
            // Mostly a number that is new, so that the rounds go on.
            let n = if chance.below(20) == 0 { chance.next() % 4 } else { l.download.max(l.question).max(l.pages.values().map(|p| p.newest).max().unwrap_or(0)) + 1 };
            match chance.below(8) {
                0 => _ = l.open(),
                1 => _ = l.adopt(page),
                2 if chance.below(4) == 0 => _ = l.close(page),
                3 => _ = l.done(page, n.saturating_sub(1)),
                4 => _ = l.answer(n.saturating_sub(1)),
                _ => {}
            }
            let layer = if chance.below(4) == 0 { Layer::Popup } else { Layer::Main };
            let known: Vec<u32> = l.pages.keys().copied().collect();
            let page = if known.is_empty() || chance.below(40) == 0 { page } else { known[chance.below(known.len())] };
            let m = match chance.below(9) {
                0 => state(page),
                1 => picture(page, layer, n),
                2 => question(page, n),
                3 => offer(page, l.offered + 2),
                4 => visit(page),
                5 => download(page, n),
                6 if chance.below(4) == 0 => ToApp::Closed { page },
                7 if chance.below(9) == 0 => ToApp::Here { mark: n },
                _ => ToApp::Unknown,
            };
            let verdict = l.take(&m);
            assert!(l.pages.keys().all(|page| l.questions.values().filter(|p| *p == page).count() <= QUESTIONS));
            assert!(l.questions.values().all(|p| l.pages.contains_key(p)), "a question of a page that is gone");
            for p in l.pages.values() {
                assert!([Layer::Main, Layer::Popup].iter().all(|on| p.lent.iter().filter(|(l, _)| l == on).count() <= LENT));
                assert!(p.stage == Stage::Open || p.lent.is_empty(), "pictures of a page that is not open");
            }
            match verdict {
                Ok(_) => taken += 1,
                Err(_) => {
                    ended += 1;
                    break;
                }
            }
        }
    }
    assert!(taken > 20_000 && ended > 1000, "the rounds tried little: {taken} taken, {ended} ended");
}
