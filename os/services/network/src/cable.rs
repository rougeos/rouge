// SPDX-License-Identifier: GPL-3.0-only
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

use crate::messages::Cable;

/// The places of rouge-cable-write.
pub const SLOTS: usize = 8;
/// When an address is asked for again, after the cable went in (a switch that
/// opens its port late), and until when. Not early: each asking begins anew, so
/// an answer that is on its way is lost (specs/42-networks.md, section 2.2).
pub(crate) const AGAIN_AT: &[u64] = &[30, 44];
const AGAIN_UNTIL: Duration = Duration::from_secs(45);
/// Silent for this long, then the card asks again.
const SILENT_FOR: Duration = Duration::from_secs(60);
/// After an asking that was refused: the program's shortest limit.
const RETRY: Duration = Duration::from_secs(3);
/// So many looks at the routers may miss a silent one before it is forgotten:
/// the kernel throws away what it looked for in vain.
const MISSES: u8 = 3;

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
    pub fn has_v4(&self) -> bool {
        self.addresses.iter().any(IpAddr::is_ipv4)
    }
}

/// The wired cards of one look, and the links that may be cards and could not
/// be read: nothing is taken from those.
#[derive(Debug, Default)]
pub struct Look {
    pub cards: Vec<Card>,
    pub unread: HashSet<String>,
}

/// What the cables come to, as the state file says them (com.rougeos.Network).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Wired {
    /// The furthest of the cards: joined is one with an address that reaches
    /// further than its cable.
    pub cable: Cable,
    /// Of each cable that is joined: another one after each time.
    pub joins: Vec<String>,
}

impl Default for Wired {
    fn default() -> Wired {
        Wired { cable: Cable::None, joins: Vec::new() }
    }
}

/// Each card's part of that, over the looks: one that cannot be read keeps its
/// own.
#[derive(Default)]
pub struct Wires {
    cards: HashMap<String, (u32, Cable, Option<u64>)>,
    joined: u64,
}

