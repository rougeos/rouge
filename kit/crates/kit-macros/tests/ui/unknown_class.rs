// A class Tailwind does not have.
use kit_macros::tiwi;

tiwi! {
    Card = view "p-2 bg-nope-500" { tall: "h-sky" }
}

fn main() {
    let _ = Card::new().style();
}
