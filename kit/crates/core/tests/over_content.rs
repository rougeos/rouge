//! A material made opaque over the content's color (`theme::over_content`), against the design
//! tokens.

use kit_core::style::Color;
use kit_core::theme::over_content;

#[test]
fn the_material_made_opaque_is_the_chromes_dark_tone_and_white_in_light() {
    // `--color-material`: white at 80% in light, #1e1e1e at 76% in dark.
    let light = Color { r: 255, g: 255, b: 255, a: 204 };
    let dark = Color { r: 30, g: 30, b: 30, a: 194 };
    assert_eq!(over_content(light, false), Color::rgb(0xffffff));
    assert_eq!(over_content(dark, true), Color::rgb(0x181818));
}

#[test]
fn an_opaque_color_stays_what_it_is() {
    assert_eq!(over_content(Color::rgb(0x336699), false), Color::rgb(0x336699));
    assert_eq!(over_content(Color::rgb(0x336699), true), Color::rgb(0x336699));
}
