//! The rules, with nothing of the kernel in them: which modes a computer
//! offers and what each one writes.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    PowerSaver,
    Balanced,
    Performance,
}

impl Mode {
    pub fn name(self) -> &'static str {
        match self {
            Mode::PowerSaver => "power-saver",
            Mode::Balanced => "balanced",
            Mode::Performance => "performance",
        }
    }

    pub fn from_name(name: &str) -> Option<Mode> {
        [Mode::PowerSaver, Mode::Balanced, Mode::Performance]
            .into_iter()
            .find(|m| m.name() == name)
    }
}

/// The platform profile's choice for a mode, if it has one of its own.
fn own_choice(mode: Mode, choices: &[String]) -> Option<&str> {
    let wanted: &[&str] = match mode {
        Mode::PowerSaver => &["low-power", "quiet"],
        Mode::Balanced => &["balanced"],
        Mode::Performance => &["performance"],
    };
    wanted
        .iter()
        .find_map(|w| choices.iter().find(|c| c == w))
        .map(String::as_str)
}

/// Whether a platform profile is one we drive: it needs `balanced`.
pub fn usable(choices: &[String]) -> bool {
    own_choice(Mode::Balanced, choices).is_some()
}

/// What to write to a platform profile for a mode: the mode's own choice, or
/// `balanced` where it has none.
pub fn choice(mode: Mode, choices: &[String]) -> &str {
    own_choice(mode, choices).unwrap_or("balanced")
}

/// The mode a platform profile's value stands for, when something else than
/// this program set it. `custom` and unknown words stand for none.
pub fn mode_of(choice: &str) -> Option<Mode> {
    match choice {
        "low-power" | "quiet" | "cool" => Some(Mode::PowerSaver),
        "balanced" | "balanced-performance" => Some(Mode::Balanced),
        "performance" => Some(Mode::Performance),
        _ => None,
    }
}

/// The modes offered: all three where the processor takes a preference, else
/// those the platform profile has a choice for. One mode alone is none.
pub fn offered(has_cpu: bool, choices: Option<&[String]>) -> Vec<Mode> {
    let all = [Mode::PowerSaver, Mode::Balanced, Mode::Performance];
    let modes: Vec<Mode> = all
        .into_iter()
        .filter(|&m| {
            has_cpu || choices.is_some_and(|c| usable(c) && own_choice(m, c).is_some())
        })
        .collect();
    if modes.len() < 2 { Vec::new() } else { modes }
}

/// The energy performance preference. `lean` is the number to write instead
/// of the kernel's `balance_performance`, where there is one.
pub fn preference(mode: Mode, on_battery: bool, lean: Option<u8>) -> String {
    match mode {
        Mode::PowerSaver => "power".into(),
        Mode::Performance => "performance".into(),
        Mode::Balanced if on_battery => "balance_power".into(),
        Mode::Balanced => match lean {
            Some(n) => n.to_string(),
            None => "balance_performance".into(),
        },
    }
}

/// The energy performance bias, 0 (speed) to 15 (saving).
pub fn bias(mode: Mode, on_battery: bool) -> u8 {
    match mode {
        Mode::PowerSaver => 15,
        Mode::Performance => 0,
        Mode::Balanced if on_battery => 8,
        Mode::Balanced => 6,
    }
}
