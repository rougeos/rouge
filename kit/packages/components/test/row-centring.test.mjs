// The picture checks' measure of a table row and of a list row (checks.mjs, rowPart): how far its text
// is from the row's center line, whatever stands in the icon's place before it. Over rows drawn here in
// code: a row whose text is on the line passes, and the same row with its text 1 pt lower must fail,
// with an icon, with a picture too narrow to be told from a letter (T642), with neither, and with a
// filled icon beside a selection's rounded corner (T1141).
import { test } from "node:test";
import assert from "node:assert/strict";
import { TEXT_TOL, labelCentring, rowPart } from "./checks.mjs";

const FILL = [240, 175, 0], TEXT = [20, 20, 20], GROUND = [255, 255, 255];
// Where the tree's picture starts, as a snapshot's stage does.
const OX = 12;

/** A row of 200 by 24 pt at [8, 4], its text `low` pt under its center line, after `lead`: boxes in
 *  points from the row's corner, each with its color. */
function row(scale, low, lead) {
  const w = 216 * scale, h = 32 * scale, px = new Uint8Array(w * h * 4).fill(255);
  const paint = ([x, y, bw, bh], color) => {
    for (let j = Math.round(y * scale); j < Math.round((y + bh) * scale); j++) {
      for (let i = Math.round(x * scale); i < Math.round((x + bw) * scale); i++) px.set(color, (j * w + i) * 4);
    }
  };
  const box = [8, 4, 200, 24], start = lead.length > 0 ? 34 : 10;
  paint(box, FILL);
  for (const { at: [x, y, bw, bh], color } of lead) paint([box[0] + x, box[1] + y, bw, bh], color);
  // Twelve letters of two stems, 8 pt from cap to baseline, in the middle of the 24.
  for (let k = 0; k < 12; k++) {
    for (const stem of [0, 3]) paint([box[0] + start + k * 7 + stem, box[1] + 8 + low, 1, 8], TEXT);
  }
  const text = { role: "text", label: "Lighthouse", bounds: [OX + box[0] + start, box[1] + 4, 84, 16] };
  return { pic: { w, h, scale, px }, box, tree: { role: "row", bounds: [OX + box[0], ...box.slice(1)], children: [{ role: "gridcell", children: [text] }] } };
}

const off = ({ pic, box, tree }) => {
  const part = rowPart(pic, tree, box, OX);
  return labelCentring(pic, part, part === box ? 2 : 1).dy;
};

// The narrow one's ink is in its upper half: taken for text, it moves the band up.
const LEADS = {
  "no icon": [],
  "an icon": [{ at: [10, 4, 16, 16], color: TEXT }],
  "a picture 8 pt wide": [{ at: [14, 4, 8, 6], color: [10, 40, 160] }, { at: [14, 10, 8, 10], color: [236, 180, 40] }],
};

// What shows outside the 8 pt curve at the end of a selection, a line of 1 pt at a time, and a filled
// icon with light lines low in it, so its ink is mostly in its upper half.
const CORNER = [[0, 20, 1.5, 1], [0, 21, 2.5, 1], [0, 22, 3.5, 1], [0, 23, 5, 1]].map((at) => ({ at, color: GROUND }));
const FILLED = [{ at: [10, 4, 14, 16], color: TEXT }, { at: [11, 11, 12, 8], color: FILL }];

for (const scale of [1, 2]) {
  test(`at scale ${scale}, a list's row with a filled icon beside a rounded corner: centered text passes, and 1 pt lower fails`, () => {
    // A list's row is a leaf of the tree: its label is its own.
    const listRow = (low) => { const r = row(scale, low, [...CORNER, ...FILLED]); return { ...r, tree: { role: "option", bounds: r.tree.bounds } }; };
    const centered = off(listRow(0)), moved = off(listRow(1));
    assert.ok(Math.abs(centered) <= TEXT_TOL[scale], `centered text reads ${centered} pt off`);
    assert.ok(Math.abs(moved) > TEXT_TOL[scale], `text 1 pt low reads ${moved} pt off`);
  });
  for (const [name, lead] of Object.entries(LEADS)) {
    test(`at scale ${scale} with ${name}: text on the row's center line passes, and 1 pt lower fails`, () => {
      const centered = off(row(scale, 0, lead)), moved = off(row(scale, 1, lead));
      assert.ok(Math.abs(centered) <= TEXT_TOL[scale], `centered text reads ${centered} pt off`);
      assert.ok(Math.abs(moved) > TEXT_TOL[scale], `text 1 pt low reads ${moved} pt off`);
    });
  }
}
