// Build-time resolution of Tailwind classes into our style properties (crates/core/src/style.rs).
//
// Method: Tailwind v4's own engine (its design system, loaded from the app's CSS with the theme
// inlined) turns each class into CSS declarations, so the theme, the spacing and colour scales and
// arbitrary values (`w-[420px]`, `bg-[#f25966]`) all come from Tailwind. This file then maps the
// declarations onto our style properties with a table (PROPS below). Variants are read from the
// class name and become nested parts of the style object (`hover`, `press`, `focus`,
// `focus_visible`, the component states `open` .. `invalid`, `disabled`, `dark`, `sm` .. `xxl`),
// resolved in Rust.
//
// The rule: a class we cannot draw exactly is an error that names the class, never a silent
// approximation. Every issue this file reports is an error; the build stops on it. Where our
// vocabulary gives a Tailwind class a meaning of its own, that meaning is documented in the
// package README ("What classes mean here"): transitions are springs, and so on.
import { __unstable__loadDesignSystem } from "tailwindcss";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, join, resolve as resolvePath } from "node:path";
import { fileURLToPath } from "node:url";

const require = createRequire(import.meta.url);
const OWN_DIR = dirname(fileURLToPath(import.meta.url));
/** The design tokens: the one theme both resolvers read (the Rust one embeds the same file). */
export const THEME_FILE = join(OWN_DIR, "..", "..", "..", "design", "theme.css");

/** What an app gets when it names no CSS entry: Tailwind's theme and utilities, ours, and the design tokens. */
export const DEFAULT_CSS = '@import "tailwindcss/theme" theme(inline); @import "tailwindcss/utilities"; @import "@rouge-kit/style/utilities.css"; @import "@rouge-kit/style/theme.css";';

// ------------------------------------------------------------------ variants

/** Variant name -> path in the style object. */
const VARIANTS = {
  dark: "dark",
  // The window is not the active one (its selection shows in grey): resolved by the backend, as dark.
  inactive: "inactive",
  sm: "sm", md: "md", lg: "lg", xl: "xl", "2xl": "xxl",
  disabled: "disabled", "aria-disabled": "disabled",
  open: "open", "aria-expanded": "open",
  checked: "checked", "aria-checked": "checked",
  selected: "selected", "aria-selected": "selected",
  highlighted: "highlighted",
  invalid: "invalid", "aria-invalid": "invalid",
  hover: "hover", "group-hover": "hover",
  active: "press",
  "group-active": "group_press",
  "adjacent-active": "adjacent_press",
  "group-focus-visible": "group_focus_visible",
  focus: "focus",
  "focus-visible": "focus_visible",
  placeholder: "placeholder",
  selection: "selection",
};
/** Nesting order of a path, outermost first: as Tailwind's CSS applies them, later wins. */
const RANK = { dark: 0, inactive: 0, sm: 1, md: 1, lg: 1, xl: 1, xxl: 1, open: 2, checked: 2, selected: 2, highlighted: 2, invalid: 2, disabled: 2, hover: 3, press: 3, group_press: 3, adjacent_press: 3, group_focus_visible: 3, focus: 3, focus_visible: 3, placeholder: 4, selection: 4 };
/** Pseudo-element variants of a text field: the one property each may set, and where it goes. */
const PSEUDO = { placeholder: ["color", "ph"], selection: ["fill", "sel"] };
/** What each interaction state can change: the backend paints these without rebuilding the node. */
export const STATE_PROPS = {
  hover: new Set(["fill", "bc", "scale"]),
  press: new Set(["fill", "bc", "scale", "color", "off"]),
  group_press: new Set(["fill", "bc"]),
  adjacent_press: new Set(["fill", "bc"]),
  group_focus_visible: new Set(["ring"]),
  focus: new Set(["fill", "bc", "ring"]),
  focus_visible: new Set(["ring"]),
};
/** Every nested key of a style object. */
export const NESTED = new Set(["hover", "press", "group_press", "adjacent_press", "group_focus_visible", "focus", "focus_visible", "open", "checked", "selected", "highlighted", "invalid", "disabled", "dark", "inactive", "sm", "md", "lg", "xl", "xxl"]);

function variantError(v) {
  if (v === "focus-within") return "a descendant's focus is not available; style the focused element itself";
  if (v.startsWith("peer")) return "peer-* variants are not mapped; a neighbour's press is adjacent-active:";
  if (v.startsWith("group-")) return "only group-hover, group-active and group-focus-visible are mapped";
  if (["first", "last", "odd", "even", "only"].includes(v)) return "structural variants (first:, odd: ...) are not mapped; use the index in code";
  if (["before", "after", "marker", "file"].includes(v)) return "pseudo-elements";
  if (["motion-safe", "motion-reduce"].includes(v)) return "reduced motion is applied by the platform";
  if (v === "starting" || v.startsWith("data-")) return "enter and exit styles are our enter-* and exit-* classes";
  return "this variant is not mapped";
}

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
  // A theme variable (a non-inline @theme writes var(--color-x)) comes from the theme.
  const val = vars[name] ?? (vars.__theme && !name.startsWith("--tw-") ? vars.__theme(name) : null) ?? fallback ?? PROPERTY_DEFAULTS[name] ?? "";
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

export const round3 = (n) => Math.round(n * 1000) / 1000;

/**
 * Evaluates a linear CSS expression (numbers with units, + - * /, parentheses, calc()) into
 * coefficients by unit: { "": n, px: n, "%": n, vw: n, vh: n, deg: n, s: n, em: n }. rem is 16 px,
 * ms and turn are converted. Returns null for anything else (min(), a product of two lengths).
 */
