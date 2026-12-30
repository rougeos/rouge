// SPDX-License-Identifier: GPL-3.0-only
//! Whom it asks when, and what the replies say together. The servers are words
//! here: each question gets what its server is said to do, and when.

use std::sync::Mutex;

use super::*;
use crate::round::{Clock, Tell, ask};

const CLOCK: Clock =
    Clock { beside: Duration::from_millis(200), held: Duration::from_millis(1100), second: Duration::from_millis(600), end: Duration::from_millis(1600) };
/// Well before the next step of the clock.
const SOON: Duration = Duration::from_millis(150);

/// After how many milliseconds a question is taken, and what comes when.
#[derive(Clone, Copy)]
struct Does(Option<u64>, Option<(u64, Reply)>);

const SILENT: Does = Does(None, None);
const RIGHT: Does = now(Reply::Right);
const WRONG: Does = now(Reply::Wrong);
const CAUGHT: Does = now(Reply::Caught);
const DATE: Does = now(Reply::WrongDate);
/// Takes the connection and says nothing.
const HOLDS: Does = Does(Some(0), None);

const fn now(reply: Reply) -> Does {
    Does(Some(0), Some((0, reply)))
}

fn address(i: usize) -> IpAddr {
    IpAddr::V4(Ipv4Addr::new(203, 0, 113, i as u8 + 1))
}

/// The answer with these servers (HTTPS, plain), how long it took, and what was
/// asked.
fn asks(servers: &[(Does, Does)]) -> (Answer, Duration, Vec<(usize, Way)>) {
    let there: Vec<_> = (0..servers.len()).map(address).collect();
    let asked = Mutex::new(Vec::new());
    let begun = Instant::now();
    let answer = ask(&there, &CLOCK, |whom, way, tell: Tell| {
        let i = there.iter().position(|a| *a == whom).unwrap();
        asked.lock().unwrap().push((i, way));
        let Does(taken, reply) = if way == Way::Https { servers[i].0 } else { servers[i].1 };
        thread::spawn(move || {
            let start = Instant::now();
            let sleep = |ms| thread::sleep(Duration::from_millis(ms).saturating_sub(start.elapsed()));
            if let Some(ms) = taken {
                sleep(ms);
                tell(Heard::Taken);
            }
            if let Some((ms, reply)) = reply {
                sleep(ms);
                tell(Heard::Is(reply));
            }
        });
        true
    });
    (answer, begun.elapsed(), asked.into_inner().unwrap())
}

fn sign_in(i: usize) -> Answer {
    Answer::SignIn(Some(address(i)))
}

#[test]
fn the_table() {
    let refused = Does(None, Some((0, Reply::Wrong)));
    for (row, https, plain, expected) in [
        ("HTTPS right", RIGHT, SILENT, Answer::Online),
        ("only the date wrong, plain right", DATE, RIGHT, Answer::Online),
        ("only the date wrong, plain caught", DATE, CAUGHT, sign_in(0)),
        ("only the date wrong, plain wrong", DATE, WRONG, Answer::Unknown),
        ("only the date wrong, plain silent", DATE, SILENT, Answer::Unknown),
        ("HTTPS wrong, plain caught", WRONG, CAUGHT, sign_in(0)),
        ("HTTPS wrong, plain right", WRONG, RIGHT, Answer::Unknown),
        ("HTTPS wrong, plain wrong", WRONG, WRONG, Answer::Unknown),
        ("HTTPS wrong, plain silent", WRONG, SILENT, Answer::Unknown),
        ("HTTPS refused, plain caught", refused, CAUGHT, sign_in(0)),
        ("HTTPS silent, plain caught", SILENT, CAUGHT, sign_in(0)),
        ("HTTPS silent, plain right", SILENT, RIGHT, Answer::Unknown),
        ("HTTPS silent, plain wrong", SILENT, WRONG, Answer::Unknown),
        ("both silent", SILENT, SILENT, Answer::NoInternet),
        ("both held", HOLDS, HOLDS, Answer::Unknown),
    ] {
        assert_eq!(asks(&[(https, plain)]).0, expected, "{row}");
    }
}

#[test]
fn a_right_answer_needs_no_plain_question() {
    let (answer, took, asked) = asks(&[(RIGHT, CAUGHT), (RIGHT, RIGHT)]);
    assert_eq!((answer, asked), (Answer::Online, vec![(0, Way::Https)]));
    assert!(took < SOON, "{took:?}");
    // Nor does a wrong one wait for its time.
    let (answer, took, _) = asks(&[(WRONG, CAUGHT)]);
    assert!(answer == sign_in(0) && took < SOON, "{answer:?} {took:?}");
}

/// A network with a sign-in page that drops HTTPS without a word: somebody
/// waits for the page.
#[test]
fn where_https_is_dropped_the_page_is_found_soon() {
    let (answer, took, asked) = asks(&[(SILENT, CAUGHT), (SILENT, CAUGHT)]);
    assert_eq!((answer, asked), (sign_in(0), vec![(0, Way::Https), (0, Way::Plain)]));
    assert!(took >= CLOCK.beside && took < CLOCK.beside + SOON, "{took:?}");
}

