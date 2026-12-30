// SPDX-License-Identifier: GPL-3.0-only
//! The look-up, with a socket of the test's own in the resolver's place.

use std::io::Write;
use std::os::unix::net::UnixListener;

use super::*;
use crate::resolve::{addresses, root_answers};

const CALL: &str = "{\"method\":\"io.systemd.Resolve.ResolveHostname\",\"parameters\":{\"name\":\"online.example\",\"flags\":16781569}}\0";
/// As systemd 259 answers: the canonical name is the zone's to choose.
const REPLY: &str = r#"{"parameters":{"addresses":[{"ifindex":2,"family":2,"address":[203,0,113,1]},{"family":10,"address":[32,1,13,184,0,0,0,0,0,0,0,0,0,0,0,1]}],"name":"a\"}]\u0000.example","flags":8388609}}"#;

/// The same call for the root's name servers.
const ROOT_CALL: &str = "{\"method\":\"io.systemd.Resolve.ResolveRecord\",\"parameters\":{\"name\":\".\",\"type\":2,\"flags\":16781569}}\0";
/// As resolved 261 answers, cut to one of the thirteen.
const ROOTS: &str = r#"{"parameters":{"rrs":[{"ifindex":2,"rr":{"key":{"class":1,"type":2,"name":""},"name":"a.root-servers.net"},"raw":"AAACAAEAAQAAABQA"}],"flags":8388609}}"#;
const NXDOMAIN: &str = r#"{"error":"io.systemd.Resolve.DNSError","parameters":{"rcode":3}}"#;
const SERVFAIL: &str = r#"{"error":"io.systemd.Resolve.DNSError","parameters":{"rcode":2}}"#;
const NO_RECORD: &str = r#"{"error":"io.systemd.Resolve.NoSuchResourceRecord","parameters":{}}"#;

/// A resolver of the test's own for so many calls, at the path given back. It
/// answers each by its method; None: not at all, until the caller hangs up.
fn resolver(calls: usize, name: Option<Vec<u8>>, root: Option<Vec<u8>>) -> (std::path::PathBuf, thread::JoinHandle<()>) {
    static COUNT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = COUNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let path = std::env::temp_dir().join(format!("rouge-online-r{}-{n}", std::process::id()));
    let listener = UnixListener::bind(&path).unwrap();
    listener.set_nonblocking(true).unwrap();
    let serve = move || {
        let each: Vec<_> = (0..calls)
            .map(|_| {
                // A call that does not come fails the test, and does not hang it.
                let until = Instant::now() + LONG;
                let mut stream = loop {
                    if let Ok((stream, _)) = listener.accept() {
                        break stream;
                    }
                    assert!(Instant::now() < until, "a call that did not come");
                    thread::sleep(Duration::from_millis(10));
                };
                let (name, root) = (name.clone(), root.clone());
                thread::spawn(move || {
                    let mut call = Vec::new();
                    let mut byte = [1; 1];
                    while byte != [0] {
                        stream.read_exact(&mut byte).unwrap();
                        call.push(byte[0]);
                    }
                    let call = String::from_utf8(call).unwrap();
                    let reply = if call == CALL {
                        name
                    } else {
                        assert_eq!(call, ROOT_CALL);
                        root
                    };
                    if let Some(reply) = reply {
                        let _ = stream.write_all(&reply);
                    }
                    // Until the caller has what it wants, or gives up.
                    let _ = stream.read(&mut byte);
                })
            })
            .collect();
        each.into_iter().for_each(|one| one.join().unwrap());
    };
    (path, thread::spawn(serve))
}

fn whole(reply: &str) -> Option<Vec<u8>> {
    Some(format!("{reply}\0").into_bytes())
}

/// What is made of a resolver that sends this for the name.
fn made_of(reply: Option<Vec<u8>>, wait: Duration) -> (Option<Vec<IpAddr>>, Duration) {
    let (path, resolver) = resolver(1, reply, None);
    let start = Instant::now();
    let found = addresses(&path, "online.example", start + wait);
    let took = start.elapsed();
    resolver.join().unwrap();
    std::fs::remove_file(&path).unwrap();
    (found, took)
}

fn of(reply: &str) -> Option<Vec<IpAddr>> {
    made_of(whole(reply), LONG).0
}

#[test]
fn the_addresses_of_a_reply() {
    let both = ["203.0.113.1", "2001:db8::1"].map(|a| a.parse::<IpAddr>().unwrap());
    assert_eq!(of(REPLY), Some(both.to_vec()));
}