impl Wires {
    pub fn look(&mut self, look: &Look) -> Wired {
        self.cards.retain(|name, _| look.unread.contains(name) || look.cards.iter().any(|c| c.name == *name));
        for card in &look.cards {
            let far = match (card.has_carrier, card.addresses.is_empty()) {
                (false, _) => Cable::Unplugged,
                (true, true) => Cable::Joining,
                (true, false) => Cable::Joined,
            };
            let before = self.cards.get(&card.name).filter(|(number, ..)| *number == card.number).and_then(|c| c.2);
            let join = (far == Cable::Joined).then(|| {
                before.unwrap_or_else(|| {
                    self.joined += 1;
                    self.joined
                })
            });
            self.cards.insert(card.name.clone(), (card.number, far, join));
        }
        let mut joins: Vec<u64> = self.cards.values().filter_map(|c| c.2).collect();
        joins.sort_unstable();
        Wired { cable: self.cards.values().map(|c| c.1).max().unwrap_or(Cable::None), joins: joins.iter().map(|j| format!("cable {j}")).collect() }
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

/// The cards whose router does not answer, over several looks of rouge-online
/// (`router`), each with how many looks have not named it since.
#[derive(Default)]
pub struct Silent(HashMap<String, u8>);

impl Silent {
    /// One look: each card that it names, with whether its router answers.
    /// None: no look, and then nothing is known.
    pub fn look(&mut self, found: Option<HashMap<String, bool>>) {
        let Some(found) = found else { return self.0.clear() };
        self.0.retain(|name, misses| {
            *misses += 1;
            found.contains_key(name) || *misses < MISSES
        });
        for (name, is_there) in found {
            if is_there {
                self.0.remove(&name);
            } else {
                self.0.insert(name, 0);
            }
        }
    }

    pub fn cards(&self) -> HashSet<String> {
        self.0.keys().cloned().collect()
    }
}

#[derive(Default)]
struct Track {
    /// Another number under the same name is another card.
    number: u32,
    /// When the cable went in; None: it is out.
    plugged: Option<Instant>,
    /// How many of AGAIN_AT are over.
    tried: usize,
    has_place: bool,
    /// What the card's file was last written for.
    written: Option<(usize, Vec<IpAddr>)>,
    /// New addresses wait to be written while IPv4 is being fetched.
    is_waiting: bool,
    /// Since when the router has not answered.
    silent_since: Option<Instant>,
    /// The card has been asked again for this silence.
    is_asked: bool,
    /// Nothing is asked for this card before.
    not_before: Option<Instant>,
}

impl Track {
    fn again_due(&self) -> Option<Instant> {
        Some(self.plugged? + Duration::from_secs(*AGAIN_AT.get(self.tried)?))
    }
}

#[derive(Default)]
pub struct Cables {
    tracks: HashMap<String, Track>,
    /// A place whose freeing was refused is not asked for before.
    free_not_before: [Option<Instant>; SLOTS],
    /// A place became free: there may be a card that waits for one.
    look_again: Option<Instant>,
}

impl Cables {
    /// What should be asked now. `slots`: whose each of the eight places is, as
    /// the files say, place 1 first. `silent`: the cards whose router does not
    /// answer.
    pub fn step(&mut self, now: Instant, look: &Look, slots: &[Option<String>; SLOTS], silent: &HashSet<String>) -> Vec<Ask> {
        let Look { cards, unread } = look;
        let mut asks = Vec::new();
        self.look_again = None;
        self.tracks.retain(|name, _| unread.contains(name) || cards.iter().any(|c| c.name == *name));
        let mut taken = [false; SLOTS];
        for (i, of) in slots.iter().enumerate() {
            // A place that is being freed is taken until a look shows it empty.
            taken[i] = of.is_some();
            match of {
                // A card that is gone, or has another name now.
                Some(name) if !unread.contains(name) && cards.iter().all(|c| c.name != *name) => {
                    if self.free_not_before[i].is_none_or(|until| until <= now) {
                        self.free_not_before[i] = None;
                        asks.push(Ask::Free { slot: i + 1 });
                    }
                }
                _ => self.free_not_before[i] = None,
            }
        }
        for card in cards {
            let track = self.tracks.entry(card.name.clone()).or_default();
            if track.number != card.number {
                *track = Track { number: card.number, ..Track::default() };
            }
            if !card.has_carrier {
                track.plugged = None;
                track.tried = 0;
            } else if track.plugged.is_none() {
                track.plugged = Some(now);
            }
            if card.has_carrier && card.has_v4() && silent.contains(&card.name) {
                track.silent_since.get_or_insert(now);
            } else {
                // It answers: the next silence is a new one.
                track.silent_since = None;
                track.is_asked = false;
            }
            // Its place is its own, also while nothing is asked for it.
            let has = slots.iter().position(|of| of.as_ref() == Some(&card.name)).map(|i| i + 1);
            let slot = has.or_else(|| taken.iter().position(|taken| !taken).map(|i| i + 1));
            track.has_place = slot.is_some();
            // A ninth card has no place: networkd's general file is enough.
            let Some(slot) = slot else { continue };
            taken[slot - 1] = true;
            if track.not_before.is_some_and(|until| until > now) {
                continue;
            }
            track.not_before = None;
            // A moment that has come is over, whether it is used or not. An
            // address, of either family, says that the port is open: networkd
            // does the rest.
            let mut is_due = false;
            while track.again_due().is_some_and(|due| due <= now) {
                track.tried += 1;
                is_due = card.addresses.is_empty() && track.plugged.is_some_and(|plugged| now <= plugged + AGAIN_UNTIL);
            }
            if !card.addresses.is_empty() {
                track.tried = AGAIN_AT.len();
            }
            // A card's file that is written anew has networkd begin anew: not for
            // an address that comes while IPv4 is being fetched.
            let is_new = has.is_none() || !matches!(&track.written, Some((of, _)) if *of == slot);
            let is_changed = track.written.as_ref().is_none_or(|(_, addresses)| *addresses != card.addresses);
            track.is_waiting = !is_new && is_changed && !card.has_v4() && track.plugged.is_some_and(|plugged| now < plugged + AGAIN_UNTIL);
            if is_new || is_changed && !track.is_waiting {
                asks.push(Ask::Give { card: card.number, slot });
            } else if !track.is_asked && track.silent_since.is_some_and(|since| now >= since + SILENT_FOR) || is_due {
                asks.push(Ask::Again { card: card.number });
            }
        }
        asks
    }

    /// When to look again though nothing is heard. After the answers.
    pub fn wake(&self, now: Instant) -> Option<Instant> {
        let of_card = |t: &Track| {
            if let Some(until) = t.not_before.filter(|until| *until > now) {
                return Some(until);
            }
            if !t.has_place {
                return None;
            }
            let router = t.silent_since.filter(|_| !t.is_asked).map(|since| since + SILENT_FOR);
            let waiting = t.plugged.filter(|_| t.is_waiting).map(|plugged| plugged + AGAIN_UNTIL);
            [t.again_due(), router, waiting].into_iter().flatten().min()
        };
        self.tracks.values().filter_map(of_card).chain(self.free_not_before.into_iter().flatten()).chain(self.look_again).min()
    }

    /// How an asking ended. `cards`: as they were for `step`.
    pub fn answered(&mut self, now: Instant, ask: Ask, is_done: bool, cards: &[Card]) {
        let number = match ask {
            Ask::Give { card, .. } | Ask::Again { card } => card,
            Ask::Free { slot } => {
                if is_done {
                    self.look_again = Some(now);
                } else {
                    self.free_not_before[slot - 1] = Some(now + RETRY);
                }
                return;
            }
        };
        let Some(card) = cards.iter().find(|c| c.number == number) else { return };
        let Some(track) = self.tracks.get_mut(&card.name) else { return };
        if !is_done {
            track.not_before = Some(now + RETRY);
            // A moment whose asking was refused is not over.
            if matches!(ask, Ask::Again { .. }) {
                track.tried = track.tried.saturating_sub(1);
            }
        } else if let Ask::Give { slot, .. } = ask {
            track.written = Some((slot, card.addresses.clone()));
        } else if track.silent_since.is_some_and(|since| now >= since + SILENT_FOR) {
            track.is_asked = true;
        }
    }
}

#[cfg(test)]
mod tests;
