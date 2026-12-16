//! Style properties: decoding the compiler's output, merging, conditional parts, inheritance.

use kit_core::bindings::{interpolate, visible_rows};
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
        "w":"full","shadow":[2,6,"#0000001a"],"grad":{"a":90,"s":[[0,"#ff0000"],[1,"#0000ff80"]]},"loop":{"k":"slide","p":4,"to":[1.2,0.25]}}));
    assert_eq!(s.dir, Some(Direction::Row));
    assert_eq!(s.items, Some(AlignItems::Center));
    assert_eq!(s.h, Some(Length::Points(36.0)));
    assert_eq!(s.w, Some(Length::Full));
    assert_eq!(s.enter, Some(Transition::SlideUp));
    assert_eq!(s.fill.unwrap().resolve(true), Color { r: 0x3a, g: 0x33, b: 0x66, a: 0xff });
    assert_eq!(s.hover.as_ref().unwrap().fill.unwrap().resolve(false), Color::rgb(0xeef0f4));
    assert_eq!(s.motion, Some(Motion { duration: 0.2, bounce: 0.0 }));
    assert_eq!(s.shadow.unwrap().2.resolve(false).a, 0x1a);
    assert_eq!(s.grad.as_ref().unwrap().stops[1].1.resolve(false), Color { r: 0, g: 0, b: 255, a: 0x80 });
    assert_eq!(s.loop_.as_ref().unwrap().kind, LoopKind::Slide);
}

#[test]
fn unknown_values_fall_back_as_documented() {
    let s = style(json!({"dir":"col","items":"weird","justify":"?","self":"?","align":"right","w":"50%","h":"auto","enter":"warp","fill":"nope"}));
    assert_eq!(s.dir, Some(Direction::Column));
    assert_eq!(s.items, Some(AlignItems::Stretch));
    assert_eq!(s.justify, Some(Justify::Start));
    assert_eq!(s.self_, Some(AlignSelf::Auto));
    assert_eq!(s.align, Some(TextAlign::End));
    assert_eq!(s.w, Some(Length::Fraction(0.5)));
    assert_eq!(s.h, Some(Length::Unknown));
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

#[test]
fn resolves_breakpoints_dark_and_disabled() {
    let s = style(json!({"pt":1,"sm":{"pt":2},"lg":{"pt":3},"dark":{"opacity":0.5,"lg":{"pt":4}},"disabled":{"opacity":0.4}}));
    assert_eq!(s.resolve(&Env { dark: false, width: 500.0 }, false).pt, Some(1.0));
    assert_eq!(s.resolve(&Env { dark: false, width: 800.0 }, false).pt, Some(2.0));
    assert_eq!(s.resolve(&Env { dark: false, width: 1100.0 }, false).pt, Some(3.0));
    let d = s.resolve(&Env { dark: true, width: 1100.0 }, false);
    assert_eq!((d.pt, d.opacity), (Some(4.0), Some(0.5)));
    assert_eq!(s.resolve(&Env { dark: true, width: 500.0 }, true).opacity, Some(0.4), "disabled comes last");
    // Buckets change with breakpoints and appearance only.
    let b = |dark, width| Env { dark, width }.bucket();
    assert_eq!(b(false, 700.0), b(false, 760.0));
    assert_ne!(b(false, 700.0), b(false, 770.0));
    assert_ne!(b(false, 700.0), b(true, 700.0));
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
    assert_eq!(p.drag.unwrap().axis, Axis::Both);
    assert_eq!(Role::parse("anything"), Role::Group);
}

#[test]
fn bindings_interpolate_and_clamp() {
    let p: Props = serde_json::from_value(json!({"bind":[{"p":"scale","src":"s","i":[0,100],"o":[1,0.5]},{"p":"y","src":"s","i":[0,100],"o":[0,-50],"extend":true}]})).unwrap();
    let b = p.bind.unwrap();
    assert_eq!(interpolate(&b[0], 50.0), 0.75);
    assert_eq!(interpolate(&b[0], 500.0), 0.5);
    assert_eq!(interpolate(&b[1], 200.0), -100.0);
    assert_eq!(visible_rows(0.0, 280.0, 28.0), (0, 10));
    assert_eq!(visible_rows(290.0, 280.0, 28.0), (10, 21));
}
