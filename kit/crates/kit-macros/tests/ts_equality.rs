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
    BigCard = Card "rounded-xl corner-continuous" { glow: "ring-4 ring-red-300" }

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

    BarPill = view "rounded-full corner-continuous corner-smoothing-bar-pill bg-black overflow-hidden"

    // A part of what the base draws, in a variant (T700, T679, T614).
    Bar = view "bg-linear-to-r from-violet-500 via-sky-500 to-pink-500" { at: { from: "from-10%", via: "dark:via-45%", to: "to-90%" } }

    // The standard entrance and exit by name (T1596): there from the start it only leaves, later it does both.
    Notice = view "p-3 rounded-xl" {
        motion: { leaves: "exit-standard-blur", both: "enter-standard-blur exit-standard-blur" },
        plain: "enter-standard exit-standard",
    }

    Marked = view "focus:ring-2 ring-sky-500 transition" { wrong: "ring-red-500 dark:ring-red-300 spring-bouncy" }
}

// The code examples' Style sections (apps/canvas/examples): every example's tiwi! blocks, as its
// Rust column shows them, and Row and Column as the library declares them. Generated from the
// example files by apps/canvas/examples/styles.mjs; the unit test fails when it is not current.
#[path = "generated/examples.rs"]
mod examples;

fn cases() -> Vec<(String, Style)> {
    let mine: Vec<(&'static str, Style)> = vec![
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
        ("bar_pill", BarPill::new().style()),
        ("bar_from", Bar::new().at(BarAt::From).style()),
        ("bar_via", Bar::new().at(BarAt::Via).style()),
        ("bar_to", Bar::new().at(BarAt::To).style()),
        ("notice_leaves", Notice::new().motion(NoticeMotion::Leaves).style()),
        ("notice_both", Notice::new().motion(NoticeMotion::Both).style()),
        ("notice_plain", Notice::new().plain(true).style()),
        ("marked", Marked::new().style()),
        ("marked_wrong", Marked::new().wrong(true).style()),
    ];
    mine.into_iter().map(|(k, s)| (k.to_string(), s)).chain(examples::cases()).collect()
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
        let Some(want) = ts.get(name.as_str()) else {
            bad.push(format!("{name}: no such case in the TypeScript"));
            continue;
        };
        let want = Style::from_json(&want.to_string()).unwrap();
        if *rust != want {
            bad.push(format!("{name}:\n  ts:   {want:?}\n  rust: {rust:?}"));
        }
    }
    for name in ts.keys() {
        if !cases.iter().any(|(k, _)| k == name) {
            bad.push(format!("{name}: no such case in the Rust"));
        }
    }
    assert!(bad.is_empty(), "{} of {} cases differ:\n{}", bad.len(), cases.len(), bad.join("\n"));
    eprintln!("{} cases, all equal to the TypeScript compiler's", cases.len());
}
