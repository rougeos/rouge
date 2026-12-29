// Two variants of a component that can both be on, each with a part of one value: only one would be
// drawn (T1908, T2348).
use kit_macros::tiwi;

tiwi! {
    Timed = view "transition" { long: "duration-[400ms]", strong: "ease-[cubic-bezier(0.8,-0.001,0.2,1)]" }
    Placed = view "absolute" { inset: "left-2", low: "top-2" }
    // Two options of one group are never on together, and the base's parts are the variant's too.
    Free = view "transition duration-300" { curve: { soft: "ease-in-out", hard: "ease-out" } }
}

fn main() {}
