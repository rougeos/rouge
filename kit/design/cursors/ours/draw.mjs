#!/usr/bin/env node
// Our own cursors, drafted for the cursor review (kit/design/cursors.md, "Our own set").
// Writes the SVG sources of each drawing direction into ours/<direction>/, in KDE's SVG cursor
// format: <kind>/<kind>.svg (or <kind>-NN.svg frames) and <kind>/metadata.json. The SVGs are the
// committed sources; this file is how they were made, and remaking them is how they change.
//
//   node kit/design/cursors/ours/draw.mjs
//
// Every shape is drawn from scratch on a 24-point grid. The rules every direction keeps are in
// the note: the hot spots, the white edge as a stroke under the shape, straight edges on whole
// points, the accent as one named colour (the gradient `accent`, which the build rewrites).
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const here = path.dirname(fileURLToPath(import.meta.url));

// The direction: a few numbers, so a change of roundness, edge or shadow is one edit here.
// (Three directions were drafted on the 2026-12-17 page; the owner found three variants messy,
// so one remains.) The arrow, the hands, the resizes, the pointers with a sign, the four-way move,
// the cell's plus and the two magnifying glasses are drawn by hand, in ../drawn/; this file draws
// the other kinds (text, vertical-text, crosshair, wait).
export const DIRECTIONS = {
  generated: { name: "Ours (draft)", note: "rounded corners (1.6), 1 pt white edge, no shadow",
    r: 1.6, tipR: 0.7, edge: 1, shadow: false },
};

const INK = "#000000", EDGE = "#ffffff";
export const DEFAULT_ACCENT = "#f0b100"; // replaced at build time by the theme's accent
const n = (x) => +x.toFixed(3);

// A polygon with each corner rounded: a quadratic curve through the corner, starting and ending
// `r` along the two edges (less if an edge is short).
function roundPoly(pts, r, rOf = () => r) {
  const out = [];
  for (let i = 0; i < pts.length; i++) {
    const p = pts[(i - 1 + pts.length) % pts.length], v = pts[i], q = pts[(i + 1) % pts.length];
    const rr = rOf(i);
    const d1 = Math.hypot(v[0] - p[0], v[1] - p[1]), d2 = Math.hypot(q[0] - v[0], q[1] - v[1]);
    const t1 = Math.min(rr, d1 / 2) / d1, t2 = Math.min(rr, d2 / 2) / d2;
    const a = [v[0] + (p[0] - v[0]) * t1, v[1] + (p[1] - v[1]) * t1];
    const b = [v[0] + (q[0] - v[0]) * t2, v[1] + (q[1] - v[1]) * t2];
    out.push(`${i ? "L" : "M"}${n(a[0])} ${n(a[1])}Q${n(v[0])} ${n(v[1])} ${n(b[0])} ${n(b[1])}`);
  }
  return out.join("") + "Z";
}
const move = (pts, dx, dy) => pts.map(([x, y]) => [x + dx, y + dy]);
// A capsule from (x1,y1) to (x2,y2), `w` wide, as a path.
function capsule(x1, y1, x2, y2, w) {
  const len = Math.hypot(x2 - x1, y2 - y1), ux = (x2 - x1) / len, uy = (y2 - y1) / len, h = w / 2;
  const nx = -uy * h, ny = ux * h;
  return `M${n(x1 + nx)} ${n(y1 + ny)}L${n(x2 + nx)} ${n(y2 + ny)}A${h} ${h} 0 0 0 ${n(x2 - nx)} ${n(y2 - ny)}L${n(x1 - nx)} ${n(y1 - ny)}A${h} ${h} 0 0 0 ${n(x1 + nx)} ${n(y1 + ny)}Z`;
}
const rrect = (x, y, w, h, r) => `M${n(x + r)} ${y}H${n(x + w - r)}A${r} ${r} 0 0 1 ${n(x + w)} ${n(y + r)}V${n(y + h - r)}A${r} ${r} 0 0 1 ${n(x + w - r)} ${n(y + h)}H${n(x + r)}A${r} ${r} 0 0 1 ${x} ${n(y + h - r)}V${n(y + r)}A${r} ${r} 0 0 1 ${n(x + r)} ${y}Z`;
const circle = (cx, cy, r) => `M${n(cx - r)} ${cy}A${r} ${r} 0 1 0 ${n(cx + r)} ${cy}A${r} ${r} 0 1 0 ${n(cx - r)} ${cy}Z`;

