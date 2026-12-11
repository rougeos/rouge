//! The smallest Dioxus Native app: one styled element. Measures the fixed cost
//! of the stack (Stylo, Taffy, Parley, vello_cpu, AccessKit, winit) with no
//! app on top. Renderer from `ROUGE_RENDERER` (cpu or gpu).

use dioxus_native::prelude::*;

fn main() {
    dioxus_native::launch(app);
}

fn app() -> Element {
    rsx! {
        div { style: "padding: 24px; font: 16px sans-serif;", "Hello" }
    }
}
