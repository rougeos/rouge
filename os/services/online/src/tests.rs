// SPDX-License-Identifier: MIT
//! Against a server of the tests' own that says what a hostile network could.

use std::net::TcpListener;
use std::thread;

use super::*;

const OURS: &str = "10.20.0.7";

fn here(ip: IpAddr) -> bool {
    ip == OURS.parse::<IpAddr>().unwrap() || ip == "fd00::7".parse::<IpAddr>().unwrap()
}

/// What is made of one reply: "-" for nothing about a sign-in, "" for a page
/// without an address.
fn judged(head: &str) -> String {
    judge(head.as_bytes(), here).map_or("-".into(), |page| page.unwrap_or_default().into())
}

fn sent_to(place: &str) -> String {
    judged(&format!("HTTP/1.1 302 Found\r\nLocation: {place}\r\n\r\n"))
}

/// A server that does this with its one caller; what `ask` brings home from it,
/// and after how long.
fn served(time: Duration, serve: impl FnOnce(TcpStream) + Send + 'static) -> (Option<Vec<u8>>, Duration) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let whom = listener.local_addr().unwrap();
    thread::spawn(move || serve(listener.accept().unwrap().0));
    let start = Instant::now();
    (ask(whom, time), start.elapsed())
}

const LONG: Duration = Duration::from_secs(20);

fn read_question(stream: &mut TcpStream) {
    let mut question = [0; QUESTION.len()];
    stream.read_exact(&mut question).unwrap();
    assert_eq!(question, QUESTION);
}

#[test]
fn each_reply_has_its_word() {
    assert_eq!(sent_to("http://login.hotel.example/a?b=c&d=%20#e"), "http://login.hotel.example/a?b=c&d=%20#e");
    for code in ["301", "302", "303", "307", "308"] {
        assert_eq!(judged(&format!("HTTP/1.0 {code}\nlocation:https://a.example\n\n")), "https://a.example", "{code}");
    }
    for page in ["HTTP/1.1 200 OK", "HTTP/1.1 200", "HTTP/1.1 511 Network Authentication Required", "HTTP/1.1 302 Found"] {
        assert_eq!(judged(&format!("{page}\r\n\r\n")), "", "{page}");
    }
    let nothing = [
        "HTTP/1.1 204 No Content", "HTTP/1.1 500 X", "HTTP/1.1 502 Bad Gateway", "HTTP/1.1 404 Not Found", "HTTP/1.1 304 Not Modified",
        "HTTP/1.1 100 Continue", "HTTP/1.1 20", "HTTP/1.1 2000", "HTTP/1.1  200", "HTTP/2 200", "HTTP/1.2 200", "http/1.1 200 OK",
        "SSH-2.0-x", "", " HTTP/1.1 200 OK",
    ];
    for first in nothing {
        assert_eq!(judged(&format!("{first}\r\nLocation: http://a.example/\r\n\r\n")), "-", "{first}");
    }
    assert!(judge(b"\xff\xfe\n\n", here).is_none());
    // The head alone counts, and one address alone.
    assert_eq!(judged("HTTP/1.1 302 Found\r\n\r\nLocation: http://a.example/\r\n"), "");
    assert_eq!(judged("HTTP/1.1 302 Found\r\nLocation: http://a.example/\r\nLocation: http://b.example/\r\n\r\n"), "");
    assert_eq!(judged("HTTP/1.1 302 Found\r\nX-Location: http://a.example/\r\n\r\n"), "");
}

#[test]
fn an_address_of_3_kb_is_left_out() {
    let of = |len: usize| format!("http://a.example/{}", "x".repeat(len - "http://a.example/".len()));
    assert_eq!(sent_to(&of(2048)).len(), 2048);
    assert_eq!(sent_to(&of(2049)), "");
    assert_eq!(sent_to(&of(3072)), "");
}

#[test]
fn control_characters_are_left_out() {
    for c in (0..=0x20u8).chain([0x7f]).filter(|c| *c != b'\n').map(char::from) {
        assert_eq!(sent_to(&format!("http://a.example/{c}x")), "", "{c:?}");
    }
    for c in ['"', '<', '>', '\\', '^', '`', '{', '|', '}', 'é', '\u{202e}'] {
        assert_eq!(sent_to(&format!("http://a.example/{c}")), "", "{c:?}");
    }
    assert_eq!(judge(b"HTTP/1.1 302 X\r\nLocation: http://a.example/\xff\r\n\r\n", here), Some(None));
}

