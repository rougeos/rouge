//! Tailwind classes to our style properties, when the app is compiled.
//!
//! The Rust twin of `tailwind-rune/src/resolve.mjs` in the React layer. That one asks Tailwind's
//! own engine for each class's CSS and maps the CSS onto our properties; Tailwind's engine is
//! JavaScript and cannot run inside a proc macro, so this crate maps the supported utility
//! families directly, reading the same theme: Tailwind v4's `theme.css` (vendored, 4.3.5), our
//! `rune.css` utilities (vendored) and the app's own CSS entry (its `@theme` tokens). The output
//! is the same style object (JSON) the TypeScript side emits, so one test compares the two
//! (`../conformance/`). Anything outside the supported families is rejected with a reason.

pub mod css;

use css::{Col, Num, Theme, eval_num, parse_color, round3, split_space};
use serde_json::{Map, Value, json};

pub const TAILWIND_THEME: &str = include_str!("../assets/theme.css");
pub const OUR_UTILITIES: &str = include_str!("../assets/rune.css");

#[derive(Clone, Debug, PartialEq)]
pub struct Issue {
    pub cls: String,
    /// "error" (unknown class), "unsupported" (known to Tailwind, not drawable by us), "info".
    pub level: &'static str,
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
    Note(String),
}

type R = Result<Vec<D>, (bool, String)>; // Err((unknown?, reason))

fn unknown<T>() -> Result<T, (bool, String)> {
    Err((true, "unknown class: Tailwind has no such utility, or this resolver does not know it".into()))
}
fn unsupported<T>(why: &str) -> Result<T, (bool, String)> {
    Err((false, format!("not supported: {why}")))
}
fn n(v: f64) -> Value {
    json!(round3(v))
}

const VARIANTS: &[(&str, &str)] = &[
    ("dark", "dark"), ("sm", "sm"), ("md", "md"), ("lg", "lg"), ("xl", "xl"), ("2xl", "xxl"), ("disabled", "disabled"),
    ("hover", "hover"), ("group-hover", "hover"), ("active", "press"), ("focus", "focus"), ("focus-visible", "focus"),
    ("focus-within", "focus"),
];
const OUTER: &[&str] = &["dark", "sm", "md", "lg", "xl", "xxl", "disabled"];
fn state_props(s: &str) -> Option<&'static [&'static str]> {
    match s {
        "hover" => Some(&["fill", "bc", "scale"]),
        "press" => Some(&["fill", "bc", "scale", "color", "off"]),
        "focus" => Some(&["fill", "bc", "ring"]),
        _ => None,
    }
}

