//! The kernel's files: what this computer has, and reading and writing them.
//! Everything is under a root, `/sys` on a computer and a made-up folder in
//! the tests.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::modes::{self, Mode};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CpuDriver {
    Intel,
    Amd,
    Other,
}

#[derive(Debug)]
pub struct Platform {
    pub profile: PathBuf,
    pub choices: Vec<String>,
}

#[derive(Debug)]
pub struct Machine {
    pub driver: CpuDriver,
    /// The driver chooses the frequency itself (`status` is `active`), so its
    /// governor `performance` locks the preference.
    active: bool,
    pub platform: Option<Platform>,
    /// Written instead of `balance_performance` while on the charger.
    pub lean: Option<u8>,
    root: PathBuf,
    /// What was last written to the platform profile.
    pub written: Option<String>,
}

pub fn read(path: &Path) -> io::Result<String> {
    Ok(fs::read_to_string(path)?.trim().to_string())
}

/// One write of the whole value, as the kernel's files want it. Nothing is
/// ever created.
fn write(path: &Path, value: &str) -> io::Result<()> {
    use std::io::Write;
    let mut file = fs::OpenOptions::new().write(true).truncate(true).open(path)?;
    #[cfg(test)]
    WRITES.with_borrow_mut(|w| w.push((path.to_path_buf(), value.to_string())));
    file.write_all(format!("{value}\n").as_bytes())
}

#[cfg(test)]
thread_local! {
    /// Every write of this test, in order.
    pub static WRITES: std::cell::RefCell<Vec<(PathBuf, String)>> = Default::default();
}

/// Writes `value`; where not `all`, only if the file reads differently.
fn put(path: &Path, value: &str, all: bool) -> io::Result<()> {
    if !all && read(path).is_ok_and(|now| now == value) {
        return Ok(());
    }
    write(path, value)
}

/// Does `to` for each of `files` and returns the first fault. A file that is
/// gone (its processor left) is no fault as long as another took the value.
pub fn each(files: &[PathBuf], mut to: impl FnMut(&Path) -> io::Result<()>) -> io::Result<()> {
    let (mut took, mut gone, mut fault) = (false, None, None);
    for file in files {
        let Err(e) = to(file) else {
            took = true;
            continue;
        };
        let kind = e.kind();
        let e = io::Error::new(kind, format!("{}: {e}", file.display()));
        if kind == io::ErrorKind::NotFound {
            gone.get_or_insert(e);
        } else {
            fault.get_or_insert(e);
        }
    }
    fault.or(gone.filter(|_| !took)).map_or(Ok(()), Err)
}

/// The folders in `dir` named `prefix` and a number, in order.
fn numbered(dir: &Path, prefix: &str) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut found: Vec<(u32, PathBuf)> = entries
        .flatten()
        .filter_map(|e| {
            let n = e.file_name().to_str()?.strip_prefix(prefix)?.parse().ok()?;
            Some((n, e.path()))
        })
        .collect();
    found.sort();
    found.into_iter().map(|(_, p)| p).collect()
}

fn platform_at(profile: PathBuf, choices: &Path) -> Option<Platform> {
    let choices: Vec<String> = read(choices)
        .ok()?
        .split_whitespace()
        .map(String::from)
        .collect();
    // One the unit does not open to us is not ours to offer. Opening it
    // writes nothing.
    let writable = fs::OpenOptions::new().write(true).open(&profile).is_ok();
    (modes::usable(&choices) && writable).then_some(Platform { profile, choices })
}

/// The kernel's one file for all platform profiles where it can be had, else
/// the first class device (a computer without ACPI).
fn find_platform(root: &Path) -> Option<Platform> {
    let acpi = platform_at(
        root.join("firmware/acpi/platform_profile"),
        &root.join("firmware/acpi/platform_profile_choices"),
    );
    acpi.or_else(|| {
        let mut devices: Vec<PathBuf> = fs::read_dir(root.join("class/platform-profile"))
            .ok()?
            .flatten()
            .map(|e| e.path())
            .collect();
        devices.sort();
        devices
            .iter()
            .find_map(|d| platform_at(d.join("profile"), &d.join("choices")))
    })
}

