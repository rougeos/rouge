//! The classes made from the accent (kit/design/accent.md): the name is kept beside our own color,
//! and the core's rule gives the theme's own values back for our own accent.

use kit_core::accent::{Accent, now, within};
use kit_core::style::{Color, ColorValue};
use kit_style_resolve::Resolver;
use serde_json::{Value, json};

fn value(r: &Resolver, class: &str) -> (Value, ColorValue) {
    let (style, issues) = r.resolve(&[class]);
    assert!(issues.is_empty(), "{class}: {issues:?}");
    (style["fill"].clone(), serde_json::from_value(style["fill"].clone()).expect(class))
}

fn fill(r: &Resolver, class: &str) -> (Value, [Color; 2]) {
    let (json, color) = value(r, class);
    (json, [false, true].map(|dark| color.resolve(dark)))
}

/// Every token of the theme that names a chosen color.
fn tokens() -> Vec<String> {
    let theme = kit_style_resolve::DESIGN_THEME;
    theme.lines().filter_map(|l| Some(l.trim().strip_prefix("--color-")?.split_once(": var(--chosen-")?)).map(|(name, rest)| {
        assert!(rest.starts_with(&format!("{name}, ")), "--color-{name} takes the place of the same name");
        name.to_string()
    }).collect()
}

#[test]
fn our_own_accent_gives_the_themes_own_colors() {
    let r = Resolver::new(None);
    let tokens = tokens();
    assert_eq!(tokens.len(), 8, "{tokens:?}");
    for class in tokens.iter().map(|t| format!("bg-{t}")).chain(["bg-accent/20".into(), "bg-accent-ink/15".into()]) {
        let ColorValue::Chosen { a: part, l, d } = value(&r, &class).1 else { panic!("{class} does not follow the accent") };
        let made = Accent::of(now());
        assert_eq!([made.color(part, false, l), made.color(part, true, d)], [l, d], "{class}");
    }
    assert_eq!(fill(&r, "bg-accent").1[0], now(), "the core's own copy of it");
}

#[test]
fn another_accent_changes_each_of_them() {
    let r = Resolver::new(None);
    let colors = || tokens().iter().map(|t| fill(&r, &format!("bg-{t}")).1).collect::<Vec<_>>();
    let (ours, blue) = (colors(), within(Some(Color::rgb(0x1d4ed8)), colors));
    let same: Vec<_> = tokens().into_iter().zip(ours.iter().zip(&blue)).filter(|(_, (a, b))| a == b).map(|(t, _)| t).collect();
    assert_eq!(same, ["on-accent"], "white marks stay white on a deep accent");
}

#[test]
fn a_theme_that_sets_its_own_accent_keeps_it() {
    let r = Resolver::new(Some("@theme inline { --color-accent: #6b5cf2; }"));
    let (value, colors) = within(Some(Color::rgb(0x2b7fff)), || fill(&r, "bg-accent"));
    assert_eq!(value, json!("#6b5cf2ff"));
    assert_eq!(colors, [Color::rgb(0x6b5cf2); 2]);
}

#[test]
fn the_name_is_kept_through_an_opacity() {
    let (value, _) = fill(&Resolver::new(None), "bg-accent/20");
    assert_eq!(value, json!({ "l": "#f0b10033", "d": "#d0870033", "a": "accent" }));
}