export function evalLinear(v) {
  v = v.trim().replace(/calc\(/g, "(");
  const toks = v.match(/-?\d*\.?\d+(?:e-?\d+)?[a-z%]*|[-+*/()]/gi);
  if (!toks || toks.join("").replace(/\s/g, "") !== v.replace(/\s/g, "")) return null;
  let pos = 0;
  const scalar = (n) => ({ "": n });
  const isScalar = (a) => Object.keys(a).every((k) => k === "" || a[k] === 0);
  const mul = (a, k) => Object.fromEntries(Object.entries(a).map(([u, n]) => [u, n * k]));
  const add = (a, b, sign) => {
    const o = { ...a };
    for (const [u, n] of Object.entries(b)) o[u] = (o[u] ?? 0) + sign * n;
    return o;
  };
  const atom = () => {
    const t = toks[pos++];
    if (t === undefined) throw new Error("end");
    if (t === "(") { const r = expr(); if (toks[pos++] !== ")") throw new Error("paren"); return r; }
    if (t === "-") return mul(atom(), -1);
    if (t === "+") return atom();
    const m = t.match(/^(-?\d*\.?\d+(?:e-?\d+)?)([a-z%]*)$/i);
    if (!m) throw new Error("bad");
    let n = parseFloat(m[1]);
    let u = m[2].toLowerCase();
    if (u === "rem") { n *= 16; u = "px"; }
    else if (u === "ms") { n /= 1000; u = "s"; }
    else if (u === "turn") { n *= 360; u = "deg"; }
    else if (u === "rad") { n *= 180 / Math.PI; u = "deg"; }
    else if (u === "grad") { n *= 0.9; u = "deg"; }
    else if (u === "dvh" || u === "svh" || u === "lvh") u = "vh";
    else if (u === "dvw" || u === "svw" || u === "lvw") u = "vw";
    return { [u]: n };
  };
  const term = () => {
    let a = atom();
    while (toks[pos] === "*" || toks[pos] === "/") {
      const op = toks[pos++];
      const b = atom();
      if (op === "*") {
        if (isScalar(b)) a = mul(a, b[""] ?? 0);
        else if (isScalar(a)) a = mul(b, a[""] ?? 0);
        else throw new Error("product of lengths");
      } else {
        if (!isScalar(b) || !b[""]) throw new Error("division");
        a = mul(a, 1 / b[""]);
      }
    }
    return a;
  };
  const expr = () => {
    let a = term();
    while (toks[pos] === "+" || toks[pos] === "-") { const op = toks[pos++]; a = add(a, term(), op === "+" ? 1 : -1); }
    return a;
  };
  try {
    const r = expr();
    if (pos !== toks.length) return null;
    for (const k of Object.keys(r)) { if (!Number.isFinite(r[k])) return null; if (r[k] === 0 && k !== "") delete r[k]; }
    return r;
  } catch {
    return null;
  }
}

/** A single-unit number: { n, unit } (unit "" for a plain number), or null. */
export function evalNum(v) {
  const r = evalLinear(v);
  if (!r) return null;
  const units = Object.keys(r).filter((k) => k !== "" && r[k] !== 0);
  if (units.length > 1) return null;
  const unit = units[0] ?? "";
  const n = unit ? r[unit] + (r[""] ?? 0) : (r[""] ?? 0);
  if (unit && r[""]) return null; // 1px + 2 is not a length
  return { n: round3(n), unit: unit === "px" ? "px" : unit };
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
    return l && d && typeof l !== "string" && typeof d !== "string" && Array.isArray(l) && Array.isArray(d) ? { l, d } : null;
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

// --- motion

/** The highest point of a CSS cubic-bezier's progress (1 when it does not overshoot). */
export function bezierPeak(x1, y1, x2, y2) {
  let peak = 1;
  for (let i = 0; i <= 1000; i++) {
    const t = i / 1000, u = 1 - t;
    const y = 3 * u * u * t * y1 + 3 * u * t * t * y2 + t * t * t;
    if (y > peak) peak = y;
  }
  return peak;
}

/**
 * A spring's bounce for a given overshoot (0.05 = 5% past the target): a spring of damping
 * ratio z overshoots by exp(-z pi / sqrt(1 - z^2)), and bounce is 1 - z.
 */
export function bounceForOvershoot(o) {
  if (o <= 0) return 0;
  const l = Math.log(o);
  const z = -l / Math.sqrt(Math.PI * Math.PI + l * l);
  return round3(1 - z);
}

/**
 * A CSS timing function as a spring of the transition's duration: { bounce } or { no }.
 * A curve that decelerates into its end inside 0..1 is drawn as a spring that settles over the
 * same duration (springs carry velocity when interrupted). A curve that leaves 0..1 (an
 * overshoot) is not a spring: it is drawn exactly, as a timed curve (`timedEase`), and is not
 * asked here. A curve that ends at speed (ease-in, linear, steps) has no spring that draws it.
 */
export function springForEase(e) {
  const t = e.trim();
  const m = t.match(/^cubic-bezier\(([^)]*)\)$/);
  if (!m) return { no: `the timing function ${t} ends at speed; a spring always settles (use an ease-out or overshooting curve)` };
  const [x1, y1, x2, y2] = m[1].split(",").map((x) => parseFloat(x));
  if (![x1, y1, x2, y2].every(Number.isFinite)) return { no: `timing function ${t}` };
  // Decelerates into the end: the last control point is left of the end and not below it.
  if (!(x2 < 1 && y2 >= 1 - 1e-9)) return { no: `the curve ${t} ends at speed; a spring always settles (use an ease-out or overshooting curve)` };
  return { bounce: bounceForOvershoot(bezierPeak(x1, y1, x2, y2) - 1) };
}

/**
 * The control points of a cubic-bezier() whose progress leaves 0..1 (a y control point outside
 * it: an overshoot past the end, or a dip before the start), or null. Such a curve is drawn
 * exactly, on its duration, for place, size, translation, scale, rotation and opacity; no
 * spring has its shape (a spring of the same overshoot reaches its peak later and is still
 * moving when the curve has ended). Colours move over the same duration without overshoot: a
 * colour cannot pass its target.
 */
export function timedEase(e) {
  const p = e.trim().startsWith("cubic-bezier(") ? bezierForEase(e) : null;
  return p && (p[1] < 0 || p[1] > 1 || p[3] < 0 || p[3] > 1) ? p : null;
}

/**
 * A CSS timing function as the four control points of a cubic Bézier, or null (steps). Enter
 * and exit transitions are drawn as tweens, so any such curve plays exactly there, including
 * the ones no spring draws (ease-in, linear).
 */
export function bezierForEase(e) {
  const t = e.trim();
  if (t === "linear") return [0, 0, 1, 1];
  const m = t.match(/^cubic-bezier\(([^)]*)\)$/);
  if (!m) return null;
  const p = m[1].split(",").map((x) => parseFloat(x));
  return p.length === 4 && p.every(Number.isFinite) ? p : null;
}

// ------------------------------------------------------------------ declarations -> our properties

const r = (o) => ({ ok: o });
const no = (why) => ({ no: why });
const IGNORE = { ok: {} };

/**
 * A size: points, "full" (100%), a fraction ("50%"), "fit", "auto", or a window-relative
 * length ({vw, vh, pt}). Returns null when it cannot be expressed.
 */