/// A slow line where plain pages are bent: a page would open by mistake.
#[test]
fn an_https_connection_that_has_come_about_is_waited_for() {
    let (answer, took, _) = asks(&[(Does(Some(100), Some((700, Reply::Right))), CAUGHT)]);
    assert!(answer == Answer::Online && took >= Duration::from_millis(700) && took < CLOCK.held, "{answer:?} {took:?}");
    // It says no: then at once.
    let (answer, took, _) = asks(&[(Does(Some(100), Some((700, Reply::Wrong))), CAUGHT)]);
    assert!(answer == sign_in(0) && took >= Duration::from_millis(700) && took < CLOCK.held, "{answer:?} {took:?}");
    // It says nothing: not for ever.
    let (answer, took, _) = asks(&[(HOLDS, CAUGHT)]);
    assert!(answer == sign_in(0) && took >= CLOCK.held && took < CLOCK.held + SOON, "{answer:?} {took:?}");
    // One that comes about later does not count.
    let (answer, took, _) = asks(&[(Does(Some(500), Some((700, Reply::Right))), CAUGHT)]);
    assert!(answer == sign_in(0) && took < CLOCK.beside + SOON, "{answer:?} {took:?}");
}

#[test]
fn silence_at_every_address_is_no_internet() {
    let silent = (SILENT, SILENT);
    let (answer, took, asked) = asks(&[silent, silent]);
    assert_eq!((answer, asked.len()), (Answer::NoInternet, 4));
    assert!(took >= CLOCK.end && took < CLOCK.end + SOON, "{took:?}");
    assert_eq!(asks(&[silent]).0, Answer::NoInternet);
    for (row, second, expected) in [
        ("right", (RIGHT, SILENT), Answer::Online),
        ("caught", (SILENT, CAUGHT), sign_in(1)),
        ("held", (HOLDS, SILENT), Answer::Unknown),
        ("plain alone", (SILENT, RIGHT), Answer::Unknown),
        ("refused", (Does(None, Some((0, Reply::Wrong))), SILENT), Answer::Unknown),
    ] {
        assert_eq!(asks(&[silent, second]).0, expected, "{row}");
    }
}

/// Such as one family that a firewall refuses.
#[test]
fn the_second_address_is_asked_after_a_first_that_says_nothing_of_use() {
    let date = (DATE, WRONG);
    for first in [(WRONG, WRONG), date] {
        let (answer, took, asked) = asks(&[first, (RIGHT, SILENT)]);
        assert!(answer == Answer::Online && asked.contains(&(1, Way::Https)) && took < CLOCK.second, "{answer:?} {asked:?} {took:?}");
        assert_eq!(asks(&[first, (WRONG, CAUGHT)]).0, sign_in(1));
    }
    // A first that was refused is not silent, whatever the second is.
    assert_eq!(asks(&[(WRONG, WRONG), (SILENT, SILENT)]).0, Answer::Unknown);
}

#[test]
fn nothing_is_asked_after_the_end() {
    let over = Clock { end: Duration::ZERO, ..CLOCK };
    let asked = Mutex::new(0);
    ask(&[address(0), address(1)], &over, |_, _, _| {
        *asked.lock().unwrap() += 1;
        true
    });
    assert_eq!(*asked.lock().unwrap(), 0);
}

#[test]
fn the_second_server_is_asked_when_the_first_is_silent() {
    let (answer, took, _) = asks(&[(SILENT, SILENT), (RIGHT, SILENT)]);
    assert!(answer == Answer::Online && took >= CLOCK.second && took < CLOCK.second + SOON, "{answer:?} {took:?}");
    // At once where there is no way to the first.
    let none = Does(None, Some((0, Reply::Silent)));
    let (answer, took, _) = asks(&[(none, none), (RIGHT, SILENT)]);
    assert!(answer == Answer::Online && took < SOON, "{answer:?} {took:?}");
    // One that somebody took is not silent.
    let (_, _, asked) = asks(&[(HOLDS, SILENT), (RIGHT, SILENT)]);
    assert_eq!(asked, [(0, Way::Https), (0, Way::Plain)]);
}

/// The round is over before the second server's HTTPS has had its time: a page
/// that was caught there counts.
#[test]
fn a_page_at_the_second_server_counts_at_the_end() {
    let (answer, took, _) = asks(&[(SILENT, SILENT), (HOLDS, CAUGHT)]);
    assert!(answer == sign_in(1) && took >= CLOCK.end && took < CLOCK.end + SOON, "{answer:?} {took:?}");
}

/// Two servers, two answers: `online` first, then a page, the first server's.
#[test]
fn which_of_two_servers_wins() {
    let late = |reply| Does(None, Some((700, reply)));
    assert_eq!(asks(&[(SILENT, late(Reply::Caught)), (RIGHT, SILENT)]).0, Answer::Online);
    assert_eq!(asks(&[(late(Reply::Right), SILENT), (HOLDS, CAUGHT)]).0, Answer::Online);
    assert_eq!(asks(&[(SILENT, late(Reply::Caught)), (HOLDS, CAUGHT)]).0, sign_in(0));
}

/// What lies there already counts, though a page was heard before it.
#[test]
fn a_reply_that_has_come_is_not_passed_over() {
    let https: Mutex<Option<Tell>> = Mutex::new(None);
    let answer = ask(&[address(0)], &CLOCK, |_, way, tell| {
        match way {
            Way::Https => *https.lock().unwrap() = Some(tell),
            Way::Plain => {
                tell(Heard::Is(Reply::Caught));
                https.lock().unwrap().take().unwrap()(Heard::Is(Reply::Right));
            }
        }
        true
    });
    assert_eq!(answer, Answer::Online);
}

#[test]
fn a_question_that_could_not_be_asked_is_not_silence() {
    assert_eq!(ask(&[address(0), address(1)], &CLOCK, |_, _, _| false), Answer::Unknown);
}
