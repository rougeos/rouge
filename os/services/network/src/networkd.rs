// SPDX-License-Identifier: MIT
//! The talking for cable.rs: what networkd says of the links, whose each place
//! is, and the asking of rouge-cable-write. Only where this computer's cables
//! are networkd's.
//!
//! What networkd says holds what strangers sent. It is read into the few
//! fields below, the rest is passed over, and none of it is logged.

use std::collections::HashSet;
use std::net::IpAddr;
use std::path::{Path, PathBuf};
use std::time::Duration;

use futures_lite::StreamExt;
use serde::Deserialize;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::UnixStream;
use tokio::time::Instant;
use zbus::{Connection, MatchRule, MessageStream};

use crate::cable::{Ask, Cables, Card, SLOTS};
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
/// Most cards that are looked at.
const CARDS: usize = 64;
/// Looked at again though nothing is heard, while a card has a carrier:
/// networkd says nothing when an address takes the place of one of the same
/// kind. With no carrier there is nothing that is not told. The routers are
/// asked about as often, at the same wake-up.
const POLL: Duration = Duration::from_secs(15);
/// Which routers do not answer (os/services/online).
const ROUTER: &str = "/run/rouge-online/router";
/// What happens at once is several messages.
const GATHER: Duration = Duration::from_millis(200);

#[derive(Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
struct Link {
    name: String,
    r#type: String,
    kind: Option<String>,
    carrier_state: String,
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

/// The wired cards, in the order of their numbers. None: networkd does not say
/// how each of them is, so nothing may be taken from any of them.
///
/// Only a link with a device behind it is asked about, so that the links of
/// containers cost nothing. `is_test`: the veth ends of the tests too.
pub async fn cards(bus: &Connection, sys: &Path, is_test: bool) -> Option<Vec<Card>> {
    let links = call(bus, "ListLinks", &()).await.ok()?;
    let mut links: Vec<(i32, String, zbus::zvariant::OwnedObjectPath)> = links.body().deserialize().ok()?;
    links.retain(|(_, name, _)| is_name(name) && name != "lo" && (is_test || sys.join(name).join("device").exists()));
    links.sort_by_key(|(number, ..)| *number);
    let mut cards = Vec::new();
    for (number, ..) in links.into_iter().take(CARDS) {
        match call(bus, "DescribeLink", &(number,)).await {
            Ok(reply) => {
                let described = reply.body().deserialize::<String>().ok()?;
                cards.extend(card(number.try_into().ok()?, &described).ok()?);
            }
            Err(Fault::Gone) => {}
            Err(Fault::Unknown) => return None,
        }
    }
    Some(cards)
}

/// Whose each of the eight places is, as the files say.
pub fn slots(files: &Path) -> [Option<String>; SLOTS] {
    std::array::from_fn(|i| {
        let text = std::fs::read_to_string(files.join(format!("50-rouge-cable-{}.network.d/10-rouge.conf", i + 1))).ok()?;
        text.lines().filter_map(|l| l.strip_prefix("Name=")).rfind(|n| !n.is_empty()).map(String::from)
    })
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

/// The cards whose router does not answer. None: not known.
pub async fn silent(socket: &Path) -> Option<HashSet<String>> {
    let line = online::line::<512>(socket).await?;
    let mut words = std::str::from_utf8(&line).ok()?.strip_suffix('\n')?.split(' ');
    (words.next() == Some("silent")).then_some(())?;
    words.map(|name| is_name(name).then(|| name.to_string())).collect()
}

/// For as long as the service runs.
pub async fn run(bus: Connection) {
    let rule = MatchRule::builder().msg_type(zbus::message::Type::Signal).sender(NAME).and_then(|r| r.interface("org.freedesktop.DBus.Properties"));
    let heard = match rule {
        Ok(rule) => MessageStream::for_match_rule(rule.build(), &bus, None).await.ok(),
        Err(_) => None,
    };
    if heard.is_none() {
        rouge_peer::log!("rouge-network: not told when a cable changes: looked at every {} s", POLL.as_secs());
    }
    watch(bus, PathBuf::from(FILES), PathBuf::from(PROGRAM), PathBuf::from(ROUTER), heard).await
}

async fn watch(bus: Connection, files: PathBuf, program: PathBuf, router: PathBuf, mut heard: Option<MessageStream>) {
    let mut cables = Cables::default();
    let mut silent_now = HashSet::new();
    let mut router_due = Instant::now();
    let mut is_told = false;
    loop {
        // None: until something is heard.
        let mut wake = heard.is_none().then(|| Instant::now() + POLL);
        match cards(&bus, Path::new(SYS), std::env::var_os("ROUGE_CABLE_TEST").is_some()).await {
            Some(cards) => {
                is_told = false;
                // A router is watched only where one can be: IPv4, on a cable that is in.
                let is_watched = cards.iter().any(|c| c.has_carrier && c.addresses.iter().any(IpAddr::is_ipv4));
                if !is_watched {
                    silent_now.clear();
                } else if Instant::now() >= router_due {
                    router_due = Instant::now() + POLL;
                    // Not known: as it was.
                    if let Some(found) = silent(&router).await {
                        silent_now = found;
                    }
                }
                let (asks, at) = cables.step(Instant::now(), &cards, &slots(&files), &silent_now);
                for what in asks {
                    let is_done = ask(&program, what).await;
                    cables.answered(Instant::now(), what, is_done, &cards);
                }
                let poll = cards.iter().any(|c| c.has_carrier).then(|| Instant::now() + POLL);
                wake = [wake, at, poll, is_watched.then_some(router_due)].into_iter().flatten().min();
            }
            None => {
                wake = Some(Instant::now() + POLL);
                if !is_told {
                    is_told = true;
                    rouge_peer::log!("rouge-network: networkd does not say how the cables are");
                }
            }
        }
        // Never at once: whatever is late is tried a little later again.
        let wake = wake.map(|at| at.max(Instant::now() + GATHER));
        let message = async {
            match &mut heard {
                Some(stream) => stream.next().await.is_some(),
                None => std::future::pending().await,
            }
        };
        tokio::select! {
            more = message => {
                if !more {
                    heard = None;
                }
                tokio::time::sleep(GATHER).await;
                // What came meanwhile is one look.
                while let Some(stream) = &mut heard {
                    if tokio::time::timeout(Duration::ZERO, stream.next()).await.is_err() {
                        break;
                    }
                }
            }
            () = tokio::time::sleep_until(wake.unwrap_or_else(Instant::now)), if wake.is_some() => {}
        }
    }
}

#[cfg(test)]
mod tests;
