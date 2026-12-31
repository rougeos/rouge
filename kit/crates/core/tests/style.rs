//! Style properties: decoding the compiler's output, merging, conditional parts, inheritance.

use kit_core::bindings::{interpolate, visible_range, visible_rows};
use kit_core::props::{Axis, BindTarget, Props};
use kit_core::role::Role;
use kit_core::style::*;
use serde_json::json;

fn style(v: serde_json::Value) -> Style {
    serde_json::from_value(v).unwrap()
}

#[test]
fn decodes_what_the_compiler_emits() {
    // From the demo's compiled task row (docs/protocol.md).
    let s = style(json!({"dir":"row","items":"center","gap":10,"h":36,"pl":8,"pr":8,"radius":8,"enter":"slide-up","exit":"fade",
        "fill":{"l":"#e6e2ffff","d":"#3a3366ff"},"hover":{"fill":"#eef0f4ff"},"motion":{"d":0.2,"b":0},
        "w":"full","shadow":[[0,2,6,0,"#0000001a"]],"grad":{"a":90,"s":[[0,"#ff0000"],[1,"#0000ff80"]]},"loop":{"k":"slide","p":4,"to":[1.2,0.25]}}));
    assert_eq!(s.dir, Some(Direction::Row));
    assert_eq!(s.items, Some(AlignItems::Center));
    assert_eq!(s.h, Some(Length::Points(36.0)));
    assert_eq!(s.w, Some(Length::Full));
    assert_eq!(s.enter, Some(Transition::SlideUp));
    assert_eq!(s.fill.unwrap().resolve(true), Color { r: 0x3a, g: 0x33, b: 0x66, a: 0xff });
    assert_eq!(s.hover.as_ref().unwrap().fill.unwrap().resolve(false), Color::rgb(0xeef0f4));
    assert_eq!(s.motion, Some(Motion { duration: 0.2, bounce: 0.0, bezier: None, travel: false }));
    assert_eq!(s.shadow.as_ref().unwrap()[0].color.resolve(false).a, 0x1a);
    assert_eq!(s.grad.as_ref().unwrap().stops[1].1.resolve(false), Color { r: 0, g: 0, b: 255, a: 0x80 });
    assert_eq!(s.loop_.as_ref().unwrap().kind, LoopKind::Slide);
}

#[test]
fn decodes_the_truncation_modes() {
    // `true` and `false` as before, and the fade (T315), with its length in points.
    assert_eq!(style(json!({"truncate": true})).truncate, Some(Truncate::Ellipsis));
    assert_eq!(style(json!({"truncate": false})).truncate, Some(Truncate::Off));
    let f = style(json!({"truncate": "fade", "truncate_fade": 24}));
    assert_eq!((f.truncate, f.truncate_fade), (Some(Truncate::Fade), Some(24.0)));
    assert_eq!(style(json!({"truncate": "middle"})).truncate, Some(Truncate::Middle));
    assert!(serde_json::from_value::<Style>(json!({"truncate": "start"})).is_err());
    // Later wins between the modes: `truncate truncate-fade` fades, `truncate-fade text-ellipsis`
    // ends with an ellipsis.
    let mut a = style(json!({"truncate": true}));
    a.merge(&style(json!({"truncate": "fade"})));
    assert_eq!(a.truncate, Some(Truncate::Fade));
    a.merge(&style(json!({"truncate": "middle"})));
    assert_eq!(a.truncate, Some(Truncate::Middle));
    a.merge(&style(json!({"truncate": true})));
    assert_eq!(a.truncate, Some(Truncate::Ellipsis));
}

#[test]
fn decodes_where_a_text_breaks_its_lines() {
    let mut a = style(json!({"wrap_text": true, "wrap_style": "balance"}));
    assert_eq!((a.wrap_text, a.wrap_style), (Some(true), Some(WrapStyle::Balance)));
    a.merge(&style(json!({"wrap_style": "pretty"})));
    assert_eq!(a.wrap_style, Some(WrapStyle::Pretty));
    // `text-wrap` takes it back.
    a.merge(&style(json!({"wrap_style": "auto"})));
    assert_eq!(a.wrap_style, Some(WrapStyle::Auto));
    assert!(serde_json::from_value::<Style>(json!({"wrap_style": "stable"})).is_err());
}

