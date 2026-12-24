//! `tiwi!` itself: the generated items, defaults, variant order, extension across modules, and
//! that a component's style is the core's own style type.

use kit_core::style::{Length, Style};
use kit_macros::tiwi;

mod base {
    use kit_macros::tiwi;
    tiwi! {
        /// A card.
        pub Card = view "p-2 bg-neutral-100 shadow-md shadow-neutral-200" {
            is_urgent: "shadow-red-200",
            size: { small: "p-3 text-sm", large: "p-5 text-xl" },
            defaults: { size: small },
        }
    }
}

// Extension from another module: the base's callback macro is imported with the struct.
use base::{Card, CardSize};
tiwi! {
    pub BigCard = Card "rounded-xl" { size: { huge: "p-8" } }
}

tiwi! {
    Order = view "p-1" { first: "p-2", second: "p-3", defaults: { second: true } }
    Field = input "h-9 px-3 rounded-lg w-[50vw] invalid:border-red-500 disabled:opacity-40"
    // An icon, as `tiwi.icon` in TypeScript: its box is its width, its color the text color.
    Glyph = icon "size-4 text-neutral-500" { strong: "text-neutral-900" }
}

fn resolved(classes: &str) -> Style {
    let r = kit_style_resolve::Resolver::new(None);
    let list: Vec<&str> = classes.split_whitespace().collect();
    let (v, issues) = r.resolve(&list);
    assert!(issues.is_empty(), "{issues:?}");
    Style::from_json(&v.to_string()).unwrap()
}

#[test]
fn defaults_and_methods() {
    let c = Card::new();
    assert_eq!(c, Card::default());
    // The size default applies: p-3 over p-2.
    assert_eq!(c.style().pt, Some(12.0));
    assert_eq!(c.style().size, Some(14.0));
    // `None` turns the group off (Tiwi's null).
    assert_eq!(c.size(None).style().pt, Some(8.0));
    assert_eq!(c.size(CardSize::Large).style().pt, Some(20.0));
    // The component is a plain Copy value.
    let d = c;
    assert_eq!(c, d);
    assert_eq!(Card::ELEMENT, "view");
    assert_eq!(Field::ELEMENT, "input");
}

#[test]
fn an_icon_is_declared_as_in_typescript() {
    assert_eq!(Glyph::ELEMENT, "icon");
    assert_eq!(Glyph::new().style(), resolved("size-4 text-neutral-500"));
    assert_eq!(Glyph::new().strong(true).style(), resolved("size-4 text-neutral-500 text-neutral-900"));
}

#[test]
fn a_variant_is_resolved_with_the_base() {
    // shadow-red-200 alone draws nothing; with the base's shadow-md it recolours the shadow.
    let urgent = Card::new().is_urgent(true).style();
    let plain = Card::new().style();
    let col = |s: &Style| s.shadow.as_ref().unwrap()[0].color;
    assert_ne!(col(&urgent), col(&plain));
    // shadow-md's two light layers and three dark ones (each transparent in the other appearance, T142).
    assert_eq!(urgent.shadow.as_ref().unwrap().len(), 5, "every layer of shadow-md");
    assert_eq!(urgent.shadow, resolved("shadow-md shadow-red-200").shadow);
}

tiwi! {
    Bar = view "bg-linear-to-r from-violet-500 via-sky-500 to-pink-500" { at: { from: "from-10%", via: "dark:via-45%", to: "to-90%" } }
    Marked = view "focus:ring-2 ring-sky-500" { wrong: "ring-red-500 dark:ring-red-300" }
    Outlined = view "ring-sky-500" { on: "ring-2" }
    Moving = view "transition duration-300" { sprung: "spring-bouncy" }
    Sprung = view "spring-bouncy" { moving: "transition", still: "transition-none" }
}

/// What classes make together, written in the base and in a variant (T700, T679, T614).
#[test]
fn a_variant_says_a_part_of_what_the_base_draws() {
    let bar = "bg-linear-to-r from-violet-500 via-sky-500 to-pink-500";
    for (at, cls) in [(BarAt::From, "from-10%"), (BarAt::Via, "dark:via-45%"), (BarAt::To, "to-90%")] {
        assert_eq!(Bar::new().at(at).style(), resolved(&format!("{bar} {cls}")), "{cls}");
    }
    assert_eq!(Marked::new().wrong(true).style(), resolved("focus:ring-2 ring-red-500 dark:ring-red-300"));
    // A color of the base that only a variant draws does something: it compiles.
    assert_eq!(Outlined::new().on(true).style(), resolved("ring-2 ring-sky-500"));
    assert_eq!(Moving::new().sprung(true).style(), resolved("spring-bouncy"));
    assert_eq!(Sprung::new().moving(true).style(), resolved("spring-bouncy"));
    assert_eq!(Sprung::new().still(true).style(), resolved("transition-none"));
}

#[test]
fn later_declared_variant_wins() {
    // `second` is on by default; with both on, the later declaration (p-3) wins.
    assert_eq!(Order::new().style().pt, Some(12.0));
    assert_eq!(Order::new().first(true).style().pt, Some(12.0));
    assert_eq!(Order::new().second(false).first(true).style().pt, Some(8.0));
    assert_eq!(Order::new().second(false).style().pt, Some(4.0));
}

#[test]
fn extension_adds_options_and_classes() {
    let b = BigCard::new();
    assert_eq!(b.style().radius, Some(12.0));
    assert_eq!(b.style().pt, Some(12.0), "the base's default size");
    assert_eq!(b.size(BigCardSize::Huge).style().pt, Some(32.0));
    assert_eq!(b.is_urgent(true).style().shadow, Card::new().is_urgent(true).style().shadow);
}

#[test]
fn states_and_window_lengths() {
    let s = Field::new().style();
    assert_eq!(s.w, Some(Length::Window { width: 0.5, height: 0.0, points: 0.0 }));
    assert!(s.invalid.is_some() && s.disabled.is_some());
    assert_eq!(s, resolved("h-9 px-3 rounded-lg w-[50vw] invalid:border-red-500 disabled:opacity-40"));
}

tiwi! {
    Tab = view "open:selected:bg-blue-500 bg-white open:bg-red-500 selected:bg-green-500 highlighted:bg-black" { quiet: "selected:bg-neutral-100" }
}

/// From the class to what is drawn, for an element in both states: the pair wins over either
/// alone, though it is written first, and though a variant says one of them again; a later state
/// wins over the pair (T971).
#[test]
fn two_component_states_draw_when_both_hold() {
    use kit_core::style::{Env, States};
    let env = Env { dark: false, inactive: false, translucent: false, material_filled: false, width: 800.0, height: 600.0 };
    let fill = |t: Tab, open, selected, highlighted| t.style().resolve(&env, States { open, selected, highlighted, ..States::default() }).fill;
    let color = |cls| resolved(cls).fill;
    assert_eq!(fill(Tab::new(), false, false, false), color("bg-white"));
    assert_eq!(fill(Tab::new(), true, false, false), color("bg-red-500"));
    assert_eq!(fill(Tab::new(), false, true, false), color("bg-green-500"));
    assert_eq!(fill(Tab::new(), true, true, false), color("bg-blue-500"));
    assert_eq!(fill(Tab::new().quiet(true), false, true, false), color("bg-neutral-100"));
    assert_eq!(fill(Tab::new().quiet(true), true, true, false), color("bg-blue-500"));
    assert_eq!(fill(Tab::new(), true, true, true), color("bg-black"));
}
