// The canvas's styling example in Rust (kit/apps/canvas/examples, "Code examples/Styling"): the
// same Style section as `apps/canvas/examples/tsx/cards.tsx`, declared with `tiwi!`. The page
// shows the part between the markers. `cargo test -p kit-macros` builds it, and
// `tests/ts_equality.rs` checks that each of its styles equals the TypeScript one (through
// `tests/generated/examples.rs`, which `apps/canvas/examples/styles.mjs` copies from here).

// example:start
use kit_core::style::Style;
use kit_macros::tiwi;

mod layout {
    use kit_macros::tiwi;

    // Stands in for the library's Row: kit's components do not exist in Rust yet.
    tiwi! {
        pub Row = view "flex flex-row min-w-0" {
            align: { start: "items-start", center: "items-center", end: "items-end", baseline: "items-baseline", stretch: "items-stretch" },
            defaults: { align: center },
        }
        pub Column = view "flex flex-col min-w-0" {
            align: { start: "items-start", center: "items-center", end: "items-end", stretch: "items-stretch" },
            defaults: { align: stretch },
        }
    }
}
use layout::{Column, Row};

//
// Style.
//

tiwi! {
    Layout = Row "
        items-start
        gap-4
    "

    // A card: our tokens for the surface, the line and the ink; a size group and a boolean
    // variant; in dark, a raised surface and a stronger line instead of the shadow.
    Card = Column "
        gap-1
        w-60
        rounded-xl
        corner-continuous
        bg-surface-1
        border
        border-line-1
        shadow-sm

        dark:bg-surface-2
        dark:border-line-2
        dark:shadow-none
    " {
        size: {
            regular: "p-4",
            compact: "p-2.5",
        },
        warning: "
            bg-notice-fill
            border-notice-line
            dark:bg-notice-fill
            dark:border-notice-line
        ",
        defaults: { size: regular },
    }

    CardTitle = text "
        text-sm
        font-semibold
        text-primary
    "

    CardBody = text "
        text-xs
        text-secondary
        whitespace-normal
    " {
        warning: "text-notice-text",
    }
}

//
// What exists today.
//

// Each element's style, as the core's style value. There are no elements to give it to yet: no
// `view`, no children and no text content in Rust.
pub fn styles() -> [Style; 6] {
    [
        Layout::new().style(),
        Card::new().style(),
        Card::new().size(CardSize::Compact).warning(true).style(),
        CardTitle::new().style(),
        CardBody::new().style(),
        CardBody::new().warning(true).style(),
    ]
}
// example:end

#[allow(dead_code)]
fn main() {
    for s in styles() {
        println!("{s:?}");
    }
}
