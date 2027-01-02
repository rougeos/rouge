//! The little CSS this crate reads: custom properties (`--name: value;`) from `@theme` blocks, and
//! `@utility name { --prop: value; }` blocks (our own utilities, `utilities.css`). Later
//! definitions win, so the app's tokens override Tailwind's theme. `@media` and `@keyframes`
//! blocks are skipped, as Tailwind's theme ignores them. Also: lengths, `calc()` and colours.

use std::collections::HashMap;

#[derive(Default, Clone, Debug)]
pub struct Theme {
    pub vars: HashMap<String, String>,
    /// Utility name -> its declarations, in order.
    pub utilities: HashMap<String, Vec<(String, String)>>,
    /// Tokens that are not colours and still differ in dark: custom properties in a
    /// `@media (prefers-color-scheme: dark)` block. The theme has none since T862; an app's own may.
    pub dark: HashMap<String, String>,
}

fn strip_comments(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find("/*") {
        out.push_str(&rest[..i]);
        match rest[i + 2..].find("*/") {
            Some(j) => rest = &rest[i + 2 + j + 2..],
            None => return out,
        }
    }
    out.push_str(rest);
    out
}

/// Splits a block body into `prop: value` declarations at top level (paren depth 0).
fn decls(body: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for d in split_top(body, ';') {
        if let Some(i) = d.find(':') {
            let (k, v) = (d[..i].trim(), d[i + 1..].trim());
            // Custom properties, and the one CSS property a utility of ours sets: the
            // material's backdrop (design/theme.css).
            if k.starts_with("--") || k == "backdrop-filter" {
                out.push((k.to_string(), v.split_whitespace().collect::<Vec<_>>().join(" ")));
            }
        }
    }
    out
}

impl Theme {
    pub fn add_css(&mut self, css: &str) {
        let css = strip_comments(css);
        let b = css.as_bytes();
        let mut i = 0;
        while i < b.len() {
            if css[i..].starts_with("@utility") {
                let open = match css[i..].find('{') { Some(o) => i + o, None => break };
                let name = css[i + 8..open].trim().to_string();
                let close = matching(&css, open);
                self.utilities.insert(name, decls(&css[open + 1..close]));
                i = close + 1;
                continue;
            }
            if css[i..].starts_with("@keyframes") || css[i..].starts_with("@media") {
                let open = match css[i..].find('{') { Some(o) => i + o, None => break };
                let close = matching(&css, open);
                let query: String = css[i + 6..open].chars().filter(|c| !c.is_whitespace()).collect();
                if css[i..].starts_with("@media") && query == "(prefers-color-scheme:dark)" {
                    let body = &css[open + 1..close];
                    let mut k = 0;
                    while let Some(at) = body[k..].find("--") {
                        let st = k + at;
                        let Some(c) = body[st..].find(':') else { break };
                        let end = body[st + c..].find([';', '}']).map(|e| st + c + e).unwrap_or(body.len());
                        let name = body[st..st + c].trim().to_string();
                        if !name.contains(' ') {
                            self.dark.insert(name, body[st + c + 1..end].split_whitespace().collect::<Vec<_>>().join(" "));
                        }
                        k = end;
                    }
                }
                i = close + 1;
                continue;
            }
            if css[i..].starts_with("--") && (i == 0 || matches!(b[i - 1], b'{' | b';' | b' ' | b'\n' | b'\t')) {
                // A custom property: name up to ':', value up to ';' or '}' at depth 0.
                if let Some(c) = css[i..].find(':') {
                    let name = css[i..i + c].trim().replace('\\', "");
                    let mut j = i + c + 1;
                    let mut depth = 0i32;
                    while j < b.len() {
                        match b[j] {
                            b'(' => depth += 1,
                            b')' => depth -= 1,
                            b';' | b'}' if depth == 0 => break,
                            _ => {}
                        }
                        j += 1;
                    }
                    let v = css[i + c + 1..j].split_whitespace().collect::<Vec<_>>().join(" ");
                    if !name.contains(' ') { self.vars.insert(name, v); }
                    i = j;
                    continue;
                }
            }
            i += 1;
        }
    }

