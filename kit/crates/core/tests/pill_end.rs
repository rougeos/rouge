//! The end of the bar's black pills (T347), as the core reads it from the design tokens for what
//! draws such a pill itself (the liquid scene), and as a style carries it.

use kit_core::style::{CornerSmoothing, Style};
use kit_core::theme::{bar_pill_end, bar_pill_end_from};

#[test]
fn the_theme_gives_the_owners_end() {
    // The owner, 2026-12-22: "Let's go with 0.25 for the bigger black pills."
    assert_eq!(bar_pill_end(), CornerSmoothing { run: 1.25, exponent: 2.5 });
}

#[test]
fn a_smoothing_sets_the_run_and_the_exponent_together() {
    assert_eq!(bar_pill_end_from("--corner-smoothing-bar-pill: 0.5;"), CornerSmoothing { run: 1.5, exponent: 3.0 });
    assert_eq!(bar_pill_end_from("--corner-smoothing-bar-pill: 0;"), CornerSmoothing { run: 1.0, exponent: 2.0 });
    // Missing or unreadable: the owner's value.
    assert_eq!(bar_pill_end_from(""), CornerSmoothing { run: 1.25, exponent: 2.5 });
    assert_eq!(bar_pill_end_from("--corner-smoothing-bar-pill: -1;"), CornerSmoothing { run: 1.25, exponent: 2.5 });
}

#[test]
fn a_style_takes_one_smoothing_of_zero_or_more() {
    let style = |v: &str| Style::from_json(&format!(r#"{{"cornerSmoothing": {v}}}"#));
    assert_eq!(style("0.25").unwrap().corner_smoothing, Some(CornerSmoothing { run: 1.25, exponent: 2.5 }));
    assert_eq!(style("0").unwrap().corner_smoothing, Some(CornerSmoothing { run: 1.0, exponent: 2.0 }));
    assert!(style("-0.5").is_err());
    assert!(style("[1.25, 2.5]").is_err(), "the run and the exponent are not set apart");
}
