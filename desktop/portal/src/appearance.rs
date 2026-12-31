//! The system's appearance: from the text of the person's file to the values the portal serves, with
//! the fixed ones other toolkits need beside them. No input or output here. What the file does not
//! say, or says wrongly, is the default of that one key.
use serde_json::{Map, Value as Json};

use crate::kde;
pub use crate::kde::file as kde_file;

/// Our accent, `--color-accent` of `kit/design/theme.css` in light. The portal carries one accent
/// for light and dark; the dark one would turn orange in libadwaita, which rounds it
/// (desktop/docs/proposals/other-toolkits-look.md).
pub const ACCENT: [u8; 3] = [0xf0, 0xb1, 0x00];

/// The person's file is some hundred bytes. A longer one is not taken.
pub const MAX: u64 = 16 * 1024;

/// The portal's own keys.
const APPEARANCE: &str = "org.freedesktop.appearance";
/// What GTK reads, and Firefox with it. The names are GTK's, whatever the desktop.
const INTERFACE: &str = "org.gnome.desktop.interface";
const WINDOWS: &str = "org.gnome.desktop.wm.preferences";
/// Ours: which key is for shortcuts (D257), from `keyboard.json`.
const KEYBOARD: &str = "com.rougeos.desktop.keyboard";
const OWN: [&str; 4] = [APPEARANCE, INTERFACE, WINDOWS, KEYBOARD];
/// And KDE's (kde.rs).
pub const NAMESPACES: [&str; OWN.len() + kde::NAMESPACES.len()] = {
    let mut all = [""; OWN.len() + kde::NAMESPACES.len()];
    let (ours, theirs) = all.split_at_mut(OWN.len());
    ours.copy_from_slice(&OWN);
    theirs.copy_from_slice(&kde::NAMESPACES);
    all
};

/// Our font and sizes, and the window's buttons on our side in our order (D223).
///
/// They are served because the appearance is: once the portal answers a single value, GTK 4 takes
/// all of its settings from the portal, and what is missing there is a value of GTK's own (another
/// font, a size larger, no smoothing, a close button alone).
const FIXED: [Setting; 10] = [
    // 13 and 12 px, in the points of 96 to the inch that GTK counts in. A family is named as its
    // font's file names it: an app in a sandbox has its runtime's aliases, not ours.
    fixed(INTERFACE, "font-name", Value::Text("Inter Variable 9.75")),
    fixed(INTERFACE, "document-font-name", Value::Text("Inter Variable 9.75")),
    fixed(INTERFACE, "monospace-font-name", Value::Text("CommitMonoV143 9")),
    fixed(INTERFACE, "text-scaling-factor", Value::Fraction(1.0)),
    fixed(INTERFACE, "font-antialiasing", Value::Text("grayscale")),
    // Letters as the font has them, as our own apps draw them. By itself GTK 4 stretches them to
    // whole rows of pixels but keeps the box of the unstretched ones, and a button's word lost its
    // top row (T761; test/letters.py). It goes by "font-hinting" only when told "manual".
    fixed(INTERFACE, "font-rendering", Value::Text("manual")),
    fixed(INTERFACE, "font-hinting", Value::Text("none")),
    // The icons every GTK runtime has. We have no theme of our own (T482).
    fixed(INTERFACE, "icon-theme", Value::Text("Adwaita")),
    // As the session's XCURSOR_THEME; its size, 24, is GTK's own.
    fixed(INTERFACE, "cursor-theme", Value::Text("rouge")),
    fixed(WINDOWS, "button-layout", Value::Text("close,minimize,maximize:")),
];

const fn fixed(namespace: &'static str, key: &'static str, value: Value) -> Setting {
    Setting { namespace, key, value }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scheme {
    NoPreference,
    Dark,
    Light,
}

/// The key for shortcuts. Not said is Command.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ShortcutKey {
    #[default]
    Command,
    Control,
}