    pub fn var(&self, name: &str) -> Option<&str> {
        self.vars.get(name).map(|s| s.as_str())
    }
}

fn matching(s: &str, open: usize) -> usize {
    let mut d = 0;
    for (k, c) in s[open..].char_indices() {
        match c {
            '{' => d += 1,
            '}' => {
                d -= 1;
                if d == 0 { return open + k; }
            }
            _ => {}
        }
    }
    s.len() - 1
}

pub fn split_top(s: &str, sep: char) -> Vec<String> {
    let mut out = Vec::new();
    let mut d = 0i32;
    let mut cur = String::new();
    for c in s.chars() {
        if c == '(' { d += 1 }
        if c == ')' { d -= 1 }
        if c == sep && d == 0 {
            if !cur.trim().is_empty() { out.push(cur.trim().to_string()) }
            cur.clear();
        } else {
            cur.push(c)
        }
    }
    if !cur.trim().is_empty() { out.push(cur.trim().to_string()) }
    out
}

pub fn split_space(s: &str) -> Vec<String> {
    split_top(&s.split_whitespace().collect::<Vec<_>>().join(" "), ' ')
}

/// A length, number, angle or time; the port of `evalNum` in resolve.mjs: rem is 16 px, ms
/// becomes s, turn becomes deg, `calc()` with + - * / is evaluated. Rounded to 3 decimals.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Num {
    pub n: f64,
    pub unit: &'static str,
}

pub fn eval_num(v: &str) -> Option<Num> {
    let mut v = v.trim();
    if v.starts_with("calc(") && v.ends_with(')') { v = &v[5..v.len() - 1]; }
    // Tokens: numbers with units, or one of + - * / ( ).
    let mut toks: Vec<String> = Vec::new();
    let cs: Vec<char> = v.chars().collect();
    let mut i = 0;
    while i < cs.len() {
        let c = cs[i];
        if c.is_whitespace() { i += 1; continue; }
        let starts_num = c.is_ascii_digit() || c == '.' || (c == '-' && i + 1 < cs.len() && (cs[i + 1].is_ascii_digit() || cs[i + 1] == '.') && toks.last().is_none_or(|t| "+-*/(".contains(t.as_str())));
        if starts_num {
            let st = i;
            i += 1;
            while i < cs.len() && (cs[i].is_ascii_alphanumeric() || cs[i] == '.' || cs[i] == '%') { i += 1 }
            toks.push(cs[st..i].iter().collect());
        } else if "+-*/()".contains(c) {
            toks.push(c.to_string());
            i += 1;
        } else {
            return None;
        }
    }
    let mut pos = 0;
    let mut unit: &'static str = "";
    fn atom(t: &[String], pos: &mut usize, unit: &mut &'static str) -> Option<f64> {
        let tok = t.get(*pos)?.clone();
        *pos += 1;
        if tok == "(" { let r = expr(t, pos, unit)?; *pos += 1; return Some(r); }
        if tok == "-" { return atom(t, pos, unit).map(|x| -x); }
        let split = tok.find(|c: char| c.is_ascii_alphabetic() || c == '%').unwrap_or(tok.len());
        let mut n: f64 = tok[..split].parse().ok()?;
        let u = tok[split..].to_ascii_lowercase();
        match u.as_str() {
            "rem" => { n *= 16.0; *unit = "px" }
            "px" => *unit = "px",
            "ms" => { n /= 1000.0; *unit = "s" }
            "s" => *unit = "s",
            "turn" => { n *= 360.0; *unit = "deg" }
            "rad" => { n = n.to_degrees(); *unit = "deg" }
            "grad" => { n *= 0.9; *unit = "deg" }
            "deg" => *unit = "deg",
            "em" => *unit = "em",
            "%" => *unit = "%",
            "" => {}
            _ => *unit = "?",
        }
        Some(n)
    }
    fn term(t: &[String], pos: &mut usize, unit: &mut &'static str) -> Option<f64> {
        let mut a = atom(t, pos, unit)?;
        while matches!(t.get(*pos).map(|s| s.as_str()), Some("*") | Some("/")) {
            let op = t[*pos].clone();
            *pos += 1;
            let b = atom(t, pos, unit)?;
            a = if op == "*" { a * b } else { a / b };
        }
        Some(a)
    }
    fn expr(t: &[String], pos: &mut usize, unit: &mut &'static str) -> Option<f64> {
        let mut a = term(t, pos, unit)?;
        while matches!(t.get(*pos).map(|s| s.as_str()), Some("+") | Some("-")) {
            let op = t[*pos].clone();
            *pos += 1;
            let b = term(t, pos, unit)?;
            a = if op == "+" { a + b } else { a - b };
        }
        Some(a)
    }
    let n = expr(&toks, &mut pos, &mut unit)?;
    if pos != toks.len() || !n.is_finite() || unit == "?" { return None; }
    Some(Num { n: round3(n), unit })
}

