// The window's shadow beside macOS's (T155), from the snapshot of "Window shadows: macOS's size,
// before and after" (src/Shadows.canvas.tsx): each probe window alone on white, so a pixel's
// darkness is the shadow's opacity (1 - level / 255; the shadow is black). Read along the middle of
// the bottom edge, the end side and the top edge, by distance from the edge in points.
//
//   node test/shadows-window-macos.mjs <snapshot folder> [scale] [--table]
//
// macOS's numbers (MACOS below) were measured in the macOS test VM (macOS 27.0.1 at 1x): a titled
// AppKit window captured with its shadow, which a window capture keeps as alpha, selected (key)
// and with a second window taking the selection, in the light and the dark appearance (T155). The
// first pixel outside the edge is a thin outline in macOS's drawing and is not compared.
//
// Checks, in each appearance: the selected window's shadow is about as dark as macOS's at 4, 16 and
// 32 points below and beside (within 0.1 of its opacity) and about as large (the distance where it
// falls under 2% within 12 points of macOS's); the unselected window's the same against macOS's
// unselected one; and the selected one's clearly larger than the unselected one's. Dark was sized
// first; light took the values fitted the same way when the owner chose them (2026-12-22). Exit
// status: the number of failed checks.
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { readPng, at } from "./picture.mjs";

const args = process.argv.slice(2);
const table = args.includes("--table");
const [dir, scaleArg = "1"] = args.filter((a) => !a.startsWith("--"));
const scale = Number(scaleArg);
let failed = 0;
const check = (name, ok, detail) => { if (!ok) failed++; console.log(`${ok ? "PASS" : "FAIL"} ${name}: ${detail}`); };

// macOS 27.0.1, opacity at 2, 4, 8, 16, 24, 32, 48 and 64 points beyond the edge, and where it falls
// under 2% (points). Measured 2026-12-18 (T155); the full profiles are in kit/design/tokens.md.
const D = [2, 4, 8, 16, 24, 32, 48, 64];
const MACOS = {
  "light.active": { below: [0.32, 0.31, 0.28, 0.22, 0.16, 0.10, 0.03, 0.01], side: [0.19, 0.17, 0.14, 0.09, 0.05, 0.02, 0, 0], above: [0.07, 0.05, 0.04, 0.02, 0, 0, 0, 0], reach: 52 },
  "light.inactive": { below: [0.16, 0.15, 0.11, 0.03, 0.01, 0, 0, 0], side: [0.09, 0.07, 0.04, 0, 0, 0, 0, 0], above: [0.04, 0.02, 0.01, 0, 0, 0, 0, 0], reach: 17 },
  "dark.active": { below: [0.56, 0.54, 0.49, 0.39, 0.27, 0.18, 0.05, 0.01], side: [0.33, 0.30, 0.25, 0.16, 0.09, 0.04, 0, 0], above: [0.11, 0.10, 0.07, 0.04, 0.01, 0, 0, 0], reach: 55 },
  "dark.inactive": { below: [0.34, 0.31, 0.22, 0.06, 0.01, 0, 0, 0], side: [0.19, 0.15, 0.07, 0.01, 0, 0, 0, 0], above: [0.07, 0.04, 0.02, 0, 0, 0, 0, 0], reach: 20 },
};

const file = readdirSync(dir).find((f) => /window-shadows-macos-s-size-before-and-after\.tree\.json$/.test(f));
if (!file) { console.log("FAIL shadows.window-macos: no snapshot of \"Window shadows: macOS's size, before and after\""); process.exit(1); }
const slug = file.replace(/\.tree\.json$/, "");
const tree = JSON.parse(readFileSync(join(dir, file), "utf8"));
const [ox, oy] = tree.bounds;
const nodes = [];
(function walk(n) { nodes.push(n); for (const c of n.children ?? []) walk(c); })(tree);
const box = (id) => { const n = nodes.find((x) => x.id === id); if (!n) throw new Error(`${id} not in ${file}`); return n.bounds; };

const opacity = (p) => 1 - (0.2126 * p[0] + 0.7152 * p[1] + 0.0722 * p[2]) / 255;
function profile(pic, b) {
  const [x, y, w, h] = [b[0] - ox, b[1] - oy, b[2], b[3]];
  const px = (X, Y) => opacity(at(pic, Math.round(X * scale), Math.round(Y * scale)));
  const out = { below: [], side: [], above: [] };
  for (let d = 1; d <= 100; d++) {
    out.below.push(px(x + w / 2, y + h + d - 0.5));
    out.side.push(d <= 64 ? px(x + w + d - 0.5, y + h / 2) : 0);
    out.above.push(d <= 64 ? px(x + w / 2, y - d + 0.5) : 0);
  }
  // Where the shadow falls under 2% below the window.
  let reach = 0;
  for (let d = 2; d <= 100; d++) if (out.below[d - 1] >= 0.02) reach = d;
  out.reach = reach;
  return out;
}
const pick = (p, edge) => D.map((d) => p[edge][d - 1]);
const fmt = (xs) => xs.map((v) => v.toFixed(2)).join(" ");

const R = {};
for (const ap of ["light", "dark"]) {
  const pic = readPng(join(dir, `${slug}.${ap}.png`), scale);
  for (const when of ["before", "after"]) for (const state of ["active", "inactive"]) R[`${ap}.${when}.${state}`] = profile(pic, box(`wsh-probe-${when}-${state}`));
}
if (table) {
  console.log(`opacity at ${D.join(", ")} pt beyond the edge; reach: where it falls under 2% below`);
  for (const ap of ["light", "dark"]) for (const state of ["active", "inactive"]) {
    const m = MACOS[`${ap}.${state}`];
    for (const [who, p] of [["macOS", null], ["before", R[`${ap}.before.${state}`]], ["after", R[`${ap}.after.${state}`]]]) {
      const v = (edge) => (p ? fmt(pick(p, edge)) : fmt(m[edge]));
      console.log(`${ap} ${state} ${who}: below ${v("below")} | side ${v("side")} | above ${v("above")} | reach ${p ? p.reach : m.reach}`);
    }
  }
}
const near = (p, m, edge) => [4, 16, 32].every((d) => Math.abs(p[edge][d - 1] - m[edge][D.indexOf(d)]) <= 0.1);
for (const ap of ["light", "dark"]) {
  for (const state of ["active", "inactive"]) {
    const p = R[`${ap}.after.${state}`], m = MACOS[`${ap}.${state}`];
    check(`shadows.window-macos.${ap}.${state}.darkness`, near(p, m, "below") && near(p, m, "side"),
      `below ${fmt(pick(p, "below"))} against macOS ${fmt(m.below)}; side ${fmt(pick(p, "side"))} against ${fmt(m.side)}`);
    check(`shadows.window-macos.${ap}.${state}.size`, Math.abs(p.reach - m.reach) <= 12, `falls under 2% at ${p.reach} pt below, macOS at ${m.reach} pt`);
  }
  const A = R[`${ap}.after.active`], I = R[`${ap}.after.inactive`];
  // Light's step is macOS's own: 52 pt against 17, and .22 against .03 at 16 pt below.
  const step = ap === "dark" ? 0.15 : 0.1;
  check(`shadows.window-macos.${ap}.selected-over-unselected`, A.reach >= I.reach + 20 && A.below[15] > I.below[15] + step,
    `selected reaches ${A.reach} pt and is ${A.below[15].toFixed(2)} at 16 pt; unselected ${I.reach} pt and ${I.below[15].toFixed(2)}`);
}
process.exitCode = failed;
