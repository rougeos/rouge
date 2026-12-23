//! What moves in an animated batch, and on which curve (kit_core::motion).

use kit_core::motion::{Curve, Plan, Presence, flow, plan};
use kit_core::props::Props;
use kit_core::style::{BlurFade, Style, Transition};
use kit_core::theme;
use serde_json::json;

fn props(v: serde_json::Value) -> Props {
    Props::decode(v.as_object().unwrap()).unwrap()
}

fn style(v: serde_json::Value) -> Style {
    serde_json::from_value(v).unwrap()
}

#[test]
fn an_element_that_asks_for_nothing_lands_at_once() {
    assert_eq!(plan(&Props::default(), &Style::default(), None), Plan::default());
    // Paint and layout alone are no request to move.
    let s = style(json!({"w": 40, "fill": "#ff0000", "opacity": 0.5, "scale": 1.1}));
    assert_eq!(plan(&Props::default(), &s, None), Plan::default());
}

#[test]
fn a_transition_class_moves_its_changes_on_its_curve() {
    // `transition duration-150 ease-out` compiles to a motion style.
    let s = style(json!({"motion": {"d": 0.15, "b": 0}}));
    assert_eq!(plan(&Props::default(), &s, None).change, Some(Curve::Spring { duration: 0.15, bounce: 0.0 }));
    // A spring class.
    let s = style(json!({"motion": {"d": 0.55, "b": 0.45}}));
    assert_eq!(plan(&Props::default(), &s, None).change, Some(Curve::Spring { duration: 0.55, bounce: 0.45 }));
    // A curve that leaves 0..1 (`duration-250 ease-overshoot`) is played exactly: a tween, for
    // its changes and its entrance and exit alike.
    let s = style(json!({"motion": {"d": 0.25, "e": [0.34, 1.4, 0.64, 1]}, "enter": "fade"}));
    let p = plan(&Props::default(), &s, None);
    let curve = Curve::Ease { duration: 0.25, bezier: [0.34, 1.4, 0.64, 1.0] };
    assert_eq!(p.change, Some(curve));
    assert_eq!(p.layout, Some(curve));
    assert_eq!(p.enter.unwrap().curve, curve);
    // Too short to see is raised to the shortest motion.
    let s = style(json!({"motion": {"d": 0.01, "b": 0}}));
    assert_eq!(plan(&Props::default(), &s, None).change.unwrap().duration(), theme::MIN_MOTION_DURATION);
    // `transition-none` (duration zero) asks for no motion.
    let s = style(json!({"motion": {"d": 0, "b": 0}}));
    assert_eq!(plan(&Props::default(), &s, None), Plan::default());
}

#[test]
fn an_ease_in_curve_times_the_entrance_and_exit_alone() {
    // `transition duration-120 ease-in exit-fade`: no spring draws ease-in, so the compiler
    // gives it as a presence curve; the element's other changes land at once.
    let s = style(json!({"exit": "fade", "presence": {"d": 0.12, "e": [0.4, 0, 1, 1]}}));
    let p = plan(&Props::default(), &s, None);
    assert_eq!(p.change, None);
    let ease_in = Curve::Ease { duration: 0.12, bezier: [0.4, 0.0, 1.0, 1.0] };
    assert_eq!(p.exit, Some(Presence { effect: Transition::Fade, curve: ease_in, blur: None, blur_trail: 1.0 }));
    // It wins over the element's own spring for the entrance and exit.
    let s = style(json!({"enter": "scale", "motion": {"d": 0.3, "b": 0}, "presence": {"d": 0.2, "e": [0, 0, 1, 1]}}));
    let p = plan(&Props::default(), &s, None);
    assert_eq!(p.change, Some(Curve::Spring { duration: 0.3, bounce: 0.0 }));
    assert_eq!(p.enter.unwrap().curve, Curve::Ease { duration: 0.2, bezier: [0.0, 0.0, 1.0, 1.0] });
}

#[test]
fn the_spring_prop_wins_over_the_style_and_layout_has_a_default() {
    let s = style(json!({"motion": {"d": 0.15, "b": 0}}));
    let p = props(json!({"spring": [0.35, 0.25], "layout": true}));
    assert_eq!(plan(&p, &s, None).change, Some(Curve::Spring { duration: 0.35, bounce: 0.25 }));
    let p = props(json!({"layout": true}));
    assert_eq!(plan(&p, &Style::default(), None).change, Some(Curve::spring(theme::LAYOUT_SPRING)));
}

