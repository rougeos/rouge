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
    Charge { percent, minutes: None, charger: false }
}

#[test]
fn what_a_laptop_says() {
    let d = Tree::new("laptop");
    assert_eq!(d.charge(), None, "a computer with no battery");
    d.supply("AC", "type=Mains online=0");
    d.supply("BAT0", "type=Battery present=1 status=Discharging capacity=4 energy_now=2000000 energy_full=50000000 power_now=10000000");
    assert_eq!(d.charge(), Some(Charge { percent: 4.0, minutes: Some(3), charger: false }));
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
    r.step(at(3.0), 0, false, false);
    assert_eq!(r.step(weak, 10 * S, false, false), Step::Stay(60 * S), "the charger came: read again");
    assert_eq!(r.step(weak, 69 * S, false, false), Step::Stay(S));
    assert_eq!(r.step(weak, 70 * S, false, false), Step::PowerOff);
    let above = Charge { percent: 4.0, minutes: Some(0), charger: true };
    r.woke(80 * S, true, true);
    assert_eq!(r.step(above, 100 * S, true, true), Step::Stay(60 * S), "no sleep, 3 % and no more");
}

#[test]
fn the_warning_stays() {
    let mut r = Rule::default();
    let c = |percent, minutes| Charge { percent, minutes, charger: false };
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
    assert_eq!(r.step(at(50.0), 0, false, false), Step::Stay(300 * S));
    assert_eq!(r.step(at(3.0), 100 * S, false, false), Step::Stay(10 * S), "once is not enough");
    assert_eq!(r.step(at(3.0), 110 * S, false, false), Step::PowerOff);
    assert_eq!(r.step(at(4.0), 111 * S, false, false), Step::Stay(60 * S));
    assert_eq!(r.step(at(3.0), 112 * S, false, false), Step::Stay(10 * S), "the reading starts again");
    r.forget();
    assert_eq!(r.step(at(1.0), 200 * S, false, false), Step::Stay(10 * S), "the charger was there");
    let soon = Charge { percent: 8.0, minutes: Some(0), charger: false };
    let mut r = Rule::default();
    r.step(soon, 0, false, false);
    assert_eq!(r.step(soon, 10 * S, false, false), Step::Stay(60 * S), "the minutes alone turn nothing off");
    assert!(at(10.0).is_low() && !at(11.0).is_low());
}

#[test]
fn asleep() {
    let mut r = Rule::default();
    r.woke(0, true, false);
    assert_eq!(r.step(at(40.0), 0, true, false), Step::Stay(10 * S));
    assert_eq!(r.step(at(40.0), 10 * S, true, false), Step::Sleep);
    assert_eq!(r.step(at(40.0), 90 * S, true, false), Step::Sleep, "the order came to nothing: again");
    assert_eq!(r.step(at(5.0), 91 * S, true, false), Step::Stay(10 * S), "awake by refusal: still too low to sleep");
    r.woke(0, true, false);
    assert_eq!(r.step(at(40.0), 10 * S, false, false), Step::Stay(300 * S), "somebody is there");
    r.woke(0, false, false);
    assert_eq!(r.step(at(40.0), 10 * S, true, false), Step::Stay(300 * S), "not our wake");
    r.woke(0, false, false);
    r.step(at(5.0), 0, true, false);
    assert_eq!(r.step(at(5.0), 10 * S, true, false), Step::PowerOff, "the lid is closed: too low to stay asleep");
    let mut r = Rule::default();
    r.woke(0, false, false);
    r.step(at(5.0), 0, false, true);
    assert_eq!(r.step(at(5.0), 10 * S, false, true), Step::Stay(60 * S), "opened by hand: the desktop's idle is no word yet");
    r.woke(0, true, false);
    r.step(at(5.0), 0, false, true);
    assert_eq!(r.step(at(5.0), 10 * S, false, true), Step::PowerOff, "our alarm, nobody touched it");
    let mut r = Rule::default();
    r.woke(0, false, false);
    r.step(at(5.0), 0, false, false);
    assert_eq!(r.step(at(5.0), 10 * S, false, false), Step::Stay(60 * S), "somebody opened it at 5 %");
}

#[test]
fn a_lid_opened_after_our_wake() {
    let mut r = Rule::default();
    r.woke(0, true, true);
    r.step(at(40.0), 0, true, true);
    assert_eq!(r.step(at(40.0), 10 * S, false, true), Step::Stay(300 * S), "opened: somebody, whatever the desktop says");
    // Opened before the first look.
    r.woke(0, true, true);
    r.step(at(5.0), 0, false, true);
    assert_eq!(r.step(at(5.0), 10 * S, false, true), Step::Stay(60 * S));
    // Closed only at the looks.
    r.woke(0, true, false);
    r.step(at(40.0), 0, true, true);
    assert_eq!(r.step(at(40.0), 10 * S, false, true), Step::Stay(300 * S));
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