#[test]
fn decodes_rolls_and_how_removed_children_leave() {
    let s = style(json!({"enter": "roll-up", "exit": "roll-down", "child_exit": "roll-down"}));
    assert_eq!((s.enter, s.exit, s.child_exit), (Some(Transition::RollUp), Some(Transition::RollDown), Some(Transition::RollDown)));
    // Later wins, as for every property.
    let mut a = style(json!({"child_exit": "roll-up"}));
    a.merge(&style(json!({"child_exit": "roll-down"})));
    assert_eq!(a.child_exit, Some(Transition::RollDown));
}

#[test]
fn decodes_a_size_to_come_from_and_refuses_one_out_of_range() {
    let s = style(json!({"enter": "zoom-94", "exit": "scale-110"}));
    assert_eq!((s.enter, s.exit), (Some(Transition::Zoom(94)), Some(Transition::ScaleBy(110))));
    assert_eq!(style(json!({"enter": "scale"})).enter, Some(Transition::Scale));
    assert_eq!(style(json!({"exit": "scale-50"})).exit, Some(Transition::ScaleBy(50)));
    for bad in ["zoom-49", "scale-111", "zoom-", "scale-95.5", "zoom", "slide-95"] {
        assert_eq!(style(json!({"enter": bad})).enter, Some(Transition::Unknown), "{bad}");
    }
}

#[test]
fn decodes_a_turn_with_perspective_and_merges_it() {
    // An inline style's 3D turn (T146): degrees, the perspective distance in points, the origin
    // as CSS's transform-origin.
    let mut s = style(json!({"rotateX": -8, "rotateY": 2, "perspective": 1600, "transformOrigin": "top", "scale": 0.96}));
    assert_eq!((s.rotate_x, s.rotate_y, s.perspective), (Some(-8.0), Some(2.0), Some(1600.0)));
    assert_eq!(s.transform_origin, Some(TransformOrigin([0.5, 0.0])));
    s.merge(&style(json!({"rotateX": 0})));
    assert_eq!((s.rotate_x, s.perspective, s.transform_origin), (Some(0.0), Some(1600.0), Some(TransformOrigin([0.5, 0.0]))));
    let o = |v: &str| style(json!({"transformOrigin": v})).transform_origin.unwrap().0;
    assert_eq!(o("bottom"), [0.5, 1.0]);
    assert_eq!(o("center"), [0.5, 0.5]);
    assert_eq!(o("start"), [0.0, 0.5]);
    assert_eq!(o("center top"), [0.5, 0.0]);
    assert_eq!(o("top end"), [1.0, 0.0]);
    assert_eq!(o("top 25%"), [0.25, 0.0]);
    assert_eq!(o("25% 100%"), [0.25, 1.0]);
    assert_eq!(o("sideways"), [0.5, 0.5]);
    assert_eq!(o("top bottom"), [0.5, 0.5]);
    let t = style(json!({"scaleY": 0.9}));
    assert_eq!((t.scale_x, t.scale_y), (None, Some(0.9)));
}

#[test]
fn unknown_values_fall_back_as_documented() {
    let s = style(json!({"dir":"col","items":"weird","justify":"?","self":"?","align":"right","w":"50%","h":"tall","enter":"warp","fill":"nope"}));
    assert_eq!(s.dir, Some(Direction::Column));
    assert_eq!(s.items, Some(AlignItems::Stretch));
    assert_eq!(s.justify, Some(Justify::Start));
    assert_eq!(s.self_, Some(AlignSelf::Auto));
    assert_eq!(s.align, Some(TextAlign::End));
    assert_eq!(s.w, Some(Length::Fraction(0.5)));
    assert_eq!(s.h, Some(Length::Unknown));
    assert_eq!(style(json!({"h":"auto"})).h, Some(Length::Auto));
    assert_eq!(s.enter, Some(Transition::Unknown));
    assert_eq!(s.fill.unwrap().resolve(false), Color::INVALID);
}

#[test]
fn colours_parse_like_css_hex() {
    assert_eq!(Color::parse_hex("#fff"), Some(Color::WHITE));
    assert_eq!(Color::parse_hex("#6b5cf2"), Some(Color::rgb(0x6b5cf2)));
    assert_eq!(Color::parse_hex("#6b5cf280"), Some(Color { r: 0x6b, g: 0x5c, b: 0xf2, a: 0x80 }));
    assert_eq!(Color::parse_hex("6b5cf2"), None);
    assert_eq!(Color::parse_hex("#12345"), None);
}

