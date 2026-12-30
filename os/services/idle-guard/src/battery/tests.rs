// SPDX-License-Identifier: GPL-3.0-only
use std::fs;
use std::path::PathBuf;

use super::*;

/// A tree in the shape of /sys/class/power_supply.
struct Tree(PathBuf);

impl Tree {
    fn new(name: &str) -> Tree {
        let dir = std::env::temp_dir().join(format!("rouge-battery-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        Tree(dir)
    }

    fn supply(&self, name: &str, files: &str) {
        for line in files.split_whitespace() {
            let (file, value) = line.split_once('=').unwrap();
            fs::create_dir_all(self.0.join(name)).unwrap();
            fs::write(self.0.join(name).join(file), value.replace('_', " ") + "\n").unwrap();
        }
    }

    fn charge(&self) -> Option<Charge> {
        charge(&self.0, false)
    }
}

impl Drop for Tree {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

const S: u64 = 1_000_000;

fn at(percent: f64) -> Charge {
    Charge { percent, minutes: None, charger: false, drains: true }
}

#[test]
fn what_a_laptop_says() {
    let d = Tree::new("laptop");
    assert_eq!(d.charge(), None, "a computer with no battery");
    d.supply("AC", "type=Mains online=0");
    d.supply("BAT0", "type=Battery present=1 status=Discharging capacity=4 energy_now=2000000 energy_full=50000000 power_now=10000000");
    assert_eq!(d.charge(), Some(Charge { percent: 4.0, minutes: Some(3), charger: false, drains: true }));
    d.supply("hidpp", "type=Battery scope=Device status=Discharging capacity=1");
    d.supply("ups", "type=UPS status=Discharging capacity=1");
    assert_eq!(d.charge().unwrap().percent, 4.0, "a mouse and a UPS are not the computer's");
    // The minutes are those until it turns itself off: at 5 %, 2 % of 50 Wh.
    d.supply("BAT0", "capacity=5 energy_now=2500000");
    assert_eq!(d.charge().unwrap().minutes, Some(6));
    d.supply("BAT0", "capacity=2 energy_now=1000000");
    assert_eq!(d.charge().unwrap().minutes, Some(0), "at or under OFF");
}

#[test]
fn batteries_that_lie() {
    let d = Tree::new("lies");
    d.supply("BAT0", "type=Battery status=Discharging capacity=0 charge_now=2000000 charge_full=4000000 current_now=0");
    assert_eq!(d.charge(), Some(at(50.0)), "stuck at 0 %; no current is no time");
    d.supply("BAT0", "capacity=60 charge_now=0");
    assert_eq!(d.charge(), Some(at(60.0)), "a counter at 0");
    d.supply("BAT0", "capacity=250 charge_full=0");
    assert_eq!(d.charge(), None, "neither can be read");
}

#[test]
fn two_batteries() {
    let d = Tree::new("two");
    d.supply("BAT0", "type=Battery status=Discharging energy_now=0 energy_full=20000000 power_now=0 capacity=0");
    d.supply("BAT1", "type=Battery status=Discharging energy_now=40000000 energy_full=80000000 power_now=8000000 capacity=50");
    assert_eq!(d.charge().unwrap().percent, 40.0, "by what each holds");
    d.supply("BAT1", "energy_full=zero capacity=nothing");
    assert_eq!(d.charge(), None, "one that cannot be read: nothing is known");
}

/// Two batteries, one that waits and one that is nearly empty.
#[test]
fn one_waits_for_its_turn() {
    for waiting in ["Full", "Not_charging", "Unknown"] {
        let d = Tree::new(&format!("turn-{waiting}"));
        d.supply("BAT0", "type=Battery status=Discharging energy_now=1500000 energy_full=50000000 power_now=10000000");
        d.supply("BAT1", &format!("type=Battery status={waiting} energy_now=50000000 energy_full=50000000 power_now=0"));
        let both = d.charge().unwrap();
        assert!(both.percent == 51.5 && both.minutes == Some(291), "{waiting}: {both:?}");
        d.supply("BAT1", "energy_now=1500000");
        assert_eq!(d.charge().unwrap().percent, 3.0, "{waiting}: both low");
        d.supply("BAT1", "status=Charging");
        assert_eq!(d.charge(), None, "{waiting}: a charger is there, whatever the supplies say");
    }
}

#[test]
fn a_charger_that_gives_too_little() {
    let d = Tree::new("weak");
    let online = || charge(&d.0, true);
    d.supply("BAT0", "type=Battery status=Discharging capacity=3");
    assert_eq!(online(), None, "no rate: it may only say so");
    d.supply("BAT0", "current_now=0");
    assert_eq!(online(), None);
    d.supply("BAT0", "current_now=500000");
    let weak = online().unwrap();
    assert!(weak.charger && weak.percent == 3.0);
    d.supply("BAT0", "status=Not_charging");
    assert_eq!(online(), None);
    let mut r = Rule::default();
    r.step(at(3.0), 0, Some((false, false)));
    assert_eq!(r.step(weak, 10 * S, Some((false, false))), Step::Stay(60 * S), "the charger came: read again");
    assert_eq!(r.step(weak, 69 * S, Some((false, false))), Step::Stay(S));
    assert_eq!(r.step(weak, 70 * S, Some((false, false))), Step::PowerOff(OFF));
    let above = Charge { percent: 4.0, minutes: Some(0), charger: true, drains: true };
    r.woke(80 * S, true, true, None, None, 0);
    assert_eq!(r.step(above, 100 * S, Some((true, false))), Step::Stay(60 * S), "no sleep, 3 % and no more");
}

#[test]
fn the_warning_stays() {
    let mut r = Rule::default();
    let c = |percent, minutes| Charge { percent, minutes, charger: false, drains: true };
    assert!(!r.low(c(20.0, Some(16))));
    assert!(r.low(c(20.0, Some(15))));
    assert!(r.low(c(20.0, Some(16))), "a minute more");
    assert!(r.low(c(23.0, None)));
    assert!(!r.low(c(23.5, None)), "clearly over");
    assert!(r.low(c(10.0, None)));
    assert!(r.low(c(13.0, None)), "a percent up");
    assert!(!r.low(c(13.5, None)));
    r.low(c(10.0, None));
    r.charging();
    assert!(!r.low(c(11.0, None)), "a charger was there");
}

#[test]
fn awake() {
    let mut r = Rule::default();
    assert_eq!(r.step(at(50.0), 0, Some((false, false))), Step::Stay(300 * S));
    assert_eq!(r.step(at(3.0), 100 * S, Some((false, false))), Step::Stay(10 * S), "once is not enough");
    assert_eq!(r.step(at(3.0), 110 * S, Some((false, false))), Step::PowerOff(OFF));
    assert_eq!(r.step(at(4.0), 111 * S, Some((false, false))), Step::Stay(60 * S));
    assert_eq!(r.step(at(3.0), 112 * S, Some((false, false))), Step::Stay(10 * S), "the reading starts again");
    r.forget();
    assert_eq!(r.step(at(1.0), 200 * S, Some((false, false))), Step::Stay(10 * S), "the charger was there");
    let soon = Charge { percent: 8.0, minutes: Some(0), charger: false, drains: true };
    let mut r = Rule::default();
    r.step(soon, 0, Some((false, false)));
    assert_eq!(r.step(soon, 10 * S, Some((false, false))), Step::Stay(60 * S), "the minutes alone turn nothing off");
    assert!(at(10.0).is_low() && !at(11.0).is_low());
}

/// What is seen after a wake: the lid, and whether something was touched.
const OPEN: Option<(bool, bool)> = Some((false, false));
const CLOSED: Option<(bool, bool)> = Some((true, false));
const TOUCHED: Option<(bool, bool)> = Some((true, true));

fn woke(ours: bool, closed: bool) -> Rule {
    let mut r = Rule::default();
    r.woke(0, ours, closed, None, None, 0);
    r
}

#[test]
fn asleep() {
    let mut r = woke(true, true);
    assert_eq!(r.step(at(40.0), 0, CLOSED), Step::Stay(10 * S));
    assert_eq!(r.step(at(40.0), 10 * S, CLOSED), Step::Sleep);
    assert_eq!(r.step(at(40.0), 90 * S, CLOSED), Step::Sleep, "the order came to nothing: again");
    assert_eq!(r.step(at(5.0), 91 * S, CLOSED), Step::Stay(10 * S), "awake by refusal: still too low to sleep");
    assert_eq!(woke(true, false).step(at(40.0), 10 * S, OPEN), Step::Sleep, "our alarm, the lid open, nothing touched");
    assert_eq!(woke(false, false).step(at(40.0), 10 * S, CLOSED), Step::Stay(300 * S), "not our wake");
    let mut r = woke(false, false);
    r.step(at(5.0), 0, CLOSED);
    assert_eq!(r.step(at(5.0), 10 * S, CLOSED), Step::PowerOff(ASLEEP_OFF), "the lid is closed: too low to stay asleep");
    let mut r = woke(false, false);
    r.step(at(5.0), 0, OPEN);
    assert_eq!(r.step(at(5.0), 10 * S, OPEN), Step::Stay(60 * S), "opened by hand: no word of the desktop counts");
    let mut r = woke(true, false);
    r.step(at(5.0), 0, OPEN);
    assert_eq!(r.step(at(5.0), 10 * S, OPEN), Step::PowerOff(ASLEEP_OFF), "our alarm, nobody touched it");
}

#[test]
fn somebody_seen_once_ends_the_wake() {
    let mut r = woke(true, true);
    r.step(at(40.0), 0, TOUCHED);
    assert!(!r.after_wake(), "within the 10 s, with the lid closed: an outside keyboard");
    assert_eq!(r.step(at(40.0), 10 * S, CLOSED), Step::Stay(300 * S), "gone for good");
    let mut r = woke(true, true);
    r.step(at(40.0), 0, OPEN);
    assert!(!r.after_wake(), "opened");
    let mut r = woke(true, false);
    r.step(at(40.0), 0, CLOSED);
    r.step(at(40.0), S, OPEN);
    assert!(!r.after_wake(), "closed only at the looks, then opened");
}

#[test]
fn what_cannot_be_read_after_a_wake() {
    let mut r = woke(true, true);
    assert_eq!(r.step(at(40.0), 10 * S, None), Step::Stay(10 * S), "logind's word: again soon");
    assert_eq!(r.unread(), Some(10 * S), "the battery's: again soon");
    assert_eq!(r.step(at(40.0), 30 * S, CLOSED), Step::Sleep, "and the wake is kept");
    assert_eq!(Rule::default().unread(), None);
}

#[test]
fn an_empty_reading_starts_again_at_a_wake_and_when_somebody_comes() {
    let mut r = Rule::default();
    r.step(at(3.0), 0, None);
    r.woke(100 * S, false, false, None, None, 0);
    assert_eq!(r.step(at(3.0), 100 * S, OPEN), Step::Stay(10 * S), "not the reading of before the sleep");
    let mut r = woke(false, false);
    r.step(at(3.0), 0, CLOSED);
    assert_eq!(r.step(at(3.0), 10 * S, OPEN), Step::Stay(10 * S), "the lid opened: 5 %'s reading is not 3 %'s");
}

#[test]
fn only_a_draining_battery_is_empty() {
    let d = Tree::new("still");
    for status in ["Unknown", "Full", "Not_charging"] {
        d.supply("BAT0", &format!("type=Battery status={status} capacity=0"));
        let c = d.charge().unwrap();
        assert!(!c.drains && !still_empty(Some(c), OFF), "{status}");
        let mut r = Rule::default();
        r.step(c, 0, None);
        assert_eq!(r.step(c, 20 * S, None), Step::Stay(60 * S), "{status}");
    }
    d.supply("BAT0", "status=Discharging");
    assert!(still_empty(d.charge(), OFF));
    assert!(!still_empty(None, OFF), "a charger that works, or nothing read");
    assert!(!still_empty(Some(at(4.0)), OFF) && still_empty(Some(at(4.0)), ASLEEP_OFF));
    fs::create_dir_all(d.0.join("BAT1/type")).unwrap();
    assert_eq!(d.charge(), None, "a supply that does not say what it is");
}

#[test]
fn where_the_alarm_stands() {
    assert_eq!(clock(Some(true), Some(at(40.0))), Clock::Set(40.0));
    let weak = Charge { percent: 40.0, minutes: None, charger: true, drains: true };
    assert_eq!(clock(Some(false), Some(weak)), Clock::Set(40.0), "a charger that gives too little");
    assert_eq!(clock(Some(true), None), Clock::Keep, "not read just now");
    assert_eq!(clock(None, None), Clock::Keep);
    assert_eq!(clock(Some(false), None), Clock::Stop, "plugged in, or no battery");
}

#[test]
fn the_drain_of_one_sleep() {
    let mut r = Rule::default();
    r.woke(0, true, true, Some((50.0, 0)), Some(46.0), 36_000 * S);
    assert_eq!(r.drain, 0.5);
    r.new_sleep(true);
    assert_eq!(r.drain, 0.5, "asleep again after our alarm");
    r.new_sleep(false);
    assert_eq!(r.drain, FIRST_DRAIN, "another sleep");
    r = Rule::default();
    r.woke(0, false, false, None, Some(46.0), 36_000 * S);
    assert!(r.after_wake() && r.drain == FIRST_DRAIN, "a wake with no charge known before is a wake");
}

#[test]
fn the_clock() {
    assert_eq!(alarm_after(100.0, 5.0), 34_200);
    assert_eq!(alarm_after(100.0, LEAST_DRAIN), 86_400);
    assert_eq!(alarm_after(5.0, 5.0), 600);
    assert_eq!(drain(50.0, 46.0, 36_000), Some(0.5));
    assert_eq!(drain(50.0, 50.0, 36_000), Some(LEAST_DRAIN));
    assert_eq!(drain(50.0, 40.0, 600), None, "too short to tell");
    assert_eq!(drain(10.0, 40.0, 36_000), None, "a charger in between");
}
