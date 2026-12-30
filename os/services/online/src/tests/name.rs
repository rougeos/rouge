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
    assert_eq!(picked(&found), ips(&["203.0.113.1", "2001:db8::1"]));
    // A hotel's page can be on a private address.
    assert_eq!(picked(&["10.0.0.1"]), ips(&["10.0.0.1"]));
    // Never this computer, the cable, or many.
    let never = ["127.0.0.1", "127.0.0.53", "0.0.0.0", "0.1.2.3", "169.254.1.1", "224.0.0.1", "255.255.255.255", "::1", "::", "fe80::1", "ff02::1", "::ffff:127.0.0.1"];
    assert_eq!(picked(&never), ips(&[]));
    // The one without a way gives its place to the next.
    assert_eq!(pick(ips(&found), |a| a != "2001:db8::1".parse::<IpAddr>().unwrap()), ips(&["203.0.113.1", "2001:db8::2"]));
}

/// This computer's own address, which only the kernel knows as such.
#[test]
fn there_is_no_way_to_this_computer() {
    assert!(!has_way("127.0.0.1".parse().unwrap()));
}

/// How long the look-up of these tests takes.
const LOOKS: Duration = Duration::from_millis(100);

/// What the round makes of a file with these addresses, a look-up that gives
/// this, and a round with servers that says that; and whom it asked, whether it
/// looked, and whether it asked nobody.
fn goes(file: &[&str], found: &[&str], says: Answer) -> (Answer, Vec<IpAddr>, bool, bool) {
    let (asked, is_looked, is_nobody) = (std::cell::RefCell::new(Vec::new()), Cell::new(false), Cell::new(false));
    let before = Instant::now();
    // Counted from before the look-up, not from after it.
    let ends = |end: Instant| assert!(end < before + CLOCK.end + LOOKS / 2, "{:?}", end - before);
    let answer = round(
        Some(&server(file)),
        |name, end| {
            assert_eq!(name, "online.example");
            assert!(end <= before + LOOKUP + LOOKS / 2);
            is_looked.set(true);
            std::thread::sleep(LOOKS);
            Some(ips(found))
        },
        |_| panic!("the root is asked only where the look-up was not answered"),
        |_| true,
        |_, there, end| {
            ends(end);
            asked.borrow_mut().extend_from_slice(there);
            says
        },
        |end| {
            ends(end);
            is_nobody.set(true);
            Answer::SignIn(None)
        },
    );
    (answer, asked.into_inner(), is_looked.get(), is_nobody.get())
}

#[test]
fn a_name_alone_is_looked_up() {
    let (answer, asked, is_looked, is_nobody) = goes(&[], &["203.0.113.1"], Answer::Online);
    assert!(answer == Answer::Online && asked == ips(&["203.0.113.1"]) && is_looked && !is_nobody);
    let (_, asked, is_looked, _) = goes(&["203.0.113.7"], &["203.0.113.1"], Answer::Online);
    assert!(asked == ips(&["203.0.113.7"]) && !is_looked);
    assert_eq!(goes(&[], &["203.0.113.1"], Answer::NoInternet).0, Answer::NoInternet);
}

#[test]
fn a_late_start_leaves_the_second_address_its_share() {
    assert_eq!(clock(CLOCK.end).second, CLOCK.second);
    let late = clock(Duration::from_secs(3));
    assert_eq!((late.second, late.end), (Duration::from_millis(1500), Duration::from_secs(3)));
}

/// A name that gives no address that is any use: as without a file, and no
/// word about the internet.
#[test]
fn without_an_address_it_asks_nobody() {
    for found in [&[][..], &["127.0.0.1"]] {
        let (answer, asked, _, is_nobody) = goes(&[], found, Answer::NoInternet);
        assert!(answer == Answer::SignIn(None) && asked.is_empty() && is_nobody, "{found:?}");
    }
}