#[test]
fn later_wins_and_conditional_parts_merge() {
    let mut a = style(json!({"pt":1,"fill":"#000000","hover":{"fill":"#111111","scale":1.1}}));
    a.merge(&style(json!({"pt":2,"hover":{"fill":"#222222"}})));
    assert_eq!(a.pt, Some(2.0));
    assert_eq!(a.fill.unwrap().resolve(false), Color::BLACK);
    let h = a.hover.unwrap();
    assert_eq!(h.fill.unwrap().resolve(false), Color::rgb(0x222222));
    assert_eq!(h.scale, Some(1.1));
}

/// `adjacent-active:` (adjacent_press): decoded, merged like the other interaction states, and
/// kept as a nested part through resolve (dark's part lands in it) for the backend to paint.
#[test]
fn adjacent_press_merges_and_survives_resolve() {
    let mut a = style(json!({"fill":"#000000","adjacent_press":{"fill":"#00000000"},"dark":{"adjacent_press":{"bc":"#ffffff"}}}));
    a.merge(&style(json!({"adjacent_press":{"bc":"#111111"}})));
    let p = a.adjacent_press.as_ref().unwrap();
    assert_eq!(p.fill.unwrap().resolve(false).a, 0);
    assert_eq!(p.bc.unwrap().resolve(false), Color::rgb(0x111111));
    assert!(a.group_press.is_none());
    let env = |dark| Env { dark, inactive: false, translucent: false, material_filled: false, width: 800.0, height: 600.0 };
    let light = a.resolve(&env(false), States::default());
    assert_eq!(light.adjacent_press.unwrap().bc.unwrap().resolve(false), Color::rgb(0x111111));
    let dark = a.resolve(&env(true), States::default());
    assert_eq!(dark.adjacent_press.unwrap().bc.unwrap().resolve(true), Color::rgb(0xffffff));
}

#[test]
fn resolves_breakpoints_dark_and_disabled() {
    let s = style(json!({"pt":1,"sm":{"pt":2},"lg":{"pt":3},"dark":{"opacity":0.5,"lg":{"pt":4}},"disabled":{"opacity":0.4}}));
    assert_eq!(s.resolve(&Env { dark: false, inactive: false, translucent: false, material_filled: false, width: 500.0, height: 600.0 }, States::default()).pt, Some(1.0));
    assert_eq!(s.resolve(&Env { dark: false, inactive: false, translucent: false, material_filled: false, width: 800.0, height: 600.0 }, States::default()).pt, Some(2.0));
    assert_eq!(s.resolve(&Env { dark: false, inactive: false, translucent: false, material_filled: false, width: 1100.0, height: 600.0 }, States::default()).pt, Some(3.0));
    let d = s.resolve(&Env { dark: true, inactive: false, translucent: false, material_filled: false, width: 1100.0, height: 600.0 }, States::default());
    assert_eq!((d.pt, d.opacity), (Some(4.0), Some(0.5)));
    // Tailwind's order: states, then breakpoints, then dark (dark:opacity-50 wins over disabled:opacity-40).
    let off = States { disabled: true, ..States::default() };
    assert_eq!(s.resolve(&Env { dark: false, inactive: false, translucent: false, material_filled: false, width: 500.0, height: 600.0 }, off).opacity, Some(0.4));
    assert_eq!(s.resolve(&Env { dark: true, inactive: false, translucent: false, material_filled: false, width: 500.0, height: 600.0 }, off).opacity, Some(0.5));
    // Buckets change with breakpoints and appearance only.
    let b = |dark, width| Env { dark, inactive: false, translucent: false, material_filled: false, width, height: 600.0 }.bucket();
    assert_eq!(b(false, 700.0), b(false, 770.0 - 10.0));
    assert_ne!(b(false, 700.0), b(false, 770.0));
    assert_ne!(b(false, 700.0), b(true, 700.0));
    assert_ne!(b(false, 700.0), Env { dark: false, inactive: true, translucent: false, material_filled: false, width: 700.0, height: 600.0 }.bucket());
    // Who paints the window's material changes what is drawn of it, not what it resolves to.
    let filled = Env { dark: false, inactive: false, translucent: false, material_filled: true, width: 700.0, height: 600.0 };
    assert_ne!(b(false, 700.0), filled.bucket());
    assert_eq!(s.resolve(&filled, States::default()), s.resolve(&Env { material_filled: false, ..filled }, States::default()));
}

