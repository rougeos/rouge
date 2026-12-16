// Classes Tailwind has that we cannot draw exactly: errors, never approximations.
use kit_macros::tiwi;

tiwi! {
    Card = view "p-2 cursor-pointer focus-within:ring-2 transition ease-in" {
        urgent: "shadow-red-200",
    }
}

fn main() {
    let _ = Card::new().style();
}
