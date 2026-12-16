// cargo +nightly rustc -p editor-probe -- -Zunpretty=expanded: what styled! generates for Card (rust/editor-probe/src/lib.rs).
#[doc = "The `size` variants of [`Card`]."]
pub enum CardSize { Small, Large, }
#[automatically_derived]
#[doc(hidden)]
unsafe impl ::core::clone::TrivialClone for CardSize { }
#[automatically_derived]
impl ::core::clone::Clone for CardSize {
    #[inline]
    #[rustc_trivial_field_reads]
    fn clone(&self) -> Self { *self }
}
#[automatically_derived]
impl ::core::marker::Copy for CardSize { }
#[automatically_derived]
impl ::core::fmt::Debug for CardSize {
    #[inline]
    #[rustc_trivial_field_reads]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        ::core::fmt::Formatter::write_str(f,
            match self {
                CardSize::Small => "Small",
                CardSize::Large => "Large",
            })
    }
}
#[automatically_derived]
impl ::core::marker::StructuralPartialEq for CardSize { }
#[automatically_derived]
impl ::core::cmp::PartialEq for CardSize {
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        ::core::intrinsics::discriminant_value(self) ==
            ::core::intrinsics::discriminant_value(other)
    }
}
#[automatically_derived]
impl ::core::cmp::Eq for CardSize { }
#[automatically_derived]
impl ::core::hash::Hash for CardSize {
    #[inline]
    fn hash<__H: ::core::hash::Hasher>(&self, state: &mut __H) {
        ::core::hash::Hash::hash(&::core::intrinsics::discriminant_value(self),
            state)
    }
}
pub struct Card {
    is_urgent: bool,
    size: ::core::option::Option<CardSize>,
}
#[automatically_derived]
#[doc(hidden)]
unsafe impl ::core::clone::TrivialClone for Card { }
#[automatically_derived]
impl ::core::clone::Clone for Card {
    #[inline]
    #[rustc_trivial_field_reads]
    fn clone(&self) -> Self {
        let _: ::core::clone::AssertParamIsClone<bool>;
        let _:
                ::core::clone::AssertParamIsClone<::core::option::Option<CardSize>>;
        *self
    }
}
#[automatically_derived]
impl ::core::marker::Copy for Card { }
#[automatically_derived]
impl ::core::fmt::Debug for Card {
    #[inline]
    #[rustc_trivial_field_reads]
    fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
        ::core::fmt::Formatter::debug_struct_field2_finish(f,
            "Card is_urgent size", &self.is_urgent, &&self.size)
    }
}
#[automatically_derived]
impl ::core::marker::StructuralPartialEq for Card { }
#[automatically_derived]
impl ::core::cmp::PartialEq for Card {
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        self.is_urgent == other.is_urgent && self.size == other.size
    }
}
impl Card {
    #[doc = "A `view` styled with its classes; variants at their defaults."]
    pub const fn new() -> Self {
        Self { is_urgent: false, size: Some(CardSize::Small) }
    }
    #[doc = "Turns the `is_urgent` variant on or off."]
    #[must_use]
    pub const fn is_urgent(mut self, on: bool) -> Self {
        self.is_urgent = on;
        self
    }
    #[doc =
    "Chooses the `size` variant; `None` turns it off (Tiwi's `null`)."]
    #[must_use]
    pub fn size(mut self,
        v: impl ::core::convert::Into<::core::option::Option<CardSize>>)
        -> Self {
        self.size = v.into();
        self
    }
}
impl ::core::default::Default for Card {
    fn default() -> Self { Self::new() }
}
impl ::tw_style::Styled for Card {
    const KIND: ::tw_style::Kind = ::tw_style::Kind::View;
    #[inline]
    fn style(&self) -> ::tw_style::Style {
        use ::tw_style::*;
        #[allow(unused_mut)]
        let mut s = Style::NONE;
        s.fill = Some(Col::Rgba(4126537215u32));
        s.hover.fill = Some(Col::Rgba(4294967295u32));
        s.pb = Some(8f32);
        s.pl = Some(8f32);
        s.pr = Some(8f32);
        s.pt = Some(8f32);
        s.shadow = Some((4f32, 6f32, Col::Rgba(3857049087u32)));
        if self.is_urgent {
            s.shadow = Some((4f32, 6f32, Col::Rgba(4291414527u32)));
        }
        if self.size == Some(CardSize::Small) {
            s.pb = Some(12f32);
            s.pl = Some(12f32);
            s.pr = Some(12f32);
            s.pt = Some(12f32);
        }
        if self.size == Some(CardSize::Large) {
            s.pb = Some(20f32);
            s.pl = Some(20f32);
            s.pr = Some(20f32);
            s.pt = Some(20f32);
        }
        s
    }
}
impl ::tw_style::ViewKind for Card {}
#[doc(hidden)]
#[allow(unused_macros)]
macro_rules! __styled_Card {
    (@ ext $ ($t : tt) *) =>
    {
        :: tw_style :: styled!
        {
            @ base
            [view
            ["p-2 bg-neutral-100 hover:bg-white shadow-md shadow-neutral-200"
            {
                is_urgent: "shadow-red-200", size:
                { small: "p-3", large: "p-5" }, defaults: { size: small },
            }]] $ ($t) *
        }
    };
}
#[allow(unused_imports)]
pub(crate) use __styled_Card as Card;
