// CSS declarations to our style properties: the table (PROPS) and the helpers its rows use, the
// gradients and shadows, and the families each CSS property belongs to (resolve.mjs).

import { evalLinear, evalNum, parseColor, round3, splitSpace, splitTop, substitute } from "./values.mjs";

const r = (o) => ({ ok: o });
const no = (why) => ({ no: why });
/** An appearance or an exit by name; with a number (enter-scale-94), a size in percent. */
const presence = (key, v) => {
  const [name, size] = splitSpace(v);
  if (size === undefined) return r({ [key]: name });
  return size >= 50 && size <= 110 ? r({ [key]: `${name}-${size}` }) : no(`a size of ${size} percent (50 to 110)`);
};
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

/** The pointer shapes `cursor-*` names: the core's `Cursor` (crates/core/src/surface.rs), by CSS's names. */
const CURSORS = ["default", "none", "context-menu", "help", "pointer", "progress", "wait", "cell", "crosshair", "text", "vertical-text", "alias", "copy", "move", "not-allowed", "grab", "grabbing", "col-resize", "row-resize", "ew-resize", "ns-resize", "nesw-resize", "nwse-resize", "zoom-in", "zoom-out"];
export const NO_CURSOR = `no pointer shape of this name; the kinds are ${CURSORS.join(", ")}`;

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
    if (t === "auto") return r({ grow: 1, shrink: 1, basisAuto: true });
    if (t === "initial") return r({ grow: 0, shrink: 1 });
    const parts = splitSpace(t);
    const g = parseFloat(parts[0]);
    if (!Number.isFinite(g)) return no(`flex ${t}`);
    // `flex: 0 auto` is grow and basis; `flex: 1 1 0%` grow, shrink and basis.
    if (parts.length === 2 && !Number.isFinite(Number(parts[1]))) parts.splice(1, 0, "1");
    if (parts[2] && parts[2] !== "0%" && parts[2] !== "0" && parts[2] !== "auto") return no(`flex-basis ${parts[2]}`);
    // The basis is said where something grows: `flex-auto` from the content, a number from nothing.
    const basis = parts[2] !== "auto" ? { basisAuto: false } : g > 0 ? { basisAuto: true } : {};
    return r({ grow: g, shrink: parts[1] != null ? parseFloat(parts[1]) : 1, ...basis });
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
  // Start and end are left and right here: the renderer swaps a right-to-left element's sides and
  // corners, as it does its padding (padding-inline-start above; D75).
  "border-start-start-radius": radius(["tl"]), "border-start-end-radius": radius(["tr"]),
  "border-end-end-radius": radius(["br"]), "border-end-start-radius": radius(["bl"]),
  "border-width": borderWidth("t", "r", "b", "l"),
  "border-top-width": borderWidth("t"), "border-right-width": borderWidth("r"),
  "border-bottom-width": borderWidth("b"), "border-left-width": borderWidth("l"),
  "border-block-width": borderWidth("t", "b"), "border-inline-width": borderWidth("l", "r"),
  "border-inline-start-width": borderWidth("l"), "border-inline-end-width": borderWidth("r"),
  "border-block-start-width": borderWidth("t"), "border-block-end-width": borderWidth("b"),
  "border-style": (v) => ({ solid: r({ bstyle: "solid" }), dashed: r({ bstyle: "dashed" }), none: r({ __bw: { t: 0, r: 0, b: 0, l: 0 } }), hidden: r({ __bw: { t: 0, r: 0, b: 0, l: 0 } }) }[v.trim()] ?? no(`border-style ${v.trim()}`)),
  "border-top-style": () => IGNORE, "border-right-style": () => IGNORE, "border-bottom-style": () => IGNORE, "border-left-style": () => IGNORE,
  "border-block-style": () => IGNORE, "border-inline-style": () => IGNORE,
  "border-inline-start-style": () => IGNORE, "border-inline-end-style": () => IGNORE,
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
      // An inset ring is drawn inside the edge: offset by minus its width. `ring-0` is a ring of
      // no width, which takes away the one under it.
      if (rr) out.ring = [rr[3], rr[5] ? -rr[3] : 0, rr[4]];
      else if (vars["--tw-ring-shadow"]) out.ring = [0, 0, "#00000000"];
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
  "transition-delay": () => no("transition delays (an entrance can wait: enter-delay-40)"),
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
  "text-wrap": (v) => { const m = { wrap: "auto", balance: "balance", pretty: "pretty" }[v.trim()]; return m ? r({ wrap_style: m }) : no(`text-wrap ${v.trim()}`); },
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
  cursor: (v) => (CURSORS.includes(v.trim()) ? r({ cursor: v.trim() }) : no(NO_CURSOR)),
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
  "--ui-spring": (v) => {
    const [d, b, purpose] = splitSpace(v);
    const motion = { d: parseFloat(d), b: parseFloat(b) };
    return r({ motion: purpose === "travel" ? { ...motion, travel: true } : motion });
  },
  "--ui-enter": (v) => presence("enter", v),
  // A time of no less than nothing (enter-delay-40, enter-delay-[40ms]), in seconds.
  "--ui-enter-delay": (v) => {
    const t = evalNum(v);
    return t && (t.unit === "s" || t.n === 0) && t.n >= 0 ? r({ enter_delay: t.n }) : no(`an entrance's delay of ${v.trim()} (milliseconds, enter-delay-40, or a time, enter-delay-[40ms])`);
  },
  "--ui-exit": (v) => presence("exit", v),
  "--ui-exit-delay": (v) => {
    const t = evalNum(v);
    return t && (t.unit === "s" || t.n === 0) && t.n >= 0 ? r({ exit_delay: t.n }) : no(`an exit's delay of ${v.trim()} (milliseconds, exit-delay-40, or a time, exit-delay-[40ms])`);
  },
  "--ui-child-exit": (v) => r({ child_exit: v.trim() }),
  "--ui-blur-fade": (v) => { const a = v.trim(); return r({ blur_fade: a === "auto" || a === "none" || a === "text" ? a : parseFloat(a) }); },
  "--ui-blur-trail": (v) => r({ blur_trail: parseFloat(v) }),
  "--ui-loop": (v) => {
    const [k, p = "3", tx = "0.5", ty = "0"] = splitSpace(v);
    return r({ loop: k === "slide" ? { k, p: parseFloat(p), to: [parseFloat(tx), parseFloat(ty)] } : { k, p: parseFloat(p) } });
  },
  "--ui-group": () => r({ group: true }),
  "--ui-corner": (v) => r({ curve: v.trim() }),
  // A pill's longer, smoother end (corner-smoothing-*, a theme value).
  "--ui-corner-smoothing": (v) => {
    const s = parseFloat(v);
    return Number.isFinite(s) && s >= 0 ? r({ cornerSmoothing: s }) : no(`corner smoothing ${v.trim()} (a theme value, corner-smoothing-bar-pill)`);
  },
  "--ui-bar-top": spacing("bar_top"), "--ui-bar-bottom": spacing("bar_bottom"),
  "--ui-bar-start": spacing("bar_start"), "--ui-bar-end": spacing("bar_end"),
  "--ui-bar-edge": spacing("bar_edge"),
  "--ui-bounce": (v) => {
    const a = v.trim();
    return r(a === "x" ? { bounce_x: true } : a === "y" ? { bounce_y: true } : { bounce_x: true, bounce_y: true });
  },
  "--ui-bar-corners": (v) => r({ bar_corners: v.trim() !== "none" }),
  // The edge fade of any element (utilities.css, edge-fade-*).
  "--ui-edge-fade": (v) => r({ edge_fade: v.trim() !== "none" }),
  "--ui-edge-fade-s": spacing("edge_fade_s"), "--ui-edge-fade-e": spacing("edge_fade_e"), "--ui-edge-fade-t": spacing("edge_fade_t"), "--ui-edge-fade-b": spacing("edge_fade_b"),
  "--ui-edge-fade-inset-s": spacing("edge_fade_inset_s"), "--ui-edge-fade-inset-e": spacing("edge_fade_inset_e"), "--ui-edge-fade-inset-t": spacing("edge_fade_inset_t"), "--ui-edge-fade-inset-b": spacing("edge_fade_inset_b"),
  "--ui-edge-fade-band-s": spacing("edge_fade_band_s"), "--ui-edge-fade-band-e": spacing("edge_fade_band_e"), "--ui-edge-fade-band-t": spacing("edge_fade_band_t"), "--ui-edge-fade-band-b": spacing("edge_fade_band_b"),
  "--ui-edge-fade-band-from-s": (v) => r({ edge_fade_band_from_s: v.trim() }), "--ui-edge-fade-band-from-e": (v) => r({ edge_fade_band_from_e: v.trim() }), "--ui-edge-fade-band-from-t": (v) => r({ edge_fade_band_from_t: v.trim() }), "--ui-edge-fade-band-from-b": (v) => r({ edge_fade_band_from_b: v.trim() }),
  // A text cut to one line that fades at its end, or whose middle is left out (utilities.css,
  // truncate-fade and truncate-middle).
  "--ui-truncate": (v) => (v.trim() === "fade" || v.trim() === "middle" ? r({ truncate: v.trim() }) : no(`truncate ${v.trim()}`)),
  "--ui-truncate-fade": spacing("truncate_fade"),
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

