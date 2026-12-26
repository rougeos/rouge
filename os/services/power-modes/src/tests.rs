//! Over made-up folders in the shape of the kernel's.

use std::cell::RefCell;
use std::fs;
use std::io;
use std::path::PathBuf;

use crate::modes::{self, Mode};
use crate::sys::{self, Machine, half_of_balance_performance};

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

#[tokio::test]
async fn a_ninth_question_is_refused_unasked() {
    let slots = tokio::sync::Semaphore::new(crate::AT_ONCE);
    let held = slots.acquire_many(crate::AT_ONCE as u32 - 1).await.unwrap();
    // The eighth is asked, and while it waits the ninth is not.
    let eighth = crate::bounded(&slots, async {
        !crate::bounded(&slots, async { panic!("asked") }).await
    });
    assert!(eighth.await);
    drop(held);
    assert!(crate::bounded(&slots, async { true }).await);
}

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
        m.apply(mode, battery).unwrap();
        assert_eq!(written(&t), both(epp, "powersave", bias), "{mode:?} {battery}");
    }
}

#[test]
fn amd_performance_takes_its_governor_and_leaves_it() {
    let t = Tree::new("amd");
    t.processor("amd_pstate");
    let mut m = Machine::find(&t.0);
    m.apply(Mode::Performance, false).unwrap();
    assert_eq!(written(&t), both("performance", "performance", "0"));
    m.apply(Mode::Balanced, true).unwrap();
    assert_eq!(written(&t), both("balance_power", "powersave", "8"));
}

#[test]
fn a_governor_found_at_performance_is_moved_first() {
    let t = Tree::new("governor");
    t.processor("intel_pstate").put(&policy(0, "scaling_governor"), "performance");
    Machine::find(&t.0).apply(Mode::Balanced, false).unwrap();
    assert_eq!(t.get(&policy(0, "scaling_governor")), "powersave");
}

#[test]
fn a_processor_that_is_not_choosing_keeps_its_governor() {
    let t = Tree::new("passive");
    t.processor("intel_pstate")
        .put("devices/system/cpu/intel_pstate/status", "passive")
        .put(&policy(0, "scaling_governor"), "performance");
    Machine::find(&t.0).apply(Mode::Balanced, false).unwrap();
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
    m.apply(Mode::PowerSaver, false).unwrap();
    assert_eq!(t.get(PROFILE), "low-power");
    m.apply(Mode::Balanced, true).unwrap();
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
    m.apply(Mode::PowerSaver, false).unwrap();
    assert_eq!(t.get(PROFILE), "low-power");
    m.apply(Mode::Performance, false).unwrap();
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
    m.apply(Mode::PowerSaver, false).unwrap();
    assert_eq!(t.get("class/platform-profile/platform-profile-0/profile"), "low-power");
    t.firmware("low-power balanced performance");
    let mut m = Machine::find(&t.0);
    m.apply(Mode::Balanced, false).unwrap();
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
    m.apply(Mode::Balanced, false).unwrap();
    assert_eq!(m.changed_outside(), None);
    t.put(PROFILE, "custom");
    assert_eq!(m.changed_outside(), None);
    t.put(PROFILE, "quiet");
    assert_eq!(m.changed_outside(), Some(Mode::PowerSaver));
    // The charger goes: `quiet` stays, and is not turned into `low-power`.
    m.apply(Mode::PowerSaver, true).unwrap();
    assert_eq!(t.get(PROFILE), "quiet");
    // A person's choice is written over it.
    m.apply(Mode::Performance, true).unwrap();
    assert_eq!(t.get(PROFILE), "performance");
}

#[test]
fn a_start_writes_over_what_the_firmware_left() {
    let t = Tree::new("start");
    t.firmware("balanced balanced-performance performance")
        .put(PROFILE, "balanced-performance");
    Machine::find(&t.0).apply(Mode::Balanced, false).unwrap();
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
