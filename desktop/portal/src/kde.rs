//! Our font and colors as Qt's and KDE's apps read them (T2534, D223): under KDE's names from the
//! settings portal, and in a `kdeglobals` of ours that `rouge-gtk-style` writes. Both are made here,
//! so that they say the same. The colors are the design's (`kde-colors.rs`).
use std::collections::BTreeMap;
use std::fmt::Write as _;

use crate::appearance::{ACCENT, Appearance, Scheme, Setting, Value};

/// The colors of light, or of dark: red, green and blue.
pub struct Look {
    window: [u8; 3],
    view: [u8; 3],
    other: [u8; 3],
    button: [u8; 3],
    ink: [u8; 3],
    faint: [u8; 3],
    link: [u8; 3],
    negative: [u8; 3],
    neutral: [u8; 3],
    positive: [u8; 3],
    /// Ours. An accent of the person's own takes its place.
    accent: [u8; 3],
    /// White, and our dark ink: what is written on an accent.
    on_accent: [u8; 3],
    accent_ink: [u8; 3],
}

include!("kde-colors.rs");

/// `QFont`'s sixteen fields, for the families and sizes that GTK is told (`appearance.rs`). With ten,
/// Qt takes the weight for one of Qt 5's, and 400 for the blackest.
const FONT: &str = "Inter Variable,9.75,-1,5,400,0,0,0,0,0,0,0,0,0,0,1";
const FIXED: &str = "Fira Code,9,-1,5,400,0,0,0,0,0,0,0,0,0,0,1";

const GENERAL: &str = "org.kde.kdeglobals.General";
const MANAGER: &str = "org.kde.kdeglobals.WM";
const ICONS: &str = "org.kde.kdeglobals.Icons";
const WINDOW: &str = "org.kde.kdeglobals.Colors:Window";
const HEADER: &str = "org.kde.kdeglobals.Colors:Header";
const VIEW: &str = "org.kde.kdeglobals.Colors:View";
const BUTTON: &str = "org.kde.kdeglobals.Colors:Button";
const TOOLTIP: &str = "org.kde.kdeglobals.Colors:Tooltip";
const COMPLEMENTARY: &str = "org.kde.kdeglobals.Colors:Complementary";
const SELECTION: &str = "org.kde.kdeglobals.Colors:Selection";
pub const NAMESPACES: [&str; 10] = [GENERAL, MANAGER, ICONS, WINDOW, HEADER, VIEW, BUTTON, TOOLTIP, COMPLEMENTARY, SELECTION];

/// Every value under KDE's names, always the same keys in the same order. The color scheme's name is
/// last: KDE reads all of its colors again when it changes, so it is signaled after them.
pub fn settings(appearance: &Appearance) -> Vec<Setting> {
    let is_dark = appearance.scheme == Scheme::Dark;
    let look = if is_dark { &DARK } else { &LIGHT };
    let is_ours = appearance.accent == ACCENT;
    let accent = if is_ours { look.accent } else { appearance.accent };
    let link = if is_ours { look.link } else { accent };
    let on_accent = if contrast(look.on_accent, accent) >= 4.5 { look.on_accent } else { look.accent_ink };
    // High contrast has no tokens of its own: the faint words are written as the others.
    let faint = if appearance.is_high_contrast { look.ink } else { look.faint };
    let text = |namespace, key, value| Setting { namespace, key, value: Value::Text(value) };
    let mut all: Vec<Setting> = ["font", "menuFont", "toolBarFont", "taskbarFont", "smallestReadableFont"].map(|key| text(GENERAL, key, FONT)).into();
    all.push(text(GENERAL, "fixed", FIXED));
    all.push(text(MANAGER, "activeFont", FONT));
    all.push(text(ICONS, "Theme", if is_dark { "breeze-dark" } else { "breeze" }));
    // Of each group: its background, the other one for every second row, and the words on it.
    for (namespace, back, other, ink, faint) in [
        (WINDOW, look.window, look.other, look.ink, faint),
        (HEADER, look.window, look.other, look.ink, faint),
        (VIEW, look.view, look.other, look.ink, faint),
        (BUTTON, look.button, accent, look.ink, faint),
        (TOOLTIP, look.other, look.view, look.ink, faint),
        (COMPLEMENTARY, look.window, look.other, look.ink, faint),
        (SELECTION, accent, accent, on_accent, on_accent),
    ] {
        all.extend(
            [
                ("BackgroundNormal", back),
                ("BackgroundAlternate", other),
                ("ForegroundNormal", ink),
                ("ForegroundInactive", faint),
                ("ForegroundActive", accent),
                ("ForegroundLink", link),
                ("ForegroundVisited", link),
                ("ForegroundNegative", look.negative),
                ("ForegroundNeutral", look.neutral),
                ("ForegroundPositive", look.positive),
                ("DecorationFocus", accent),
                ("DecorationHover", accent),
            ]
            .map(|(key, color)| Setting { namespace, key, value: Value::Rgb(color) }),
        );
    }
    let name = Value::Scheme { is_dark, accent: appearance.accent, is_high_contrast: appearance.is_high_contrast };
    all.push(Setting { namespace: GENERAL, key: "ColorScheme", value: name });
    all
}

