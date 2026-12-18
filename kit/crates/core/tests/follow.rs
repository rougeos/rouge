//! The place a followed element is drawn at for a pointer's travel (kit_core::follow,
//! docs/drags.md): axes, limits, steps, stops, the centre grab, and right to left.

use kit_core::follow::{Geometry, place};
use kit_core::props::{Axis, Follow, Grab, Props, Within};
use serde_json::json;

fn spec(v: serde_json::Value) -> Follow {
    Props::decode(json!({ "follow": v }).as_object().unwrap()).unwrap().follow.unwrap()
}

/// A 40 x 20 element at (100, 50) in a 400 x 300 parent, pressed at its middle.
fn geo(rtl: bool) -> Geometry {
    Geometry { start: [100.0, 50.0], size: [40.0, 20.0], parent: [400.0, 300.0], press: [120.0, 60.0], rtl }
}

#[test]
fn decodes_every_field() {
    let f = spec(json!({"handle": "bar", "axes": "x", "within": {"x": [0, null]}, "step": 10, "stops": [0, 50], "grab": "center", "value": "v"}));
    assert_eq!(f.handle.as_deref(), Some("bar"));
    assert_eq!(f.axes, Axis::X);
    assert_eq!(f.within, Some(Within::Limits { x: Some([Some(0.0), None]), y: None }));
    assert_eq!((f.step, f.stops.clone(), f.grab, f.value.as_deref()), (Some(10.0), Some(vec![0.0, 50.0]), Grab::Center, Some("v")));
    assert_eq!(spec(json!({"within": "parent"})).within, Some(Within::Named("parent".into())));
    assert_eq!(spec(json!({})), Follow::default());
}

#[test]
fn follows_the_travel_along_its_axes() {
    let g = geo(false);
    assert_eq!(place(&spec(json!({})), &g, [30.0, -20.0]), [130.0, 30.0]);
    assert_eq!(place(&spec(json!({"axes": "x"})), &g, [30.0, -20.0]), [130.0, 50.0]);
    assert_eq!(place(&spec(json!({"axes": "y"})), &g, [30.0, -20.0]), [100.0, 30.0]);
}

#[test]
fn stays_within_its_parent_or_its_limits() {
    let g = geo(false);
    assert_eq!(place(&spec(json!({"within": "parent"})), &g, [1000.0, -1000.0]), [360.0, 0.0]);
    // A window's title bar below a 28 pt menu bar, free otherwise.
    assert_eq!(place(&spec(json!({"within": {"y": [28, null]}})), &g, [-500.0, -100.0]), [-400.0, 28.0]);
}

#[test]
fn snaps_to_steps_and_stops() {
    let g = geo(false);
    assert_eq!(place(&spec(json!({"axes": "x", "step": 25})), &g, [13.0, 0.0]), [125.0, 50.0]);
    assert_eq!(place(&spec(json!({"axes": "x", "stops": [0, 90, 200]})), &g, [-6.0, 0.0]), [90.0, 50.0]);
}

#[test]
fn a_centre_grab_jumps_only_from_outside() {
    // Pressed on the element: held where it was taken.
    let on = geo(false);
    assert_eq!(place(&spec(json!({"axes": "x", "grab": "center"})), &on, [0.0, 0.0]), [100.0, 50.0]);
    // Pressed 200 pt along the track: its centre goes there at once, then follows.
    let off = Geometry { press: [300.0, 60.0], ..geo(false) };
    assert_eq!(place(&spec(json!({"axes": "x", "grab": "center"})), &off, [0.0, 0.0]), [280.0, 50.0]);
    assert_eq!(place(&spec(json!({"axes": "x", "grab": "center"})), &off, [-10.0, 0.0]), [270.0, 50.0]);
}

#[test]
fn right_to_left_limits_steps_and_stops_count_from_the_right() {
    // The same element in a parent that reads right to left: its start edge is the right one,
    // 400 - 140 = 260 pt from it. A limit of 0 to 100 from the right is 260 to 360 from the left.
    let g = geo(true);
    let lim = spec(json!({"axes": "x", "within": {"x": [0, 100]}}));
    assert_eq!(place(&lim, &g, [-500.0, 0.0]), [260.0, 50.0]);
    assert_eq!(place(&lim, &g, [500.0, 0.0]), [360.0, 50.0]);
    // A stop 10 pt from the right edge is at 350 from the left; the travel is physical.
    assert_eq!(place(&spec(json!({"axes": "x", "stops": [10, 300]})), &g, [240.0, 0.0]), [350.0, 50.0]);
    // Steps of 25 from the right edge: 360, 335, 310, ...
    assert_eq!(place(&spec(json!({"axes": "x", "step": 25})), &g, [12.0, 0.0]), [110.0, 50.0]);
    assert_eq!(place(&spec(json!({"axes": "x", "step": 25, "within": "parent"})), &g, [1000.0, 0.0]), [360.0, 50.0]);
}
