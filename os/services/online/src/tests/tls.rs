// SPDX-License-Identifier: GPL-3.0-only
//! HTTPS against a server of the tests' own, with a root of their own. The
//! certificates are made on the spot, by the `openssl` command.

use std::ffi::{CString, c_char, c_int, c_long, c_void};
use std::os::fd::AsRawFd;
use std::path::PathBuf;
use std::process::Command;
use std::ptr::null_mut;
use std::sync::OnceLock;

use super::*;
use crate::question::https;

type P = *mut c_void;

unsafe extern "C" {
    fn TLS_server_method() -> P;
    fn SSL_CTX_new(method: P) -> P;
    fn SSL_CTX_ctrl(ctx: P, what: c_int, number: c_long, pointer: P) -> c_long;
    fn SSL_CTX_use_certificate_chain_file(ctx: P, file: *const c_char) -> c_int;
    fn SSL_CTX_use_PrivateKey_file(ctx: P, file: *const c_char, kind: c_int) -> c_int;
    fn SSL_new(ctx: P) -> P;
    fn SSL_set_fd(ssl: P, fd: c_int) -> c_int;
    fn SSL_accept(ssl: P) -> c_int;
    fn SSL_read(ssl: P, into: *mut u8, len: c_int) -> c_int;
    fn SSL_write(ssl: P, from: *const u8, len: c_int) -> c_int;
    fn SSL_get_servername(ssl: P, kind: c_int) -> *const c_char;
}

const CTRL_SET_MAX_VERSION: c_int = 124;
const TLS_1_2: c_long = 0x303;
const NO_CONTENT: &str = "HTTP/1.1 204 No Content\r\n\r\n";

