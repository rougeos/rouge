// SPDX-License-Identifier: GPL-3.0-only
//! The talking for cable.rs: what networkd says of the links, whose each place
//! is, and the asking of rouge-cable-write. Only where this computer's cables
//! are networkd's.
//!
//! What networkd says holds what strangers sent. It is read into the few
//! fields below, the rest is passed over, and none of it is logged.

use std::collections::HashMap;
use std::net::IpAddr;
use std::path::{Path, PathBuf};
use std::time::Duration;

use futures_lite::StreamExt;
use serde::Deserialize;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::UnixStream;
use tokio::sync::watch::Sender;
use tokio::time::Instant;
use zbus::{Connection, MatchRule, MessageStream};

use crate::cable::{Ask, Cables, Card, Look, SLOTS, Silent, Wired, Wires};
use crate::online;

/// There while this computer's cables are networkd's (the word `cable`).
pub const WORD: &str = "/run/rouge/network-cable";
const PROGRAM: &str = "/run/rouge-cable-write/socket";
const FILES: &str = "/run/systemd/network";
const NAME: &str = "org.freedesktop.network1";
const PATH: &str = "/org/freedesktop/network1";
const MANAGER: &str = "org.freedesktop.network1.Manager";
/// For one answer of networkd's, or of the program's.
const TIME: Duration = Duration::from_secs(if cfg!(test) { 1 } else { 5 });
/// Longest description of a link that is read.
const MOST: usize = 1 << 20;
/// Where the kernel says which links have a device behind them.
const SYS: &str = "/sys/class/net";
/// With more cards than this, how they are is not looked at.
const CARDS: usize = 64;
/// One look at all of them takes no longer.
const LOOK: Duration = Duration::from_secs(if cfg!(test) { 3 } else { 20 });
/// Signals that are taken as one, and that wait to be.
const DRAIN: usize = 64;
const QUEUE: usize = 32;
/// Looked at again though nothing is heard, while a card has a carrier:
/// networkd says nothing when an address takes the place of one of the same
/// kind. With no carrier there is nothing that is not told.
const POLL: Duration = Duration::from_secs(15);
/// The routers are asked about every other time: each asking starts a program.
const ROUTER_EVERY: Duration = Duration::from_secs(30);
/// Which routers do not answer (os/services/online).
const ROUTER: &str = "/run/rouge-online/router";
/// It reads two tables of the kernel's.
const ROUTER_TIME: Duration = Duration::from_secs(2);
/// What happens at once is several messages.
const GATHER: Duration = Duration::from_millis(200);

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Link {
    name: String,
    r#type: String,
    #[serde(default)]
    kind: Option<String>,
    #[serde(default)]
    carrier_state: String,
    #[serde(default)]
    addresses: Vec<Address>,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
struct Address {
    address: Vec<u8>,
}

/// The veth ends that stand for cables in the image's tests: cards too, where
/// the unit's test addition says so. Only root can write one.
fn is_test_card(kind: &str) -> bool {
    kind == "veth" && std::env::var_os("ROUGE_CABLE_TEST").is_some()
}

/// Whether it is good beyond its cable, as rouge-cable-write has it.
fn is_far(address: IpAddr) -> bool {
    let is_local = match address {
        IpAddr::V4(a) => a.is_link_local() || a.is_broadcast(),
        IpAddr::V6(a) => a.is_unicast_link_local() || a.to_ipv4_mapped().is_some(),
    };
    !(is_local || address.is_loopback() || address.is_multicast() || address.is_unspecified())
}

/// Whether a name is one that a file and a folder of /sys can have.
fn is_name(name: &str) -> bool {
    (1..=15).contains(&name.len()) && name != "." && name != ".." && name.bytes().all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
}

/// Ok(None): not a wired card. Err: it cannot be read.
fn card(number: u32, described: &str) -> Result<Option<Card>, ()> {
    if described.len() > MOST {
        return Err(());
    }
    let link: Link = serde_json::from_str(described).map_err(drop)?;
    if link.r#type != "ether" || link.kind.as_deref().is_some_and(|k| !is_test_card(k)) || !is_name(&link.name) {
        return Ok(None);
    }
    let address = |a: &Address| <[u8; 4]>::try_from(&a.address[..]).map(IpAddr::from).or_else(|_| <[u8; 16]>::try_from(&a.address[..]).map(IpAddr::from)).ok();
    let mut addresses: Vec<_> = link.addresses.iter().filter_map(address).filter(|a| is_far(*a)).collect();
    addresses.sort();
    let has_carrier = matches!(link.carrier_state.as_str(), "carrier" | "degraded-carrier" | "enslaved");
    Ok(Some(Card { number, name: link.name, has_carrier, addresses }))
}

