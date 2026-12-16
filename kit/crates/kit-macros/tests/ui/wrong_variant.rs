// Variants that do not exist: a method, an option, and a default.
use kit_macros::tiwi;

tiwi! {
    Card = view "p-2" {
        size: { small: "p-3", large: "p-5" },
    }
    Other = view "p-2" { size: { small: "p-3" }, defaults: { size: huge } }
}

fn main() {
    let _ = Card::new().urgent(true);
    let _ = Card::new().size(CardSize::Huge);
    let _ = Card::new().size("small");
}
