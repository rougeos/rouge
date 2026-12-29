//! One utility (`p-4`, `bg-accent`, `shadow-floating` …) as what it sets, and the theme lookups
//! it needs (spacing, colours, sizes, radii, shadows).

use super::*;

/// The pointer shapes `cursor-*` names: the core's `Cursor`, by CSS's names (the conformance list
/// holds them equal to the TypeScript resolver's).
const CURSORS: [&str; 25] = ["default", "none", "context-menu", "help", "pointer", "progress", "wait", "cell", "crosshair", "text", "vertical-text", "alias", "copy", "move", "not-allowed", "grab", "grabbing", "col-resize", "row-resize", "ew-resize", "ns-resize", "nesw-resize", "nwse-resize", "zoom-in", "zoom-out"];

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
            // The accent a person chose, which only the core knows: the name stays beside our own color.
            let val = match (nm.strip_prefix("--chosen-"), fb) {
                (Some(token), Some(own)) => format!("chosen({token}, {own})"),
                (_, fb) => self.theme.var(&nm).map(str::to_string).or(fb)?,
            };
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

    pub(crate) fn utility(&self, u: &str) -> R {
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
                    "--ui-spring" => {
                        let mut motion = json!({"d": f(0, 0.5), "b": f(1, 0.0)});
                        if parts.get(2).is_some_and(|p| *p == "travel") {
                            motion["travel"] = json!(true);
                        }
                        out.push(Set("motion", motion))
                    }
                    "--ui-enter" => out.push(Set("enter", json!(v))),
                    "--ui-exit" => out.push(Set("exit", json!(v))),
                    "--ui-child-exit" => out.push(Set("child_exit", json!(v))),
                    "--ui-blur-fade" => out.push(Set("blur_fade", match v.as_str() {
                        "auto" | "none" | "text" => json!(v),
                        _ => json!(f(0, 0.0)),
                    })),
                    "--ui-blur-trail" => out.push(Set("blur_trail", json!(f(0, 1.0)))),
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
                    "--ui-edge-fade" => out.push(Set("edge_fade", json!(v != "none"))),
                    "--ui-truncate" if v == "fade" || v == "middle" => out.push(Set("truncate", json!(v))),
                    // The material's backdrop (design/theme.css, `backdrop-material`): a blur in
                    // px and a saturation, as the CSS property writes them.
                    "backdrop-filter" => {
                        for part in parts.iter() {
                            if let Some(x) = part.strip_prefix("blur(").and_then(|r| r.strip_suffix(')')) {
                                let px = eval_num(x).filter(|x| x.unit == "px").map(|x| x.n).ok_or_else(|| format!("not supported: {part} in @utility {u}"))?;
                                out.push(Set("bblur", n(px)));
                            } else if let Some(x) = part.strip_prefix("saturate(").and_then(|r| r.strip_suffix(')')) {
                                let k = eval_num(x).filter(|x| x.unit.is_empty() || x.unit == "%").map(|x| if x.unit == "%" { x.n / 100.0 } else { x.n }).ok_or_else(|| format!("not supported: {part} in @utility {u}"))?;
                                if k != 1.0 { out.push(Set("bsat", n(k))) }
                            } else {
                                return no(&format!("{part} in @utility {u} (only blur and saturate)"));
                            }
                        }
                    }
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
            "flex-1" => Some(ok(vec![Set("grow", json!(1.0)), Set("shrink", json!(1.0)), Set("basisAuto", json!(false))])),
            "flex-auto" => Some(ok(vec![Set("grow", json!(1.0)), Set("shrink", json!(1.0)), Set("basisAuto", json!(true))])),
            "flex-initial" => Some(ok(vec![Set("grow", json!(0.0)), Set("shrink", json!(1.0))])),
            "flex-none" => Some(ok(vec![Set("grow", json!(0.0)), Set("shrink", json!(0.0))])),
            "border" => Some(ok(vec![Width(&[0, 1, 2, 3], 1.0)])),
            "border-x" => Some(ok(vec![Width(&[1, 3], 1.0)])),
            "border-y" => Some(ok(vec![Width(&[0, 2], 1.0)])),
            "border-t" => Some(ok(vec![Width(&[0], 1.0)])),
            // Start and end are written as left and right: the renderer swaps a right-to-left
            // element's sides and corners, as it does its padding (`ps-`, `pe-`; D75).
            "border-r" | "border-e" => Some(ok(vec![Width(&[1], 1.0)])),
            "border-b" => Some(ok(vec![Width(&[2], 1.0)])),
            "border-l" | "border-s" => Some(ok(vec![Width(&[3], 1.0)])),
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
            "text-wrap" => Some(ok(vec![Set("wrap_style", json!("auto"))])),
            "text-balance" => Some(ok(vec![Set("wrap_style", json!("balance"))])),
            "text-pretty" => Some(ok(vec![Set("wrap_style", json!("pretty"))])),
            "group" => Some(ok(vec![Set("group", json!(true))])),
            "aspect-square" => Some(ok(vec![Set("aspect", json!(1.0))])),
            "aspect-video" => Some(ok(vec![Set("aspect", n(16.0 / 9.0))])),
            "aspect-auto" => Some(no("aspect-ratio auto")),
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
            return ok(vec![Set("grow", json!(g)), Set("shrink", json!(1.0)), Set("basisAuto", json!(false))]);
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
        // From or to a size in percent (utilities.css): enter-scale-94, in the renderer's range.
        for (p, key, kind) in [("enter-scale-", "enter", "scale"), ("exit-scale-", "exit", "scale"), ("enter-zoom-", "enter", "zoom")] {
            if let Some(v) = after(p) {
                let size = v.parse::<u16>().ok().filter(|s| (50..=110).contains(s)).ok_or_else(bad)?;
                return Ok(vec![Set(key, json!(format!("{kind}-{size}")))]);
            }
        }
        // How long after it mounts an element's entrance starts (utilities.css): whole
        // milliseconds, or a time in brackets.
        if let Some(v) = after("enter-delay-") {
            let s = match arbitrary(v) {
                Some(a) => eval_num(&a).filter(|x| (x.unit == "s" || x.n == 0.0) && x.n >= 0.0).map(|x| x.n),
                None => v.parse::<u32>().ok().filter(|ms| ms.to_string() == v).map(|ms| f64::from(ms) / 1000.0),
            };
            return s.map(|s| vec![Set("enter_delay", n(s))]).ok_or_else(bad);
        }
        if let Some(v) = after("exit-delay-") {
            let s = match arbitrary(v) {
                Some(a) => eval_num(&a).filter(|x| (x.unit == "s" || x.n == 0.0) && x.n >= 0.0).map(|x| x.n),
                None => v.parse::<u32>().ok().filter(|ms| ms.to_string() == v).map(|ms| f64::from(ms) / 1000.0),
            };
            return s.map(|s| vec![Set("exit_delay", n(s))]).ok_or_else(bad);
        }
        // A pill's longer, smoother end (utilities.css): a theme value only (corner-smoothing-bar-pill).
        if let Some(v) = after("corner-smoothing-") {
            let s = self.theme.var(&format!("--corner-smoothing-{v}")).and_then(|x| x.trim().parse::<f64>().ok()).filter(|s| s.is_finite() && *s >= 0.0);
            return s.map(|s| vec![Set("cornerSmoothing", json!(s))]).ok_or_else(bad);
        }
        // The edge fade of any element (utilities.css): any of these turns it on. A band names its
        // side and where along the other axis it is measured from.
        for (side, keys, froms) in [
            ("s", ("edge_fade_band_s", "edge_fade_band_from_s"), ["t", "b"]), ("e", ("edge_fade_band_e", "edge_fade_band_from_e"), ["t", "b"]),
            ("t", ("edge_fade_band_t", "edge_fade_band_from_t"), ["s", "e"]), ("b", ("edge_fade_band_b", "edge_fade_band_from_b"), ["s", "e"]),
        ] {
            for from in froms {
                if let Some(v) = after(&format!("edge-fade-band-{side}-{from}-")) {
                    let px = self.spacing(v).ok_or_else(bad)?;
                    return Ok(vec![Set("edge_fade", json!(true)), Set(keys.0, n(px)), Set(keys.1, json!(from))]);
                }
            }
        }
        for (p, keys) in [
            ("edge-fade-inset-s-", &["edge_fade_inset_s"][..]), ("edge-fade-inset-e-", &["edge_fade_inset_e"]),
            ("edge-fade-inset-t-", &["edge_fade_inset_t"]), ("edge-fade-inset-b-", &["edge_fade_inset_b"]),
            ("edge-fade-s-", &["edge_fade_s"]), ("edge-fade-e-", &["edge_fade_e"]), ("edge-fade-t-", &["edge_fade_t"]), ("edge-fade-b-", &["edge_fade_b"]),
            ("edge-fade-", &["edge_fade_s", "edge_fade_e", "edge_fade_t", "edge_fade_b"]),
        ] {
            if let Some(v) = after(p) {
                let px = self.spacing(v).ok_or_else(bad)?;
                return Ok(std::iter::once(Set("edge_fade", json!(true))).chain(keys.iter().map(|k| Set(k, n(px)))).collect());
            }
        }
        // A text cut to one line that fades at its end (utilities.css): its fade's length.
        if let Some(v) = after("truncate-fade-") {
            let px = self.spacing(v).ok_or_else(bad)?;
            return Ok(vec![Set("truncate", json!("fade")), Set("truncate_fade", n(px))]);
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
            // No corner is said too: it replaces the corner of a direction under this one.
            return ok(vec![Var("grad_a", n(a)), Var("grad_c", json!(corner)), Trigger("grad")]);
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
            for (p, sides) in [("x-", &[1, 3][..]), ("y-", &[0, 2]), ("t-", &[0]), ("r-", &[1]), ("b-", &[2]), ("l-", &[3]), ("s-", &[3]), ("e-", &[1])] {
                if let Some(w) = v.strip_prefix(p) {
                    if let Some(px) = self.border_width(w) { return ok(vec![Width(sides, px)]) }
                    let c = self.color(w).ok_or_else(bad)?;
                    let _ = c;
                    return no("a border colour for one side");
                }
            }
            if let Some(px) = self.border_width(v) { return ok(vec![Width(&[0, 1, 2, 3], px)]) }
            let c = self.color_ns(Some("border-color"), v).ok_or_else(bad)?;
            if c == Col::Current { return no("currentColor is not tracked") }
            return ok(vec![Set("bc", c.to_json())]);
        }
        if let Some(v) = after("rounded-") {
            let (corners, size): (&'static [usize], &str) = match v.split_once('-') {
                Some(("t", s)) => (&[0, 1], s), Some(("r", s)) => (&[1, 2], s), Some(("b", s)) => (&[2, 3], s), Some(("l", s)) => (&[0, 3], s),
                Some(("tl", s)) => (&[0], s), Some(("tr", s)) => (&[1], s), Some(("br", s)) => (&[2], s), Some(("bl", s)) => (&[3], s),
                // Start and end are left and right, as for borders above.
                Some(("s", s)) => (&[0, 3], s), Some(("e", s)) => (&[1, 2], s),
                Some(("ss", s)) => (&[0], s), Some(("se", s)) => (&[1], s), Some(("ee", s)) => (&[2], s), Some(("es", s)) => (&[3], s),
                _ => match v {
                    "t" => (&[0, 1], ""), "r" => (&[1, 2], ""), "b" => (&[2, 3], ""), "l" => (&[0, 3], ""),
                    "tl" => (&[0], ""), "tr" => (&[1], ""), "br" => (&[2], ""), "bl" => (&[3], ""),
                    "s" => (&[0, 3], ""), "e" => (&[1, 2], ""), "ss" => (&[0], ""), "se" => (&[1], ""), "ee" => (&[2], ""), "es" => (&[3], ""),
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
        if after("delay-").is_some() { return no("transition delays (an entrance can wait: enter-delay-40)") }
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
        if let Some(v) = after("cursor-") {
            let k = arbitrary(v).unwrap_or_else(|| v.to_string());
            if CURSORS.contains(&k.as_str()) { return ok(vec![Set("cursor", json!(k))]) }
            return no(&format!("no pointer shape of this name; the kinds are {}", CURSORS.join(", ")));
        }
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
}
