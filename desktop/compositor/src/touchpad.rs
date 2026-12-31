//! Touchpad settings (T370, D200: the compositor owns how a trackpad
//! behaves, for every app): tap to click, tap and drag, natural scrolling
//! and disabling the pad while typing, applied through the input library to
//! every touchpad, at start and to one plugged in later, and changed on a
//! running session through the control socket (`set_touchpad`).
//!
//! A touchpad is a device the library can tap on (a tap finger count above
//! 0). A setting a pad does not offer is left alone and reported as such.

use smithay::reexports::input::Device;

/// The input library's units a millimeter of a finger's travel on a touchpad,
/// where no acceleration is asked for: a swipe's `dx_unaccelerated` and a
/// finger's scroll (swipe.rs, edge_swipe.rs; T2925). About 10.5, on every
/// touchpad.
///
/// The library's `touchpad_constant_filter` (libinput 1.32.0, the base's pin,
/// `src/filter-touchpad.c`) brings the travel to the units of a mouse of 1000
/// dots an inch and then multiplies it by its `baseline`, 0.9, and its
/// `TP_MAGIC_SLOWDOWN`, 0.2968. A scroll goes through the same function
/// (`touchpad_scroll_filter`). `libinput.h` tells of the first step only.
pub const UNITS_PER_MM: f64 = 1000.0 / 25.4 * 0.9 * 0.2968;

/// The four settings, the same for every touchpad.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    pub tap_to_click: bool,
    pub tap_and_drag: bool,
    pub natural_scrolling: bool,
    pub disable_while_typing: bool,
}

impl Settings {
    /// The session's start values until a person can change them in the
    /// Settings app (T372); a proposal, the owner's to settle (T370). Our
    /// choice for every touchpad, whatever the input library's own default
    /// for it:
    /// - Tap to click on: the owner asked for it ("we'll need an option to
    ///   support tap-to-click"); the input library has it off by default.
    /// - Tap and drag off: with it on, every single tap waits for a possible
    ///   second touch before its click is sent, and the owner found taps
    ///   late on the laptop; with it off they said "Yeah that's much better"
    ///   (2026-12-21, relayed by the Mac coordinator). macOS ships with
    ///   dragging by tap off too. It stays a setting (`set_touchpad`).
    /// - Natural scrolling on: the content follows the fingers, as our apps'
    ///   scrolling was designed for (kit/docs/scrolling.md).
    /// - Disable while typing on: a palm on the pad while typing does not
    ///   move the pointer or click.
    pub const DEFAULT: Settings = Settings { tap_to_click: true, tap_and_drag: false, natural_scrolling: true, disable_while_typing: true };

    pub const NAMES: [&'static str; 4] = ["tap_to_click", "tap_and_drag", "natural_scrolling", "disable_while_typing"];

    pub fn get(&self, name: &str) -> Option<bool> {
        match name {
            "tap_to_click" => Some(self.tap_to_click),
            "tap_and_drag" => Some(self.tap_and_drag),
            "natural_scrolling" => Some(self.natural_scrolling),
            "disable_while_typing" => Some(self.disable_while_typing),
            _ => None,
        }
    }

    pub fn set(&mut self, name: &str, on: bool) -> bool {
        let field = match name {
            "tap_to_click" => &mut self.tap_to_click,
            "tap_and_drag" => &mut self.tap_and_drag,
            "natural_scrolling" => &mut self.natural_scrolling,
            "disable_while_typing" => &mut self.disable_while_typing,
            _ => return false,
        };
        *field = on;
        true
    }
}

/// What applying the settings did on one pad: for each setting, whether it
/// took (`Some(true)`), was refused by the library (`Some(false)`), or is
/// not offered by the pad (`None`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Applied {
    pub tap_to_click: Option<bool>,
    pub tap_and_drag: Option<bool>,
    pub natural_scrolling: Option<bool>,
    pub disable_while_typing: Option<bool>,
}

/// The input library's calls for one device, so that the mapping from the
/// settings to them is checked without a device (the tests' `FakePad`).
pub trait Pad {
    fn tap_fingers(&self) -> u32;
    fn set_tap(&mut self, on: bool) -> bool;
    fn set_tap_drag(&mut self, on: bool) -> bool;
    fn has_natural_scroll(&self) -> bool;
    fn set_natural_scroll(&mut self, on: bool) -> bool;
    fn has_dwt(&self) -> bool;
    fn set_dwt(&mut self, on: bool) -> bool;
}

/// The touchpads there are, and the values in force: a touchpad added
/// (at start or plugged in later) gets the values in force then, and a
/// change of values goes to every touchpad there is. Nothing is kept past
/// the compositor's end.
pub struct Pads<P> {
    settings: Settings,
    list: Vec<(P, Applied)>,
}

impl<P: Pad + PartialEq> Pads<P> {
    pub fn new(settings: Settings) -> Self {
        Pads { settings, list: Vec::new() }
    }

    pub fn settings(&self) -> Settings {
        self.settings
    }