impl ShortcutKey {
    /// Reads `keyboard.json`'s text, as `Appearance::parse` reads its own.
    pub fn parse(text: &[u8]) -> Result<(Self, Vec<&'static str>), &'static str> {
        let file: Map<String, Json> = serde_json::from_slice(text).map_err(|_| "it is not a JSON object")?;
        let mut wrong = Vec::new();
        let key = take(&file, "shortcutKey", Self::default(), &mut wrong, |value| match value.as_str()? {
            "command" => Some(Self::Command),
            "control" => Some(Self::Control),
            _ => None,
        });
        Ok((key, wrong))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Appearance {
    pub scheme: Scheme,
    pub accent: [u8; 3],
    pub is_high_contrast: bool,
    pub is_motion_reduced: bool,
    pub shortcut_key: ShortcutKey,
    /// Not served: whether GTK's apps are given our colors (`rouge-gtk-style`).
    pub is_coloring_other_apps: bool,
}

impl Default for Appearance {
    fn default() -> Self {
        Self { scheme: Scheme::NoPreference, accent: ACCENT, is_high_contrast: false, is_motion_reduced: false, shortcut_key: ShortcutKey::Command, is_coloring_other_apps: false }
    }
}

/// A value as the portal sends it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Value {
    Number(u32),
    Fraction(f64),
    Switch(bool),
    Text(&'static str),
    /// Red, green and blue in sRGB, from 0 to 1.
    Color(f64, f64, f64),
    /// A color as KDE writes it: "240,177,0".
    Rgb([u8; 3]),
    /// The name of KDE's color scheme. It names all that changes a color, so that it changes with them.
    Scheme { is_dark: bool, accent: [u8; 3], is_high_contrast: bool },
}

impl Value {
    /// The value as words, for those that are words to whoever reads them.
    pub fn text(self) -> Option<String> {
        match self {
            Value::Text(text) => Some(text.to_owned()),
            Value::Rgb([red, green, blue]) => Some(format!("{red},{green},{blue}")),
            Value::Scheme { is_dark, accent: [red, green, blue], is_high_contrast } => {
                let (scheme, contrast) = (if is_dark { "Dark" } else { "Light" }, if is_high_contrast { "-high" } else { "" });
                Some(format!("Rouge{scheme}-{red:02x}{green:02x}{blue:02x}{contrast}"))
            }
            Value::Number(_) | Value::Fraction(_) | Value::Switch(_) | Value::Color(..) => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Setting {
    pub namespace: &'static str,
    pub key: &'static str,
    pub value: Value,
}

impl Appearance {
    /// Reads the file's text. The names returned with it are the keys that were there and not
    /// understood. An error is a text that is not one JSON object. A key this version does not know
    /// is passed over, so that an older image still reads a newer one's file.
    pub fn parse(text: &[u8]) -> Result<(Self, Vec<&'static str>), &'static str> {
        let file: Map<String, Json> = serde_json::from_slice(text).map_err(|_| "it is not a JSON object")?;
        let default = Self::default();
        let mut wrong = Vec::new();
        let read = Self {
            scheme: take(&file, "colorScheme", default.scheme, &mut wrong, |value| match value.as_str()? {
                "dark" => Some(Scheme::Dark),
                "light" => Some(Scheme::Light),
                _ => None,
            }),
            accent: take(&file, "accentColor", default.accent, &mut wrong, |value| color(value.as_str()?)),
            is_high_contrast: take(&file, "contrast", default.is_high_contrast, &mut wrong, |value| match value.as_str()? {
                "high" => Some(true),
                "normal" => Some(false),
                _ => None,
            }),
            is_motion_reduced: take(&file, "isMotionReduced", default.is_motion_reduced, &mut wrong, Json::as_bool),
            is_coloring_other_apps: take(&file, "isColoringOtherApps", default.is_coloring_other_apps, &mut wrong, Json::as_bool),
            // Another file's: the reader of both puts it here.
            shortcut_key: default.shortcut_key,
        };
        Ok((read, wrong))
    }

    /// Everything the portal serves, always the same keys in the same order.
    pub fn settings(&self) -> impl Iterator<Item = Setting> + use<> {
        let part = |byte: u8| f64::from(byte) / 255.0;
        let [red, green, blue] = self.accent;
        let scheme = match self.scheme {
            Scheme::NoPreference => 0,
            Scheme::Dark => 1,
            Scheme::Light => 2,
        };
        let portal = |key, value| Setting { namespace: APPEARANCE, key, value };
        let chosen = [
            portal("color-scheme", Value::Number(scheme)),
            portal("accent-color", Value::Color(part(red), part(green), part(blue))),
            portal("contrast", Value::Number(self.is_high_contrast.into())),
            portal("reduced-motion", Value::Number(self.is_motion_reduced.into())),
            // The same for GTK 3, and GTK 4 before 4.20.
            fixed(INTERFACE, "enable-animations", Value::Switch(!self.is_motion_reduced)),
            fixed(KEYBOARD, "shortcut-key", Value::Text(match self.shortcut_key {
                ShortcutKey::Command => "command",
                ShortcutKey::Control => "control",
            })),
        ];
        chosen.into_iter().chain(FIXED).chain(kde::settings(self))
    }
}

/// The key's value as `read` understands it. Absent or null is the default; so is a value that is
/// not understood, and `wrong` then names the key.
fn take<T>(file: &Map<String, Json>, key: &'static str, default: T, wrong: &mut Vec<&'static str>, read: impl Fn(&Json) -> Option<T>) -> T {
    match file.get(key) {
        None | Some(Json::Null) => default,
        Some(value) => read(value).unwrap_or_else(|| {
            wrong.push(key);
            default
        }),
    }
}

/// `#rrggbb`, and nothing else a color can be written as.
fn color(text: &str) -> Option<[u8; 3]> {
    let digits = text.strip_prefix('#')?;
    // The digits are looked at one by one because the number's own reader takes a sign.
    if digits.len() != 6 || !digits.bytes().all(|digit| digit.is_ascii_hexdigit()) {
        return None;
    }
    let [_, red, green, blue] = u32::from_str_radix(digits, 16).ok()?.to_be_bytes();
    Some([red, green, blue])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(text: &str) -> (Appearance, Vec<&'static str>) {
        Appearance::parse(text.as_bytes()).expect(text)
    }

    #[test]
    fn a_whole_file() {
        let (read, wrong) = read(r##"{"colorScheme":"dark","accentColor":"#0A84ff","contrast":"high","isMotionReduced":true}"##);
        assert_eq!(read, Appearance { scheme: Scheme::Dark, accent: [0x0a, 0x84, 0xff], is_high_contrast: true, is_motion_reduced: true, ..Appearance::default() });
        assert!(wrong.is_empty());
    }

    #[test]
    fn what_is_absent_null_or_unknown_is_the_default() {
        for text in ["{}", r#"{"colorScheme":null}"#, r#"{"fromALaterImage":{"a":[1]}}"#] {
            assert_eq!(read(text), (Appearance::default(), vec![]), "{text}");
        }
    }

    #[test]
    fn a_wrong_value_costs_its_own_key_only() {
        let (read, wrong) = read(r##"{"colorScheme":"dusk","accentColor":"red","contrast":1,"isMotionReduced":true}"##);
        assert_eq!(read, Appearance { is_motion_reduced: true, ..Appearance::default() });
        assert_eq!(wrong, ["colorScheme", "accentColor", "contrast"]);
    }

    #[test]
    fn only_six_digits_are_a_color() {
        assert_eq!(color("#ffffff"), Some([255, 255, 255]));
        for text in ["", "#", "#fff", "#fffffff", "ffffff", "#+fffff", "#-00001", "#ggffff", "#é0000", "#ffffff "] {
            assert_eq!(color(text), None, "{text}");
        }
    }

    #[test]
    fn a_text_that_is_not_an_object_is_refused() {
        let deep = "[".repeat(16_000);
        let deep_inside = format!(r#"{{"a":{}"#, "[".repeat(16_000));
        for text in ["", " ", "null", "[]", "\"dark\"", "{", r#"{"colorScheme":"dark""#, "{} {}", "\0", &deep, &deep_inside] {
            assert!(Appearance::parse(text.as_bytes()).is_err());
        }
        assert!(Appearance::parse(b"{\"colorScheme\":\"\xff\"}").is_err());
    }

    /// Every cut and every single changed byte of a whole file: read or refused, never a panic.
    #[test]
    fn no_damage_panics() {
        let whole = br##"{"colorScheme":"dark","accentColor":"#0a84ff","contrast":"high","isMotionReduced":true}"##;
        for end in 0..whole.len() {
            assert!(Appearance::parse(&whole[..end]).is_err());
            for byte in 0..=255 {
                let mut text = whole.to_vec();
                text[end] = byte;
                let _ = Appearance::parse(&text);
            }
        }
    }

    #[test]
    fn what_the_portal_is_sent() {
        let sent = |text| read(text).0.settings().map(|setting| (setting.key, setting.value)).take(5).collect::<Vec<_>>();
        assert_eq!(
            sent(r##"{"colorScheme":"light","accentColor":"#ff0033","contrast":"high","isMotionReduced":true}"##),
            [
                ("color-scheme", Value::Number(2)),
                ("accent-color", Value::Color(1.0, 0.0, 0.2)),
                ("contrast", Value::Number(1)),
                ("reduced-motion", Value::Number(1)),
                ("enable-animations", Value::Switch(false)),
            ]
        );
        assert_eq!(sent("{}")[0], ("color-scheme", Value::Number(0)));
        assert_eq!(sent(r#"{"colorScheme":"dark"}"#)[0], ("color-scheme", Value::Number(1)));
    }
}
