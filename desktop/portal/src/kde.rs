//! Our font and colors as Qt's and KDE's apps read them (T2534, D223): under KDE's names from the
//! settings portal, and in a `kdeglobals` of ours that `rouge-gtk-style` writes. Both are made here,
//! so that they say the same. The colors are the design's (`kde-colors.rs`).
use std::collections::BTreeMap;
use std::fmt::Write as _;

use kit_core::accent::{Accent, Part, contrast};
use kit_core::style::Color;

use crate::appearance::{Appearance, Scheme, Setting, Value};

/// The contrast that words need on what is under them.
const READS: f64 = 4.5;

/// The colors of light, or of dark: red, green and blue.
pub struct Look {
    window: [u8; 3],
    view: [u8; 3],
    other: [u8; 3],
    button: [u8; 3],
    ink: [u8; 3],
    faint: [u8; 3],
    negative: [u8; 3],
    neutral: [u8; 3],
    positive: [u8; 3],
}

include!("kde-colors.rs");

/// `QFont`'s sixteen fields, for the families and sizes that GTK is told (`appearance.rs`). With ten,
/// Qt takes the weight for one of Qt 5's, and 400 for the blackest.
const FONT: &str = "Inter Variable,9.75,-1,5,400,0,0,0,0,0,0,0,0,0,0,1";
const FIXED: &str = "CommitMonoV143,9,-1,5,400,0,0,0,0,0,0,0,0,0,0,1";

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
    // The framework's rule (design/accent.md), which for our own accent gives the theme's values.
    let [red, green, blue] = appearance.accent;
    let rule = Accent::of(solid([red, green, blue]));
    let of = |part| {
        let color = rule.color(part, is_dark, solid(look.ink));
        [color.r, color.g, color.b]
    };
    let (accent, on_accent) = (of(Part::Accent), of(Part::AccentInk));
    // In light the accent is too pale to read as words, and its pressed color less often.
    let words = if is_dark { accent } else { of(Part::AccentActive) };
    // High contrast has no tokens of its own: the faint words are written as the others.
    let faint = if appearance.is_high_contrast { look.ink } else { look.faint };
    let text = |namespace, key, value| Setting { namespace, key, value: Value::Text(value) };
    let mut all: Vec<Setting> = ["font", "menuFont", "toolBarFont", "taskbarFont", "smallestReadableFont"].map(|key| text(GENERAL, key, FONT)).into();
    all.push(text(GENERAL, "fixed", FIXED));
    all.push(text(MANAGER, "activeFont", FONT));
    all.push(text(ICONS, "Theme", if is_dark { "breeze-dark" } else { "breeze" }));
    // Of each group: its background and the other one for every second row. In the selection every word
    // is the accent's ink: the accent on itself would not be seen.
    for (namespace, back, other) in [
        (WINDOW, look.window, look.other),
        (HEADER, look.window, look.other),
        (VIEW, look.view, look.other),
        (BUTTON, look.button, look.other),
        (TOOLTIP, look.other, look.view),
        (COMPLEMENTARY, look.window, look.other),
        (SELECTION, accent, accent),
    ] {
        let is_selection = namespace == SELECTION;
        let ink = if is_selection { on_accent } else { look.ink };
        // Words in the accent where they can be read on both, else the ink.
        let link = if !is_selection && [back, other].iter().all(|&under| contrast(solid(words), solid(under)) >= READS) { words } else { ink };
        let state = |color| if is_selection { on_accent } else { color };
        all.extend(
            [
                ("BackgroundNormal", back),
                ("BackgroundAlternate", other),
                ("ForegroundNormal", ink),
                ("ForegroundInactive", state(faint)),
                ("ForegroundActive", link),
                ("ForegroundLink", link),
                ("ForegroundVisited", link),
                ("ForegroundNegative", state(look.negative)),
                ("ForegroundNeutral", state(look.neutral)),
                ("ForegroundPositive", state(look.positive)),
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

fn solid([red, green, blue]: [u8; 3]) -> Color {
    Color { r: red, g: green, b: blue, a: 255 }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::appearance::{ACCENT, NAMESPACES as ALL};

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
    fn light_dark_and_high_contrast() {
        for (text, expected) in [
            ("{}", ["229,229,229", "26,26,26", "107,107,107", "240,177,0", "26,26,26", "149,108,0", "RougeLight-f0b100", "breeze"]),
            (r#"{"colorScheme":"dark"}"#, ["24,24,24", "231,231,231", "155,155,155", "208,135,0", "26,26,26", "208,135,0", "RougeDark-f0b100", "breeze-dark"]),
            (r#"{"colorScheme":"light","contrast":"high"}"#, ["229,229,229", "26,26,26", "26,26,26", "240,177,0", "26,26,26", "149,108,0", "RougeLight-f0b100-high", "breeze"]),
            (r#"{"colorScheme":"dark","contrast":"high"}"#, ["24,24,24", "231,231,231", "231,231,231", "208,135,0", "26,26,26", "208,135,0", "RougeDark-f0b100-high", "breeze-dark"]),
        ] {
            assert_eq!(told(text), expected, "{text}");
        }
    }

    #[test]
    fn an_accent_of_their_own_goes_by_the_framework_s_rule() {
        let written = |color: Color| format!("{},{},{}", color.r, color.g, color.b);
        // The last takes neither white nor our dark ink at 4.5:1.
        for (accent, is_dark) in [([0x91, 0x41, 0xac], false), ([0x2e, 0xc2, 0x7e], true), ([0x77, 0x77, 0x77], false)] {
            let a = Appearance { accent, scheme: if is_dark { Scheme::Dark } else { Scheme::Light }, ..Appearance::default() };
            let rule = Accent::of(solid(accent));
            assert_eq!(get(&a, "Colors:Selection", "BackgroundNormal"), written(rule.color(Part::Accent, is_dark, Color::BLACK)), "{accent:?}");
            assert_eq!(get(&a, "Colors:Selection", "ForegroundNormal"), written(rule.color(Part::AccentInk, is_dark, Color::BLACK)), "{accent:?}");
        }
        assert_eq!(get(&Appearance { accent: [0x77, 0x77, 0x77], ..Appearance::default() }, "Colors:Selection", "ForegroundNormal"), "0,0,0");
    }

    /// Every foreground of every group on both its backgrounds, over a grid of accents. The faint words
    /// and the three states are the design's own tokens, whatever the accent, and are only held to what
    /// they have on the darkest button.
    #[test]
    fn every_word_can_be_read_on_its_ground() {
        let steps: &[u8] = &[0, 51, 102, 153, 204, 255];
        let grid = steps.iter().flat_map(|&r| steps.iter().flat_map(move |&g| steps.iter().map(move |&b| [r, g, b])));
        let mut low = Vec::new();
        for accent in grid.chain([ACCENT, [0x77, 0x77, 0x77]]) {
            for scheme in [Scheme::Light, Scheme::Dark] {
                let all = settings(&Appearance { accent, scheme, ..Appearance::default() });
                let color = |namespace: &str, key: &str| match all.iter().find(|s| s.namespace == namespace && s.key == key).map(|s| s.value) {
                    Some(Value::Rgb(color)) => solid(color),
                    _ => panic!("{namespace} {key}"),
                };
                for group in all.iter().filter(|s| s.key.starts_with("Foreground")) {
                    let of_the_design = group.namespace != SELECTION && ["Inactive", "Negative", "Neutral", "Positive"].iter().any(|end| group.key.ends_with(end));
                    for ground in ["BackgroundNormal", "BackgroundAlternate"] {
                        let found = contrast(color(group.namespace, group.key), color(group.namespace, ground));
                        if found < if of_the_design { 2.3 } else { READS } {
                            low.push(format!("{accent:?} {scheme:?} {} {} on {ground}: {found:.2}", group.namespace, group.key));
                        }
                    }
                }
            }
        }
        assert!(low.is_empty(), "{} too faint: {:#?}", low.len(), low.iter().take(8).collect::<Vec<_>>());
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