/// Why a call of networkd's brought nothing.
enum Fault {
    /// It says that there is no such link.
    Gone,
    /// Anything else: how things are is not known.
    Unknown,
}

async fn call<B: serde::Serialize + zbus::zvariant::DynamicType>(bus: &Connection, method: &str, body: &B) -> Result<zbus::Message, Fault> {
    match tokio::time::timeout(TIME, bus.call_method(Some(NAME), PATH, Some(MANAGER), method, body)).await {
        Ok(Ok(reply)) => Ok(reply),
        // networkd names it with resolved's error.
        Ok(Err(zbus::Error::MethodError(name, ..))) if name.ends_with(".NoSuchLink") => Err(Fault::Gone),
        _ => Err(Fault::Unknown),
    }
}

/// Whether a link may be a wired card, as the kernel's folder for it says:
/// Ethernet, not wireless, and with a device behind it (`is_test`: or none).
/// So Wi-Fi is never asked about, and never taken for a cable while udev has
/// not named what it is.
fn may_be_card(sys: &Path, name: &str, is_test: bool) -> std::io::Result<bool> {
    let link = sys.join(name);
    let kind = std::fs::read_to_string(link.join("type"))?;
    Ok(kind.trim_end() == "1" && !link.join("wireless").try_exists()? && !link.join("phy80211").try_exists()? && (is_test || link.join("device").try_exists()?))
}

/// The wired cards, in the order of their numbers. None: networkd does not say
/// which there are, or there are too many, or it takes too long.
pub async fn cards(bus: &Connection, sys: &Path, is_test: bool) -> Option<Look> {
    tokio::time::timeout(LOOK, look(bus, sys, is_test)).await.ok().flatten()
}

async fn look(bus: &Connection, sys: &Path, is_test: bool) -> Option<Look> {
    let links = call(bus, "ListLinks", &()).await.ok()?;
    let mut links: Vec<(i32, String, zbus::zvariant::OwnedObjectPath)> = links.body().deserialize().ok()?;
    links.sort_by_key(|(number, ..)| *number);
    let mut found = Look::default();
    let mut asked = Vec::new();
    for (number, name, _) in links.into_iter().filter(|(_, name, _)| is_name(name) && name != "lo") {
        match may_be_card(sys, &name, is_test) {
            Ok(true) => asked.push((number, name)),
            Ok(false) => {}
            // It may have gone meanwhile; if not, the next look knows.
            Err(_) => drop(found.unread.insert(name)),
        }
    }
    if asked.len() > CARDS {
        return None;
    }
    for (number, name) in asked {
        let read = match call(bus, "DescribeLink", &(number,)).await {
            Ok(reply) => reply.body().deserialize::<String>().map_err(drop).and_then(|described| card(u32::try_from(number).map_err(drop)?, &described)),
            Err(Fault::Gone) => continue,
            Err(Fault::Unknown) => Err(()),
        };
        match read {
            Ok(card) => found.cards.extend(card),
            Err(()) => drop(found.unread.insert(name)),
        }
    }
    Some(found)
}

/// Whose each of the eight places is, as the files say. None: a file is there
/// and cannot be read.
pub fn slots(files: &Path) -> Option<[Option<String>; SLOTS]> {
    let mut slots: [Option<String>; SLOTS] = Default::default();
    for (i, slot) in slots.iter_mut().enumerate() {
        match std::fs::read_to_string(files.join(format!("50-rouge-cable-{}.network.d/10-rouge.conf", i + 1))) {
            Ok(text) => *slot = text.lines().filter_map(|l| l.strip_prefix("Name=")).rfind(|n| !n.is_empty()).map(String::from),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(_) => return None,
        }
    }
    Some(slots)
}

/// Whether the program did it.
pub async fn ask(program: &Path, ask: Ask) -> bool {
    let done = async {
        let mut s = UnixStream::connect(program).await?;
        s.write_all(ask.line().as_bytes()).await?;
        let mut answer = Vec::new();
        s.take(64).read_to_end(&mut answer).await?;
        std::io::Result::Ok(answer == b"ok\n")
    };
    matches!(tokio::time::timeout(TIME, done).await, Ok(Ok(true)))
}

/// Each card that the routers' program names, with whether its router answers.
/// None: it did not say. A word that is none is passed over.
pub async fn routers(socket: &Path) -> Option<HashMap<String, bool>> {
    let line = online::line::<1024>(socket, ROUTER_TIME).await?;
    let mut words = std::str::from_utf8(&line).ok()?.strip_suffix('\n')?.split(' ');
    (words.next() == Some("routers")).then_some(())?;
    let card = |word: &str| {
        let (name, state) = word.split_once('=')?;
        let is_there = match state {
            "answers" => true,
            "silent" => false,
            _ => return None,
        };
        is_name(name).then(|| (name.to_string(), is_there))
    };
    Some(words.filter_map(card).collect())
}