/// A linear length expression (`calc(100vw - 2rem)`, `50%`, `12px`) as coefficients by unit:
/// `""` (a plain number), `px`, `%`, `vw`, `vh`, `deg`, `s`, `em`; the port of `evalLinear`.
/// None for anything else (a product of two lengths, `min()`).
pub fn eval_linear(v: &str) -> Option<Vec<(&'static str, f64)>> {
    let v = v.trim().replace("calc(", "(");
    let cs: Vec<char> = v.chars().collect();
    let mut toks: Vec<String> = Vec::new();
    let mut i = 0;
    while i < cs.len() {
        let c = cs[i];
        if c.is_whitespace() { i += 1; continue; }
        if c.is_ascii_digit() || c == '.' {
            let st = i;
            while i < cs.len() && (cs[i].is_ascii_alphanumeric() || cs[i] == '.' || cs[i] == '%') { i += 1 }
            toks.push(cs[st..i].iter().collect());
        } else if "+-*/()".contains(c) {
            toks.push(c.to_string());
            i += 1;
        } else {
            return None;
        }
    }
    type L = Vec<(&'static str, f64)>;
    fn add(a: &mut L, u: &'static str, n: f64) {
        match a.iter_mut().find(|x| x.0 == u) { Some(x) => x.1 += n, None => a.push((u, n)) }
    }
    fn scalar(a: &L) -> Option<f64> {
        if a.iter().all(|x| x.0.is_empty() || x.1 == 0.0) { Some(a.iter().find(|x| x.0.is_empty()).map_or(0.0, |x| x.1)) } else { None }
    }
    fn mul(a: L, k: f64) -> L { a.into_iter().map(|(u, n)| (u, n * k)).collect() }
    fn atom(t: &[String], p: &mut usize) -> Option<L> {
        let tok = t.get(*p)?.clone();
        *p += 1;
        match tok.as_str() {
            "(" => { let r = expr(t, p)?; if t.get(*p).map(|s| s.as_str()) != Some(")") { return None } *p += 1; Some(r) }
            "-" => atom(t, p).map(|a| mul(a, -1.0)),
            "+" => atom(t, p),
            _ => {
                let split = tok.find(|c: char| c.is_ascii_alphabetic() || c == '%').unwrap_or(tok.len());
                let mut n: f64 = tok[..split].parse().ok()?;
                let u: &'static str = match tok[split..].to_ascii_lowercase().as_str() {
                    "" => "", "px" => "px", "rem" => { n *= 16.0; "px" } "%" => "%",
                    "vw" | "dvw" | "svw" | "lvw" => "vw", "vh" | "dvh" | "svh" | "lvh" => "vh",
                    "deg" => "deg", "turn" => { n *= 360.0; "deg" } "s" => "s", "ms" => { n /= 1000.0; "s" } "em" => "em",
                    _ => return None,
                };
                Some(vec![(u, n)])
            }
        }
    }
    fn term(t: &[String], p: &mut usize) -> Option<L> {
        let mut a = atom(t, p)?;
        while matches!(t.get(*p).map(|s| s.as_str()), Some("*") | Some("/")) {
            let op = t[*p].clone();
            *p += 1;
            let b = atom(t, p)?;
            if op == "*" {
                a = if let Some(k) = scalar(&b) { mul(a, k) } else { let k = scalar(&a)?; mul(b, k) };
            } else {
                let k = scalar(&b).filter(|k| *k != 0.0)?;
                a = mul(a, 1.0 / k);
            }
        }
        Some(a)
    }
    fn expr(t: &[String], p: &mut usize) -> Option<L> {
        let mut a = term(t, p)?;
        while matches!(t.get(*p).map(|s| s.as_str()), Some("+") | Some("-")) {
            let op = t[*p].clone();
            *p += 1;
            let b = term(t, p)?;
            for (u, n) in b { add(&mut a, u, if op == "+" { n } else { -n }) }
        }
        Some(a)
    }
    let mut p = 0;
    let r = expr(&toks, &mut p)?;
    if p != toks.len() || r.iter().any(|x| !x.1.is_finite()) { return None }
    Some(r.into_iter().filter(|x| x.0.is_empty() || x.1 != 0.0).collect())
}

