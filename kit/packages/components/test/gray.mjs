// Where the gray is (T127): a measurement, not a check. Reads a snapshot of the Materials desktop
// example (apps/prototypes/materials/materialsDesktop.tsx) and, for each large surface of its two windows,
// prints the share of the picture it covers, its mean color, its lightness and chroma in Oklch,
// its HSL saturation, and the share of its pixels that are gray (Oklch chroma under 0.02: no
// visible hue). Surfaces are found by the snapshot's tree (test ids), the front window's area
// taken out of the window behind.
//
//   node test/gray.mjs <snapshot folder> [scale] [light|dark] [entry file pattern] [test id prefix]
//
// The defaults read the desktop example; `prototypes-files--files.tree files-` reads the Files
// entry, `prototypes-messages--messages.tree messages-` the Messages entry.
//
// kit/design/gray.md has what it found.
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { readPng, at } from "./picture.mjs";

const [dir, scaleArg = "1", appearance = "light", pattern = "materials-the-desktop-s-menu-bar-and-dock", prefix = "mat-desk-"] = process.argv.slice(2);
const scale = Number(scaleArg);
const file = readdirSync(dir).find((f) => f.includes(pattern) && f.endsWith(".tree.json"));
if (!file) { console.error(`no ${pattern} in ${dir}`); process.exit(2); }
const slug = file.replace(/\.tree\.json$/, "");
const tree = JSON.parse(readFileSync(join(dir, file), "utf8"));
const pic = readPng(join(dir, `${slug}.${appearance}.png`), scale);
const [ox, oy] = tree.bounds;
const nodes = [];
(function walk(n) { nodes.push(n); for (const c of n.children ?? []) walk(c); })(tree);
const byId = (id) => nodes.find((n) => n.id === id);
const rect = (id) => { const n = byId(id); return n ? n.bounds : null; };

// ---------------------------------------------------------------- color

const lin = (v) => { v /= 255; return v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4; };
export function oklch([r, g, b]) {
  const [R, G, B] = [lin(r), lin(g), lin(b)];
  const l = Math.cbrt(0.4122214708 * R + 0.5363325363 * G + 0.0514459929 * B);
  const m = Math.cbrt(0.2119034982 * R + 0.6806995451 * G + 0.1073969566 * B);
  const s = Math.cbrt(0.0883024619 * R + 0.2817188376 * G + 0.6299787005 * B);
  const L = 0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s;
  const a = 1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s;
  const bb = 0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s;
  return [L, Math.hypot(a, bb)];
}
export function hsl([r, g, b]) {
  const [R, G, B] = [r / 255, g / 255, b / 255];
  const mx = Math.max(R, G, B), mn = Math.min(R, G, B), L = (mx + mn) / 2;
  const S = mx === mn ? 0 : (mx - mn) / (1 - Math.abs(2 * L - 1));
  return [S, L];
}

// ---------------------------------------------------------------- regions

/** A region: rectangles to include, rectangles to leave out (points). */
function measure(include, exclude = []) {
  const inside = (x, y, [rx, ry, rw, rh]) => x >= rx && x < rx + rw && y >= ry && y < ry + rh;
  let n = 0, gray = 0; const sum = [0, 0, 0]; let cs = 0, ls = 0, ss = 0;
  for (const r of include) {
    if (!r) continue;
    const [x0, y0, x1, y1] = [Math.round((r[0] - ox) * scale), Math.round((r[1] - oy) * scale), Math.round((r[0] + r[2] - ox) * scale), Math.round((r[1] + r[3] - oy) * scale)];
    for (let y = y0; y < y1; y++) for (let x = x0; x < x1; x++) {
      const px = x / scale + ox, py = y / scale + oy;
      if (exclude.some((e) => e && inside(px, py, e))) continue;
      const p = at(pic, x, y);
      const [L, C] = oklch(p);
      n++; sum[0] += p[0]; sum[1] += p[1]; sum[2] += p[2]; cs += C; ls += L; ss += hsl(p)[0];
      // Gray: no visible hue, and neither near white nor near black (white reads as white).
      if (C < 0.02 && L > 0.3 && L < 0.96) gray++;
    }
  }
  if (!n) return null;
  const mean = sum.map((v) => Math.round(v / n));
  return { n, mean, L: ls / n, C: cs / n, S: ss / n, gray: gray / n };
}

const P = prefix;
const W = { files: rect(`${P}files`), messages: rect(`${P}messages`) };
const card = (w) => {
  // The unified card: the window less the bar (52), 8 at the end and the bottom, the sidebar.
  const b = W[w], side = rect(`${P}${w}-${w === "files" ? "sidebar" : "list"}`);
  if (!b || !side) return null;
  const x = side[0] + side[2];
  return [x, b[1] + 52, b[0] + b[2] - 8 - x, b[3] - 52 - 8];
};
const bar = (w) => (W[w] ? [W[w][0], W[w][1], W[w][2], 52] : null);
const front = W.files && W.messages ? W.messages : null;
const sel = (role, prefix) => nodes.filter((n) => n.role === role && (n.states ?? []).includes("selected") && String(n.id).startsWith(prefix)).map((n) => n.bounds);
const rows = [
  ["files: chrome (bar, sidebar, frame)", [W.files], [card("files"), front]],
  ["files: toolbar", [bar("files")], [front]],
  ["files: sidebar", [rect(`${P}files-sidebar`)], [front]],
  ["files: sidebar selection", sel("treeitem", `${P}files-sidebar`), [front]],
  ["files: search field", [rect(`${P}files-search`)], [front]],
  ["files: view control", [rect(`${P}files-view`)], [front]],
  ["files: content card", [card("files")], [front]],
  ["files: table header", [rect(`${P}files-table-header`)], [front]],
  ["files: selected rows", sel("row", `${P}files-table`), [front]],
  ["messages: chrome (bar, list, frame)", [W.messages], [card("messages")]],
  ["messages: toolbar", [bar("messages")]],
  ["messages: conversation list", [rect(`${P}messages-list`)]],
  ["messages: list selection", sel("option", `${P}messages-list`)],
  ["messages: search field", [rect(`${P}messages-search`)]],
  ["messages: thread card", [card("messages")]],
  ...(rect("mat-menubar") ? [
    ["menu bar", [rect("mat-menubar")]],
    ["dock", [rect("mat-dock")]],
    ["wallpaper (not a window)", [[ox, oy + 28, 1200, 732]], [W.files, W.messages, rect("mat-dock")]],
  ] : []),
];
const all = [W.files, W.messages].reduce((a, w) => a + (w ? w[2] * w[3] : 0), 0);
console.log(`# ${slug} ${appearance} scale ${scale}`);
console.log("surface | share of the windows | mean | Oklch L | Oklch C | HSL S | gray pixels (no hue, not near white or black)");
for (const [name, inc, exc] of rows) {
  const m = measure(inc, exc);
  if (!m) { console.log(`${name} | - | - | - | - | - | -`); continue; }
  const share = m.n / (scale * scale) / all;
  const hex = "#" + m.mean.map((v) => v.toString(16).padStart(2, "0")).join("");
  console.log(`${name} | ${(share * 100).toFixed(1)}% | ${hex} | ${m.L.toFixed(3)} | ${m.C.toFixed(3)} | ${(m.S * 100).toFixed(0)}% | ${(m.gray * 100).toFixed(0)}%`);
}
