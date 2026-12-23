// The resize areas entry's tint (resize-areas/tint.ts; T448): every pixel the boxes cover is what
// the rule says of its centre, as the compositor's tint is (grips_show.rs, `the_tint_is_the_rule`),
// and no pixel outside them is a grip; the boxes never overlap. At the scales the tint is drawn
// at and the laptop's, for our radius and a square window, the defaults and changed values, and
// sizes down to a window smaller than its corners.
import { test } from "node:test";
import assert from "node:assert/strict";
import { windowPart } from "../resize-areas/cornerTips.ts";
import { DEFAULT_GRIPS, cursorFor, sdContinuous, BOTTOM, LEFT, RIGHT, TOP } from "../resize-areas/grips.ts";
import { tintAt, tintBoxes } from "../resize-areas/tint.ts";

const CHANGED = { out: 8, inside: 5, corner_inside: 14, corner_reach: 30, corner_min: 12 };

test("every pixel of the tint is the rule's, and only those", () => {
  let largest = 0;
  for (const scale of [1, 1.75, 2]) {
    for (const [g, hasTips] of [[DEFAULT_GRIPS, true], [DEFAULT_GRIPS, false], [CHANGED, true], [CHANGED, false]]) {
      for (const radius of [18, 0]) {
        for (const [w, h] of [[300, 200], [140, 90], [16, 16], [3, 40]]) {
          const boxes = tintBoxes(g, w, h, radius, hasTips, scale);
          largest = Math.max(largest, boxes.length);
          const drawn = new Map();
          for (const b of boxes) {
            const [i0, j0] = [Math.round(b.x * scale), Math.round(b.y * scale)];
            const [i1, j1] = [Math.round((b.x + b.w) * scale), Math.round((b.y + b.h) * scale)];
            assert.ok(i1 > i0 && j1 > j0, `an empty box ${JSON.stringify(b)}`);
            for (let j = j0; j < j1; j++) {
              for (let i = i0; i < i1; i++) {
                assert.ok(!drawn.has(`${i},${j}`), `boxes overlap at ${i},${j}`);
                drawn.set(`${i},${j}`, b.kind);
              }
            }
          }
          // Every pixel round the window, 20 points out and in.
          const where = `${w}x${h} r ${radius} at ${scale}, tips ${hasTips}, ${JSON.stringify(g)}`;
          let tinted = 0;
          for (let j = Math.floor(-20 * scale); j < (h + 20) * scale; j++) {
            for (let i = Math.floor(-20 * scale); i < (w + 20) * scale; i++) {
              const want = tintAt(g, w, h, radius, hasTips, (i + 0.5) / scale, (j + 0.5) / scale);
              assert.equal(drawn.get(`${i},${j}`), want, `pixel ${i},${j}, ${where}`);
              tinted += want ? 1 : 0;
            }
          }
          assert.equal(drawn.size, tinted, where);
          assert.ok(tinted > 0, where);
        }
      }
    }
  }
  // A window's tint stays a few hundred boxes (each one an element on the canvas).
  assert.ok(largest < 1200, `at most ${largest} boxes`);
});

test("the colours: one edge blue, a corner's two orange", () => {
  const g = DEFAULT_GRIPS;
  assert.equal(tintAt(g, 300, 200, 18, true, 150, -2), "edge");
  assert.equal(tintAt(g, 300, 200, 18, true, 1, 1), "corner");
  assert.equal(tintAt(g, 300, 200, 18, true, 150, 100), undefined);
  assert.equal(tintAt(g, 300, 200, 18, true, 150, -5), undefined);
});

// The trial without the corners' tips (cornerTips.ts): what goes is the notch past `out` from the
// curve, in the four corners, and nothing else.
test("without the tips, a corner's area ends `out` from the curve", () => {
  const g = DEFAULT_GRIPS;
  let gone = 0;
  for (let y = -5.875; y < 206; y += 0.25) {
    for (let x = -5.875; x < 306; x += 0.25) {
      const [whole, without] = [windowPart(g, 300, 200, 18, true, x, y), windowPart(g, 300, 200, 18, false, x, y)];
      const isPast = sdContinuous(x - 150, y - 100, 150, 100, 18) > g.out;
      assert.deepEqual(without, isPast ? undefined : whole, `${x},${y}`);
      if (whole && !without) {
        gone++;
        assert.ok(Math.min(x, 300 - x) < 5 && Math.min(y, 200 - y) < 5 && x > 0 && x < 300 && y > 0 && y < 200, `a tip at ${x},${y}`);
      }
    }
  }
  assert.ok(gone > 0);
});

// cursor.rs's own cases (`for_edges`).
test("the cursor of each resize", () => {
  assert.deepEqual([TOP, BOTTOM, LEFT, RIGHT].map(cursorFor), ["ns-resize", "ns-resize", "ew-resize", "ew-resize"]);
  assert.deepEqual([TOP | LEFT, BOTTOM | RIGHT, TOP | RIGHT, BOTTOM | LEFT].map(cursorFor), ["nwse-resize", "nwse-resize", "nesw-resize", "nesw-resize"]);
});