#[test]
fn only_pages_of_the_web() {
    for place in [
        "/login", "login", "//a.example/", "", "http:", "http://", "http:///x", "http:/a.example", "HTTP://a.example/", "ftp://a.example/",
        "file:///etc/passwd", "javascript:alert(1)", "data:text/html,x", "http://?x", "http://a.example:/", "http://a.example:0/",
        "http://a.example:65536/", "http://a.example:+80/", "http://a.example:80:80/", "http://bank.example@a.example/",
        "http://bank.example:x@a.example/", "http://a%2eexample/", "http://[fd00::1/", "http://[fd00::1]x/", "http://[fd00::1%25eth0]/", "http://[a]/",
    ] {
        assert_eq!(sent_to(place), "", "{place}");
    }
    for place in ["http://a.example:8080", "https://a.example/@x", "http://10.20.0.1/", "http://192.168.1.1:88/x", "http://[fd00::1]:8080/", "http://login/"] {
        assert_eq!(sent_to(place), place);
    }
}

#[test]
fn never_an_address_of_this_computer() {
    for host in [
        "127.0.0.1", "127.9.9.9", "0.0.0.0", "0.1.2.3", "169.254.169.254", "224.0.0.1", "255.255.255.255", OURS, "localhost", "LocalHost", "localhost.",
        "a.localhost", "127.1", "2130706433", "0x7f000001", "0x7f.0.0.1", "0177.0.0.1", "127.0.0.0x1", "10.20.0.7.", "1.2.3.4.5", ".", "a..",
        "[::1]", "[::]", "[fe80::1]", "[ff02::1]", "[fd00::7]", "[::ffff:127.0.0.1]", "[::ffff:10.20.0.7]",
    ] {
        for port in ["", ":8080"] {
            assert_eq!(sent_to(&format!("http://{host}{port}/")), "", "{host}");
        }
    }
}

/// The real question, whether an address is this computer's.
#[test]
fn what_is_here() {
    assert!(is_here("127.0.0.1".parse().unwrap()) && is_here("127.3.2.1".parse().unwrap()));
    assert!(!is_here("192.0.2.1".parse().unwrap()));
}

#[test]
fn the_head_is_read_and_no_more() {
    let (head, _) = served(LONG, |mut s| {
        read_question(&mut s);
        // In pieces that end in the middle of the empty line.
        for piece in ["HTTP/1.1 302 Found\r\nLoca", "tion: http://a.example/\r", "\n\r", "\n"] {
            s.write_all(piece.as_bytes()).unwrap();
            thread::sleep(Duration::from_millis(30));
        }
        // Never closed: nothing waits for that.
        thread::sleep(LONG);
    });
    assert_eq!(judge(&head.unwrap(), here), Some(Some("http://a.example/")));
}

#[test]
fn endless_headers_are_given_up() {
    let (head, took) = served(LONG, |mut s| {
        let _ = s.write_all(b"HTTP/1.1 302 Found\r\nLocation: http://a.example/\r\n");
        while s.write_all(b"X-More: and more\r\n").is_ok() {}
    });
    assert!(head.is_none() && took < LONG / 2, "{took:?}");
    // The empty line has to come within the limit, not only in the same read.
    let (head, _) = served(LONG, |mut s| {
        let _ = s.write_all(format!("HTTP/1.1 200 OK\r\nX: {}\r\n\r\n", "x".repeat(HEAD_MAX)).as_bytes());
        thread::sleep(Duration::from_secs(1));
    });
    assert!(head.is_none());
}

#[test]
fn slow_bytes_do_not_make_it_longer() {
    let time = Duration::from_secs(1);
    let (head, took) = served(time, |mut s| {
        for b in b"HTTP/1.1 302 Found\r\nLocation: http://a.example/\r\n\r\n".iter().cycle() {
            if s.write_all(&[*b]).is_err() {
                return;
            }
            thread::sleep(Duration::from_millis(100));
        }
    });
    assert!(head.is_none() && took >= time && took < time * 2, "{took:?}");
    // One that says nothing at all, and one that hangs up in the middle.
    let (head, took) = served(time, |_s| thread::sleep(LONG));
    assert!(head.is_none() && took < time * 2, "{took:?}");
    let (head, took) = served(LONG, |mut s| drop(s.write_all(b"HTTP/1.1 200 OK\r\nX: y\r\n")));
    assert!(head.is_none() && took < LONG / 2, "{took:?}");
}
