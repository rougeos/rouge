// SPDX-License-Identifier: GPL-3.0-only
//! What is taken of what networkd says, of the files, and of the program.

use std::os::unix::net::UnixListener;
use std::sync::{Arc, Mutex};

use futures_lite::StreamExt;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use zbus::MessageStream;

use super::*;

/// As networkd 261 describes a wired card, with most of its fields left out.
const WIRED: &str = r#"{"Index":2,"Name":"enp1s0","Type":"ether","CarrierState":"carrier","OperationalState":"routable",
"Addresses":[{"Family":2,"Address":[10,0,0,5],"ScopeString":"global"},{"Family":10,"Address":[253,0,0,0,0,0,0,0,0,0,0,0,0,0,0,5]},
{"Family":10,"Address":[254,128,0,0,0,0,0,0,0,0,0,0,0,0,0,1]},{"Family":2,"Address":[169,254,1,2]},{"Family":2,"Address":[1,2]}],"DNS":[]}"#;

#[test]
fn a_wired_card_and_what_is_none() {
    let read = card(2, WIRED).unwrap().unwrap();
    assert_eq!((read.number, read.name.as_str(), read.has_carrier), (2, "enp1s0", true));
    assert_eq!(read.addresses, ["10.0.0.5".parse::<IpAddr>().unwrap(), "fd00::5".parse().unwrap()]);
    let other = |from: &str, to: &str| card(2, &WIRED.replace(from, to)).unwrap();
    assert!(other(r#""ether""#, r#""wlan""#).is_none());
    assert!(other(r#""Type":"ether""#, r#""Type":"ether","Kind":"bridge""#).is_none());
    for name in ["", "en p", "a*", "!eth0", "0123456789012345", "a\\n", "..", "a/b"] {
        assert!(other(r#""enp1s0""#, &format!(r#""{name}""#)).is_none(), "{name}");
    }
    assert!(card(2, "not json").is_err());
    assert!(card(2, &format!("{}{}", WIRED, " ".repeat(MOST))).is_err());
    assert!(!other(r#""CarrierState":"carrier""#, r#""CarrierState":"no-carrier""#).unwrap().has_carrier);
}

/// What is said of a link, by its number; None: nothing.
type Answer = (i32, Option<Result<String, &'static str>>);

/// A networkd of the test's own, over a connection without a bus: the links of
/// `names`, numbered from 2.
async fn networkd(names: &'static [&'static str], answers: Arc<Mutex<Vec<Answer>>>) -> Connection {
    let (ours, its) = tokio::net::UnixStream::pair().unwrap();
    let server = zbus::connection::Builder::unix_stream(its).server(zbus::Guid::generate()).unwrap().p2p().build();
    let client = zbus::connection::Builder::unix_stream(ours).p2p().build();
    let (server, client) = tokio::join!(server, client);
    let (server, client) = (server.unwrap(), client.unwrap());
    tokio::spawn(async move {
        let mut calls = MessageStream::from(&server);
        while let Some(Ok(call)) = calls.next().await {
            let header = call.header();
            match header.member().unwrap().as_str() {
                "ListLinks" => {
                    let path = zbus::zvariant::OwnedObjectPath::try_from("/a").unwrap();
                    let links: Vec<_> = names.iter().enumerate().map(|(i, n)| (i as i32 + 2, *n, path.clone())).collect();
                    server.reply(&header, &(links,)).await.unwrap();
                }
                _ => {
                    let number: i32 = call.body().deserialize().unwrap();
                    let said = answers.lock().unwrap().iter().find(|a| a.0 == number).and_then(|a| a.1.clone());
                    match said {
                        Some(Ok(text)) => server.reply(&header, &text).await.unwrap(),
                        Some(Err(name)) => server.reply_error(&header, name, &"no").await.unwrap(),
                        None => {}
                    }
                }
            }
        }
    });
    client
}

fn described(name: &str) -> Option<Result<String, &'static str>> {
    Some(Ok(WIRED.replace("enp1s0", name)))
}

fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap()
}

/// A /sys/class/net of the test's own: Ethernet, each with a device behind it
/// unless the name says veth.
fn sys_of(name: &str, links: &[&str]) -> PathBuf {
    let sys = std::env::temp_dir().join(format!("rouge-network-{name}-{}", std::process::id()));
    for link in links {
        std::fs::create_dir_all(sys.join(link)).unwrap();
        std::fs::write(sys.join(link).join("type"), "1\n").unwrap();
        if !link.starts_with("veth") {
            std::fs::create_dir_all(sys.join(link).join("device")).unwrap();
        }
    }
    sys
}

#[test]
fn a_link_that_does_not_answer_keeps_its_name_apart() {
    let sys = sys_of("answer", &["enp1", "enp2"]);
    runtime().block_on(async {
        let answers = Arc::new(Mutex::new(vec![(2, described("enp1")), (3, described("enp2"))]));
        let bus = networkd(&["enp1", "enp2"], answers.clone()).await;
        let seen = || async {
            let look = cards(&bus, &sys, false).await.unwrap();
            (look.cards.iter().map(|c| c.number).collect::<Vec<_>>(), look.unread.into_iter().collect::<Vec<_>>())
        };
        // It says nothing, it says no, or what it says cannot be read.
        let odd = [None, Some(Err("org.freedesktop.DBus.Error.Failed")), Some(Ok("junk".into())), Some(Ok("{}".into())), Some(Ok(" ".repeat(MOST + 1)))];
        for answer in odd {
            answers.lock().unwrap()[1].1 = answer;
            assert_eq!(seen().await, (vec![2], vec!["enp2".to_string()]));
        }
        // Gone is what networkd says is gone.
        answers.lock().unwrap()[1].1 = Some(Err("org.freedesktop.resolve1.NoSuchLink"));
        assert_eq!(seen().await, (vec![2], vec![]));
    });
    std::fs::remove_dir_all(sys).unwrap();
}

#[test]
fn only_what_may_be_a_wired_card_is_asked_about() {
    let sys = sys_of("kinds", &["veth0", "usb0", "wlan0", "wlan1", "tun0"]);
    std::fs::create_dir_all(sys.join("wlan0/wireless")).unwrap();
    std::fs::create_dir_all(sys.join("wlan1/phy80211")).unwrap();
    std::fs::write(sys.join("tun0/type"), "65534\n").unwrap();
    runtime().block_on(async {
        // The others would not answer, if they were asked.
        let answers = Arc::new(Mutex::new(vec![(3, described("usb0"))]));
        let bus = networkd(&["veth0", "usb0", "wlan0", "wlan1", "tun0", "gone0"], answers).await;
        let got = cards(&bus, &sys, false).await.unwrap();
        assert_eq!(got.cards.iter().map(|c| c.number).collect::<Vec<_>>(), [3]);
        // Nothing is known of one that the kernel has no folder for.
        assert_eq!(got.unread.into_iter().collect::<Vec<_>>(), ["gone0"]);
    });
    std::fs::remove_dir_all(sys).unwrap();
}

#[test]
fn whose_each_place_is() {
    let folder = std::env::temp_dir().join(format!("rouge-network-slots-{}", std::process::id()));
    for (slot, text) in [(1, "[Match]\nName=\nName=enp1\n\n[DHCPv4]\n"), (3, "[Match]\nName=\nName=usb0\n"), (4, "junk")] {
        let d = folder.join(format!("50-rouge-cable-{slot}.network.d"));
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("10-rouge.conf"), text).unwrap();
    }
    let got = slots(&folder).unwrap();
    assert_eq!(got[0].as_deref(), Some("enp1"));
    assert_eq!(got[2].as_deref(), Some("usb0"));
    assert_eq!(got.iter().flatten().count(), 2);
    // A file that is there and cannot be read is not an empty place.
    std::fs::create_dir_all(folder.join("50-rouge-cable-2.network.d/10-rouge.conf")).unwrap();
    assert_eq!(slots(&folder), None);
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn only_ok_is_done() {
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
    for (i, (answer, is_done)) in [("ok\n", true), ("no too soon\n", false), ("ok", false), ("", false), ("ok\nmore", false)].into_iter().enumerate() {
        let path = std::env::temp_dir().join(format!("rouge-network-program-{}-{i}", std::process::id()));
        let listener = UnixListener::bind(&path).unwrap();
        let other = std::thread::spawn(move || {
            use std::io::{Read, Write};
            let (mut s, _) = listener.accept().unwrap();
            let mut line = [0; 64];
            let n = s.read(&mut line).unwrap();
            s.write_all(answer.as_bytes()).unwrap();
            line[..n].to_vec()
        });
        assert_eq!(runtime.block_on(ask(&path, Ask::Give { card: 2, slot: 1 })), is_done, "{answer:?}");
        assert_eq!(other.join().unwrap(), b"give 2 1\n");
        std::fs::remove_file(path).unwrap();
    }
}

#[test]
fn what_is_said_of_the_routers() {
    let path = std::env::temp_dir().join(format!("rouge-network-router-{}.sock", std::process::id()));
    let listener = UnixListener::bind(&path).unwrap();
    let said = ["routers\n", "routers a=silent b=answers\n", "routers a/b=silent c=loud d e=silent\n", "routers a=silent", "silent a\n", ""];
    let answers = std::thread::spawn(move || {
        for line in said {
            std::io::Write::write_all(&mut listener.accept().unwrap().0, line.as_bytes()).unwrap();
        }
    });
    let found = |names: &[(&str, bool)]| Some(names.iter().map(|(n, is)| (n.to_string(), *is)).collect::<HashMap<_, _>>());
    runtime().block_on(async {
        for expected in [found(&[]), found(&[("a", false), ("b", true)]), found(&[("e", false)]), None, None, None] {
            assert_eq!(routers(&path).await, expected);
        }
    });
    answers.join().unwrap();
    std::fs::remove_file(path).unwrap();
}

type Said = Arc<Mutex<Vec<(u64, String)>>>;

/// The real watch over `seconds` of the tests' time, with a networkd that says
/// `link` of its one card and nothing of itself. The program writes down what
/// it is asked and when, refuses the first asking that begins with `refused`
/// and does the rest.
/// `slot`: whose the first place is at the start. `ends`: the stream of signals
/// is closed just after a signal.
fn watched(name: &str, link: Option<String>, slot: Option<&str>, refused: &'static str, ends: bool, seconds: u64) -> Vec<(u64, String)> {
    let folder = sys_of(name, &["enp1"]);
    let files = folder.join("files");
    let place = files.join("50-rouge-cable-1.network.d");
    std::fs::create_dir_all(&place).unwrap();
    if let Some(of) = slot {
        std::fs::write(place.join("10-rouge.conf"), format!("Name={of}\n")).unwrap();
    }
    let said = Said::default();
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().start_paused(true).build().unwrap();
    runtime.block_on(async {
        let names: &[&str] = if link.is_some() { &["enp1"] } else { &[] };
        let bus = networkd(names, Arc::new(Mutex::new(vec![(2, link.map(Ok))]))).await;
        let (ours, its) = tokio::net::UnixStream::pair().unwrap();
        let server = zbus::connection::Builder::unix_stream(its).server(zbus::Guid::generate()).unwrap().p2p().build();
        let client = zbus::connection::Builder::unix_stream(ours).p2p().build();
        let (server, client) = tokio::join!(server, client);
        let (server, client) = (server.unwrap(), client.unwrap());
        let heard = MessageStream::from(&client);
        let program = folder.join("program");
        let listener = tokio::net::UnixListener::bind(&program).unwrap();
        let start = Instant::now();
        let (log, place) = (said.clone(), place.join("10-rouge.conf"));
        tokio::spawn(async move {
            let mut is_refused = false;
            while let Ok((mut stream, _)) = listener.accept().await {
                let mut line = [0; 64];
                let read = stream.read(&mut line).await.unwrap();
                let line = String::from_utf8_lossy(&line[..read]).trim_end().to_string();
                let is_done = is_refused || refused.is_empty() || !line.starts_with(refused);
                is_refused |= !is_done;
                if is_done && line.starts_with("give ") {
                    std::fs::write(&place, "Name=enp1\n").unwrap();
                } else if is_done && line.starts_with("free ") {
                    std::fs::remove_file(&place).unwrap();
                }
                log.lock().unwrap().push((start.elapsed().as_secs(), line));
                stream.write_all(if is_done { b"ok\n" } else { b"no\n" }).await.unwrap();
            }
        });
        let places = Places { sys: folder.clone(), files, program, router: folder.join("no-router"), is_test: false };
        tokio::spawn(watch(bus, places, Some(heard), tokio::sync::watch::channel(None).0));
        if ends {
            server.emit_signal(None::<()>, "/a", "org.freedesktop.DBus.Properties", "PropertiesChanged", &()).await.unwrap();
            tokio::time::sleep(Duration::from_millis(50)).await;
            server.close().await.unwrap();
        }
        tokio::time::sleep(Duration::from_secs(seconds)).await;
    });
    std::fs::remove_dir_all(folder).unwrap();
    said.lock().unwrap().clone()
}

fn bare(is_plugged: bool) -> Option<String> {
    let link = WIRED.replace("enp1s0", "enp1").split(r#""Addresses""#).next().unwrap().trim_end().trim_end_matches(',').to_string() + "}";
    Some(if is_plugged { link } else { link.replace(r#""CarrierState":"carrier""#, r#""CarrierState":"no-carrier""#) })
}

#[test]
fn the_watch_wakes_by_itself_when_something_is_due() {
    let at = |said: &[(u64, &str)]| said.iter().map(|(at, line)| (*at, line.to_string())).collect::<Vec<_>>();
    let first = crate::cable::AGAIN_AT[0];
    // After a place was given: the first asking again, and not at the next look.
    assert_eq!(watched("after-give", bare(true), None, "", false, first + 2), at(&[(0, "give 2 1"), (first, "again 2")]));
    // A refused giving, with no cable: nothing else would wake it.
    assert_eq!(watched("no-give", bare(false), None, "give", false, 60), at(&[(0, "give 2 1"), (3, "give 2 1")]));
    // A refused freeing, with no card at all.
    assert_eq!(watched("no-free", None, Some("gone0"), "free", false, 60), at(&[(0, "free 1"), (3, "free 1")]));
    // A refused asking again is not lost.
    let said = watched("no-again", bare(true), None, "again", false, first + 4);
    assert_eq!(said, at(&[(0, "give 2 1"), (first, "again 2"), (first + 3, "again 2")]));
}

#[test]
fn a_stream_of_signals_that_ends_is_left() {
    // It would not come to an end if the watch turned on it.
    assert_eq!(watched("over", bare(false), Some("enp1"), "", true, 60), [(0, "give 2 1".to_string())]);
}
