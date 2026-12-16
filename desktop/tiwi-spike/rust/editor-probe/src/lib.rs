//! The file dev/rust_editor_check.py opens in rust-analyzer and in the Tailwind CSS language
//! server. It is edited in memory there (never on disk) to probe completion, hover,
//! go-to-definition and diagnostics around and inside `styled!`.
use tw_style::{Styled, styled};

styled! {
    pub Card = view "p-2 bg-neutral-100 hover:bg-white shadow-md shadow-neutral-200" {
        is_urgent: "shadow-red-200",
        size: { small: "p-3", large: "p-5" },
        defaults: { size: small },
    }

    pub BigCard = Card "rounded-xl" {
        size: { huge: "p-8" },
    }

    pub Title = text "text-sm font-medium text-ink"
}

pub fn card(count: usize) -> tw_style::Style {
    let urgent = count > 3;
    let c = Card::new().is_urgent(urgent).size(CardSize::Large);
    let _big = BigCard::new().size(BigCardSize::Huge);
    c.style()
}