// The arrow: tip at (0, 0), drawn down and to the right. The left edge is vertical and the
// wing's lower edge horizontal, so both fall on whole points at 1x.
const ARROW = [[0, 0], [0, 15.6], [3.9, 12.4], [6.1, 17.4], [8.4, 16.4], [6.4, 12], [11.4, 12]];
const TIP = [5, 3]; // where the tip sits in the 24-point box; the hot spot

function arrowPath(d, s = 1, at = TIP) {
  const pts = ARROW.map(([x, y]) => [at[0] + x * s, at[1] + y * s]);
  return roundPoly(pts, d.r * s, (i) => (i === 0 ? d.tipR * s : d.r * s));
}

// A drawing: `shapes` are paths painted as one black body with a white edge (the edge is the
// same paths stroked under the body, so overlapping parts merge into one outline); `marks` are
// extra elements painted as given, above the body.
function body(d, shapes, { marks = "", outlined = false } = {}) {
  const all = shapes.map((p) => `<path d="${p}"/>`).join("");
  const e = d.edge;
  if (outlined) {
    // White inside, a 1-point black line, then the white edge outside it.
    return `<g stroke-linejoin="round" stroke-linecap="round">`
      + `<g fill="${EDGE}" stroke="${EDGE}" stroke-width="${2 * (1 + e)}">${all}</g>`
      + `<g fill="${INK}" stroke="${INK}" stroke-width="2">${all}</g>`
      + `<g fill="${EDGE}">${all}</g></g>${marks}`;
  }
  return `<g stroke-linejoin="round" stroke-linecap="round">`
    + `<g fill="${EDGE}" stroke="${EDGE}" stroke-width="${2 * e}">${all}</g>`
    + `<g fill="${INK}">${all}</g></g>${marks}`;
}

function svg(d, content, { accent = false, w = 24, h = 24 } = {}) {
  const defs = [];
  if (d.shadow) defs.push(`<filter id="shadow" filterUnits="userSpaceOnUse" x="0" y="0" width="24" height="24"><feGaussianBlur in="SourceAlpha" stdDeviation="0.8"/><feOffset dy="0.7" result="b"/><feComponentTransfer><feFuncA type="linear" slope="0.38"/></feComponentTransfer><feMerge><feMergeNode/><feMergeNode in="SourceGraphic"/></feMerge></filter>`);
  if (accent) defs.push(`<linearGradient id="accent"><stop offset="0" stop-color="${DEFAULT_ACCENT}"/></linearGradient>`);
  return `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}" viewBox="0 0 ${w} ${h}">`
    + (defs.length ? `<defs>${defs.join("")}</defs>` : "")
    + `<g${d.shadow ? ' filter="url(#shadow)"' : ""}>${content}</g></svg>\n`;
}

// The spinner: a dark disc with a 1 pt white edge, a neutral track ring inside it, and an arc of
// the accent a third of a turn long (115 degrees) with round ends, the same width as the track.
// Its proportions are GNOME's spinner's: the track's radius 0.5875 of the disc's, its width
// 0.2375. The progress badge (../drawn/progress.svg) is the same drawing with a disc of radius 9;
// wait is the spinner alone. The arc is the one moving part: the group `turn`, rotated about the
// disc's centre, clockwise, at constant speed, one turn per SPIN.period ms. The source holds it
// unrotated (starting at twelve o'clock); the page's build makes its frames by rotating that
// group (D83: on the desktop the renderer turns it in time).
export const SPIN = { period: 960, frames: 60 };
function spinner(d, cx, cy, R) {
  const tr = 0.5875 * R, tw = 0.2375 * R, a0 = -Math.PI / 2, a1 = a0 + (115 * Math.PI) / 180;
  const p = (a) => `${n(cx + tr * Math.cos(a))} ${n(cy + tr * Math.sin(a))}`;
  return `<circle cx="${cx}" cy="${cy}" r="${n(R + d.edge)}" fill="${EDGE}"/>`
    + `<circle cx="${cx}" cy="${cy}" r="${n(R)}" fill="${INK}"/>`
    + `<circle cx="${cx}" cy="${cy}" r="${n(tr)}" fill="none" stroke="#828282" stroke-width="${n(tw)}"/>`
    + `<g id="turn" data-centre="${cx} ${cy}"><path d="M${p(a0)}A${n(tr)} ${n(tr)} 0 0 1 ${p(a1)}" fill="none" stroke="url(#accent)" stroke-width="${n(tw)}" stroke-linecap="round"/></g>`;
}

