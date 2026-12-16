//! The overlay scroll bar the core reads from the design tokens (kit/docs/scrolling.md).

use kit_core::props::Props;
use kit_core::style::{Color, ColorValue};
use kit_core::theme::{scroll_bar, scroll_bar_from};

#[test]
fn the_theme_gives_the_measured_bar() {
    let b = scroll_bar();
    assert_eq!((b.width, b.width_hover, b.edge, b.inset, b.min_length), (6.0, 11.0, 3.0, 3.0, 26.0));
    assert!((b.hold - 0.55).abs() < 1e-6 && (b.fade_out - 0.24).abs() < 1e-6 && (b.widen - 0.085).abs() < 1e-6);
    // AppKit's holds after a glide stops and after the pointer leaves; its page and its glide.
    assert!((b.hold_glide - 0.7).abs() < 1e-6 && (b.hold_leave - 0.8).abs() < 1e-6);
    assert!((b.page - 10.0).abs() < 1e-6 && (b.page_glide - 0.24).abs() < 1e-6);
    // AppKit's knob: black at 0.50 in light, white at about 0.55 in dark; its track at 0.05.
    assert_eq!(
        b.thumb,
        ColorValue::LightDark { l: Color { r: 0, g: 0, b: 0, a: 0x80 }, d: Color { r: 255, g: 255, b: 255, a: 0x8c } }
    );
    assert_eq!(b.track_hover.resolve(false), Color { r: 0, g: 0, b: 0, a: 0x0d });
}

#[test]
fn a_token_that_does_not_read_falls_back_to_the_measured_value() {
    let b = scroll_bar_from(":root { --scroll-bar-width: wide; --scroll-bar-hold: 900ms; --scroll-bar-thumb: red; }");
    assert_eq!(b.width, 6.0);
    assert!((b.hold - 0.9).abs() < 1e-6, "a token that reads is used");
    assert_eq!(b.thumb.resolve(true), Color { r: 255, g: 255, b: 255, a: 0x8c });
    assert_eq!(b.edge, 3.0, "a missing token too");
}

#[test]
fn an_element_turns_its_bar_off_by_meaning() {
    let p: Props = serde_json::from_str(r#"{"no_scroll_bar": true}"#).unwrap();
    assert!(p.no_scroll_bar);
    let p: Props = serde_json::from_str("{}").unwrap();
    assert!(!p.no_scroll_bar, "on by default");
}
