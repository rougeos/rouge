//! Step 8: visual capability check, all in CSS.

use dioxus_native::prelude::*;

#[component]
pub fn VisualScreen() -> Element {
    let mut moved = use_signal(|| false);
    let mut animate = use_signal(|| true);
    rsx! {
        h1 { "Visual" }
        div { class: "stage",
            div { class: "blob blob-a" }
            div { class: "blob blob-b" }
            div { class: "blob blob-c" }
            // Sharp-edged content behind the glass, so blur is visible or not.
            div { class: "behind-glass", "SHARP TEXT BEHIND THE GLASS ||||||||" }
            div { id: "shadow-card", class: "shadow-card",
                h2 { "Rounded, large soft shadow" }
                p { "border-radius: 24px; box-shadow: 0 30px 80px rgba(0,0,0,.45)" }
            }
            div { id: "glass-panel", class: "glass",
                h2 { "Blurred translucent panel" }
                p { "backdrop-filter: blur(24px) saturate(160%)" }
            }
            div { class: if animate() { "spinner running" } else { "spinner" } }
            div { id: "slider-knob", class: if moved() { "knob moved" } else { "knob" } }
        }
        // The same large soft shadow on a light background, where it can be judged.
        div { class: "light-stage",
            div { id: "shadow-card-light", class: "shadow-card light", "Large soft shadow on a light background" }
            div { class: "shadow-card light flat", "No shadow, for comparison" }
        }
        div { class: "row",
            button { id: "toggle-transition", onclick: move |_| moved.toggle(), "Run transition" }
            button { id: "toggle-animation", onclick: move |_| animate.toggle(),
                if animate() { "Stop animation" } else { "Start animation" }
            }
        }
    }
}
