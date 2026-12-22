//! The text caret the core reads from the design tokens (kit/docs/caret.md).

use kit_core::style::{Color, ColorValue};
use kit_core::theme::{CaretExtent, caret, caret_from, selection_radius, selection_radius_from};

#[test]
fn the_theme_gives_square_selection_corners() {
    // The owner, 2026-12-22 (T207): "Let's not round text selection."
    assert_eq!(selection_radius(), 0.0);
    assert_eq!(selection_radius_from(":root { --selection-radius: 2px; }"), 2.0);
    assert_eq!(selection_radius_from(":root { --selection-radius: wide; }"), 0.0, "a token that does not read is square");
    assert_eq!(selection_radius_from(""), 0.0, "a missing token is square");
}

#[test]
fn the_theme_gives_the_measured_caret() {
    let c = caret();
    // The whole line box, as AppKit draws it in a line of the font's own height (T207).
    assert_eq!((c.width, c.radius, c.extent), (2.0, 1.0, CaretExtent::Line(1.0)));
    assert_eq!(c.extent.height(13.0, 16.0), 16.0);
    assert!((CaretExtent::Em(1.21).height(13.0, 18.0) - 15.73).abs() < 1e-3);
    assert_eq!(CaretExtent::Em(1.21).height(13.0, 14.0), 14.0, "never taller than the line box");
    assert_eq!(c.ink, Some(ColorValue::LightDark { l: Color::rgb(0xf0b100), d: Color::rgb(0xd08700) }), "the accent, as macOS draws it (the owner's choice)");
    let b = c.blink;
    assert_eq!((b.on, b.fade_out, b.off, b.fade_in, b.steps), (0.5, 0.15, 0.2, 0.15, 4));
    assert!((b.period() - 1.0).abs() < 1e-6);
}

#[test]
fn the_cycle_holds_then_fades_in_held_steps() {
    let b = caret().blink;
    // (seconds after the last key, opacity), as AppKit's caret was sampled in the macOS test VM.
    let samples = [
        (0.0, 1.0),
        (0.6, 1.0),
        (0.66, 1.0),
        (0.70, 0.75),
        (0.74, 0.5),
        (0.78, 0.25),
        (0.81, 0.0),
        (0.99, 0.0),
        (1.01, 0.0),
        (1.04, 0.25),
        (1.08, 0.5),
        (1.12, 0.75),
        (1.16, 1.0),
        (1.64, 1.0),
        (1.70, 0.75),
    ];
    for (t, want) in samples {
        assert_eq!(b.opacity_at(t), want, "at {t} s");
    }
}

#[test]
fn ink_reads_a_colour_token_and_bad_tokens_fall_back() {
    let css = "--color-accent: light-dark(#f0b100, #d08700);\n--caret-ink: var(--color-accent);\n--caret-width: wide;";
    let c = caret_from(css);
    assert_eq!(c.ink, Some(ColorValue::LightDark { l: Color::rgb(0xf0b100), d: Color::rgb(0xd08700) }));
    assert_eq!(c.width, 2.0, "an unreadable width falls back to the measured one");
    assert_eq!(c.blink.steps, 4, "a missing token falls back too");
    assert_eq!(caret_from("--caret-extent: 1.21em;").extent, CaretExtent::Em(1.21));
    assert_eq!(caret_from("--caret-extent: 0.8;").extent, CaretExtent::Line(0.8));
    assert_eq!(caret_from("--caret-extent: tall;").extent, CaretExtent::Line(1.0), "an unreadable extent falls back to the line box");
    assert_eq!(caret_from("--caret-extent: font;").extent, CaretExtent::Line(1.0), "the font's own extent is gone (T042): it reads as unreadable");
}
