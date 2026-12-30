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
        charge(&self.0)
    }
}

impl Drop for Tree {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

const S: u64 = 1_000_000;

fn at(percent: f64) -> Charge {
    Charge { percent, minutes: None }
}

#[test]
fn what_a_laptop_says() {
    let d = Tree::new("laptop");
    assert_eq!(d.charge(), None, "a computer with no battery");
    d.supply("AC", "type=Mains online=0");
    d.supply("BAT0", "type=Battery present=1 status=Discharging capacity=4 energy_now=2000000 energy_full=50000000 power_now=10000000");
    assert_eq!(d.charge(), Some(Charge { percent: 4.0, minutes: Some(12) }));
    d.supply("hidpp", "type=Battery scope=Device status=Discharging capacity=1");
    d.supply("ups", "type=UPS status=Discharging capacity=1");
    assert_eq!(d.charge().unwrap().percent, 4.0, "a mouse and a UPS are not the computer's");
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
    d.supply("BAT1", "status=Charging");
    assert_eq!(d.charge().unwrap().percent, 0.0, "the one that drains");
    d.supply("BAT0", "status=Full");
    assert_eq!(d.charge(), None);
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
    let soon = Charge { percent: 8.0, minutes: Some(2) };
    let mut r = Rule::default();
    r.step(soon, 0, false, false);
    assert_eq!(r.step(soon, 10 * S, false, false), Step::PowerOff);
    assert_eq!(r.step(Charge { percent: 40.0, minutes: Some(2) }, 11 * S, false, false), Step::Stay(300 * S), "a wild current");
    assert!(at(10.0).is_low() && !at(11.0).is_low());
}

#[test]
fn asleep() {
    let mut r = Rule::default();
    r.woke(0, true);
    assert_eq!(r.step(at(40.0), 0, true, false), Step::Stay(10 * S));
    assert_eq!(r.step(at(40.0), 10 * S, true, false), Step::Sleep);
    r.woke(0, true);
    assert_eq!(r.step(at(40.0), 10 * S, false, false), Step::Stay(300 * S), "somebody is there");
    r.woke(0, false);
    assert_eq!(r.step(at(40.0), 10 * S, true, false), Step::Stay(300 * S), "not our wake");
    r.woke(0, false);
    r.step(at(5.0), 0, true, false);
    assert_eq!(r.step(at(5.0), 10 * S, true, false), Step::PowerOff, "the lid is closed: too low to stay asleep");
    let mut r = Rule::default();
    r.woke(0, false);
    r.step(at(5.0), 0, false, true);
    assert_eq!(r.step(at(5.0), 10 * S, false, true), Step::Stay(60 * S), "opened by hand: the desktop's idle is no word yet");
    r.woke(0, true);
    r.step(at(5.0), 0, false, true);
    assert_eq!(r.step(at(5.0), 10 * S, false, true), Step::PowerOff, "our alarm, nobody touched it");
    let mut r = Rule::default();
    r.woke(0, false);
    r.step(at(5.0), 0, false, false);
    assert_eq!(r.step(at(5.0), 10 * S, false, false), Step::Stay(60 * S), "somebody opened it at 5 %");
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
