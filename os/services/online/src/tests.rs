// SPDX-License-Identifier: GPL-3.0-only
//! Against servers of the tests' own that say what a hostile network could.

mod name;
mod resolve;
mod round;
mod server;
mod tls;

use std::io::Read;
use std::path::Path;
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::thread;
use std::time::Duration;

use super::question::{plain, plain_reply, status};
use super::*;

const LONG: Duration = Duration::from_secs(20);
const QUESTION: &str = "GET / HTTP/1.1\r\nHost: check.test\r\nConnection: close\r\n\r\n";
const LINE_MAX: usize = 512;

/// A server that does this with its one caller, and where it is. One that fails
/// fails the test.
fn serves(serve: impl FnOnce(&mut TcpStream) + Send + 'static) -> (SocketAddr, thread::JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let whom = listener.local_addr().unwrap();
    (whom, thread::spawn(move || serve(&mut listener.accept().unwrap().0)))
}

/// What the plain question makes of a server that does this once it was asked,
/// and after how long.
fn served(time: Duration, serve: impl FnOnce(&mut TcpStream) + Send + 'static) -> (Reply, Duration) {
    let (whom, server) = serves(move |stream| {
        let mut question = [0; QUESTION.len()];
        stream.read_exact(&mut question).unwrap();
        assert_eq!(question, QUESTION.as_bytes());
        serve(stream);
    });
    let start = Instant::now();
    let reply = plain(whom, "check.test", start + time, || {});
    let took = start.elapsed();
    server.join().expect("the server");
    (reply, took)
}

/// Says no more, and keeps the connection until the other side ends it.
fn stays(stream: &mut TcpStream) {
    let _ = stream.read(&mut [0; 1]);
}

fn of(line: &[u8]) -> Reply {
    plain_reply(status(line))
}

#[test]
fn each_answer_has_its_word() {
    for (answer, word) in [
        (Answer::Unknown, "unknown"),
        (Answer::SignIn(None), "sign_in"),
        (Answer::SignIn(Some("203.0.113.7".parse().unwrap())), "sign_in 203.0.113.7"),
        (Answer::SignIn(Some("2001:db8::7".parse().unwrap())), "sign_in 2001:db8::7"),
        (Answer::NoInternet, "no_internet"),
        (Answer::Online, "online"),
    ] {
        assert_eq!(answer.to_string(), word);
    }
}

#[test]
fn each_plain_reply_has_its_meaning() {
    for line in [
        "HTTP/1.1 301 Moved Permanently", "HTTP/1.1 302 Found", "HTTP/1.0 302", "HTTP/1.1 303 See Other", "HTTP/1.1 307 X", "HTTP/1.1 308 X",
        "HTTP/1.1 200 OK", "HTTP/1.1 200", "HTTP/1.1 200 ", "HTTP/1.1 511 Network Authentication Required",
    ] {
        assert!(of(line.as_bytes()) == Reply::Caught && of(format!("{line}\r").as_bytes()) == Reply::Caught, "{line}");
    }
    for line in [
        "HTTP/1.1 500 X", "HTTP/1.1 502 Bad Gateway", "HTTP/1.1 404 Not Found", "HTTP/1.1 304 Not Modified", "HTTP/1.1 300 X", "HTTP/1.1 100 Continue",
        "HTTP/1.1 103 Early Hints",
    ] {
        assert_eq!(of(line.as_bytes()), Reply::Wrong, "{line}");
    }
    assert_eq!(of(b"HTTP/1.1 204 No Content\r"), Reply::Right);
}

#[test]
fn a_damaged_line_says_nothing() {
    for line in [
        "", "\r", "HTTP/1.1", "HTTP/1.1 ", "HTTP/1.1 20", "HTTP/1.1 2000", "HTTP/1.1 2xx OK", "HTTP/1.1 2 0 OK", "HTTP/1.1 20\0 OK", "HTTP/1.1 2²",
        "HTTP/1.1  200", "HTTP/1.1\t200", "HTTP/1.1 200\tOK", "HTTP/1.1 -20", "HTTP/2 200", "HTTP/1.2 200", "HTTP/11 200", "http/1.1 200 OK",
        " HTTP/1.1 200 OK", "SSH-2.0-x", "\u{1b}[2JHTTP/1.1 200 OK", "HTTP/1.1 2040", "HTTP/1.1  204",
    ] {
        assert_eq!(of(line.as_bytes()), Reply::Wrong, "{line:?}");
    }
    assert_eq!(of(b"HTTP/1.1 \xff\xfe\xfd"), Reply::Wrong);
}

#[test]
fn one_line_is_read_and_no_more() {
    let (reply, took) = served(LONG, |s| {
        // In pieces, and never closed: nothing waits for that.
        for piece in ["HTTP/1.1 3", "02 Found\r", "\nLocation: http://127.0.0.1/\r\n\r\n"] {
            s.write_all(piece.as_bytes()).unwrap();
            thread::sleep(Duration::from_millis(30));
        }
        stays(s);
    });
    assert_eq!(reply, Reply::Caught);
    assert!(took < LONG / 2, "{took:?}");
}

#[test]
fn an_endless_line_is_given_up() {
    let (reply, took) = served(LONG, |s| while s.write_all(b"HTTP/1.1 200 OK and more ").is_ok() {});
    assert!(reply == Reply::Wrong && took < LONG / 2, "{reply:?} {took:?}");
    // The longest that is read, and one byte more.
    for (len, expected) in [(LINE_MAX - 1, Reply::Caught), (LINE_MAX, Reply::Wrong)] {
        let (reply, _) = served(LONG, move |s| {
            let _ = s.write_all(format!("{:x<len$}\n", "HTTP/1.1 200 ").as_bytes());
            stays(s);
        });
        assert_eq!(reply, expected, "{len}");
    }
}

#[test]
fn slow_bytes_and_silence_do_not_make_it_longer() {
    let time = Duration::from_secs(1);
    let (reply, took) = served(time, |s| {
        while s.write_all(b"x").is_ok() {
            thread::sleep(Duration::from_millis(100));
        }
    });
    assert!(reply == Reply::Wrong && took >= time && took < time * 2, "{reply:?} {took:?}");
    let (reply, took) = served(time, stays);
    assert!(reply == Reply::Wrong && took >= time && took < time * 2, "{reply:?} {took:?}");
    // One that hangs up in the middle is not waited for.
    let (reply, took) = served(LONG, |s| s.write_all(b"HTTP/1.1 200 OK").unwrap());
    assert!(reply == Reply::Wrong && took < LONG / 2, "{reply:?} {took:?}");
}

/// Somebody refused: the network is not silent.
#[test]
fn a_refusal_is_not_silence() {
    let whom = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap();
    assert_eq!(plain(whom, "check.test", Instant::now() + LONG, || panic!("nobody took it")), Reply::Wrong);
    // No time left, so nobody was reached.
    assert_eq!(plain(whom, "check.test", Instant::now(), || panic!("nobody took it")), Reply::Silent);
}
