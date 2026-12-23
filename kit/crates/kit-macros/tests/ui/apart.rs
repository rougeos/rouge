// Classes that make one thing together, written in two variants of a component: the variants are
// resolved apart and laid over each other when the program runs, so neither could reach the other.
use kit_macros::tiwi;

tiwi! {
    Low = view "p-2" { low: "from-10%", lit: "bg-linear-to-b from-red-500 via-green-500 to-blue-500" }
    Mid = view "p-2" { mid: "via-45%", lit: "bg-linear-to-b from-red-500 via-green-500 to-blue-500" }
    High = view "p-2" { high: "to-90%", lit: "bg-linear-to-b from-red-500 via-green-500 to-blue-500" }
    Ringed = view "p-2 dark:ring-red-500"
}

fn main() {}
