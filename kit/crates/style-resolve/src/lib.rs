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

use css::{Col, Theme, eval_linear, eval_num, parse_color, round3, split_space, split_top};
use serde_json::{Map, Value, json};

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

const VARIANTS: &[(&str, &str)] = &[
    ("dark", "dark"), ("inactive", "inactive"), ("sm", "sm"), ("md", "md"), ("lg", "lg"), ("xl", "xl"), ("2xl", "xxl"),
    ("disabled", "disabled"), ("aria-disabled", "disabled"), ("open", "open"), ("aria-expanded", "open"),
    ("checked", "checked"), ("aria-checked", "checked"), ("selected", "selected"), ("aria-selected", "selected"),
    ("highlighted", "highlighted"), ("invalid", "invalid"), ("aria-invalid", "invalid"),
    ("hover", "hover"), ("group-hover", "hover"), ("active", "press"), ("group-active", "group_press"), ("adjacent-active", "adjacent_press"), ("group-focus-visible", "group_focus_visible"), ("focus", "focus"), ("focus-visible", "focus_visible"),
    ("placeholder", "placeholder"), ("selection", "selection"),
];
/// Nesting order, outermost first (as in resolve.mjs).
fn rank(p: &str) -> u8 {
    match p {
        "dark" | "inactive" => 0,
        "sm" | "md" | "lg" | "xl" | "xxl" => 1,
        "open" | "checked" | "selected" | "highlighted" | "invalid" | "disabled" => 2,
        "placeholder" | "selection" => 4,
        _ => 3,
    }
}
/// A text field's pseudo-element variants: the one property each may set, and where it goes.
fn pseudo(p: &str) -> Option<(&'static str, &'static str)> {
    match p {
        "placeholder" => Some(("color", "ph")),
        "selection" => Some(("fill", "sel")),
        _ => None,
    }
}
fn state_props(s: &str) -> Option<&'static [&'static str]> {
    match s {
        "hover" => Some(&["fill", "bc", "scale"]),
        "press" => Some(&["fill", "bc", "scale", "color", "off"]),
        "group_press" | "adjacent_press" => Some(&["fill", "bc"]),
        "group_focus_visible" => Some(&["ring"]),
        "focus" => Some(&["fill", "bc", "ring"]),
        "focus_visible" => Some(&["ring"]),
        _ => None,
    }
}
fn variant_error(v: &str) -> &'static str {
    if v == "focus-within" { "a descendant's focus is not available; style the focused element itself" }
    else if v.starts_with("peer") { "peer-* variants are not mapped; a neighbour's press is adjacent-active:" }
    else if v.starts_with("group-") { "only group-hover, group-active and group-focus-visible are mapped" }
    else if ["first", "last", "odd", "even", "only"].contains(&v) { "structural variants (first:, odd: ...) are not mapped; use the index in code" }
    else if ["before", "after", "marker", "file"].contains(&v) { "pseudo-elements" }
    else if ["motion-safe", "motion-reduce"].contains(&v) { "reduced motion is applied by the platform" }
    else if v == "starting" || v.starts_with("data-") { "enter and exit styles are our enter-* and exit-* classes" }
    else { "this variant is not mapped" }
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

/// A spring's bounce for an overshoot (0.05 = 5% past the target), as resolve.mjs computes it.
pub fn bounce_for_overshoot(o: f64) -> f64 {
    if o <= 0.0 { return 0.0 }
    let l = o.ln();
    let z = -l / (std::f64::consts::PI.powi(2) + l * l).sqrt();
    round3(1.0 - z)
}

/// A CSS timing function as the control points of a cubic Bézier, or `None` (steps); see
/// `bezierForEase`. Enter and exit transitions are tweens, so any such curve plays exactly there.
pub fn bezier_for_ease(e: &str) -> Option<[f64; 4]> {
    let t = e.trim();
    if t == "linear" {
        return Some([0.0, 0.0, 1.0, 1.0]);
    }
    let body = t.strip_prefix("cubic-bezier(")?.strip_suffix(')')?;
    let p: Vec<f64> = body.split(',').filter_map(|x| x.trim().parse().ok()).collect();
    (p.len() == 4 && p.iter().all(|x| x.is_finite())).then(|| [p[0], p[1], p[2], p[3]])
}

/// The control points of a `cubic-bezier()` whose progress leaves 0..1 (a y control point
/// outside it), or `None`: such a curve plays exactly, on its duration (see `timedEase`).
pub fn timed_ease(e: &str) -> Option<[f64; 4]> {
    let p = if e.trim().starts_with("cubic-bezier(") { bezier_for_ease(e)? } else { return None };
    (p[1] < 0.0 || p[1] > 1.0 || p[3] < 0.0 || p[3] > 1.0).then_some(p)
}

/// A CSS timing function as a spring bounce, or why it has none (see `springForEase`).
pub fn spring_for_ease(e: &str) -> Result<f64, String> {
    let t = e.trim();
    let Some(body) = t.strip_prefix("cubic-bezier(").and_then(|r| r.strip_suffix(')')) else {
        return Err(format!("the timing function {t} ends at speed; a spring always settles (use an ease-out or overshooting curve)"));
    };
    let p: Vec<f64> = body.split(',').filter_map(|x| x.trim().parse().ok()).collect();
    if p.len() != 4 { return Err(format!("timing function {t}")) }
    let (x1, y1, x2, y2) = (p[0], p[1], p[2], p[3]);
    let _ = x1;
    if !(x2 < 1.0 && y2 >= 1.0 - 1e-9) {
        return Err(format!("the curve {t} ends at speed; a spring always settles (use an ease-out or overshooting curve)"));
    }
    let mut peak: f64 = 1.0;
    for i in 0..=1000 {
        let t = i as f64 / 1000.0;
        let u = 1.0 - t;
        let y = 3.0 * u * u * t * y1 + 3.0 * u * t * t * y2 + t * t * t;
        if y > peak { peak = y }
    }
    Ok(bounce_for_overshoot(peak - 1.0))
}

