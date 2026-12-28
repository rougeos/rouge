//! Tailwind classes to our style properties, when a Rust app is compiled (the `tiwi!` macro).
//!
//! The Rust twin of `packages/style/src/resolve.mjs`. That one asks Tailwind's own engine for
//! each class's CSS and maps the CSS onto our properties; Tailwind's engine is JavaScript and
//! cannot run inside a proc macro, so this crate maps the utility families directly, reading the
//! same theme: Tailwind v4's `theme.css` (vendored, 4.3.5), our utilities
//! (`packages/style/utilities.css`), the design tokens (`design/theme.css`) and, when given, the
//! app's own CSS. The output is the same style object (JSON) the TypeScript side emits, which
//! `kit_core::style::Style` reads; one test compares the two resolvers class by class
//! (`tests/style-conformance`).
//!
//! The rule both sides keep: a class that cannot be drawn exactly is an error naming the class,
//! never an approximation. A class this crate does not know is an error too.

pub mod css;
mod compose;
mod ease;
mod utility;
mod variants;

use std::collections::BTreeMap;

use compose::{COMPOSED, Composed, name_of};
use css::{Col, Theme, eval_linear, eval_num, parse_color, round3, split_space, split_top};
use serde_json::{Map, Value, json};

pub use ease::{bezier_for_ease, bounce_for_overshoot, spring_for_ease, timed_ease};
pub use variants::split_variants;
use variants::{VARIANTS, has_part, layers_of, path_of, pseudo, rank, state_props, variant_error};

pub const TAILWIND_THEME: &str = include_str!("../assets/tailwind-theme.css");
pub const OUR_UTILITIES: &str = include_str!("../../../packages/style/utilities.css");
pub const DESIGN_THEME: &str = include_str!("../../../design/theme.css");

#[derive(Clone, Debug, PartialEq)]
pub struct Issue {
    pub cls: String,
    pub message: String,
}

pub struct Resolver {
    pub theme: Theme,
}

