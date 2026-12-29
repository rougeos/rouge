// An option whose key is a number, which is no name.
use kit_macros::tiwi;

tiwi! {
    Card = view "p-2" { columns: { 2: "p-3" } }
}

fn main() {}
