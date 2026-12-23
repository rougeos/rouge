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
mod ease;
mod utility;
mod variants;

use css::{Col, Theme, eval_linear, eval_num, parse_color, round3, split_space, split_top};
use serde_json::{Map, Value, json};

pub use ease::{bezier_for_ease, bounce_for_overshoot, spring_for_ease, timed_ease};
pub use variants::split_variants;
use variants::{VARIANTS, pseudo, rank, state_props, variant_error};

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

type R = Result<Vec<D>, String>;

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

    /// Resolves a list of classes into one style object, as resolve.mjs does: classes are
    /// grouped by variant path, cross-class variables are combined per group (base variables are
    /// inherited by the other groups), later classes win within a group.
    pub fn resolve(&self, classes: &[&str]) -> (Value, Vec<Issue>) {
        let mut issues = Vec::new();
        let mut groups: Vec<(String, Vec<(String, Vec<D>)>)> = Vec::new();
        'cls: for raw in classes {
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
            path.sort_by_key(|p| rank(p));
            let key = path.join(".");
            match groups.iter_mut().find(|g| g.0 == key) {
                Some(g) => g.1.push((cls.into(), ds)),
                None => groups.push((key, vec![(cls.into(), ds)])),
            }
            // An opacity token with a dark value: the same class under `dark:` with that value,
            // first in its group so a `dark:` class the author wrote still wins.
            let dark = (!path.contains(&"dark") && utility.starts_with("opacity-"))
                .then(|| self.theme.dark.get(&format!("--{utility}")))
                .flatten()
                .and_then(|v| eval_num(v))
                .map(|t| if t.unit == "%" { t.n / 100.0 } else { t.n });
            if let Some(o) = dark {
                let dkey = std::iter::once("dark").chain(path.iter().copied()).collect::<Vec<_>>().join(".");
                let item = (cls.to_string(), vec![D::Set("opacity", n(o))]);
                match groups.iter_mut().find(|g| g.0 == dkey) {
                    Some(g) => g.1.insert(0, item),
                    None => groups.push((dkey, vec![item])),
                }
            }
        }
        groups.sort_by_key(|g| if g.0.is_empty() { 0 } else { g.0.split('.').count() });
        let mut style = Map::new();
        let mut base_vars: Map<String, Value> = Map::new();
        let mut base_place: (bool, [Option<Value>; 4]) = (false, Default::default());
        for (key, items) in &groups {
            let mut vars = base_vars.clone();
            let mut own: Vec<&str> = Vec::new();
            let mut triggers: Vec<&str> = Vec::new();
            for (_, ds) in items {
                for d in ds {
                    match d {
                        D::Var(k, v) => { vars.insert(k.to_string(), v.clone()); own.push(k); }
                        D::Trigger(t) => triggers.push(t),
                        _ => {}
                    }
                }
            }
            if key.is_empty() { base_vars = vars.clone() }
            let mut part = Map::new();
            let mut ins: [Option<Value>; 4] = Default::default();
            let mut ins_set = false;
            let mut widths: Option<[f64; 4]> = None;
            let mut inset_cls = String::new();
            for (cls, ds) in items {
                for d in ds {
                    match d {
                        D::Set(k, v) => { part.insert(k.to_string(), v.clone()); }
                        D::Corners(keys, px) => {
                            let mut c = match (part.get("corners"), part.get("radius")) {
                                (Some(Value::Array(a)), _) => a.iter().map(|x| x.as_f64().unwrap_or(0.0)).collect::<Vec<_>>(),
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
                            let w = widths.get_or_insert([0.0; 4]);
                            for s in sides.iter() { w[*s] = *px }
                        }
                        _ => {}
                    }
                }
            }
            if let Some(w) = widths {
                if w.iter().all(|x| *x == w[0]) { part.insert("bw".into(), n(w[0])); } else { part.insert("bws".into(), json!(w.iter().map(|x| round3(*x)).collect::<Vec<_>>())); }
            }
            let first = items[0].0.clone();
            if triggers.contains(&"text") {
                // The text size's own line height, unless a leading-* class set one.
                let l = vars.get("leading").filter(|v| !v.is_null()).or_else(|| if own.contains(&"text_lh") { vars.get("text_lh") } else { None });
                if let Some(Value::Object(l)) = l {
                    for (k, v) in l { part.insert(k.clone(), n(v.as_f64().unwrap())); }
                }
            }
            let touched = |k: &str| own.contains(&k);
            // As CSS: a class that declares box-shadow (shadow-*, inset-shadow-*, ring-N) composes
            // the shadow variables of its group; colour classes only set variables. Only what this
            // group's own classes touch is emitted.
            let boxed = triggers.contains(&"box");
            if boxed {
                let outer = vars.get("shadow").cloned().unwrap_or(json!([]));
                let inner = vars.get("inset_shadow").cloned().unwrap_or(json!([]));
                let recolor = |list: &Value, c: Option<&Value>| -> Vec<Value> {
                    list.as_array().map(|a| a.iter().map(|s| {
                        let mut s = s.as_array().unwrap().clone();
                        if let Some(c) = c.filter(|c| !c.is_null()) { s[4] = c.clone() }
                        Value::Array(s)
                    }).collect()).unwrap_or_default()
                };
                let outer = recolor(&outer, vars.get("shadow_color"));
                let inner = recolor(&inner, vars.get("inset_shadow_color"));
                // The inset shadows first, as CSS composes them (a theme shadow keeps its order).
                if touched("shadow") || touched("inset_shadow") || touched("shadow_color") || touched("inset_shadow_color") {
                    part.insert("shadow".into(), Value::Array(inner.into_iter().chain(outer).collect()));
                }
            }
            if boxed && (touched("ring_w") || touched("ring_color")) {
                let w = vars.get("ring_w").and_then(|v| v.as_f64());
                if let Some(w) = w && w > 0.0 {
                    // An inset ring is drawn inside the edge: offset by minus its width.
                    let inset = vars.get("ring_inset").is_some();
                    if vars.get("ring_offset").and_then(|v| v.as_f64()).is_some_and(|o| o > 0.0) {
                        issues.push(Issue { cls: first.clone(), message: "not supported: ring offsets".into() });
                    } else { match vars.get("ring_color") {
                        Some(c) => { part.insert("ring".into(), json!([w, if inset { -w } else { 0.0 }, c])); }
                        None => issues.push(Issue { cls: first.clone(), message: "not supported: a shadow or ring in currentColor (give it a colour)".into() }),
                    } }
                }
            }
            if triggers.contains(&"translate") {
                let g = |k: &str| vars.get(k).and_then(|v| v.as_f64()).unwrap_or(0.0);
                part.insert("off".into(), json!([g("tx"), g("ty")]));
            }
            if triggers.contains(&"grad") && !["from", "via", "to"].iter().any(|k| vars.contains_key(*k)) {
                // No stops: CSS draws nothing.
                part.insert("grad".into(), json!({"a": 180, "s": []}));
            } else if triggers.contains(&"grad") {
                let t = json!("#00000000");
                let pos = |k: &str, d: f64| vars.get(k).cloned().unwrap_or(json!(d));
                if ["from", "via", "to"].iter().any(|k| vars.get(*k) == Some(&json!("current"))) {
                    issues.push(Issue { cls: first.clone(), message: "not supported: gradient stop in currentColor".into() });
                }
                let mut stops = vec![json!([pos("from_pos", 0.0), vars.get("from").cloned().unwrap_or(t.clone())])];
                if let Some(v) = vars.get("via").filter(|v| !v.is_null()) { stops.push(json!([pos("via_pos", 0.5), v])) }
                stops.push(json!([pos("to_pos", 1.0), vars.get("to").cloned().unwrap_or(t)]));
                let mut g = json!({"a": vars.get("grad_a").cloned().unwrap_or(json!(180.0)), "s": stops});
                if let Some(c) = vars.get("grad_c") { g["c"] = c.clone() }
                part.insert("grad".into(), g);
            }
            if triggers.contains(&"transition_none") {
                part.insert("motion".into(), json!({"d": 0, "b": 0}));
            } else if triggers.iter().any(|t| ["transition", "duration", "ease"].contains(t)) {
                let d = vars.get("duration").and_then(|v| v.as_f64()).unwrap_or(0.15);
                let ease = vars.get("ease").and_then(|v| v.as_str()).map(str::to_string).unwrap_or_else(|| "cubic-bezier(0.4, 0, 0.2, 1)".into());
                let ease_cls = items.iter().find(|(_, ds)| ds.iter().any(|d| matches!(d, D::Var("ease", _)))).map(|(c, _)| c.clone()).unwrap_or(first.clone());
                // A curve no spring draws (ease-in, linear) is drawn exactly on an entrance or an
                // exit, which are tweens: on an element with enter-* or exit-*, it times those alone.
                let presence = part.contains_key("enter") || part.contains_key("exit");
                // A curve that leaves 0..1 (an overshoot) plays exactly, on its duration.
                let timed = vars.get("ease").and_then(|v| v.as_str()).and_then(timed_ease);
                match spring_for_ease(&ease) {
                    _ if timed.is_some() => { part.insert("motion".into(), json!({"d": d, "e": timed.unwrap()})); }
                    Ok(b) => { part.insert("motion".into(), json!({"d": d, "b": b})); }
                    Err(_) if presence && bezier_for_ease(&ease).is_some() => {
                        part.insert("presence".into(), json!({"d": d, "e": bezier_for_ease(&ease).unwrap()}));
                    }
                    Err(e) => {
                        let hint = if presence { "" } else { " (on an element with enter-* or exit-* classes it times the entrance and exit, which it draws exactly)" };
                        issues.push(Issue { cls: ease_cls, message: format!("not supported: {e}{hint}") })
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
            } else if ins_set && base_place.0 && !key.is_empty() {
                let mut all = base_place.1.clone();
                for i in 0..4 { if ins[i].is_some() { all[i] = ins[i].clone() } }
                part.insert("abs".into(), place(&all));
            } else if ins_set {
                issues.push(Issue { cls: inset_cls.clone(), message: "not supported: insets without `absolute` do nothing".into() });
            }
            if key.is_empty() { base_place = (triggers.contains(&"abs"), ins.clone()) }
            let path: Vec<&str> = if key.is_empty() { vec![] } else { key.split('.').collect() };
            if let Some(state) = path.iter().find(|p| state_props(p).is_some()) {
                let allowed = state_props(state).unwrap();
                for k in part.keys().cloned().collect::<Vec<_>>() {
                    if !allowed.contains(&k.as_str()) {
                        issues.push(Issue { cls: first.clone(), message: format!("\"{k}\" cannot change on {state} (supported: {})", allowed.join(", ")) });
                        part.remove(&k);
                    }
                }
            }
            // A text field's pseudo-elements: their one property moves onto the field.
            let mut path = path;
            if let Some((from, to)) = path.last().and_then(|p| pseudo(p)) {
                let which = path.pop().unwrap_or_default();
                for k in part.keys().cloned().collect::<Vec<_>>() {
                    let v = part.remove(&k).unwrap();
                    if k == from {
                        part.insert(to.to_string(), v);
                    } else {
                        issues.push(Issue { cls: first.clone(), message: format!("\"{k}\" cannot be set on {which}: (only {})", if from == "fill" { "a background colour" } else { "a text colour" }) });
                    }
                }
            }
            let mut target = &mut style;
            for p in &path {
                target = target.entry(p.to_string()).or_insert_with(|| Value::Object(Map::new())).as_object_mut().unwrap();
            }
            for (k, v) in part { target.insert(k, v); }
        }
        (Value::Object(style), issues)
    }

    /// The style a part of a styled component contributes, resolved with the classes before it
    /// (`ctx`): style(ctx ++ part), restricted to the keys the part's classes set on their own
    /// plus the keys whose value differs from style(ctx), recursively (tiwi-transform.mjs's
    /// `pickInContext`). Issues are those of the part's own classes, in context. A class that
    /// sets nothing alone or with `all` (every class of the component) is reported.
    pub fn resolve_in_context(&self, ctx: &[&str], part: &[&str], all: &[&str]) -> (Value, Vec<Issue>) {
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
        for c in &mine {
            if issues.iter().any(|i| i.cls == *c) { continue }
            let (alone, ai) = self.resolve(&[c]);
            if !is_empty(&alone) || !ai.is_empty() { continue }
            let rest: Vec<&str> = all.iter().copied().filter(|x| x.trim_matches('!') != *c).collect();
            let with: Vec<&str> = rest.iter().copied().chain(std::iter::once(*c)).collect();
            let (r0, _) = self.resolve(&rest);
            let (r1, _) = self.resolve(&with);
            if is_empty(&pick(&r1, &json!({}), &r0)) {
                issues.push(Issue { cls: c.to_string(), message: "has no effect: alone and with this component's other classes it sets nothing (a colour without its shadow, ring or gradient, or the reverse)".into() });
            }
        }
        (pick(&both, &own, &b), issues)
    }
}

fn is_empty(v: &Value) -> bool {
    v.as_object().is_none_or(|m| m.values().all(|x| x.is_object() && is_empty(x)))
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