/**
 * The properties several classes make together, through CSS variables: a ring's width and its
 * color, a shadow and its color, a gradient's direction, colors and positions, an offset's two
 * axes. For each, the CSS property, the variables it reads and the style properties it becomes.
 */
export const COMPOSED = [
  { prop: "box-shadow", vars: /^--tw-(inset-)?(ring|shadow)/, keys: ["ring", "shadow"] },
  { prop: "background-image", vars: /^--tw-gradient/, keys: ["grad"] },
  { prop: "translate", vars: /^--tw-translate/, keys: ["off"] },
];

/** The style properties whose value is put together from parts, which several classes may give, with
 *  what each is called in a message. */
export const PARTED = { motion: "a transition's time and curve", presence: "an entrance's time and curve", abs: "a position's edges",
  bw: "a border's widths", bws: "a border's widths", radius: "the corners", corners: "the corners", shadow: "a shadow and its color",
  ring: "a ring and its color", grad: "a gradient", off: "an offset", lh: "a line height", lhr: "a line height" };
/** What is said of two classes whose parts of one value are in two variants that can both be on. */
export const LOST = (a, b, prop) => `"${a}" and "${b}" are in two variants that can both be on, and each gives a part of one value (${PARTED[prop]}), of which only one is drawn: write both in one variant`;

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