/// One piece of what a utility does: a style key, a cross-class variable, or a trigger that
/// combines variables at the end of the variant group (as CSS combines `--tw-*` variables).
#[derive(Clone, Debug)]
enum D {
    Set(&'static str, Value),
    Var(&'static str, Value),
    Trigger(&'static str),
    Corners(&'static [usize], f64),
    Inset(&'static [usize], Value),
    Width(&'static [usize], f64),
}

impl D {
    /// The style properties it gives, or may once every class of its set is read.
    fn becomes(&self) -> &[&'static str] {
        match self {
            D::Set(k, _) => std::slice::from_ref(k),
            D::Corners(..) => &["radius", "corners"],
            D::Width(..) => &["bw", "bws"],
            D::Inset(..) | D::Trigger("abs" | "flow") => &["abs"],
            D::Trigger("transition" | "duration" | "ease" | "transition_none") => &["motion", "presence"],
            D::Trigger("text") => &["lh", "lhr"],
            _ => &[],
        }
    }
}

type R = Result<Vec<D>, String>;

/// A class of the list being resolved: its place in the list and what it does.
struct Item {
    cls: String,
    at: usize,
    ds: Vec<D>,
}

fn unknown<T>() -> Result<T, String> {
    Err("unknown class: Tailwind has no such utility, or this resolver does not know it".into())
}
fn no<T>(why: &str) -> Result<T, String> {
    Err(format!("not supported: {why}"))
}
fn n(v: f64) -> Value {
    json!(round3(v))
}

impl Resolver {
    /// Tailwind's theme, our utilities, the design tokens, then the app's CSS (its `@theme` tokens).
    pub fn new(app_css: Option<&str>) -> Resolver {
        let mut theme = Theme::default();
        theme.add_css(TAILWIND_THEME);
        theme.add_css(OUR_UTILITIES);
        theme.add_css(DESIGN_THEME);
        if let Some(c) = app_css { theme.add_css(c) }
        Resolver { theme }
    }

    /// Only Tailwind's theme, our utilities and the app's CSS: what a TypeScript app whose CSS
    /// entry does not import the design tokens resolves against.
    pub fn without_design_tokens(app_css: Option<&str>) -> Resolver {
        let mut theme = Theme::default();
        theme.add_css(TAILWIND_THEME);
        theme.add_css(OUR_UTILITIES);
        if let Some(c) = app_css { theme.add_css(c) }
        Resolver { theme }
    }

    // ------------------------------------------------------------ class lists

    /// Resolves a list of classes into one style object, as resolve.mjs does: classes are grouped
    /// by the variants they are under, later classes win within a group, and cross-class variables
    /// are combined as in CSS: a class under some variants is drawn with the variables of every
    /// class that applies when it does (`ring-2 dark:ring-accent`).
    pub fn resolve(&self, classes: &[&str]) -> (Value, Vec<Issue>) {
        let mut issues = Vec::new();
        let mut groups: BTreeMap<u32, Vec<Item>> = BTreeMap::new(); // by layers_of, the lowest first
        'cls: for (at, raw) in classes.iter().enumerate() {
            let cls = raw.trim_matches('!');
            if cls.is_empty() { continue }
            let (vars, utility) = split_variants(cls);
            let mut path: Vec<&str> = Vec::new();
            for v in vars {
                match VARIANTS.iter().find(|(k, _)| *k == v) {
                    Some((_, p)) => {
                        if path.contains(p) {
                            issues.push(Issue { cls: cls.into(), message: format!("variant \"{v}:\" is repeated") });
                            continue 'cls;
                        }
                        path.push(p)
                    }
                    None => {
                        issues.push(Issue { cls: cls.into(), message: format!("variant \"{v}:\" is not supported: {}", variant_error(v)) });
                        continue 'cls;
                    }
                }
            }
            let ds = match self.utility(utility) {
                Ok(d) => d,
                Err(why) => {
                    issues.push(Issue { cls: cls.into(), message: why });
                    continue;
                }
            };
            if path.iter().filter(|p| rank(p) >= 3).count() > 1 {
                issues.push(Issue { cls: cls.into(), message: "two states at once".into() });
                continue;
            }
            groups.entry(layers_of(&path)).or_default().push(Item { cls: cls.into(), at, ds });
            // An opacity token with a dark value: the same class under `dark:` with that value,
            // first in its group so a `dark:` class the author wrote still wins.
            let dark = (!path.contains(&"dark") && utility.starts_with("opacity-"))
                .then(|| self.theme.dark.get(&format!("--{utility}")))
                .flatten()
                .and_then(|v| eval_num(v))
                .map(|t| if t.unit == "%" { t.n / 100.0 } else { t.n });
            if let Some(o) = dark {
                path.push("dark");
                groups.entry(layers_of(&path)).or_default().insert(0, Item { cls: cls.into(), at, ds: vec![D::Set("opacity", n(o))] });
            }
        }
        // The sets of variants to work out: those written and, where classes that make one property
        // together are under different ones, those in which they meet (`focus:ring-2
        // dark:ring-accent` meet in dark, focused).
        let mut meets: BTreeMap<u32, Vec<&Composed>> = groups.keys().map(|k| (*k, vec![])).collect();
        for c in COMPOSED {
            let mut sets: Vec<u32> = Vec::new();
            for (k, items) in &groups {
                if !items.iter().any(|i| i.ds.iter().any(|d| c.touches(d))) { continue }
                for m in sets.iter().map(|m| m | k).chain([*k]).collect::<Vec<_>>() {
                    if !sets.contains(&m) { sets.push(m) }
                }
            }
            for m in sets { meets.entry(m).or_default().push(c) }
        }
        let mut style = Map::new();
        let mut base_place: (bool, [Option<Value>; 4]) = (false, Default::default());
        // What each set gave, the lowest first: its layers, its part, and whether a spring moves it.
        let mut parts: Vec<(u32, Map<String, Value>, bool)> = Vec::new();
        for (layers, composed) in &meets {
            let items: &[Item] = groups.get(layers).map_or(&[], Vec::as_slice);
            // The classes that apply when these variants do, the ones on top last, and their variables.
            let under: Vec<&Item> = groups.iter().filter(|(k, _)| *k & layers == **k).flat_map(|(_, v)| v).collect();
            let mut vars: Map<String, Value> = Map::new();
            for i in &under { for d in &i.ds { if let D::Var(k, v) = d { vars.insert(k.to_string(), v.clone()); } } }
            let ds: Vec<&D> = items.iter().flat_map(|i| &i.ds).collect();
            let sets = |v: &str| ds.iter().any(|d| matches!(d, D::Var(k, _) if *k == v));
            let triggers: Vec<&str> = ds.iter().filter_map(|d| match d { D::Trigger(t) => Some(*t), _ => None }).collect();
            let below: Vec<&(u32, Map<String, Value>, bool)> = parts.iter().filter(|(k, ..)| k & layers == *k).collect();
            let mut part = Map::new();
            // A variant that changes some sides or corners keeps the base's others.
            let at_rest: Option<&Map<String, Value>> = (*layers != 0).then(|| parts.iter().find(|p| p.0 == 0).map(|p| &p.1)).flatten();
            let numbers = |v: &Vec<Value>| v.iter().map(|x| x.as_f64().unwrap_or(0.0)).collect::<Vec<_>>();
            let mut from: BTreeMap<&str, &str> = BTreeMap::new(); // style property -> the class to name when it cannot stand here
            let mut still = false; // transition-none, with no spring after it
            let mut ins: [Option<Value>; 4] = Default::default();
            let mut ins_set = false;
            let mut widths: Option<[f64; 4]> = None;
            let mut inset_cls = String::new();
            for Item { cls, ds, .. } in items {
                for d in ds {
                    for k in d.becomes() { from.insert(k, cls); }
                    match d {
                        D::Set(k, v) => {
                            part.insert(k.to_string(), v.clone());
                            if *k == "motion" { still = false }
                        }
                        D::Trigger("transition_none") => { part.remove("motion"); still = true; }
                        D::Corners(keys, px) => {
                            let was = if part.contains_key("corners") || part.contains_key("radius") { Some(&part) } else { at_rest };
                            let mut c = match (was.and_then(|p| p.get("corners")), was.and_then(|p| p.get("radius"))) {
                                (Some(Value::Array(a)), _) => numbers(a),
                                (_, Some(r)) => vec![r.as_f64().unwrap_or(0.0); 4],
                                _ => vec![0.0; 4],
                            };
                            for k in keys.iter() { c[*k] = *px }
                            if c.iter().all(|x| *x == c[0]) { part.remove("corners"); part.insert("radius".into(), n(c[0])); }
                            else { part.remove("radius"); part.insert("corners".into(), json!(c.iter().map(|x| round3(*x)).collect::<Vec<_>>())); }
                        }
                        D::Inset(sides, v) => {
                            for s in sides.iter() { ins[*s] = Some(v.clone()) }
                            if !ins_set { inset_cls = cls.clone() }
                            ins_set = true;
                        }
                        D::Width(sides, px) => {
                            let w = widths.get_or_insert_with(|| match (at_rest.and_then(|p| p.get("bws")), at_rest.and_then(|p| p.get("bw"))) {
                                (Some(Value::Array(a)), _) => { let a = numbers(a); [a[0], a[1], a[2], a[3]] }
                                (_, Some(all)) => [all.as_f64().unwrap_or(0.0); 4],
                                _ => [0.0; 4],
                            });
                            for s in sides.iter() { w[*s] = *px }
                        }
                        _ => {}
                    }
                }
            }
            if let Some(w) = widths {
                if w.iter().all(|x| *x == w[0]) { part.insert("bw".into(), n(w[0])); } else { part.insert("bws".into(), json!(w.iter().map(|x| round3(*x)).collect::<Vec<_>>())); }
            }
            if triggers.contains(&"text") {
                // The text size's own line height, unless a leading-* class set one.
                let l = vars.get("leading").filter(|v| !v.is_null()).or_else(|| if sets("text_lh") { vars.get("text_lh") } else { None });
                if let Some(Value::Object(l)) = l {
                    for (k, v) in l { part.insert(k.clone(), n(v.as_f64().unwrap())); }
                }
            }
            // A spring wins over a transition beside it, or at rest under a variant's.
            let is_sprung = part.contains_key("motion") || (!still && below.iter().rev().find(|(_, p, _)| p.contains_key("motion")).is_some_and(|x| x.2));
            if still {
                part.insert("motion".into(), json!({"d": 0, "b": 0}));
            } else if triggers.iter().any(|t| ["transition", "duration", "ease"].contains(t)) {
                let d = vars.get("duration").and_then(|v| v.as_f64()).unwrap_or(0.15);
                let own_ease = vars.get("ease").and_then(|v| v.as_str());
                let ease = own_ease.unwrap_or("cubic-bezier(0.4, 0, 0.2, 1)");
                // A curve that leaves 0..1 (an overshoot) plays exactly, on its duration.
                let timed = own_ease.and_then(timed_ease);
                let curve = spring_for_ease(ease);
                // A curve no spring draws (ease-in, linear) is drawn exactly on an entrance or an
                // exit, which are tweens: on an element with enter-* or exit-*, it times those alone.
                let presence = part.contains_key("enter") || part.contains_key("exit");
                let tween = if timed.is_none() && curve.is_err() && presence { bezier_for_ease(ease) } else { None };
                if let Some(e) = tween {
                    part.insert("presence".into(), json!({"d": d, "e": e}));
                } else if is_sprung {
                    for i in items.iter().filter(|i| i.ds.iter().any(|d| matches!(d, D::Var("duration" | "ease", _)))) {
                        issues.push(Issue { cls: i.cls.clone(), message: "does nothing beside a spring, which has a time and a curve of its own (use another spring-* or motion-* class, or none)".into() });
                    }
                } else if let Some(e) = timed {
                    part.insert("motion".into(), json!({"d": d, "e": e}));
                } else {
                    match curve {
                        Ok(b) => { part.insert("motion".into(), json!({"d": d, "b": b})); }
                        Err(e) => {
                            let hint = if presence { "" } else { " (on an element with enter-* or exit-* classes it times the entrance and exit, which it draws exactly)" };
                            let by = items.iter().find(|i| i.ds.iter().any(|d| matches!(d, D::Var("ease", _)))).unwrap_or(&items[items.len() - 1]);
                            issues.push(Issue { cls: by.cls.clone(), message: format!("not supported: {e}{hint}") })
                        }
                    }
                }
            }
            let place = |ins: &[Option<Value>; 4]| -> Value {
                let e = |i: usize| ins[i].clone().unwrap_or(Value::Null);
                if ins[2].as_ref().is_none_or(|v| v.is_null()) && ins[3].as_ref().is_none_or(|v| v.is_null()) { json!([e(0), e(1)]) } else { json!([e(0), e(1), e(2), e(3)]) }
            };
            if triggers.contains(&"abs") {
                part.insert("abs".into(), place(&ins));
            } else if triggers.contains(&"flow") {
                part.insert("abs".into(), json!(false));
                if ins_set { issues.push(Issue { cls: inset_cls.clone(), message: "not supported: insets on an element in the flow do nothing".into() }) }
            } else if ins_set && base_place.0 && *layers != 0 {
                let mut all = base_place.1.clone();
                for i in 0..4 { if ins[i].is_some() { all[i] = ins[i].clone() } }
                part.insert("abs".into(), place(&all));
            } else if ins_set {
                issues.push(Issue { cls: inset_cls.clone(), message: "not supported: insets without `absolute` do nothing".into() });
            }
            if *layers == 0 { base_place = (triggers.contains(&"abs"), ins.clone()) }
            let mut path = path_of(*layers);
            // A property several classes make together: worked out from all of them, and said here
            // where this set's own classes draw it, or where what lies below says something else.
            for c in composed {
                let made: Vec<&&Item> = under.iter().filter(|i| i.ds.iter().any(|d| c.touches(d))).collect();
                let Some(decl) = made.iter().flat_map(|i| &i.ds).rfind(|d| c.declares(d)) else { continue }; // a color with nothing to color
                // The last one written: in a variant's string, one of its own.
                let cls = made.iter().max_by_key(|i| i.at).map_or("", |i| i.cls.as_str());
                let drawn = match c.draw(decl, &vars) {
                    Ok(d) => d,
                    Err(message) => { issues.push(Issue { cls: cls.into(), message }); continue }
                };
                for (k, v) in drawn {
                    if !c.says(k, &ds) {
                        if below.iter().rev().find_map(|(_, p, _)| p.get(k)) == Some(&v) { continue }
                        if !has_part(&path) {
                            let what = name_of(k);
                            issues.push(Issue { cls: cls.into(), message: format!("{} at once would draw a {what} made of classes under each, which is not a part of a style (write all of the {what}'s classes under each)", path.join(" and ")) });
                            continue;
                        }
                    }
                    part.insert(k.to_string(), v);
                    from.insert(k, cls);
                }
            }
            let named = |k: &str| from.get(k).copied().or(items.last().map(|i| i.cls.as_str())).unwrap_or_default().to_string();
            if let Some(state) = path.iter().find(|p| state_props(p).is_some()) {
                let allowed = state_props(state).unwrap();
                for k in part.keys().cloned().collect::<Vec<_>>() {
                    if !allowed.contains(&k.as_str()) {
                        issues.push(Issue { cls: named(&k), message: format!("\"{k}\" cannot change on {state} (supported: {})", allowed.join(", ")) });
                        part.remove(&k);
                    }
                }
            }
            parts.push((*layers, part.clone(), is_sprung));
            // A text field's pseudo-elements: their one property moves onto the field.
            if let Some((only, to)) = path.last().and_then(|p| pseudo(p)) {
                let which = path.pop().unwrap_or_default();
                for k in part.keys().cloned().collect::<Vec<_>>() {
                    let v = part.remove(&k).unwrap();
                    if k == only {
                        part.insert(to.to_string(), v);
                    } else {
                        issues.push(Issue { cls: named(&k), message: format!("\"{k}\" cannot be set on {which}: (only {})", if only == "fill" { "a background colour" } else { "a text colour" }) });
                    }
                }
            }
            if part.is_empty() { continue }
            let mut target = &mut style;
            for p in &path {
                target = target.entry(p.to_string()).or_insert_with(|| Value::Object(Map::new())).as_object_mut().unwrap();
            }
            for (k, v) in part { target.insert(k, v); }
        }
        self.lost_parts(&groups, &parts, &mut issues);
        (Value::Object(style), issues)
    }

    /// Two variants of one list that can both be on, each with a part of one value: their two parts,
    /// laid over each other, are not what their classes make together (resolve.mjs's `lostParts`).
    fn lost_parts(&self, groups: &BTreeMap<u32, Vec<Item>>, parts: &[(u32, Map<String, Value>, bool)], issues: &mut Vec<Issue>) {
        let sets: Vec<u32> = groups.keys().copied().filter(|k| *k != 0).collect();
        for (i, k2) in sets.iter().enumerate() {
            for k1 in &sets[..i] {
                let on = |k: u32| k & (k1 | k2) == k;
                let items: Vec<&Item> = groups.iter().filter(|(k, _)| on(**k)).flat_map(|(_, v)| v).collect();
                let flat: Vec<&str> = items.iter().map(|i| split_variants(&i.cls).1).collect();
                let (together, bad) = self.resolve(&flat);
                if !bad.is_empty() { continue }
                let mut drawn = Map::new();
                for (_, part, _) in parts.iter().filter(|p| on(p.0)) { drawn.extend(part.clone()) }
                let Some((prop, what)) = PARTED.iter().find(|(p, _)| drawn.get(*p) != together.get(*p)) else { continue };
                let named = |k: u32| {
                    let needed = groups[&k].iter().find(|c| {
                        let without: Vec<&str> = items.iter().zip(&flat).filter(|(i, _)| !std::ptr::eq(**i, *c)).map(|(_, f)| *f).collect();
                        self.resolve(&without).0.get(*prop) != together.get(*prop)
                    });
                    needed.unwrap_or(&groups[&k][0]).cls.clone()
                };
                let (a, b) = (named(*k1), named(*k2));
                issues.push(Issue { message: lost_message(&a, &b, what), cls: b });
            }
        }
    }

    /// Two variants of a component that can both be on, `a` declared before `b`, where the two styles
    /// laid over each other are not what their classes make together: a class of each and what to say
    /// (tiwi-transform.mjs's `lostBetween`).
    pub fn lost_between(&self, ctx: &[&str], a: &[&str], b: &[&str]) -> Option<Issue> {
        let list = |parts: &[&[&str]]| -> (Value, Vec<Issue>) { self.resolve(&parts.concat()) };
        let base = list(&[ctx]).0;
        let part_of = |cls: &[&str]| pick(&list(&[ctx, cls]).0, &list(&[cls]).0, &base);
        let (both, issues) = list(&[ctx, a, b]);
        if issues.iter().any(|i| a.contains(&i.cls.as_str()) || b.contains(&i.cls.as_str())) { return None }
        let drawn = over(&over(&base, &part_of(a)), &part_of(b));
        let (path, what) = difference(&both, &drawn)?;
        let read = |style: &Value| path.iter().try_fold(style, |v, k| v.get(k)).cloned();
        let named = |cls: &[&str], other: &[&str]| {
            let needed = cls.iter().find(|c| {
                let without: Vec<&str> = cls.iter().copied().filter(|x| x != *c).collect();
                read(&list(&[ctx, &without, other]).0) != read(&both)
            });
            needed.or(cls.first()).map_or(String::new(), |c| c.to_string())
        };
        let (first, second) = (named(a, b), named(b, a));
        Some(Issue { message: lost_message(&first, &second, what), cls: second })
    }

    /// The style a part of a styled component contributes, resolved with the classes before it
    /// (`ctx`): style(ctx ++ part), restricted to the keys the part's classes set on their own
    /// plus the keys whose value differs from style(ctx), recursively (tiwi-transform.mjs's
    /// `pickInContext`). Issues are those of the part's own classes, in context. A class that
    /// sets nothing alone and changes nothing in any of `lists` is reported (its `isIdle`):
    /// for a base string, every list its classes are resolved in (the whole base, and each
    /// variant after it); for a variant, none, which stands for its own.
    pub fn resolve_in_context(&self, ctx: &[&str], part: &[&str], lists: &[Vec<&str>]) -> (Value, Vec<Issue>) {
        let (b, _) = self.resolve(ctx);
        let both_list: Vec<&str> = ctx.iter().chain(part.iter()).copied().collect();
        let (both, both_issues) = self.resolve(&both_list);
        let (own, _) = self.resolve(part);
        let mine: Vec<&str> = part.iter().map(|c| c.trim_matches('!')).collect();
        let mut issues: Vec<Issue> = Vec::new();
        for i in both_issues {
            // Once each: the same class may also be in the context.
            if mine.contains(&i.cls.as_str()) && !issues.contains(&i) {
                issues.push(i)
            }
        }
        let own_list = [both_list];
        let lists = if lists.is_empty() { &own_list[..] } else { lists };
        for c in &mine {
            if issues.iter().any(|i| i.cls == *c) { continue }
            let (alone, ai) = self.resolve(&[c]);
            if !is_empty(&alone) || !ai.is_empty() { continue }
            let is_idle = lists.iter().all(|l| {
                let without: Vec<&str> = l.iter().copied().filter(|x| x.trim_matches('!') != *c).collect();
                self.resolve(l).0 == self.resolve(&without).0
            });
            if is_idle {
                issues.push(Issue { cls: c.to_string(), message: "has no effect: alone and with the classes it is compiled with it sets nothing (a color, a width or a position whose shadow, ring or gradient is missing, or is written in another variant or another string: write them together)".into() });
            }
        }
        (pick(&both, &own, &b), issues)
    }
}

fn is_empty(v: &Value) -> bool {
    v.as_object().is_none_or(|m| m.values().all(|x| x.is_object() && is_empty(x)))
}

/// The style properties whose value is put together from parts, which several classes may give, with
/// what each is called in a message (resolve/properties.mjs's `PARTED`).
const PARTED: &[(&str, &str)] = &[
    ("motion", "a transition's time and curve"), ("presence", "an entrance's time and curve"), ("abs", "a position's edges"),
    ("bw", "a border's widths"), ("bws", "a border's widths"), ("radius", "the corners"), ("corners", "the corners"),
    ("shadow", "a shadow and its color"), ("ring", "a ring and its color"), ("grad", "a gradient"), ("off", "an offset"),
    ("lh", "a line height"), ("lhr", "a line height"),
];

fn lost_message(a: &str, b: &str, what: &str) -> String {
    format!("\"{a}\" and \"{b}\" are in two variants that can both be on, and each gives a part of one value ({what}), of which only one is drawn: write both in one variant")
}

/// A style with a part laid over it, as they are merged when a component renders.
fn over(style: &Value, part: &Value) -> Value {
    let mut out = style.as_object().cloned().unwrap_or_default();
    for (k, v) in part.as_object().into_iter().flatten() {
        let v = if NESTED.contains(&k.as_str()) { over(out.get(k).unwrap_or(&Value::Null), v) } else { v.clone() };
        out.insert(k.clone(), v);
    }
    Value::Object(out)
}

/// The path of the first property made of parts that differs between two styles, and what it is called.
fn difference(a: &Value, b: &Value) -> Option<(Vec<String>, &'static str)> {
    for k in NESTED {
        let (x, y) = (a.get(k), b.get(k));
        if x.is_some() || y.is_some() {
            if let Some((mut path, what)) = difference(x.unwrap_or(&Value::Null), y.unwrap_or(&Value::Null)) {
                path.insert(0, k.to_string());
                return Some((path, what));
            }
        }
    }
    PARTED.iter().find(|(p, _)| a.get(p) != b.get(p)).map(|(p, what)| (vec![p.to_string()], *what))
}

const NESTED: &[&str] = &["hover", "press", "group_press", "adjacent_press", "group_focus_visible", "focus", "focus_visible", "open", "checked", "selected", "highlighted", "invalid", "disabled", "dark", "inactive", "translucent", "sm", "md", "lg", "xl", "xxl"];

/// `pickInContext`: what `both` sets that the part sets itself or that differs from the context.
pub fn pick(both: &Value, own: &Value, base: &Value) -> Value {
    let mut out = Map::new();
    let empty = Map::new();
    let (bo, oo, ba) = (both.as_object().unwrap_or(&empty), own.as_object().unwrap_or(&empty), base.as_object().unwrap_or(&empty));
    for (k, v) in bo {
        if NESTED.contains(&k.as_str()) && v.is_object() {
            let sub = pick(v, oo.get(k).unwrap_or(&Value::Null), ba.get(k).unwrap_or(&Value::Null));
            if sub.as_object().is_some_and(|m| !m.is_empty()) { out.insert(k.clone(), sub); }
        } else if oo.contains_key(k) || ba.get(k) != Some(v) {
            out.insert(k.clone(), v.clone());
        }
    }
    Value::Object(out)
}

/// `[7px]` -> `7px` (underscores are spaces, as in Tailwind).
fn arbitrary(v: &str) -> Option<String> {
    v.strip_prefix('[')?.strip_suffix(']').map(|s| s.replace('_', " "))
}

fn fmt_num(x: f64) -> String {
    let s = format!("{}", round3(x));
    s.strip_suffix(".0").map(str::to_string).unwrap_or(s)
}
