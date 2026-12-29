//! `tiwi!`: a component declared once with Tailwind classes and typed variants, in the manner of
//! the Tiwi library (the TypeScript side's `tiwi.view\`…\``), resolved when the app is compiled.
//!
//! ```ignore
//! tiwi! {
//!     pub Card = view "p-2 bg-neutral-100 shadow-md shadow-neutral-200" {
//!         is_urgent: "shadow-red-200",
//!         size: { small: "p-3 text-sm", large: "p-5 text-xl" },
//!         defaults: { size: small },
//!     }
//!     pub BigCard = Card "rounded-xl" { size: { huge: "p-8" } }
//! }
//! let c = Card::new().is_urgent(true).size(CardSize::Large); // a Copy value
//! let style: kit_core::style::Style = c.style();
//! ```
//!
//! Generated per component: a `Copy` struct holding the variant choices, an enum per variant
//! group (`CardSize`), a method per variant, `new()` with the defaults, `style()` returning the
//! core's own style (`kit_core::style::Style`), and a `macro_rules!` under the component's name in
//! the macro namespace that lets another `tiwi!` extend it, from any module of the same crate.
//!
//! Each class string is resolved by `kit-style-resolve` the way the TypeScript compiler resolves
//! it (a base string with the classes before it, a variant with all the base), reading Tailwind's
//! theme, our utilities, the design tokens and the app's `tailwind.css` (next to its
//! Cargo.toml) when there is one. `style()` merges the parts in declaration order, as Tiwi does:
//! each level's base, then its variants; the later declaration wins. A class that cannot be drawn
//! exactly, or that the resolver does not know, is a compile error naming the class, on the
//! string that holds it.

use std::cell::OnceCell;

use kit_style_resolve::Resolver;
use proc_macro2::TokenStream;
use quote::{format_ident, quote, quote_spanned};
use syn::parse::{Parse, ParseStream};
use syn::{Attribute, Ident, LitBool, LitInt, LitStr, Token, Visibility, braced, bracketed};

thread_local! {
    static RESOLVER: OnceCell<(Resolver, bool)> = const { OnceCell::new() };
}

fn with_resolver<T>(f: impl FnOnce(&Resolver, bool) -> T) -> T {
    RESOLVER.with(|c| {
        let (r, has_css) = c.get_or_init(|| {
            let path = std::env::var("CARGO_MANIFEST_DIR").ok().map(|d| format!("{d}/tailwind.css"));
            let css = path.and_then(|p| std::fs::read_to_string(p).ok());
            (Resolver::new(css.as_deref()), css.is_some())
        });
        f(r, *has_css)
    })
}

// ------------------------------------------------------------------ syntax

#[derive(Clone)]
enum Entry {
    Bool { name: Ident, classes: LitStr },
    Group { name: Ident, options: Vec<(Ident, LitStr)> },
    Defaults(Vec<(Ident, DefaultValue)>),
}
#[derive(Clone)]
enum DefaultValue {
    Opt(Ident),
    Bool(LitBool),
}

#[derive(Clone)]
struct Level {
    classes: LitStr,
    block: Option<proc_macro2::Group>,
    entries: Vec<Entry>,
}

struct Item {
    attrs: Vec<Attribute>,
    vis: Visibility,
    name: Ident,
    base: Ident,
    level: Level,
}

struct Input {
    chain: Option<(Ident, Vec<Level>)>,
    items: Vec<Item>,
}

/// A variant's or an option's name. A number is refused as the JavaScript side does.
fn parse_name(input: ParseStream) -> syn::Result<Ident> {
    if input.peek(LitInt) {
        let n: LitInt = input.parse()?;
        return Err(syn::Error::new(n.span(), format!("a variant's key is a name, and {n} is a number: write a word for it")));
    }
    input.parse()
}