#[test]
fn resolves_inactive_window() {
    // selected:bg-accent inactive:selected:bg-fill: grey selection while the window is inactive,
    // and dark inside inactive still applies.
    let s = style(json!({"selected":{"opacity":1},"inactive":{"selected":{"opacity":0.5},"dark":{"pt":2}}}));
    let on = States { selected: true, ..States::default() };
    let env = |dark, inactive| Env { dark, inactive, translucent: false, material_filled: false, width: 500.0, height: 600.0 };
    assert_eq!(s.resolve(&env(false, false), on).opacity, Some(1.0));
    assert_eq!(s.resolve(&env(false, true), on).opacity, Some(0.5));
    assert_eq!(s.resolve(&env(false, true), States::default()).opacity, None);
    assert_eq!(s.resolve(&env(true, true), on).pt, Some(2.0));
    assert_eq!(s.resolve(&env(true, false), on).pt, None);
}

#[test]
fn text_properties_inherit() {
    let root = Inherited::default().with(&style(json!({"size":16,"lhr":1.5,"color":"#ff0000"})));
    let ts = root.text_style();
    assert_eq!((ts.size, ts.line_height, ts.weight), (16.0, Some(24.0), DEFAULT_WEIGHT));
    let child = root.with(&style(json!({"weight":700,"tracking":0.1})));
    let ts = child.text_style();
    assert_eq!(ts.weight, 700.0);
    assert!((ts.tracking.unwrap() - 1.6).abs() < 1e-5);
    assert_eq!(child.color.unwrap().resolve(false), Color::rgb(0xff0000));
    // An absolute line height is reset to the ratio when a descendant sets a size and a ratio.
    let abs = Inherited::default().with(&style(json!({"lh":30})));
    let again = abs.with(&style(json!({"size":10,"lhr":2})));
    assert_eq!(again.text_style().line_height, Some(20.0));
    assert_ne!(root.hash(), child.hash());
    assert_eq!(Inherited::default().text_style().line_height_pt(), DEFAULT_TEXT_SIZE * NORMAL_LEADING);
}

#[test]
fn a_fixed_height_field_centres_its_text() {
    let ts = Inherited::default().with(&style(json!({"size":14,"lhr":1.4286}))).text_style();
    let pad = single_line_input_padding(&style(json!({"h":36,"bw":1})), &ts).unwrap();
    assert!((pad - (36.0 - 2.0 - 20.0) / 2.0).abs() < 0.01);
    assert_eq!(single_line_input_padding(&style(json!({"h":36,"pt":2})), &ts), None);
    assert_eq!(single_line_input_padding(&style(json!({"h":"full"})), &ts), None);
}

#[test]
fn props_decode_by_meaning() {
    let p: Props = serde_json::from_value(json!({"role":"checkbox","ev":5,"bind":[{"p":"opacity","src":"feed","i":[0,120],"o":[1,0.25]}],
        "drag":{"axis":"x","value":"card"},"scroll_value":"feed","measure":true})).unwrap();
    assert_eq!(p.role, Some(Role::Checkbox));
    assert!(p.listens(kit_core::protocol::listen::PRESS) && p.listens(kit_core::protocol::listen::SUBMIT));
    assert_eq!(p.bind.as_ref().unwrap()[0].target, BindTarget::Opacity);
    assert_eq!(p.drag.as_ref().unwrap().axis, Axis::X);
    let p: Props = serde_json::from_value(json!({"role":"img","drag":{"axis":"xy"}})).unwrap();
    assert_eq!(p.role, Some(Role::Image));
    assert_eq!(p.drag.as_ref().unwrap().axis, Axis::Both);
    assert_eq!(Role::parse("anything"), Role::Group);
}

