//! Benchmark minimal app: one window, one heading, one button, the same screen as
//! desktop/bench/apps/{xilem,dioxus}-min.rs.

use rune::tok::{self, type_};
use rune::{AppSpec, Cx, El, col, el, text};

#[derive(Default)]
struct State {
    clicks: u32,
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let t = tok::theme(cx.system_dark());
    col().w_full().h_full().padding(24.0).gap(12.0).fill(t.bg)
        .child(text("Hello from Rune").font(type_::TITLE).color(t.text))
        .child(
            el().key("button").role("button").focusable(true).self_start()
                .padding(10.0).radius(10.0).fill(t.card).hover_fill(t.hover).press_fill(t.press)
                .on_press(|s: &mut State| s.clicks += 1)
                .child(text(format!("Clicked {} times", s.clicks)).font(type_::BODY).color(t.text)),
        )
}

fn main() {
    rune::run(AppSpec::new("Rune minimal", (800.0, 600.0), State::default, view));
}
