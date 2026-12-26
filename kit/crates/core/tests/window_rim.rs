//! The light line just inside a window's edge, which the core reads from the design tokens
//! (`--color-window-rim`; T622).

use kit_core::style::Color;
use kit_core::theme::{window_rim, window_rim_from};

#[test]
fn the_theme_gives_the_line() {
    let rim = window_rim();
    assert_eq!(rim.resolve(false), Color { r: 255, g: 255, b: 255, a: 0xe6 });
    assert_eq!(rim.resolve(true), Color { r: 255, g: 255, b: 255, a: 0x33 });
}

#[test]
fn a_token_that_reads_is_used_and_one_that_does_not_falls_back() {
    let read = window_rim_from(":root { --color-window-rim: light-dark(#11223344, #55667788); }");
    assert_eq!(read.resolve(false), Color { r: 0x11, g: 0x22, b: 0x33, a: 0x44 });
    assert_eq!(read.resolve(true), Color { r: 0x55, g: 0x66, b: 0x77, a: 0x88 });
    for css in [":root { --color-window-rim: white; }", ":root {}", ":root { --color-window-rim: #fff"] {
        assert_eq!(window_rim_from(css), window_rim(), "{css}");
    }
}