#[test]
fn enters_and_exits_play_only_when_asked() {
    // Enter only: it appears with its effect on the default entrance; it leaves at once.
    let s = style(json!({"enter": "fade"}));
    let p = plan(&Props::default(), &s, None);
    assert_eq!(p.enter, Some(Presence { effect: Transition::Fade, curve: theme::ENTER_CURVE, blur: None, blur_trail: 1.0 }));
    assert_eq!(p.exit, None);
    assert_eq!(p.change, None);
    // Exit only.
    let s = style(json!({"exit": "scale"}));
    let p = plan(&Props::default(), &s, None);
    assert_eq!(p.enter, None);
    assert_eq!(p.exit, Some(Presence { effect: Transition::Scale, curve: theme::EXIT_CURVE, blur: None, blur_trail: 1.0 }));
    // An unknown effect is no effect.
    let s = style(json!({"enter": "wobble"}));
    assert_eq!(plan(&Props::default(), &s, None).enter, None);
}

#[test]
fn an_entrance_waits_for_its_delay_and_nothing_else_does() {
    let delay = |v| plan(&Props::default(), &style(v), None).enter_delay;
    assert_eq!(delay(json!({"enter": "scale", "enter_delay": 0.04})), 0.04);
    assert_eq!(delay(json!({"enter": "scale"})), 0.0);
    // No entrance to hold: the exit and the element's own changes are not delayed.
    assert_eq!(delay(json!({"exit": "fade", "motion": {"d": 0.25, "b": 0}, "enter_delay": 0.04})), 0.0);
    assert_eq!(delay(json!({"enter": "wobble", "enter_delay": 0.04})), 0.0);
    assert_eq!(delay(json!({"enter": "fade", "enter_delay": -1})), 0.0);
    // The later class wins.
    let mut s = style(json!({"enter": "fade", "enter_delay": 0.04}));
    s.merge(&style(json!({"enter_delay": 0.08})));
    assert_eq!(plan(&Props::default(), &s, None).enter_delay, 0.08);
}

#[test]
fn an_element_with_its_own_motion_enters_and_leaves_on_it() {
    let s = style(json!({"enter": "scale", "exit": "fade", "motion": {"d": 0.2, "b": 0.1}}));
    let p = plan(&Props::default(), &s, None);
    let c = Curve::Spring { duration: 0.2, bounce: 0.1 };
    assert_eq!(p.enter, Some(Presence { effect: Transition::Scale, curve: c, blur: None, blur_trail: 1.0 }));
    assert_eq!(p.exit, Some(Presence { effect: Transition::Fade, curve: c, blur: None, blur_trail: 1.0 }));
}

#[test]
fn the_defaults_are_the_standard_motion() {
    // D229; kit/design/theme.css, --motion-appear, --motion-appear-out, --motion-resize,
    // --motion-follow (each token's own value: packages/style/test/resolve.test.mjs).
    assert_eq!(theme::ENTER_CURVE, Curve::Spring { duration: 0.25, bounce: 0.0 });
    assert_eq!(theme::EXIT_CURVE, Curve::Spring { duration: 0.2, bounce: 0.0 });
    assert_eq!(theme::LAYOUT_SPRING, (0.3, 0.0));
    assert_eq!(theme::DRAG_RETURN_SPRING, (0.3, 0.0));
}

#[test]
fn a_layout_moves_whole_children_and_siblings_follow_the_curve_that_moves_them() {
    let c = Curve::Spring { duration: 0.3, bounce: 0.1 };
    let own = style(json!({"motion": {"d": 0.3, "b": 0.1}}));
    // A box with a curve: its children follow it for their size and place.
    assert_eq!(flow(&plan(&Props::default(), &own, None), [None, None]), Some(c));
    // A box without one: its children follow the first sibling that asks.
    assert_eq!(flow(&Plan::default(), [None, Some(c)]), Some(c));
    assert_eq!(flow(&Plan::default(), [None, None]), None);
    // An element that follows moves its frame on the curve, and nothing else.
    let p = plan(&Props::default(), &Style::default(), Some(c));
    assert_eq!((p.change, p.layout, p.enter, p.exit), (None, Some(c), None, None));
    // Its own curve wins over the one it would follow.
    let d = Curve::Spring { duration: 0.5, bounce: 0.0 };
    assert_eq!(plan(&Props::default(), &own, Some(d)).layout, Some(c));
}

