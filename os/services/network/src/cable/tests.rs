// SPDX-License-Identifier: GPL-3.0-only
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
    unread: HashSet<String>,
}

impl Bed {
    fn new() -> Bed {
        Bed { cables: Cables::default(), start: Instant::now(), slots: Default::default(), silent: HashSet::new(), unread: HashSet::new() }
    }

    /// Steps at `second`, and answers each asking as the program would that
    /// does everything it is asked.
    fn at(&mut self, second: u64, cards: &[Card]) -> Vec<Ask> {
        self.step(second, cards, true)
    }

    fn step(&mut self, second: u64, cards: &[Card], is_done: bool) -> Vec<Ask> {
        let now = self.start + Duration::from_secs(second);
        let look = Look { cards: cards.to_vec(), unread: self.unread.clone() };
        let asks = self.cables.step(now, &look, &self.slots, &self.silent);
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
fn a_cable_with_no_address_is_asked_again_late_and_twice() {
    let mut bed = Bed::new();
    let cards = [card(2, "enp1", true, &[])];
    let asked: Vec<u64> = (0u64..80).filter(|s| bed.at(*s, &cards).contains(&Ask::Again { card: 2 })).collect();
    assert_eq!(asked, [30, 44]);
    // Out and in: it begins anew.
    bed.at(80, &[card(2, "enp1", false, &[])]);
    let asked: Vec<u64> = (81u64..130).filter(|s| bed.at(*s, &cards).contains(&Ask::Again { card: 2 })).collect();
    assert_eq!(asked, [111, 125]);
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

/// The second at which to look again.
fn wake(bed: &Bed, second: u64) -> Option<u64> {
    bed.cables.wake(bed.start + Duration::from_secs(second)).map(|at| (at - bed.start).as_secs())
}

#[test]
fn when_to_look_again_is_known_after_the_answers() {
    let mut bed = Bed::new();
    let cards = [card(2, "enp1", true, &[])];
    bed.at(0, &cards);
    assert_eq!(wake(&bed, 0), Some(AGAIN_AT[0]));
    // A card with no cable that is refused: nothing else would wake.
    let mut bed = Bed::new();
    bed.step(0, &[card(2, "enp1", false, &[])], false);
    assert_eq!(wake(&bed, 0), Some(3));
    // A refused freeing.
    let mut bed = Bed::new();
    bed.slots[0] = Some("enp1".into());
    assert_eq!(bed.step(0, &[], false), [Ask::Free { slot: 1 }]);
    assert_eq!((bed.at(1, &[]), wake(&bed, 1)), (vec![], Some(3)));
    assert_eq!((bed.at(3, &[]), wake(&bed, 3)), (vec![Ask::Free { slot: 1 }], Some(3)));
    assert_eq!((bed.at(4, &[]), wake(&bed, 4)), (vec![], None));
}

#[test]
fn a_place_is_kept_by_a_card_that_waits_and_by_one_that_cannot_be_read() {
    let mut bed = Bed::new();
    let cards: Vec<_> = (0..9).map(|n| card(n + 2, &format!("enp{n}"), true, &[V4])).collect();
    bed.step(0, &cards[..1], false);
    assert_eq!(bed.at(1, &cards).iter().filter(|a| matches!(a, Ask::Give { slot: 1, .. })).count(), 0);
    assert_eq!(bed.at(3, &cards), [Ask::Give { card: 2, slot: 1 }]);
    bed.unread.insert("enp0".into());
    assert_eq!(bed.at(4, &cards[1..]), []);
    bed.unread.clear();
    // Freed, and given only when a look shows the place empty.
    assert_eq!(bed.at(5, &cards[1..]), [Ask::Free { slot: 1 }]);
    assert_eq!(wake(&bed, 5), Some(5));
    assert_eq!(bed.at(6, &cards[1..]), [Ask::Give { card: 10, slot: 1 }]);
}

#[test]
fn another_number_under_the_same_name_is_a_new_card() {
    let mut bed = Bed::new();
    let old = [card(2, "enp1", true, &[V4])];
    bed.at(0, &old);
    assert_eq!(bed.at(1, &[card(3, "enp1", true, &[V4])]), [Ask::Give { card: 3, slot: 1 }]);
}

#[test]
fn an_address_that_comes_before_ipv4_waits_and_ends_the_asking() {
    let mut bed = Bed::new();
    bed.at(0, &[card(2, "enp1", true, &[])]);
    let six = [card(2, "enp1", true, &[V6])];
    assert!((1u64..45).all(|s| bed.at(s, &six).is_empty()));
    assert_eq!(wake(&bed, 44), Some(45));
    assert_eq!(bed.at(45, &six), [Ask::Give { card: 2, slot: 1 }]);
    assert!((46u64..90).all(|s| bed.at(s, &six).is_empty()));
}

#[test]
fn a_silent_router_is_forgotten_when_it_answers_or_is_not_named_three_times() {
    let mut silent = Silent::default();
    let found = |names: &[(&str, bool)]| Some(names.iter().map(|(n, is)| (n.to_string(), *is)).collect::<HashMap<_, _>>());
    let is_silent = |silent: &Silent| silent.cards().contains("a");
    silent.look(found(&[("a", false)]));
    silent.look(found(&[]));
    silent.look(found(&[]));
    assert!(is_silent(&silent));
    silent.look(found(&[]));
    assert!(!is_silent(&silent));
    for other in [found(&[("a", true)]), None] {
        silent.look(found(&[("a", false)]));
        silent.look(other);
        assert!(!is_silent(&silent));
    }
}

#[test]
fn a_refused_asking_for_a_silent_router_is_tried_again() {
    let mut bed = Bed::new();
    let cards = [card(2, "enp1", true, &[V4])];
    bed.at(0, &cards);
    bed.silent.insert("enp1".into());
    bed.at(1, &cards);
    assert_eq!(bed.step(61, &cards, false), [Ask::Again { card: 2 }]);
    assert_eq!(bed.at(64, &cards), [Ask::Again { card: 2 }]);
    assert_eq!(bed.at(65, &cards), []);
}

#[test]
fn the_word_is_the_furthest_card_s_and_each_join_is_another() {
    let mut wires = Wires::default();
    let mut look = |cards: &[Card], unread: &[&str]| {
        let wired = wires.look(&Look { cards: cards.to_vec(), unread: unread.iter().map(|n| n.to_string()).collect() });
        (wired.cable, wired.joins)
    };
    assert_eq!(look(&[], &[]), (Cable::None, vec![]));
    let out = card(2, "enp1", false, &[]);
    assert_eq!(look(std::slice::from_ref(&out), &[]), (Cable::Unplugged, vec![]));
    assert_eq!(look(&[out.clone(), card(3, "enp2", true, &[])], &[]).0, Cable::Joining);
    let joined = card(3, "enp2", true, &[V6]);
    let (cable, first) = look(&[out.clone(), joined.clone()], &[]);
    assert_eq!((cable, first.len()), (Cable::Joined, 1));
    // More addresses are no other join, and a card that cannot be read stays.
    assert_eq!(look(&[out.clone(), card(3, "enp2", true, &[V6, V4])], &[]).1, first);
    assert_eq!(look(std::slice::from_ref(&out), &["enp2"]), (Cable::Joined, first.clone()));
    look(&[out.clone(), card(3, "enp2", false, &[])], &[]);
    let (_, again) = look(&[out, joined], &[]);
    assert!(again.len() == 1 && again != first);
}