fn parse_entries(ts: TokenStream) -> syn::Result<Vec<Entry>> {
    struct Entries(Vec<Entry>);
    impl Parse for Entries {
        fn parse(input: ParseStream) -> syn::Result<Self> {
            let mut out = Vec::new();
            while !input.is_empty() {
                let name = parse_name(input)?;
                input.parse::<Token![:]>()?;
                if input.peek(LitStr) {
                    out.push(Entry::Bool { name, classes: input.parse()? });
                } else {
                    let inner;
                    braced!(inner in input);
                    if name == "defaults" {
                        let mut d = Vec::new();
                        while !inner.is_empty() {
                            let k: Ident = inner.parse()?;
                            inner.parse::<Token![:]>()?;
                            let v = if inner.peek(LitBool) { DefaultValue::Bool(inner.parse()?) } else { DefaultValue::Opt(inner.parse()?) };
                            d.push((k, v));
                            if !inner.is_empty() {
                                inner.parse::<Token![,]>()?;
                            }
                        }
                        out.push(Entry::Defaults(d));
                    } else {
                        let mut options = Vec::new();
                        while !inner.is_empty() {
                            let k = parse_name(&inner)?;
                            inner.parse::<Token![:]>()?;
                            options.push((k, inner.parse()?));
                            if !inner.is_empty() {
                                inner.parse::<Token![,]>()?;
                            }
                        }
                        out.push(Entry::Group { name, options });
                    }
                }
                if !input.is_empty() {
                    input.parse::<Token![,]>()?;
                }
            }
            Ok(Entries(out))
        }
    }
    Ok(syn::parse2::<Entries>(ts)?.0)
}

fn parse_level(input: ParseStream) -> syn::Result<Level> {
    let classes: LitStr = input.parse()?;
    let (block, entries) = if input.peek(syn::token::Brace) {
        let g: proc_macro2::Group = input.parse()?;
        let e = parse_entries(g.stream())?;
        (Some(g), e)
    } else {
        (None, Vec::new())
    };
    Ok(Level { classes, block, entries })
}

impl Parse for Input {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let mut chain = None;
        if input.peek(Token![@]) {
            input.parse::<Token![@]>()?;
            let _base: Ident = input.parse()?;
            let c;
            bracketed!(c in input);
            let kind: Ident = c.parse()?;
            let mut levels = Vec::new();
            while !c.is_empty() {
                let l;
                bracketed!(l in c);
                levels.push(parse_level(&l)?);
            }
            chain = Some((kind, levels));
        }
        let mut items = Vec::new();
        while !input.is_empty() {
            let attrs = input.call(Attribute::parse_outer)?;
            let vis: Visibility = input.parse()?;
            let name: Ident = input.parse()?;
            input.parse::<Token![=]>()?;
            let base: Ident = input.parse()?;
            let level = parse_level(input)?;
            if input.peek(Token![;]) {
                input.parse::<Token![;]>()?;
            }
            items.push(Item { attrs, vis, name, base, level });
        }
        Ok(Input { chain, items })
    }
}

// ------------------------------------------------------------------ the macro

