// SPDX-License-Identifier: MIT
//! What is asked for which cable, and when.

use super::*;

const V4: &str = "10.0.0.5";
const V6: &str = "fd00::5";

fn card(number: u32, name: &str, has_carrier: bool, addresses: &[&str]) -> Card {
    Card { number, name: name.into(), has_carrier, addresses: addresses.iter().map(|a| a.parse().unwrap()).collect() }
}

struct Bed {
    cables: Cables,
    start: Instant,
    slots: [Option<String>; SLOTS],
    silent: HashSet<String>,
}

impl Bed {
    fn new() -> Bed {
        Bed { cables: Cables::default(), start: Instant::now(), slots: Default::default(), silent: HashSet::new() }
    }

    /// Steps at `second`, and answers each asking as the program would that
    /// does everything it is asked.
    fn at(&mut self, second: u64, cards: &[Card]) -> Vec<Ask> {
        self.step(second, cards, true)
    }

    fn step(&mut self, second: u64, cards: &[Card], is_done: bool) -> Vec<Ask> {
        let now = self.start + Duration::from_secs(second);
        let (asks, _) = self.cables.step(now, cards, &self.slots, &self.silent);
        for ask in &asks {
            self.cables.answered(now, *ask, is_done, cards);
            match *ask {
                Ask::Give { card, slot } if is_done => self.slots[slot - 1] = cards.iter().find(|c| c.number == card).map(|c| c.name.clone()),
                Ask::Free { slot } if is_done => self.slots[slot - 1] = None,
                _ => {}
            }
        }
        asks
    }
}

#[test]
fn a_card_gets_a_place_and_is_written_again_when_its_addresses_change() {
    let mut bed = Bed::new();
    let cards = [card(2, "enp1", true, &[])];
    assert_eq!(bed.at(0, &cards), [Ask::Give { card: 2, slot: 1 }]);
    assert_eq!(bed.at(1, &cards), []);
    let cards = [card(2, "enp1", true, &[V4])];
    assert_eq!(bed.at(2, &cards), [Ask::Give { card: 2, slot: 1 }]);
    assert_eq!(bed.at(3, &cards), []);
    let cards = [card(2, "enp1", true, &[V4, V6])];
    assert_eq!(bed.at(4, &cards), [Ask::Give { card: 2, slot: 1 }]);
}

#[test]
fn two_cards_two_places_and_a_card_that_goes_leaves_its_own() {
    let mut bed = Bed::new();
    let both = [card(2, "enp1", true, &[V4]), card(3, "enp2", true, &[V4])];
    assert_eq!(bed.at(0, &both), [Ask::Give { card: 2, slot: 1 }, Ask::Give { card: 3, slot: 2 }]);
    assert_eq!(bed.at(1, &both[1..]), [Ask::Free { slot: 1 }]);
    // The next one takes the free place.
    let other = [both[1].clone(), card(4, "enp3", true, &[])];
    assert_eq!(bed.at(2, &other), [Ask::Give { card: 4, slot: 1 }]);
}

#[test]
fn a_ninth_card_has_no_place() {
    let mut bed = Bed::new();
    let cards: Vec<_> = (0..10).map(|n| card(n + 2, &format!("enp{n}"), true, &[V4])).collect();
    let asks = bed.at(0, &cards);
    assert_eq!(asks.len(), SLOTS);
    assert_eq!(asks[7], Ask::Give { card: 9, slot: 8 });
}

#[test]
fn a_cable_with_no_address_is_asked_again_every_4_s_until_45_s() {
    let mut bed = Bed::new();
    let cards = [card(2, "enp1", true, &[])];
    let asked: Vec<u64> = (0u64..80).filter(|s| bed.at(*s, &cards).contains(&Ask::Again { card: 2 })).collect();
    assert_eq!(asked, [4, 8, 12, 16, 20, 24, 28, 32, 36, 40, 44]);
    // Out and in: it begins anew.
    bed.at(80, &[card(2, "enp1", false, &[])]);
    let asked: Vec<u64> = (81u64..90).filter(|s| bed.at(*s, &cards).contains(&Ask::Again { card: 2 })).collect();
    assert_eq!(asked, [85, 89]);
}

#[test]
fn not_again_once_there_is_an_ipv4_address_nor_with_no_cable() {
    let mut bed = Bed::new();
    bed.at(0, &[card(2, "enp1", true, &[])]);
    let joined = [card(2, "enp1", true, &[V4])];
    assert!((1u64..60).all(|s| !bed.at(s, &joined).contains(&Ask::Again { card: 2 })));
    assert!((61u64..90).all(|s| !bed.at(s, &[card(3, "enp2", false, &[])]).iter().any(|a| matches!(a, Ask::Again { .. }))));
}

#[test]
fn a_router_that_is_silent_for_a_minute_is_asked_once_until_it_answered() {
    let mut bed = Bed::new();
    let cards = [card(2, "enp1", true, &[V4])];
    bed.at(0, &cards);
    bed.silent.insert("enp1".into());
    let again = |bed: &mut Bed, from, to| (from..to).filter(|s| bed.at(*s, &cards).contains(&Ask::Again { card: 2 })).collect::<Vec<u64>>();
    assert_eq!(again(&mut bed, 1, 200), [61]);
    bed.silent.clear();
    assert_eq!(again(&mut bed, 200, 210), Vec::<u64>::new());
    bed.silent.insert("enp1".into());
    assert_eq!(again(&mut bed, 210, 400), [270]);
    // A silence that ends before the minute is over is none.
    bed.silent.clear();
    assert_eq!(again(&mut bed, 400, 410), Vec::<u64>::new());
    bed.silent.insert("enp1".into());
    assert_eq!(again(&mut bed, 410, 440), Vec::<u64>::new());
    bed.silent.clear();
    assert_eq!(again(&mut bed, 440, 600), Vec::<u64>::new());
}

#[test]
fn a_refusal_is_tried_again_after_a_while() {
    let mut bed = Bed::new();
    let cards = [card(2, "enp1", true, &[V4])];
    let give = Ask::Give { card: 2, slot: 1 };
    assert_eq!(bed.step(0, &cards, false), [give]);
    assert_eq!(bed.step(1, &cards, false), []);
    assert_eq!(bed.step(3, &cards, true), [give]);
    assert_eq!(bed.step(4, &cards, true), []);
}

#[test]
fn what_is_said() {
    assert_eq!(Ask::Give { card: 2, slot: 1 }.line(), "give 2 1\n");
    assert_eq!(Ask::Again { card: 2 }.line(), "again 2\n");
    assert_eq!(Ask::Free { slot: 8 }.line(), "free 8\n");
}