#[test]
fn children_removed_by_a_batch_leave_on_the_parent_s_curve() {
    // A counter's row: its own spring is the curve its removed digits leave on, whatever their
    // own exit (a digit that came in on a roll has none, and would leave at once).
    let s = style(json!({"motion": {"d": 0.35, "b": 0.15}, "child_exit": "roll-up"}));
    let p = plan(&Props::default(), &s, None);
    assert_eq!(p.child_exit, Some(Presence { effect: Transition::RollUp, curve: Curve::Spring { duration: 0.35, bounce: 0.15 }, blur: None, blur_trail: 1.0 }));
    // With no curve of its own, on the exit curve.
    let s = style(json!({"child_exit": "roll-down"}));
    assert_eq!(plan(&Props::default(), &s, None).child_exit, Some(Presence { effect: Transition::RollDown, curve: theme::EXIT_CURVE, blur: None, blur_trail: 1.0 }));
    assert_eq!(plan(&Props::default(), &Style::default(), None).child_exit, None);
}

#[test]
fn a_blur_fade_goes_with_every_presence_of_the_element() {
    // Set on the element, it goes with its entrance, its exit and how its removed children leave,
    // a roll included.
    let s = style(json!({"enter": "roll-up", "exit": "fade", "child_exit": "roll-down", "blur_fade": "auto"}));
    let p = plan(&Props::default(), &s, None);
    for pr in [p.enter, p.exit, p.child_exit] {
        assert_eq!(pr.unwrap().blur, Some(BlurFade::BySize));
    }
    let s = style(json!({"enter": "fade", "blur_fade": 4}));
    assert_eq!(plan(&Props::default(), &s, None).enter.unwrap().blur, Some(BlurFade::Points(4.0)));
    // `blur` is a fade with a blur by size, unless the style gives another radius or none.
    let s = style(json!({"enter": "blur", "exit": "blur"}));
    assert_eq!(plan(&Props::default(), &s, None).enter.unwrap().blur, Some(BlurFade::BySize));
    let s = style(json!({"enter": "blur", "blur_fade": "none"}));
    assert_eq!(plan(&Props::default(), &s, None).enter.unwrap().blur, None);
    // Without it, a fade fades alone.
    assert_eq!(plan(&Props::default(), &style(json!({"enter": "fade"})), None).enter.unwrap().blur, None);
}

#[test]
fn a_blur_by_size_is_an_eighth_of_the_smaller_side_within_2_and_12_points() {
    assert_eq!(BlurFade::BySize.radius(8.0, 16.0), 2.0);
    assert_eq!(BlurFade::BySize.radius(40.0, 300.0), 5.0);
    assert_eq!(BlurFade::BySize.radius(300.0, 100.0), 12.0);
    assert_eq!(BlurFade::BySize.radius(0.0, 0.0), 2.0);
    assert_eq!(BlurFade::Points(30.0).radius(1.0, 1.0), 12.0);
    assert!(!BlurFade::Points(0.0).blurs());
}

#[test]
fn a_blur_by_the_text_is_two_thirds_of_the_font_size_within_2_and_12_points() {
    assert_eq!(BlurFade::ByText.for_text(18.0), BlurFade::Points(12.0));
    assert_eq!(BlurFade::ByText.for_text(13.0), BlurFade::Points(13.0 * 2.0 / 3.0));
    assert_eq!(BlurFade::ByText.for_text(2.0), BlurFade::Points(2.0));
    assert_eq!(BlurFade::ByText.for_text(48.0), BlurFade::Points(12.0));
    assert_eq!(BlurFade::ByText.for_text(f32::NAN), BlurFade::Points(2.0));
    assert_eq!(BlurFade::BySize.for_text(18.0), BlurFade::BySize);
    // The plan resolves it with the element's font size, in every presence.
    let s = style(json!({"enter": "roll-up", "exit": "fade", "child_exit": "roll-down", "blur_fade": "text"}));
    let p = plan(&Props::default(), &s, None).with_text_size(15.0);
    for pr in [p.enter, p.exit, p.child_exit] {
        assert_eq!(pr.unwrap().blur, Some(BlurFade::Points(10.0)));
    }
}

#[test]
fn a_blur_fade_is_in_step_with_its_fade_unless_the_style_trails_it() {
    let s = style(json!({"enter": "fade", "exit": "fade", "child_exit": "roll-up", "blur_fade": "auto"}));
    let p = plan(&Props::default(), &s, None);
    for pr in [p.enter, p.exit, p.child_exit] {
        assert_eq!(pr.unwrap().blur_trail, 1.0);
    }
    let s = style(json!({"enter": "fade", "exit": "fade", "child_exit": "roll-up", "blur_fade": "auto", "blur_trail": 3.0}));
    let p = plan(&Props::default(), &s, None);
    for pr in [p.enter, p.exit, p.child_exit] {
        assert_eq!(pr.unwrap().blur_trail, 3.0);
    }
}
