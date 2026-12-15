//! Step 8: rounded corners, large soft shadows, gradients, a spring, a layout animation, a
//! transition between two screens, a continuous animation and backdrop blur.

use rune::tok::{self, Theme, type_};
use rune::{Color, Cx, Edge, El, LoopSpec, Spring, Transition, col, el, row, text};

use crate::{State, button};

pub struct Vis {
    pub wide: bool,
    pub order: Vec<u32>,
    pub second: bool,
    pub spin: bool,
}

impl Default for Vis {
    fn default() -> Self { Vis { wide: false, order: (1..=5).collect(), second: false, spin: std::env::var_os("DEMO_SPIN").is_some() } }
}

const SPRING: Spring = Spring::new(0.5, 0.3);

pub fn screen(s: &State, t: Theme, cx: &mut Cx<State>) -> El {
    let dark = cx.system_dark();
    let accent = tok::accent(0, dark);
    let v = &s.vis;

    // Rounded corners, a large soft shadow and a gradient.
    let card = col().key("card").w(260.0).h(150.0).padding(16.0).gap(6.0).radius(22.0)
        .linear_gradient(135.0, [(0.0, Color::srgb(0x6b5cf2)), (1.0, Color::srgb(0xf26b9e))])
        .shadow(24.0, 60.0, Color::srgb(0x000000).alpha(0.35))
        .child(text("Gradient card").font(type_::TITLE).color(Color::WHITE))
        .child(text("radius 22, shadow blur 60").font(type_::LABEL).color(Color::WHITE.alpha(0.8)));

    // A spring: the pill's width retargets on a spring.
    let pill = el().key("pill").h(36.0).w(if v.wide { 260.0 } else { 90.0 }).radius(18.0).fill(accent)
        .motion(SPRING);
    let spring_row = row().gap(12.0).center_y()
        .child(button("toggle-spring", "Spring", t).on_press(|s: &mut State| s.vis.wide = !s.vis.wide))
        .child(pill);

    // Layout animation: keyed chips change places on a spring when the order changes.
    let chips = v.order.iter().fold(row().key("chips").gap(8.0), |r, n| {
        r.child(el().key(format!("chip-{n}")).size(44.0, 44.0).radius(12.0).center()
            .fill(rune::oklch(0.68, 0.15, *n as f32 * 60.0)).motion(SPRING)
            .child(text(n.to_string()).font(type_::TITLE).color(Color::WHITE)))
    });
    let layout_row = row().gap(12.0).center_y()
        .child(button("shuffle", "Shuffle", t).on_press(|s: &mut State| s.vis.order.rotate_left(2)))
        .child(chips);

    // A transition between two screens: push from the trailing edge.
    let screen_a = col().key("screen-a").w(260.0).h(110.0).padding(14.0).radius(16.0).fill(t.card)
        .transition(Transition::push(Edge::Trailing))
        .child(text("Screen A").font(type_::TITLE).color(t.text))
        .child(text("Press Next to push screen B").font(type_::LABEL).color(t.text_secondary));
    let screen_b = col().key("screen-b").w(260.0).h(110.0).padding(14.0).radius(16.0).fill(accent.alpha(0.25))
        .transition(Transition::push(Edge::Trailing))
        .child(text("Screen B").font(type_::TITLE).color(t.text))
        .child(text("Back returns to A").font(type_::LABEL).color(t.text_secondary));
    let stage = el().key("stage").w(260.0).h(110.0).clip_rounded(16.0)
        .child(if v.second { screen_b } else { screen_a });
    let nav = row().gap(12.0).center_y()
        .child(button("next", if v.second { "Back" } else { "Next" }, t).on_press(|s: &mut State| s.vis.second = !s.vis.second))
        .child(stage);

    // A continuous animation (renderer-owned loop; the view does not rerun) and backdrop blur
    // behind a translucent panel, over moving colour blobs.
    let mut spinner = el().key("spinner").size(40.0, 40.0).radius(10.0)
        .linear_gradient(0.0, [(0.0, accent), (1.0, Color::srgb(0x33ccb3))]);
    if v.spin { spinner = spinner.looping(LoopSpec::rotation(1.5)) }
    let blob = |k: &str, c: Color, x: f32, y: f32, period: f64| {
        el().key(k.to_string()).size(120.0, 120.0).radius(60.0).fill(c).absolute(x, y)
            .looping(LoopSpec::slide(period, [0.0, 0.0], [140.0, 30.0]))
    };
    let mut backdrop = el().key("blur-stage").w(420.0).h(170.0).radius(20.0).clip_rounded(20.0).fill(t.card)
        .child(blob("blob-a", Color::srgb(0xf25966), 10.0, 20.0, 4.0))
        .child(blob("blob-b", Color::srgb(0x4d8cf2), 160.0, 40.0, 5.0))
        .child(blob("blob-c", Color::srgb(0xf2cc4d), 280.0, 10.0, 6.0));
    if !v.spin {
        backdrop = el().key("blur-stage").w(420.0).h(170.0).radius(20.0).clip_rounded(20.0).fill(t.card)
            .child(el().key("blob-a").size(120.0, 120.0).radius(60.0).fill(Color::srgb(0xf25966)).absolute(10.0, 20.0))
            .child(el().key("blob-b").size(120.0, 120.0).radius(60.0).fill(Color::srgb(0x4d8cf2)).absolute(160.0, 40.0))
            .child(el().key("blob-c").size(120.0, 120.0).radius(60.0).fill(Color::srgb(0xf2cc4d)).absolute(280.0, 10.0));
    }
    // DEMO_NOBLUR=1 (macOS spike): the same panel without the backdrop blur, for measurement.
    let glass = el().key("glass").w(300.0).h(70.0).absolute(60.0, 50.0).radius(16.0);
    let glass = if std::env::var_os("DEMO_NOBLUR").is_some() { glass } else { glass.backdrop_blur(18.0) };
    let glass = glass.fill(Color::WHITE.alpha(0.18)).border(1.0, Color::WHITE.alpha(0.35)).center()
        .child(text("Backdrop blur").font(type_::TITLE).color(Color::WHITE));
    let anim_row = row().gap(16.0).center_y()
        .child(button("spin", if v.spin { "Stop motion" } else { "Start motion" }, t).on_press(|s: &mut State| s.vis.spin = !s.vis.spin))
        .child(spinner)
        .child(backdrop.child(glass));

    col().gap(22.0).padding(8.0)
        .child(row().gap(28.0).child(card).child(col().gap(16.0).child(spring_row).child(layout_row)))
        .child(nav)
        .child(anim_row)
}