/// The number behind `balance_performance` on this processor, halved. The
/// kernel has no file that says it, but a number written that has a name
/// reads back as the name (os/docs/power-modes.md). None where it cannot be
/// found, or where half of it has a name of its own. The caller puts the old
/// value back.
pub fn half_of_balance_performance(
    mut write: impl FnMut(&str) -> io::Result<()>,
    mut read: impl FnMut() -> io::Result<String>,
) -> Option<u8> {
    // 0 reads back as `default`, so from 1.
    let full = (1..=255u8).find(|n| {
        write(&n.to_string()).is_ok() && read().is_ok_and(|r| r == "balance_performance")
    })?;
    let half = full / 2;
    if half == 0 || write(&half.to_string()).is_err() {
        return None;
    }
    (read().ok()?.parse() == Ok(half)).then_some(half)
}

impl Machine {
    pub fn find(root: &Path) -> Machine {
        let cpu = root.join("devices/system/cpu");
        let status = |d: &str| read(&cpu.join(d).join("status")).ok();
        let (driver, active) = match (status("amd_pstate"), status("intel_pstate")) {
            (Some(s), _) => (CpuDriver::Amd, s == "active"),
            (None, Some(s)) => (CpuDriver::Intel, s == "active"),
            (None, None) => (CpuDriver::Other, false),
        };
        Machine {
            driver,
            active,
            platform: find_platform(root),
            lean: None,
            root: root.to_path_buf(),
            written: None,
        }
    }

    /// The name the interface gives for the processor's driver.
    pub fn driver_name(&self) -> String {
        match self.driver {
            CpuDriver::Intel => "intel_pstate".into(),
            CpuDriver::Amd => "amd_pstate".into(),
            CpuDriver::Other => numbered(&self.root.join("devices/system/cpu/cpufreq"), "policy")
                .first()
                .and_then(|p| read(&p.join("scaling_driver")).ok())
                .unwrap_or_else(|| "cpufreq".into()),
        }
    }

    /// The cpufreq policies that take an energy performance preference, as
    /// they are now. One whose processors are all offline refuses every write
    /// and is left out.
    fn policies(&self) -> Vec<PathBuf> {
        numbered(&self.root.join("devices/system/cpu/cpufreq"), "policy")
            .into_iter()
            .filter(|p| p.join("energy_performance_preference").exists())
            .filter(|p| match read(&p.join("affected_cpus")) {
                Ok(online) => !online.is_empty(),
                Err(e) => e.kind() == io::ErrorKind::NotFound,
            })
            .collect()
    }

    /// The `energy_perf_bias` files, as they are now.
    fn biases(&self) -> Vec<PathBuf> {
        numbered(&self.root.join("devices/system/cpu"), "cpu")
            .into_iter()
            .map(|c| c.join("power/energy_perf_bias"))
            .filter(|p| p.exists())
            .collect()
    }

    pub fn has_cpu(&self) -> bool {
        !self.policies().is_empty() || !self.biases().is_empty()
    }

    pub fn offered(&self) -> Vec<Mode> {
        modes::offered(
            self.has_cpu(),
            self.platform.as_ref().map(|p| p.choices.as_slice()),
        )
    }

    /// Finds the lean on the first policy, where there is one to find: Intel,
    /// choosing the frequency itself. The policy is left as it was.
    pub fn find_lean(&mut self) {
        let policies = self.policies();
        let Some(policy) = policies.first() else {
            return;
        };
        if self.driver != CpuDriver::Intel || !self.active {
            return;
        }
        let file = policy.join("energy_performance_preference");
        let governor = policy.join("scaling_governor");
        let Ok(before) = read(&file) else { return };
        let governed = read(&governor);
        // The governor `performance` refuses every other value.
        if let Err(e) = self.govern(policy, false, false) {
            eprintln!("rouge-power-modes: governor: {e}");
        }
        self.lean = half_of_balance_performance(|v| write(&file, v), || read(&file));
        // The preference first: the old governor may not take another.
        if let Err(e) = write(&file, &before) {
            eprintln!("rouge-power-modes: {}: {e}", file.display());
        }
        if let Ok(governed) = governed
            && let Err(e) = put(&governor, &governed, false)
        {
            eprintln!("rouge-power-modes: {}: {e}", governor.display());
        }
    }

