//! `styled!`: a component declared once with Tailwind classes and typed variants, in the manner
//! of the Tiwi library, resolved when the app is compiled.
//!
//! ```ignore
//! styled! {
//!     pub Card = view "p-2 bg-neutral-100 hover:bg-white shadow-md shadow-neutral-200" {
//!         is_urgent: "shadow-red-200",
//!         size: { small: "p-3 text-sm", large: "p-5 text-xl" },
//!         defaults: { size: small },
//!     }
//!     pub BigCard = Card "rounded-xl" { size: { huge: "p-8" } }
//! }
//! let c = Card::new().is_urgent(true).size(CardSize::Large);   // a Copy value
//! let style: tw_style::Style = c.style();                        // built by generated code
//! ```
//!
//! Generated per component: a struct holding the variant choices, an enum per variant group
//! (`CardSize`), a method per variant, `new()` with the defaults, an impl of `tw_style::Styled`
//! whose `style()` assigns each part's properties in declaration order (the later declaration
//! wins; `dark:` colour values are applied after all others, as the host does), and a
//! `macro_rules!` under the component's name in the macro namespace that lets another `styled!`
//! extend it, even from another module (it is imported along with the struct).
//!
//! Every class is resolved here by `tw-resolve`, reading Tailwind's theme, our utilities and the
//! app's `tailwind.css` (next to its Cargo.toml). An unknown or unsupported class is a compile
//! error naming the class, on the string literal that holds it.

use std::cell::OnceCell;

use proc_macro2::TokenStream;
use quote::{format_ident, quote, quote_spanned};
use serde_json::Value;
use syn::parse::{Parse, ParseStream};
use syn::{Attribute, Ident, LitBool, LitStr, Token, Visibility, braced, bracketed};
use tw_resolve::Resolver;

thread_local! {
    static RESOLVER: OnceCell<(Resolver, Option<String>)> = const { OnceCell::new() };
}

