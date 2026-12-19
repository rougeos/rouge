//! The text caret the core reads from the design tokens (kit/docs/caret.md).

use kit_core::style::{Color, ColorValue};
use kit_core::theme::{CaretExtent, caret, caret_from};

#[test]
fn the_theme_gives_the_measured_caret() {
    let c = caret();
    // The whole line box, as AppKit draws it in a line of the font's own height (T207).
    assert_eq!((c.width, c.radius, c.extent), (2.0, 1.0, CaretExtent::Line(1.0)));
    assert_eq!(c.extent.height(13.0, 16.0), 16.0);
    assert_eq!(c.extent.around_baseline(13.0, 0.96875, 0.2412), None, "centred on the line box, not hung from the baseline");
    // `--caret-extent: font` (T048 to T207), kept: where AppKit draws it (points above and below the baseline), measured in the macOS test VM
    // (tests/bench/appkit/caret.swift): Inter, its ascender 0.96875 em and descender 0.2412 em.
    let (asc, desc) = (0.96875, 0.2412);
    for (size, want) in [(11.0, (11.0, 3.0)), (12.0, (12.0, 3.0)), (13.0, (13.0, 3.0)), (14.0, (14.0, 3.0)), (18.0, (17.0, 4.0)), (24.0, (23.0, 6.0)), (36.0, (35.0, 9.0))] {
        assert_eq!(CaretExtent::Font.around_baseline(size, asc, desc), Some(want), "Inter {size}");
    }
    // Menlo (ascender 0.928 em, descender 0.236 em): 10/3 at 11, 22/6 at 24, 33/8 at 36.
    for (size, want) in [(11.0, (10.0, 3.0)), (24.0, (22.0, 6.0)), (36.0, (33.0, 8.0))] {
        assert_eq!(CaretExtent::Font.around_baseline(size, 0.92822266, 0.23583984), Some(want), "Menlo {size}");
    }
    // Without the font's metrics: centred, Inter's ascender plus descender, never taller than the
    // line box.
    assert!((CaretExtent::Font.height(13.0, 18.0) - 15.73).abs() < 1e-3);
    assert_eq!(CaretExtent::Font.height(13.0, 14.0), 14.0, "never taller than the line box");
    assert_eq!(CaretExtent::Em(1.21).around_baseline(13.0, asc, desc), None, "the centred extents are not hung from the baseline");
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
    assert_eq!(caret_from("--caret-extent: tall;").extent, CaretExtent::Font, "an unreadable extent falls back to the measured one");
}
