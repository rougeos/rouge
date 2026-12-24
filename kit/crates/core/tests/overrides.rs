//! Review overrides: styles tried on an element and states forced on it (the canvas's control API).

use kit_core::overrides::{Overrides, StyleOverride};
use kit_core::protocol::decode_batch;
use kit_core::style::{Env, Style};
use kit_core::tree::Tree;
use serde_json::json;

fn tree() -> Tree {
    let mut t = Tree::default();
    let ops = json!([
        ["c", 1, "view", {"id": "button", "tw": {"pl": 12, "pr": 12, "fill": "#ffffff", "hover": {"opacity": 0.5}, "press": {"scale": 0.95, "off": [0, 1], "fill": "#000000"}, "disabled": {"opacity": 0.4}, "focus_visible": {"ring": [2, 1, "#3b82f6"]}}}],
        ["a", 0, 1, 0],
        ["c", 2, "view", {"id": "forced", "force": ["press", "focus"], "tw": {"fill": "#ffffff", "press": {"scale": 0.95, "fill": "#000000"}, "focus_visible": {"ring": [2, 1, "#3b82f6"]}}}],
        ["a", 0, 2, 1]
    ]);
    for op in decode_batch(&json!({ "ops": ops }).to_string()).unwrap().ops {
        t.apply(op).unwrap();
    }
    t
}

const ENV: Env = Env { dark: false, inactive: false, translucent: false, material_filled: false, width: 800.0, height: 600.0 };

fn tried(v: serde_json::Value, replace: bool) -> StyleOverride {
    StyleOverride { style: serde_json::from_value::<Style>(v.clone()).unwrap(), raw: v, replace, label: Some("px-2.5".into()) }
}

#[test]
fn without_overrides_the_style_is_the_compiled_one() {
    let t = tree();
    let o = Overrides::default();
    let s = o.effective_style(&t, 1, &ENV).0;
    assert_eq!((s.pl, s.pr, s.opacity, s.scale), (Some(12.0), Some(12.0), None, None));
}

#[test]
fn a_tried_style_merges_after_the_classes_or_replaces_them() {
    let mut t = tree();
    let mut o = Overrides::default();
    o.set_style(&mut t, "button", Some(tried(json!({"pl": 10, "pr": 10}), false))).unwrap();
    let s = o.effective_style(&t, 1, &ENV).0;
    assert_eq!((s.pl, s.pr, s.fill.is_some()), (Some(10.0), Some(10.0), true));
    o.set_style(&mut t, "button", Some(tried(json!({"pl": 4}), true))).unwrap();
    let s = o.effective_style(&t, 1, &ENV).0;
    assert_eq!((s.pl, s.pr, s.fill.is_some()), (Some(4.0), None, false), "replace drops the compiled classes");
    assert_eq!(o.list()[0]["id"], "button");
    assert!(o.set_style(&mut t, "nobody", None).is_err());
    o.clear(&mut t, None);
    assert!(o.is_empty());
    assert_eq!(o.effective_style(&t, 1, &ENV).0.pl, Some(12.0));
}

#[test]
fn forced_states_paint_their_parts() {
    let mut t = tree();
    let mut o = Overrides::default();
    o.force(&mut t, "button", &[("hover".into(), true)]).unwrap();
    assert_eq!(o.effective_style(&t, 1, &ENV).0.opacity, Some(0.5));
    o.force(&mut t, "button", &[("hover".into(), false), ("pressed".into(), true)]).unwrap();
    let s = o.effective_style(&t, 1, &ENV).0;
    // The pressed colour, and the control stays put: no scale, no offset.
    assert_eq!((s.opacity, s.scale, s.off, s.fill.is_some()), (None, None, None, true));
    assert_ne!(s.fill, Overrides::default().effective_style(&tree(), 1, &ENV).0.fill);
    o.force(&mut t, "button", &[("press".into(), false), ("disabled".into(), true)]).unwrap();
    assert_eq!(o.effective_style(&t, 1, &ENV).0.opacity, Some(0.4));
    assert!(o.force(&mut t, "button", &[("dance".into(), true)]).is_err());
    // Focus: the focus ring drawn always; real focus does not move.
    o.force(&mut t, "button", &[("disabled".into(), false), ("focus".into(), true)]).unwrap();
    let (_, ring) = o.effective_style(&t, 1, &ENV);
    assert_eq!(ring.map(|r| (r.0, r.1)), Some((2.0, 1.0)));
    o.clear(&mut t, Some("button"));
    assert_eq!(o.effective_style(&t, 1, &ENV).1, None);
    assert!(o.is_empty());
}

#[test]
fn the_force_prop_and_a_request_are_one_state() {
    // An element forced by its own `force` prop and one forced by a request paint the same.
    let mut t = tree();
    let none = Overrides::default();
    let (by_prop, ring_prop) = none.effective_style(&t, 2, &ENV);
    let mut o = Overrides::default();
    o.force(&mut t, "button", &[("press".into(), true), ("focus".into(), true)]).unwrap();
    let (by_request, ring_request) = o.effective_style(&t, 1, &ENV);
    assert_eq!((by_prop.fill, by_prop.scale), (by_request.fill, None));
    assert_eq!(ring_prop, ring_request);
    assert!(ring_prop.is_some());
}