#[test]
fn bindings_interpolate_and_clamp() {
    let p: Props = serde_json::from_value(json!({"bind":[{"p":"scale","src":"s","i":[0,100],"o":[1,0.5]},{"p":"y","src":"s","i":[0,100],"o":[0,-50],"extend":true}]})).unwrap();
    let b = p.bind.as_ref().unwrap();
    assert_eq!(interpolate(&b[0], 50.0), 0.75);
    assert_eq!(interpolate(&b[0], 500.0), 0.5);
    assert_eq!(interpolate(&b[1], 200.0), -100.0);
    assert_eq!(visible_rows(0.0, 280.0, 28.0), (0, 10));
    assert_eq!(visible_rows(290.0, 280.0, 28.0), (10, 21));
    // What the app is told (T471): the same in the middle; at the end of a list whose rows are
    // taller than the estimate, the last rows a viewport holds, never a first row past the last.
    assert_eq!(visible_range(290.0, 280.0, 28.0, 600), (10, 21));
    assert_eq!(visible_range(12536.0, 500.0, 20.0, 600), (574, 600));
    assert_eq!(visible_range(24016.5, 515.0, 40.0, 600), (586, 600));
    assert_eq!(visible_range(100.0, 280.0, 28.0, 5), (0, 5));
    assert_eq!(visible_range(0.0, 280.0, 28.0, 0), (0, 0));
}

#[test]
fn shadows_insets_window_lengths_and_corner_curves() {
    let s = style(json!({"shadow":[[0,1,3,0,"#0000001a"],[0,1,2,-1,"#0000001a"],[0,0,0,0.5,"#00000033",true]],
        "abs":[0,null,0,0],"curve":"continuous","bws":[0.5,0,0.5,0],"bstyle":"dashed","max_w":{"vw":1,"pt":-32},"min_h":"50%","liga":false}));
    let sh = s.shadow.as_ref().unwrap();
    assert_eq!(sh.len(), 3);
    assert_eq!((sh[1].y, sh[1].blur, sh[1].spread, sh[1].inset), (1.0, 2.0, -1.0, false));
    assert!(sh[2].inset);
    let a = s.abs.unwrap();
    assert_eq!((a.left, a.top, a.right, a.bottom), (Some(Edge::Points(0.0)), None, Some(Edge::Points(0.0)), Some(Edge::Points(0.0))));
    assert_eq!(a.left_top(), None);
    assert_eq!(style(json!({"abs":[4,"50%"]})).abs.unwrap().top, Some(Edge::Fraction(0.5)));
    assert_eq!(style(json!({"abs":[4,8]})).abs.unwrap().left_top(), Some([4.0, 8.0]));
    assert!(style(json!({"abs":false})).abs.unwrap().in_flow);
    assert!(!style(json!({"abs":[4,8]})).abs.unwrap().in_flow);
    assert_eq!(s.curve, Some(CornerCurve::Continuous));
    assert_eq!(s.bstyle, Some(BorderStyle::Dashed));
    assert_eq!(s.min_h, Some(Length::Fraction(0.5)));
    assert!(s.uses_window());
    let r = s.resolve(&Env { dark: false, inactive: false, translucent: false, material_filled: false, width: 900.0, height: 600.0 }, States::default());
    assert_eq!(r.max_w, Some(Length::Points(868.0)));
    assert!(!Inherited::default().with(&s).text_style().ligatures);
    assert!(Inherited::default().text_style().ligatures);
}

#[test]
fn component_states_merge_in_order_and_disabled_last() {
    let s = style(json!({"fill":"#000000","open":{"fill":"#111111"},"checked":{"fill":"#222222"},"dark":{"checked":{"fill":"#333333"}},
        "highlighted":{"fill":"#444444"},"disabled":{"opacity":0.4},"focus_visible":{"ring":[2,0,"#ff0000"]}}));
    let env = Env { dark: false, inactive: false, translucent: false, material_filled: false, width: 800.0, height: 600.0 };
    let fill = |st: States| s.resolve(&env, st).fill.unwrap().resolve(false);
    assert_eq!(fill(States::default()), Color::BLACK);
    assert_eq!(fill(States { open: true, ..Default::default() }), Color::rgb(0x111111));
    assert_eq!(fill(States { open: true, checked: true, ..Default::default() }), Color::rgb(0x222222));
    assert_eq!(fill(States { checked: true, highlighted: true, ..Default::default() }), Color::rgb(0x444444));
    let d = s.resolve(&Env { dark: true, ..env }, States { checked: true, ..Default::default() });
    assert_eq!(d.fill.unwrap().resolve(true), Color::rgb(0x333333), "a dark part inside a state applies in dark");
    assert_eq!(s.resolve(&env, States { disabled: true, ..Default::default() }).opacity, Some(0.4));
    assert!(s.resolve(&env, States::default()).focus_visible.is_some(), "focus is painted by the backend, not merged");
    let p: Props = serde_json::from_value(json!({"expanded":true,"checked":true,"invalid":true})).unwrap();
    assert_eq!(p.states(), States { open: true, checked: true, invalid: true, ..Default::default() });
}

