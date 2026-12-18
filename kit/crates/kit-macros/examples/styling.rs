// The canvas's styling example in Rust (kit/apps/canvas/examples, "Code examples/Styling"): the
// same components as `apps/canvas/examples/tsx/styling.tsx`, declared with `tiwi!`. The page
// shows the part between the markers; `cargo test -p kit-macros` builds it, and
// `tests/ts_equality.rs` checks that each style equals the TypeScript one.

// example:start
use kit_macros::tiwi;

// A card: our tokens for the surface, the line and the ink; a size group and a boolean variant;
// in dark, a raised surface and a stronger line instead of the shadow.
tiwi! {
    pub Card = view "flex flex-col gap-1 w-60 rounded-xl corner-continuous bg-surface-1 border border-line-1 shadow-sm
        dark:bg-surface-2 dark:border-line-2 dark:shadow-none" {
        size: { regular: "p-4", compact: "p-2.5" },
        warning: "bg-notice-fill border-notice-line dark:bg-notice-fill dark:border-notice-line",
        defaults: { size: regular },
    }
    pub CardTitle = text "text-sm font-semibold text-primary"
    pub CardBody = text "text-xs text-secondary whitespace-normal"
}

// What exists today: each component's style, as the core's style value. There are no elements
// to give it to yet (no `view`, no children, no text content in Rust).
pub fn styles() -> [kit_core::style::Style; 4] {
    [
        Card::new().style(),
        Card::new().size(CardSize::Compact).warning(true).style(),
        CardTitle::new().style(),
        CardBody::new().style(),
    ]
}
// example:end

#[allow(dead_code)]
fn main() {
    for s in styles() {
        println!("{s:?}");
    }
}
