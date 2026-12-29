// Generates src/cursorSet.ts, the drawings of our cursor set for the painter (T312, D83), from the
// set's sources in kit/design/cursors/ours: the hand-drawn SVGs in drawn/ and the generated ones
// in generated/<name>/. Each becomes its box, its hot spot (the SVG's data-hot, or the
// metadata.json beside it) and its layers back to front: path data in the SVG's own units, filled
// or stroked, in one ink. Groups, <use> and rotations are applied here, so a layer is plain path
// data that an <icon> draws.
//
//   node scripts/cursors.mjs            writes src/cursorSet.ts
//   node scripts/cursors.mjs --check    exits 1 when src/cursorSet.ts is not what it would write
//
// The SVG files are the source of truth; src/cursorSet.ts is derived.
import { existsSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const SET = join(here, "..", "..", "..", "..", "kit", "design", "cursors", "ours");
const OUT = join(here, "..", "src", "cursorSet.ts");

// The inks the set uses, by the colour its SVGs write.
const INKS = {
  "#fff": "white", "#ffffff": "white",
  "#000": "black", "#000000": "black",
  "#828282": "gray",
  "#ff453a": "red",
  "url(#accent)": "accent",
};

const f = (n) => String(Math.round(n * 1000) / 1000 || 0);
const attrs = (tag) => Object.fromEntries([...tag.matchAll(/([a-zA-Z][a-zA-Z0-9-:]*)="([^"]*)"/g)].map((m) => [m[1], m[2]]));

/** The SVG as a tree of {name, a, children}. */
function tree(svg) {
  const root = { name: "#root", a: {}, children: [] };
  const stack = [root];
  for (const m of svg.replace(/<!--[\s\S]*?-->/g, "").matchAll(/<(\/?)([a-zA-Z]+)([^>]*?)(\/?)>/g)) {
    const [, close, name, rest, self] = m;
    if (close) { stack.pop(); continue; }
    const node = { name, a: attrs(rest), children: [] };
    stack[stack.length - 1].children.push(node);
    if (!self) stack.push(node);
  }
  return root.children[0];
}

// ------------------------------------------------------------------ transforms

const IDENTITY = [1, 0, 0, 1, 0, 0];
const times = (m, n) => [
  m[0] * n[0] + m[2] * n[1], m[1] * n[0] + m[3] * n[1],
  m[0] * n[2] + m[2] * n[3], m[1] * n[2] + m[3] * n[3],
  m[0] * n[4] + m[2] * n[5] + m[4], m[1] * n[4] + m[3] * n[5] + m[5],
];
const apply = (m, x, y) => [m[0] * x + m[2] * y + m[4], m[1] * x + m[3] * y + m[5]];

/** A transform attribute: only rotate(a [cx cy]) and translate(x [y]), which the set uses. */
function transform(t, file) {
  let m = IDENTITY;
  for (const [, op, args] of (t ?? "").matchAll(/(\w+)\(([^)]*)\)/g)) {
    const v = args.trim().split(/[\s,]+/).map(Number);
    if (op === "translate") m = times(m, [1, 0, 0, 1, v[0], v[1] ?? 0]);
    else if (op === "rotate") {
      const r = (v[0] * Math.PI) / 180, c = Math.cos(r), s = Math.sin(r), [cx, cy] = [v[1] ?? 0, v[2] ?? 0];
      m = times(m, [1, 0, 0, 1, cx, cy]);
      m = times(m, [c, s, -s, c, 0, 0]);
      m = times(m, [1, 0, 0, 1, -cx, -cy]);
    } else throw new Error(`${file}: the transform ${op}() is not read`);
  }
  return m;
}

// ------------------------------------------------------------------ path data

const ARGS = { M: 2, L: 2, H: 1, V: 1, C: 6, Q: 4, A: 7, Z: 0 };

/** Path data with every command absolute, H and V as L, moved by the matrix `m` (a rotation and a
 *  move: an arc keeps its radii and turns its axis with it). */
function moved(d, m, file) {
  const angle = (Math.atan2(m[1], m[0]) * 180) / Math.PI;
  if (Math.abs(m[0] * m[3] - m[1] * m[2] - 1) > 1e-9) throw new Error(`${file}: only rotations and moves are read`);
  const tokens = [...d.matchAll(/[a-zA-Z]|-?(?:\d+\.?\d*|\.\d+)(?:[eE][-+]?\d+)?/g)].map((t) => t[0]);
  const out = [];
  let i = 0, cmd = null, x = 0, y = 0, sx = 0, sy = 0;
  const pt = (px, py) => apply(m, px, py).map(f).join(" ");
  while (i < tokens.length) {
    if (/[a-zA-Z]/.test(tokens[i])) cmd = tokens[i++];
    else if (!cmd) throw new Error(`${file}: path data starts with a number`);
    const up = cmd.toUpperCase(), rel = cmd !== up, n = ARGS[up];
    if (n === undefined) throw new Error(`${file}: the path command ${cmd} is not read`);
    const v = tokens.slice(i, i + n).map(Number);
    i += n;
    const ox = rel ? x : 0, oy = rel ? y : 0;
    switch (up) {
      case "M": x = v[0] + ox; y = v[1] + oy; sx = x; sy = y; out.push(`M${pt(x, y)}`); cmd = rel ? "l" : "L"; break;
      case "L": x = v[0] + ox; y = v[1] + oy; out.push(`L${pt(x, y)}`); break;
      case "H": x = v[0] + ox; out.push(`L${pt(x, y)}`); break;
      case "V": y = v[0] + oy; out.push(`L${pt(x, y)}`); break;
      case "C": out.push(`C${pt(v[0] + ox, v[1] + oy)} ${pt(v[2] + ox, v[3] + oy)} ${pt(v[4] + ox, v[5] + oy)}`); x = v[4] + ox; y = v[5] + oy; break;
      case "Q": out.push(`Q${pt(v[0] + ox, v[1] + oy)} ${pt(v[2] + ox, v[3] + oy)}`); x = v[2] + ox; y = v[3] + oy; break;
      case "A": x = v[5] + ox; y = v[6] + oy; out.push(`A${f(v[0])} ${f(v[1])} ${f(v[2] + angle)} ${v[3]} ${v[4]} ${pt(x, y)}`); break;
      case "Z": x = sx; y = sy; out.push("Z"); break;
    }
  }
  return out.join("");
}

/** A drawing element as path data. */
function elementPath(node) {
  const a = node.a, n = (k) => Number(a[k] ?? 0);
  switch (node.name) {
    case "path": return a.d;
    case "circle": {
      const [cx, cy, r] = [n("cx"), n("cy"), n("r")];
      return `M${cx - r} ${cy}A${r} ${r} 0 1 0 ${cx + r} ${cy}A${r} ${r} 0 1 0 ${cx - r} ${cy}Z`;
    }
    case "rect": {
      const [x, y, w, h] = [n("x"), n("y"), n("width"), n("height")];
      if (a.rx || a.ry) throw new Error("a rounded <rect> is not read");
      return `M${x} ${y}H${x + w}V${y + h}H${x}Z`;
    }
    default: return null;
  }
}

// ------------------------------------------------------------------ drawings

/** One SVG's layers, back to front, with the paint each element inherits (fill black by default,
 *  as SVG has it, stroke none, width 1). */
function layers(svg, file) {
  const root = tree(svg);
  const ids = {};
  (function index(node) {
    if (node.a.id) ids[node.a.id] = node;
    node.children.forEach(index);
  })(root);
  const out = [];
  const inherit = (ctx, a) => ({
    fill: a.fill ?? ctx.fill,
    stroke: a.stroke ?? ctx.stroke,
    width: a["stroke-width"] !== undefined ? Number(a["stroke-width"]) : ctx.width,
    m: a.transform ? times(ctx.m, transform(a.transform, file)) : ctx.m,
  });
  const ink = (c) => {
    if (!(c in INKS)) throw new Error(`${file}: the colour ${c} is not one of the set's inks`);
    return INKS[c];
  };
  function draw(node, ctx) {
    if (["defs", "linearGradient", "stop", "title", "desc"].includes(node.name)) return;
    const here = inherit(ctx, node.a);
    if (node.name === "g" || node.name === "svg") return node.children.forEach((c) => draw(c, here));
    if (node.name === "use") {
      const ref = ids[(node.a["xlink:href"] ?? node.a.href ?? "").slice(1)];
      if (!ref) throw new Error(`${file}: <use> of an unknown id`);
      return draw(ref, here);
    }
    const d = elementPath(node);
    if (d == null) throw new Error(`${file}: <${node.name}> is not read`);
    const path = moved(d, here.m, file);
    if (here.fill !== "none") out.push({ d: path, ink: ink(here.fill) });
    if (here.stroke && here.stroke !== "none") out.push({ d: path, ink: ink(here.stroke), stroke: here.width });
  }
  draw(root, { fill: "#000", stroke: "none", width: 1, m: IDENTITY });
  return { width: Number(root.a.width), height: Number(root.a.height), hot: root.a["data-hot"], layers: out };
}

/** Every cursor of the set, by name. */
function drawings() {
  const all = {};
  for (const file of readdirSync(join(SET, "drawn")).filter((n) => n.endsWith(".svg")).sort()) {
    const name = file.slice(0, -4);
    const l = layers(readFileSync(join(SET, "drawn", file), "utf8"), `drawn/${file}`);
    const [x, y] = (l.hot ?? "").split(/\s+/).map(Number);
    if (!Number.isFinite(x) || !Number.isFinite(y)) throw new Error(`drawn/${file}: no data-hot`);
    all[name] = { width: l.width, height: l.height, hotspot: { x, y }, layers: l.layers };
  }
  for (const name of readdirSync(join(SET, "generated")).sort()) {
    const meta = join(SET, "generated", name, "metadata.json");
    if (!existsSync(meta)) continue;
    const [m] = JSON.parse(readFileSync(meta, "utf8"));
    const l = layers(readFileSync(join(SET, "generated", name, m.filename), "utf8"), `generated/${name}/${m.filename}`);
    all[name] = { width: l.width, height: l.height, hotspot: { x: m.hotspot_x, y: m.hotspot_y }, layers: l.layers };
  }
  return all;
}

function source(all) {
  const names = Object.keys(all).sort();
  const body = names.map((name) => {
    const c = all[name];
    const layers = c.layers.map((l) => `      { d: "${l.d}", ink: "${l.ink}"${l.stroke !== undefined ? `, stroke: ${f(l.stroke)}` : ""} },`).join("\n");
    return `  "${name}": {\n    width: ${c.width},\n    height: ${c.height},\n    hotspot: { x: ${c.hotspot.x}, y: ${c.hotspot.y} },\n    layers: [\n${layers}\n    ],\n  },`;
  }).join("\n");
  return `// Generated by scripts/cursors.mjs from kit/design/cursors/ours (T312). Do not edit: change the
// drawings and run the generator. ${names.length} cursors.

/** What a layer is drawn in: the set's inks, the accent being the theme's. */
export type CursorInk = "white" | "black" | "gray" | "red" | "accent";

/** One layer of a cursor's drawing: path data in its box's units, filled, or stroked \`stroke\`
 *  units wide with round ends and joins. */
export interface CursorLayer {
  readonly d: string;
  readonly ink: CursorInk;
  readonly stroke?: number;
}

/** A cursor: its box and its hot spot in points, and its layers back to front. */
export interface CursorDrawing {
  readonly width: number;
  readonly height: number;
  readonly hotspot: { readonly x: number; readonly y: number };
  readonly layers: readonly CursorLayer[];
}

export const CURSORS: Readonly<Record<string, CursorDrawing>> = {
${body}
};
`;
}

const text = source(drawings());
if (process.argv.includes("--check")) {
  const now = existsSync(OUT) ? readFileSync(OUT, "utf8") : "";
  if (now !== text) {
    console.error(`${OUT}: not what scripts/cursors.mjs writes from the set; run it`);
    process.exit(1);
  }
  console.log("cursorSet.ts agrees with the set");
} else {
  writeFileSync(OUT, text);
  console.log(`wrote ${OUT}`);
}