fn with_resolver<T>(f: impl FnOnce(&Resolver, Option<&str>) -> T) -> T {
    RESOLVER.with(|c| {
        let (r, path) = c.get_or_init(|| {
            let path = std::env::var("CARGO_MANIFEST_DIR").ok().map(|d| format!("{d}/tailwind.css")).filter(|p| std::path::Path::new(p).exists());
            let css = path.as_ref().and_then(|p| std::fs::read_to_string(p).ok());
            (Resolver::new(css.as_deref()), path)
        });
        f(r, path.as_deref())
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
enum DefaultValue { Opt(Ident), Bool(LitBool) }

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

fn parse_entries(ts: TokenStream) -> syn::Result<Vec<Entry>> {
    struct Entries(Vec<Entry>);
    impl Parse for Entries {
        fn parse(input: ParseStream) -> syn::Result<Self> {
            let mut out = Vec::new();
            while !input.is_empty() {
                let name: Ident = input.parse()?;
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
                            if !inner.is_empty() { inner.parse::<Token![,]>()?; }
                        }
                        out.push(Entry::Defaults(d));
                    } else {
                        let mut options = Vec::new();
                        while !inner.is_empty() {
                            let k: Ident = inner.parse()?;
                            inner.parse::<Token![:]>()?;
                            options.push((k, inner.parse()?));
                            if !inner.is_empty() { inner.parse::<Token![,]>()?; }
                        }
                        out.push(Entry::Group { name, options });
                    }
                }
                if !input.is_empty() { input.parse::<Token![,]>()?; }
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
            if input.peek(Token![;]) { input.parse::<Token![;]>()?; }
            items.push(Item { attrs, vis, name, base, level });
        }
        Ok(Input { chain, items })
    }
}

// ------------------------------------------------------------------ the macro

#[proc_macro]
pub fn styled(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = syn::parse_macro_input!(input as Input);
    let mut out = TokenStream::new();
    let tracked = with_resolver(|_, p| p.map(|_| quote! {
        const _: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/tailwind.css"));
    }));
    out.extend(tracked);
    let mut chain = input.chain;
    for item in input.items {
        let base = item.base.to_string();
        let is_kind = matches!(base.as_str(), "view" | "text" | "input" | "scroll");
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
                // Extension of another styled component: hand the item to its callback macro,
                // which calls back into styled! with the base's definition.
                let Item { attrs, vis, name, base, level } = &item;
                let (lit, block) = (&level.classes, &level.block);
                out.extend(quote_spanned! {base.span()=> #base! { @ext #(#attrs)* #vis #name = #base #lit #block } });
            }
        }
    }
    out.into()
}

#[derive(Clone)]
enum Cond { Always, Bool(Ident), Opt(Ident, Ident) }

struct Group { name: Ident, options: Vec<Ident> }

fn pascal(s: &str) -> String {
    s.split('_').filter(|p| !p.is_empty()).map(|p| { let mut c = p.chars(); c.next().unwrap().to_uppercase().chain(c).collect::<String>() }).collect()
}

fn classes(lit: &LitStr) -> Vec<String> {
    lit.value().split_whitespace().map(str::to_string).collect()
}

fn component(item: &Item, kind: &Ident, levels: &[Level]) -> syn::Result<TokenStream> {
    let name = &item.name;
    let kind_s = kind.to_string();
    let k = match kind_s.as_str() {
        "view" => quote!(View), "text" => quote!(Text), "input" => quote!(Input), "scroll" => quote!(Scroll),
        _ => return Err(syn::Error::new(kind.span(), "expected `view`, `text`, `input`, `scroll`, or a styled component")),
    };
    let marker = format_ident!("{}Kind", k.to_string());
    // Variant groups and booleans across the chain (an extension adds options to a group).
    let mut bools: Vec<Ident> = Vec::new();
    let mut groups: Vec<Group> = Vec::new();
    let mut defaults: Vec<(Ident, DefaultValue)> = Vec::new();
    for l in levels {
        for e in &l.entries {
            match e {
                Entry::Bool { name, .. } => {
                    if groups.iter().any(|g| g.name == *name) { return Err(syn::Error::new(name.span(), "already a variant group")); }
                    if !bools.contains(name) { bools.push(name.clone()) }
                }
                Entry::Group { name, options } => {
                    if bools.contains(name) { return Err(syn::Error::new(name.span(), "already a boolean variant")); }
                    let g = match groups.iter_mut().position(|g| g.name == *name) {
                        Some(i) => &mut groups[i],
                        None => { groups.push(Group { name: name.clone(), options: vec![] }); groups.last_mut().unwrap() }
                    };
                    for (o, _) in options { if !g.options.contains(o) { g.options.push(o.clone()) } }
                }
                Entry::Defaults(d) => defaults.extend(d.iter().cloned()),
            }
        }
    }
    // Parts in declaration order: each level's base, then its variants.
    let all_base: Vec<String> = levels.iter().flat_map(|l| classes(&l.classes)).collect();
    let mut parts: Vec<(Cond, Value)> = Vec::new();
    let mut errors: Option<syn::Error> = None;
    let mut fail = |e: syn::Error| match &mut errors { Some(x) => x.combine(e), None => errors = Some(e) };
    with_resolver(|r, _| {
        let base_refs: Vec<&str> = all_base.iter().map(String::as_str).collect();
        let mut resolve_part = |cond: Cond, lit: &LitStr, check: bool| {
            let cls = classes(lit);
            let refs: Vec<&str> = cls.iter().map(String::as_str).collect();
            let (style, issues) = if check { r.resolve_in_context(&base_refs, &refs) } else {
                let (s, i) = r.resolve_in_context(&base_refs, &refs);
                (s, i.into_iter().filter(|i| !i.message.starts_with("has no effect")).collect())
            };
            for i in issues.iter().filter(|i| i.level != "info") {
                let at = lit.value().find(&i.cls).map(|p| format!(" (character {} of the string)", p + 1)).unwrap_or_default();
                fail(syn::Error::new(lit.span(), format!("`{}`: {}{at}", i.cls, i.message)));
            }
            parts.push((cond, style));
        };
        for l in levels {
            resolve_part(Cond::Always, &l.classes, false);
            for e in &l.entries {
                match e {
                    Entry::Bool { name, classes } => resolve_part(Cond::Bool(name.clone()), classes, true),
                    Entry::Group { name, options } => for (o, c) in options { resolve_part(Cond::Opt(name.clone(), o.clone()), c, true) },
                    Entry::Defaults(_) => {}
                }
            }
        }
    });
    // Code: light assignments of every part in order, then the dark colour values.
    let (mut light, mut dark) = (Vec::new(), Vec::new());
    for (cond, style) in &parts {
        let (mut l, mut d) = (Vec::new(), Vec::new());
        if let Err(e) = assign(&quote!(s), style, false, &kind_s, &mut l, &mut d) {
            let lit = lit_of(levels, cond);
            fail(syn::Error::new(lit.span(), e));
            continue;
        }
        let this = quote!(self);
        let guard = |body: Vec<TokenStream>| -> TokenStream {
            if body.is_empty() { return quote!(); }
            match cond {
                Cond::Always => quote!(#(#body)*),
                Cond::Bool(n) => quote!(if #this.#n { #(#body)* }),
                Cond::Opt(g, o) => {
                    let ty = format_ident!("{}{}", name, pascal(&g.to_string()));
                    let v = format_ident!("{}", pascal(&o.to_string()), span = o.span());
                    quote!(if #this.#g == Some(#ty::#v) { #(#body)* })
                }
            }
        };
        light.push(guard(l));
        dark.push(guard(d));
    }
    // A class error does not stop the items from being generated: use sites keep type-checking
    // and completing, and only the bad string is marked (no knock-on errors).
    let class_errors = errors.map(|e| e.to_compile_error());

    // Items.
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
    let mut inits = Vec::new();
    for b in &bools {
        let v = defaults.iter().rev().find(|(k, _)| k == b).map(|(_, v)| match v {
            DefaultValue::Bool(l) => Ok(quote!(#l)),
            DefaultValue::Opt(o) => Err(syn::Error::new(o.span(), "a boolean variant's default is `true` or `false`")),
        }).transpose()?.unwrap_or(quote!(false));
        inits.push(quote!(#b: #v));
    }
    for g in &groups {
        let ty = format_ident!("{}{}", name, pascal(&g.name.to_string()));
        let n = &g.name;
        let v = match defaults.iter().rev().find(|(k, _)| *k == g.name) {
            None => quote!(None),
            Some((_, DefaultValue::Opt(o))) => {
                if !g.options.contains(o) { return Err(syn::Error::new(o.span(), format!("`{o}` is not an option of `{n}`"))); }
                let v = format_ident!("{}", pascal(&o.to_string()), span = o.span());
                quote!(Some(#ty::#v))
            }
            Some((_, DefaultValue::Bool(l))) => return Err(syn::Error::new(l.span(), "a group's default is one of its options")),
        };
        inits.push(quote!(#n: #v));
    }
    for (k, _) in &defaults {
        if !bools.contains(k) && !groups.iter().any(|g| g.name == *k) {
            return Err(syn::Error::new(k.span(), format!("`{k}` is not a variant of `{name}`")));
        }
    }
    let methods = bools.iter().map(|b| {
        let doc = format!("Turns the `{b}` variant on or off.");
        quote! { #[doc = #doc] #[must_use] pub const fn #b(mut self, on: bool) -> Self { self.#b = on; self } }
    }).chain(groups.iter().map(|g| {
        let ty = format_ident!("{}{}", name, pascal(&g.name.to_string()));
        let n = &g.name;
        let doc = format!("Chooses the `{n}` variant; `None` turns it off (Tiwi's `null`).");
        quote! { #[doc = #doc] #[must_use] pub fn #n(mut self, v: impl ::core::convert::Into<::core::option::Option<#ty>>) -> Self { self.#n = v.into(); self } }
    }));
    // The callback for extension.
    let cb = format_ident!("__styled_{}", name);
    let lv = levels.iter().map(|l| { let (c, b) = (&l.classes, &l.block); quote!([#c #b]) });
    let use_vis = match &item.vis { Visibility::Inherited => quote!(), _ => quote!(pub(crate)) };
    let new_doc = format!("A `{kind_s}` styled with its classes; variants at their defaults.");
    Ok(quote! {
        #class_errors
        #(#enums)*
        #(#attrs)*
        #[derive(Clone, Copy, Debug, PartialEq)]
        #vis struct #name { #(#fields),* }
        impl #name {
            #[doc = #new_doc]
            pub const fn new() -> Self { Self { #(#inits),* } }
            #(#methods)*
        }
        impl ::core::default::Default for #name { fn default() -> Self { Self::new() } }
        impl ::tw_style::Styled for #name {
            const KIND: ::tw_style::Kind = ::tw_style::Kind::#k;
            #[inline]
            fn style(&self) -> ::tw_style::Style {
                use ::tw_style::*;
                #[allow(unused_mut)]
                let mut s = Style::NONE;
                #(#light)*
                #(#dark)*
                s
            }
        }
        impl ::tw_style::#marker for #name {}
        #[doc(hidden)]
        #[allow(unused_macros)]
        macro_rules! #cb {
            (@ext $($t:tt)*) => { ::tw_style::styled! { @base [#kind #(#lv)*] $($t)* } };
        }
        #[allow(unused_imports)]
        #use_vis use #cb as #name;
    })
}

fn lit_of<'a>(levels: &'a [Level], cond: &Cond) -> &'a LitStr {
    for l in levels {
        for e in &l.entries {
            match (e, cond) {
                (Entry::Bool { name, classes }, Cond::Bool(n)) if name == n => return classes,
                (Entry::Group { name, options }, Cond::Opt(g, o)) if name == g => if let Some((_, c)) = options.iter().find(|(k, _)| k == o) { return c },
                _ => {}
            }
        }
    }
    &levels[0].classes
}

// ------------------------------------------------------------------ style object -> assignments

const TEXT_KEYS: &[&str] = &["size", "weight", "lh", "lhr", "tracking", "color", "italic", "mono", "align", "truncate", "wrap_text", "lines", "select"];

fn f(v: &Value) -> Result<f32, String> {
    v.as_f64().map(|x| x as f32).ok_or_else(|| format!("expected a number, got {v}"))
}
fn f2(v: &Value) -> Result<TokenStream, String> {
    let a = v.as_array().ok_or("expected a pair")?;
    let (x, y) = (f(&a[0])?, f(&a[1])?);
    Ok(quote!([#x, #y]))
}
fn hexu(s: &str) -> Result<u32, String> {
    u32::from_str_radix(s.trim_start_matches('#'), 16).map_err(|e| e.to_string())
}
fn col(v: &Value) -> Result<TokenStream, String> {
    match v {
        Value::String(s) => { let c = hexu(s)?; Ok(quote!(Col::Rgba(#c))) }
        Value::Object(m) => {
            let (l, d) = (hexu(m["l"].as_str().unwrap_or("#0"))?, hexu(m["d"].as_str().unwrap_or("#0"))?);
            Ok(quote!(Col::Pair(#l, #d)))
        }
        _ => Err(format!("colour {v}")),
    }
}
fn trans(s: &str) -> Result<TokenStream, String> {
    Ok(match s {
        "fade" => quote!(Trans::Fade), "scale" => quote!(Trans::Scale), "slide-up" => quote!(Trans::SlideUp),
        "slide-down" => quote!(Trans::SlideDown), "slide-left" => quote!(Trans::SlideLeft), "slide-right" => quote!(Trans::SlideRight),
        "push" => quote!(Trans::Push), "blur" => quote!(Trans::Blur), _ => return Err(format!("transition {s}")),
    })
}

fn value(key: &str, v: &Value) -> Result<TokenStream, String> {
    let s = v.as_str().unwrap_or("");
    Ok(match key {
        "dir" => if s == "row" { quote!(Dir::Row) } else { quote!(Dir::Col) },
        "wrap" | "hidden" | "clip" | "group" | "truncate" | "wrap_text" | "select" | "italic" | "mono" => { let b = v.as_bool().unwrap_or(false); quote!(#b) }
        "items" | "self" => match s {
            "auto" => quote!(Align::Auto), "start" => quote!(Align::Start), "center" => quote!(Align::Center), "end" => quote!(Align::End),
            "stretch" => quote!(Align::Stretch), "baseline" => quote!(Align::Baseline), _ => return Err(format!("{key} {s}")),
        },
        "justify" => match s {
            "start" => quote!(Justify::Start), "center" => quote!(Justify::Center), "end" => quote!(Justify::End),
            "between" => quote!(Justify::Between), "around" => quote!(Justify::Around), "evenly" => quote!(Justify::Evenly), _ => return Err(format!("justify {s}")),
        },
        "align" => match s { "center" => quote!(TextAlign::Center), "end" => quote!(TextAlign::End), _ => quote!(TextAlign::Start) },
        "w" | "h" => match v {
            Value::Number(_) => { let x = f(v)?; quote!(Len::Pt(#x)) }
            _ if s == "full" => quote!(Len::Full),
            _ if s == "fit" => quote!(Len::Fit),
            _ => { let p: f32 = s.trim_end_matches('%').parse().map_err(|_| format!("size {s}"))?; let p = p / 100.0; quote!(Len::Frac(#p)) }
        },
        "abs" | "off" => f2(v)?,
        "fill" | "bc" | "color" => col(v)?,
        "corners" => { let a: Vec<f32> = v.as_array().ok_or("corners")?.iter().map(f).collect::<Result<_, _>>()?; quote!([#(#a),*]) }
        "shadow" | "ring" => { let a = v.as_array().ok_or("triple")?; let (x, y, c) = (f(&a[0])?, f(&a[1])?, col(&a[2])?); quote!((#x, #y, #c)) }
        "grad" => {
            let a = f(&v["a"])?;
            let stops = v["s"].as_array().ok_or("stops")?.iter().map(|s| { let p = f(&s[0])?; let c = col(&s[1])?; Ok(quote!((#p, #c))) }).collect::<Result<Vec<_>, String>>()?;
            quote!(Grad { angle: #a, stops: &[#(#stops),*] })
        }
        "motion" => { let (d, b) = (f(&v["d"])?, f(&v["b"])?); quote!((#d, #b)) }
        "enter" | "exit" => trans(s)?,
        "loop" => {
            let k = match v["k"].as_str().unwrap_or("") { "spin" => quote!(LoopKind::Spin), "pulse" => quote!(LoopKind::Pulse), "ping" => quote!(LoopKind::Ping), "bounce" => quote!(LoopKind::Bounce), _ => quote!(LoopKind::Slide) };
            let p = f(&v["p"])?;
            let to = if v["to"].is_array() { f2(&v["to"])? } else { quote!([0.5, 0.0]) };
            quote!(Loop { kind: #k, period: #p, to: #to })
        }
        "lines" => { let n = v.as_u64().ok_or("lines")? as u32; quote!(#n) }
        _ => { let x = f(v)?; quote!(#x) }
    })
}

/// One part's style object -> assignments to `s` (light) and dark colour assignments.
fn assign(target: &TokenStream, style: &Value, in_dark: bool, kind: &str, light: &mut Vec<TokenStream>, dark: &mut Vec<TokenStream>) -> Result<(), String> {
    let Some(m) = style.as_object() else { return Ok(()) };
    for (k, v) in m {
        match k.as_str() {
            "hover" | "press" | "focus" => {
                let f = format_ident!("{}", k);
                assign(&quote!(#target.#f), v, in_dark, "state", light, dark)?;
            }
            "dark" => assign(target, v, true, kind, light, dark)?,
            "sm" | "md" | "lg" | "xl" | "xxl" => return Err(format!("`{k}:` breakpoints are not supported in styled! yet: they need the window width, which a component's style does not see (use a variant)")),
            "disabled" => return Err("`disabled:` is not supported in styled! yet: use a variant driven by the same flag".into()),
            _ => {
                if (kind == "view" || kind == "scroll") && TEXT_KEYS.contains(&k.as_str()) {
                    return Err(format!("`{k}` is a text property: it applies to `text` and `input` components (there is no inheritance), not to a `{kind}`"));
                }
                let field = format_ident!("{}", if k == "self" { "self_" } else if k == "loop" { "loop_" } else { k });
                let val = value(k, v)?;
                if in_dark {
                    if !matches!(k.as_str(), "fill" | "bc" | "color") {
                        return Err(format!("`dark:` applies to colours only in styled! (`{k}` is not one): our colours carry a light and a dark value"));
                    }
                    dark.push(quote!(#target.#field = Some(Col::with_dark(#target.#field, #val));));
                } else {
                    light.push(quote!(#target.#field = Some(#val);));
                }
            }
        }
    }
    Ok(())
}