/// Where the watch looks, and whom it asks.
struct Places {
    sys: PathBuf,
    files: PathBuf,
    program: PathBuf,
    router: PathBuf,
    /// The veth ends of the tests are cards too.
    is_test: bool,
}

/// For as long as the service runs. `socket`: the bus's. `said` hears what the
/// cables come to, from the first look that says it.
pub async fn run(bus: Connection, socket: &str, said: Sender<Option<Wired>>) {
    // On a connection of its own, on which nothing is asked: the library reads
    // no more of one whose queue is full, answers and calls included.
    let listening = match UnixStream::connect(socket).await {
        Ok(stream) => zbus::connection::Builder::unix_stream(stream).build().await.ok(),
        Err(_) => None,
    };
    let rule = MatchRule::builder().msg_type(zbus::message::Type::Signal).sender(NAME).and_then(|r| r.interface("org.freedesktop.DBus.Properties"));
    let heard = match (&listening, rule) {
        (Some(listening), Ok(rule)) => MessageStream::for_match_rule(rule.build(), listening, Some(QUEUE)).await.ok(),
        _ => None,
    };
    if heard.is_none() {
        rouge_peer::log!("rouge-network: not told when a cable changes: looked at every {} s", POLL.as_secs());
    }
    let places = Places { sys: SYS.into(), files: FILES.into(), program: PROGRAM.into(), router: ROUTER.into(), is_test: std::env::var_os("ROUGE_CABLE_TEST").is_some() };
    watch(bus, places, heard, said).await
}

async fn watch(bus: Connection, places: Places, mut heard: Option<MessageStream>, said: Sender<Option<Wired>>) {
    let mut cables = Cables::default();
    let mut wires = Wires::default();
    let mut silent = Silent::default();
    let mut router_due = Instant::now();
    let mut router_missed = 0;
    let mut is_told = false;
    loop {
        // None: until something is heard.
        let mut wake = heard.is_none().then(|| Instant::now() + POLL);
        let look = match cards(&bus, &places.sys, places.is_test).await {
            // What is said of them does not wait for the files.
            Some(look) => {
                let wired = Some(wires.look(&look));
                said.send_if_modified(|said| std::mem::replace(said, wired) != *said);
                slots(&places.files).map(|slots| (look, slots))
            }
            None => None,
        };
        match look {
            Some((look, slots)) => {
                is_told = false;
                // A router is watched only where one can be: IPv4, on a cable that is in.
                let is_watched = look.cards.iter().any(|c| c.has_carrier && c.has_v4());
                if !is_watched {
                    silent.look(None);
                } else if Instant::now() >= router_due {
                    router_due = Instant::now() + ROUTER_EVERY;
                    let found = routers(&places.router).await;
                    router_missed = if found.is_some() { 0 } else { router_missed + 1 };
                    if router_missed == 3 {
                        rouge_peer::log!("rouge-network: the program that looks at the routers does not answer");
                    }
                    silent.look(found);
                }
                for what in cables.step(Instant::now(), &look, &slots, &silent.cards()) {
                    let is_done = ask(&places.program, what).await;
                    cables.answered(Instant::now(), what, is_done, &look.cards);
                }
                let poll = look.cards.iter().any(|c| c.has_carrier).then(|| Instant::now() + POLL);
                wake = [wake, cables.wake(Instant::now()), poll, is_watched.then_some(router_due)].into_iter().flatten().min();
            }
            None => {
                wake = Some(Instant::now() + POLL);
                if !is_told {
                    is_told = true;
                    rouge_peer::log!("rouge-network: how the cables are cannot be read");
                }
            }
        }
        // Never at once: whatever is late is tried a little later again.
        let wake = wake.map(|at| at.max(Instant::now() + GATHER));
        let message = async {
            match &mut heard {
                Some(stream) => matches!(stream.next().await, Some(Ok(_))),
                None => std::future::pending().await,
            }
        };
        tokio::select! {
            is_heard = message => {
                if !is_heard {
                    heard = None;
                    continue;
                }
                tokio::time::sleep(GATHER).await;
                // What came meanwhile is one look. An end or an error is the last.
                let mut is_over = false;
                if let Some(stream) = &mut heard {
                    for _ in 0..DRAIN {
                        match tokio::time::timeout(Duration::ZERO, stream.next()).await {
                            Ok(Some(Ok(_))) => {}
                            Ok(_) => {
                                is_over = true;
                                break;
                            }
                            Err(_) => break,
                        }
                    }
                }
                if is_over {
                    heard = None;
                }
            }
            () = tokio::time::sleep_until(wake.unwrap_or_else(Instant::now)), if wake.is_some() => {}
        }
    }
}

#[cfg(test)]
mod tests;