    /// A device added: kept and given the values in force if it is a
    /// touchpad; what that did, or None for another device.
    pub fn add(&mut self, mut pad: P) -> Option<Applied> {
        if !is_touchpad(&pad) {
            return None;
        }
        let applied = apply(&mut pad, &self.settings);
        self.list.push((pad, applied));
        Some(applied)
    }

    pub fn remove(&mut self, pad: &P) {
        self.list.retain(|(p, _)| p != pad);
    }

    /// New values, applied now to every touchpad there is.
    pub fn set(&mut self, settings: Settings) {
        self.settings = settings;
        for (pad, applied) in &mut self.list {
            *applied = apply(pad, &settings);
        }
    }

    pub fn each(&self) -> impl Iterator<Item = &(P, Applied)> {
        self.list.iter()
    }
}

/// Whether a device is a touchpad: the library can tap on it.
pub fn is_touchpad(pad: &impl Pad) -> bool {
    pad.tap_fingers() > 0
}

/// The settings applied to one touchpad.
pub fn apply(pad: &mut impl Pad, s: &Settings) -> Applied {
    let taps = pad.tap_fingers() > 0;
    Applied {
        tap_to_click: taps.then(|| pad.set_tap(s.tap_to_click)),
        // Tap and drag needs taps: off whenever tapping is off, so that a
        // pad never drags on a tap it does not click on.
        tap_and_drag: taps.then(|| pad.set_tap_drag(s.tap_to_click && s.tap_and_drag)),
        natural_scrolling: pad.has_natural_scroll().then(|| pad.set_natural_scroll(s.natural_scrolling)),
        disable_while_typing: pad.has_dwt().then(|| pad.set_dwt(s.disable_while_typing)),
    }
}

