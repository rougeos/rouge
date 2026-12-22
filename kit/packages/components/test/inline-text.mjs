// Runs inside a text (T169; kit/docs/proposals/inline-text.md), from the snapshot of "Text:
// inline runs" (src/inlineText.canvas.tsx), in light and dark:
//   - wrapping: the same sentence at 320, 200 and 120 points is one paragraph that takes more
//     lines as it narrows; cut to one line it is one line tall, clamped to two it is two;
//   - the focus ring: a link focused from the keyboard draws the focus ring's ink around its
//     words, one ring per line when it wraps (two rings, one above the other: on macOS's lines,
//     D98, they touch where the lines meet, so rings are counted by their horizontal edges), and
//     the same sentence unfocused draws none.
//
//   node test/inline-text.mjs <snapshot folder> [scale]
// Exit status: the number of failed checks.
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { readPng, at } from "./picture.mjs";

const [dir, scaleArg = "1"] = process.argv.slice(2);
const scale = Number(scaleArg);
let failed = 0;
const check = (name, ok, detail) => { if (!ok) failed++; console.log(`${ok ? "PASS" : "FAIL"} ${name}: ${detail}`); };

const file = readdirSync(dir).find((f) => /text-inline-runs\.tree\.json$/.test(f));
if (!file) { console.log("FAIL inline-text: no snapshot of \"Text: inline runs\""); process.exit(1); }
const slug = file.replace(/\.tree\.json$/, "");
const tree = JSON.parse(readFileSync(join(dir, file), "utf8"));
const [ox, oy] = tree.bounds;
const boxes = {};
(function walk(n) {
  if (n.id?.startsWith("runs-")) boxes[n.id] = [n.bounds[0] - ox, n.bounds[1] - oy, n.bounds[2], n.bounds[3]];
  for (const c of n.children ?? []) walk(c);
})(tree);

const h = (id) => boxes[id]?.[3] ?? NaN;
check("inline-text.wraps-narrower", h("runs-320") < h("runs-200") && h("runs-200") < h("runs-120"),
  `heights at 320, 200, 120 pt: ${h("runs-320")}, ${h("runs-200")}, ${h("runs-120")}`);
// One line of text-sm (with a text-lg word, should it fall on the line) is under 30 pt; two lines
// are about twice one.
const one = h("runs-truncate"), two = h("runs-clamp");
check("inline-text.truncate-one-line", one > 10 && one < 30, `height ${one}`);
check("inline-text.clamp-two-lines", two > 1.6 * one && two < 2.6 * one && two < h("runs-120"), `height ${two}, one line ${one}, unclamped at 120 pt ${h("runs-120")}`);

// The focus ring's ink: the accent at half its alpha (--color-focus-ring) over the stage, whose
// colour is read at the paragraph's top start corner.
const RING = { light: [240, 177, 0], dark: [208, 135, 0] };
function ringRows(pic, box, appearance) {
  const bg = at(pic, Math.max(0, Math.floor((box[0] - 6) * scale)), Math.max(0, Math.floor((box[1] - 6) * scale)));
  const want = RING[appearance].map((c, i) => (c + bg[i]) / 2);
  const rows = new Map();
  // A little beyond the paragraph: the ring is drawn 2 pt beyond the glyphs.
  const x0 = Math.max(0, Math.floor((box[0] - 4) * scale)), x1 = Math.min(pic.w, Math.ceil((box[0] + box[2] + 4) * scale));
  const y0 = Math.max(0, Math.floor((box[1] - 4) * scale)), y1 = Math.min(pic.h, Math.ceil((box[1] + box[3] + 4) * scale));
  for (let y = y0; y < y1; y++) {
    for (let x = x0; x < x1; x++) {
      const p = at(pic, x, y);
      // Within reach of the ring's ink: the text and the stage are grey, the ring a warm yellow
      // (green well above blue, which the danger ink of the marked word is not).
      if (Math.max(...[0, 1, 2].map((i) => Math.abs(p[i] - want[i]))) < 36 && p[0] - p[2] > 40 && p[1] - p[2] > 0.4 * (p[0] - p[2])) rows.set(y, (rows.get(y) ?? 0) + 1);
    }
  }
  return rows;
}
// Rings: in each band of rows with ring ink, the runs of rows where the ink runs across (a ring's
// top or bottom edge, many pixels; a side edge gives a few a row). One ring has two such runs; two
// rings that touch share the middle one, three runs; rings apart make bands of their own.
const rings = (rows) => {
  const ys = [...rows.keys()].sort((a, b) => a - b);
  const groups = [];
  for (const y of ys) { if (groups.length && y - groups.at(-1).at(-1) <= 1) groups.at(-1).push(y); else groups.push([y]); }
  let n = 0;
  for (const g of groups) {
    let edges = 0, last = -10;
    for (const y of g) { if (rows.get(y) >= 12 * scale) { if (y - last > 1) edges++; last = y; } }
    n += Math.max(1, edges - 1);
  }
  return n;
};
for (const appearance of ["light", "dark"]) {
  const pic = readPng(join(dir, `${slug}.${appearance}.png`), scale);
  const focused = ringRows(pic, boxes["runs-focus"], appearance);
  const plain = ringRows(pic, boxes["runs-320"], appearance);
  const count = (m) => [...m.values()].reduce((a, b) => a + b, 0);
  check(`inline-text.${appearance}.focus-ring-drawn`, count(focused) > 20 * scale, `${count(focused)} ring pixels around the focused link`);
  check(`inline-text.${appearance}.no-ring-unfocused`, count(plain) === 0, `${count(plain)} ring pixels in the same sentence unfocused`);
  // A ring is drawn around each line: one ring for a link on one line, two for a link wrapped
  // across two.
  const wrapped = ringRows(pic, boxes["runs-focus-wrapped"], appearance);
  check(`inline-text.${appearance}.focus-ring-per-line`, rings(focused) === 1 && rings(wrapped) === 2,
    `${rings(wrapped)} rings for the link on two lines, ${rings(focused)} for the link on one`);
}
// The status is set and the process left to end by itself: under Node 26.15.0, process.exit()
// here locked up in Node's own teardown after the checks had printed, in about 1 run of 110 (9 of
// 1,000 on the remote build machine; 7 times in three days of CI, where the step's 60 s limit
// failed it), and ending by itself did not in 1,000 (T356). Recheck when Node moves.
process.exitCode = failed;
