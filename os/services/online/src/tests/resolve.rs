// SPDX-License-Identifier: GPL-3.0-only
//! The look-up, with a socket of the test's own in the resolver's place.

use std::io::Write;
use std::os::unix::net::UnixListener;

use super::*;
use crate::resolve::addresses;

const CALL: &str = "{\"method\":\"io.systemd.Resolve.ResolveHostname\",\"parameters\":{\"name\":\"online.example\",\"flags\":16781569}}\0";
/// As systemd 259 answers: the canonical name is the zone's to choose.
const REPLY: &str = r#"{"parameters":{"addresses":[{"ifindex":2,"family":2,"address":[203,0,113,1]},{"family":10,"address":[32,1,13,184,0,0,0,0,0,0,0,0,0,0,0,1]}],"name":"a\"}]\u0000.example","flags":8388609}}"#;

/// What is made of a resolver that sends this, then waits so long.
fn made_of(reply: Vec<u8>, stays: Duration, wait: Duration) -> (Vec<IpAddr>, Duration) {
    static COUNT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = COUNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let path = std::env::temp_dir().join(format!("rouge-online-r{}-{n}", std::process::id()));
    let listener = UnixListener::bind(&path).unwrap();
    let resolver = thread::spawn(move || {
        let mut stream = listener.accept().unwrap().0;
        let mut call = [0; CALL.len()];
        stream.read_exact(&mut call).unwrap();
        assert_eq!(call, CALL.as_bytes());
        let _ = stream.write_all(&reply);
        thread::sleep(stays);
    });
    let start = Instant::now();
    let found = addresses(&path, "online.example", start + wait);
    let took = start.elapsed();
    resolver.join().unwrap();
    std::fs::remove_file(&path).unwrap();
    (found, took)
}

fn of(reply: &str) -> Vec<IpAddr> {
    made_of(format!("{reply}\0").into_bytes(), Duration::ZERO, LONG).0
}

#[test]
fn the_addresses_of_a_reply() {
    let both = ["203.0.113.1", "2001:db8::1"].map(|a| a.parse::<IpAddr>().unwrap());
    assert_eq!(of(REPLY), both);
}

#[test]
fn anything_else_gives_no_address() {
    for reply in [
        "",
        r#"{"error":"io.systemd.Resolve.DNSError","parameters":{"rcode":3}}"#,
        r#"{"error":"io.systemd.Resolve.QueryTimedOut","parameters":{"addresses":[{"family":2,"address":[203,0,113,1]}]}}"#,
        r#"{"parameters":{"addresses":[{"family":2,"address":[203,0,113]}]}}"#,
        r#"{"parameters":{"addresses":[{"family":2,"address":[203,0,113,256]}]}}"#,
        r#"{"parameters":{"addresses":[{"family":3,"address":[203,0,113,1]}]}}"#,
        r#"{"parameters":{"addresses":[{"family":2,"address":[203,0,113,1]},7]}}"#,
        r#"{"parameters":{"addresses":[],"addresses":[{"family":2,"address":[203,0,113,1]}]}}"#,
    ] {
        assert!(of(reply).is_empty(), "{reply}");
    }
    let cut = &REPLY[..REPLY.len() - 1];
    for reply in [cut.to_string(), format!("{REPLY}x"), REPLY.replace("a\\\"", "a\\x"), format!("{}{REPLY}", "[".repeat(100_000))] {
        assert!(of(&reply).is_empty(), "{:.80}", reply);
    }
    // More than is read, though it is whole.
    let long = REPLY.replace("a\\\"", &"a".repeat(16 * 1024));
    assert!(of(&long).is_empty());
}

#[test]
fn a_resolver_that_says_nothing_is_not_waited_for() {
    let wait = Duration::from_millis(300);
    for reply in [Vec::new(), REPLY.as_bytes().to_vec()] {
        let (found, took) = made_of(reply, wait * 4, wait);
        assert!(found.is_empty() && took >= wait && took < wait * 3, "{found:?} {took:?}");
    }
    assert!(addresses(Path::new("/nowhere"), "online.example", Instant::now() + LONG).is_empty());
}
