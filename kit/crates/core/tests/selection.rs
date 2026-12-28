//! The highlight of selectable text, as the core reads it from the design tokens (kit/docs/caret.md,
//! "Selection").

use kit_core::accent::Part;
use kit_core::style::{Color, ColorValue};
use kit_core::theme::{selection, selection_from};

const ACCENT: ColorValue = ColorValue::Chosen { part: Part::Selection, l: Color { r: 240, g: 177, b: 0, a: 89 }, d: Color { r: 208, g: 135, b: 0, a: 89 } };

#[test]
fn the_theme_gives_the_accent_at_35_percent() {
    assert_eq!(selection(), ACCENT);
}

#[test]
fn a_token_reads_in_both_ways_of_writing_a_color() {
    let red = Color::rgb(0xff0000);
    assert_eq!(selection_from("--color-selection: #ff0000;"), ColorValue::Fixed(red));
    assert_eq!(selection_from("--color-selection: rgb(255 0 0);"), ColorValue::Fixed(red));
    assert_eq!(selection_from("--color-selection: light-dark(#ff0000, rgb(255 0 0 / 0.5));"), ColorValue::LightDark { l: red, d: Color { a: 128, ..red } });
}

#[test]
fn a_token_that_does_not_read_gives_the_accent() {
    for css in ["", "--color-selection: red;", "--color-selection: rgb(1 2);", "--color-selection: rgb(1 2 3 4);", "--color-selection: rgb(1 2 3 / 2);", "--color-selection: rgb(256 0 0);"] {
        assert_eq!(selection_from(css), ACCENT, "{css}");
    }
}