/// A state's part inside another's applies when the element is in both, over either alone and
/// under the states above them, in dark and past a breakpoint too (T971).
#[test]
fn two_component_states_together() {
    let s = style(json!({"fill":"#000000","open":{"fill":"#111111"},
        "selected":{"fill":"#222222","open":{"fill":"#333333","checked":{"fill":"#444444"}}},"highlighted":{"fill":"#555555"},
        "dark":{"selected":{"open":{"opacity":0.5}}},"lg":{"disabled":{"invalid":{"pt":3}}}}));
    let env = Env { dark: false, inactive: false, translucent: false, material_filled: false, width: 800.0, height: 600.0 };
    let none = States::default();
    let both = States { open: true, selected: true, ..none };
    let fill = |st: States| s.resolve(&env, st).fill.unwrap().resolve(false);
    assert_eq!(fill(States { open: true, ..none }), Color::rgb(0x111111));
    assert_eq!(fill(States { selected: true, ..none }), Color::rgb(0x222222));
    assert_eq!(fill(both), Color::rgb(0x333333));
    assert_eq!(fill(States { checked: true, ..both }), Color::rgb(0x444444), "three together");
    assert_eq!(fill(States { highlighted: true, ..both }), Color::rgb(0x555555), "a later state is over both");
    let dark = Env { dark: true, ..env };
    assert_eq!(s.resolve(&dark, both).opacity, Some(0.5));
    assert_eq!(s.resolve(&dark, States { selected: true, ..none }).opacity, None);
    let wide = Env { width: 1100.0, ..env };
    assert_eq!(s.resolve(&wide, States { disabled: true, invalid: true, ..none }).pt, Some(3.0));
    assert_eq!(s.resolve(&wide, States { disabled: true, ..none }).pt, None);
}

#[test]
fn an_element_may_name_its_appearance() {
    use kit_core::props::{Appearance, Props};
    let window = |dark| Env { dark, inactive: false, translucent: false, material_filled: false, width: 800.0, height: 600.0 };
    let named = |a: Option<Appearance>, inactive: bool| Props { appearance: a, inactive, ..Props::default() };
    // Absent: the window's appearance.
    assert!(!window(false).within(&named(None, false)).dark);
    assert!(window(true).within(&named(None, false)).dark);
    // Named: that appearance, in a window of either.
    assert!(window(false).within(&named(Some(Appearance::Dark), false)).dark);
    assert!(!window(true).within(&named(Some(Appearance::Light), false)).dark);
    // Nested: the innermost wins; and `inactive` is kept through it.
    let outer = window(false).within(&named(Some(Appearance::Dark), true));
    let inner = outer.within(&named(Some(Appearance::Light), false));
    assert!(outer.dark && outer.inactive && !inner.dark && inner.inactive);
    // A colour and a `dark:` variant resolve as in the named appearance.
    let s = style(json!({"fill":{"l":"#ffffff","d":"#121212"},"dark":{"opacity":0.5}}));
    let r = s.resolve(&outer, States::default());
    assert_eq!((r.fill.unwrap().resolve(outer.dark), r.opacity), (Color::rgb(0x121212), Some(0.5)));
    // The appearance is part of the cache's bucket, so a named subtree is rebuilt, not reused.
    assert_ne!(window(false).bucket(), outer.bucket());
}

/// What a backend draws is merged into an empty style first (`overrides.rs`): a field left out of
/// the merge is never drawn (T1677).
#[test]
fn a_merge_keeps_flex_auto() {
    let mut s = Style::default();
    s.merge(&style(json!({"grow": 1, "shrink": 1, "basisAuto": true})));
    assert_eq!(s.basis_auto, Some(true));
    s.merge(&style(json!({"grow": 1, "shrink": 1, "basisAuto": false})));
    assert_eq!(s.basis_auto, Some(false));
}