#[proc_macro]
pub fn tiwi(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = syn::parse_macro_input!(input as Input);
    let mut out = TokenStream::new();
    // Rebuild when the app's CSS changes.
    if with_resolver(|_, has_css| has_css) {
        out.extend(quote! { const _: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/tailwind.css")); });
    }
    let mut chain = input.chain;
    for item in input.items {
        let is_kind = matches!(item.base.to_string().as_str(), "view" | "text" | "input" | "scroll" | "icon");
        let levels = match chain.take() {
            Some((kind, mut levels)) => {
                levels.push(item.level.clone());
                Some((kind, levels))
            }
            None if is_kind => Some((item.base.clone(), vec![item.level.clone()])),
            None => None,
        };
        match levels {
            Some((kind, levels)) => out.extend(component(&item, &kind, &levels).unwrap_or_else(|e| e.to_compile_error())),
            None => {
                // Extension of another component: hand the item to its callback macro, which
                // calls back into tiwi! with the base's definition.
                let Item { attrs, vis, name, base, level } = &item;
                let (lit, block) = (&level.classes, &level.block);
                out.extend(quote_spanned! {base.span()=> #base! { @ext #(#attrs)* #vis #name = #base #lit #block } });
            }
        }
    }
    out.into()
}

#[derive(Clone)]
enum Cond {
    Always,
    Bool(Ident),
    Opt(Ident, Ident),
}

struct Group {
    name: Ident,
    options: Vec<Ident>,
}

fn pascal(s: &str) -> String {
    s.split('_')
        .filter(|p| !p.is_empty())
        .map(|p| {
            let mut c = p.chars();
            c.next().unwrap().to_uppercase().chain(c).collect::<String>()
        })
        .collect()
}

fn classes(lit: &LitStr) -> Vec<String> {
    lit.value().split_whitespace().map(str::to_string).collect()
}

/// Each variant's classes: one list for a boolean, one for each option of a group.
fn variant_classes(l: &Level) -> Vec<Vec<String>> {
    l.entries
        .iter()
        .flat_map(|e| match e {
            Entry::Bool { classes: c, .. } => vec![classes(c)],
            Entry::Group { options, .. } => options.iter().map(|(_, c)| classes(c)).collect(),
            Entry::Defaults(_) => vec![],
        })
        .collect()
}

fn component(item: &Item, kind: &Ident, levels: &[Level]) -> syn::Result<TokenStream> {
    let name = &item.name;
    let kind_s = kind.to_string();
    if !matches!(kind_s.as_str(), "view" | "text" | "input" | "scroll" | "icon") {
        return Err(syn::Error::new(kind.span(), "expected `view`, `text`, `input`, `scroll`, `icon`, or a component declared with tiwi!"));
    }
    // Variant groups and booleans across the chain (an extension adds options to a group).
    let mut bools: Vec<Ident> = Vec::new();
    let mut groups: Vec<Group> = Vec::new();
    let mut defaults: Vec<(Ident, DefaultValue)> = Vec::new();
    for l in levels {
        for e in &l.entries {
            match e {
                Entry::Bool { name, .. } => {
                    if groups.iter().any(|g| g.name == *name) {
                        return Err(syn::Error::new(name.span(), "already a variant group"));
                    }
                    if !bools.contains(name) {
                        bools.push(name.clone())
                    }
                }
                Entry::Group { name, options } => {
                    if bools.contains(name) {
                        return Err(syn::Error::new(name.span(), "already a boolean variant"));
                    }
                    let g = match groups.iter_mut().position(|g| g.name == *name) {
                        Some(i) => &mut groups[i],
                        None => {
                            groups.push(Group { name: name.clone(), options: vec![] });
                            groups.last_mut().unwrap()
                        }
                    };
                    for (o, _) in options {
                        if !g.options.contains(o) {
                            g.options.push(o.clone())
                        }
                    }
                }
                Entry::Defaults(d) => defaults.extend(d.iter().cloned()),
            }
        }
    }
    // Parts in declaration order: each level's base, then its variants; resolved in the context
    // the TypeScript compiler uses.
    let mut parts: Vec<(Cond, String)> = Vec::new();
    let mut errors: Option<syn::Error> = None;
    let mut fail = |e: syn::Error| match &mut errors {
        Some(x) => x.combine(e),
        None => errors = Some(e),
    };
    with_resolver(|r, _| {
        let mut inherited: Vec<String> = Vec::new();
        let mut refused: Vec<String> = Vec::new(); // class strings with an error of their own
        for l in levels {
            let base = classes(&l.classes);
            let ctx: Vec<String> = inherited.iter().chain(base.iter()).cloned().collect();
            // Every list the base's classes are resolved in: the whole base, and each variant after it.
            let variants = variant_classes(l);
            let with = |v: &[String]| -> Vec<String> { ctx.iter().chain(v).cloned().collect() };
            let all: Vec<Vec<String>> = std::iter::once(with(&[])).chain(variants.iter().map(|v| with(v))).collect();
            let all_refs: Vec<Vec<&str>> = all.iter().map(|l| l.iter().map(String::as_str).collect()).collect();
            let mut part = |cond: Cond, lit: &LitStr, ctx: &[String], lists: &[Vec<&str>]| {
                let cls = classes(lit);
                if cls.is_empty() {
                    return;
                }
                let refs: Vec<&str> = cls.iter().map(String::as_str).collect();
                let ctx_refs: Vec<&str> = ctx.iter().map(String::as_str).collect();
                let (style, issues) = r.resolve_in_context(&ctx_refs, &refs, lists);
                if !issues.is_empty() { refused.push(lit.value()) }
                for i in &issues {
                    let at = lit.value().find(&i.cls).map(|p| format!(" (character {} of the string)", p + 1)).unwrap_or_default();
                    fail(syn::Error::new(lit.span(), format!("`{}`: {}{at}", i.cls, i.message)));
                }
                let json = style.to_string();
                if let Err(e) = kit_core::style::Style::from_json(&json) {
                    fail(syn::Error::new(lit.span(), format!("the resolved style is not one the core reads: {e}")));
                }
                parts.push((cond, json));
            };
            part(Cond::Always, &l.classes, &inherited, &all_refs);
            for e in &l.entries {
                match e {
                    Entry::Bool { name, classes } => part(Cond::Bool(name.clone()), classes, &ctx, &[]),
                    Entry::Group { name, options } => {
                        for (o, c) in options {
                            part(Cond::Opt(name.clone(), o.clone()), c, &ctx, &[])
                        }
                    }
                    Entry::Defaults(_) => {}
                }
            }
            inherited = ctx;
        }
        // Two variants that can both be on, of this level or of one it extends, each with a part of
        // one value. Two options of one group are never on together.
        let mut base: Vec<String> = Vec::new();
        let mut declared: Vec<(&Ident, &LitStr, Vec<String>)> = Vec::new();
        let mut theirs = 0; // those of the components this one extends, which are merged first
        for l in levels {
            theirs = declared.len();
            base.extend(classes(&l.classes));
            for e in &l.entries {
                match e {
                    Entry::Bool { name, classes: c } => declared.push((name, c, classes(c))),
                    Entry::Group { name, options } => declared.extend(options.iter().map(|(_, c)| (name, c, classes(c)))),
                    Entry::Defaults(_) => {}
                }
            }
        }
        let base: Vec<&str> = base.iter().map(String::as_str).collect();
        // One with an error of its own is not looked at again beside the others.
        let theirs = declared[..theirs].iter().filter(|(_, lit, _)| !refused.contains(&lit.value())).count();
        declared.retain(|(_, lit, _)| !refused.contains(&lit.value()));
        for (i, (group, lit, b)) in declared.iter().enumerate().skip(theirs) {
            let b: Vec<&str> = b.iter().map(String::as_str).collect();
            for (_, _, a) in declared[..i].iter().filter(|(g, ..)| *g != *group) {
                let a: Vec<&str> = a.iter().map(String::as_str).collect();
                if let Some(lost) = r.lost_between(&base, &a, &b) {
                    fail(syn::Error::new(lit.span(), format!("`{}`: {}", lost.cls, lost.message)));
                }
            }
        }
    });
    // A class error does not stop the items from being generated: use sites keep type-checking
    // and completing, and only the bad string is marked.
    let class_errors = errors.map(|e| e.to_compile_error());

    let this = quote!(self);
    let n_parts = parts.len();
    let jsons = parts.iter().map(|(_, j)| j);
    let merges = parts.iter().enumerate().map(|(i, (cond, _))| {
        let m = quote!(s.merge(&parts[#i]););
        match cond {
            Cond::Always => m,
            Cond::Bool(n) => quote!(if #this.#n { #m }),
            Cond::Opt(g, o) => {
                let ty = format_ident!("{}{}", name, pascal(&g.to_string()));
                let v = format_ident!("{}", pascal(&o.to_string()), span = o.span());
                quote!(if #this.#g == ::core::option::Option::Some(#ty::#v) { #m })
            }
        }
    });

    let vis = &item.vis;
    let attrs = &item.attrs;
    let enums = groups.iter().map(|g| {
        let ty = format_ident!("{}{}", name, pascal(&g.name.to_string()), span = g.name.span());
        let vars = g.options.iter().map(|o| format_ident!("{}", pascal(&o.to_string()), span = o.span()));
        let doc = format!("The `{}` variants of [`{}`].", g.name, name);
        quote! { #[doc = #doc] #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)] #vis enum #ty { #(#vars),* } }
    });
    let fields = bools.iter().map(|b| quote!(#b: bool)).chain(groups.iter().map(|g| {
        let ty = format_ident!("{}{}", name, pascal(&g.name.to_string()));
        let n = &g.name;
        quote!(#n: ::core::option::Option<#ty>)
    }));
    for (k, _) in &defaults {
        if !bools.contains(k) && !groups.iter().any(|g| g.name == *k) {
            return Err(syn::Error::new(k.span(), format!("`{k}` is not a variant of `{name}`")));
        }
    }
    let mut inits = Vec::new();
    for b in &bools {
        let v = defaults
            .iter()
            .rev()
            .find(|(k, _)| k == b)
            .map(|(_, v)| match v {
                DefaultValue::Bool(l) => Ok(quote!(#l)),
                DefaultValue::Opt(o) => Err(syn::Error::new(o.span(), "a boolean variant's default is `true` or `false`")),
            })
            .transpose()?
            .unwrap_or(quote!(false));
        inits.push(quote!(#b: #v));
    }
    for g in &groups {
        let ty = format_ident!("{}{}", name, pascal(&g.name.to_string()));
        let n = &g.name;
        let v = match defaults.iter().rev().find(|(k, _)| *k == g.name) {
            None => quote!(::core::option::Option::None),
            Some((_, DefaultValue::Opt(o))) => {
                if !g.options.contains(o) {
                    return Err(syn::Error::new(o.span(), format!("`{o}` is not an option of `{n}`")));
                }
                let v = format_ident!("{}", pascal(&o.to_string()), span = o.span());
                quote!(::core::option::Option::Some(#ty::#v))
            }
            Some((_, DefaultValue::Bool(l))) => return Err(syn::Error::new(l.span(), "a group's default is one of its options")),
        };
        inits.push(quote!(#n: #v));
    }
    let methods = bools
        .iter()
        .map(|b| {
            let doc = format!("Turns the `{b}` variant on or off.");
            quote! { #[doc = #doc] #[must_use] pub const fn #b(mut self, on: bool) -> Self { self.#b = on; self } }
        })
        .chain(groups.iter().map(|g| {
            let ty = format_ident!("{}{}", name, pascal(&g.name.to_string()));
            let n = &g.name;
            let doc = format!("Chooses the `{n}` variant; `None` turns it off (Tiwi's `null`).");
            quote! { #[doc = #doc] #[must_use] pub fn #n(mut self, v: impl ::core::convert::Into<::core::option::Option<#ty>>) -> Self { self.#n = v.into(); self } }
        }));
    // The callback for extension.
    let cb = format_ident!("__tiwi_{}", name);
    let lv = levels.iter().map(|l| {
        let (c, b) = (&l.classes, &l.block);
        quote!([#c #b])
    });
    let use_vis = match &item.vis {
        Visibility::Inherited => quote!(),
        _ => quote!(pub(crate)),
    };
    let new_doc = format!("A `{kind_s}` styled with its classes; variants at their defaults.");
    Ok(quote! {
        #class_errors
        #(#enums)*
        #(#attrs)*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        #vis struct #name { #(#fields),* }
        impl #name {
            /// The element this component draws.
            pub const ELEMENT: &'static str = #kind_s;
            #[doc = #new_doc]
            pub const fn new() -> Self { Self { #(#inits),* } }
            #(#methods)*
            /// The style for the variants chosen: the parts merged in declaration order.
            pub fn style(&self) -> ::kit_core::style::Style {
                static PARTS: ::std::sync::LazyLock<[::kit_core::style::Style; #n_parts]> = ::std::sync::LazyLock::new(|| {
                    [#(::kit_core::style::Style::from_json(#jsons).expect("checked when compiled")),*]
                });
                let parts = &*PARTS;
                #[allow(unused_mut)]
                let mut s = ::kit_core::style::Style::default();
                #(#merges)*
                s
            }
        }
        impl ::core::default::Default for #name { fn default() -> Self { Self::new() } }
        #[doc(hidden)]
        #[allow(unused_macros)]
        macro_rules! #cb {
            (@ext $($t:tt)*) => { ::kit_macros::tiwi! { @base [#kind #(#lv)*] $($t)* } };
        }
        #[allow(unused_imports)]
        #use_vis use #cb as #name;
    })
}
