//! Touchpad settings (T370, D200: the compositor owns how a trackpad
//! behaves, for every app): tap to click, tap and drag, natural scrolling
//! and disabling the pad while typing, applied through the input library to
//! every touchpad, at start and to one plugged in later, and changed on a
//! running session through the control socket (`set_touchpad`).
//!
//! A touchpad is a device the library can tap on (a tap finger count above
//! 0). A setting a pad does not offer is left alone and reported as such.

use smithay::reexports::input::Device;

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
    /// Settings app; a proposal, the owner's to settle (T370).
    /// - Tap to click on: the owner asked for it on the hardware ("we'll
    ///   need an option to support tap-to-click"); the input library has it
    ///   off by default.
    /// - Tap and drag, natural scrolling and disable while typing on: what
    ///   the library already gave the laptop's own touchpad the night the
    ///   owner first used our desktop on it, set here so that every pad
    ///   behaves the same.
    pub const DEFAULT: Settings = Settings { tap_to_click: true, tap_and_drag: true, natural_scrolling: true, disable_while_typing: true };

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

    /// A pad that records what it was told.
    #[derive(Default)]
    struct FakePad {
        fingers: u32,
        natural: bool,
        dwt: bool,
        refuse: bool,
        tap: Option<bool>,
        drag: Option<bool>,
        natural_on: Option<bool>,
        dwt_on: Option<bool>,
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
        let a = apply(&mut p, &Settings::DEFAULT);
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
    fn settings_by_name() {
        let mut s = Settings::DEFAULT;
        for n in Settings::NAMES {
            assert_eq!(s.get(n), Some(true));
            assert!(s.set(n, false));
            assert_eq!(s.get(n), Some(false));
        }
        assert!(!s.set("speed", true));
        assert_eq!(s.get("speed"), None);
    }
}