// Sizes follow the Mac's at 1x (the box of solid pixels, white edge included; see the note).
const DRAW = {
  text: (d) => {
    // An I-beam: a 1-point stem on whole points, 14 pt tall, with short curved serifs.
    const top = 5, bot = 19, sw = 2.3;
    const serif = (y, up) => `M${11.5 - sw} ${y}C${11.5 - sw * 0.4} ${y} 11.3 ${y + (up ? 0.2 : -0.2)} 11.5 ${y + (up ? 1.2 : -1.2)}C11.7 ${y + (up ? 0.2 : -0.2)} ${11.5 + sw * 0.4} ${y} ${11.5 + sw} ${y}`;
    const ps = [serif(top - 0.5, true), serif(bot + 0.5, false)];
    const ser = `<g fill="none" stroke-linecap="round">`
      + `<g stroke="${EDGE}" stroke-width="${1 + 2 * d.edge}">${ps.map((p) => `<path d="${p}"/>`).join("")}</g>`
      + `<g stroke="${INK}" stroke-width="1">${ps.map((p) => `<path d="${p}"/>`).join("")}</g></g>`;
    const stemEdge = `<rect x="${11 - d.edge}" y="${top}" width="${1 + 2 * d.edge}" height="${bot - top}" fill="${EDGE}"/>`;
    return { content: stemEdge + ser + `<rect x="11" y="${top}" width="1" height="${bot - top}" fill="${INK}"/>`, hot: [11, 12] };
  },
  // The I-beam turned a quarter turn, for text that runs downward. The turn is about (12, 12), so
  // that the stem stays on a whole point; the hot spot turns with it.
  "vertical-text": (d) => ({ content: `<g transform="rotate(90 12 12)">${DRAW.text(d).content}</g>`, hot: [11, 11] }),
  crosshair: (d) => {
    // Four 1-point bars on whole points around an open centre, 13 pt across.
    const a = 5, g = 9.5;
    const bars = [rrect(11, a, 1, g - a, 0.01), rrect(11, 23 - g, 1, g - a, 0.01), rrect(a, 11, g - a, 1, 0.01), rrect(23 - g, 11, g - a, 1, 0.01)];
    return { content: body(d, bars), hot: [11, 11] };
  },
};

// wait: the spinner alone, 22 pt across with its edge (the progress badge's is 20), its arc
// unrotated, in a 28-point box so that its shadow fits. (progress, copy, not-allowed and the
// other pointers with a sign are drawn by hand: ../drawn/.)
export const WAIT = { R: 10, box: 28 };
function busy(d) {
  const c = WAIT.box / 2;
  return { content: svg(d, spinner(d, c, c, WAIT.R), { accent: true, w: WAIT.box, h: WAIT.box }), hot: [c, c] };
}

export function drawAll(outRoot = here) {
  for (const [id, d] of Object.entries(DIRECTIONS)) {
    const dir = path.join(outRoot, id);
    fs.rmSync(dir, { recursive: true, force: true });
    const write = (kind, files, hot, delay) => {
      fs.mkdirSync(path.join(dir, kind), { recursive: true });
      const meta = files.map((content, i) => {
        const filename = files.length > 1 ? `${kind}-${String(i + 1).padStart(2, "0")}.svg` : `${kind}.svg`;
        fs.writeFileSync(path.join(dir, kind, filename), content);
        return { filename, hotspot_x: hot[0], hotspot_y: hot[1], nominal_size: 24, ...(files.length > 1 ? { delay } : {}) };
      });
      fs.writeFileSync(path.join(dir, kind, "metadata.json"), JSON.stringify(meta, null, 2) + "\n");
    };
    for (const [kind, f] of Object.entries(DRAW)) {
      const { content, hot, size } = f(d);
      write(kind, [svg(d, content, size ? { w: size.w, h: size.h } : {})], hot);
    }
    for (const kind of ["wait"]) {
      const { content, hot } = busy(d);
      fs.mkdirSync(path.join(dir, kind), { recursive: true });
      fs.writeFileSync(path.join(dir, kind, `${kind}.svg`), content);
      // The turn: which group, about which point, one turn in how long, at constant speed.
      fs.writeFileSync(path.join(dir, kind, "metadata.json"), JSON.stringify([{ filename: `${kind}.svg`, hotspot_x: hot[0], hotspot_y: hot[1], nominal_size: 24,
        turn: { group: "turn", period_ms: SPIN.period, direction: "clockwise", easing: "linear" } }], null, 2) + "\n");
    }
    fs.writeFileSync(path.join(dir, "about.json"), JSON.stringify({ name: d.name, note: d.note }, null, 2) + "\n");
  }
}

if (import.meta.url === `file://${process.argv[1]}`) drawAll();
