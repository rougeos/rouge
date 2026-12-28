//! Where a dragged row would go (src/reorder.rs).

use kit_core::reorder::{Row, closed, place, taken};

const H: f32 = 28.0;

fn head() -> Row {
    Row { block: "head".into(), group: None, is_movable: false }
}

fn row(block: &str, group: &str, is_movable: bool) -> Row {
    Row { block: block.into(), group: Some(group.into()), is_movable }
}

/// A heading, a fixed Home, three movable rows of which the second has two children, then another
/// section with one.
fn rows() -> Vec<Row> {
    vec![
        head(),
        row("home", "fav", false),
        row("desk", "fav", true),
        row("docs", "fav", true),
        row("docs", "fav", true),
        row("docs", "fav", true),
        row("down", "fav", true),
        head(),
        row("disk", "loc", true),
    ]
}

/// The pointer at `n` rows from the top.
fn at(n: f32) -> f32 {
    n * H
}

fn before(dragged: &str, y: f32) -> Option<(Option<String>, bool)> {
    place(&rows(), H, dragged, y).map(|p| (p.before, p.is_own))
}

#[test]
fn a_press_takes_a_movable_row_and_a_child_takes_its_parent() {
    let rows = rows();
    assert_eq!(taken(&rows, H, at(2.5)), Some("desk"));
    assert_eq!(taken(&rows, H, at(4.5)), Some("docs"));
    assert_eq!(taken(&rows, H, at(1.5)), None, "a fixed row");
    assert_eq!(taken(&rows, H, at(0.5)), None, "a heading");
    assert_eq!(taken(&rows, H, at(20.0)), None, "under the rows");
    assert_eq!(taken(&rows, H, -1.0), None);
}

#[test]
fn the_nearest_place_is_taken_and_none_is_inside_a_parent() {
    assert_eq!(before("down", at(2.2)), Some((Some("desk".into()), false)));
    // In the upper half of the parent's block, and in its lower: before it, or after it.
    assert_eq!(before("desk", at(4.4)), Some((Some("docs".into()), true)));
    assert_eq!(before("desk", at(4.6)), Some((Some("down".into()), false)));
    assert_eq!(before("desk", at(6.8)), Some((None, false)));
    assert_eq!(place(&rows(), H, "desk", at(6.8)).map(|p| p.at), Some(at(7.0)));
}

#[test]
fn its_own_place_changes_nothing() {
    assert_eq!(before("desk", at(2.1)), Some((Some("desk".into()), true)));
    assert_eq!(before("down", at(6.9)), Some((None, true)));
}

#[test]
fn nothing_goes_before_a_fixed_row_or_into_another_section() {
    // Over Home: the first place among the movable rows.
    assert_eq!(before("down", at(1.2)), Some((Some("desk".into()), false)));
    // Far above, and in the next section: no place at all.
    assert_eq!(before("down", at(0.5)), None);
    assert_eq!(before("desk", at(8.6)), None);
    assert_eq!(before("home", at(3.0)), None, "a fixed row has no place");
}

#[test]
fn a_dragged_row_that_is_gone_has_no_place() {
    assert_eq!(before("gone", at(3.0)), None);
}

#[test]
fn a_dragged_parent_is_closed_and_the_places_move_up_with_it() {
    let shut = closed(&rows(), "docs");
    assert_eq!(shut.len(), rows().len() - 2);
    // After the last movable row, which is now two rows higher.
    assert_eq!(place(&shut, H, "docs", at(5.0)).map(|p| (p.before, p.at)), Some((None, at(5.0))));
    assert_eq!(closed(&rows(), "desk"), rows(), "a row with no children");
}