export function len(v) {
  const t = v.trim();
  if (t === "auto") return "auto";
  if (t === "fit-content" || t === "max-content" || t === "min-content") return "fit";
  if (t === "none") return "auto";
  const e = evalLinear(t);
  if (!e) return null;
  const { "": plain = 0, px: p = 0, "%": pc = 0, vw = 0, vh = 0, ...rest } = e;
  if (Object.keys(rest).length) return null;
  const pts = round3(p + plain);
  if (vw || vh) {
    if (pc) return null;
    const o = {};
    if (vw) o.vw = round3(vw / 100);
    if (vh) o.vh = round3(vh / 100);
    if (pts) o.pt = pts;
    return o;
  }
  if (pc) {
    if (pts) return null;
    return pc === 100 ? "full" : `${round3(pc)}%`;
  }
  return pts;
}
function px(v) {
  const n = evalNum(v);
  return n && (n.unit === "px" || n.unit === "") ? n.n : null;
}
/** An inset edge: points, a fraction ("50%"), "auto" (free), or null. */
function edge(v) {
  const t = v.trim();
  if (t === "auto") return "auto";
  const n = evalNum(t);
  if (!n) return null;
  if (n.unit === "px" || n.unit === "") return n.n;
  if (n.unit === "%") return `${n.n}%`;
  return null;
}
function color(prop) {
  return (v) => {
    const c = parseColor(v);
    if (c === "current") return no("currentColor is not tracked");
    return c ? r({ [prop]: c }) : no(`colour value ${v} not understood`);
  };
}
function spacing(...keys) {
  return (v) => {
    const n = px(v);
    if (n == null) return v.trim() === "auto" ? no("auto margins are not supported") : no(`length ${v}`);
    return r(Object.fromEntries(keys.map((k) => [k, n])));
  };
}
function sizeProp(k) {
  return (v) => {
    const l = len(v);
    if (l == null) return no(`size ${v.trim()}`);
    if (l === "fit" && k !== "w" && k !== "h") return no(`${v.trim()} as a minimum or maximum`);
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
function inset(...sides) {
  return (v) => {
    const e = edge(v);
    if (e == null) return no(`inset ${v.trim()}`);
    return r({ __inset: Object.fromEntries(sides.map((s) => [s, e])) });
  };
}
function borderWidth(...sides) {
  return (v) => {
    const n = px(v);
    if (n == null) return no(`border width ${v}`);
    return r({ __bw: Object.fromEntries(sides.map((s) => [s, n])) });
  };
}
// CSS: an angle in degrees, 0 pointing up and 90 right. A corner's angle follows the box's
// proportions (the one here is a square's); its corner goes with it (x 1 right or -1 left, y 1
// bottom or -1 top) for the backend to resolve once the box is laid out.
const DIR_ANGLE = { "to top": 0, "to top right": 45, "to right": 90, "to bottom right": 135, "to bottom": 180, "to bottom left": 225, "to left": 270, "to top left": 315 };
const DIR_CORNER = { "to top right": [1, -1], "to bottom right": [1, 1], "to bottom left": [-1, 1], "to top left": [-1, -1] };
const DIR_ALIAS = { "to right top": "to top right", "to right bottom": "to bottom right", "to left bottom": "to bottom left", "to left top": "to top left" };

/** A CSS shadow list as our shadows, in CSS order (the first on top); transparent zero layers dropped. */
export function parseShadows(v) {
  const out = [];
  for (const s of splitTop(v)) {
    let toks = splitSpace(s);
    const insetShadow = toks[0] === "inset";
    if (insetShadow) toks = toks.slice(1);
    const nums = [], col = [];
    for (const t of toks) (evalNum(t) ? nums : col).push(t);
    const [x = 0, y = 0, blur = 0, spread = 0] = nums.map((t) => evalNum(t).n);
    if (!x && !y && !blur && !spread) continue; // draws nothing, whatever its colour
    const c = col.length ? parseColor(col.join(" ")) : "#000000ff";
    if (c === "current") return { no: "a shadow or ring in currentColor (give it a colour)" };
    if (!c) return { no: `shadow ${s}` };
    const sh = [x, y, blur, spread, c];
    if (insetShadow) sh.push(true);
    out.push(sh);
  }
  return { list: out };
}

/** CSS property -> mapper. A mapper returns {ok: partialStyle} or {no: reason}. */
export const PROPS = {
  // `hidden: false` makes `md:flex` undo a base `hidden`. Every box lays out as flex here, so
  // `inline-flex` is a flex row and `block` a column (the element's default).
  display: (v) => ({ flex: r({ dir: "row", hidden: false }), "inline-flex": r({ dir: "row", hidden: false }), block: r({ hidden: false }),
    none: r({ hidden: true }), "flow-root": r({ hidden: false }), "-webkit-box": IGNORE }[v.trim()] ?? no(`display ${v.trim()} (layout here is flex)`)),
  "flex-direction": (v) => ({ row: r({ dir: "row" }), column: r({ dir: "col" }) }[v.trim()] ?? no(`${v} (reversed order is not supported)`)),
  "flex-wrap": (v) => (v.trim() === "wrap" ? r({ wrap: true }) : v.trim() === "nowrap" ? r({ wrap: false }) : no(`flex-wrap ${v}`)),
  "align-items": (v) => { const m = { center: "center", "flex-start": "start", start: "start", "flex-end": "end", end: "end", stretch: "stretch", baseline: "baseline" }[v.trim()]; return m ? r({ items: m }) : no(`align-items ${v.trim()}`); },
  "justify-content": (v) => { const m = { center: "center", "flex-start": "start", start: "start", "flex-end": "end", end: "end", "space-between": "between", "space-around": "around", "space-evenly": "evenly", normal: "start" }[v.trim()]; return m ? r({ justify: m }) : no(`justify-content ${v.trim()}`); },
  "align-self": (v) => { const m = { auto: "auto", center: "center", "flex-start": "start", start: "start", "flex-end": "end", end: "end", stretch: "stretch", baseline: "baseline" }[v.trim()]; return m ? r({ self: m }) : no(`align-self ${v.trim()}`); },
  flex: (v) => {
    const t = v.trim();
    if (t === "none") return r({ grow: 0, shrink: 0 });
    if (t === "auto") return r({ grow: 1, shrink: 1 });
    if (t === "initial") return r({ grow: 0, shrink: 1 });
    const parts = splitSpace(t);
    const g = parseFloat(parts[0]);
    if (!Number.isFinite(g)) return no(`flex ${t}`);
    // `flex: 0 auto` is grow and basis; `flex: 1 1 0%` grow, shrink and basis.
    if (parts.length === 2 && !Number.isFinite(Number(parts[1]))) parts.splice(1, 0, "1");
    if (parts[2] && parts[2] !== "0%" && parts[2] !== "0" && parts[2] !== "auto") return no(`flex-basis ${parts[2]}`);
    return r({ grow: g, shrink: parts[1] != null ? parseFloat(parts[1]) : 1 });
  },
  "flex-grow": (v) => r({ grow: parseFloat(v) }),
  "flex-shrink": (v) => r({ shrink: parseFloat(v) }),
  "flex-basis": () => no("flex-basis is not supported"),
  order: () => no("order (reorder the children instead)"),
  gap: spacing("gap"),
  "column-gap": () => no("separate column and row gaps (use gap-*)"),
  "row-gap": () => no("separate column and row gaps (use gap-*)"),
  width: sizeProp("w"),
  height: sizeProp("h"),
  "min-width": sizeProp("min_w"),
  "max-width": sizeProp("max_w"),
  "min-height": sizeProp("min_h"),
  "max-height": sizeProp("max_h"),
  "inline-size": sizeProp("w"),
  "block-size": sizeProp("h"),
  "min-inline-size": sizeProp("min_w"), "max-inline-size": sizeProp("max_w"),
  "min-block-size": sizeProp("min_h"), "max-block-size": sizeProp("max_h"),
  "aspect-ratio": (v) => {
    const [a, b] = v.split("/").map((x) => parseFloat(x));
    return Number.isFinite(a) ? r({ aspect: round3(b ? a / b : a) }) : no(`aspect-ratio ${v}`);
  },
  padding: spacing("pt", "pr", "pb", "pl"),
  "padding-inline": spacing("pl", "pr"),
  "padding-block": spacing("pt", "pb"),
  "padding-top": spacing("pt"), "padding-right": spacing("pr"), "padding-bottom": spacing("pb"), "padding-left": spacing("pl"),
  "padding-inline-start": spacing("pl"), "padding-inline-end": spacing("pr"),
  "padding-block-start": spacing("pt"), "padding-block-end": spacing("pb"),
  margin: spacing("mt", "mr", "mb", "ml"),
  "margin-inline": spacing("ml", "mr"),
  "margin-block": spacing("mt", "mb"),
  "margin-top": spacing("mt"), "margin-right": spacing("mr"), "margin-bottom": spacing("mb"), "margin-left": spacing("ml"),
  "margin-inline-start": spacing("ml"), "margin-inline-end": spacing("mr"),
  "margin-block-start": spacing("mt"), "margin-block-end": spacing("mb"),
  position: (v) => ({ absolute: r({ __pos: "abs" }), relative: r({ __pos: "flow" }), static: r({ __pos: "flow" }) }[v.trim()] ?? no(`position ${v.trim()} (overlays are the core's overlay layer)`)),
  inset: inset("left", "top", "right", "bottom"),
  "inset-inline": inset("left", "right"),
  "inset-block": inset("top", "bottom"),
  top: inset("top"), left: inset("left"), right: inset("right"), bottom: inset("bottom"),
  "inset-block-start": inset("top"), "inset-block-end": inset("bottom"),
  // Inline-start and inline-end are left and right while the reading direction is left to right,
  // as padding-inline-start and margin-inline-start already are (D75; right to left is open, Q86).
  "inset-inline-start": inset("left"), "inset-inline-end": inset("right"),
  "z-index": () => no("z-index: elements paint in tree order"),
  overflow: (v) => (v.trim() === "hidden" || v.trim() === "clip" ? r({ clip: true }) : v.trim() === "visible" ? r({ clip: false }) : no("scrolling is the <scroll> element, not a class")),
  "overflow-x": () => no("clipping one axis only"),
  "overflow-y": () => no("clipping one axis only"),
  "background-color": color("fill"),
  "background-image": (v) => {
    if (v.trim() === "none") return r({ grad: { a: 180, s: [] } });
    const m = v.trim().match(/^linear-gradient\((.*)\)$/s);
    if (!m) return no(v.includes("radial") ? "radial gradients are not mapped yet" : "background images");
    const parts = splitTop(m[1]);
    let angle = 180, corner;
    if (/^(to |-?[\d.]|calc\()/.test(parts[0])) {
      let dir = parts.shift().replace(/ in [a-z-]+( (shorter|longer|increasing|decreasing) hue)?$/, "").trim();
      dir = DIR_ALIAS[dir] ?? dir;
      if (dir in DIR_ANGLE) { angle = DIR_ANGLE[dir]; corner = DIR_CORNER[dir]; }
      else {
        const t = evalNum(dir);
        if (!t || !(t.unit === "deg" || (t.unit === "" && t.n === 0))) return no(`gradient direction ${dir}`);
        angle = t.n;
      }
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
    return r({ grad: corner ? { a: angle, s: stops, c: corner } : { a: angle, s: stops } });
  },
  "border-radius": radius(["tl", "tr", "br", "bl"]),
  "border-top-left-radius": radius(["tl"]), "border-top-right-radius": radius(["tr"]),
  "border-bottom-right-radius": radius(["br"]), "border-bottom-left-radius": radius(["bl"]),
  "border-start-start-radius": () => no("logical corners follow the reading direction, which is not mapped (use rounded-tl-*)"),
  "border-start-end-radius": () => no("logical corners follow the reading direction, which is not mapped (use rounded-tr-*)"),
  "border-end-end-radius": () => no("logical corners follow the reading direction, which is not mapped (use rounded-br-*)"),
  "border-end-start-radius": () => no("logical corners follow the reading direction, which is not mapped (use rounded-bl-*)"),
  "border-width": borderWidth("t", "r", "b", "l"),
  "border-top-width": borderWidth("t"), "border-right-width": borderWidth("r"),
  "border-bottom-width": borderWidth("b"), "border-left-width": borderWidth("l"),
  "border-block-width": borderWidth("t", "b"), "border-inline-width": borderWidth("l", "r"),
  "border-inline-start-width": () => no("logical borders follow the reading direction, which is not mapped (use border-l-*)"),
  "border-inline-end-width": () => no("logical borders follow the reading direction, which is not mapped (use border-r-*)"),
  "border-block-start-width": borderWidth("t"), "border-block-end-width": borderWidth("b"),
  "border-style": (v) => ({ solid: r({ bstyle: "solid" }), dashed: r({ bstyle: "dashed" }), none: r({ __bw: { t: 0, r: 0, b: 0, l: 0 } }), hidden: r({ __bw: { t: 0, r: 0, b: 0, l: 0 } }) }[v.trim()] ?? no(`border-style ${v.trim()}`)),
  "border-top-style": () => IGNORE, "border-right-style": () => IGNORE, "border-bottom-style": () => IGNORE, "border-left-style": () => IGNORE,
  "border-block-style": () => IGNORE, "border-inline-style": () => IGNORE,
  "border-color": color("bc"),
  opacity: (v) => { const n = evalNum(v); return n ? r({ opacity: round3(n.unit === "%" ? n.n / 100 : n.n) }) : no(`opacity ${v}`); },
  // Tailwind composes one box-shadow from inset shadows, rings and shadows through variables.
  // The shadows become our list (inset ones first, as CSS paints them on top), the ring our
  // ring. Only what this variant group's own classes touch is emitted, so `focus-visible:ring-2`
  // does not repeat the base's shadows into the focus state.
  "box-shadow": (_v, vars) => {
    const out = {};
    const own = vars.__own ?? new Set();
    const sub = (k) => substitute(vars[k] ?? "0 0 #0000", vars);
    const insetRing = parseShadows(sub("--tw-inset-ring-shadow"));
    if (insetRing.no || insetRing.list.length) return no("inset rings");
    if (parseShadows(sub("--tw-ring-offset-shadow")).list?.length) return no("ring offsets");
    if (["--tw-shadow", "--tw-shadow-color", "--tw-shadow-alpha", "--tw-inset-shadow", "--tw-inset-shadow-color", "--tw-inset-shadow-alpha"].some((k) => own.has(k))) {
      const inner = parseShadows(sub("--tw-inset-shadow"));
      const outer = parseShadows(sub("--tw-shadow"));
      if (inner.no) return no(inner.no);
      if (outer.no) return no(outer.no);
      out.shadow = [...inner.list, ...outer.list];
    }
    if (own.has("--tw-ring-shadow") || own.has("--tw-ring-color")) {
      const ring = parseShadows(sub("--tw-ring-shadow"));
      if (ring.no) return no(ring.no);
      const rr = ring.list[0];
      // An inset ring is drawn inside the edge: offset by minus its width.
      if (rr) out.ring = [rr[3], rr[5] ? -rr[3] : 0, rr[4]];
    }
    return r(out);
  },
  filter: (v) => {
    const out = {};
    for (const p of splitSpace(v).filter(Boolean)) {
      const m = p.match(/^blur\((.*)\)$/);
      if (m) out.blur = px(m[1]) ?? 0;
      else if (p === "none") out.blur = 0;
      else return no(`filter ${p} (only blur is supported)`);
    }
    return r(out);
  },
  "backdrop-filter": (v) => {
    const out = {};
    for (const p of splitSpace(v).filter(Boolean)) {
      const m = p.match(/^blur\((.*)\)$/);
      const sat = p.match(/^saturate\((.*)\)$/);
      if (m) out.bblur = px(m[1]) ?? 0;
      else if (sat) {
        const t = sat[1].trim();
        const k = t.endsWith("%") ? Number(t.slice(0, -1)) / 100 : Number(t);
        if (!Number.isFinite(k)) return no(`backdrop-filter ${p}`);
        if (k !== 1) out.bsat = k;
      }
      else if (p === "none") out.bblur = 0;
      else return no(`backdrop-filter ${p} (only blur and saturate)`);
    }
    return r(out);
  },
  "-webkit-backdrop-filter": () => IGNORE,
  translate: (v) => {
    if (v.trim() === "none") return r({ off: [0, 0] });
    const [x, y = "0"] = splitSpace(v);
    const nx = px(x), ny = px(y);
    return nx != null && ny != null ? r({ off: [nx, ny] }) : no("translation by a share of the element's own size");
  },
  scale: (v) => {
    if (v.trim() === "none") return r({ scale: 1 });
    const [x, y = x] = splitSpace(v).map((t) => { const n = evalNum(t); return n ? (n.unit === "%" ? n.n / 100 : n.n) : NaN; });
    if (!Number.isFinite(x)) return no(`scale ${v}`);
    return x === y ? r({ scale: round3(x) }) : no("a scale that differs between the axes");
  },
  rotate: (v) => { if (v.trim() === "none") return r({ rot: 0 }); const n = evalNum(v); return n && (n.unit === "deg" || n.unit === "") ? r({ rot: n.n }) : no(`rotate ${v}`); },
  transform: (v) => (v.trim() === "none" || /var\(--tw-/.test(v) ? IGNORE : no("transform functions (use translate, scale, rotate)")),
  "transition-property": (v) => {
    const t = v.trim();
    if (t === "none") return r({ __none: true });
    // `transition` (colours, opacity, shadows, transforms ...) and `transition-all`.
    if (t === "all" || (t.startsWith("color, background-color, border-color") && t.includes("opacity") && t.includes("transform"))) return IGNORE;
    return no(`a transition of chosen properties (${t.slice(0, 40)}): every change animates here; use transition or transition-all`);
  },
  "transition-duration": (v) => { const n = evalNum(v); return n && n.unit === "s" ? r({ __dur: n.n }) : no(`duration ${v}`); },
  "transition-timing-function": (v) => r({ __ease: v.trim() }),
  "transition-delay": () => no("transition delays"),
  "transition-behavior": () => IGNORE,
  animation: (v) => {
    const name = splitSpace(v)[0];
    if (name === "none") return IGNORE;
    if (name === "spin") return r({ loop: { k: "spin", p: evalNum(splitSpace(v)[1] ?? "1s")?.n ?? 1 } });
    if (["pulse", "ping", "bounce"].includes(name)) return no(`Tailwind's ${name} keyframes are not drawn as written; use loop-${name}, our loop`);
    return no(`keyframe animation ${name}`);
  },
  "font-size": (v) => (px(v) != null ? r({ size: px(v) }) : no(`font-size ${v}`)),
  "line-height": (v) => {
    const n = evalNum(v);
    if (!n) return no(`line-height ${v.trim()}`);
    return n.unit === "px" ? r({ lh: n.n }) : n.unit === "" ? r({ lhr: n.n }) : no(`line-height ${v}`);
  },
  "font-weight": (v) => { const n = parseFloat(v); return Number.isFinite(n) ? r({ weight: n }) : no(`font-weight ${v}`); },
  "letter-spacing": (v) => { const n = evalNum(v); return n ? r({ tracking: round3(n.unit === "em" ? n.n : n.n / 16) }) : no(`letter-spacing ${v}`); },
  "font-style": (v) => r({ italic: v.trim() === "italic" }),
  "font-family": (v) => (/mono/i.test(v) ? r({ mono: true }) : /sans/i.test(v) ? r({ mono: false }) : no("font families other than sans and mono")),
  "font-feature-settings": (v) => {
    const t = v.trim();
    if (t === "normal") return r({ liga: true });
    if (/"liga"\s+0/.test(t) && /"calt"\s+0/.test(t) && splitTop(t).length === 2) return r({ liga: false });
    return no(`font features ${t}`);
  },
  "font-variation-settings": (v) => (v.trim() === "normal" ? IGNORE : no(`font variations ${v.trim()}`)),
  "text-align": (v) => { const m = { left: "start", start: "start", center: "center", right: "end", end: "end" }[v.trim()]; return m ? r({ align: m }) : no(`text-align ${v.trim()}`); },
  color: color("color"),
  "caret-color": color("caret"),
  "text-overflow": (v) => (v.trim() === "ellipsis" ? r({ truncate: true }) : v.trim() === "clip" ? r({ truncate: false }) : no(`text-overflow ${v.trim()}`)),
  "white-space": (v) => (v.trim() === "nowrap" ? IGNORE : v.trim() === "normal" ? r({ wrap_text: true }) : no(`white-space ${v.trim()}`)),
  "overflow-wrap": () => no("breaking inside words is not mapped"),
  "word-break": () => no("breaking inside words is not mapped"),
  "-webkit-line-clamp": (v) => r({ lines: v.trim() === "unset" ? 0 : parseInt(v) }),
  "line-clamp": (v) => r({ lines: v.trim() === "unset" ? 0 : parseInt(v) }),
  "-webkit-box-orient": () => IGNORE,
  // An underline in the text's colour; the other lines are not drawn.
  "text-decoration-line": (v) => (v.trim() === "underline" ? r({ ul: true }) : v.trim() === "none" ? r({ ul: false }) : no("overline and strike-through")),
  "text-transform": () => no("text-transform (transform the string in code)"),
  // Digits of equal width (tabular-nums) or the font's own (proportional-nums, normal-nums);
  // the other numeric variants are not drawn.
  "font-variant-numeric": (v) => {
    const t = v.trim().split(/\s+/).filter(Boolean);
    if (t.length === 1 && t[0] === "tabular-nums") return r({ tabular: true });
    if (t.length === 1 && (t[0] === "proportional-nums" || t[0] === "normal")) return r({ tabular: false });
    return no(`numeric font variants (${t.join(" ")})`);
  },
  "-webkit-font-smoothing": () => IGNORE, "-moz-osx-font-smoothing": () => IGNORE,
  cursor: (v) => (v.trim() === "default" ? IGNORE : no("the cursor follows the element's role (only cursor-default is accepted)")),
  "user-select": (v) => r({ select: v.trim() !== "none" }),
  "-webkit-user-select": (v) => r({ select: v.trim() !== "none" }),
  "pointer-events": () => no("pointer-events"),
  visibility: (v) => (v.trim() === "visible" ? IGNORE : no("invisible but still laid out (use opacity-0, or render nothing)")),
  "box-sizing": () => IGNORE,
  // `outline-none`: no focus ring of the element's own (core style.rs, `ring_off`).
  "outline-style": (v) => (v.trim() === "none" ? r({ ring_off: true }) : no("outlines (use ring-*)")),
  outline: () => no("outlines (use ring-*)"), "outline-offset": () => no("outlines (use ring-*)"), "outline-width": () => no("outlines (use ring-*)"), "outline-color": () => no("outlines (use ring-*)"),
  "will-change": () => no("will-change has no meaning here"), isolation: () => IGNORE, "content-visibility": () => no("content-visibility"), appearance: () => IGNORE,
  "object-fit": () => no("no image element yet"), "object-position": () => no("no image element yet"),
  fill: () => no("SVG fill"), stroke: () => no("SVG stroke"), "stroke-width": () => no("SVG stroke"),
  // Our own utilities (utilities.css): what Tailwind lacks.
  "--ui-spring": (v) => { const [d, b] = splitSpace(v).map(parseFloat); return r({ motion: { d, b } }); },
  "--ui-enter": (v) => r({ enter: v.trim() }),
  "--ui-exit": (v) => r({ exit: v.trim() }),
  "--ui-loop": (v) => {
    const [k, p = "3", tx = "0.5", ty = "0"] = splitSpace(v);
    return r({ loop: k === "slide" ? { k, p: parseFloat(p), to: [parseFloat(tx), parseFloat(ty)] } : { k, p: parseFloat(p) } });
  },
  "--ui-group": () => r({ group: true }),
  "--ui-corner": (v) => r({ curve: v.trim() }),
  "--ui-bar-top": spacing("bar_top"), "--ui-bar-bottom": spacing("bar_bottom"),
  "--ui-bar-start": spacing("bar_start"), "--ui-bar-end": spacing("bar_end"),
  "--ui-bar-edge": spacing("bar_edge"),
  "--ui-bounce": (v) => {
    const a = v.trim();
    return r(a === "x" ? { bounce_x: true } : a === "y" ? { bounce_y: true } : { bounce_x: true, bounce_y: true });
  },
  "--ui-bar-corners": (v) => r({ bar_corners: v.trim() !== "none" }),
  // The edge fade of a scrolling element (utilities.css, scroll-fade-*).
  "--ui-fade": (v) => r({ fade: v.trim() !== "none" }),
  "--ui-fade-s": spacing("fade_s"), "--ui-fade-e": spacing("fade_e"),
  "--ui-fade-min-s": spacing("fade_min_s"), "--ui-fade-min-e": spacing("fade_min_e"),
  "--ui-fade-reveal-s": spacing("fade_reveal_s"), "--ui-fade-reveal-e": spacing("fade_reveal_e"),
  "--ui-fade-inset-s": spacing("fade_inset_s"), "--ui-fade-inset-e": spacing("fade_inset_e"),
  "--ui-fade-share": (v) => {
    const n = evalNum(v);
    return n && n.unit === "%" && n.n >= 0 && n.n <= 100 ? r({ fade_share: n.n / 100 }) : no(`fade share ${v.trim()} (a percentage)`);
  },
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
  for (const line of splitTop(body.replace(/@(supports|media)[^;{]*;?/g, ""), ";")) {
    const i = line.indexOf(":");
    if (i < 0) continue;
    decls.push([line.slice(0, i).trim(), line.slice(i + 1).trim()]);
  }
  return { selector, decls };
}

/** Our own stylesheets, by the names an app's CSS imports them with. */
export function ownStylesheet(id) {
  if (id === "@rouge-kit/style/utilities.css") return join(OWN_DIR, "..", "utilities.css");
  if (id === "@rouge-kit/style/theme.css") return THEME_FILE;
  return null;
}

export async function createResolver({ cssFile, css } = {}) {
  const twDir = dirname(require.resolve("tailwindcss/package.json"));
  const input = css ?? (cssFile ? readFileSync(cssFile, "utf8") : DEFAULT_CSS);
  const base = cssFile ? dirname(resolvePath(cssFile)) : process.cwd();
  // Tokens that are not colours and still differ in dark: custom properties in a
  // `@media (prefers-color-scheme: dark)` block (the theme's disabled fade).
  const darkVars = new Map();
  const readDark = (text) => {
    for (const m of text.matchAll(/@media\s*\(\s*prefers-color-scheme:\s*dark\s*\)\s*\{/g)) {
      let d = 1, j = m.index + m[0].length;
      for (; j < text.length && d > 0; j++) { if (text[j] === "{") d++; else if (text[j] === "}") d--; }
      const body = text.slice(m.index + m[0].length, j).replace(/\/\*[\s\S]*?\*\//g, "");
      for (const v of body.matchAll(/(--[\w-]+)\s*:\s*([^;}]+)/g)) darkVars.set(v[1], v[2].trim());
    }
  };
  readDark(input);
  // Every stylesheet read, for a host that compiles again when one of them is saved (plugins.mjs).
  const files = new Set(cssFile ? [resolvePath(cssFile)] : []);
  const ds = await __unstable__loadDesignSystem(input, {
    base,
    async loadStylesheet(id, from) {
      let file = ownStylesheet(id);
      if (!file && (id === "tailwindcss" || id.startsWith("tailwindcss/"))) file = join(twDir, (id === "tailwindcss" ? "index" : id.slice(12)) + ".css");
      file ??= resolvePath(from, id);
      const content = readFileSync(file, "utf8");
      files.add(resolvePath(file));
      readDark(content);
      return { path: file, base: dirname(file), content };
    },
  });
  const cache = new Map();
  const themeVar = (name) => ds.theme.get([name]) ?? null;

  /** Declarations of one bare utility (no variants), or an error. */
  function utilityDecls(utility) {
    if (cache.has(utility)) return cache.get(utility);
    const [css] = ds.candidatesToCss([utility]);
    let out;
    // `group` and `peer` are markers with no CSS of their own.
    if (utility === "group" || utility.startsWith("group/")) out = { decls: [["--ui-group", "1"]] };
    else if (utility === "peer" || utility.startsWith("peer/")) out = { unsupported: "peer markers are not mapped; a neighbour's press is adjacent-active:", decls: [] };
    else if (!css) out = { error: "Tailwind does not know this class" };
    else {
      const rule = parseRule(css);
      const sel = rule?.selector ?? "";
      if (!rule) out = { error: "no rule" };
      else if (sel.startsWith("@")) out = { unsupported: `${sel.split(/\s/)[0]} rules are not mapped`, decls: [] };
      else if (/[>~+ ]/.test(sel.replace(/\\./g, "")) || sel.includes(":where") || sel.includes(":is(")) out = { unsupported: "it styles children or siblings (a CSS selector with no equivalent here)", decls: [] };
      else if (sel.includes("::")) out = { unsupported: "pseudo-elements (::before, ::placeholder ...)", decls: [] };
      else {
        const decls = rule.decls;
        // A font family's feature settings from the theme (Tailwind's `--font-mono--font-feature-settings`),
        // which Tailwind's own utility does not emit: our mono face is drawn without ligatures.
        const fam = utility.match(/^font-([a-z0-9-]+)$/)?.[1];
        if (fam && decls.some(([p]) => p === "font-family")) {
          const fs = themeVar(`--font-${fam}--font-feature-settings`);
          decls.push(["font-feature-settings", fs ?? "normal"]);
        }
        out = { decls };
      }
    }
    cache.set(utility, out);
    return out;
  }

  /**
   * Resolves a list of classes into one style object. Cross-class variables (gradient stops,
   * ring and shadow colours, border style) are combined per variant group, as in CSS.
   * Returns { style, issues: [{cls, level: "error", message}] }.
   */
  function resolveClasses(classes) {
    const issues = [];
    const err = (cls, message) => issues.push({ cls, level: "error", message });
    const groups = new Map(); // variant path -> [{cls, decls}]
    for (const raw of classes) {
      const cls = raw.replace(/^!|!$/g, "");
      if (!cls) continue;
      const { variants, utility } = splitVariants(cls);
      const path = [];
      let ok = true;
      for (const v of variants) {
        const p = VARIANTS[v];
        if (!p) { err(cls, `variant "${v}:" is not supported: ${variantError(v)}`); ok = false; break; }
        if (path.includes(p)) { err(cls, `variant "${v}:" is repeated`); ok = false; break; }
        path.push(p);
      }
      if (!ok) continue;
      if (variants.length && !ds.candidatesToCss([cls])[0]) { err(cls, "Tailwind does not know this class"); continue; }
      const d = utilityDecls(utility);
      if (d.error) { err(cls, d.error); continue; }
      if (d.unsupported) { err(cls, `not supported: ${d.unsupported}`); continue; }
      if (path.some((p) => RANK[p] === 4) && path[path.length - 1] !== "placeholder" && path[path.length - 1] !== "selection") { err(cls, "placeholder: and selection: must be the last variant"); continue; }
      if (path.filter((p) => RANK[p] >= 3).length > 1) { err(cls, `two states at once (${path.filter((p) => RANK[p] >= 3).join(", ")})`); continue; }
      const states = path.filter((p) => RANK[p] === 3);
      if (states.length > 1) { err(cls, `two interaction states at once (${states.join(", ")})`); continue; }
      path.sort((a, b) => RANK[a] - RANK[b]);
      const key = path.join(".");
      if (!groups.has(key)) groups.set(key, []);
      groups.get(key).push({ cls, decls: d.decls });
      // An opacity token with a dark value: the same class under `dark:` with that value, first in
      // its group so a `dark:` class the author wrote still wins.
      const dv = !path.includes("dark") && utility.startsWith("opacity-") ? darkVars.get(`--${utility}`) : undefined;
      if (dv != null) {
        const dkey = ["dark", ...path].join(".");
        if (!groups.has(dkey)) groups.set(dkey, []);
        groups.get(dkey).unshift({ cls, decls: [["opacity", dv]] });
      }
    }
    const style = {};
    const baseVars = { __theme: themeVar };
    const basePlace = { pos: null, ins: {} };
    for (const [key, items] of [...groups].sort((a, b) => a[0].split(".").length - b[0].split(".").length || (a[0] === "" ? -1 : 0))) {
      const vars = { ...baseVars };
      const own = new Set();
      for (const it of items) for (const [p, v] of it.decls) if (p.startsWith("--tw-")) { vars[p] = v; own.add(p); }
      if (key === "") Object.assign(baseVars, vars);
      vars.__own = own;
      const part = {};
      let dur = null, ease = null, none = false, pos = null, ins = {}, bw = null, insetCls = null;
      for (const it of items) {
        for (const [prop, rawV] of it.decls) {
          if (prop.startsWith("--tw-")) continue;
          // `border` writes the border style through a variable whose default is solid: only an
          // explicit border-solid, border-dashed ... sets it.
          if (/^border(-[a-z]+)?-style$/.test(prop) && rawV.includes("var(--tw-border-style)") && !own.has("--tw-border-style")) continue;
          const val = substitute(rawV, vars);
          const map = PROPS[prop];
          if (!map) { err(it.cls, `CSS property "${prop}" has no equivalent in our style properties`); continue; }
          const res = map(val, vars);
          if (res.no) { err(it.cls, `not supported: ${res.no}`); continue; }
          for (const [k, v] of Object.entries(res.ok)) {
            if (k === "__dur") dur = v;
            else if (k === "__ease") ease = { v, cls: it.cls };
            else if (k === "__none") none = true;
            else if (k === "__pos") pos = v;
            else if (k === "__inset") { ins = { ...ins, ...v }; insetCls ??= it.cls; }
            else if (k === "__bw") bw = { ...(bw ?? {}), ...v };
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
      if (bw) {
        const w = ["t", "r", "b", "l"].map((s) => bw[s] ?? 0);
        if (w.every((x) => x === w[0])) part.bw = w[0];
        else part.bws = w;
      }
      if (none) part.motion = { d: 0, b: 0 };
      else if (ease && timedEase(ease.v)) {
        // A curve that leaves 0..1 (an overshoot) plays exactly, on its duration (timedEase).
        part.motion = { d: dur ?? 0.15, e: timedEase(ease.v) };
      } else if (dur != null || ease != null) {
        // Tailwind's settling curves become springs of the same duration (springForEase above).
        const sp = ease ? springForEase(ease.v) : { bounce: 0 };
        // Name the class that chose the curve (ease-in), not the one that applies it (transition).
        const easeCls = items.find((i) => i.decls.some(([p]) => p === "--tw-ease"))?.cls ?? ease?.cls;
        // A curve no spring draws (ease-in, linear) is drawn exactly on an entrance or an exit,
        // which are tweens: on an element with enter-* or exit-*, it times those alone.
        const bez = sp.no && (part.enter || part.exit) ? bezierForEase(ease.v) : null;
        if (bez) part.presence = { d: dur ?? 0.15, e: bez };
        else if (sp.no) err(easeCls, `not supported: ${sp.no}${part.enter || part.exit ? "" : " (on an element with enter-* or exit-* classes it times the entrance and exit, which it draws exactly)"}`);
        else part.motion = { d: dur ?? 0.15, b: sp.bounce };
      }
      if (pos === "abs") {
        // Free edges are null: the element keeps its place in the flow on that axis.
        const e = (s) => (ins[s] == null || ins[s] === "auto" ? null : ins[s]);
        const [l, t, rr, b] = ["left", "top", "right", "bottom"].map(e);
        part.abs = rr == null && b == null ? [l, t] : [l, t, rr, b];
      } else if (pos === "flow") {
        part.abs = false;
        if (Object.keys(ins).length) err(insetCls, "insets on an element in the flow do nothing");
      } else if (Object.keys(ins).length && basePlace.pos === "abs" && key !== "") {
        // `md:left-4` on an element the base classes place: the base's edges, this one changed.
        const all = { ...basePlace.ins, ...ins };
        const e = (s) => (all[s] == null || all[s] === "auto" ? null : all[s]);
        const [l, t, rr, b] = ["left", "top", "right", "bottom"].map(e);
        part.abs = rr == null && b == null ? [l, t] : [l, t, rr, b];
      } else if (Object.keys(ins).length) err(insetCls, "insets without `absolute` do nothing");
      if (key === "") Object.assign(basePlace, { pos, ins });
      // Place the part at its path, checking what interaction states can carry.
      const path = key ? key.split(".") : [];
      const state = path.find((p) => STATE_PROPS[p]);
      if (state) {
        for (const k of Object.keys(part)) {
          if (!STATE_PROPS[state].has(k)) {
            err(items[0].cls, `"${k}" cannot change on ${state} (${state} states are painted without a rebuild; supported: ${[...STATE_PROPS[state]].join(", ")})`);
            delete part[k];
          }
        }
      }
      // A text field's pseudo-elements: their one property moves onto the field (placeholder
      // colour, selection colour), in the state or appearance part it was written under.
      const pseudo = path.length && PSEUDO[path[path.length - 1]];
      if (pseudo) {
        const [from, to] = pseudo;
        for (const k of Object.keys(part)) {
          if (k === from) { part[to] = part[from]; delete part[from]; }
          else { err(items[0].cls, `"${k}" cannot be set on ${path[path.length - 1]}: (only ${from === "fill" ? "a background colour" : "a text colour"})`); delete part[k]; }
        }
        path.pop();
      }
      let target = style;
      for (const p of path) target = target[p] ??= {};
      Object.assign(target, part);
    }
    return { style, issues };
  }

  return { resolveClasses, designSystem: ds, utilityDecls, themeVar, files };
}