/// `dark:hover:bg-[a:b]` -> (["dark", "hover"], "bg-[a:b]").
pub fn split_variants(cls: &str) -> (Vec<&str>, &str) {
    let mut parts = Vec::new();
    let (mut depth, mut start) = (0i32, 0);
    for (i, c) in cls.char_indices() {
        match c {
            '[' | '(' => depth += 1,
            ']' | ')' => depth -= 1,
            ':' if depth == 0 => {
                parts.push(&cls[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    (parts, &cls[start..])
}

impl Resolver {
    /// Tailwind's theme and our utilities, then the app's CSS entry (its `@theme` tokens).
    pub fn new(app_css: Option<&str>) -> Resolver {
        let mut theme = Theme::default();
        theme.add_css(TAILWIND_THEME);
        theme.add_css(OUR_UTILITIES);
        if let Some(c) = app_css { theme.add_css(c) }
        Resolver { theme }
    }

    // ------------------------------------------------------------ values

    /// A spacing value: `4` (4 x --spacing), `2.5`, `px`, `[7px]`. Points.
    fn spacing(&self, v: &str) -> Option<f64> {
        if v == "px" { return Some(1.0) }
        if let Some(a) = arbitrary(v) { return eval_num(&a).filter(|n| n.unit == "px" || n.unit == "").map(|n| n.n) }
        let k: f64 = v.parse().ok()?;
        if (k * 4.0).fract() != 0.0 || k < 0.0 { return None }
        let unit = eval_num(self.theme.var("--spacing")?)?;
        Some(round3(unit.n * k))
    }

    /// A theme colour (`red-500`, `accent`), `white`, an arbitrary `[#f25966]`, with an optional
    /// opacity modifier (`/50`, `/[0.3]`).
    fn color(&self, v: &str) -> Option<Col> {
        let (base, alpha) = match v.rsplit_once('/') {
            // A slash inside an arbitrary value (`[rgb(0_0_0/0.5)]`) is not a modifier.
            Some((b, a)) if b.matches('[').count() == b.matches(']').count() => (b, Some(a)),
            _ => (v, None),
        };
        let c = if let Some(a) = arbitrary(base) {
            parse_color(&a)?
        } else {
            match base {
                "inherit" | "current" if alpha.is_none() => Col::Current,
                "transparent" => Col::One([0.0; 4]),
                _ => parse_color(self.theme.var(&format!("--color-{base}"))?)?,
            }
        };
        match alpha {
            None => Some(c),
            Some(a) => {
                let k = if let Some(x) = arbitrary(a) { eval_num(&x).map(|n| if n.unit == "%" { n.n / 100.0 } else { n.n })? } else { a.parse::<f64>().ok()? / 100.0 };
                Some(c.scale_alpha(k))
            }
        }
    }

    fn named_px(&self, var: &str) -> Option<f64> {
        let n = eval_num(self.theme.var(var)?)?;
        (n.unit == "px").then_some(n.n)
    }

    /// A size for w-/h-/size-: spacing, fraction, full, fit, px, arbitrary, container names (w and max-w).
    fn size(&self, v: &str, containers: bool) -> Option<Value> {
        match v {
            "full" | "screen" | "dvh" | "svh" => return Some(json!("full")),
            "fit" | "min" | "max" => return Some(json!("fit")),
            "auto" => return Some(Value::Null),
            _ => {}
        }
        if let Some((a, b)) = v.split_once('/')
            && let (Ok(a), Ok(b)) = (a.parse::<f64>(), b.parse::<f64>()) {
            return Some(json!(format!("{}%", fmt_num(round3(a / b * 100.0)))));
        }
        if let Some(a) = arbitrary(v) {
            let x = eval_num(&a)?;
            return match x.unit { "px" | "" => Some(n(x.n)), "%" => Some(json!(format!("{}%", fmt_num(x.n)))), _ => None };
        }
        if let Some(px) = self.spacing(v) { return Some(n(px)) }
        if containers && let Some(px) = self.named_px(&format!("--container-{v}")) { return Some(n(px)) }
        None
    }

    // ------------------------------------------------------------ one utility

    fn utility(&self, u: &str) -> R {
        use D::*;
        let (neg, u) = match u.strip_prefix('-') { Some(r) => (true, r), None => (false, u) };
        let sign = if neg { -1.0 } else { 1.0 };
        let neg_ok = |r: R| -> R { r };
        if neg && !["m", "mx", "my", "mt", "mr", "mb", "ml", "ms", "me", "mbs", "mbe", "translate", "translate-x", "translate-y", "rotate", "top", "left", "inset"].iter().any(|p| u.starts_with(&format!("{p}-"))) {
            return unknown();
        }
        // Our own utilities (rune.css), declared with @utility.
        if let Some(decls) = self.theme.utilities.get(u) {
            let mut out = Vec::new();
            for (p, v) in decls {
                let parts = split_space(v);
                let f = |i: usize, d: f64| parts.get(i).and_then(|x| x.parse::<f64>().ok()).unwrap_or(d);
                match p.as_str() {
                    "--rune-spring" => out.push(Set("motion", json!({"d": f(0, 0.5), "b": f(1, 0.0)}))),
                    "--rune-enter" => out.push(Set("enter", json!(v))),
                    "--rune-exit" => out.push(Set("exit", json!(v))),
                    "--rune-loop" => out.push(Set("loop", json!({"k": parts[0], "p": f(1, 3.0), "to": [f(2, 0.5), f(3, 0.0)]}))),
                    "--rune-group" => out.push(Set("group", json!(true))),
                    _ => return unsupported(&format!("{p} in @utility {u}")),
                }
            }
            return Ok(out);
        }
        let ok = |v: Vec<D>| -> R { Ok(v) };
        let exact: Option<R> = match u {
            "flex" => Some(ok(vec![Set("dir", json!("row"))])),
            "inline-flex" => Some(ok(vec![Set("dir", json!("row")), Note("partly: inline-flex is a flex row".into())])),
            "block" | "flow-root" | "relative" | "static" | "overflow-visible" | "border-solid" | "shadow-none" | "animate-none" => {
                if u == "shadow-none" { Some(ok(vec![Var("shadow", json!([])), Trigger("shadow")])) } else { Some(ok(vec![])) }
            }
            "hidden" => Some(ok(vec![Set("hidden", json!(true))])),
            "invisible" => Some(ok(vec![Set("opacity", json!(0.0)), Note("partly: drawn transparent, still hit-tested".into())])),
            "visible" => Some(ok(vec![])),
            "overflow-x-hidden" | "overflow-y-hidden" => Some(ok(vec![Set("clip", json!(true)), Note("partly: clips both axes".into())])),
            "flex-row" => Some(ok(vec![Set("dir", json!("row"))])),
            "flex-col" => Some(ok(vec![Set("dir", json!("col"))])),
            "flex-row-reverse" | "flex-col-reverse" => Some(unsupported("reversed order is not supported")),
            "flex-wrap" => Some(ok(vec![Set("wrap", json!(true))])),
            "flex-nowrap" => Some(ok(vec![Set("wrap", json!(false))])),
            "grow" => Some(ok(vec![Set("grow", json!(1.0))])),
            "shrink" => Some(ok(vec![Set("shrink", json!(1.0))])),
            "flex-1" | "flex-auto" => Some(ok(vec![Set("grow", json!(1.0)), Set("shrink", json!(1.0))])),
            "flex-initial" => Some(ok(vec![Set("grow", json!(0.0)), Set("shrink", json!(1.0))])),
            "flex-none" => Some(ok(vec![Set("grow", json!(0.0)), Set("shrink", json!(0.0))])),
            "absolute" => Some(ok(vec![Trigger("abs")])),
            "fixed" | "sticky" => Some(unsupported(&format!("position {u}"))),
            "overflow-hidden" | "overflow-clip" => Some(ok(vec![Set("clip", json!(true))])),
            "overflow-auto" | "overflow-scroll" | "overflow-y-auto" | "overflow-x-auto" => Some(unsupported("scrolling is the scroll element, not a class")),
            "border" => Some(ok(vec![Set("bw", json!(1.0))])),
            "border-none" => Some(ok(vec![Set("bw", json!(0.0))])),
            "border-dashed" | "border-dotted" | "border-double" => Some(unsupported("border styles other than solid")),
            "rounded" => Some(self.radius_var("--radius", &[0, 1, 2, 3])),
            "shadow" => Some(self.shadow_size("--shadow")),
            "ring" => Some(ok(vec![Var("ring_w", json!(1.0)), Trigger("shadow")])),
            "transition" | "transition-all" | "transition-colors" | "transition-opacity" | "transition-shadow" | "transition-transform" => Some(ok(vec![Trigger("transition")])),
            "italic" => Some(ok(vec![Set("italic", json!(true))])),
            "not-italic" => Some(ok(vec![Set("italic", json!(false))])),
            "truncate" => Some(ok(vec![Set("clip", json!(true)), Set("truncate", json!(true))])),
            "font-mono" => Some(ok(vec![Set("mono", json!(true))])),
            "font-sans" => Some(ok(vec![Set("mono", json!(false))])),
            "font-serif" => Some(unsupported("font families other than sans and mono")),
            "select-none" => Some(ok(vec![Set("select", json!(false))])),
            "select-text" | "select-all" | "select-auto" => Some(ok(vec![Set("select", json!(true))])),
            "whitespace-normal" => Some(ok(vec![Set("wrap_text", json!(true))])),
            "whitespace-nowrap" => Some(ok(vec![])),
            "break-words" | "break-all" => Some(ok(vec![Set("wrap_text", json!(true)), Note("partly: wraps at the element width".into())])),
            "group" => Some(ok(vec![Set("group", json!(true))])),
            "aspect-square" => Some(ok(vec![Set("aspect", json!(1.0))])),
            "aspect-video" => Some(ok(vec![Set("aspect", n(16.0 / 9.0))])),
            "sr-only" => Some(unsupported("sr-only is not mapped")),
            _ => None,
        };
        if let Some(r) = exact { return r; }
        // Families by prefix, longest prefix first where they overlap.
        let after = |p: &str| u.strip_prefix(p);
        if u.starts_with("space-") || u.starts_with("divide-") {
            return unsupported("it styles children or siblings (a CSS selector we have no equivalent of)");
        }
        if let Some(v) = after("items-") {
            return match v { "start" | "center" | "end" | "stretch" | "baseline" => ok(vec![Set("items", json!(v))]), "baseline-last" => unsupported("last baseline"), _ => unknown() };
        }
        if let Some(v) = after("justify-") {
            let j = match v { "start" | "normal" => "start", "center" => "center", "end" => "end", "between" => "between", "around" => "around", "evenly" => "evenly", _ => return if v.starts_with("items-") || v.starts_with("self-") { unsupported("justify-items and justify-self") } else { unknown() } };
            return ok(vec![Set("justify", json!(j))]);
        }
        if let Some(v) = after("self-") {
            return match v { "auto" | "start" | "center" | "end" | "stretch" | "baseline" => ok(vec![Set("self", json!(v))]), _ => unknown() };
        }
        if let Some(v) = after("flex-") && let Ok(g) = v.parse::<f64>() {
            return ok(vec![Set("grow", json!(g)), Set("shrink", json!(1.0))]);
        }
        if let Some(v) = after("grow-") { return v.parse::<f64>().map(|g| vec![Set("grow", json!(g))]).map_err(|_| (true, "unknown class".into())); }
        if let Some(v) = after("shrink-") { return v.parse::<f64>().map(|g| vec![Set("shrink", json!(g))]).map_err(|_| (true, "unknown class".into())); }
        if let Some(v) = after("gap-x-").or_else(|| after("gap-y-")) {
            return self.spacing(v).map(|p| vec![Set("gap", n(p)), Note("partly: one gap for both axes".into())]).ok_or((true, "unknown class".into()));
        }
        if let Some(v) = after("gap-") { return self.spacing(v).map(|p| vec![Set("gap", n(p))]).ok_or((true, "unknown class".into())); }
        for (p, keys) in [
            ("px-", &["pl", "pr"][..]), ("py-", &["pt", "pb"]), ("pt-", &["pt"]), ("pr-", &["pr"]), ("pb-", &["pb"]), ("pl-", &["pl"]),
            ("ps-", &["pl"]), ("pe-", &["pr"]), ("pbs-", &["pt"]), ("pbe-", &["pb"]), ("p-", &["pt", "pr", "pb", "pl"]),
            ("mx-", &["ml", "mr"]), ("my-", &["mt", "mb"]), ("mt-", &["mt"]), ("mr-", &["mr"]), ("mb-", &["mb"]), ("ml-", &["ml"]),
            ("ms-", &["ml"]), ("me-", &["mr"]), ("mbs-", &["mt"]), ("mbe-", &["mb"]), ("m-", &["mt", "mr", "mb", "ml"]),
        ] {
            if let Some(v) = after(p) {
                if v == "auto" { return unsupported("auto margins") }
                let px = self.spacing(v).ok_or((true, "unknown class".to_string()))?;
                let keys: Vec<&'static str> = keys.to_vec();
                return neg_ok(Ok(keys.into_iter().map(|k| Set(k, n(sign * px))).collect()));
            }
        }
        for (p, keys, containers, point_only) in [
            ("size-", &["w", "h"][..], false, false), ("min-w-", &["min_w"], true, true), ("max-w-", &["max_w"], true, true),
            ("min-h-", &["min_h"], false, true), ("max-h-", &["max_h"], false, true), ("w-", &["w"], true, false), ("h-", &["h"], false, false),
            ("min-inline-", &["min_w"], true, true), ("max-inline-", &["max_w"], true, true), ("min-block-", &["min_h"], false, true),
            ("max-block-", &["max_h"], false, true), ("inline-", &["w"], true, false), ("block-", &["h"], false, false),
        ] {
            if let Some(v) = after(p) {
                if point_only && v == "none" { return ok(vec![]) }
                let s = self.size(v, containers).ok_or((true, "unknown class".to_string()))?;
                if s.is_null() { return ok(vec![]) }
                if point_only && !s.is_number() { return unsupported(&format!("only point {} lengths are supported", keys[0])) }
                return ok(keys.iter().map(|k| Set(k, s.clone())).collect());
            }
        }
        for (p, keys) in [("inset-x-", &["left"][..]), ("inset-y-", &["top"]), ("inset-", &["top", "left"]), ("top-", &["top"]), ("left-", &["left"])] {
            if let Some(v) = after(p) {
                let px = self.spacing(v).ok_or((true, "unknown class".to_string()))?;
                return ok(keys.iter().map(|k| Var(if *k == "top" { "inset_top" } else { "inset_left" }, n(sign * px))).chain([Trigger("inset")]).collect());
            }
        }
        if after("right-").is_some() || after("bottom-").is_some() || after("inset-e-").is_some() {
            return unsupported("right/bottom insets: absolute children are placed from the top-left");
        }
        if after("z-").is_some() { return unsupported("z-index: we paint in tree order") }
        if let Some(v) = after("opacity-") {
            let o = if let Some(a) = arbitrary(v) { eval_num(&a).map(|x| if x.unit == "%" { x.n / 100.0 } else { x.n }) } else { v.parse::<f64>().ok().map(|x| x / 100.0) };
            return o.map(|o| vec![Set("opacity", n(o))]).ok_or((true, "unknown class".into()));
        }
        if let Some(v) = after("bg-linear-") {
            let a = match v {
                "to-t" => 0.0, "to-tr" => 45.0, "to-r" => 90.0, "to-br" => 135.0, "to-b" => 180.0, "to-bl" => 225.0, "to-l" => 270.0, "to-tl" => 315.0,
                _ => v.parse::<f64>().map_err(|_| (true, "unknown class".to_string()))?,
            };
            return ok(vec![Var("grad_a", json!(a)), Trigger("grad")]);
        }
        if after("bg-radial").is_some() || after("bg-conic").is_some() { return unsupported("radial and conic gradients are not mapped") }
        for (p, var) in [("from-", "from"), ("via-", "via"), ("to-", "to")] {
            if let Some(v) = after(p) {
                let c = self.color(v).ok_or((true, "unknown class".to_string()))?;
                return ok(vec![Var(var, c.to_json())]);
            }
        }
        if let Some(v) = after("bg-") {
            let c = self.color(v).ok_or((true, "unknown class".to_string()))?;
            if c == Col::Current { return unsupported("currentColor is not tracked") }
            return ok(vec![Set("fill", c.to_json())]);
        }
        if let Some(v) = after("text-") {
            match v {
                "left" | "start" => return ok(vec![Set("align", json!("start"))]),
                "center" => return ok(vec![Set("align", json!("center"))]),
                "right" | "end" => return ok(vec![Set("align", json!("end"))]),
                "justify" => return unsupported("text-align justify"),
                _ => {}
            }
            if let Some(px) = self.named_px(&format!("--text-{v}")) {
                let lh = self.theme.var(&format!("--text-{v}--line-height")).and_then(eval_num);
                return ok(vec![Set("size", n(px)), Var("text_lh", lh.map(|l| json!(l.n)).unwrap_or(Value::Null)), Trigger("text")]);
            }
            if let Some(a) = arbitrary(v)
                && let Some(x) = eval_num(&a) && x.unit == "px" {
                return ok(vec![Set("size", n(x.n))]);
            }
            let c = self.color(v).ok_or((true, "unknown class".to_string()))?;
            if c == Col::Current { return unsupported("currentColor is not tracked") }
            return ok(vec![Set("color", c.to_json())]);
        }
        if let Some(v) = after("font-") {
            if let Some(w) = self.theme.var(&format!("--font-weight-{v}")) { return ok(vec![Set("weight", json!(w.parse::<f64>().unwrap_or(400.0)))]) }
            if let Some(a) = arbitrary(v) && let Ok(w) = a.parse::<f64>() { return ok(vec![Set("weight", json!(w))]) }
            return unknown();
        }
        if let Some(v) = after("leading-") {
            if v == "none" { return ok(vec![Set("lhr", json!(1.0)), Var("leading", json!({"lhr": 1.0}))]) }
            if let Some(x) = self.theme.var(&format!("--leading-{v}")).and_then(eval_num) { return ok(vec![Set("lhr", n(x.n)), Var("leading", json!({"lhr": x.n}))]) }
            if let Some(a) = arbitrary(v) {
                let x = eval_num(&a).ok_or((true, "unknown class".to_string()))?;
                return match x.unit { "px" => ok(vec![Set("lh", n(x.n)), Var("leading", json!({"lh": x.n}))]), "" => ok(vec![Set("lhr", n(x.n)), Var("leading", json!({"lhr": x.n}))]), _ => unsupported("line-height unit") };
            }
            let px = self.spacing(v).ok_or((true, "unknown class".to_string()))?;
            return ok(vec![Set("lh", n(px)), Var("leading", json!({"lh": px}))]);
        }
        if let Some(v) = after("tracking-") {
            let x = if let Some(a) = arbitrary(v) { eval_num(&a) } else { self.theme.var(&format!("--tracking-{v}")).and_then(eval_num) };
            let x = x.ok_or((true, "unknown class".to_string()))?;
            return ok(vec![Set("tracking", n(if x.unit == "em" { x.n } else { x.n / 16.0 }))]);
        }
        if let Some(v) = after("line-clamp-") {
            if v == "none" { return ok(vec![]) }
            let k: u64 = v.parse().map_err(|_| (true, "unknown class".to_string()))?;
            return ok(vec![Set("clip", json!(true)), Set("lines", json!(k))]);
        }
        if let Some(v) = after("border-") {
            if ["x-", "y-", "t-", "r-", "b-", "l-", "s-", "e-"].iter().any(|p| v.starts_with(p)) || ["x", "y", "t", "r", "b", "l", "s", "e"].contains(&v) {
                return unsupported("per-side borders are not mapped");
            }
            if let Ok(w) = v.parse::<f64>() { return ok(vec![Set("bw", json!(w))]) }
            if let Some(a) = arbitrary(v) && let Some(x) = eval_num(&a) && x.unit == "px" { return ok(vec![Set("bw", n(x.n))]) }
            let c = self.color(v).ok_or((true, "unknown class".to_string()))?;
            if c == Col::Current { return unsupported("currentColor is not tracked") }
            return ok(vec![Set("bc", c.to_json())]);
        }
        if let Some(v) = after("rounded-") {
            let (corners, size): (&'static [usize], &str) = match v.split_once('-') {
                Some(("t", s)) => (&[0, 1], s), Some(("r", s)) => (&[1, 2], s), Some(("b", s)) => (&[2, 3], s), Some(("l", s)) => (&[0, 3], s),
                Some(("tl", s)) | Some(("ss", s)) => (&[0], s), Some(("tr", s)) | Some(("se", s)) => (&[1], s),
                Some(("br", s)) | Some(("ee", s)) => (&[2], s), Some(("bl", s)) | Some(("es", s)) => (&[3], s),
                Some(("s", s)) => (&[0, 3], s), Some(("e", s)) => (&[1, 2], s),
                _ => match v { "t" => (&[0, 1], ""), "r" => (&[1, 2], ""), "b" => (&[2, 3], ""), "l" => (&[0, 3], ""), _ => (&[0, 1, 2, 3], v) },
            };
            let px = match size {
                "" => self.named_px("--radius"),
                "none" => Some(0.0),
                "full" => Some(9999.0),
                s => match arbitrary(s) { Some(a) => eval_num(&a).filter(|x| x.unit == "px").map(|x| x.n), None => self.named_px(&format!("--radius-{s}")) },
            };
            return px.map(|p| vec![Corners(corners, p)]).ok_or((true, "unknown class".into()));
        }
        if let Some(v) = after("shadow-") {
            if self.theme.var(&format!("--shadow-{v}")).is_some() { return self.shadow_size(&format!("--shadow-{v}")) }
            if v == "inner" || v.starts_with("inset") { return unsupported("inset shadows") }
            let c = self.color(v).ok_or((true, "unknown class".to_string()))?;
            return ok(vec![Var("shadow_color", c.to_json())]);
        }
        if let Some(v) = after("ring-") {
            if v.starts_with("offset") || v == "inset" { return unsupported("ring offsets and inset rings are not mapped") }
            if let Ok(w) = v.parse::<f64>() { return ok(vec![Var("ring_w", json!(w)), Trigger("shadow")]) }
            let c = self.color(v).ok_or((true, "unknown class".to_string()))?;
            return ok(vec![Var("ring_color", c.to_json())]);
        }
        for (p, key) in [("backdrop-blur-", "bblur"), ("blur-", "blur")] {
            if let Some(v) = after(p) {
                let px = if v == "none" { Some(0.0) } else { self.named_px(&format!("--blur-{v}")) };
                return px.map(|x| vec![Set(key, n(x))]).ok_or((true, "unknown class".into()));
            }
        }
        if u == "blur" { return ok(vec![Set("blur", json!(8.0))]) }
        if after("brightness-").is_some() || after("contrast-").is_some() || after("grayscale").is_some() || after("saturate-").is_some() || after("drop-shadow").is_some() {
            return unsupported("filters other than blur");
        }
        if after("translate-z-").is_some() || u == "translate-3d" { return unsupported("3D transforms") }
        for (p, vars) in [("translate-x-", &["tx"][..]), ("translate-y-", &["ty"]), ("translate-", &["tx", "ty"])] {
            if let Some(v) = after(p) {
                if v.contains('/') || v == "full" { return unsupported("percentage translations") }
                let px = self.spacing(v).ok_or((true, "unknown class".to_string()))?;
                return ok(vars.iter().map(|k| Var(k, n(sign * px))).chain([Trigger("translate")]).collect());
            }
        }
        if let Some(v) = after("scale-") {
            if let Some(x) = v.strip_prefix("x-") && let Ok(k) = x.parse::<f64>() {
                return ok(vec![Set("scale", n(k / 100.0)), Note("partly: non-uniform scale: x used".into())]);
            }
            if v.starts_with("y-") || v.starts_with("z-") || v == "3d" { return unsupported("non-uniform scale") }
            let k: f64 = v.parse().map_err(|_| (true, "unknown class".to_string()))?;
            return ok(vec![Set("scale", n(k / 100.0))]);
        }
        if let Some(v) = after("rotate-") {
            let d: f64 = if let Some(a) = arbitrary(v) { eval_num(&a).map(|x| x.n).ok_or((true, "unknown class".to_string()))? } else { v.parse().map_err(|_| (true, "unknown class".to_string()))? };
            return ok(vec![Set("rot", n(sign * d))]);
        }
        if let Some(v) = after("duration-") {
            let ms: f64 = v.parse().map_err(|_| (true, "unknown class".to_string()))?;
            return ok(vec![Var("duration", n(ms / 1000.0)), Trigger("duration")]);
        }
        if let Some(v) = after("ease-") {
            let e = match v { "linear" => "linear", "in" | "out" | "in-out" => v, _ => return unknown() };
            return ok(vec![Var("ease", json!(e)), Trigger("ease")]);
        }
        if after("delay-").is_some() { return unsupported("transition delays") }
        if let Some(v) = after("animate-") {
            let spec = self.theme.var(&format!("--animate-{v}")).ok_or((true, "unknown class".to_string()))?;
            let parts = split_space(spec);
            let p = parts.get(1).and_then(|x| eval_num(x)).map(|x| x.n).unwrap_or(1.0);
            let mut out = vec![Set("loop", json!({"k": v, "p": p}))];
            if v != "spin" { out.push(Note("partly: approximated with a renderer-owned loop".into())) }
            return ok(out);
        }
        if let Some(v) = after("aspect-") {
            let a = arbitrary(v).ok_or((true, "unknown class".to_string()))?;
            let (x, y) = a.split_once('/').unwrap_or((&a, "1"));
            let (x, y): (f64, f64) = (x.trim().parse().map_err(|_| (true, "bad".to_string()))?, y.trim().parse().unwrap_or(1.0));
            return ok(vec![Set("aspect", n(x / y))]);
        }
        if after("cursor-").is_some() { return ok(vec![Note("partly: the cursor is set per role".into())]) }
        if after("mask-").is_some() || after("mix-blend-").is_some() || after("grid").is_some() || after("col-").is_some() || after("row-").is_some() {
            return unsupported("not mapped (masks, blend modes, grid)");
        }
        unknown()
    }

    fn radius_var(&self, var: &str, corners: &'static [usize]) -> R {
        self.named_px(var).map(|p| vec![D::Corners(corners, p)]).ok_or((true, "unknown class".into()))
    }

    /// `--shadow-md: 0 4px 6px -1px rgb(0 0 0 / 0.1), ...` -> a list of [y, blur, spread, colour].
    fn shadow_size(&self, var: &str) -> R {
        let v = self.theme.var(var).ok_or((true, "unknown class".to_string()))?;
        let mut list = Vec::new();
        for s in css::split_top(v, ',') {
            let toks = split_space(&s);
            if toks.first().map(|t| t.as_str()) == Some("inset") { return unsupported("inset shadows") }
            let (mut nums, mut col) = (Vec::new(), Vec::new());
            for t in &toks { match eval_num(t) { Some(x) => nums.push(x.n), None => col.push(t.clone()) } }
            let c = if col.is_empty() { Col::One([0.0, 0.0, 0.0, 0.1]) } else { parse_color(&col.join(" ")).unwrap_or(Col::Current) };
            list.push(json!([nums.get(1).copied().unwrap_or(0.0), nums.get(2).copied().unwrap_or(0.0), nums.get(3).copied().unwrap_or(0.0), c.to_json()]));
        }
        Ok(vec![D::Var("shadow", Value::Array(list)), D::Trigger("shadow")])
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
                        if v == "group-hover" { issues.push(Issue { cls: cls.into(), level: "info", message: "partly: needs `group` on an ancestor".into() }) }
                        if v == "focus-within" { issues.push(Issue { cls: cls.into(), level: "info", message: "partly: treated as focus of the element itself".into() }) }
                        path.push(p)
                    }
                    None => {
                        let why = if v.starts_with("peer") { "peer-* variants need sibling state we do not expose" }
                            else if v.starts_with("group-") { "only group-hover is mapped" }
                            else if ["first", "last", "odd", "even", "only"].contains(&v) { "structural variants are not mapped; use the index in code" }
                            else if ["before", "after", "placeholder", "selection", "marker", "file"].contains(&v) { "pseudo-elements" }
                            else { "this variant is not mapped" };
                        issues.push(Issue { cls: cls.into(), level: "unsupported", message: format!("variant \"{v}:\" is not supported: {why}") });
                        continue 'cls;
                    }
                }
            }
            let ds = match self.utility(utility) {
                Ok(d) => d,
                Err((unk, why)) => {
                    issues.push(Issue { cls: cls.into(), level: if unk { "error" } else { "unsupported" }, message: why });
                    continue;
                }
            };
            for d in &ds { if let D::Note(m) = d { issues.push(Issue { cls: cls.into(), level: "info", message: m.clone() }) } }
            path.sort_by_key(|p| !OUTER.contains(p));
            let key = path.join(".");
            match groups.iter_mut().find(|g| g.0 == key) {
                Some(g) => g.1.push((cls.into(), ds)),
                None => groups.push((key, vec![(cls.into(), ds)])),
            }
        }
        groups.sort_by_key(|g| g.0.len());
        let mut style = Map::new();
        let mut base_vars: Map<String, Value> = Map::new();
        for (key, items) in &groups {
            let mut vars = base_vars.clone();
            let mut triggers: Vec<&str> = Vec::new();
            for (_, ds) in items {
                for d in ds {
                    match d {
                        D::Var(k, v) => { vars.insert(k.to_string(), v.clone()); }
                        D::Trigger(t) => triggers.push(t),
                        _ => {}
                    }
                }
            }
            if key.is_empty() { base_vars = vars.clone() }
            let mut part = Map::new();
            for (_, ds) in items {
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
                        _ => {}
                    }
                }
            }
            let first = items[0].0.clone();
            if triggers.contains(&"text") {
                // The text size's own line height, unless a leading-* class set one.
                if let Some(l) = vars.get("leading") {
                    part.remove("lhr");
                    part.remove("lh");
                    for (k, v) in l.as_object().unwrap() { part.insert(k.clone(), n(v.as_f64().unwrap())); }
                } else if let Some(l) = vars.get("text_lh").and_then(|v| v.as_f64()) {
                    part.insert("lhr".into(), n(l));
                }
            }
            if triggers.contains(&"shadow") {
                part.remove("shadow");
                part.remove("ring");
                if let Some(Value::Array(list)) = vars.get("shadow") {
                    let over = vars.get("shadow_color").cloned();
                    let mut best: Option<(f64, f64, f64, Value)> = None;
                    for s in list {
                        let a = s.as_array().unwrap();
                        let (y, blur, spread) = (a[0].as_f64().unwrap(), a[1].as_f64().unwrap(), a[2].as_f64().unwrap());
                        let c = over.clone().unwrap_or(a[3].clone());
                        if c.is_null() || (c == json!("#00000000") && blur == 0.0 && spread == 0.0) { continue }
                        if best.as_ref().is_none_or(|b| blur > b.1) { best = Some((y, blur, spread, c)) }
                    }
                    if let Some((y, blur, spread, c)) = best { part.insert("shadow".into(), json!([round3(y), round3(blur + spread.max(0.0)), c])); }
                }
                if let Some(w) = vars.get("ring_w").and_then(|v| v.as_f64())
                    && let Some(c) = vars.get("ring_color").filter(|c| !c.is_null()) && w > 0.0 {
                    part.insert("ring".into(), json!([w, 0.0, c]));
                }
            }
            if triggers.contains(&"translate") {
                let g = |k: &str| vars.get(k).and_then(|v| v.as_f64()).unwrap_or(0.0);
                part.insert("off".into(), json!([g("tx"), g("ty")]));
            }
            if triggers.contains(&"grad") {
                let mut stops = Vec::new();
                let t = json!("#00000000");
                stops.push(json!([0.0, vars.get("from").cloned().unwrap_or(t.clone())]));
                if let Some(v) = vars.get("via") { stops.push(json!([0.5, v])) }
                stops.push(json!([1.0, vars.get("to").cloned().unwrap_or(t)]));
                part.insert("grad".into(), json!({"a": vars.get("grad_a").cloned().unwrap_or(json!(180.0)), "s": stops}));
            }
            let has_t = triggers.contains(&"transition");
            if has_t || triggers.contains(&"duration") || triggers.contains(&"ease") {
                let d = if has_t || triggers.contains(&"duration") { vars.get("duration").and_then(|v| v.as_f64()).unwrap_or(0.15) } else { 0.15 };
                part.insert("motion".into(), json!({"d": d, "b": 0.0}));
                if let Some(e) = vars.get("ease").and_then(|v| v.as_str()) && e != "out" && e != "in-out" {
                    issues.push(Issue { cls: first.clone(), level: "info", message: format!("partly: easing {e} becomes a spring with no bounce") });
                }
            }
            let (il, it) = (vars.get("inset_left").and_then(|v| v.as_f64()), vars.get("inset_top").and_then(|v| v.as_f64()));
            if triggers.contains(&"abs") {
                part.insert("abs".into(), json!([il.unwrap_or(0.0), it.unwrap_or(0.0)]));
            } else if triggers.contains(&"inset") {
                issues.push(Issue { cls: first.clone(), level: "unsupported", message: "insets without `absolute` do nothing".into() });
            }
            let path: Vec<&str> = if key.is_empty() { vec![] } else { key.split('.').collect() };
            if let Some(state) = path.iter().find(|p| state_props(p).is_some()) {
                let allowed = state_props(state).unwrap();
                for k in part.keys().cloned().collect::<Vec<_>>() {
                    if !allowed.contains(&k.as_str()) {
                        issues.push(Issue { cls: first.clone(), level: "unsupported", message: format!("\"{k}\" cannot change on {state} (supported: {})", allowed.join(", ")) });
                        part.remove(&k);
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

    /// The style a part of a styled component contributes, resolved in the context of the
    /// component's base classes: style(base ++ part), restricted to the keys the part's classes
    /// set on their own plus the keys whose value differs from style(base), recursively. So a
    /// variant `shadow-red-200` recolours the base's `shadow-md`, and a variant that repeats a
    /// base value still wins over an earlier variant. A class that changes nothing even in
    /// context is reported.
    pub fn resolve_in_context(&self, base: &[&str], part: &[&str]) -> (Value, Vec<Issue>) {
        let (b, _) = self.resolve(base);
        let both_list: Vec<&str> = base.iter().chain(part.iter()).copied().collect();
        let (both, both_issues) = self.resolve(&both_list);
        let (own, _) = self.resolve(part);
        let mut issues: Vec<Issue> = both_issues.into_iter().filter(|i| part.iter().any(|c| c.trim_matches('!') == i.cls)).collect();
        for c in part {
            if issues.iter().any(|i| i.cls == c.trim_matches('!') && i.level != "info") { continue }
            let (alone, _) = self.resolve(&[c]);
            let with: Vec<&str> = base.iter().chain(std::iter::once(c)).copied().collect();
            let (ctx, _) = self.resolve(&with);
            if is_empty(&alone) && ctx == b {
                issues.push(Issue { cls: c.to_string(), level: "error", message: "has no effect here: it modifies a property (a shadow, ring or gradient) that neither the base classes nor this part set".into() });
            }
        }
        (pick(&both, &own, &b), issues)
    }
}

fn is_empty(v: &Value) -> bool {
    v.as_object().is_none_or(|m| m.values().all(|x| x.is_object() && is_empty(x)))
}

fn pick(both: &Value, own: &Value, base: &Value) -> Value {
    let mut out = Map::new();
    let empty = Map::new();
    let (bo, oo, ba) = (both.as_object().unwrap_or(&empty), own.as_object().unwrap_or(&empty), base.as_object().unwrap_or(&empty));
    for (k, v) in bo {
        if v.is_object() {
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

#[allow(dead_code)]
fn _num(_: Num) {}