pub fn round3(n: f64) -> f64 {
    let r = (n * 1000.0).round() / 1000.0;
    if r == 0.0 { 0.0 } else { r }
}

// ---------------------------------------------------------------- colours

/// The tokens made from the accent a person chose, by the names the core knows (its `accent::Part`).
const CHOSEN: [&str; 22] = [
    "accent", "accent-active", "on-accent", "accent-ink", "on-accent-ink", "accent-tint", "focus-ring", "selection",
    "window-minimize", "window-zoom",
    "window-close-top", "window-close-bottom", "window-close-rim", "window-close-line",
    "window-minimize-top", "window-minimize-bottom", "window-minimize-rim", "window-minimize-line",
    "window-zoom-top", "window-zoom-bottom", "window-zoom-rim", "window-zoom-line",
];

/// sRGB 0..1 with alpha, or a light/dark pair.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Col {
    One([f64; 4]),
    Pair([f64; 4], [f64; 4]),
    /// Our own pair, and the token whose place the accent a person chose takes.
    Chosen(&'static str, [f64; 4], [f64; 4]),
    Current,
}

impl Col {
    pub fn scale_alpha(self, k: f64) -> Col {
        let s = |c: [f64; 4]| [c[0], c[1], c[2], c[3] * k];
        match self {
            Col::One(c) => Col::One(s(c)),
            Col::Pair(l, d) => Col::Pair(s(l), s(d)),
            Col::Chosen(token, l, d) => Col::Chosen(token, s(l), s(d)),
            Col::Current => Col::Current,
        }
    }
    pub fn to_json(self) -> serde_json::Value {
        match self {
            Col::One(c) => serde_json::Value::String(hex(c)),
            Col::Pair(l, d) => serde_json::json!({"l": hex(l), "d": hex(d)}),
            Col::Chosen(token, l, d) => serde_json::json!({"l": hex(l), "d": hex(d), "a": token}),
            Col::Current => serde_json::Value::Null,
        }
    }
}

fn hex2(n: f64) -> String {
    format!("{:02x}", (n.clamp(0.0, 1.0) * 255.0).round() as u32)
}
pub fn hex(c: [f64; 4]) -> String {
    format!("#{}{}{}{}", hex2(c[0]), hex2(c[1]), hex2(c[2]), hex2(c[3]))
}

