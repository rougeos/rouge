//! The smallest Dioxus Native app, with a choice of stylesheet, to measure what a
//! stylesheet costs at start-up and in memory.
//!
//! `STYLE=none|used|full|full-palette rouge-style-min`
//! - none: one inline style, as `crates/minimal` in the Dioxus spike;
//! - used: the stylesheet generated from the classes this app uses (on demand);
//! - full: the kit's complete fixed utility set;
//! - full-palette: the complete set plus Tailwind's 22-hue palette on every colour utility.
//!
//! All sheets are compiled in; only the chosen one is parsed.

use dioxus_native::prelude::*;

const USED: &str = include_str!(concat!(env!("OUT_DIR"), "/used.css"));
const FULL: &str = include_str!(concat!(env!("OUT_DIR"), "/full.css"));
const FULL_PALETTE: &str = include_str!(concat!(env!("OUT_DIR"), "/full-palette.css"));

fn main() {
    dioxus_native::launch(app);
}

fn app() -> Element {
    let style = std::env::var("STYLE").unwrap_or_else(|_| "none".into());
    let sheet = match style.as_str() {
        "used" => Some(USED),
        "full" => Some(FULL),
        "full-palette" => Some(FULL_PALETTE),
        _ => None,
    };
    match sheet {
        None => rsx! { div { style: "padding: 24px; font: 16px sans-serif;", "Hello" } },
        Some(css) => rsx! {
            document::Style { {css} }
            div { class: "p-6 font-sans text-base", "Hello" }
        },
    }
}
