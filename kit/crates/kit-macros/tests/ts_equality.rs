//! The Rust half of the component equality test: the components of
//! `tests/style-conformance/components.tsx`, declared with `tiwi!`. Each case's style must equal,
//! as the core's style, what the TypeScript compiler and Tiwi's runtime give the host element.
//! The TypeScript output is produced by `tests/style-conformance/components.mjs`; point
//! `KIT_TS_COMPONENTS` at it (`tests/style-conformance/run.sh` does). Without it the test only
//! checks that every case builds.

use kit_core::style::Style;
use kit_macros::tiwi;

tiwi! {
    Card = view "p-2 bg-neutral-100 rounded-lg shadow-md shadow-neutral-200" {
        is_urgent: "shadow-red-200 border border-red-500",
        size: { small: "p-3 text-sm", large: "p-5 text-xl" },
        defaults: { size: small },
    }
    BigCard = Card "rounded-xl corner-continuous" { glow: "shadow-xl" }

    Button = view "flex items-center justify-center h-8 px-3 rounded-lg transition duration-150 active:scale-95
        focus-visible:ring-2 ring-accent disabled:opacity-40" {
        variant: {
            plain: "bg-surface-1 hover:bg-fill-1 border border-line-1",
            primary: "bg-accent text-white",
        },
        defaults: { variant: plain },
    }

    Switch = view "w-9 h-5 rounded-full bg-neutral-300 checked:bg-accent dark:bg-neutral-700" { busy: "opacity-50" }

    Blob = view "absolute size-24 rounded-full" { at: { left: "left-4 top-4", right: "right-4 bottom-4" } }

    Later = view "p-1" { a: "p-2 bg-white", b: "p-3" }

    Popover = view "absolute top-full min-w-48 max-h-[80vh] p-1 rounded-xl corner-continuous bg-surface-2 shadow-lg
        inset-shadow-2xs inset-shadow-white/20 open:enter-scale enter-fade"

    Label = text "text-sm font-medium text-primary truncate" { code: "font-mono text-xs" }
}

// The canvas's styling example (apps/canvas/examples, "Code examples/Styling"), as the page shows
// it: the same file the example binary is built from.
mod styling_example {
    include!("../examples/styling.rs");
}

fn cases() -> Vec<(&'static str, Style)> {
    let [example_card, example_card_compact_warning, example_card_title, example_card_body] = styling_example::styles();
    vec![
        ("example_card", example_card),
        ("example_card_compact_warning", example_card_compact_warning),
        ("example_card_title", example_card_title),
        ("example_card_body", example_card_body),
        ("card", Card::new().style()),
        ("card_urgent", Card::new().is_urgent(true).style()),
        ("card_large", Card::new().size(CardSize::Large).style()),
        ("card_none", Card::new().size(None).style()),
        ("big_card", BigCard::new().style()),
        ("big_card_glow_large", BigCard::new().glow(true).size(BigCardSize::Large).is_urgent(true).style()),
        ("button", Button::new().style()),
        ("button_primary", Button::new().variant(ButtonVariant::Primary).style()),
        ("switch", Switch::new().style()),
        ("switch_busy", Switch::new().busy(true).style()),
        ("blob_left", Blob::new().at(BlobAt::Left).style()),
        ("blob_right", Blob::new().at(BlobAt::Right).style()),
        ("later_a_b", Later::new().a(true).b(true).style()),
        ("later_b", Later::new().b(true).style()),
        ("popover", Popover::new().style()),
        ("label", Label::new().style()),
        ("label_code", Label::new().code(true).style()),
    ]
}

#[test]
fn same_style_as_typescript() {
    let cases = cases();
    let Ok(path) = std::env::var("KIT_TS_COMPONENTS") else {
        eprintln!("KIT_TS_COMPONENTS is not set: built {} cases, compared none (run tests/style-conformance/run.sh)", cases.len());
        return;
    };
    let ts: serde_json::Map<String, serde_json::Value> = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let mut bad = Vec::new();
    for (name, rust) in &cases {
        let want = Style::from_json(&ts[*name].to_string()).unwrap();
        if *rust != want {
            bad.push(format!("{name}:\n  ts:   {want:?}\n  rust: {rust:?}"));
        }
    }
    assert!(bad.is_empty(), "{} of {} cases differ:\n{}", bad.len(), cases.len(), bad.join("\n"));
    eprintln!("{} cases, all equal to the TypeScript compiler's", cases.len());
}
