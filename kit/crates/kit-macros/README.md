`tiwi!`: components declared once with Tailwind classes and typed variants, the Rust form of
`@rouge-kit/style`'s `tiwi.view\`…\`` (decision D65). The elements are those of the TypeScript
side: `view`, `text`, `input`, `scroll` and `icon`.

```rust
tiwi! {
    pub Card = view "p-2 bg-neutral-100 shadow-md shadow-neutral-200" {
        is_urgent: "shadow-red-200",
        size: { small: "p-3 text-sm", large: "p-5 text-xl" },
        defaults: { size: small },
    }
    pub BigCard = Card "rounded-xl" { size: { huge: "p-8" } }
}
let style: kit_core::style::Style = Card::new().is_urgent(true).size(CardSize::Large).style();
```

Each component is a `Copy` struct of its variant choices with a method per variant, an enum per
group, `new()` at the defaults (`defaults: { ... }`, the Rust form of Tiwi's `$defaultVariants`) and
`style()`, the core's own style type (a `Clone` value). Classes
are resolved when the app is compiled by `kit-style-resolve`, in the same context and order as the
TypeScript compiler; a class that cannot be drawn exactly, or a wrong variant, is a compile error.
A component can be extended from any module of the same crate. The app's `tailwind.css`, next to
its `Cargo.toml`, adds its own tokens.

Tests: `tests/tiwi.rs` (behaviour), `tests/compile_fail.rs` (errors, with trybuild), and
`tests/ts_equality.rs` (the same components as `tests/style-conformance/components.tsx` give the
same style; run by `tests/style-conformance/run.sh`).
