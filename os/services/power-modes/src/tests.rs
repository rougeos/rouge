//! Over made-up folders in the shape of the kernel's.

use std::cell::RefCell;
use std::fs;
use std::io;
use std::path::PathBuf;

use crate::modes::{self, Mode};
use crate::sys::{self, Machine, WRITES, half_of_balance_performance};
use crate::{Event, State};

struct Tree(PathBuf);

impl Tree {
    fn new(name: &str) -> Tree {
        let dir = std::env::temp_dir().join(format!("rouge-power-modes-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        Tree(dir)
    }

    fn put(&self, path: &str, value: &str) -> &Tree {
        let p = self.0.join(path);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, format!("{value}\n")).unwrap();
        self
    }

    fn get(&self, path: &str) -> String {
        sys::read(&self.0.join(path)).unwrap()
    }

    fn processor(&self, driver: &str) -> &Tree {
        self.put(&format!("devices/system/cpu/{driver}/status"), "active");
        for n in 0..2 {
            self.put(&policy(n, "energy_performance_preference"), "balance_performance")
                .put(&policy(n, "scaling_governor"), "powersave")
                .put(&format!("devices/system/cpu/cpu{n}/power/energy_perf_bias"), "6");
        }
        self
    }

    fn firmware(&self, choices: &str) -> &Tree {
        self.put("firmware/acpi/platform_profile_choices", choices)
            .put(PROFILE, "balanced")
    }

    fn supply(&self, name: &str, fields: &[(&str, &str)]) -> &Tree {
        for (file, value) in fields {
            self.put(&format!("class/power_supply/{name}/{file}"), value);
        }
        self
    }
}

impl Drop for Tree {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

const PROFILE: &str = "firmware/acpi/platform_profile";

fn policy(n: u32, file: &str) -> String {
    format!("devices/system/cpu/cpufreq/policy{n}/{file}")
}

/// Everything the modes write, of both processors.
fn written(t: &Tree) -> Vec<String> {
    (0..2)
        .flat_map(|n| {
            [
                t.get(&policy(n, "energy_performance_preference")),
                t.get(&policy(n, "scaling_governor")),
                t.get(&format!("devices/system/cpu/cpu{n}/power/energy_perf_bias")),
            ]
        })
        .collect()
}

fn both(epp: &str, governor: &str, bias: &str) -> Vec<String> {
    [epp, governor, bias, epp, governor, bias].map(String::from).to_vec()
}

const ALL: [Mode; 3] = [Mode::PowerSaver, Mode::Balanced, Mode::Performance];

#[test]
fn each_mode_on_intel() {
    let t = Tree::new("intel");
    t.processor("intel_pstate");
    let mut m = Machine::find(&t.0);
    assert_eq!(m.offered(), ALL);
    for (mode, battery, epp, bias) in [
        (Mode::PowerSaver, false, "power", "15"),
        (Mode::Performance, false, "performance", "0"),
        (Mode::Balanced, false, "balance_performance", "6"),
        (Mode::Balanced, true, "balance_power", "8"),
        (Mode::PowerSaver, true, "power", "15"),
    ] {
        m.apply(mode, battery, true).unwrap();
        assert_eq!(written(&t), both(epp, "powersave", bias), "{mode:?} {battery}");
    }
}

#[test]
fn amd_performance_takes_its_governor_and_leaves_it() {
    let t = Tree::new("amd");
    t.processor("amd_pstate");
    let mut m = Machine::find(&t.0);
    m.apply(Mode::Performance, false, true).unwrap();
    assert_eq!(written(&t), both("performance", "performance", "0"));
    m.apply(Mode::Balanced, true, true).unwrap();
    assert_eq!(written(&t), both("balance_power", "powersave", "8"));
}

#[test]
fn a_governor_found_at_performance_is_moved_first() {
    let t = Tree::new("governor");
    t.processor("intel_pstate").put(&policy(0, "scaling_governor"), "performance");
    Machine::find(&t.0).apply(Mode::Balanced, false, true).unwrap();
    assert_eq!(t.get(&policy(0, "scaling_governor")), "powersave");
}

#[test]
fn a_processor_that_is_not_choosing_keeps_its_governor() {
    let t = Tree::new("passive");
    t.processor("intel_pstate")
        .put("devices/system/cpu/intel_pstate/status", "passive")
        .put(&policy(0, "scaling_governor"), "performance");
    Machine::find(&t.0).apply(Mode::Balanced, false, true).unwrap();
    assert_eq!(t.get(&policy(0, "scaling_governor")), "performance");
}

#[test]
fn the_lean_is_written_only_on_the_charger_and_balanced() {
    assert_eq!(modes::preference(Mode::Balanced, false, Some(50)), "50");
    assert_eq!(modes::preference(Mode::Balanced, true, Some(50)), "balance_power");
    assert_eq!(modes::preference(Mode::Balanced, false, None), "balance_performance");
    assert_eq!(modes::preference(Mode::PowerSaver, false, Some(50)), "power");
    assert_eq!(modes::preference(Mode::Performance, false, Some(50)), "performance");
}

/// A kernel that reads a number with a name back as the name. `refused`
/// numbers cannot be written.
fn kernel(named: &[(u8, &str)], refused: impl Fn(u8) -> bool) -> Option<u8> {
    let held = RefCell::new(String::new());
    half_of_balance_performance(
        |v| {
            let n: u8 = v.parse().unwrap();
            if refused(n) {
                return Err(io::Error::from(io::ErrorKind::InvalidInput));
            }
            let name = named.iter().find(|(k, _)| *k == n).map(|(_, s)| s.to_string());
            *held.borrow_mut() = name.unwrap_or_else(|| v.to_string());
            Ok(())
        },
        || Ok(held.borrow().clone()),
    )
}

#[test]
fn half_of_the_number_behind_balance_performance() {
    assert_eq!(kernel(&[(100, "balance_performance")], |_| false), Some(50));
    assert_eq!(kernel(&[(201, "balance_performance")], |_| false), Some(100));
    // A refused write does not end the search.
    assert_eq!(kernel(&[(100, "balance_performance")], |n| n == 3), Some(50));
}

#[test]
fn the_three_ways_to_no_lean() {
    // Not found.
    assert_eq!(kernel(&[], |_| false), None);
    // Half of it has a name.
    assert_eq!(kernel(&[(100, "balance_performance"), (50, "other")], |_| false), None);
    // Half of it is refused.
    assert_eq!(kernel(&[(100, "balance_performance")], |n| n == 50), None);
}

#[test]
fn the_search_leaves_the_policy_as_it_was() {
    let t = Tree::new("search");
    t.processor("intel_pstate").put(&policy(0, "energy_performance_preference"), "power");
    let mut m = Machine::find(&t.0);
    // An ordinary file never gives a number a name.
    m.find_lean();
    assert_eq!(m.lean, None);
    assert_eq!(t.get(&policy(0, "energy_performance_preference")), "power");
}

#[test]
fn a_profile_without_a_fast_choice_gives_two_modes() {
    let t = Tree::new("two");
    t.firmware("low-power balanced");
    let mut m = Machine::find(&t.0);
    assert_eq!(m.offered(), [Mode::PowerSaver, Mode::Balanced]);
    m.apply(Mode::PowerSaver, false, true).unwrap();
    assert_eq!(t.get(PROFILE), "low-power");
    m.apply(Mode::Balanced, true, true).unwrap();
    assert_eq!(t.get(PROFILE), "balanced");
}

#[test]
fn what_a_profile_offers() {
    let offered = |c: &str| {
        let c: Vec<String> = c.split(' ').map(String::from).collect();
        modes::offered(false, Some(&c))
    };
    assert_eq!(offered("low-power balanced performance"), ALL);
    assert_eq!(offered("balanced performance"), [Mode::Balanced, Mode::Performance]);
    assert_eq!(offered("cool quiet balanced"), [Mode::PowerSaver, Mode::Balanced]);
    assert_eq!(offered("balanced"), []);
    assert_eq!(offered("low-power performance"), []);
    let both: Vec<String> = ["quiet", "low-power", "balanced"].map(String::from).to_vec();
    assert_eq!(modes::choice(Mode::PowerSaver, &both), "low-power");
}

#[test]
fn a_processor_and_a_two_choice_profile_give_three_modes() {
    let t = Tree::new("mixed");
    t.processor("intel_pstate").firmware("low-power balanced");
    let mut m = Machine::find(&t.0);
    assert_eq!(m.offered(), ALL);
    m.apply(Mode::PowerSaver, false, true).unwrap();
    assert_eq!(t.get(PROFILE), "low-power");
    m.apply(Mode::Performance, false, true).unwrap();
    assert_eq!(t.get(PROFILE), "balanced");
    // Our own `balanced` is not somebody choosing the balanced mode.
    assert_eq!(m.changed_outside(), None);
}

#[test]
fn the_class_device_only_where_the_one_file_is_not() {
    let t = Tree::new("class");
    t.put("class/platform-profile/platform-profile-0/choices", "low-power balanced")
        .put("class/platform-profile/platform-profile-0/profile", "balanced");
    let mut m = Machine::find(&t.0);
    m.apply(Mode::PowerSaver, false, true).unwrap();
    assert_eq!(t.get("class/platform-profile/platform-profile-0/profile"), "low-power");
    t.firmware("low-power balanced performance");
    let mut m = Machine::find(&t.0);
    m.apply(Mode::Balanced, false, true).unwrap();
    assert_eq!(m.offered(), ALL);
    assert_eq!(t.get("class/platform-profile/platform-profile-0/profile"), "low-power");
}

#[test]
fn a_profile_that_cannot_be_written_is_not_offered() {
    let t = Tree::new("closed");
    t.firmware("low-power balanced");
    // A folder, which nobody can open to write, root included.
    fs::remove_file(t.0.join(PROFILE)).unwrap();
    fs::create_dir(t.0.join(PROFILE)).unwrap();
    assert!(Machine::find(&t.0).offered().is_empty());
}

#[test]
fn a_change_from_outside_is_followed_and_not_written_over() {
    let t = Tree::new("outside");
    t.firmware("low-power quiet balanced performance");
    let mut m = Machine::find(&t.0);
    m.apply(Mode::Balanced, false, true).unwrap();
    assert_eq!(m.changed_outside(), None);
    t.put(PROFILE, "custom");
    assert_eq!(m.changed_outside(), None);
    t.put(PROFILE, "quiet");
    assert_eq!(m.changed_outside(), Some(Mode::PowerSaver));
    // The charger goes: `quiet` stays, and is not turned into `low-power`.
    m.apply(Mode::PowerSaver, true, true).unwrap();
    assert_eq!(t.get(PROFILE), "quiet");
    // A person's choice is written over it.
    m.apply(Mode::Performance, true, true).unwrap();
    assert_eq!(t.get(PROFILE), "performance");
}

#[test]
fn a_start_writes_over_what_the_firmware_left() {
    let t = Tree::new("start");
    t.firmware("balanced balanced-performance performance")
        .put(PROFILE, "balanced-performance");
    Machine::find(&t.0).apply(Mode::Balanced, false, true).unwrap();
    assert_eq!(t.get(PROFILE), "balanced");
}

#[test]
fn nothing_to_drive() {
    let t = Tree::new("nothing");
    assert!(Machine::find(&t.0).offered().is_empty());
    // A profile without `balanced` is left alone.
    t.firmware("cool performance");
    assert!(Machine::find(&t.0).offered().is_empty());
}

#[test]
fn on_battery_or_not() {
    let t = Tree::new("battery");
    let m = || Machine::find(&t.0).on_battery();
    assert!(!m());
    t.supply("hid", &[("type", "Battery"), ("scope", "Device"), ("status", "Discharging")]);
    assert!(!m(), "a mouse's battery");
    t.supply("BAT0", &[("type", "Battery"), ("status", "Discharging")]);
    assert!(m(), "no charger to ask: the battery says");
    t.supply("AC", &[("type", "Mains"), ("online", "1")]);
    assert!(!m(), "plugged in, even while the battery drains");
    t.supply("AC", &[("online", "0")]);
    assert!(m());
    t.supply("usb", &[("type", "USB"), ("online", "1")]);
    assert!(!m());
}

#[test]
fn on_a_lap() {
    let t = Tree::new("lap");
    let m = Machine::find(&t.0);
    assert_eq!(m.degraded(), "");
    t.put("bus/platform/devices/thinkpad_acpi/dytc_lapmode", "1");
    assert_eq!(m.degraded(), "lap-detected");
}

/// The state of a service on the made-up computer, its mode kept there too.
fn started(t: &Tree) -> State {
    State::start(&t.0, t.0.join("mode")).unwrap()
}

/// What was written since the last call, with paths below the tree.
fn writes(t: &Tree) -> Vec<(String, String)> {
    WRITES
        .take()
        .into_iter()
        .map(|(p, v)| (p.strip_prefix(&t.0).unwrap().display().to_string(), v))
        .collect()
}

fn remove(t: &Tree, path: &str) {
    fs::remove_dir_all(t.0.join(path)).unwrap();
}

#[test]
fn a_processor_that_goes_and_comes_back() {
    let t = Tree::new("hotplug");
    t.processor("intel_pstate");
    let mut s = started(&t);
    remove(&t, "devices/system/cpu/cpufreq/policy1");
    remove(&t, "devices/system/cpu/cpu1");
    s.set(Mode::PowerSaver).unwrap();
    assert_eq!(t.get(&policy(0, "energy_performance_preference")), "power");
    // It comes back as the kernel makes it, and udev reloads.
    t.processor("intel_pstate").put(&policy(0, "energy_performance_preference"), "power");
    t.put("devices/system/cpu/cpu0/power/energy_perf_bias", "15");
    writes(&t);
    s.on(Event::Reload);
    assert_eq!(written(&t), both("power", "powersave", "15"));
    // Only what read differently.
    assert_eq!(writes(&t).len(), 2);
}

#[test]
fn a_policy_with_no_processor_online_is_left_out() {
    let t = Tree::new("inactive");
    t.processor("intel_pstate")
        .put(&policy(0, "affected_cpus"), "0")
        .put(&policy(1, "affected_cpus"), "");
    started(&t).set(Mode::PowerSaver).unwrap();
    assert_eq!(t.get(&policy(1, "energy_performance_preference")), "balance_performance");
    assert_eq!(t.get(&policy(0, "energy_performance_preference")), "power");
}

#[test]
fn a_file_that_is_gone_is_passed_over_while_another_takes_the_value() {
    let gone = PathBuf::from("/nonexistent/gone");
    let there = PathBuf::from("/nonexistent/there");
    let to = |p: &std::path::Path| {
        if p.ends_with("there") { Ok(()) } else { Err(io::Error::from(io::ErrorKind::NotFound)) }
    };
    assert!(sys::each(&[gone.clone(), there.clone()], to).is_ok());
    assert!(sys::each(std::slice::from_ref(&gone), to).is_err());
    let refused = |p: &std::path::Path| {
        if p.ends_with("there") { Ok(()) } else { Err(io::Error::from(io::ErrorKind::InvalidInput)) }
    };
    assert!(sys::each(&[gone, there], refused).is_err());
}

#[test]
fn a_reload_with_nothing_changed_writes_nothing() {
    let t = Tree::new("quiet-reload");
    t.processor("amd_pstate").firmware("low-power balanced performance");
    let mut s = started(&t);
    s.set(Mode::Performance).unwrap();
    writes(&t);
    s.on(Event::Reload);
    s.on(Event::Notice);
    assert_eq!(writes(&t), []);
    // A charger that goes changes balanced, and only what differs.
    s.set(Mode::Balanced).unwrap();
    t.supply("BAT0", &[("type", "Battery"), ("status", "Discharging")]);
    writes(&t);
    s.on(Event::Reload);
    assert_eq!(written(&t), both("balance_power", "powersave", "8"));
    assert_eq!(writes(&t).len(), 4);
}

#[test]
fn after_a_sleep_the_chosen_mode_is_written() {
    let t = Tree::new("sleep");
    t.processor("intel_pstate").firmware("low-power balanced performance");
    let mut s = started(&t);
    s.set(Mode::Performance).unwrap();
    assert!(!s.on(Event::Sleep));
    // The firmware chooses otherwise, and a processor forgets.
    t.put(PROFILE, "low-power").put(&policy(0, "energy_performance_preference"), "balance_performance");
    assert!(!s.on(Event::Notice), "not followed while asleep");
    assert!(!s.on(Event::Wake));
    assert_eq!(s.mode, Mode::Performance);
    assert_eq!(t.get(PROFILE), "performance");
    assert_eq!(t.get(&policy(0, "energy_performance_preference")), "performance");
    // Even a value that reads right is written after a sleep.
    writes(&t);
    s.on(Event::Wake);
    assert_eq!(writes(&t).len(), 4);
    // And then the firmware is followed again.
    t.put(PROFILE, "low-power");
    assert!(s.on(Event::Notice));
    assert_eq!(s.mode, Mode::PowerSaver);
    assert_eq!(t.get(&policy(1, "energy_performance_preference")), "power");
    assert_eq!(t.get("mode"), "power-saver");
}

#[test]
fn the_kept_mode_is_replaced_and_not_rewritten() {
    let t = Tree::new("kept");
    t.processor("intel_pstate");
    let mut s = started(&t);
    s.set(Mode::PowerSaver).unwrap();
    // Another name for the file as it is now.
    fs::hard_link(t.0.join("mode"), t.0.join("as-it-was")).unwrap();
    s.set(Mode::Performance).unwrap();
    assert_eq!(t.get("as-it-was"), "power-saver");
    assert_eq!(started(&t).mode, Mode::Performance);
}

#[test]
fn a_mode_that_cannot_be_kept_is_set_all_the_same() {
    let t = Tree::new("unkept");
    t.processor("intel_pstate");
    fs::create_dir(t.0.join("mode")).unwrap();
    let mut s = started(&t);
    s.set(Mode::PowerSaver).unwrap();
    assert_eq!(s.mode, Mode::PowerSaver);
}

#[test]
fn a_roll_back_that_fails_is_written_again_at_the_next_event() {
    let t = Tree::new("rollback");
    t.processor("intel_pstate");
    let mut s = started(&t);
    let second = t.0.join(policy(1, "energy_performance_preference"));
    // A folder, which refuses the new value and the old one.
    fs::remove_file(&second).unwrap();
    fs::create_dir(&second).unwrap();
    assert!(s.set(Mode::PowerSaver).is_err());
    assert_eq!(s.mode, Mode::Balanced);
    fs::remove_dir(&second).unwrap();
    t.put(&policy(1, "energy_performance_preference"), "power");
    s.on(Event::Notice);
    assert_eq!(written(&t), both("balance_performance", "powersave", "6"));
}

#[test]
fn a_start_leaves_a_profile_that_means_the_kept_mode() {
    let t = Tree::new("adopt");
    t.firmware("low-power quiet balanced performance").put(PROFILE, "quiet").put("mode", "power-saver");
    started(&t);
    assert_eq!(t.get(PROFILE), "quiet");
    // With nothing kept, the start is balanced whatever is there.
    remove_file(&t, "mode");
    t.put(PROFILE, "quiet");
    started(&t);
    assert_eq!(t.get(PROFILE), "balanced");
}

fn remove_file(t: &Tree, path: &str) {
    fs::remove_file(t.0.join(path)).unwrap();
}

#[test]
fn a_mode_from_outside_that_is_not_offered_is_not_noted() {
    let t = Tree::new("unoffered");
    t.firmware("cool balanced performance");
    let mut s = started(&t);
    t.put(PROFILE, "cool");
    assert!(!s.on(Event::Notice));
    assert_eq!(s.machine.written.as_deref(), Some("balanced"));
}

#[test]
fn nothing_more_is_written_where_the_profile_refuses() {
    let t = Tree::new("refuses");
    t.processor("intel_pstate").firmware("low-power balanced performance");
    let mut s = started(&t);
    let profile = t.0.join(PROFILE);
    fs::remove_file(&profile).unwrap();
    fs::create_dir(&profile).unwrap();
    writes(&t);
    assert!(s.machine.apply(Mode::PowerSaver, false, true).is_err());
    assert_eq!(writes(&t), []);
    assert_eq!(s.machine.written.as_deref(), Some("balanced"));
}

#[test]
fn a_change_of_governor_is_written_before_the_preference() {
    let t = Tree::new("order");
    t.processor("amd_pstate");
    let mut m = Machine::find(&t.0);
    let pairs = |governor: &str, epp: &str, bias: &str| -> Vec<(String, String)> {
        let mut wanted = Vec::new();
        for n in 0..2 {
            wanted.push((policy(n, "scaling_governor"), governor.into()));
            wanted.push((policy(n, "energy_performance_preference"), epp.into()));
        }
        for n in 0..2 {
            wanted.push((format!("devices/system/cpu/cpu{n}/power/energy_perf_bias"), bias.into()));
        }
        wanted
    };
    writes(&t);
    m.apply(Mode::Performance, false, true).unwrap();
    assert_eq!(writes(&t), pairs("performance", "performance", "0"));
    m.apply(Mode::PowerSaver, false, true).unwrap();
    assert_eq!(writes(&t), pairs("powersave", "power", "15"));
}

#[test]
fn the_search_puts_the_governor_back() {
    let t = Tree::new("search-governor");
    t.processor("intel_pstate")
        .put(&policy(0, "scaling_governor"), "performance")
        .put(&policy(0, "energy_performance_preference"), "performance");
    Machine::find(&t.0).find_lean();
    assert_eq!(t.get(&policy(0, "scaling_governor")), "performance");
    assert_eq!(t.get(&policy(0, "energy_performance_preference")), "performance");
}

#[test]
fn a_profile_that_cannot_be_opened_gives_way_to_the_class_device() {
    let t = Tree::new("fall");
    t.firmware("low-power balanced")
        .put("class/platform-profile/platform-profile-0/choices", "low-power balanced")
        .put("class/platform-profile/platform-profile-0/profile", "balanced");
    fs::remove_file(t.0.join(PROFILE)).unwrap();
    fs::create_dir(t.0.join(PROFILE)).unwrap();
    assert_eq!(Machine::find(&t.0).offered(), [Mode::PowerSaver, Mode::Balanced]);
}

#[test]
fn the_driver_is_named_for_what_it_is() {
    let t = Tree::new("driver");
    t.put(&policy(0, "energy_performance_preference"), "default")
        .put(&policy(0, "scaling_driver"), "cppc_cpufreq");
    assert_eq!(Machine::find(&t.0).driver_name(), "cppc_cpufreq");
}

#[test]
fn a_charger_is_what_says_whether_it_is_online() {
    let t = Tree::new("charger");
    let m = || Machine::find(&t.0).on_battery();
    t.supply("BAT0", &[("type", "Battery"), ("status", "Charging")])
        .supply("odd", &[("type", "Unknown")]);
    assert!(!m(), "nothing says whether it is online: the battery says");
    t.supply("pd", &[("type", "USB"), ("online", "2")]);
    assert!(!m(), "a programmable charger is online");
    t.supply("pd", &[("online", "0")]);
    assert!(m());
}
