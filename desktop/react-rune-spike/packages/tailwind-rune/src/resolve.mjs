// Build-time resolution of Tailwind classes into Rune style objects.
//
// Method: Tailwind v4's own engine (its design system, loaded from the app's CSS with the theme
// inlined) turns each class into CSS declarations, so the theme, the spacing and colour scales and
// arbitrary values (`w-[420px]`, `bg-[#f25966]`) all come from Tailwind. This file then maps the
// declarations onto Rune's properties with a table (PROPS below). Variants are read from the class
// name and become nested parts of the style object (`hover`, `press`, `focus`, `disabled`, `dark`,
// `sm` .. `xxl`), resolved in Rust. Anything the table cannot express is reported, by name.
import { __unstable__loadDesignSystem } from "tailwindcss";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, join, resolve as resolvePath } from "node:path";

const require = createRequire(import.meta.url);

// ------------------------------------------------------------------ variants

/** Variant name -> path in the style object. Order of nesting is normalised (outer first). */
const VARIANTS = {
  dark: "dark",
  sm: "sm", md: "md", lg: "lg", xl: "xl", "2xl": "xxl",
  disabled: "disabled",
  hover: "hover", "group-hover": "hover",
  active: "press",
  focus: "focus", "focus-visible": "focus", "focus-within": "focus",
};
const OUTER = ["dark", "sm", "md", "lg", "xl", "xxl", "disabled"];
/** What each interaction state can change: Rune paints these without running the view. */
const STATE_PROPS = {
  hover: new Set(["fill", "bc", "scale"]),
  press: new Set(["fill", "bc", "scale", "color", "off"]),
  focus: new Set(["fill", "bc", "ring"]),
};
const VARIANT_NOTES = {
  "group-hover": "partly: needs the `group` class on an ancestor, which Rune turns into a hover group",
  "focus-within": "partly: treated as focus of the element itself",
};

/** Split `dark:hover:bg-[a:b]` on colons outside brackets. */
export function splitVariants(cls) {
  const parts = [];
  let depth = 0, cur = "";
  for (const ch of cls) {
    if (ch === "[" || ch === "(") depth++;
    else if (ch === "]" || ch === ")") depth--;
    if (ch === ":" && depth === 0) { parts.push(cur); cur = ""; } else cur += ch;
  }
  parts.push(cur);
  return { variants: parts.slice(0, -1), utility: parts[parts.length - 1] };
}

// ------------------------------------------------------------------ CSS values

const PROPERTY_DEFAULTS = {
  "--tw-translate-x": "0", "--tw-translate-y": "0", "--tw-translate-z": "0",
  "--tw-scale-x": "1", "--tw-scale-y": "1", "--tw-scale-z": "1",
  "--tw-border-style": "solid", "--tw-gradient-from": "#0000", "--tw-gradient-via": "#0000", "--tw-gradient-to": "#0000",
  "--tw-gradient-from-position": "0%", "--tw-gradient-via-position": "50%", "--tw-gradient-to-position": "100%",
  "--tw-shadow": "0 0 #0000", "--tw-inset-shadow": "0 0 #0000", "--tw-ring-shadow": "0 0 #0000",
  "--tw-inset-ring-shadow": "0 0 #0000", "--tw-ring-offset-shadow": "0 0 #0000", "--tw-ring-offset-width": "0px",
  "--tw-shadow-alpha": "100%", "--tw-inset-shadow-alpha": "100%",
};

/** Substitute var(--x, fallback), innermost first, from `vars` then @property defaults. */
export function substitute(v, vars, depth = 0) {
  if (depth > 20 || !v.includes("var(")) return v;
  const i = v.lastIndexOf("var(");
  let d = 0, j = i + 4;
  for (; j < v.length; j++) {
    if (v[j] === "(") d++;
    else if (v[j] === ")") { if (d === 0) break; d--; }
  }
  const inner = v.slice(i + 4, j);
  const comma = topLevelIndex(inner, ",");
  const name = (comma < 0 ? inner : inner.slice(0, comma)).trim();
  const fallback = comma < 0 ? undefined : inner.slice(comma + 1).trim();
  let val = vars[name] ?? fallback ?? PROPERTY_DEFAULTS[name] ?? "";
  return substitute(v.slice(0, i) + val + v.slice(j + 1), vars, depth + 1);
}

function topLevelIndex(s, ch) {
  let d = 0;
  for (let i = 0; i < s.length; i++) {
    if (s[i] === "(") d++;
    else if (s[i] === ")") d--;
    else if (s[i] === ch && d === 0) return i;
  }
  return -1;
}
export function splitTop(s, ch = ",") {
  const out = [];
  let d = 0, cur = "";
  for (const c of s) {
    if (c === "(") d++;
    if (c === ")") d--;
    if (c === ch && d === 0) { out.push(cur.trim()); cur = ""; } else cur += c;
  }
  if (cur.trim()) out.push(cur.trim());
  return out;
}
function splitSpace(s) {
  return splitTop(s.trim().replace(/\s+/g, " "), " ");
}

