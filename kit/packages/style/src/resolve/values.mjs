// CSS values as Tailwind's engine writes them: variables substituted, lists split, lengths and
// numbers evaluated, colours parsed, timing functions as springs or curves (resolve.mjs).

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
const CHOSEN = "--chosen-";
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
  // The accent a person chose, which only the core knows: the name stays beside our own color.
  if (name.startsWith(CHOSEN) && fallback) return substitute(`${v.slice(0, i)}chosen(${name.slice(CHOSEN.length)}, ${fallback})${v.slice(j + 1)}`, vars, depth + 1);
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
export function splitSpace(s) {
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

/** Returns [r,g,b,a] (sRGB 0..1), {l, d} for light-dark(), "current", or null. A pair that follows
 *  the accent a person chose has `a`, the token whose place it takes (design/accent.md). */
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
  if (name === "chosen") {
    const [token, own] = splitTop(body);
    const c = parseColorRaw(own);
    if (!c || typeof c === "string") return null;
    return Array.isArray(c) ? { l: c, d: c, a: token } : { ...c, a: token };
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
    if (Array.isArray(other) && other[3] === 0) return c.l ? { ...c, l: scale(c.l), d: scale(c.d) } : scale(c);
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
  return { ...c, l: toHex(c.l), d: toHex(c.d) };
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
