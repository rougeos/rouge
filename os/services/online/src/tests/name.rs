// SPDX-License-Identifier: GPL-3.0-only
//! A server that the file names without an address. The look-up and the
//! questions are words here.

use std::cell::Cell;

use super::*;

fn ips(all: &[&str]) -> Vec<IpAddr> {
    all.iter().map(|a| a.parse().unwrap()).collect()
}

fn server(addresses: &[&str]) -> Server {
    Server { name: "online.example".into(), addresses: ips(addresses), until: 0, path: "/x".into() }
}

#[test]
fn what_a_name_gives_is_picked_from() {
    let all = |_| true;
    let picked = |found: &[&str]| pick(ips(found), all);
    let found = ["2001:db8::1", "2001:db8::2", "203.0.113.1", "203.0.113.2"];
    assert_eq!(picked(&found), ips(&["2001:db8::1", "203.0.113.1"]));
    // A hotel's page can be on a private address.
    assert_eq!(picked(&["10.0.0.1"]), ips(&["10.0.0.1"]));
    // Never this computer, the cable, or many.
    let never = ["127.0.0.1", "127.0.0.53", "0.0.0.0", "169.254.1.1", "224.0.0.1", "255.255.255.255", "::1", "::", "fe80::1", "ff02::1", "::ffff:127.0.0.1"];
    assert_eq!(picked(&never), ips(&[]));
    // The one without a way gives its place to the next.
    assert_eq!(pick(ips(&found), |a| a != "2001:db8::1".parse::<IpAddr>().unwrap()), ips(&["2001:db8::2", "203.0.113.1"]));
}

/// What the round makes of a file with these addresses, a look-up that gives
/// this, and a round with servers that says that; and whom it asked, whether it
/// looked, and whether it asked nobody.
fn goes(file: &[&str], found: &[&str], says: Answer) -> (Answer, Vec<IpAddr>, bool, bool) {
    let (mut asked, is_looked, is_nobody) = (std::cell::RefCell::new(Vec::new()), Cell::new(false), Cell::new(false));
    let answer = round(
        Some(&server(file)),
        |name| {
            assert_eq!(name, "online.example");
            is_looked.set(true);
            ips(found)
        },
        |_| true,
        |_, there, end| {
            assert!(end <= Instant::now() + CLOCK.end);
            asked.borrow_mut().extend_from_slice(there);
            says
        },
        |_| {
            is_nobody.set(true);
            Answer::SignIn(None)
        },
    );
    (answer, std::mem::take(asked.get_mut()), is_looked.get(), is_nobody.get())
}

#[test]
fn a_name_alone_is_looked_up() {
    let (answer, asked, is_looked, is_nobody) = goes(&[], &["203.0.113.1"], Answer::Online);
    assert!(answer == Answer::Online && asked == ips(&["203.0.113.1"]) && is_looked && !is_nobody);
    let (_, asked, is_looked, _) = goes(&["203.0.113.7"], &["203.0.113.1"], Answer::Online);
    assert!(asked == ips(&["203.0.113.7"]) && !is_looked);
}

/// No names before the sign-in page, or names that are no use: as without a file.
#[test]
fn without_an_address_it_asks_nobody() {
    for found in [&[][..], &["127.0.0.1"]] {
        let (answer, asked, _, is_nobody) = goes(&[], found, Answer::Online);
        assert!(answer == Answer::SignIn(None) && asked.is_empty() && is_nobody, "{found:?}");
    }
}

#[test]
fn one_name_never_says_that_there_is_no_internet() {
    let two = ["2001:db8::1", "203.0.113.1"];
    assert_eq!(goes(&[], &two, Answer::NoInternet).0, Answer::Unknown);
    assert_eq!(goes(&two, &[], Answer::NoInternet).0, Answer::NoInternet);
    let caught = Answer::SignIn(Some("10.0.0.1".parse().unwrap()));
    assert_eq!(goes(&[], &["10.0.0.1"], caught).0, caught);
}

/// The system's own look-up, of names that need no network.
#[test]
fn the_system_is_asked_for_a_name() {
    assert!(!look_up("localhost", Duration::from_secs(10)).is_empty());
    assert!(look_up("nobody.invalid", Duration::from_secs(10)).is_empty());
    assert!(look_up("localhost", Duration::ZERO).is_empty());
}