/** Evaluates a length or number: px, rem (16 px), em, %, deg, turn, ms, s, calc(). */
export function evalNum(v) {
  v = v.trim();
  if (v.startsWith("calc(") && v.endsWith(")")) v = v.slice(5, -1);
  const toks = v.match(/-?\d*\.?\d+(?:e-?\d+)?[a-z%]*|[-+*/()]/gi);
  if (!toks || toks.join("").replace(/\s/g, "") !== v.replace(/\s/g, "")) return null;
  let pos = 0, unit = "";
  const atom = () => {
    const t = toks[pos++];
    if (t === "(") { const r = expr(); pos++; return r; }
    if (t === "-") return -atom();
    const m = t.match(/^(-?\d*\.?\d+(?:e-?\d+)?)([a-z%]*)$/i);
    if (!m) throw new Error("bad");
    let n = parseFloat(m[1]);
    const u = m[2].toLowerCase();
    if (u === "rem") { n *= 16; unit = "px"; }
    else if (u === "px") unit = "px";
    else if (u === "ms") { n /= 1000; unit = "s"; }
    else if (u === "turn") { n *= 360; unit = "deg"; }
    else if (u) unit = u;
    return n;
  };
  const term = () => {
    let a = atom();
    while (toks[pos] === "*" || toks[pos] === "/") { const op = toks[pos++]; const b = atom(); a = op === "*" ? a * b : a / b; }
    return a;
  };
  const expr = () => {
    let a = term();
    while (toks[pos] === "+" || toks[pos] === "-") { const op = toks[pos++]; const b = term(); a = op === "+" ? a + b : a - b; }
    return a;
  };
  try {
    const n = expr();
    if (pos !== toks.length || !Number.isFinite(n)) return null;
    return { n: Math.round(n * 1000) / 1000, unit };
  } catch {
    return null;
  }
}

// --- colours

function hex2(n) { return Math.round(Math.min(1, Math.max(0, n)) * 255).toString(16).padStart(2, "0"); }
function toHex([r, g, b, a = 1]) { return "#" + hex2(r) + hex2(g) + hex2(b) + hex2(a); }
function srgbGamma(x) { return x <= 0.0031308 ? 12.92 * x : 1.055 * Math.pow(x, 1 / 2.4) - 0.055; }
function oklchToRgb(L, C, H) {
  const h = (H * Math.PI) / 180;
  const a = C * Math.cos(h), b = C * Math.sin(h);
  const l_ = L + 0.3963377774 * a + 0.2158037573 * b;
  const m_ = L - 0.1055613458 * a - 0.0638541728 * b;
  const s_ = L - 0.0894841775 * a - 1.291485548 * b;
  const l = l_ ** 3, m = m_ ** 3, s = s_ ** 3;
  return [
    srgbGamma(4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s),
    srgbGamma(-1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s),
    srgbGamma(-0.0041960863 * l - 0.7034186147 * m + 1.707614701 * s),
  ];
}
function alphaOf(s) {
  if (s == null) return 1;
  s = s.trim();
  return s.endsWith("%") ? parseFloat(s) / 100 : parseFloat(s);
}
const NAMED = { white: [1, 1, 1, 1], black: [0, 0, 0, 1], transparent: [0, 0, 0, 0] };

/** Returns [r,g,b,a] (sRGB 0..1), {l, d} for light-dark(), "current", or null. */
export function parseColorRaw(v) {
  v = v.trim().toLowerCase();
  if (v === "currentcolor") return "current";
  if (v === "inherit") return "current";
  if (NAMED[v]) return NAMED[v];
  if (v.startsWith("#")) {
    let h = v.slice(1);
    if (h.length === 3 || h.length === 4) h = [...h].map((c) => c + c).join("");
    if (!/^[0-9a-f]{6}([0-9a-f]{2})?$/.test(h)) return null;
    const n = (i) => parseInt(h.slice(i, i + 2), 16) / 255;
    return [n(0), n(2), n(4), h.length === 8 ? n(6) : 1];
  }
  const fn = v.match(/^([a-z-]+)\((.*)\)$/s);
  if (!fn) return null;
  const [, name, body] = fn;
  if (name === "light-dark") {
    const [l, d] = splitTop(body).map(parseColorRaw);
    return l && d && typeof l !== "string" && typeof d !== "string" ? { l, d } : null;
  }
  if (name === "color-mix") {
    // color-mix(in oklab, C p%, transparent): Tailwind's opacity modifier.
    const parts = splitTop(body);
    if (parts.length !== 3 || !parts[0].startsWith("in ")) return null;
    const sp = splitSpace(parts[1]);
    const pct = sp.length > 1 && sp[sp.length - 1].endsWith("%") ? parseFloat(sp.pop()) / 100 : 0.5;
    const c = parseColorRaw(sp.join(" "));
    const other = parseColorRaw(parts[2]);
    if (!c || typeof c === "string" || !other || typeof other === "string") return null;
    const scale = (x) => [x[0], x[1], x[2], x[3] * pct];
    if (Array.isArray(other) && other[3] === 0) return c.l ? { l: scale(c.l), d: scale(c.d) } : scale(c);
    return null;
  }
  const [main, alpha] = body.split("/");
  const comps = splitSpace(main.replace(/,/g, " "));
  if (name === "oklch") {
    const L = comps[0].endsWith("%") ? parseFloat(comps[0]) / 100 : parseFloat(comps[0]);
    return [...oklchToRgb(L, parseFloat(comps[1]), parseFloat(comps[2]) || 0), alphaOf(alpha)];
  }
  if (name === "rgb" || name === "rgba") {
    const c = comps.map((x) => (x.endsWith("%") ? parseFloat(x) / 100 : parseFloat(x) / 255));
    return [c[0], c[1], c[2], alpha != null ? alphaOf(alpha) : comps[3] != null ? parseFloat(comps[3]) : 1];
  }
  return null;
}
export function parseColor(v) {
  const c = parseColorRaw(v);
  if (!c || c === "current") return c;
  if (Array.isArray(c)) return toHex(c);
  return { l: toHex(c.l), d: toHex(c.d) };
}

