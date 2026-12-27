//! A material made opaque over the content's color (`theme::over_content`), against the design
//! tokens.

use kit_core::style::Color;
use kit_core::theme::over_content;

#[test]
fn the_material_made_opaque_is_the_chromes_dark_tone_and_near_white_in_light() {
    // `--color-material`: #f2f2f2 at 84% in light, #1b1b1b at 85% in dark.
    let light = Color { r: 242, g: 242, b: 242, a: 214 };
    let dark = Color { r: 27, g: 27, b: 27, a: 217 };
    assert_eq!(over_content(light, false), Color::rgb(0xf4f4f4));
    assert_eq!(over_content(dark, true), Color::rgb(0x181818));
}

#[test]
fn an_opaque_color_stays_what_it_is() {
    assert_eq!(over_content(Color::rgb(0x336699), false), Color::rgb(0x336699));
    assert_eq!(over_content(Color::rgb(0x336699), true), Color::rgb(0x336699));
}
