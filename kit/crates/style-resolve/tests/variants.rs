//! Variants this resolver maps that the conformance list alone does not explain, and what classes
//! under different variants make together. The TypeScript twin is packages/style/test/resolve.test.mjs.
use std::collections::BTreeSet;

use kit_style_resolve::Resolver;
use serde_json::{Value, json};

const RED: &str = "#fb2c36ff";
const GREEN: &str = "#00c950ff";
const BLUE: &str = "#2b7fffff";

/// The style of a class list, which must be accepted, with every number a float.
fn style(classes: &str) -> Value {
    let (s, issues) = resolved(classes);
    assert!(issues.is_empty(), "{classes}: {issues:?}");
    s
}
fn resolved(classes: &str) -> (Value, Vec<String>) {
    let (s, issues) = Resolver::new(None).resolve(&classes.split_whitespace().collect::<Vec<_>>());
    (floats(s), issues.into_iter().map(|i| format!("{}: {}", i.cls, i.message)).collect())
}
fn floats(v: Value) -> Value {
    match v {
        Value::Number(n) => json!(n.as_f64().unwrap()),
        Value::Array(a) => a.into_iter().map(floats).collect(),
        Value::Object(o) => Value::Object(o.into_iter().map(|(k, v)| (k, floats(v))).collect()),
        v => v,
    }
}

/// `adjacent-active:`: a neighbour group's press, the fill and the border only, into the core's
/// `adjacent_press` state; `peer-*` stays an error that points at it.
#[test]
fn adjacent_active() {
    let r = Resolver::new(None);
    let (s, issues) = r.resolve(&["bg-black", "adjacent-active:bg-transparent", "dark:adjacent-active:border-white"]);
    assert!(issues.is_empty(), "{issues:?}");
    assert_eq!(s["fill"], "#000000ff");
    assert_eq!(s["adjacent_press"]["fill"], "#00000000");
    assert_eq!(s["dark"]["adjacent_press"]["bc"], "#ffffffff");
    assert!(s.get("group_press").is_none());
    let style: kit_core::style::Style = serde_json::from_value(s).expect("the core reads it");
    assert!(style.adjacent_press.as_ref().is_some_and(|a| a.fill.is_some()));

    let (_, issues) = r.resolve(&["adjacent-active:text-white"]);
    assert_eq!(issues.len(), 1, "only the fill and the border may be set: {issues:?}");
    let (_, issues) = r.resolve(&["peer-active:bg-black"]);
    assert!(issues.iter().any(|i| i.message.contains("adjacent-active:")), "{issues:?}");
}

/// T679: a ring's color under one variant colors the ring of another, at its width.
#[test]
fn a_ring_across_variants() {
    assert_eq!(style("ring-2 ring-red-500 dark:ring-blue-500"), json!({"ring": [2.0, 0.0, RED], "dark": {"ring": [2.0, 0.0, BLUE]}}));
    assert_eq!(
        style("focus-visible:ring-2 ring-red-500 dark:ring-blue-500"),
        json!({"focus_visible": {"ring": [2.0, 0.0, RED]}, "dark": {"focus_visible": {"ring": [2.0, 0.0, BLUE]}}}),
    );
    assert_eq!(style("ring-2 ring-red-500 dark:ring-blue-500 focus:ring-4")["dark"], json!({"ring": [2.0, 0.0, BLUE], "focus": {"ring": [4.0, 0.0, BLUE]}}));
    assert_eq!(style("ring-red-500 dark:ring-blue-500 dark:focus:ring-2"), json!({"dark": {"focus": {"ring": [2.0, 0.0, BLUE]}}}));
    assert_eq!(style("ring-2 ring-red-500 dark:ring-inset")["dark"], json!({"ring": [2.0, -2.0, RED]}));
    assert_eq!(style("ring-2 ring-red-500 dark:ring-0")["dark"], json!({"ring": [0.0, 0.0, "#00000000"]}));
}

/// T679: or it is refused, with a message that says why.
#[test]
fn a_ring_that_cannot_be_drawn() {
    let why = |c: &str| resolved(c).1.join("\n");
    assert!(why("ring-2 ring-red-500 hover:ring-blue-500").starts_with("hover:ring-blue-500: \"ring\" cannot change on hover"));
    let two = why("ring-red-500 focus:ring-2 focus-visible:ring-blue-500");
    assert!(two.starts_with("focus-visible:ring-blue-500: ") && two.contains("focus_visible and focus at once"), "{two}");
    assert_eq!(why("focus:ring-2 focus:ring-red-500 focus-visible:ring-1 focus-visible:ring-blue-500"), "", "each whole: nothing is made of both");
}