    /// AMD's `performance` mode takes the governor of that name too. In every
    /// other case a governor found there is moved to `powersave`.
    fn govern(&self, policy: &Path, performance: bool, all: bool) -> io::Result<()> {
        if !self.active {
            return Ok(());
        }
        let file = policy.join("scaling_governor");
        let Ok(now) = read(&file) else { return Ok(()) };
        if performance && self.driver == CpuDriver::Amd {
            put(&file, "performance", all)
        } else if now == "performance" {
            write(&file, "powersave")
        } else {
            Ok(())
        }
    }

    /// A system battery, and no charger that says it is online. A charger is
    /// a supply of the computer's own that is no battery and says whether it
    /// is online (1, or 2 for a programmable one). With no such thing, the
    /// battery says whether it is draining.
    pub fn on_battery(&self) -> bool {
        let Ok(entries) = fs::read_dir(self.root.join("class/power_supply")) else {
            return false;
        };
        let (mut battery, mut discharging, mut chargers, mut online) = (false, false, false, false);
        for dir in entries.flatten().map(|e| e.path()) {
            let get = |f: &str| read(&dir.join(f)).unwrap_or_default();
            // A mouse's or a headset's battery.
            if get("scope") == "Device" {
                continue;
            }
            if get("type") == "Battery" {
                battery = true;
                discharging |= get("status") == "Discharging";
            } else if let Ok(state) = read(&dir.join("online")) {
                chargers = true;
                online |= state != "0";
            }
        }
        battery && if chargers { !online } else { discharging }
    }

    /// The file a driver of laptops has to say it is on a lap.
    pub fn lap_file(&self) -> PathBuf {
        self.root
            .join("bus/platform/devices/thinkpad_acpi/dytc_lapmode")
    }

    pub fn degraded(&self) -> &'static str {
        match read(&self.lap_file()) {
            Ok(v) if v == "1" => "lap-detected",
            _ => "",
        }
    }

    /// The mode's preference and bias on every processor that is there now.
    fn apply_cpu(&self, mode: Mode, on_battery: bool, all: bool) -> io::Result<()> {
        let value = modes::preference(mode, on_battery, self.lean);
        let preferences = each(&self.policies(), |policy| {
            // The governor first: `performance` refuses other preferences.
            self.govern(policy, mode == Mode::Performance, all)?;
            put(&policy.join("energy_performance_preference"), &value, all)
        });
        let bias = modes::bias(mode, on_battery).to_string();
        let biases = each(&self.biases(), |file| put(file, &bias, all));
        preferences.and(biases)
    }

    /// The platform profile, then the processors; nothing more where the
    /// profile refuses. A profile that something else chose for this very mode
    /// is left alone: it may have meant more by its word than we do. Where not
    /// `all`, a file that reads as wanted is not written.
    pub fn apply(&mut self, mode: Mode, on_battery: bool, all: bool) -> io::Result<()> {
        if let Some(p) = &self.platform {
            let now = read(&p.profile).unwrap_or_default();
            let theirs = self.written.as_ref() == Some(&now) && modes::mode_of(&now) == Some(mode);
            if !theirs {
                let value = modes::choice(mode, &p.choices).to_string();
                if now != value {
                    write(&p.profile, &value)?;
                }
                self.written = Some(value);
            }
        }
        self.apply_cpu(mode, on_battery, all)
    }

    /// At a start: a profile that already means `mode` is taken as it is.
    pub fn adopt(&mut self, mode: Mode) {
        self.written = self
            .platform
            .as_ref()
            .and_then(|p| read(&p.profile).ok())
            .filter(|now| modes::mode_of(now) == Some(mode));
    }

    /// The mode something else put the platform profile in, if it did and the
    /// mode is one we offer. Only then is the value noted.
    pub fn changed_outside(&mut self) -> Option<Mode> {
        let now = read(&self.platform.as_ref()?.profile).ok()?;
        if self.written.as_deref() == Some(&now) {
            return None;
        }
        let mode = modes::mode_of(&now).filter(|m| self.offered().contains(m))?;
        self.written = Some(now);
        Some(mode)
    }
}
