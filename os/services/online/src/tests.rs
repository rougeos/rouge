// SPDX-License-Identifier: MIT
//! Against a server of the tests' own that says what a hostile network could.

use std::net::TcpListener;
use std::thread;

use super::*;

const LONG: Duration = Duration::from_secs(20);

/// A server that does this with its one caller; what `ask` brings home from it,
/// and after how long. A server that fails fails the test.
fn served(time: Duration, serve: impl FnOnce(&mut TcpStream) + Send + 'static) -> (Option<Vec<u8>>, Duration) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let whom = listener.local_addr().unwrap();
    let server = thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut question = [0; QUESTION.len()];
        stream.read_exact(&mut question).unwrap();
        assert_eq!(question, QUESTION);
        serve(&mut stream);
    });
    let start = Instant::now();
    let line = ask(whom, time);
    let took = start.elapsed();
    server.join().expect("the server");
    (line, took)
}

/// Says no more, and keeps the connection until the other side ends it.
fn stays(stream: &mut TcpStream) {
    let _ = stream.read(&mut [0; 1]);
}

#[test]
fn each_reply_has_its_word() {
    for line in [
        "HTTP/1.1 301 Moved Permanently", "HTTP/1.1 302 Found", "HTTP/1.0 302", "HTTP/1.1 303 See Other", "HTTP/1.1 307 X", "HTTP/1.1 308 X",
        "HTTP/1.1 200 OK", "HTTP/1.1 200", "HTTP/1.1 200 ", "HTTP/1.1 511 Network Authentication Required",
    ] {
        assert!(is_sign_in(line.as_bytes()) && is_sign_in(format!("{line}\r").as_bytes()), "{line}");
    }
    for line in [
        "HTTP/1.1 204 No Content", "HTTP/1.1 500 X", "HTTP/1.1 502 Bad Gateway", "HTTP/1.1 404 Not Found", "HTTP/1.1 304 Not Modified",
        "HTTP/1.1 300 X", "HTTP/1.1 100 Continue", "HTTP/1.1 103 Early Hints",
    ] {
        assert!(!is_sign_in(line.as_bytes()), "{line}");
    }
}

#[test]
fn a_damaged_line_says_nothing() {
    for line in [
        "", "\r", "HTTP/1.1", "HTTP/1.1 ", "HTTP/1.1 20", "HTTP/1.1 2000", "HTTP/1.1 2xx OK", "HTTP/1.1 2 0 OK", "HTTP/1.1 20\0 OK", "HTTP/1.1 2²",
        "HTTP/1.1  200", "HTTP/1.1\t200", "HTTP/1.1 200\tOK", "HTTP/1.1 -20", "HTTP/2 200", "HTTP/1.2 200", "HTTP/11 200", "http/1.1 200 OK",
        " HTTP/1.1 200 OK", "SSH-2.0-x", "\u{1b}[2JHTTP/1.1 200 OK",
    ] {
        assert!(!is_sign_in(line.as_bytes()), "{line:?}");
    }
    assert!(!is_sign_in(b"HTTP/1.1 \xff\xfe\xfd"));
}

#[test]
fn one_line_is_read_and_no_more() {
    let (line, took) = served(LONG, |s| {
        // In pieces, and never closed: nothing waits for that.
        for piece in ["HTTP/1.1 3", "02 Found\r", "\nLocation: http://127.0.0.1/\r\n\r\n"] {
            s.write_all(piece.as_bytes()).unwrap();
            thread::sleep(Duration::from_millis(30));
        }
        stays(s);
    });
    assert_eq!(line.unwrap(), b"HTTP/1.1 302 Found\r");
    assert!(took < LONG / 2, "{took:?}");
}

#[test]
fn an_endless_line_is_given_up() {
    let (line, took) = served(LONG, |s| while s.write_all(b"HTTP/1.1 200 OK and more ").is_ok() {});
    assert!(line.is_none() && took < LONG / 2, "{took:?}");
    // The longest that is read, and one byte more.
    for (len, is_read) in [(LINE_MAX - 1, true), (LINE_MAX, false)] {
        let (line, _) = served(LONG, move |s| {
            let _ = s.write_all(format!("{}\n", "x".repeat(len)).as_bytes());
            stays(s);
        });
        assert_eq!(line.is_some(), is_read, "{len}");
    }
}

#[test]
fn slow_bytes_and_silence_do_not_make_it_longer() {
    let time = Duration::from_secs(1);
    let (line, took) = served(time, |s| {
        while s.write_all(b"x").is_ok() {
            thread::sleep(Duration::from_millis(100));
        }
    });
    assert!(line.is_none() && took >= time && took < time * 2, "{took:?}");
    let (line, took) = served(time, stays);
    assert!(line.is_none() && took >= time && took < time * 2, "{took:?}");
    // One that hangs up in the middle is not waited for.
    let (line, took) = served(LONG, |s| s.write_all(b"HTTP/1.1 200 OK").unwrap());
    assert!(line.is_none() && took < LONG / 2, "{took:?}");
}