// ------------------------------------------------------------------ declarations -> Rune

const r = (o) => ({ ok: o });
const partial = (o, why) => ({ ok: o, partial: why });
const no = (why) => ({ no: why });
const IGNORE = { ok: {} };

function len(v, { allowAuto = false } = {}) {
  v = v.trim();
  if (v === "100%" || v === "100vw" || v === "100vh" || v === "100dvh" || v === "100svh") return "full";
  if (v === "fit-content" || v === "max-content" || v === "min-content") return "fit";
  if (v === "auto") return allowAuto ? "auto" : null;
  const n = evalNum(v);
  if (!n) return null;
  if (n.unit === "%") return `${n.n}%`;
  if (n.unit === "px" || n.unit === "") return n.n;
  return null;
}
function px(v) {
  const n = evalNum(v);
  return n && (n.unit === "px" || n.unit === "") ? n.n : null;
}
function color(prop) {
  return (v) => {
    const c = parseColor(v);
    if (c === "current") return no("currentColor is not tracked in Rune");
    return c ? r({ [prop]: c }) : no(`colour value ${v} not understood`);
  };
}
function spacing(...keys) {
  return (v) => {
    const n = px(v);
    if (n == null) return v.trim() === "auto" ? no("auto margins are not supported by Rune's builders") : no(`length ${v}`);
    return r(Object.fromEntries(keys.map((k) => [k, n])));
  };
}
function sizeProp(k) {
  return (v) => {
    const l = len(v, { allowAuto: true });
    if (l === "auto") return IGNORE;
    if (l == null) return no(`size ${v}`);
    if (k.startsWith("min") || k.startsWith("max")) {
      if (typeof l !== "number") return v.trim() === "none" ? IGNORE : no(`only point ${k} lengths are supported`);
    }
    return r({ [k]: l });
  };
}
function radius(keys) {
  return (v) => {
    const n = px(v);
    if (n == null) return v.includes("calc(infinity") || v.trim() === "9999px" ? r({ __corners: [keys, 9999] }) : no(`radius ${v}`);
    return r({ __corners: [keys, n] });
  };
}
const DIR_ANGLE = { "to top": 0, "to top right": 45, "to right": 90, "to bottom right": 135, "to bottom": 180, "to bottom left": 225, "to left": 270, "to top left": 315 };

function parseShadow(v) {
  // The largest of a list of `x y blur spread color` shadows (Rune draws one per element).
  let best = null;
  for (const s of splitTop(v)) {
    const toks = splitSpace(s);
    const nums = [], col = [];
    for (const t of toks) (evalNum(t) ? nums : col).push(t);
    if (toks[0] === "inset") return { inset: true };
    const c = col.length ? parseColor(col.join(" ")) : "#0000001a";
    if (!c || c === "current") continue;
    const [, y = 0, blur = 0, spread = 0] = nums.map((t) => evalNum(t).n);
    if (c === "#00000000" && !blur && !spread) continue;
    if (!best || blur > best.blur) best = { y, blur, spread, c };
  }
  return best;
}

