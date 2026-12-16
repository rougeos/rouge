//! Tiwi's rules, checked on the Rust form: later declaration wins, defaults, turning a variant
//! off (`None`, Tiwi's `null`), extension, cross-class variables in context, dark colours.
//! Ported from the cases of Tiwi's own test file (src/__tests__/tiwi.test.tsx) that apply.
use tw_style::{Col, Len, Style, Styled, styled};

styled! {
    pub Header = view "p-1 bg-amber-200" {
        is_disabled: "bg-amber-300",
    }

    pub Button = view "p-1 rounded" {
        size: { small: "p-2", large: "p-4" },
        intent: { primary: "bg-blue-500", critical: "bg-red-500" },
        is_disabled: "opacity-50",
        defaults: { size: small, intent: primary },
    }

    /// Two variants setting the same property: the later declared wins, whatever the call order.
    pub Density = view "p-2" {
        size: { large: "p-4" },
        density: { comfortable: "p-6" },
    }

    pub Card = view "p-2 bg-neutral-100 hover:bg-white shadow-md shadow-neutral-200" {
        is_urgent: "shadow-red-200",
        size: { small: "p-3", large: "p-5" },
        defaults: { size: small },
    }

    pub BigCard = Card "p-8 rounded-xl" {
        size: { huge: "p-12" },
    }

    pub Themed = view "bg-white dark:bg-neutral-900 border border-neutral-200" {
        is_on: "bg-sky-100 dark:bg-sky-900",
    }

    pub Label = text "text-sm font-medium text-neutral-900" {
        tone: { muted: "text-neutral-500" },
    }
}

fn px(s: &Style) -> (Option<f32>, Option<f32>) {
    (s.pt, s.pl)
}

#[test]
fn base_and_boolean_variant() {
    assert_eq!(Header::new().style().fill, Some(Col::Rgba(0xfee685ff)));
    assert_eq!(Header::new().is_disabled(true).style().fill, Some(Col::Rgba(0xffd230ff)));
    assert_eq!(px(&Header::new().style()), (Some(4.0), Some(4.0)));
}

#[test]
fn defaults_and_none() {
    let b = Button::new().style();
    assert_eq!(b.pt, Some(8.0)); // size: small by default
    assert!(b.fill.is_some()); // intent: primary by default
    let off = Button::new().size(None).intent(None).style();
    assert_eq!(off.pt, Some(4.0));
    assert_eq!(off.fill, None);
    assert_eq!(Button::new().size(ButtonSize::Large).style().pt, Some(16.0));
    assert_eq!(Button::new().is_disabled(true).style().opacity, Some(0.5));
}

#[test]
fn later_declaration_wins() {
    let a = Density::new().size(DensitySize::Large).density(DensityDensity::Comfortable).style();
    let b = Density::new().density(DensityDensity::Comfortable).size(DensitySize::Large).style();
    assert_eq!(a.pt, Some(24.0));
    assert_eq!(a, b);
}

#[test]
fn cross_class_variables_in_context() {
    // The variant's `shadow-red-200` recolours the base's `shadow-md`.
    let plain = Card::new().style();
    let urgent = Card::new().is_urgent(true).style();
    assert_eq!(plain.shadow, Some((4.0, 6.0, Col::Rgba(0xe5e5e5ff))));
    assert_eq!(urgent.shadow, Some((4.0, 6.0, Col::Rgba(0xffc9c9ff))));
    assert_eq!(plain.hover.fill, Some(Col::Rgba(0xffffffff)));
}

#[test]
fn extension() {
    // Base classes, then the base's variants, then the extension's classes, then its variants.
    let s = BigCard::new().style();
    assert_eq!(s.pt, Some(32.0)); // p-8 comes after the default size's p-3
    assert_eq!(s.radius, Some(12.0));
    assert_eq!(BigCard::new().size(BigCardSize::Huge).style().pt, Some(48.0));
    assert_eq!(BigCard::new().is_urgent(true).style().shadow.unwrap().2, Col::Rgba(0xffc9c9ff));
}

#[test]
fn dark_colours_are_pairs() {
    let s = Themed::new().style();
    assert_eq!(s.fill, Some(Col::Pair(0xffffffff, 0x171717ff)));
    let on = Themed::new().is_on(true).style();
    assert_eq!(on.fill.unwrap().rgba(false), 0xdff2feff);
    assert_eq!(on.bw, Some(1.0));
}

#[test]
fn text_component() {
    let s = Label::new().style();
    assert_eq!((s.size, s.weight), (Some(14.0), Some(500.0)));
    assert_eq!(Label::new().tone(LabelTone::Muted).style().color, Some(Col::Rgba(0x737373ff)));
    assert_eq!(<Label as Styled>::KIND, tw_style::Kind::Text);
    let _ = Len::Full;
}
