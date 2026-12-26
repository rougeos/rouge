// Runs inside a text (T169; kit/docs/proposals/inline-text.md), from the snapshot of "Text:
// inline runs" (src/inlineText.canvas.tsx), in light and dark:
//   - wrapping: the same sentence at 320, 200 and 120 points is one paragraph that takes more
//     lines as it narrows; cut to one line it is one line tall, clamped to two it is two;
//   - the focus ring: a link focused from the keyboard draws the focus ring's ink around its
//     words, and the same sentence unfocused draws none. A link that wraps has one outline around
//     its lines where they meet, and one a line where they do not (T284). No outer corner of an
//     outline is square.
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
  if (/^(runs|ring)-/.test(n.id ?? "")) boxes[n.id] = [n.bounds[0] - ox, n.bounds[1] - oy, n.bounds[2], n.bounds[3]];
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
// The ring's own ink in a paragraph's box, a pixel being ink when the ring covers more than half
// of it. Reaches 4 pt beyond the box.
function ringInk(pic, box, appearance) {
  const x0 = Math.max(0, Math.floor((box[0] - 4) * scale)), x1 = Math.min(pic.w, Math.ceil((box[0] + box[2] + 4) * scale));
  const y0 = Math.max(0, Math.floor((box[1] - 4) * scale)), y1 = Math.min(pic.h, Math.ceil((box[1] + box[3] + 4) * scale));
  return (x, y) => {
    if (x < x0 || x >= x1 || y < y0 || y >= y1) return false;
    const [r, g, b] = at(pic, x, y);
    return appearance === "dark" ? r > 65 && r < 170 && b < 40 && r - b > 40 : r > 200 && g > 170 && b < 190 && r - b > 60;
  };
}
// The columns of a case that cross the ring more than twice. One outline around lines that lie on
// each other is crossed at its top and its bottom only; a ring a line is crossed again where the
// two meet. Underline and antialiasing leave a column or two.
function crossedAgain(ink, box) {
  let n = 0;
  for (let x = Math.floor((box[0] - 4) * scale); x < (box[0] + box[2] + 4) * scale; x++) {
    let crossings = 0, last = -Infinity;
    for (let y = Math.floor((box[1] - 4) * scale); y < (box[1] + box[3] + 4) * scale; y++) {
      if (!ink(x, y)) continue;
      if (y - last > scale + 1) crossings++;
      last = y;
    }
    if (crossings > 2) n++;
  }
  return n;
}
// Square outer corners: an ink pixel with both sides running straight from it and nothing beyond,
// its very tip. A round corner has the ground there.
function squareCorners(ink, box) {
  const arm = 2 * scale + 1;
  let n = 0;
  for (let y = Math.floor((box[1] - 4) * scale); y < (box[1] + box[3] + 4) * scale; y++) {
    for (let x = Math.floor((box[0] - 4) * scale); x < (box[0] + box[2] + 4) * scale; x++) {
      if (!ink(x, y)) continue;
      for (const [dx, dy] of [[-1, -1], [1, -1], [-1, 1], [1, 1]]) {
        let isTip = !ink(x + dx, y) && !ink(x, y + dy) && !ink(x + dx, y + dy);
        for (let k = 1; k <= arm && isTip; k++) isTip = ink(x - dx * k, y) && ink(x, y - dy * k) && !ink(x - dx * k, y + dy) && !ink(x + dx, y - dy * k);
        if (isTip) n++;
      }
    }
  }
  return n;
}
// The focused cases. "Two lines apart sideways" rightly has two outlines.
const FOCUSED = ["runs-focus", "runs-focus-wrapped", "ring-apart", "ring-three", "ring-narrow", "ring-beside", "ring-rtl"];
// Those with one outline. In the narrow column only the start side is looked at, where all four
// lines lie: further on the outline has a notch, and is rightly crossed four times.
const ONE_OUTLINE = { "runs-focus-wrapped": Infinity, "ring-three": Infinity, "ring-narrow": 30, "ring-beside": Infinity, "ring-rtl": Infinity };
for (const appearance of ["light", "dark"]) {
  const pic = readPng(join(dir, `${slug}.${appearance}.png`), scale);
  const focused = ringRows(pic, boxes["runs-focus"], appearance);
  const plain = ringRows(pic, boxes["runs-320"], appearance);
  const count = (m) => [...m.values()].reduce((a, b) => a + b, 0);
  check(`inline-text.${appearance}.focus-ring-drawn`, count(focused) > 20 * scale, `${count(focused)} ring pixels around the focused link`);
  check(`inline-text.${appearance}.no-ring-unfocused`, count(plain) === 0, `${count(plain)} ring pixels in the same sentence unfocused`);
  const split = [], square = [];
  for (const id of FOCUSED) {
    const box = boxes[id];
    if (!box) { split.push(`no case ${id}`); continue; }
    const ink = ringInk(pic, box, appearance);
    const corners = squareCorners(ink, box);
    if (corners) square.push(`${id} ${corners}`);
    if (!(id in ONE_OUTLINE)) continue;
    const columns = crossedAgain(ink, [box[0], box[1], Math.min(box[2], ONE_OUTLINE[id]), box[3]]);
    if (columns > 2 * scale) split.push(`${id} ${columns} columns`);
  }
  check(`inline-text.${appearance}.focus-ring-one-outline`, split.length === 0, split.length ? `crossed more than twice: ${split.join("; ")}` : "one outline where the lines meet");
  check(`inline-text.${appearance}.focus-ring-round-corners`, square.length === 0, square.length ? `square outer corners: ${square.join("; ")}` : "no square outer corner");
}
// The status is set and the process left to end by itself: under Node 26.15.0, process.exit()
// here locked up in Node's own teardown after the checks had printed, in about 1 run of 110 (9 of
// 1,000 on the remote build machine; 7 times in three days of CI, where the step's 60 s limit
// failed it), and ending by itself did not in 1,000 (T356). Recheck when Node moves.
process.exitCode = failed;