/** CSS property -> mapper. A mapper returns {ok: partialStyle, partial?} or {no: reason}. */
export const PROPS = {
  display: (v) => ({ flex: r({ dir: "row" }), "inline-flex": partial({ dir: "row" }, "inline-flex is a flex row"), block: r({}), "inline-block": partial({}, "inline layout is not supported"),
    none: r({ hidden: true }), grid: no("grid is not mapped yet (Rune has grid_columns)"), "inline-grid": no("grid"), contents: no("display: contents"), inline: no("inline layout"),
    "flow-root": IGNORE, table: no("tables"), "-webkit-box": IGNORE, "list-item": IGNORE }[v.trim()] ?? no(`display ${v}`)),
  "flex-direction": (v) => ({ row: r({ dir: "row" }), column: r({ dir: "col" }) }[v.trim()] ?? no(`${v} (reversed order is not supported)`)),
  "flex-wrap": (v) => (v.trim() === "wrap" ? r({ wrap: true }) : v.trim() === "nowrap" ? r({ wrap: false }) : no(`flex-wrap ${v}`)),
  "align-items": (v) => ({ center: r({ items: "center" }), "flex-start": r({ items: "start" }), start: r({ items: "start" }), "flex-end": r({ items: "end" }), end: r({ items: "end" }), stretch: r({ items: "stretch" }), baseline: r({ items: "baseline" }), "last baseline": partial({ items: "baseline" }, "first baseline") }[v.trim()] ?? no(`align-items ${v}`)),
  "justify-content": (v) => ({ center: "center", "flex-start": "start", start: "start", "flex-end": "end", end: "end", "space-between": "between", "space-around": "around", "space-evenly": "evenly", normal: "start" }[v.trim()] ? r({ justify: { center: "center", "flex-start": "start", start: "start", "flex-end": "end", end: "end", "space-between": "between", "space-around": "around", "space-evenly": "evenly", normal: "start" }[v.trim()] }) : no(`justify-content ${v}`)),
  "align-self": (v) => ({ auto: "auto", center: "center", "flex-start": "start", start: "start", "flex-end": "end", end: "end", stretch: "stretch", baseline: "baseline" }[v.trim()] ? r({ self: { auto: "auto", center: "center", "flex-start": "start", start: "start", "flex-end": "end", end: "end", stretch: "stretch", baseline: "baseline" }[v.trim()] }) : no(`align-self ${v}`)),
  flex: (v) => {
    const t = v.trim();
    if (t === "none") return r({ grow: 0, shrink: 0 });
    if (t === "auto") return r({ grow: 1, shrink: 1 });
    if (t === "initial") return r({ grow: 0, shrink: 1 });
    const parts = splitSpace(t);
    const g = parseFloat(parts[0]);
    return Number.isFinite(g) ? partial({ grow: g, shrink: parts[1] != null ? parseFloat(parts[1]) : 1 }, parts[2] && parts[2] !== "0%" ? "flex-basis ignored" : undefined) : no(`flex ${v}`);
  },
  "flex-grow": (v) => r({ grow: parseFloat(v) }),
  "flex-shrink": (v) => r({ shrink: parseFloat(v) }),
  "flex-basis": () => no("flex-basis is not exposed by Rune's builders"),
  order: () => no("order (reorder the children instead)"),
  gap: spacing("gap"),
  "column-gap": (v) => (px(v) != null ? partial({ gap: px(v) }, "Rune has one gap for both axes") : no(`gap ${v}`)),
  "row-gap": (v) => (px(v) != null ? partial({ gap: px(v) }, "Rune has one gap for both axes") : no(`gap ${v}`)),
  width: sizeProp("w"),
  height: sizeProp("h"),
  "min-width": sizeProp("min_w"),
  "max-width": sizeProp("max_w"),
  "min-height": sizeProp("min_h"),
  "max-height": sizeProp("max_h"),
  "inline-size": sizeProp("w"),
  "block-size": sizeProp("h"),
  "aspect-ratio": (v) => {
    const [a, b] = v.split("/").map((x) => parseFloat(x));
    return Number.isFinite(a) ? r({ aspect: b ? a / b : a }) : no(`aspect-ratio ${v}`);
  },
  padding: spacing("pt", "pr", "pb", "pl"),
  "padding-inline": spacing("pl", "pr"),
  "padding-block": spacing("pt", "pb"),
  "padding-top": spacing("pt"), "padding-right": spacing("pr"), "padding-bottom": spacing("pb"), "padding-left": spacing("pl"),
  "padding-inline-start": spacing("pl"), "padding-inline-end": spacing("pr"),
  margin: spacing("mt", "mr", "mb", "ml"),
  "margin-inline": spacing("ml", "mr"),
  "margin-block": spacing("mt", "mb"),
  "margin-top": spacing("mt"), "margin-right": spacing("mr"), "margin-bottom": spacing("mb"), "margin-left": spacing("ml"),
  "margin-inline-start": spacing("ml"), "margin-inline-end": spacing("mr"),
  "margin-block-start": spacing("mt"), "margin-block-end": spacing("mb"),
  "padding-block-start": spacing("pt"), "padding-block-end": spacing("pb"),
  "min-inline-size": sizeProp("min_w"), "max-inline-size": sizeProp("max_w"),
  "min-block-size": sizeProp("min_h"), "max-block-size": sizeProp("max_h"),
  "inset-inline-start": (v) => (px(v) != null ? r({ __inset: { left: px(v) } }) : no(`inset ${v}`)),
  "inset-block-start": (v) => (px(v) != null ? r({ __inset: { top: px(v) } }) : no(`inset ${v}`)),
  "inset-inline-end": () => no("right/bottom insets: Rune places absolute children from the top-left"),
  "inset-block-end": () => no("right/bottom insets: Rune places absolute children from the top-left"),
  "-webkit-user-select": (v) => r({ select: v.trim() !== "none" }),
  position: (v) => (v.trim() === "absolute" ? r({ __abs: true }) : v.trim() === "relative" || v.trim() === "static" ? IGNORE : no(`position ${v}`)),
  inset: (v) => (px(v) != null ? r({ __inset: { top: px(v), left: px(v) } }) : no(`inset ${v}`)),
  "inset-inline": (v) => (px(v) != null ? r({ __inset: { left: px(v) } }) : no(`inset ${v}`)),
  "inset-block": (v) => (px(v) != null ? r({ __inset: { top: px(v) } }) : no(`inset ${v}`)),
  top: (v) => (px(v) != null ? r({ __inset: { top: px(v) } }) : no(`top ${v}`)),
  left: (v) => (px(v) != null ? r({ __inset: { left: px(v) } }) : no(`left ${v}`)),
  right: () => no("right/bottom insets: Rune places absolute children from the top-left"),
  bottom: () => no("right/bottom insets: Rune places absolute children from the top-left"),
  "z-index": () => no("z-index: Rune paints in tree order"),
  overflow: (v) => (v.trim() === "hidden" || v.trim() === "clip" ? r({ clip: true }) : v.trim() === "visible" ? IGNORE : no("scrolling is the <scroll> element, not a class")),
  "overflow-x": (v) => (v.trim() === "hidden" ? partial({ clip: true }, "clips both axes") : no("use <scroll horizontal>")),
  "overflow-y": (v) => (v.trim() === "hidden" ? partial({ clip: true }, "clips both axes") : no("use <scroll>")),
  "background-color": color("fill"),
  "background-image": (v) => {
    const m = v.trim().match(/^linear-gradient\((.*)\)$/s);
    if (!m) return no(v.includes("radial") ? "radial gradients are not mapped (Rune has radial_gradient)" : "background images");
    const parts = splitTop(m[1]);
    let angle = 180;
    if (/^(to |-?\d)/.test(parts[0])) {
      const dir = parts.shift().replace(/ in [a-z]+$/, "").trim();
      angle = DIR_ANGLE[dir] ?? evalNum(dir)?.n ?? 180;
    } else if (/^in /.test(parts[0])) parts.shift();
    const stops = [];
    for (const p of parts) {
      const t = splitSpace(p);
      let pos = null;
      if (t.length > 1 && t[t.length - 1].endsWith("%")) pos = parseFloat(t.pop()) / 100;
      const c = parseColor(t.join(" "));
      if (!c || c === "current") return no(`gradient stop ${p}`);
      stops.push([pos, c]);
    }
    stops.forEach((s, i) => { if (s[0] == null) s[0] = stops.length === 1 ? 0 : i / (stops.length - 1); });
    return r({ grad: { a: angle, s: stops } });
  },
  "border-radius": radius(["tl", "tr", "br", "bl"]),
  "border-top-left-radius": radius(["tl"]), "border-top-right-radius": radius(["tr"]),
  "border-bottom-right-radius": radius(["br"]), "border-bottom-left-radius": radius(["bl"]),
  "border-start-start-radius": radius(["tl"]), "border-start-end-radius": radius(["tr"]),
  "border-end-end-radius": radius(["br"]), "border-end-start-radius": radius(["bl"]),
  "border-width": (v) => (px(v) != null ? r({ bw: px(v) }) : no(`border-width ${v}`)),
  "border-top-width": () => no("per-side borders (Rune has border_sides; not mapped)"),
  "border-right-width": () => no("per-side borders (Rune has border_sides; not mapped)"),
  "border-bottom-width": () => no("per-side borders (Rune has border_sides; not mapped)"),
  "border-left-width": () => no("per-side borders (Rune has border_sides; not mapped)"),
  "border-inline-width": () => no("per-side borders"), "border-block-width": () => no("per-side borders"),
  "border-style": (v) => (v.trim() === "solid" ? IGNORE : v.trim() === "none" ? r({ bw: 0 }) : no(`border-style ${v} (Rune has border_dash; not mapped)`)),
  "border-color": color("bc"),
  opacity: (v) => { const n = evalNum(v); return n ? r({ opacity: n.unit === "%" ? n.n / 100 : n.n }) : no(`opacity ${v}`); },
  "box-shadow": (_v, vars) => {
    const out = {};
    const sh = parseShadow(substitute(vars["--tw-shadow"] ?? "0 0 #0000", vars));
    if (sh?.inset) return no("inset shadows");
    if (sh) out.shadow = [sh.y, sh.blur + Math.max(0, sh.spread), sh.c];
    const ring = parseShadow(substitute(vars["--tw-ring-shadow"] ?? "0 0 #0000", vars));
    if (ring && ring.spread) out.ring = [ring.spread, px(substitute("var(--tw-ring-offset-width)", vars)) ?? 0, ring.c];
    const inset = substitute(vars["--tw-inset-shadow"] ?? "0 0 #0000", vars);
    if (parseShadow(inset.replace(/^inset /, ""))) return partial(out, "inset shadows are not drawn");
    return r(out);
  },
  filter: (v) => {
    const parts = splitSpace(v).filter(Boolean);
    const out = {};
    for (const p of parts) {
      const m = p.match(/^blur\((.*)\)$/);
      if (m) out.blur = px(m[1]) ?? 0;
      else return no(`filter ${p} (Rune maps blur only here)`);
    }
    return r(out);
  },
  "backdrop-filter": (v) => {
    const parts = splitSpace(v).filter(Boolean);
    const out = {};
    for (const p of parts) {
      const m = p.match(/^blur\((.*)\)$/);
      if (m) out.bblur = px(m[1]) ?? 0;
      else return no(`backdrop-filter ${p} (only blur)`);
    }
    return r(out);
  },
  "-webkit-backdrop-filter": () => IGNORE,
  translate: (v) => {
    const [x, y = "0"] = splitSpace(v);
    const nx = px(x), ny = px(y);
    return nx != null && ny != null ? r({ off: [nx, ny] }) : no("percentage translations");
  },
  scale: (v) => {
    const [x, y = x] = splitSpace(v).map((t) => { const n = evalNum(t); return n ? (n.unit === "%" ? n.n / 100 : n.n) : NaN; });
    if (!Number.isFinite(x)) return no(`scale ${v}`);
    return x === y ? r({ scale: x }) : partial({ scale: x }, "non-uniform scale: x used");
  },
  rotate: (v) => { const n = evalNum(v); return n ? r({ rot: n.n }) : no(`rotate ${v}`); },
  transform: (v) => (v.trim() === "none" || /var\(--tw-/.test(v) ? IGNORE : no("transform functions (use translate/scale/rotate)")),
  "transition-property": () => IGNORE,
  "transition-duration": (v) => { const n = evalNum(v); return n ? r({ __dur: n.n }) : no(`duration ${v}`); },
  "transition-timing-function": (v) => r({ __ease: v.trim() }),
  "transition-delay": () => no("transition delays"),
  "transition-behavior": IGNORE.ok ? () => IGNORE : null,
  animation: (v) => {
    const name = splitSpace(v)[0];
    const dur = evalNum(splitSpace(v)[1] ?? "1s")?.n ?? 1;
    if (name === "none") return IGNORE;
    if (["spin", "pulse", "ping", "bounce"].includes(name)) return partial({ loop: { k: name, p: dur } }, name === "spin" ? undefined : "approximated with a renderer-owned loop");
    return no(`keyframe animation ${name}`);
  },
  "font-size": (v) => (px(v) != null ? r({ size: px(v) }) : no(`font-size ${v}`)),
  "line-height": (v) => {
    const n = evalNum(v);
    if (!n) return v.trim() === "normal" ? IGNORE : no(`line-height ${v}`);
    return n.unit === "px" ? r({ lh: n.n }) : n.unit === "" ? r({ lhr: n.n }) : no(`line-height ${v}`);
  },
  "font-weight": (v) => { const n = parseFloat(v); return Number.isFinite(n) ? r({ weight: n }) : no(`font-weight ${v}`); },
  "letter-spacing": (v) => { const n = evalNum(v); return n ? r({ tracking: n.unit === "em" ? n.n : n.n / 16 }) : no(`letter-spacing ${v}`); },
  "font-style": (v) => r({ italic: v.trim() === "italic" }),
  "font-family": (v) => (/mono/i.test(v) ? r({ mono: true }) : /sans/i.test(v) ? r({ mono: false }) : no("font families other than sans and mono")),
  "text-align": (v) => ({ left: "start", start: "start", center: "center", right: "end", end: "end" }[v.trim()] ? r({ align: { left: "start", start: "start", center: "center", right: "end", end: "end" }[v.trim()] }) : no(`text-align ${v}`)),
  color: color("color"),
  "text-overflow": (v) => (v.trim() === "ellipsis" ? r({ truncate: true }) : IGNORE),
  "white-space": (v) => (v.trim() === "nowrap" ? IGNORE : v.trim() === "normal" ? r({ wrap_text: true }) : partial({}, `white-space ${v}`)),
  "overflow-wrap": () => partial({ wrap_text: true }, "wraps at the element width"),
  "word-break": () => partial({ wrap_text: true }, "wraps at the element width"),
  "-webkit-line-clamp": (v) => r({ lines: parseInt(v) }),
  "line-clamp": (v) => r({ lines: parseInt(v) }),
  "-webkit-box-orient": () => IGNORE,
  "text-decoration-line": () => no("underline and strike-through on whole text (Rune has byte-range strikes)"),
  "text-transform": () => no("text-transform (transform the string in JavaScript)"),
  "font-variant-numeric": () => no("numeric font variants"),
  "-webkit-font-smoothing": () => IGNORE, "-moz-osx-font-smoothing": () => IGNORE,
  cursor: () => partial({}, "cursor is set by Rune per role"),
  "user-select": (v) => r({ select: v.trim() !== "none" }),
  "pointer-events": () => no("pointer-events"),
  visibility: (v) => (v.trim() === "hidden" ? partial({ opacity: 0 }, "drawn transparent, still hit-tested") : IGNORE),
  "box-sizing": () => IGNORE,
  outline: () => partial({}, "outlines: use ring"),
  "outline-style": () => IGNORE, "outline-offset": () => partial({}, "outline offset"), "outline-width": () => partial({}, "outline width"), "outline-color": () => partial({}, "outline colour"),
  "will-change": () => IGNORE, isolation: () => IGNORE, "content-visibility": () => IGNORE, appearance: () => IGNORE,
  "object-fit": () => no("no image element yet"), "object-position": () => no("no image element yet"),
  "fill": () => no("SVG fill"), stroke: () => no("SVG stroke"), "stroke-width": () => no("SVG stroke"),
  // Our own utilities (rune.css): motion Tailwind lacks.
  "--rune-spring": (v) => { const [d, b] = splitSpace(v).map(parseFloat); return r({ motion: { d, b } }); },
  "--rune-enter": (v) => r({ enter: v.trim() }),
  "--rune-exit": (v) => r({ exit: v.trim() }),
  "--rune-loop": (v) => { const [k, p = "3", tx = "0.5", ty = "0"] = splitSpace(v); return r({ loop: { k, p: parseFloat(p), to: [parseFloat(tx), parseFloat(ty)] } }); },
  "--rune-group": () => r({ group: true }),
};

/** Families for the coverage report, by Tailwind's documentation sections. */
export const FAMILY_OF_PROP = [
  [/^(display|position|inset|top|left|right|bottom|z-index|overflow|visibility|box-sizing|isolation|aspect-ratio|object-|float|clear|columns|break-|box-decoration)/, "layout"],
  [/^(flex|align|justify|order|gap|column-gap|row-gap|grid|place-)/, "flexbox and grid"],
  [/^(padding|margin|space)/, "spacing"],
  [/^(width|height|min-|max-|inline-size|block-size|size)/, "sizing"],
  [/^(font|line-height|letter-spacing|text-|color|white-space|word-break|overflow-wrap|-webkit-line-clamp|line-clamp|list-style|vertical-align|hyphens|content|-webkit-font|-moz-osx|tab-size|text-shadow|-webkit-box-orient)/, "typography"],
  [/^(background|--tw-gradient)/, "backgrounds and gradients"],
  [/^(border|outline|--tw-ring|divide)/, "borders and radius"],
  [/^(box-shadow|opacity|mix-blend|--tw-shadow|mask)/, "effects and shadows"],
  [/^(filter|backdrop-filter|-webkit-backdrop-filter)/, "filters"],
  [/^(transition|animation)/, "transitions and animation"],
  [/^(translate|scale|rotate|transform|perspective|backface)/, "transforms"],
  [/^(cursor|user-select|pointer-events|scroll|touch-action|resize|caret|accent|appearance|will-change|field-sizing|color-scheme)/, "interactivity"],
  [/^(fill|stroke)/, "svg"],
  [/^(forced-color|clip|position: absolute)/, "accessibility"],
];

// ------------------------------------------------------------------ the resolver

function parseRule(css) {
  // One rule per utility: `.cls { decl; decl; @supports (...) { ... } }`. Nested blocks are
  // progressive enhancements; the plain declarations before them are the fallback we use.
  const open = css.indexOf("{");
  if (open < 0) return null;
  const selector = css.slice(0, open).trim();
  let depth = 0, body = "";
  for (let i = open + 1; i < css.length; i++) {
    const c = css[i];
    if (c === "{") { depth++; continue; }
    if (c === "}") { if (depth === 0) break; depth--; body += ";"; continue; }
    if (depth === 0) body += c;
  }
  const decls = [];
  for (const line of splitTop(body.replace(/@supports[^;{]*;?/g, ""), ";")) {
    const i = line.indexOf(":");
    if (i < 0) continue;
    decls.push([line.slice(0, i).trim(), line.slice(i + 1).trim()]);
  }
  const rest = css.slice(css.indexOf("}", open) + 1).trim();
  return { selector, decls, more: rest.length > 0 && !rest.startsWith("@property") };
}

export async function createResolver({ cssFile, css } = {}) {
  const twDir = dirname(require.resolve("tailwindcss/package.json"));
  const ownDir = dirname(new URL(import.meta.url).pathname);
  const input = css ?? (cssFile ? readFileSync(cssFile, "utf8") : '@import "tailwindcss/theme" theme(inline); @import "tailwindcss/utilities"; @import "tailwind-rune/rune.css";');
  const base = cssFile ? dirname(resolvePath(cssFile)) : process.cwd();
  const ds = await __unstable__loadDesignSystem(input, {
    base,
    async loadStylesheet(id, from) {
      let file;
      if (id === "tailwindcss" || id.startsWith("tailwindcss/")) file = join(twDir, (id === "tailwindcss" ? "index" : id.slice(12)) + ".css");
      else if (id === "tailwind-rune/rune.css") file = join(ownDir, "..", "rune.css");
      else file = resolvePath(from, id);
      return { path: file, base: dirname(file), content: readFileSync(file, "utf8") };
    },
  });
  const cache = new Map();

  /** Declarations of one bare utility (no variants), or an error. */
  function utilityDecls(utility) {
    if (cache.has(utility)) return cache.get(utility);
    const [css] = ds.candidatesToCss([utility]);
    let out;
    // `group` and `peer` are markers with no CSS of their own.
    if (utility === "group" || utility.startsWith("group/")) out = { decls: [["--rune-group", "1"]] };
    else if (utility === "peer" || utility.startsWith("peer/")) out = { unsupported: "peer markers: Rune does not expose sibling state", decls: [] };
    else if (!css) out = { error: "Tailwind does not know this class" };
    else {
      const rule = parseRule(css);
      const sel = rule?.selector ?? "";
      if (!rule) out = { error: "no rule" };
      else if (/[>~+ ]/.test(sel.replace(/\\./g, "")) || sel.includes(":where") || sel.includes(":is(")) out = { unsupported: "it styles children or siblings (a CSS selector Rune has no equivalent of)", decls: [] };
      else if (sel.includes("::")) out = { unsupported: "pseudo-elements (::before, ::placeholder ...)", decls: [] };
      else out = { decls: rule.decls };
    }
    cache.set(utility, out);
    return out;
  }

  /**
   * Resolves a list of classes into one style object. Cross-class variables (gradient stops,
   * ring and shadow colours, border style) are combined per variant group, as in CSS.
   * Returns { style, issues: [{cls, level: "error"|"warning", message}] }.
   */
  function resolveClasses(classes) {
    const issues = [];
    const groups = new Map(); // variant path -> [{cls, decls}]
    for (const raw of classes) {
      const cls = raw.replace(/^!|!$/g, "");
      if (!cls) continue;
      const { variants, utility } = splitVariants(cls);
      const path = [];
      let ok = true;
      for (const v of variants) {
        const p = VARIANTS[v];
        if (!p) {
          const why = v.startsWith("peer") ? "peer-* variants need sibling state Rune does not expose"
            : v.startsWith("group-") ? "only group-hover is mapped"
            : ["first", "last", "odd", "even", "only"].includes(v) ? "structural variants (first:, odd: ...) are not mapped; use the index in JavaScript"
            : ["before", "after", "placeholder", "selection", "marker", "file"].includes(v) ? "pseudo-elements"
            : ["motion-safe", "motion-reduce"].includes(v) ? "Rune applies reduced motion itself"
            : "this variant is not mapped";
          issues.push({ cls, level: "warning", message: `variant "${v}:" is not supported: ${why}` });
          ok = false;
          break;
        }
        if (VARIANT_NOTES[v]) issues.push({ cls, level: "info", message: VARIANT_NOTES[v] });
        path.push(p);
      }
      if (!ok) continue;
      if (variants.length && !ds.candidatesToCss([cls])[0]) {
        issues.push({ cls, level: "error", message: "Tailwind does not know this class" });
        continue;
      }
      const d = utilityDecls(utility);
      if (d.error) { issues.push({ cls, level: "error", message: d.error }); continue; }
      if (d.unsupported) { issues.push({ cls, level: "warning", message: `not supported: ${d.unsupported}` }); continue; }
      path.sort((a, b) => (OUTER.includes(b) ? 1 : 0) - (OUTER.includes(a) ? 1 : 0));
      const key = path.join(".");
      if (!groups.has(key)) groups.set(key, []);
      groups.get(key).push({ cls, decls: d.decls });
    }
    const style = {};
    const baseVars = {};
    for (const [key, items] of [...groups].sort((a, b) => a[0].length - b[0].length)) {
      const vars = { ...baseVars };
      for (const it of items) for (const [p, v] of it.decls) if (p.startsWith("--tw-")) vars[p] = v;
      if (key === "") Object.assign(baseVars, vars);
      const part = {};
      let dur = null, ease = null, abs = false, inset = {};
      for (const it of items) {
        for (const [prop, rawV] of it.decls) {
          if (prop.startsWith("--tw-")) continue;
          const val = substitute(rawV, vars);
          const map = PROPS[prop];
          if (!map) { issues.push({ cls: it.cls, level: "warning", message: `CSS property "${prop}" has no Rune equivalent` }); continue; }
          const res = map(val, vars);
          if (res.no) { issues.push({ cls: it.cls, level: "warning", message: `not supported: ${res.no}` }); continue; }
          if (res.partial) issues.push({ cls: it.cls, level: "info", message: `partly: ${res.partial}` });
          for (const [k, v] of Object.entries(res.ok)) {
            if (k === "__dur") dur = v;
            else if (k === "__ease") ease = v;
            else if (k === "__abs") abs = true;
            else if (k === "__inset") inset = { ...inset, ...v };
            else if (k === "__corners") {
              const [keys, n] = v;
              const c = part.corners ?? (part.radius != null ? [part.radius, part.radius, part.radius, part.radius] : [0, 0, 0, 0]);
              const idx = { tl: 0, tr: 1, br: 2, bl: 3 };
              for (const kk of keys) c[idx[kk]] = n;
              if (c.every((x) => x === c[0])) { part.radius = c[0]; delete part.corners; } else { part.corners = c; delete part.radius; }
            } else part[k] = v;
          }
        }
      }
      if (dur != null || ease != null) {
        // Tailwind's tween curves become springs of the same duration: Rune's `motion` is a
        // spring. Bounce 0 matches ease-out closely; ease-in and linear differ in shape.
        part.motion = { d: dur ?? 0.15, b: 0 };
        if (ease && !/cubic-bezier\(0, 0, 0\.2, 1\)|cubic-bezier\(0\.4, 0, 0\.2, 1\)/.test(ease))
          issues.push({ cls: items.find((i) => i.decls.some(([p]) => p === "transition-timing-function"))?.cls ?? items[0].cls, level: "info", message: `partly: easing ${ease} becomes a spring with no bounce` });
      }
      if (abs) part.abs = [inset.left ?? 0, inset.top ?? 0];
      else if (inset.left != null || inset.top != null) issues.push({ cls: items[0].cls, level: "warning", message: "insets without `absolute` do nothing in Rune" });
      // Place the part at its path, checking what interaction states can carry.
      const path = key ? key.split(".") : [];
      const state = path.find((p) => STATE_PROPS[p]);
      if (state) {
        for (const k of Object.keys(part)) {
          if (!STATE_PROPS[state].has(k)) {
            issues.push({ cls: items.find(Boolean).cls, level: "warning", message: `"${k}" cannot change on ${state} (Rune paints ${state} states without a view run; supported: ${[...STATE_PROPS[state]].join(", ")})` });
            delete part[k];
          }
        }
      }
      let target = style;
      for (const p of path) target = target[p] ??= {};
      Object.assign(target, part);
    }
    return { style, issues };
  }

  return { resolveClasses, designSystem: ds, utilityDecls };
}