/// A shadow list as our shadows: `[x, y, blur, spread, colour]` (and `true` for inset), with the
/// colour replaced when a shadow colour class is set. Zero layers are dropped.
fn shadow_list(v: &str, color: Option<&Value>) -> Result<Vec<Value>, String> {
    let mut out = Vec::new();
    for s in split_top(v, ',') {
        let mut toks = split_space(&s);
        let inset = toks.first().map(String::as_str) == Some("inset");
        if inset { toks.remove(0); }
        let (mut nums, mut col) = (Vec::new(), Vec::new());
        for t in &toks { match eval_num(t) { Some(x) => nums.push(x.n), None => col.push(t.clone()) } }
        let g = |i: usize| nums.get(i).copied().unwrap_or(0.0);
        if nums.iter().all(|x| *x == 0.0) { continue }
        let c = match color {
            Some(c) => c.clone(),
            None if col.is_empty() => json!("#000000ff"),
            None => match parse_color(&col.join(" ")) {
                Some(Col::Current) | None => return Err(format!("shadow {s}")),
                Some(c) => c.to_json(),
            },
        };
        if c.is_null() { return Err("a shadow or ring in currentColor (give it a colour)".into()) }
        let mut sh = vec![n(g(0)), n(g(1)), n(g(2)), n(g(3)), c];
        if inset { sh.push(json!(true)) }
        out.push(Value::Array(sh));
    }
    Ok(out)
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

    // ------------------------------------------------------------ values

    /// A spacing value: `4` (4 x --spacing), `2.5`, `px`, `[7px]`. Points.
    fn spacing(&self, v: &str) -> Option<f64> {
        if v == "px" { return Some(1.0) }
        if let Some(a) = arbitrary(v) { return eval_num(&a).filter(|n| n.unit == "px" || n.unit.is_empty()).map(|n| n.n) }
        // A named value from the theme (`h-control-regular`: `--spacing-control-regular`).
        if v.starts_with(|c: char| c.is_ascii_alphabetic()) { return self.named_px(&format!("--spacing-{v}")) }
        let k: f64 = v.parse().ok()?;
        if (k * 4.0).fract() != 0.0 || k < 0.0 { return None }
        let unit = eval_num(self.theme.var("--spacing")?)?;
        Some(round3(unit.n * k))
    }

    /// A theme colour (`red-500`, `accent`), `white`, an arbitrary `[#f25966]`, with an optional
    /// opacity modifier (`/50`, `/[0.3]`).
    fn color(&self, v: &str) -> Option<Col> {
        self.color_ns(None, v)
    }

    /// As `color`, looking in a utility's own namespace first (`--text-color-*` for text-*,
    /// `--background-color-*` for bg-*, `--border-color-*` for border-*), as Tailwind does.
    fn color_ns(&self, ns: Option<&str>, v: &str) -> Option<Col> {
        let (base, alpha) = match v.rsplit_once('/') {
            Some((b, a)) if b.matches('[').count() == b.matches(']').count() => (b, Some(a)),
            _ => (v, None),
        };
        let c = if let Some(a) = arbitrary(base) {
            parse_color(&a)?
        } else {
            match base {
                "inherit" | "current" => Col::Current,
                "transparent" => Col::One([0.0; 4]),
                _ => {
                    let own = ns.and_then(|ns| self.var_deep(&format!("--{ns}-{base}")));
                    parse_color(&own.or_else(|| self.var_deep(&format!("--color-{base}")))?)?
                }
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

    /// A theme variable with `var(--x)` references inside it substituted.
    fn var_deep(&self, name: &str) -> Option<String> {
        let mut v = self.theme.var(name)?.to_string();
        for _ in 0..10 {
            let Some(i) = v.find("var(") else { break };
            let mut d = 0;
            let mut j = i + 4;
            for (k, c) in v[i + 4..].char_indices() {
                match c { '(' => d += 1, ')' if d == 0 => { j = i + 4 + k; break } ')' => d -= 1, _ => {} }
            }
            let inner = v[i + 4..j].to_string();
            let (nm, fb) = match inner.split_once(',') { Some((a, b)) => (a.trim().to_string(), Some(b.trim().to_string())), None => (inner.trim().to_string(), None) };
            let val = self.theme.var(&nm).map(str::to_string).or(fb)?;
            v = format!("{}{}{}", &v[..i], val, &v[j + 1..]);
        }
        Some(v)
    }

    fn named_px(&self, var: &str) -> Option<f64> {
        let n = eval_num(&self.var_deep(var)?)?;
        (n.unit == "px").then_some(n.n)
    }

    /// A length value as resolve.mjs's `len`: points, "full", "50%", "fit", "auto", {vw, vh, pt}.
    fn len_css(v: &str) -> Option<Value> {
        match v.trim() {
            "auto" | "none" => return Some(json!("auto")),
            "fit-content" | "max-content" | "min-content" => return Some(json!("fit")),
            _ => {}
        }
        let l = eval_linear(v)?;
        let get = |u: &str| l.iter().filter(|x| x.0 == u).map(|x| x.1).sum::<f64>();
        if l.iter().any(|x| !["", "px", "%", "vw", "vh"].contains(&x.0)) { return None }
        let pts = round3(get("px") + get(""));
        let (pc, vw, vh) = (get("%"), get("vw"), get("vh"));
        if vw != 0.0 || vh != 0.0 {
            if pc != 0.0 { return None }
            let mut o = Map::new();
            if vw != 0.0 { o.insert("vw".into(), n(vw / 100.0)); }
            if vh != 0.0 { o.insert("vh".into(), n(vh / 100.0)); }
            if pts != 0.0 { o.insert("pt".into(), n(pts)); }
            return Some(Value::Object(o));
        }
        if pc != 0.0 {
            if pts != 0.0 { return None }
            return Some(if pc == 100.0 { json!("full") } else { json!(format!("{}%", fmt_num(round3(pc)))) });
        }
        Some(n(pts))
    }

    /// A size for w-/h-/size-/min-/max-: spacing, fraction, full, screen, fit, auto, px,
    /// arbitrary, container names (width only).
    fn size(&self, v: &str, axis: char, containers: bool) -> Option<Value> {
        let css = match v {
            "full" => "100%".to_string(),
            "screen" => if axis == 'w' { "100vw".into() } else { "100vh".into() },
            "dvw" | "svw" | "lvw" => "100vw".into(),
            "dvh" | "svh" | "lvh" => "100vh".into(),
            "fit" => "fit-content".into(),
            "min" => "min-content".into(),
            "max" => "max-content".into(),
            "auto" => "auto".into(),
            "none" => "none".into(),
            "px" => "1px".into(),
            _ => {
                if let Some((a, b)) = v.split_once('/')
                    && let (Ok(a), Ok(b)) = (a.parse::<f64>(), b.parse::<f64>()) {
                    format!("{}%", a / b * 100.0)
                } else if let Some(a) = arbitrary(v) {
                    a
                } else if let Some(px) = self.spacing(v) {
                    format!("{px}px")
                } else if containers && let Some(px) = self.named_px(&format!("--container-{v}")) {
                    format!("{px}px")
                } else {
                    return None;
                }
            }
        };
        Self::len_css(&css)
    }

    fn edge(&self, v: &str) -> Option<Value> {
        if v == "auto" { return Some(Value::Null) }
        if v == "full" { return Some(json!("100%")) }
        if let Some((a, b)) = v.split_once('/')
            && let (Ok(a), Ok(b)) = (a.parse::<f64>(), b.parse::<f64>()) {
            return Some(json!(format!("{}%", fmt_num(round3(a / b * 100.0)))));
        }
        if let Some(a) = arbitrary(v) {
            let x = eval_num(&a)?;
            return match x.unit { "px" | "" => Some(n(x.n)), "%" => Some(json!(format!("{}%", fmt_num(x.n)))), _ => None };
        }
        self.spacing(v).map(n)
    }

    // ------------------------------------------------------------ one utility

    fn utility(&self, u: &str) -> R {
        use D::*;
        let (neg, u) = match u.strip_prefix('-') { Some(r) => (true, r), None => (false, u) };
        let sign = if neg { -1.0 } else { 1.0 };
        if neg && !["m-", "mx-", "my-", "mt-", "mr-", "mb-", "ml-", "ms-", "me-", "mbs-", "mbe-", "translate-", "rotate-", "scale-", "tracking-", "bg-linear-", "top-", "left-", "right-", "bottom-", "inset-"].iter().any(|p| u.starts_with(p)) {
            return unknown();
        }
        // Our own utilities (utilities.css), declared with @utility.
        if let Some(decls) = self.theme.utilities.get(u) {
            let mut out = Vec::new();
            for (p, v) in decls {
                let parts = split_space(v);
                let f = |i: usize, d: f64| parts.get(i).and_then(|x| x.parse::<f64>().ok()).unwrap_or(d);
                match p.as_str() {
                    "--ui-spring" => out.push(Set("motion", json!({"d": f(0, 0.5), "b": f(1, 0.0)}))),
                    "--ui-enter" => out.push(Set("enter", json!(v))),
                    "--ui-exit" => out.push(Set("exit", json!(v))),
                    "--ui-loop" => out.push(Set("loop", if parts[0] == "slide" {
                        json!({"k": "slide", "p": f(1, 3.0), "to": [f(2, 0.5), f(3, 0.0)]})
                    } else {
                        json!({"k": parts[0], "p": f(1, 3.0)})
                    })),
                    "--ui-group" => out.push(Set("group", json!(true))),
                    "--ui-corner" => out.push(Set("curve", json!(v))),
                    "--ui-bounce" => {
                        if v != "y" { out.push(Set("bounce_x", json!(true))) }
                        if v != "x" { out.push(Set("bounce_y", json!(true))) }
                    }
                    "--ui-bar-corners" => out.push(Set("bar_corners", json!(v != "none"))),
                    "--ui-fade" => out.push(Set("fade", json!(v != "none"))),
                    _ => return no(&format!("{p} in @utility {u}")),
                }
            }
            return Ok(out);
        }
        let ok = |v: Vec<D>| -> R { Ok(v) };
        let exact: Option<R> = match u {
            "flex" | "inline-flex" => Some(ok(vec![Set("dir", json!("row")), Set("hidden", json!(false))])),
            "block" | "flow-root" => Some(ok(vec![Set("hidden", json!(false))])),
            "hidden" => Some(ok(vec![Set("hidden", json!(true))])),
            "inline" | "inline-block" | "grid" | "inline-grid" | "contents" | "table" | "list-item" => Some(no(&format!("display {u} (layout here is flex)"))),
            "relative" | "static" => Some(ok(vec![Trigger("flow")])),
            "absolute" => Some(ok(vec![Trigger("abs")])),
            "fixed" | "sticky" => Some(no(&format!("position {u} (overlays are the core's overlay layer)"))),
            "visible" => Some(ok(vec![])),
            "invisible" | "collapse" => Some(no("invisible but still laid out (use opacity-0, or render nothing)")),
            "overflow-hidden" | "overflow-clip" => Some(ok(vec![Set("clip", json!(true))])),
            "overflow-visible" => Some(ok(vec![Set("clip", json!(false))])),
            "overflow-auto" | "overflow-scroll" => Some(no("scrolling is the <scroll> element, not a class")),
            "flex-row" => Some(ok(vec![Set("dir", json!("row"))])),
            "flex-col" => Some(ok(vec![Set("dir", json!("col"))])),
            "flex-row-reverse" | "flex-col-reverse" => Some(no("reversed order is not supported")),
            "flex-wrap" => Some(ok(vec![Set("wrap", json!(true))])),
            "flex-nowrap" => Some(ok(vec![Set("wrap", json!(false))])),
            "flex-wrap-reverse" => Some(no("flex-wrap wrap-reverse")),
            "grow" => Some(ok(vec![Set("grow", json!(1.0))])),
            "shrink" => Some(ok(vec![Set("shrink", json!(1.0))])),
            "flex-1" | "flex-auto" => Some(ok(vec![Set("grow", json!(1.0)), Set("shrink", json!(1.0))])),
            "flex-initial" => Some(ok(vec![Set("grow", json!(0.0)), Set("shrink", json!(1.0))])),
            "flex-none" => Some(ok(vec![Set("grow", json!(0.0)), Set("shrink", json!(0.0))])),
            "border" => Some(ok(vec![Width(&[0, 1, 2, 3], 1.0)])),
            "border-x" => Some(ok(vec![Width(&[1, 3], 1.0)])),
            "border-y" => Some(ok(vec![Width(&[0, 2], 1.0)])),
            "border-t" => Some(ok(vec![Width(&[0], 1.0)])),
            "border-r" => Some(ok(vec![Width(&[1], 1.0)])),
            "border-b" => Some(ok(vec![Width(&[2], 1.0)])),
            "border-l" => Some(ok(vec![Width(&[3], 1.0)])),
            "border-s" | "border-e" => Some(no("logical borders follow the reading direction, which is not mapped (use border-l-*)")),
            "border-solid" => Some(ok(vec![Set("bstyle", json!("solid"))])),
            "border-dashed" => Some(ok(vec![Set("bstyle", json!("dashed"))])),
            "border-none" | "border-hidden" => Some(ok(vec![Width(&[0, 1, 2, 3], 0.0)])),
            "border-dotted" | "border-double" => Some(no(&format!("border-style {}", &u[7..]))),
            "rounded" => Some(self.radius(&[0, 1, 2, 3], "")),
            "shadow" => Some(self.shadow_theme("--shadow")),
            "shadow-none" => Some(ok(vec![Var("shadow", json!([])), Trigger("box")])),
            "inset-shadow-none" => Some(ok(vec![Var("inset_shadow", json!([])), Trigger("box")])),
            "ring" => Some(ok(vec![Var("ring_w", json!(1.0)), Trigger("box")])),
            "ring-inset" => Some(ok(vec![Var("ring_inset", json!(true))])),
            "transition" | "transition-all" => Some(ok(vec![Trigger("transition")])),
            "transition-none" => Some(ok(vec![Trigger("transition_none")])),
            "italic" => Some(ok(vec![Set("italic", json!(true))])),
            "not-italic" => Some(ok(vec![Set("italic", json!(false))])),
            "truncate" => Some(ok(vec![Set("clip", json!(true)), Set("truncate", json!(true))])),
            "text-ellipsis" => Some(ok(vec![Set("truncate", json!(true))])),
            "text-clip" => Some(ok(vec![Set("truncate", json!(false))])),
            "select-none" => Some(ok(vec![Set("select", json!(false))])),
            "select-text" | "select-all" | "select-auto" => Some(ok(vec![Set("select", json!(true))])),
            "whitespace-normal" => Some(ok(vec![Set("wrap_text", json!(true))])),
            "whitespace-nowrap" => Some(ok(vec![])),
            "group" => Some(ok(vec![Set("group", json!(true))])),
            "aspect-square" => Some(ok(vec![Set("aspect", json!(1.0))])),
            "aspect-video" => Some(ok(vec![Set("aspect", n(16.0 / 9.0))])),
            "aspect-auto" => Some(no("aspect-ratio auto")),
            "cursor-default" => Some(ok(vec![])),
            // No focus ring of the element's own (core style.rs, `ring_off`).
            "outline-none" => Some(ok(vec![Set("ring_off", json!(true))])),
            "outline-hidden" => Some(ok(vec![])),
            "animate-none" => Some(ok(vec![])),
            "blur" => Some(ok(vec![Set("blur", n(self.named_px("--blur-sm").unwrap_or(8.0)))])),
            "transform-none" => Some(ok(vec![])),
            "rotate-none" => Some(ok(vec![Set("rot", json!(0.0))])),
            "scale-none" => Some(ok(vec![Set("scale", json!(1.0))])),
            "translate-none" => Some(ok(vec![Set("off", json!([0.0, 0.0]))])),
            // Nothing to draw differently here: font smoothing, form appearance, stacking
            // contexts, border-box sizing (every box is), scroll snapping strictness.
            "antialiased" | "subpixel-antialiased" | "appearance-none" | "appearance-auto" | "box-border" | "isolate"
            | "isolation-auto" | "snap-mandatory" | "snap-proximity" | "transition-normal" | "transition-discrete" => Some(ok(vec![])),
            "box-content" => Some(no("content-box sizing (every box is border-box)")),
            "duration-initial" => Some(ok(vec![Var("duration", Value::Null)])),
            "ease-initial" => Some(ok(vec![Var("ease", Value::Null)])),
            "shadow-initial" => Some(ok(vec![Var("shadow_color", Value::Null)])),
            "inset-shadow-initial" => Some(ok(vec![Var("inset_shadow_color", Value::Null)])),
            "via-none" => Some(ok(vec![Var("via", Value::Null)])),
            "line-clamp-none" => Some(ok(vec![Set("clip", json!(false)), Set("hidden", json!(false)), Set("lines", json!(0))])),
            "sr-only" | "not-sr-only" => Some(no("sr-only is not mapped")),
            _ => None,
        };
        if let Some(r) = exact { return r; }
        let after = |p: &str| u.strip_prefix(p);
        let bad = || "unknown class: Tailwind has no such utility, or this resolver does not know it".to_string();
        if u.starts_with("space-") || u.starts_with("divide-") {
            return no("it styles children or siblings (a CSS selector with no equivalent here)");
        }
        if let Some(v) = after("items-") {
            return match v { "start" | "center" | "end" | "stretch" | "baseline" => ok(vec![Set("items", json!(v))]), "baseline-last" => no("align-items last baseline"), _ => unknown() };
        }
        if let Some(v) = after("justify-") {
            let j = match v { "start" | "normal" => "start", "center" => "center", "end" => "end", "between" => "between", "around" => "around", "evenly" => "evenly", _ => return if v.starts_with("items-") || v.starts_with("self-") { no("justify-items and justify-self") } else { unknown() } };
            return ok(vec![Set("justify", json!(j))]);
        }
        if let Some(v) = after("self-") {
            return match v { "auto" | "start" | "center" | "end" | "stretch" | "baseline" => ok(vec![Set("self", json!(v))]), _ => unknown() };
        }
        if let Some(v) = after("flex-") && let Ok(g) = v.parse::<f64>() {
            return ok(vec![Set("grow", json!(g)), Set("shrink", json!(1.0))]);
        }
        if let Some(v) = after("grow-") { return v.parse::<f64>().map(|g| vec![Set("grow", json!(g))]).map_err(|_| bad()); }
        if let Some(v) = after("shrink-") { return v.parse::<f64>().map(|g| vec![Set("shrink", json!(g))]).map_err(|_| bad()); }
        if after("basis-").is_some() { return no("flex-basis is not supported") }
        if after("order-").is_some() { return no("order (reorder the children instead)") }
        if after("gap-x-").is_some() || after("gap-y-").is_some() { return no("separate column and row gaps (use gap-*)") }
        if let Some(v) = after("gap-") { return self.spacing(v).map(|p| vec![Set("gap", n(p))]).ok_or_else(bad); }
        // The scroll bar's insets (utilities.css): the vertical bar's ends (top and bottom),
        // the horizontal bar's (start and end), all four, and its edge.
        for (p, keys) in [
            ("scroll-bar-inset-t-", &["bar_top"][..]), ("scroll-bar-inset-b-", &["bar_bottom"]), ("scroll-bar-inset-y-", &["bar_top", "bar_bottom"]),
            ("scroll-bar-inset-s-", &["bar_start"]), ("scroll-bar-inset-e-", &["bar_end"]), ("scroll-bar-inset-x-", &["bar_start", "bar_end"]),
            ("scroll-bar-inset-", &["bar_top", "bar_bottom", "bar_start", "bar_end"]), ("scroll-bar-edge-", &["bar_edge"]),
        ] {
            if let Some(v) = after(p) {
                let px = self.spacing(v).ok_or_else(bad)?;
                return Ok(keys.iter().map(|k| Set(k, n(px))).collect());
            }
        }
        // The edge fade of a scrolling element (utilities.css): any of these turns it on.
        // `scroll-fade-[12%]` is the full fade's share of the scroller's length.
        if let Some(v) = after("scroll-fade-") && v.starts_with('[') && v.ends_with("%]") {
            let x = arbitrary(v).and_then(|a| eval_num(&a)).filter(|x| x.unit == "%" && (0.0..=100.0).contains(&x.n)).ok_or_else(bad)?;
            return Ok(vec![Set("fade", json!(true)), Set("fade_share", n(round3(x.n / 100.0)))]);
        }
        for (p, keys) in [
            ("scroll-fade-min-s-", &["fade_min_s"][..]), ("scroll-fade-min-e-", &["fade_min_e"]), ("scroll-fade-min-", &["fade_min_s", "fade_min_e"]),
            ("scroll-fade-reveal-s-", &["fade_reveal_s"]), ("scroll-fade-reveal-e-", &["fade_reveal_e"]), ("scroll-fade-reveal-", &["fade_reveal_s", "fade_reveal_e"]),
            ("scroll-fade-inset-s-", &["fade_inset_s"]), ("scroll-fade-inset-e-", &["fade_inset_e"]),
            ("scroll-fade-s-", &["fade_s"]), ("scroll-fade-e-", &["fade_e"]), ("scroll-fade-", &["fade_s", "fade_e"]),
        ] {
            if let Some(v) = after(p) {
                let px = self.spacing(v).ok_or_else(bad)?;
                return Ok(std::iter::once(Set("fade", json!(true))).chain(keys.iter().map(|k| Set(k, n(px)))).collect());
            }
        }
        for (p, keys) in [
            ("px-", &["pl", "pr"][..]), ("py-", &["pt", "pb"]), ("pt-", &["pt"]), ("pr-", &["pr"]), ("pb-", &["pb"]), ("pl-", &["pl"]),
            ("ps-", &["pl"]), ("pe-", &["pr"]), ("pbs-", &["pt"]), ("pbe-", &["pb"]), ("p-", &["pt", "pr", "pb", "pl"]),
            ("mx-", &["ml", "mr"]), ("my-", &["mt", "mb"]), ("mt-", &["mt"]), ("mr-", &["mr"]), ("mb-", &["mb"]), ("ml-", &["ml"]),
            ("ms-", &["ml"]), ("me-", &["mr"]), ("mbs-", &["mt"]), ("mbe-", &["mb"]), ("m-", &["mt", "mr", "mb", "ml"]),
        ] {
            if let Some(v) = after(p) {
                if v == "auto" { return no("auto margins are not supported") }
                let px = self.spacing(v).ok_or_else(bad)?;
                return Ok(keys.iter().map(|k| Set(k, n(sign * px))).collect());
            }
        }
        for (p, keys, axis, containers, bound) in [
            ("size-", &["w", "h"][..], 's', false, false), ("min-w-", &["min_w"], 'w', true, true), ("max-w-", &["max_w"], 'w', true, true),
            ("min-h-", &["min_h"], 'h', false, true), ("max-h-", &["max_h"], 'h', false, true), ("w-", &["w"], 'w', true, false), ("h-", &["h"], 'h', false, false),
            ("min-inline-", &["min_w"], 'w', true, true), ("max-inline-", &["max_w"], 'w', true, true), ("min-block-", &["min_h"], 'h', false, true),
            ("max-block-", &["max_h"], 'h', false, true), ("inline-", &["w"], 'w', true, false), ("block-", &["h"], 'h', false, false),
        ] {
            if let Some(v) = after(p) {
                if axis == 's' && v == "screen" { return unknown() }
                let s = self.size(v, axis, containers).ok_or_else(bad)?;
                if bound && s == json!("fit") { return no(&format!("{v} as a minimum or maximum")) }
                return Ok(keys.iter().map(|k| Set(k, s.clone())).collect());
            }
        }
        for (p, sides) in [
            // Inline-start and inline-end are left and right while the reading direction is
            // left to right, as ps-/pe- and ms-/me- already are (D75; right to left is open, Q86).
            ("inset-x-", &[0, 2][..]), ("inset-y-", &[1, 3]), ("inset-s-", &[0]), ("inset-e-", &[2]), ("inset-", &[0, 1, 2, 3]),
            ("left-", &[0]), ("top-", &[1]), ("right-", &[2]), ("bottom-", &[3]), ("start-", &[0]), ("end-", &[2]),
        ] {
            if let Some(v) = after(p) && !u.starts_with("inset-shadow") && !u.starts_with("inset-ring") {
                let mut e = self.edge(v).ok_or_else(bad)?;
                if neg { e = match &e { Value::Number(x) => n(-x.as_f64().unwrap()), Value::String(s) => json!(format!("-{s}")), _ => e } }
                return ok(vec![Inset(sides, e)]);
            }
        }
        if after("z-").is_some() { return no("z-index: elements paint in tree order") }
        if let Some(v) = after("opacity-") {
            let o = if let Some(t) = self.var_deep(&format!("--opacity-{v}")).and_then(|t| eval_num(&t)) {
                Some(if t.unit == "%" { t.n / 100.0 } else { t.n })
            } else if let Some(a) = arbitrary(v) { eval_num(&a).map(|x| if x.unit == "%" { x.n / 100.0 } else { x.n }) } else { v.parse::<f64>().ok().map(|x| x / 100.0) };
            return o.map(|o| vec![Set("opacity", n(o))]).ok_or_else(bad);
        }
        if let Some(v) = after("bg-linear-") {
            // A direction: an angle in degrees (CSS: 0 points up, 90 right) and, for a corner, the
            // corner (x 1 right or -1 left, y 1 bottom or -1 top), whose angle CSS takes from the
            // box's proportions (the given angle is the one for a square).
            let named = |d: &str| -> Option<(f64, Option<[i8; 2]>)> {
                Some(match d {
                    "to-t" | "to top" => (0.0, None), "to-tr" | "to top right" | "to right top" => (45.0, Some([1, -1])),
                    "to-r" | "to right" => (90.0, None), "to-br" | "to bottom right" | "to right bottom" => (135.0, Some([1, 1])),
                    "to-b" | "to bottom" => (180.0, None), "to-bl" | "to bottom left" | "to left bottom" => (225.0, Some([-1, 1])),
                    "to-l" | "to left" => (270.0, None), "to-tl" | "to top left" | "to left top" => (315.0, Some([-1, -1])),
                    _ => return None,
                })
            };
            let (a, corner) = if let Some(d) = named(v) {
                d
            } else if let Some(x) = arbitrary(v) {
                match named(x.trim()) {
                    Some(d) => d,
                    None => (sign * eval_num(&x).filter(|t| t.unit == "deg" || (t.unit.is_empty() && t.n == 0.0)).ok_or_else(bad)?.n, None),
                }
            } else {
                (sign * v.parse::<f64>().map_err(|_| bad())?, None)
            };
            let mut out = vec![Var("grad_a", n(a)), Trigger("grad")];
            if let Some(c) = corner { out.push(Var("grad_c", json!(c))) }
            return ok(out);
        }
        if u == "bg-none" { return ok(vec![Set("grad", json!({"a": 180, "s": []}))]) }
        if after("bg-radial").is_some() || after("bg-conic").is_some() { return no("radial and conic gradients are not mapped yet") }
        for (p, var) in [("from-", "from_pos"), ("via-", "via_pos"), ("to-", "to_pos")] {
            if let Some(v) = after(p) && let Some(pc) = v.strip_suffix('%').and_then(|x| x.parse::<f64>().ok()) {
                return ok(vec![Var(var, n(pc / 100.0))]);
            }
        }
        for (p, var) in [("from-", "from"), ("via-", "via"), ("to-", "to")] {
            if let Some(v) = after(p) {
                let c = self.color(v).ok_or_else(bad)?;
                // currentColor is not tracked: an error once a gradient uses the stop.
                return ok(vec![Var(var, if c == Col::Current { json!("current") } else { c.to_json() })]);
            }
        }
        if let Some(v) = after("bg-") {
            let c = self.color_ns(Some("background-color"), v).ok_or_else(bad)?;
            if c == Col::Current { return no("currentColor is not tracked") }
            return ok(vec![Set("fill", c.to_json())]);
        }
        if let Some(v) = after("caret-") {
            let c = self.color_ns(None, v).ok_or_else(bad)?;
            if c == Col::Current { return no("currentColor is not tracked") }
            return ok(vec![Set("caret", c.to_json())]);
        }
        if let Some(v) = after("text-") && !u.starts_with("text-shadow") {
            match v {
                "left" | "start" => return ok(vec![Set("align", json!("start"))]),
                "center" => return ok(vec![Set("align", json!("center"))]),
                "right" | "end" => return ok(vec![Set("align", json!("end"))]),
                "justify" => return no("text-align justify"),
                _ => {}
            }
            if let Some(px) = self.named_px(&format!("--text-{v}")) {
                let lh = self.var_deep(&format!("--text-{v}--line-height")).and_then(|s| eval_num(&s));
                let lh = match lh { Some(l) if l.unit == "px" => json!({"lh": l.n}), Some(l) => json!({"lhr": l.n}), None => Value::Null };
                return ok(vec![Set("size", n(px)), Var("text_lh", lh), Trigger("text")]);
            }
            if let Some(a) = arbitrary(v) && let Some(x) = eval_num(&a) && x.unit == "px" {
                return ok(vec![Set("size", n(x.n))]);
            }
            let c = self.color_ns(Some("text-color"), v).ok_or_else(bad)?;
            if c == Col::Current { return no("currentColor is not tracked") }
            return ok(vec![Set("color", c.to_json())]);
        }
        if let Some(v) = after("font-") {
            if let Some(w) = self.theme.var(&format!("--font-weight-{v}")) { return ok(vec![Set("weight", json!(w.parse::<f64>().unwrap_or(400.0)))]) }
            if let Some(a) = arbitrary(v) && let Ok(w) = a.parse::<f64>() { return ok(vec![Set("weight", json!(w))]) }
            if let Some(fam) = self.theme.var(&format!("--font-{v}")) {
                let lower = fam.to_ascii_lowercase();
                let mono = if lower.contains("mono") { true } else if lower.contains("sans") { false } else { return no("font families other than sans and mono") };
                let liga = match self.theme.var(&format!("--font-{v}--font-feature-settings")) {
                    None => true,
                    Some(fs) => {
                        let parts = split_top(fs, ',');
                        if parts.len() == 2 && fs.contains("\"liga\" 0") && fs.contains("\"calt\" 0") { false } else { return no(&format!("font features {fs}")) }
                    }
                };
                return ok(vec![Set("mono", json!(mono)), Set("liga", json!(liga))]);
            }
            return unknown();
        }
        if let Some(v) = after("leading-") {
            let lv = if v == "none" { Some(json!({"lhr": 1.0})) }
                else if let Some(x) = self.var_deep(&format!("--leading-{v}")).and_then(|s| eval_num(&s)) { Some(json!({"lhr": x.n})) }
                else if let Some(a) = arbitrary(v) { match eval_num(&a) { Some(x) if x.unit == "px" => Some(json!({"lh": x.n})), Some(x) if x.unit.is_empty() => Some(json!({"lhr": x.n})), _ => None } }
                else { self.spacing(v).map(|px| if px == 0.0 { json!({"lhr": 0.0}) } else { json!({"lh": px}) }) };
            let lv = lv.ok_or_else(bad)?;
            return ok(vec![Var("leading", lv), Trigger("text")]);
        }
        if let Some(v) = after("tracking-") {
            let x = if let Some(a) = arbitrary(v) { eval_num(&a) } else { self.var_deep(&format!("--tracking-{v}")).and_then(|s| eval_num(&s)) };
            let x = x.ok_or_else(bad)?;
            return ok(vec![Set("tracking", n(sign * if x.unit == "em" { x.n } else { x.n / 16.0 }))]);
        }
        if let Some(v) = after("line-clamp-") {
            let k: u64 = v.parse().map_err(|_| bad())?;
            return ok(vec![Set("clip", json!(true)), Set("lines", json!(k))]);
        }
        if let Some(v) = after("border-") {
            for (p, sides) in [("x-", &[1, 3][..]), ("y-", &[0, 2]), ("t-", &[0]), ("r-", &[1]), ("b-", &[2]), ("l-", &[3])] {
                if let Some(w) = v.strip_prefix(p) {
                    if let Some(px) = self.border_width(w) { return ok(vec![Width(sides, px)]) }
                    let c = self.color(w).ok_or_else(bad)?;
                    let _ = c;
                    return no("a border colour for one side");
                }
            }
            if v.starts_with("s-") || v.starts_with("e-") { return no("logical borders follow the reading direction, which is not mapped (use border-l-*)") }
            if let Some(px) = self.border_width(v) { return ok(vec![Width(&[0, 1, 2, 3], px)]) }
            let c = self.color_ns(Some("border-color"), v).ok_or_else(bad)?;
            if c == Col::Current { return no("currentColor is not tracked") }
            return ok(vec![Set("bc", c.to_json())]);
        }
        if let Some(v) = after("rounded-") {
            let (corners, size): (&'static [usize], &str) = match v.split_once('-') {
                Some(("t", s)) => (&[0, 1], s), Some(("r", s)) => (&[1, 2], s), Some(("b", s)) => (&[2, 3], s), Some(("l", s)) => (&[0, 3], s),
                Some(("tl", s)) => (&[0], s), Some(("tr", s)) => (&[1], s), Some(("br", s)) => (&[2], s), Some(("bl", s)) => (&[3], s),
                Some(("s" | "e" | "ss" | "se" | "es" | "ee", _)) => return no("logical corners follow the reading direction, which is not mapped (use rounded-tl-*)"),
                _ => match v {
                    "t" => (&[0, 1], ""), "r" => (&[1, 2], ""), "b" => (&[2, 3], ""), "l" => (&[0, 3], ""),
                    "tl" => (&[0], ""), "tr" => (&[1], ""), "br" => (&[2], ""), "bl" => (&[3], ""),
                    "s" | "e" | "ss" | "se" | "es" | "ee" => return no("logical corners follow the reading direction, which is not mapped (use rounded-tl-*)"),
                    _ => (&[0, 1, 2, 3], v),
                },
            };
            return self.radius(corners, size);
        }
        if let Some(v) = after("inset-shadow-") {
            if self.theme.var(&format!("--inset-shadow-{v}")).is_some() {
                let list = shadow_list(&self.var_deep(&format!("--inset-shadow-{v}")).unwrap(), None)?;
                return ok(vec![Var("inset_shadow", Value::Array(list)), Trigger("box")]);
            }
            let c = self.color(v).ok_or_else(bad)?;
            return ok(vec![Var("inset_shadow_color", c.to_json())]);
        }
        if let Some(v) = after("shadow-") {
            if self.theme.var(&format!("--shadow-{v}")).is_some() { return self.shadow_theme(&format!("--shadow-{v}")) }
            if let Some(a) = arbitrary(v) {
                if parse_color(&a).is_some() { return ok(vec![Var("shadow_color", parse_color(&a).unwrap().to_json())]) }
                let list = shadow_list(&a, None)?;
                return ok(vec![Var("shadow", Value::Array(list)), Trigger("box")]);
            }
            let c = self.color(v).ok_or_else(bad)?;
            return ok(vec![Var("shadow_color", c.to_json())]);
        }
        if let Some(v) = after("ring-") {
            if let Some(o) = v.strip_prefix("offset-") {
                // Variables only: an error once a ring is drawn with them.
                if let Ok(w) = o.parse::<f64>() { return ok(vec![Var("ring_offset", json!(w))]) }
                if let Some(a) = arbitrary(o) && let Some(x) = eval_num(&a) && x.unit == "px" { return ok(vec![Var("ring_offset", n(x.n))]) }
                let c = self.color(o).ok_or_else(bad)?;
                return ok(vec![Var("ring_offset_color", c.to_json())]);
            }
            if let Ok(w) = v.parse::<f64>() { return ok(vec![Var("ring_w", json!(w)), Trigger("box")]) }
            if let Some(a) = arbitrary(v) && let Some(x) = eval_num(&a) && x.unit == "px" { return ok(vec![Var("ring_w", n(x.n)), Trigger("box")]) }
            let c = self.color(v).ok_or_else(bad)?;
            return ok(vec![Var("ring_color", c.to_json())]);
        }
        if let Some(v) = after("inset-ring-") && self.border_width(v) == Some(0.0) {
            return ok(vec![Var("inset_ring_w", json!(0.0)), Trigger("box")]);
        }
        if let Some(v) = after("inset-ring-") && self.border_width(v).is_none() && self.color(v).is_some() {
            return ok(vec![Var("inset_ring_color", json!(true))]);
        }
        if after("inset-ring").is_some() { return no("inset rings") }
        for p in ["drop-shadow-", "text-shadow-"] {
            // A colour alone sets a variable that only its shadow would use.
            if let Some(v) = after(p) && self.color(v).is_some() && self.theme.var(&format!("--{p}{v}")).is_none() {
                return ok(vec![Var("filter_color", json!(true))]);
            }
        }
        if after("text-shadow").is_some() { return no("text shadows") }
        for (p, key) in [("backdrop-blur-", "bblur"), ("blur-", "blur")] {
            if let Some(v) = after(p) {
                let px = if let Some(a) = arbitrary(v) { eval_num(&a).filter(|x| x.unit == "px").map(|x| x.n) } else { self.named_px(&format!("--blur-{v}")) };
                return px.map(|x| vec![Set(key, n(x))]).ok_or_else(bad);
            }
        }
        if u == "backdrop-blur" { return ok(vec![Set("bblur", n(self.named_px("--blur-sm").unwrap_or(8.0)))]) }
        // Saturation of the blurred backdrop: Tailwind's `backdrop-saturate-150` is 1.5.
        if let Some(v) = after("backdrop-saturate-") {
            let k = if let Some(a) = arbitrary(v) { eval_num(&a).filter(|x| x.unit.is_empty() || x.unit == "%").map(|x| if x.unit == "%" { x.n / 100.0 } else { x.n }) } else { v.parse::<f64>().ok().map(|x| x / 100.0) };
            return k.map(|k| vec![Set("bsat", n(k))]).ok_or_else(bad);
        }
        if ["brightness-", "contrast-", "grayscale", "saturate-", "drop-shadow", "sepia", "invert", "hue-rotate-", "backdrop-"].iter().any(|p| u.starts_with(p)) {
            return no("filters other than blur");
        }
        if let Some(v) = after("translate-z-") {
            // Depth draws nothing without perspective; the x and y offsets stay.
            if v.contains('/') || v == "full" || self.spacing(v).is_some() || arbitrary(v).is_some() { return ok(vec![Trigger("translate")]) }
            return unknown();
        }
        if u == "translate-3d" { return no("3D transforms") }
        for (p, vars) in [("translate-x-", &["tx"][..]), ("translate-y-", &["ty"]), ("translate-", &["tx", "ty"])] {
            if let Some(v) = after(p) {
                if v.contains('/') || v == "full" { return no("translation by a share of the element's own size") }
                let px = self.spacing(v).ok_or_else(bad)?;
                return Ok(vars.iter().map(|k| Var(k, n(sign * px))).chain([Trigger("translate")]).collect());
            }
        }
        if let Some(v) = after("scale-") {
            if let Some(x) = v.strip_prefix("x-").or_else(|| v.strip_prefix("y-")) {
                return if x == "100" && !neg { ok(vec![Set("scale", json!(1.0))]) } else { no("a scale that differs between the axes") };
            }
            // A z scale draws nothing without 3D; CSS's `scale` keeps x and y at 1.
            if v.starts_with("z-") { return ok(vec![Set("scale", json!(1.0))]) }
            if v == "3d" { return no("3D transforms") }
            let k: f64 = if let Some(a) = arbitrary(v) { eval_num(&a).map(|x| if x.unit == "%" { x.n } else { x.n * 100.0 }).ok_or_else(bad)? } else { v.parse().map_err(|_| bad())? };
            return ok(vec![Set("scale", n(sign * k / 100.0))]);
        }
        if let Some(v) = after("rotate-") {
            let d: f64 = if let Some(a) = arbitrary(v) { eval_num(&a).filter(|x| x.unit == "deg" || x.unit.is_empty()).map(|x| x.n).ok_or_else(bad)? } else { v.parse().map_err(|_| bad())? };
            return ok(vec![Set("rot", n(sign * d))]);
        }
        if let Some(v) = after("transition-") {
            let _ = v;
            return no("a transition of chosen properties: every change animates here; use transition or transition-all");
        }
        if let Some(v) = after("duration-") {
            let s = if let Some(a) = arbitrary(v) { eval_num(&a).filter(|x| x.unit == "s").map(|x| x.n).ok_or_else(bad)? } else { v.parse::<f64>().map_err(|_| bad())? / 1000.0 };
            return ok(vec![Var("duration", n(s)), Trigger("duration")]);
        }
        if let Some(v) = after("ease-") {
            let e = if let Some(a) = arbitrary(v) { a } else if v == "linear" { "linear".into() } else if v == "initial" { "ease".into() } else { self.var_deep(&format!("--ease-{v}")).ok_or_else(bad)? };
            return ok(vec![Var("ease", json!(e)), Trigger("ease")]);
        }
        if after("delay-").is_some() { return no("transition delays") }
        if let Some(v) = after("animate-") {
            let spec = self.theme.var(&format!("--animate-{v}")).ok_or_else(bad)?;
            if v != "spin" { return no(&format!("Tailwind's {v} keyframes are not drawn as written; use loop-{v}, our loop")) }
            let parts = split_space(spec);
            let p = parts.get(1).and_then(|x| eval_num(x)).map(|x| x.n).unwrap_or(1.0);
            return ok(vec![Set("loop", json!({"k": "spin", "p": p}))]);
        }
        if let Some(v) = after("aspect-") {
            let a = arbitrary(v).ok_or_else(bad)?;
            let (x, y) = a.split_once('/').unwrap_or((&a, "1"));
            let (x, y): (f64, f64) = (x.trim().parse().map_err(|_| bad())?, y.trim().parse().unwrap_or(1.0));
            return ok(vec![Set("aspect", n(x / y))]);
        }
        if after("cursor-").is_some() { return no("the cursor follows the element's role (only cursor-default is accepted)") }
        if after("overflow-x-").is_some() || after("overflow-y-").is_some() { return no("clipping one axis only") }
        if after("outline").is_some() { return no("outlines (use ring-*)") }
        if after("pointer-events-").is_some() { return no("pointer-events") }
        if ["uppercase", "lowercase", "capitalize", "normal-case"].contains(&u) { return no("text-transform (transform the string in code)") }
        // An underline in the text's colour; the other lines, and the decoration's colour,
        // thickness and offset, are not drawn.
        if u == "underline" { return ok(vec![Set("ul", json!(true))]) }
        if u == "no-underline" { return ok(vec![Set("ul", json!(false))]) }
        if ["overline", "line-through"].contains(&u) { return no("overline and strike-through") }
        // Digits of equal width, or the font's own; the other numeric variants are not drawn.
        if u == "tabular-nums" { return ok(vec![Set("tabular", json!(true))]) }
        if u == "proportional-nums" || u == "normal-nums" { return ok(vec![Set("tabular", json!(false))]) }
        if ["lining-nums", "oldstyle-nums", "slashed-zero", "ordinal", "normal-nums", "diagonal-fractions", "stacked-fractions"].contains(&u) { return no("numeric font variants") }
        if after("whitespace-").is_some() { return no(&format!("white-space {}", &u[11..])) }
        if after("break-").is_some() || after("wrap-").is_some() { return no("breaking inside words is not mapped") }
        if after("mask-").is_some() || after("mix-blend-").is_some() || after("grid").is_some() || after("col-").is_some() || after("row-").is_some() {
            return no("not mapped (masks, blend modes, grid)");
        }
        unknown()
    }

    fn border_width(&self, v: &str) -> Option<f64> {
        if let Ok(w) = v.parse::<f64>() { return (w.fract() == 0.0 && w >= 0.0).then_some(w) }
        if let Some(a) = arbitrary(v) { return eval_num(&a).filter(|x| x.unit == "px").map(|x| x.n) }
        self.named_px(&format!("--border-width-{v}"))
    }

    fn radius(&self, corners: &'static [usize], size: &str) -> R {
        let px = match size {
            "" => self.named_px("--radius"),
            "none" => Some(0.0),
            "full" => Some(9999.0),
            s => match arbitrary(s) { Some(a) => eval_num(&a).filter(|x| x.unit == "px").map(|x| x.n), None => self.named_px(&format!("--radius-{s}")) },
        };
        px.map(|p| vec![D::Corners(corners, p)]).ok_or_else(|| "unknown class: Tailwind has no such utility, or this resolver does not know it".into())
    }

    fn shadow_theme(&self, var: &str) -> R {
        let v = self.var_deep(var).ok_or("unknown class")?;
        let list = shadow_list(&v, None)?;
        // A theme shadow mixing inset and outer layers (our `shadow-floating`) keeps its order.
        Ok(vec![D::Var("shadow", Value::Array(list)), D::Trigger("box")])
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

const NESTED: &[&str] = &["hover", "press", "group_press", "adjacent_press", "group_focus_visible", "focus", "focus_visible", "open", "checked", "selected", "highlighted", "invalid", "disabled", "dark", "inactive", "sm", "md", "lg", "xl", "xxl"];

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
