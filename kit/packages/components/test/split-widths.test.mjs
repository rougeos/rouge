// The split view's widths as arithmetic (src/split-widths.ts): who grows and who gives way as the
// room changes, a pane's limits, and what a drag leaves. That the layout draws these is a behavior
// check (split_view.py).
import { test } from "node:test";
import assert from "node:assert/strict";
import { drawnWidths, keptSize, restIndex, widthLimits } from "../src/split-widths.ts";

// The owner's three cases (2026-12-28, T822), with a sidebar each.
const sidebar = { width: 200, minWidth: 160 };
const keeps = [sidebar, { minWidth: 260 }, { width: 300, minWidth: 200 }];
const ratio = [sidebar, { minWidth: 300 }, { share: 0.4, minWidth: 260 }];
const lastGrows = [sidebar, { width: 320, minWidth: 220, maxWidth: 480 }, { minWidth: 300 }];

test("with room: a width stays, a share keeps the ratio, and what is left goes to the one that says neither", () => {
  assert.deepEqual([900, 1000, 1400].map((w) => drawnWidths(keeps, w)), [[200, 400, 300], [200, 500, 300], [200, 900, 300]]);
  assert.deepEqual([950, 1200].map((w) => drawnWidths(ratio, w)), [[200, 450, 300], [200, 600, 400]]);
  assert.deepEqual([900, 1400].map((w) => drawnWidths(lastGrows, w)), [[200, 320, 380], [200, 320, 880]]);
});

test("too narrow: what divides the rest first, each to its least, then the widths, the last one first", () => {
  assert.deepEqual([740, 680, 640, 600].map((w) => drawnWidths(keeps, w)), [[200, 260, 280], [200, 260, 220], [180, 260, 200], [160, 260, 200]]);
  assert.deepEqual([820, 760, 740].map((w) => drawnWidths(ratio, w)), [[200, 360, 260], [200, 300, 260], [180, 300, 260]]);
  assert.deepEqual([800, 700].map((w) => drawnWidths(lastGrows, w)), [[200, 300, 300], [180, 220, 300]]);
});

test("a hidden pane's room goes to what grows, in the ratio", () => {
  const hide = (panes, i) => panes.map((p, k) => (k === i ? { ...p, isCollapsed: true } : p));
  assert.deepEqual(drawnWidths(hide(keeps, 0), 900), [0, 600, 300]);
  assert.deepEqual(drawnWidths(hide(keeps, 2), 680), [200, 480, 0]);
  assert.deepEqual(drawnWidths(hide(ratio, 0), 1000), [0, 600, 400]);
  assert.deepEqual(drawnWidths(hide(ratio, 2), 1000), [200, 800, 0]);
});

test("a pane grows by what those that take the rest can spare, and never past its own limit", () => {
  assert.deepEqual(widthLimits(keeps, 2, 900), { width: 300, min: 200, max: 440 });
  assert.deepEqual(widthLimits(keeps, 2, 680), { width: 220, min: 200, max: 220 });
  assert.deepEqual(widthLimits(ratio, 0, 1200), { width: 200, min: 160, max: 640 });
  assert.deepEqual(widthLimits(ratio, 2, 1200), { width: 400, min: 260, max: 700 });
  assert.deepEqual(widthLimits(lastGrows, 1, 2000), { width: 320, min: 220, max: 480 });
});

test("what a drag leaves is given back as the same width, in every room", () => {
  assert.equal(keptSize(keeps, 2, 900, 340.4), 340);
  for (let room = 760; room <= 2400; room += 7) {
    const { min, max } = widthLimits(ratio, 2, room);
    for (const width of [min, Math.floor((min + max) / 2), Math.floor(max)]) {
      const share = keptSize(ratio, 2, room, width);
      const again = drawnWidths(ratio.map((p, i) => (i === 2 ? { ...p, share } : p)), room)[2];
      assert.ok(Math.abs(again - width) < 1e-6, `${width} in ${room}: ${again}`);
    }
  }
});

test("held at its least by the room, a share is what is seen at the release", () => {
  // 0.4 of 600 is 240, and the pane is drawn 260: 20 more is 280, and not 260.
  const share = keptSize(ratio, 2, 800, widthLimits(ratio, 2, 800).width + 20);
  assert.deepEqual(drawnWidths([sidebar, ratio[1], { ...ratio[2], share }], 800), [200, 320, 280]);
});

test("what cannot be meant is refused in words", () => {
  assert.throws(() => restIndex([sidebar, { width: 300, minWidth: 200 }]), /exactly one pane .* Here 0 have neither/);
  assert.throws(() => restIndex([{ minWidth: 200 }, { minWidth: 200 }]), /Here 2 have neither/);
  assert.throws(() => restIndex([{ share: 0.3, minWidth: 200 }, { minWidth: 200 }, { share: 0.3, minWidth: 200 }]), /one pane at most has a share/);
  assert.throws(() => restIndex([{ share: 0.3, minWidth: 200 }, sidebar, { minWidth: 200 }]), /it stands beside/);
});
