// The split view's widths as arithmetic (src/split-widths.ts): who grows and who gives way as the
// room changes, a pane's limits, and what a drag leaves. That the layout draws these is a behavior
// check (split_view.py).
import { test } from "node:test";
import assert from "node:assert/strict";
import { drawnWidths, evenSizes, keptSize, otherSizes, partnerOf, restIndex, weights, widthLimits } from "../src/split-widths.ts";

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
  assert.throws(() => restIndex([{ share: 0.3, minWidth: 200 }, sidebar, { minWidth: 200 }]), /it stands beside/);
});

// Several shares (T3162): three columns, the last takes the rest.
const three = [{ share: 0.5, minWidth: 100 }, { share: 0.3, minWidth: 100 }, { minWidth: 100 }];
const close = (got, want) => {
  assert.deepEqual(Object.keys(got), Object.keys(want), JSON.stringify(got));
  Object.keys(want).forEach((k) => assert.ok(Math.abs(got[k] - want[k]) < 1e-9, `${k}: ${got[k]} for ${want[k]}`));
};
const given = (panes, sizes) => panes.map((p, i) => (sizes[i] === undefined ? p : p.width === undefined ? { ...p, share: sizes[i] } : { ...p, width: sizes[i] }));

test("several shares keep their ratios in every room, and the rest has what they leave of 1", () => {
  assert.deepEqual(drawnWidths(three, 1000).map(Math.round), [500, 300, 200]);
  assert.deepEqual(drawnWidths(three, 2000).map(Math.round), [1000, 600, 400]);
  // Beside a width they divide what it leaves, and the order of the rest does not matter.
  assert.deepEqual(drawnWidths([sidebar, three[0], { minWidth: 100 }, three[1]], 1200).map(Math.round), [200, 500, 200, 300]);
});

test("too narrow for several shares: whoever would be under its least has that, and the others divide the rest", () => {
  assert.deepEqual(drawnWidths(three, 400).map(Math.round), [188, 113, 100]);
  assert.deepEqual(drawnWidths(three, 320).map(Math.round), [120, 100, 100]);
  assert.deepEqual(drawnWidths(three, 200), [100, 100, 100]);
  assert.deepEqual(drawnWidths([sidebar, ...three], 480), [180, 100, 100, 100]);
});

test("a hidden pane among shares leaves its room to the others in their ratio", () => {
  const hidden = three.map((p, i) => (i === 1 ? { ...p, isCollapsed: true } : p));
  assert.deepEqual(drawnWidths(hidden, 700).map(Math.round), [500, 0, 200]);
  assert.equal(partnerOf(hidden, 0), 2);
  assert.equal(partnerOf(three, 0), 1);
});

test("shares that cannot be meant draw something, and a change writes what is seen", () => {
  // 1 or more: scaled down together, and the rest has an equal part, so that none vanishes.
  const over = [{ share: 0.9, minWidth: 100 }, { share: 0.6, minWidth: 100 }, { minWidth: 100 }];
  assert.deepEqual(drawnWidths(over, 900).map(Math.round), [360, 240, 300]);
  assert.deepEqual(drawnWidths([{ share: 1, minWidth: 0 }, { minWidth: 0 }], 900), [450, 450]);
  for (const share of [0, -1, NaN, Infinity]) {
    assert.deepEqual(drawnWidths([{ share, minWidth: 100 }, three[1], { minWidth: 100 }], 1000).map(Math.round), [100, 270, 630]);
  }
  const sizes = { 0: keptSize(over, 0, 900, 400), ...otherSizes(over, 0, 900, 400) };
  assert.deepEqual(drawnWidths(given(over, sizes), 900).map(Math.round), [400, 200, 300]);
});

test("a divider between two shares changes those two, and beside the rest one", () => {
  assert.deepEqual(widthLimits(three, 0, 1000), { width: 500, min: 100, max: 700 });
  assert.deepEqual(widthLimits(three, 1, 1000), { width: 300, min: 100, max: 400 });
  close({ 0: keptSize(three, 0, 1000, 600) }, { 0: 0.6 });
  close(otherSizes(three, 0, 1000, 600), { 1: 0.2 });
  close({ 1: keptSize(three, 1, 1000, 350) }, { 1: 0.35 });
  assert.deepEqual(otherSizes(three, 1, 1000, 350), {});
  assert.deepEqual(otherSizes(keeps, 2, 900, 340), {});
  // With the room holding the rest at its least, the two have together what they had.
  const narrow = drawnWidths(three, 400);
  const a = Math.round(narrow[0] - 40), sizes = { 0: keptSize(three, 0, 400, a), ...otherSizes(three, 0, 400, a) };
  const drawn = drawnWidths(given(three, sizes), 400);
  assert.ok(Math.abs(drawn[0] - a) < 1e-9 && Math.abs(drawn[2] - narrow[2]) < 1e-9 && Math.abs(sizes[0] + sizes[1] - 0.8) < 1e-9, `${drawn}`);
});

test("evened: each of the two beside the divider has half of what they had, and the others stay", () => {
  const even = (panes, before, room) => drawnWidths(given(panes, evenSizes(panes, before, room)), room).map((w) => Math.round(w * 10) / 10);
  close(evenSizes(three, 0, 1000), { 0: 0.4, 1: 0.4 });
  assert.deepEqual(even(three, 0, 1000), [400, 400, 200]);
  // Beside the rest, which counts as a pane by share.
  assert.deepEqual(even(three, 1, 1000), [500, 250, 250]);
  // A least width is as near as it gets.
  assert.deepEqual(even([{ share: 0.6, minWidth: 400 }, { share: 0.2, minWidth: 100 }, { minWidth: 100 }], 0, 750), [400, 200, 150]);
  // Beside a pane with a width nothing changes, and so where they are equal or none is shown after.
  for (const [panes, before] of [[keeps, 0], [keeps, 1], [lastGrows, 1], [[{ share: 0.5, minWidth: 100 }, { minWidth: 100 }], 0], [[{ minWidth: 100 }, { share: 0.2, minWidth: 100, isCollapsed: true }], 0]]) {
    assert.deepEqual(evenSizes(panes, before, 1000), {});
  }
});
