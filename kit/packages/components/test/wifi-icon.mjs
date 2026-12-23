// The tones of the Wi-Fi icon's parts (T676), from the snapshot of "Wi-Fi icon":
//
//   node test/wifi-icon.mjs <snapshot folder> [scale]
//
// Read at one point in the middle of each part (the wedge and the two bands, on the drawing's 24
// unit grid), in every icon of the entry: on the menu bar's black and on a window's chrome at 16,
// 20 and 32 pt, and in the list's rows, at rest and selected in the accent, light and dark:
//   - a part that is lit has the icon's full ink, that of the same part of the full icon beside it,
//     and it is drawn at all, though nothing asks for a filled icon (its outline is empty);
//   - a part that is not lit is 30% of the way from the ground to that ink;
//   - wifi-off, at 32 pt: its slash is in the full ink and the gap above it is the ground's.
// The list draws its icons in the renderer's side from the rows' data, the icons beside it through
// Icon: both are held. Tones are the same within 6 of 255 on each channel. The exit status is the
// number of failed checks.
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { readPng, at, dominant } from "./picture.mjs";

const [dir, scaleArg = "1"] = process.argv.slice(2);
const scale = Number(scaleArg);
let failed = 0;
const check = (name, ok, detail) => { if (!ok) failed++; console.log(`${ok ? "PASS" : "FAIL"} ${name}: ${detail}`); };
const dist = (a, b) => Math.max(...[0, 1, 2].map((k) => Math.abs(a[k] - b[k])));
const rgb = (c) => `rgb(${c.join(",")})`;
const SAME = 6, APART = 60, FAINT = 0.3;

/** The middle of each part, in grid units, and the parts each name has lit. */
const PARTS = { wedge: [12, 17.3], inner: [12, 11.58], outer: [12, 5.58] };
const LIT = { "wifi": ["wedge", "inner", "outer"], "wifi-high": ["wedge", "inner"], "wifi-low": ["wedge"], "wifi-zero": [] };
/** On the slash past the fan, and in the gap above it where the full icon has the inner band. */
const SLASH = [20, 20], CLEAR = [13.24, 10.76];

const file = readdirSync(dir).find((f) => /--wi-fi-icon\.tree\.json$/.test(f));
if (!file) { console.log(`FAIL wifi-icon.found: no "Wi-Fi icon" entry in ${dir}`); process.exit(1); }
const tree = JSON.parse(readFileSync(join(dir, file), "utf8"));
const [ox, oy] = tree.bounds;
const byId = new Map();
(function walk(n) { if (n.id) byId.set(n.id, n); for (const c of n.children ?? []) walk(c); })(tree);
const pic = readPng(join(dir, file.replace(".tree.json", ".light.png")), scale);

/** The pixel at a grid point of an icon `size` points wide centered on (cx, cy). */
const pixel = ([cx, cy], size, [ux, uy]) => at(pic, Math.floor((cx + (ux - 12) * size / 24) * scale), Math.floor((cy + (uy - 12) * size / 24) * scale)).slice(0, 3);

/** Holds one set of icons of a size: `centers` by name, and the ground's color under them. */
function hold(name, size, centers, grounds) {
  const full = Object.fromEntries(Object.keys(PARTS).map((p) => [p, pixel(centers["wifi"], size, PARTS[p])]));
  const wrong = [], seen = [];
  for (const [icon, lit] of Object.entries(LIT)) for (const part of Object.keys(PARTS)) {
    const ground = grounds[icon], got = pixel(centers[icon], size, PARTS[part]);
    const want = lit.includes(part) ? full[part] : ground.map((g, k) => Math.round(g + (full[part][k] - g) * FAINT));
    seen.push(`${icon} ${part} ${rgb(got)}`);
    if (dist(got, want) > SAME || dist(full[part], ground) < APART) wrong.push(`${icon}'s ${part} ${rgb(got)}, wanted ${rgb(want)}`);
  }
  check(`wifi-icon.levels.${name}`, !wrong.length, wrong.length ? wrong.join("; ") : `ink ${rgb(full.outer)}, faint ${rgb(pixel(centers["wifi-zero"], size, PARTS.outer))}, ground ${rgb(grounds["wifi"])}`);
}

const NAMES = [...Object.keys(LIT), "wifi-off"];
for (const mode of ["light", "dark"]) {
  for (const ground of ["bar", "window"]) for (const size of [16, 20, 32]) {
    const nodes = NAMES.map((n) => byId.get(`wi-${mode}-${ground}-${size}-${n}`));
    if (nodes.some((n) => !n)) { check(`wifi-icon.levels.${mode}.${ground}.${size}`, false, "an icon is missing from the tree"); continue; }
    const centers = Object.fromEntries(nodes.map((n, k) => [NAMES[k], [n.bounds[0] - ox + n.bounds[2] / 2, n.bounds[1] - oy + n.bounds[3] / 2]]));
    const [cx, cy] = centers["wifi"], color = dominant(pic, [cx - 20, cy - 19, 40, 38]);
    const grounds = Object.fromEntries(NAMES.map((n) => [n, color]));
    hold(`${mode}.${ground}.${size}`, size, centers, grounds);
    if (size !== 32) continue;
    const slash = pixel(centers["wifi-off"], size, SLASH), clear = pixel(centers["wifi-off"], size, CLEAR), full = pixel(centers["wifi"], size, PARTS.outer);
    check(`wifi-icon.off.${mode}.${ground}`, dist(slash, full) <= SAME && dist(slash, color) >= APART && dist(clear, color) <= SAME, `the slash ${rgb(slash)}, wanted ${rgb(full)}; the gap above it ${rgb(clear)}, wanted ${rgb(color)}`);
  }
  // The list's rows: the icon is not in the tree; it is 16 pt, in the middle of a cell of 22 after
  // the row's 6 of padding (list.tsx).
  for (const state of ["rest", "selected"]) {
    const rows = NAMES.map((n) => byId.get(`wi-${mode}-${state}-${n}`));
    if (rows.some((n) => !n)) { check(`wifi-icon.levels.${mode}.list-${state}`, false, "a row is missing from the tree"); continue; }
    const boxes = rows.map((n) => [n.bounds[0] - ox, n.bounds[1] - oy, n.bounds[2], n.bounds[3]]);
    const centers = Object.fromEntries(NAMES.map((n, k) => [n, [boxes[k][0] + 17, boxes[k][1] + boxes[k][3] / 2]]));
    const grounds = Object.fromEntries(NAMES.map((n, k) => [n, dominant(pic, [boxes[k][0] + 7, boxes[k][1] + 3, boxes[k][2] - 14, boxes[k][3] - 6])]));
    hold(`${mode}.list-${state}`, 16, centers, grounds);
  }
}
// Not process.exit() (toolbar-size.mjs says why).
process.exitCode = failed;