/// A root of ours, a stranger's, and what each has signed.
pub fn certificates() -> &'static Path {
    static MADE: OnceLock<PathBuf> = OnceLock::new();
    MADE.get_or_init(|| {
        let folder = std::env::temp_dir().join(format!("rouge-online-tls-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let script = r#"
            key="-newkey ec -pkeyopt ec_paramgen_curve:P-256 -nodes"
            root() { openssl req -x509 $key -keyout $1.key -out $1.pem -subj "/CN=$1" -not_before 20200101000000Z -not_after 21200101000000Z; }
            leaf() { # name root host from to
                openssl req $key -keyout $1.key -out $1.csr -subj "/CN=$3"
                echo "subjectAltName=DNS:$3" > $1.ext
                openssl x509 -req -in $1.csr -CA $2.pem -CAkey $2.key -out $1.pem -not_before $4 -not_after $5 -extfile $1.ext
            }
            root ours; root stranger
            leaf right ours check.test 20200101000000Z 21200101000000Z
            leaf past ours check.test 20200101000000Z 20210101000000Z
            leaf future ours check.test 21000101000000Z 21200101000000Z
            leaf name ours other.test 20200101000000Z 21200101000000Z
            leaf strange stranger check.test 20200101000000Z 21200101000000Z
            leaf strangepast stranger check.test 20200101000000Z 20210101000000Z
            cp right.key big.key; cp right.pem big.pem; for i in $(seq 60); do cat stranger.pem >> big.pem; done
            { echo "words before the roots"; cat ours.pem; } > server
        "#;
        let made = Command::new("sh").args(["-ec", script]).current_dir(&folder).output().unwrap();
        assert!(made.status.success(), "{}", String::from_utf8_lossy(&made.stderr));
        folder
    })
}

/// Shows this certificate, checks the question, and says this.
fn says(stream: &TcpStream, certificate: &str, version: c_long, answer: &str) {
    let file = |end: &str| CString::new(certificates().join(format!("{certificate}.{end}")).to_str().unwrap()).unwrap();
    let mut question = [0; 1024];
    // SAFETY: a server for one test, with buffers as long as is said. What it
    // makes ends with the tests.
    unsafe {
        let ctx = SSL_CTX_new(TLS_server_method());
        assert_eq!(SSL_CTX_use_certificate_chain_file(ctx, file("pem").as_ptr()), 1);
        assert_eq!(SSL_CTX_use_PrivateKey_file(ctx, file("key").as_ptr(), 1), 1);
        SSL_CTX_ctrl(ctx, CTRL_SET_MAX_VERSION, version, null_mut());
        let ssl = SSL_new(ctx);
        SSL_set_fd(ssl, stream.as_raw_fd());
        if SSL_accept(ssl) != 1 {
            return;
        }
        let n = SSL_read(ssl, question.as_mut_ptr(), question.len() as c_int);
        // One that does not like the certificate leaves without a question.
        if n > 0 {
            assert_eq!(std::str::from_utf8(&question[..n as usize]).unwrap(), QUESTION);
            assert_eq!(std::ffi::CStr::from_ptr(SSL_get_servername(ssl, 0)).to_bytes(), b"check.test");
            SSL_write(ssl, answer.as_ptr(), answer.len() as c_int);
        }
    }
}

/// What HTTPS makes of a server that does this, and after how long.
fn asked(time: Duration, serve: impl FnOnce(&mut TcpStream) + Send + 'static) -> (Reply, Duration) {
    let server = Server { name: "check.test".into(), addresses: Vec::new(), until: 0, path: certificates().join("server") };
    let (whom, thread) = serves(serve);
    let start = Instant::now();
    let reply = https(whom, &server, start + time, || {});
    let took = start.elapsed();
    thread.join().expect("the server");
    (reply, took)
}

#[test]
fn each_certificate_has_its_reply() {
    for (certificate, expected) in [
        ("right", Reply::Right),
        ("past", Reply::WrongDate),
        ("future", Reply::WrongDate),
        ("name", Reply::Wrong),
        ("strange", Reply::Wrong),
        ("strangepast", Reply::Wrong),
        // Its own is right; with it come more than are read.
        ("big", Reply::Wrong),
    ] {
        let (reply, took) = asked(LONG, move |s| says(s, certificate, 0, NO_CONTENT));
        assert!(reply == expected && took < LONG / 2, "{certificate}: {reply:?} {took:?}");
    }
}

#[test]
fn an_older_tls_is_refused() {
    assert_eq!(asked(LONG, |s| says(s, "right", TLS_1_2, NO_CONTENT)).0, Reply::Wrong);
}

#[test]
fn only_our_own_answer_is_right() {
    for answer in [
        "HTTP/1.1 200 OK\r\n\r\n", "HTTP/1.1 302 Found\r\nLocation: https://127.0.0.1/\r\n\r\n", "HTTP/1.1 500 X\r\n\r\n", "204\r\n", "HTTP/1.1 204",
    ] {
        assert_eq!(asked(LONG, move |s| says(s, "right", 0, answer)).0, Reply::Wrong, "{answer:?}");
        // The date does not make it better.
        assert_eq!(asked(LONG, move |s| says(s, "past", 0, answer)).0, Reply::Wrong, "{answer:?}");
    }
    let long = format!("{:x<600}\r\n", "HTTP/1.1 204 ");
    assert_eq!(asked(LONG, move |s| says(s, "right", 0, &long)).0, Reply::Wrong);
}

#[test]
fn noise_and_silence_end() {
    // A record without an end; then plain words where TLS should be.
    let (reply, took) = asked(LONG, |s| while s.write_all(&[&b"\x16\x03\x03\x40\x00"[..], &[b'x'; 16384]].concat()).is_ok() {});
    assert!(reply == Reply::Wrong && took < LONG / 2, "{reply:?} {took:?}");
    let (reply, took) = asked(LONG, |s| s.write_all(b"HTTP/1.1 204 No Content\r\n\r\n").unwrap());
    assert!(reply == Reply::Wrong && took < LONG / 2, "{reply:?} {took:?}");
    let time = Duration::from_secs(1);
    let (reply, took) = asked(time, |s| {
        let _ = std::io::copy(s, &mut std::io::sink());
    });
    assert!(reply == Reply::Wrong && took >= time && took < time * 2, "{reply:?} {took:?}");
    let (reply, took) = asked(time, |s| {
        while s.write_all(b"\x16").is_ok() {
            thread::sleep(Duration::from_millis(100));
        }
    });
    assert!(reply == Reply::Wrong && took < time * 2, "{reply:?} {took:?}");
}

/// What is not a root is not trusted, and without one nobody is.
#[test]
fn without_roots_nobody_is_right() {
    let folder = certificates();
    std::fs::write(folder.join("none"), "no roots\n").unwrap();
    for file in ["none", "absent", "stranger.pem"] {
        let server = Server { name: "check.test".into(), addresses: Vec::new(), until: 0, path: folder.join(file) };
        let (whom, thread) = serves(|s| says(s, "right", 0, NO_CONTENT));
        assert_eq!(https(whom, &server, Instant::now() + LONG, || {}), Reply::Wrong, "{file}");
        thread.join().unwrap();
    }
}
