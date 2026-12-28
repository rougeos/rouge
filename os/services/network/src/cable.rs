// SPDX-License-Identifier: MIT
//! The wired cards of a computer whose cables are networkd's
//! (specs/42-networks.md, section 2.2): which card has which place, when
//! networkd is asked for an address again, and when a router has stopped
//! answering. This file decides and asks nothing itself: what is read and
//! said is in networkd.rs.
//!
//! What it wants done is asked of rouge-cable-write, which reads the card for
//! itself. So a mistake here can put a card in the wrong place or ask too
//! often, within that program's limits, and no more.

use std::collections::{HashMap, HashSet};
use std::net::IpAddr;
use std::time::Duration;

use tokio::time::Instant;

/// The places of rouge-cable-write.
pub const SLOTS: usize = 8;
/// How long after a cable is plugged in the first asking again comes, how far
/// apart they are, and until when (a switch that opens its port late).
const AGAIN_AFTER: Duration = Duration::from_secs(4);
const AGAIN_UNTIL: Duration = Duration::from_secs(45);
/// Silent for this long, then the card asks again.
const SILENT_FOR: Duration = Duration::from_secs(60);
/// After an asking that was refused: the program's shortest limit.
const RETRY: Duration = Duration::from_secs(3);

/// A wired card, as networkd says it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Card {
    pub number: u32,
    pub name: String,
    pub has_carrier: bool,
    /// Those that are good beyond its cable.
    pub addresses: Vec<IpAddr>,
}

impl Card {
    fn has_v4(&self) -> bool {
        self.addresses.iter().any(IpAddr::is_ipv4)
    }
}

/// What rouge-cable-write is asked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ask {
    Give { card: u32, slot: usize },
    Again { card: u32 },
    Free { slot: usize },
}

impl Ask {
    pub fn line(self) -> String {
        match self {
            Ask::Give { card, slot } => format!("give {card} {slot}\n"),
            Ask::Again { card } => format!("again {card}\n"),
            Ask::Free { slot } => format!("free {slot}\n"),
        }
    }
}

/// What the router's entry says of a card (rouge-online, `router`).
#[derive(Default)]
struct Router {
    /// Since when it has not answered.
    silent_since: Option<Instant>,
    /// The card has been asked again for this silence.
    is_asked: bool,
}

#[derive(Default)]
struct Track {
    /// When the cable went in; None: it is out.
    plugged: Option<Instant>,
    /// The next asking again while there is no IPv4 address.
    again: Option<Instant>,
    /// What the card's file was last written for.
    written: Option<(usize, Vec<IpAddr>)>,
    router: Router,
    /// Nothing is asked for this card before.
    not_before: Option<Instant>,
}

#[derive(Default)]
pub struct Cables {
    tracks: HashMap<String, Track>,
}

impl Cables {
    /// What should be asked now, and when to look again though nothing is
    /// heard. `slots`: whose each of the eight places is, as the files say,
    /// place 1 first. `silent`: the cards whose router does not answer.
    pub fn step(&mut self, now: Instant, cards: &[Card], slots: &[Option<String>; SLOTS], silent: &HashSet<String>) -> (Vec<Ask>, Option<Instant>) {
        let mut asks = Vec::new();
        self.tracks.retain(|name, _| cards.iter().any(|c| c.name == *name));
        let mut taken = [false; SLOTS];
        for (i, of) in slots.iter().enumerate() {
            match of {
                // A card that is gone, or has another name now.
                Some(name) if cards.iter().all(|c| c.name != *name) => asks.push(Ask::Free { slot: i + 1 }),
                of => taken[i] = of.is_some(),
            }
        }
        let mut wake: Option<Instant> = None;
        let mut at = |when: Instant| wake = Some(wake.map_or(when, |w| w.min(when)));
        for card in cards {
            let track = self.tracks.entry(card.name.clone()).or_default();
            if !card.has_carrier {
                track.plugged = None;
                track.again = None;
                track.router = Router::default();
            } else if track.plugged.is_none() {
                track.plugged = Some(now);
                track.again = Some(now + AGAIN_AFTER);
            }
            if let Some(until) = track.not_before.filter(|until| *until > now) {
                at(until);
                continue;
            }
            let has = slots.iter().position(|of| of.as_ref() == Some(&card.name)).map(|i| i + 1);
            let slot = has.or_else(|| taken.iter().position(|taken| !taken).map(|i| i + 1));
            // A ninth card has no place: networkd's general file is enough.
            let Some(slot) = slot else { continue };
            taken[slot - 1] = true;
            let wanted = (slot, card.addresses.clone());
            if has.is_none() || track.written.as_ref() != Some(&wanted) {
                asks.push(Ask::Give { card: card.number, slot });
                continue;
            }
            if silent.contains(&card.name) && card.has_v4() {
                let since = *track.router.silent_since.get_or_insert(now);
                if !track.router.is_asked {
                    if now >= since + SILENT_FOR {
                        track.router.is_asked = true;
                        asks.push(Ask::Again { card: card.number });
                        continue;
                    }
                    at(since + SILENT_FOR);
                }
            } else {
                // It answers again: the next silence is a new one.
                track.router = Router::default();
            }
            if let (Some(plugged), Some(again)) = (track.plugged, track.again) {
                if card.has_v4() || again > plugged + AGAIN_UNTIL {
                    track.again = None;
                } else if now >= again {
                    track.again = Some(now + AGAIN_AFTER);
                    asks.push(Ask::Again { card: card.number });
                    at(now + AGAIN_AFTER);
                } else {
                    at(again);
                }
            }
        }
        (asks, wake)
    }

    /// How an asking ended. `cards`: as they were for `step`.
    pub fn answered(&mut self, now: Instant, ask: Ask, is_done: bool, cards: &[Card]) {
        let number = match ask {
            Ask::Give { card, .. } | Ask::Again { card } => card,
            Ask::Free { .. } => return,
        };
        let Some(card) = cards.iter().find(|c| c.number == number) else { return };
        let Some(track) = self.tracks.get_mut(&card.name) else { return };
        match ask {
            Ask::Give { slot, .. } if is_done => track.written = Some((slot, card.addresses.clone())),
            _ if !is_done => track.not_before = Some(now + RETRY),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests;
