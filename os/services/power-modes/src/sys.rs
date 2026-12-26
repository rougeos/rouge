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
}

impl CpuDriver {
    /// The name the interface gives for it.
    pub fn name(self) -> &'static str {
        match self {
            CpuDriver::Intel => "intel_pstate",
            CpuDriver::Amd => "amd_pstate",
        }
    }
}

#[derive(Debug)]
pub struct Platform {
    pub profile: PathBuf,
    pub choices: Vec<String>,
}

#[derive(Debug)]
pub struct Machine {
    /// The cpufreq policies that take an energy performance preference.
    policies: Vec<PathBuf>,
    /// The `energy_perf_bias` files.
    biases: Vec<PathBuf>,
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
    file.write_all(format!("{value}\n").as_bytes())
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

/// The kernel's one file for all platform profiles where it is there, else
/// the first class device (a computer without ACPI).
fn find_platform(root: &Path) -> Option<Platform> {
    let acpi = root.join("firmware/acpi/platform_profile");
    if acpi.exists() {
        return platform_at(acpi, &root.join("firmware/acpi/platform_profile_choices"));
    }
    let mut devices: Vec<PathBuf> = fs::read_dir(root.join("class/platform-profile"))
        .ok()?
        .flatten()
        .map(|e| e.path())
        .collect();
    devices.sort();
    devices
        .iter()
        .find_map(|d| platform_at(d.join("profile"), &d.join("choices")))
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
        let (driver, active) = match status("amd_pstate") {
            Some(s) => (CpuDriver::Amd, s == "active"),
            None => (
                CpuDriver::Intel,
                status("intel_pstate").as_deref() == Some("active"),
            ),
        };
        let policies = numbered(&cpu.join("cpufreq"), "policy")
            .into_iter()
            .filter(|p| p.join("energy_performance_preference").exists())
            .collect();
        let biases = numbered(&cpu, "cpu")
            .into_iter()
            .map(|c| c.join("power/energy_perf_bias"))
            .filter(|p| p.exists())
            .collect();
        Machine {
            policies,
            biases,
            driver,
            active,
            platform: find_platform(root),
            lean: None,
            root: root.to_path_buf(),
            written: None,
        }
    }

    pub fn has_cpu(&self) -> bool {
        !self.policies.is_empty() || !self.biases.is_empty()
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
        let Some(policy) = self.policies.first() else {
            return;
        };
        if self.driver != CpuDriver::Intel || !self.active {
            return;
        }
        let file = policy.join("energy_performance_preference");
        let Ok(before) = read(&file) else { return };
        // The governor `performance` refuses every other value.
        if let Err(e) = self.govern(policy, false) {
            eprintln!("rouge-power-modes: governor: {e}");
        }
        self.lean = half_of_balance_performance(|v| write(&file, v), || read(&file));
        if let Err(e) = write(&file, &before) {
            eprintln!("rouge-power-modes: {}: {e}", file.display());
        }
    }

    /// AMD's `performance` mode takes the governor of that name too. In every
    /// other case a governor found there is moved to `powersave`.
    fn govern(&self, policy: &Path, performance: bool) -> io::Result<()> {
        if !self.active {
            return Ok(());
        }
        let file = policy.join("scaling_governor");
        let Ok(now) = read(&file) else { return Ok(()) };
        if performance && self.driver == CpuDriver::Amd {
            write(&file, "performance")
        } else if now == "performance" {
            write(&file, "powersave")
        } else {
            Ok(())
        }
    }

    /// A system battery, and no charger that says it is online.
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
            } else {
                chargers = true;
                online |= get("online") == "1";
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

    /// The mode's preference and bias on every processor. Every file is
    /// tried; the first fault is returned.
    pub fn apply_cpu(&self, mode: Mode, on_battery: bool) -> io::Result<()> {
        let mut result = Ok(());
        let mut keep = |path: &Path, r: io::Result<()>| {
            if let Err(e) = r
                && result.is_ok()
            {
                result = Err(io::Error::new(e.kind(), format!("{}: {e}", path.display())));
            }
        };
        let value = modes::preference(mode, on_battery, self.lean);
        for policy in &self.policies {
            keep(policy, self.govern(policy, mode == Mode::Performance));
            let file = policy.join("energy_performance_preference");
            keep(&file, write(&file, &value));
        }
        let bias = modes::bias(mode, on_battery).to_string();
        for file in &self.biases {
            keep(file, write(file, &bias));
        }
        result
    }

    /// The platform profile, then the processors. A profile that something
    /// else chose for this very mode is left alone: it may have meant more
    /// by its word than we do.
    pub fn apply(&mut self, mode: Mode, on_battery: bool) -> io::Result<()> {
        let mut platform = Ok(());
        if let Some(p) = &self.platform {
            let now = read(&p.profile).unwrap_or_default();
            let theirs = self.written.as_ref() == Some(&now) && modes::mode_of(&now) == Some(mode);
            if !theirs {
                let value = modes::choice(mode, &p.choices).to_string();
                if now != value {
                    platform = write(&p.profile, &value);
                }
                self.written = Some(if platform.is_ok() { value } else { now });
            }
        }
        let cpu = self.apply_cpu(mode, on_battery);
        platform.and(cpu)
    }

    /// The mode something else put the platform profile in, if it did.
    pub fn changed_outside(&mut self) -> Option<Mode> {
        let now = read(&self.platform.as_ref()?.profile).ok()?;
        if self.written.as_deref() == Some(&now) {
            return None;
        }
        let mode = modes::mode_of(&now)?;
        self.written = Some(now);
        Some(mode)
    }
}