/// T971: two component states written together are one part, and two under a state each make one
/// thing where both hold.
#[test]
fn two_component_states() {
    let both = json!({"selected": {"open": {"fill": "#000000ff"}}});
    assert_eq!(style("open:selected:bg-black"), both);
    assert_eq!(style("selected:open:bg-black"), both);
    assert_eq!(style("dark:open:selected:bg-black"), json!({"dark": both}));
    // Written before or after the single states, it is the same style.
    let one = json!({"open": {"fill": "#ffffffff"}, "selected": {"fill": RED, "open": {"fill": "#000000ff"}}});
    assert_eq!(style("open:selected:bg-black open:bg-white selected:bg-red-500"), one);
    assert_eq!(style("selected:bg-red-500 open:bg-white open:selected:bg-black"), one);
    assert_eq!(style("ring-red-500 open:ring-2 selected:ring-blue-500"), json!({"open": {"ring": [2.0, 0.0, RED]}, "selected": {"open": {"ring": [2.0, 0.0, BLUE]}}}));
}

/// T700: a gradient's stops and its direction may be under different variants.
#[test]
fn a_gradient_across_variants() {
    let base = "bg-linear-to-b from-red-500 via-green-500 to-blue-500";
    let grad = |a: f64, from: f64, via: f64, to: f64| json!({"a": a, "s": [[from, RED], [via, GREEN], [to, BLUE]]});
    for (cls, from, via, to) in [("from-10%", 0.1, 0.5, 1.0), ("via-45%", 0.0, 0.45, 1.0), ("to-90%", 0.0, 0.5, 0.9)] {
        assert_eq!(style(&format!("{base} dark:{cls}")), json!({"grad": grad(180.0, 0.0, 0.5, 1.0), "dark": {"grad": grad(180.0, from, via, to)}}), "{cls}");
        assert_eq!(style(&format!("{base} dark:bg-linear-to-t md:{cls}"))["dark"]["md"], json!({"grad": grad(0.0, from, via, to)}), "{cls}");
        let dark = base.split(' ').map(|c| format!(" dark:{c}")).collect::<String>();
        assert_eq!(style(&format!("{cls}{dark}")), json!({"dark": {"grad": grad(180.0, from, via, to)}}), "{cls}");
    }
    // A direction to a side has no corner, whatever is under it; and none is none.
    let s = style("bg-linear-to-br from-red-500 to-blue-500 dark:bg-linear-to-b");
    assert_eq!(s["grad"]["c"], json!([1.0, 1.0]));
    assert_eq!(s["dark"]["grad"], json!({"a": 180.0, "s": [[0.0, RED], [1.0, BLUE]]}));
    assert_eq!(style(&format!("{base} bg-none"))["grad"], json!({"a": 180.0, "s": []}));
}

#[test]
fn a_shadow_and_an_offset_across_variants() {
    let s = style("shadow-sm shadow-black/20 dark:shadow-red-500");
    assert!(s["dark"]["shadow"].as_array().unwrap().iter().all(|l| l[4] == RED), "{s}");
    assert_eq!(
        style("translate-x-2 dark:translate-x-4 active:translate-y-1"),
        json!({"off": [8.0, 0.0], "press": {"off": [8.0, 4.0]}, "dark": {"off": [16.0, 0.0], "press": {"off": [16.0, 4.0]}}}),
    );
    assert_eq!(style("inactive:dark:bg-black dark:bg-white"), json!({"dark": {"fill": "#ffffffff", "inactive": {"fill": "#000000ff"}}}));
}

/// T614: a spring wins over a transition beside it, whatever the order.
#[test]
fn a_spring_beside_a_transition() {
    let smooth = json!({"d": 0.5, "b": 0.0});
    for c in ["transition spring-smooth", "spring-smooth transition", "transition-all spring-smooth", "spring-smooth dark:transition", "transition-none spring-smooth"] {
        assert_eq!(style(c), json!({"motion": smooth}), "{c}");
    }
    assert_eq!(style("transition motion-move")["motion"], json!({"d": 0.4, "b": 0.0, "travel": true}));
    assert_eq!(style("motion-move-out")["motion"], json!({"d": 0.3, "b": 0.0, "travel": true}));
    assert_eq!(style("motion-resize")["motion"], json!({"d": 0.3, "b": 0.0}));
    assert_eq!(style("spring-smooth transition-none")["motion"], json!({"d": 0.0, "b": 0.0}));
    assert_eq!(style("transition dark:spring-smooth")["dark"]["motion"], smooth);
    // A time or a curve beside a spring would do nothing: it is refused, by name.
    for (c, names) in [("transition spring-smooth duration-300 ease-out", vec!["duration-300", "ease-out"]), ("spring-smooth md:duration-300", vec!["md:duration-300"])] {
        let issues = resolved(c).1;
        assert_eq!(issues.iter().map(|i| i.rsplit_once(": ").unwrap().0).collect::<Vec<_>>(), names, "{issues:?}");
        assert!(issues[0].contains("does nothing beside a spring"), "{issues:?}");
    }
    // But where it times the entrance and the exit alone, which are not the spring's.
    let s = style("spring-smooth enter-fade exit-fade duration-200 ease-in");
    assert_eq!((&s["motion"], &s["presence"]), (&smooth, &json!({"d": 0.2, "e": [0.4, 0.0, 1.0, 1.0]})));
}