#[test]
fn anything_else_gives_no_address() {
    for reply in [
        "",
        NXDOMAIN,
        NO_RECORD,
        r#"{"error":"io.systemd.Resolve.DNSError","parameters":{"rcode":5}}"#,
        r#"{"error":"io.systemd.Resolve.NoNameServers","parameters":{}}"#,
        r#"{"error":"io.systemd.Resolve.NetworkDown","parameters":{}}"#,
        r#"{"error":"io.systemd.Resolve.InvalidReply","parameters":{"addresses":[{"family":2,"address":[203,0,113,1]}]}}"#,
        r#"{"parameters":{"addresses":[]}}"#,
        r#"{"parameters":{"addresses":[{"family":2,"address":[203,0,113]}]}}"#,
        r#"{"parameters":{"addresses":[{"family":2,"address":[203,0,113,256]}]}}"#,
        r#"{"parameters":{"addresses":[{"family":3,"address":[203,0,113,1]}]}}"#,
        r#"{"parameters":{"addresses":[{"family":2,"address":[203,0,113,1]},7]}}"#,
        r#"{"parameters":{"addresses":[],"addresses":[{"family":2,"address":[203,0,113,1]}]}}"#,
    ] {
        assert_eq!(of(reply), Some(Vec::new()), "{reply}");
    }
    let cut = &REPLY[..REPLY.len() - 1];
    for reply in [cut.to_string(), format!("{REPLY}x"), REPLY.replace("a\\\"", "a\\x"), format!("{}{REPLY}", "[".repeat(100_000))] {
        assert_eq!(of(&reply), Some(Vec::new()), "{:.80}", reply);
    }
    // More than is read, though it is whole.
    let long = REPLY.replace("a\\\"", &"a".repeat(16 * 1024));
    assert_eq!(of(&long), Some(Vec::new()));
}

#[test]
fn servfail_and_no_answer_are_not_looked_up() {
    for reply in [
        SERVFAIL,
        r#"{"error":"io.systemd.Resolve.QueryTimedOut","parameters":{}}"#,
        r#"{"error":"io.systemd.Resolve.MaxAttemptsReached","parameters":{}}"#,
        r#"{"error":"io.systemd.System","parameters":{"errnoName":"ENETUNREACH","errno":101}}"#,
    ] {
        assert_eq!(of(reply), None, "{reply}");
    }
}

#[test]
fn a_resolver_that_says_nothing_is_not_waited_for() {
    let wait = Duration::from_millis(300);
    for reply in [None, Some(REPLY.as_bytes().to_vec())] {
        let (found, took) = made_of(reply, wait);
        assert!(found.is_none() && took >= wait && took < wait * 3, "{found:?} {took:?}");
    }
    // No resolver is no word about the network.
    assert_eq!(addresses(Path::new("/nowhere"), "online.example", Instant::now() + LONG), Some(Vec::new()));
}

/// The whole round with a server named alone, the resolver answering so, and
/// nobody's address giving this.
fn round_with(name: Option<&str>, root: Option<&str>, at_nobody: Answer) -> Answer {
    let server = Server { name: "online.example".into(), addresses: Vec::new(), until: 0, path: "/x".into() };
    let is_asked = name.is_none_or(|n| n == SERVFAIL);
    let (path, resolver) = resolver(1 + usize::from(is_asked), name.and_then(whole), root.and_then(whole));
    let socket = path.clone();
    let answer = round(
        Some(&server),
        |name, end| addresses(&path, name, end),
        move |end| root_answers(&socket, end),
        |_| true,
        |_, _, _| panic!("no address to ask"),
        |_| at_nobody,
    );
    resolver.join().unwrap();
    std::fs::remove_file(&path).unwrap();
    answer
}

#[test]
fn a_silent_name_server_is_no_internet() {
    assert_eq!(round_with(None, None, Answer::Unknown), Answer::NoInternet);
}

#[test]
fn a_forwarder_that_fails_everything_is_no_internet() {
    // resolved 259 says the first of the root, another could say the second.
    for root in [NO_RECORD, SERVFAIL, r#"{"parameters":{"rrs":[]}}"#] {
        assert_eq!(round_with(Some(SERVFAIL), Some(root), Answer::Unknown), Answer::NoInternet, "{root}");
    }
}

/// Also what a router says that keeps the root's answer while its line is down.
#[test]
fn a_root_that_is_told_says_nothing_of_the_line() {
    for name in [None, Some(SERVFAIL)] {
        assert_eq!(round_with(name, Some(ROOTS), Answer::Unknown), Answer::Unknown, "{name:?}");
    }
}

#[test]
fn a_name_server_that_says_no_such_name_is_there() {
    assert_eq!(round_with(Some(NXDOMAIN), None, Answer::Unknown), Answer::Unknown);
}

#[test]
fn a_page_at_nobodys_address_wins() {
    assert_eq!(round_with(None, None, Answer::SignIn(None)), Answer::SignIn(None));
}