fn srgb_gamma(x: f64) -> f64 {
    if x <= 0.0031308 { 12.92 * x } else { 1.055 * x.powf(1.0 / 2.4) - 0.055 }
}
fn oklch_to_rgb(l: f64, c: f64, h: f64) -> [f64; 3] {
    let h = h * std::f64::consts::PI / 180.0;
    let (a, b) = (c * h.cos(), c * h.sin());
    let l_ = l + 0.3963377774 * a + 0.2158037573 * b;
    let m_ = l - 0.1055613458 * a - 0.0638541728 * b;
    let s_ = l - 0.0894841775 * a - 1.291485548 * b;
    let (l, m, s) = (l_.powi(3), m_.powi(3), s_.powi(3));
    [
        srgb_gamma(4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s),
        srgb_gamma(-1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s),
        srgb_gamma(-0.0041960863 * l - 0.7034186147 * m + 1.707614701 * s),
    ]
}
fn alpha_of(s: Option<&str>) -> f64 {
    match s.map(str::trim) {
        None => 1.0,
        Some(s) if s.ends_with('%') => s[..s.len() - 1].parse::<f64>().unwrap_or(100.0) / 100.0,
        Some(s) => s.parse().unwrap_or(1.0),
    }
}
fn num_or_pct(x: &str) -> f64 {
    if let Some(p) = x.strip_suffix('%') { p.parse::<f64>().unwrap_or(0.0) / 100.0 } else { x.parse().unwrap_or(0.0) }
}

/// The port of `parseColorRaw`: hex, `oklch()`, `rgb()`, `light-dark()`, named colours, and
/// `chosen()`, which is what `var(--chosen-name, ours)` of the theme is read as.
pub fn parse_color(v: &str) -> Option<Col> {
    let v = v.trim().to_ascii_lowercase();
    match v.as_str() {
        "currentcolor" | "inherit" => return Some(Col::Current),
        "white" => return Some(Col::One([1.0, 1.0, 1.0, 1.0])),
        "black" => return Some(Col::One([0.0, 0.0, 0.0, 1.0])),
        "transparent" => return Some(Col::One([0.0, 0.0, 0.0, 0.0])),
        _ => {}
    }
    if let Some(h) = v.strip_prefix('#') {
        let h: String = if h.len() == 3 || h.len() == 4 { h.chars().flat_map(|c| [c, c]).collect() } else { h.to_string() };
        if !(h.len() == 6 || h.len() == 8) || !h.chars().all(|c| c.is_ascii_hexdigit()) { return None; }
        let n = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).unwrap() as f64 / 255.0;
        return Some(Col::One([n(0), n(2), n(4), if h.len() == 8 { n(6) } else { 1.0 }]));
    }
    let open = v.find('(')?;
    if !v.ends_with(')') { return None; }
    let (name, body) = (&v[..open], &v[open + 1..v.len() - 1]);
    if name == "chosen" {
        let (token, own) = body.split_once(',')?;
        let token = CHOSEN.into_iter().find(|t| *t == token.trim())?;
        return match parse_color(own)? {
            Col::One(c) => Some(Col::Chosen(token, c, c)),
            Col::Pair(l, d) => Some(Col::Chosen(token, l, d)),
            _ => None,
        };
    }
    if name == "light-dark" {
        let p = split_top(body, ',');
        if p.len() != 2 { return None; }
        return match (parse_color(&p[0])?, parse_color(&p[1])?) {
            (Col::One(l), Col::One(d)) => Some(Col::Pair(l, d)),
            _ => None,
        };
    }
    let (main, alpha) = match body.split_once('/') { Some((m, a)) => (m, Some(a)), None => (body, None) };
    let comps = split_space(&main.replace(',', " "));
    match name {
        "oklch" if comps.len() >= 3 => {
            let rgb = oklch_to_rgb(num_or_pct(&comps[0]), comps[1].parse().ok()?, comps[2].parse().unwrap_or(0.0));
            Some(Col::One([rgb[0], rgb[1], rgb[2], alpha_of(alpha)]))
        }
        "rgb" | "rgba" if comps.len() >= 3 => {
            let c = |x: &str| if x.ends_with('%') { num_or_pct(x) } else { x.parse::<f64>().unwrap_or(0.0) / 255.0 };
            let a = match (alpha, comps.get(3)) { (Some(a), _) => alpha_of(Some(a)), (None, Some(a)) => a.parse().unwrap_or(1.0), _ => 1.0 };
            Some(Col::One([c(&comps[0]), c(&comps[1]), c(&comps[2]), a]))
        }
        _ => None,
    }
}