/// What a state cannot change is an error of the variant's own class, whatever the base says of it.
#[test]
fn a_state_in_a_variant() {
    let (_, issues) = Resolver::new(None).resolve_in_context(&["hover:bg-red-500"], &["hover:px-4", "hover:border", "hover:bg-black"], &[]);
    let named: BTreeSet<&str> = issues.iter().map(|i| i.cls.as_str()).collect();
    assert_eq!(named, BTreeSet::from(["hover:px-4", "hover:border"]), "{issues:?}");
}

/// Start and end name the left and right sides: the renderer swaps them in a right-to-left element
/// (`kit-backend-rune`, paint.rs checks the pixels), as for `ps-` and `pe-`. The TypeScript twin is in
/// resolve.test.mjs.
#[test]
fn borders_and_corners_take_start_and_end() {
    assert_eq!(style("border-s"), json!({"bws": [0.0, 0.0, 0.0, 1.0]}));
    assert_eq!(style("border-e-2"), json!({"bws": [0.0, 2.0, 0.0, 0.0]}));
    assert_eq!(style("rounded-s-xl"), style("rounded-l-xl"));
    assert_eq!(style("rounded-e-xl"), style("rounded-r-xl"));
    for (name, at) in [("ss", 0), ("se", 1), ("ee", 2), ("es", 3)] {
        let mut want = [0.0; 4];
        want[at] = 4.0;
        assert_eq!(style(&format!("rounded-{name}-[4px]"))["corners"], json!(want), "{name}");
    }
}

/// T1596: the standard entrance and exit, without a blur and with one. No spring among them: the
/// times are the core's own (crates/core/tests/motion.rs).
#[test]
fn the_standard_entrance_and_exit() {
    assert_eq!(style("enter-standard exit-standard"), json!({"enter": "scale", "exit": "scale"}));
    assert_eq!(style("enter-standard-blur exit-standard-blur"), json!({"enter": "scale", "exit": "scale", "blur_fade": "auto"}));
    assert_eq!(style("exit-standard-blur"), json!({"exit": "scale", "blur_fade": "auto"}));
    for wrong in ["enter-standard-95", "exit-standard-blur-8"] {
        assert_eq!(resolved(wrong).1.len(), 1, "{wrong}");
    }
}

/// Two variants that can both be on, each with a part of one value, are refused and both classes are
/// named; the base and one variant are free, and the variant keeps the base's other parts.
#[test]
fn parts_of_one_value() {
    for (classes, a, b) in [
        ("transition sm:duration-500 dark:ease-in-out", "sm:duration-500", "dark:ease-in-out"),
        ("absolute sm:left-2 md:top-2", "sm:left-2", "md:top-2"),
        ("sm:border-l-2 dark:border-t-2", "sm:border-l-2", "dark:border-t-2"),
    ] {
        let (_, issues) = resolved(classes);
        assert!(issues.iter().any(|i| i.starts_with(b) && i.contains(a) && i.contains("write both in one variant")), "{classes}: {issues:?}");
    }
    assert_eq!(style("border-2 dark:border-l-4")["dark"]["bws"], json!([2.0, 2.0, 2.0, 4.0]));
    assert_eq!(style("rounded-lg dark:rounded-t-none")["dark"]["corners"], json!([0.0, 0.0, 10.0, 10.0]));

    let r = Resolver::new(None);
    let lost = r.lost_between(&["transition"], &["duration-300"], &["ease-in-out"]).expect("a time and a curve");
    assert_eq!(lost.cls, "ease-in-out");
    assert!(lost.message.contains("duration-300"), "{}", lost.message);
    assert!(r.lost_between(&["transition", "duration-300"], &["ease-in-out"], &["bg-black"]).is_none());
    assert!(r.lost_between(&["transition"], &["duration-200"], &["duration-300"]).is_none(), "the same part: the later one wins");
    assert!(r.lost_between(&["absolute"], &["left-2"], &["top-2"]).is_some());
    assert!(r.lost_between(&[], &["rounded-t-lg"], &["rounded-b-lg"]).is_some());
}

/// `flex-auto` grows from the content's size, `flex-1` and `flex-<n>` from nothing; `grow` says
/// neither, so it keeps what `flex-auto` set (T1677).
#[test]
fn flex_auto_starts_from_the_content() {
    assert_eq!(style("flex-auto"), json!({"grow": 1.0, "shrink": 1.0, "basisAuto": true}));
    assert_eq!(style("flex-1"), json!({"grow": 1.0, "shrink": 1.0, "basisAuto": false}));
    assert_eq!(style("flex-2")["basisAuto"], json!(false));
    assert_eq!(style("flex-auto grow")["basisAuto"], json!(true));
}