/// The same as a file in KDE's form.
pub fn file(appearance: &Appearance) -> String {
    let mut groups: BTreeMap<&str, String> = BTreeMap::new();
    for setting in settings(appearance) {
        let (Some(group), Some(value)) = (setting.namespace.strip_prefix("org.kde.kdeglobals."), setting.value.text()) else { continue };
        let _ = writeln!(groups.entry(group).or_default(), "{}={value}", setting.key);
    }
    groups.into_iter().map(|(group, lines)| format!("[{group}]\n{lines}\n")).collect()
}

/// WCAG's contrast of two colors.
fn contrast(one: [u8; 3], other: [u8; 3]) -> f64 {
    let light = |color: [u8; 3]| {
        let [red, green, blue] = color.map(|byte| {
            let part = f64::from(byte) / 255.0;
            if part <= 0.04045 { part / 12.92 } else { ((part + 0.055) / 1.055).powf(2.4) }
        });
        0.2126 * red + 0.7152 * green + 0.0722 * blue + 0.05
    };
    let (one, other) = (light(one), light(other));
    one.max(other) / one.min(other)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::appearance::NAMESPACES as ALL;

    fn read(text: &str) -> Appearance {
        Appearance::parse(text.as_bytes()).expect(text).0
    }

    fn get(appearance: &Appearance, group: &str, key: &str) -> String {
        let found = settings(appearance).into_iter().find(|s| s.namespace.ends_with(&format!(".{group}")) && s.key == key);
        found.and_then(|s| s.value.text()).unwrap_or_default()
    }

    /// The window's ground, its words, its faint words, the accent, what is written on it, links, the
    /// scheme's name and the icons.
    fn told(text: &str) -> [String; 8] {
        let a = read(text);
        [
            ("Colors:Window", "BackgroundNormal"),
            ("Colors:Window", "ForegroundNormal"),
            ("Colors:Window", "ForegroundInactive"),
            ("Colors:Selection", "BackgroundNormal"),
            ("Colors:Selection", "ForegroundNormal"),
            ("Colors:View", "ForegroundLink"),
            ("General", "ColorScheme"),
            ("Icons", "Theme"),
        ]
        .map(|(group, key)| get(&a, group, key))
    }

    #[test]
    fn light_dark_high_contrast_and_two_accents() {
        for (text, expected) in [
            ("{}", ["229,229,229", "26,26,26", "107,107,107", "240,177,0", "26,26,26", "149,108,0", "RougeLight-f0b100", "breeze"]),
            (r#"{"colorScheme":"dark"}"#, ["24,24,24", "231,231,231", "155,155,155", "208,135,0", "26,26,26", "208,135,0", "RougeDark-f0b100", "breeze-dark"]),
            (r#"{"colorScheme":"light","contrast":"high"}"#, ["229,229,229", "26,26,26", "26,26,26", "240,177,0", "26,26,26", "149,108,0", "RougeLight-f0b100-high", "breeze"]),
            (r#"{"colorScheme":"dark","contrast":"high"}"#, ["24,24,24", "231,231,231", "231,231,231", "208,135,0", "26,26,26", "208,135,0", "RougeDark-f0b100-high", "breeze-dark"]),
            (r##"{"accentColor":"#9141ac"}"##, ["229,229,229", "26,26,26", "107,107,107", "145,65,172", "255,255,255", "145,65,172", "RougeLight-9141ac", "breeze"]),
            (r##"{"colorScheme":"dark","accentColor":"#2ec27e"}"##, ["24,24,24", "231,231,231", "155,155,155", "46,194,126", "26,26,26", "46,194,126", "RougeDark-2ec27e", "breeze-dark"]),
        ] {
            assert_eq!(told(text), expected, "{text}");
        }
    }

    /// The portal answers from `Appearance::settings`: what the file holds is exactly what it holds
    /// under KDE's names, and every one of those namespaces can be asked for.
    #[test]
    fn the_file_and_the_portal_say_the_same() {
        for text in ["{}", r##"{"colorScheme":"dark","accentColor":"#9141ac","contrast":"high"}"##] {
            let a = read(text);
            let mut served: Vec<String> = a
                .settings()
                .filter(|s| s.namespace.starts_with("org.kde."))
                .map(|s| format!("{} {}={}", s.namespace, s.key, s.value.text().unwrap_or_default()))
                .collect();
            let (mut group, mut written) = (String::new(), Vec::new());
            for line in file(&a).lines().filter(|line| !line.is_empty()) {
                match line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
                    Some(name) => group = format!("org.kde.kdeglobals.{name}"),
                    None => written.push(format!("{group} {line}")),
                }
            }
            served.sort();
            written.sort();
            assert_eq!(served, written, "{text}");
            assert_eq!(served.len(), 6 + 1 + 1 + 1 + 7 * 12);
            assert!(a.settings().all(|s| ALL.contains(&s.namespace)));
        }
    }

    #[test]
    fn the_fonts_are_those_gtk_is_told() {
        let a = Appearance::default();
        for (gtk, kde) in [("font-name", FONT), ("monospace-font-name", FIXED)] {
            let Some(Value::Text(said)) = a.settings().find(|s| s.key == gtk).map(|s| s.value) else { panic!("{gtk}") };
            let (family, size) = said.rsplit_once(' ').expect("a size");
            assert!(kde.starts_with(&format!("{family},{size},")), "{gtk}: {kde}");
        }
    }

    #[test]
    fn the_scheme_s_name_comes_after_the_colors() {
        assert_eq!(settings(&Appearance::default()).last().map(|s| s.key), Some("ColorScheme"));
    }
}
