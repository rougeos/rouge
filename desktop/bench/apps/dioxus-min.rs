//! Benchmark minimal app for the Dioxus spike: one window, one text label, one button.
//! Replaces `crates/minimal/src/main.rs` in a copy of `desktop/kit-spike-dioxus` (branch
//! `spike/kit-dioxus`); built by `desktop/bench/build-extra.sh dioxus`. The spike's own minimal
//! app is a single `div`; this adds the button so all candidates show the same screen.
//! Renderer from `ROUGE_RENDERER` (cpu or gpu), as in the spike.

use dioxus_native::prelude::*;

fn main() {
    dioxus_native::launch(app);
}

fn app() -> Element {
    let mut clicks = use_signal(|| 0u32);
    rsx! {
        div { style: "padding: 24px; display: flex; flex-direction: column; gap: 12px; font: 16px sans-serif;",
            h2 { style: "margin: 0;", "Hello from Dioxus" }
            button { style: "padding: 10px; border-radius: 10px;", onclick: move |_| clicks += 1, "Clicked {clicks} times" }
        }
    }
}
