//! The scroll comparison screen: the same 1,000-row list for `dev/run.sh scroll-rune` (Rune as
//! shipped) and `dev/run.sh scroll-bounce` (Rune's own rubber-band and release momentum, switched
//! on with `App::trackpad_momentum(true)`), next to a nested scroll view for scroll chaining.
//! The AppKit reference with the same content is `axref --scroll`.

use rune::tok::{Theme, type_};
use rune::{El, OverscrollBehavior, ScrollSpec, col, row, text};

use crate::State;

pub const ROWS: usize = 1000;

fn list_row(i: usize, t: Theme) -> El {
    row().h(28.0).px(12.0).gap(12.0).center_y().role("listitem").hover_fill(t.hover)
        .child(text(format!("Row {}", i + 1)).font(type_::BODY).color(t.text).w(120.0))
        .child(text(format!("{}", (i * 7919) % 1000)).font(type_::BODY).color(t.text_secondary))
}

pub fn screen(_s: &State, t: Theme) -> El {
    let bounce = std::env::var("DEMO_BOUNCE").is_ok_and(|v| v == "1");
    let mode = if bounce { "Rune's rubber-band and momentum on (App::trackpad_momentum(true))" } else { "Rune as shipped on macOS" };
    let list = col().key("scroll-list").role("list").w_full().growth(rune::GrowthSpec::default())
        .virtual_rows(ROWS, 28.0, |_: &State, i| format!("srow-{i}").into(), move |_: &State, i| list_row(i, t));
    // A nested scroller: an outer list with an inner 50-row list in the middle (scroll chaining at
    // the inner list's ends goes to the outer one with OverscrollBehavior::Auto).
    let inner = (0..50).fold(col().key("nested-inner-list").role("list").w_full(), |c, i| c.child(list_row(i, t)));
    let mut outer = col().key("nested-outer-list").role("list").w_full();
    for i in 0..15 { outer = outer.child(list_row(i, t)) }
    outer = outer.child(col().key("nested-inner").h(220.0).w_full().radius(8.0).fill(t.bg).scroll(ScrollSpec::default())
        .overscroll_behavior(OverscrollBehavior::Auto).child(inner));
    for i in 15..40 { outer = outer.child(list_row(i, t)) }
    col().gap(8.0).h_full().min_h(0.0)
        .child(text(format!("{ROWS} rows. {mode}.")).font(type_::LABEL).color(t.text_secondary))
        .child(row().gap(12.0).grow(1.0).min_h(0.0).w_full()
            .child(col().key("scroll-main").grow(1.0).h_full().min_h(0.0).radius(12.0).fill(t.card).scroll(ScrollSpec::default()).child(list))
            .child(col().gap(6.0).w(320.0).h_full().min_h(0.0)
                .child(text("Nested: a 50-row list inside a 40-row list").font(type_::LABEL).color(t.text_secondary))
                .child(col().key("nested-outer").grow(1.0).min_h(0.0).w_full().radius(12.0).fill(t.card).scroll(ScrollSpec::default()).child(outer))))
}