impl Pad for Device {
    fn tap_fingers(&self) -> u32 {
        self.config_tap_finger_count()
    }
    fn set_tap(&mut self, on: bool) -> bool {
        self.config_tap_set_enabled(on).is_ok()
    }
    fn set_tap_drag(&mut self, on: bool) -> bool {
        self.config_tap_set_drag_enabled(on).is_ok()
    }
    fn has_natural_scroll(&self) -> bool {
        self.config_scroll_has_natural_scroll()
    }
    fn set_natural_scroll(&mut self, on: bool) -> bool {
        self.config_scroll_set_natural_scroll_enabled(on).is_ok()
    }
    fn has_dwt(&self) -> bool {
        self.config_dwt_is_available()
    }
    fn set_dwt(&mut self, on: bool) -> bool {
        self.config_dwt_set_enabled(on).is_ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_millimeter_is_about_ten_and_a_half_units() {
        assert!((UNITS_PER_MM - 10.516).abs() < 0.001, "{UNITS_PER_MM}");
    }

    /// A pad that records what it was told.
    #[derive(Default)]
    struct FakePad {
        id: u32,
        fingers: u32,
        natural: bool,
        dwt: bool,
        refuse: bool,
        tap: Option<bool>,
        drag: Option<bool>,
        natural_on: Option<bool>,
        dwt_on: Option<bool>,
    }

    /// The same device, as libinput's devices compare.
    impl PartialEq for FakePad {
        fn eq(&self, other: &Self) -> bool {
            self.id == other.id
        }
    }

    impl Pad for FakePad {
        fn tap_fingers(&self) -> u32 {
            self.fingers
        }
        fn set_tap(&mut self, on: bool) -> bool {
            self.tap = Some(on);
            !self.refuse
        }
        fn set_tap_drag(&mut self, on: bool) -> bool {
            self.drag = Some(on);
            !self.refuse
        }
        fn has_natural_scroll(&self) -> bool {
            self.natural
        }
        fn set_natural_scroll(&mut self, on: bool) -> bool {
            self.natural_on = Some(on);
            !self.refuse
        }
        fn has_dwt(&self) -> bool {
            self.dwt
        }
        fn set_dwt(&mut self, on: bool) -> bool {
            self.dwt_on = Some(on);
            !self.refuse
        }
    }

    fn touchpad() -> FakePad {
        FakePad { fingers: 3, natural: true, dwt: true, ..Default::default() }
    }

    const NONE: Settings = Settings { tap_to_click: false, tap_and_drag: false, natural_scrolling: false, disable_while_typing: false };

    #[test]
    fn each_setting_reaches_its_call() {
        let mut p = touchpad();
        let all = Settings { tap_and_drag: true, ..Settings::DEFAULT };
        let a = apply(&mut p, &all);
        assert_eq!((p.tap, p.drag, p.natural_on, p.dwt_on), (Some(true), Some(true), Some(true), Some(true)));
        assert_eq!(a, Applied { tap_to_click: Some(true), tap_and_drag: Some(true), natural_scrolling: Some(true), disable_while_typing: Some(true) });

        apply(&mut p, &NONE);
        assert_eq!((p.tap, p.drag, p.natural_on, p.dwt_on), (Some(false), Some(false), Some(false), Some(false)));

        // One at a time: only its own call is told on.
        for name in Settings::NAMES {
            let mut s = NONE;
            assert!(s.set(name, true));
            let mut p = touchpad();
            apply(&mut p, &s);
            let got = [p.tap, p.drag, p.natural_on, p.dwt_on];
            // Tap and drag alone stays off: it needs taps.
            let want = Settings::NAMES.map(|n| Some(n == name && name != "tap_and_drag"));
            assert_eq!(got, want, "{name}");
        }
    }

    /// T370: by default a tap clicks at once, without tap and drag (its
    /// wait for a second touch made taps late); the rest on.
    #[test]
    fn the_default_taps_to_click_without_tap_and_drag() {
        let d = Settings::DEFAULT;
        assert_eq!((d.tap_to_click, d.tap_and_drag, d.natural_scrolling, d.disable_while_typing), (true, false, true, true));
        let mut p = touchpad();
        let a = apply(&mut p, &d);
        assert_eq!((p.tap, p.drag, p.natural_on, p.dwt_on), (Some(true), Some(false), Some(true), Some(true)));
        // Every call was taken, tap and drag's (told off) too.
        assert_eq!(a, Applied { tap_to_click: Some(true), tap_and_drag: Some(true), natural_scrolling: Some(true), disable_while_typing: Some(true) });
    }

    #[test]
    fn tap_and_drag_follows_tap_to_click() {
        let mut p = touchpad();
        apply(&mut p, &Settings { tap_to_click: false, tap_and_drag: true, ..Settings::DEFAULT });
        assert_eq!((p.tap, p.drag), (Some(false), Some(false)));
        apply(&mut p, &Settings { tap_to_click: true, tap_and_drag: false, ..Settings::DEFAULT });
        assert_eq!((p.tap, p.drag), (Some(true), Some(false)));
    }

    #[test]
    fn what_a_device_does_not_offer_is_left_alone() {
        // A mouse: no taps, natural scrolling only.
        let mut m = FakePad { fingers: 0, natural: true, ..Default::default() };
        assert!(!is_touchpad(&m));
        let a = apply(&mut m, &Settings::DEFAULT);
        assert_eq!((m.tap, m.drag, m.dwt_on), (None, None, None));
        assert_eq!(a, Applied { natural_scrolling: Some(true), ..Default::default() });
        // A pad with taps only.
        let mut p = FakePad { fingers: 2, ..Default::default() };
        assert!(is_touchpad(&p));
        let a = apply(&mut p, &Settings::DEFAULT);
        assert_eq!(a, Applied { tap_to_click: Some(true), tap_and_drag: Some(true), ..Default::default() });
        assert_eq!((p.natural_on, p.dwt_on), (None, None));
    }

    #[test]
    fn a_refusal_is_reported() {
        let mut p = FakePad { refuse: true, ..touchpad() };
        let a = apply(&mut p, &Settings::DEFAULT);
        assert_eq!(a, Applied { tap_to_click: Some(false), tap_and_drag: Some(false), natural_scrolling: Some(false), disable_while_typing: Some(false) });
    }

    #[test]
    fn a_touchpad_plugged_in_later_gets_the_values_in_force() {
        let mut pads = Pads::new(Settings::DEFAULT);
        assert_eq!(pads.add(FakePad { id: 1, ..touchpad() }).map(|a| a.tap_to_click), Some(Some(true)));
        // Changed on the running session: the pad there gets it.
        pads.set(Settings { tap_to_click: false, natural_scrolling: false, ..Settings::DEFAULT });
        let first = &pads.each().next().unwrap().0;
        assert_eq!((first.tap, first.drag, first.natural_on), (Some(false), Some(false), Some(false)));
        // Plugged in after the change: the values in force, not the start values.
        pads.add(FakePad { id: 2, ..touchpad() });
        let second = &pads.each().nth(1).unwrap().0;
        assert_eq!((second.tap, second.drag, second.natural_on, second.dwt_on), (Some(false), Some(false), Some(false), Some(true)));
        // A device that is not a touchpad is not kept.
        assert_eq!(pads.add(FakePad { id: 3, natural: true, ..Default::default() }), None);
        assert_eq!(pads.each().count(), 2);
        // Unplugged: gone, and a later change reaches the other only.
        pads.remove(&FakePad { id: 1, ..Default::default() });
        assert_eq!(pads.each().map(|(p, _)| p.id).collect::<Vec<_>>(), vec![2]);
        pads.set(Settings::DEFAULT);
        assert_eq!(pads.each().next().unwrap().0.tap, Some(true));
    }

    #[test]
    fn settings_by_name() {
        let mut s = Settings::DEFAULT;
        for n in Settings::NAMES {
            assert_eq!(s.get(n), Some(n != "tap_and_drag"));
            assert!(s.set(n, true));
            assert_eq!(s.get(n), Some(true));
            assert!(s.set(n, false));
            assert_eq!(s.get(n), Some(false));
        }
        assert!(!s.set("speed", true));
        assert_eq!(s.get("speed"), None);
    }
}
