// The resize areas entry's port of the compositor's rule (resize-areas/grips.ts; T448), held to
// desktop/compositor/src/grips.rs by replaying that file's own unit tests here: the same cases,
// the same points and the same expected parts, each test named after its Rust twin. When
// grips.rs's tests change, these change with them.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import {
  BOTTOM, DEFAULT_GRIPS, LEFT, RIGHT, TOP, grip, newGrips, sdContinuous, setGripsLine,
} from "../resize-areas/grips.ts";

// A window of 300 by 200 at (100, 100), as most checks use.
const X0 = 100, Y0 = 100, W = 300, H = 200;
const X1 = X0 + W, Y1 = Y0 + H;
// The design's window radius (FRAME_RADIUS, the kit's WINDOW_RADIUS).
const R = 18;
const D = DEFAULT_GRIPS;

const rect = (x, y, w, h) => ({ x, y, w, h });
const win = () => rect(X0, Y0, W, H);
const pt = (x, y) => ({ x, y });
const E = (edges) => ({ kind: "edges", edges });
const BAR = { kind: "bar" };

// A shaped window: no bar, resizable.
const shaped = (r, x, y) => grip(D, win(), r, undefined, true, pt(x, y));
// A server-framed window: the frame is `win()`, its bar the top 28.
const framed = (x, y) => grip(D, win(), R, rect(X0, Y0, W, 28), true, pt(x, y));
// The rounded outline's signed distance at a point of `win()`.
const sd = (r, x, y) => sdContinuous(x - X0 - W / 2, y - Y0 - H / 2, W / 2, H / 2, r);
// Where the continuous curve of radius r crosses a corner's diagonal, from the rectangle's corner
// on each axis.
const cross = (r) => 1.25 * r * (1 - 2 ** (-1 / 2 ** 1.5));
const contains = (lo, hi, v) => lo <= v && v <= hi;

// The four corners: the rectangle's corner, the direction into the window along x and y, and the
// diagonal's edges.
const CORNERS = [
  [[X0, Y0], [1, 1], TOP | LEFT],
  [[X1, Y0], [-1, 1], TOP | RIGHT],
  [[X1, Y1], [-1, -1], BOTTOM | RIGHT],
  [[X0, Y1], [1, -1], BOTTOM | LEFT],
];
// Each edge's middle: a point on it, the way into the window, its bit.
const MIDDLES = [
  [[X0, Y0 + H / 2], [1, 0], LEFT],
  [[X1, Y0 + H / 2], [-1, 0], RIGHT],
  [[X0 + W / 2, Y0], [0, 1], TOP],
  [[X0 + W / 2, Y1], [0, -1], BOTTOM],
];

test("the_band_along_an_edge", () => {
  for (const [[ex, ey], [dx, dy], bit] of MIDDLES) {
    const at = (depth) => [ex + dx * depth, ey + dy * depth];
    for (const depth of [-D.out + 0.25, -2, -0.25, 0.25, 1.5, D.inside - 0.25]) {
      const [x, y] = at(depth);
      assert.deepEqual(shaped(R, x, y), E(bit), `shaped, ${depth} in from edge ${bit}`);
      assert.deepEqual(framed(x, y), E(bit), `framed, ${depth} in from edge ${bit}`);
    }
    const [x, y] = at(D.inside + 0.25);
    assert.equal(shaped(R, x, y), undefined, `shaped, past the band inside edge ${bit}`);
    assert.deepEqual(framed(x, y), bit === TOP ? BAR : undefined, `framed, past the band inside edge ${bit}`);
    for (const depth of [-D.out - 0.25, -5, -8]) {
      const [x, y] = at(depth);
      assert.equal(shaped(R, x, y), undefined, `shaped, ${-depth} out of edge ${bit} is no grip`);
      assert.equal(framed(x, y), undefined, `framed, ${-depth} out of edge ${bit} is no grip`);
    }
  }
});

test("five_points_outside_is_no_grip", () => {
  for (let t = 0; t <= 60; t++) {
    const f = t / 60;
    for (const [x, y] of [[X0 - 5, Y0 + f * H], [X1 + 5, Y0 + f * H], [X0 + f * W, Y0 - 5], [X0 + f * W, Y1 + 5]]) {
      assert.equal(shaped(R, x, y), undefined, `shaped, ${x},${y}`);
      assert.equal(framed(x, y), undefined, `framed, ${x},${y}`);
      assert.equal(shaped(10, x, y), undefined, `shaped r 10, ${x},${y}`);
    }
  }
});

test("the_notch_is_the_diagonal", () => {
  for (const r of [10, R]) {
    for (const [[cx, cy], [dx, dy], want] of CORNERS) {
      for (const k of [0.02, 0.3, 0.6, 0.95]) {
        const t = k * cross(r);
        const [x, y] = [cx + dx * Math.max(t, 0.01), cy + dy * Math.max(t, 0.01)];
        assert.ok(sd(r, x, y) > 0, `${x},${y} is in the notch`);
        assert.deepEqual(shaped(r, x, y), E(want), `shaped r ${r}, the notch at ${x},${y}`);
        if (r === R) {
          assert.deepEqual(framed(x, y), E(want), `framed, the notch at ${x},${y}`);
        }
      }
    }
  }
  // The tip itself, at the top-left: the rectangle's corner point.
  assert.deepEqual(shaped(R, X0, Y0), E(TOP | LEFT));
});

test("across_the_curve", () => {
  for (const r of [10, R]) {
    const reach = Math.max(1.25 * r, D.corner_min);
    for (const [[cx, cy], [dx, dy], want] of CORNERS) {
      const seen = [0, 0, 0, 0];
      const n = 64;
      for (let i = 0; i < n; i++) {
        for (let j = 0; j < n; j++) {
          // From `out` outside the rectangle to `reach` in.
          const a = -D.out + ((i + 0.5) * (reach + D.out)) / n;
          const b = -D.out + ((j + 0.5) * (reach + D.out)) / n;
          const [x, y] = [cx + dx * a, cy + dy * b];
          const d = sd(r, x, y);
          if (Math.abs(d + D.corner_inside) < 1e-6 || Math.abs(d - D.out) < 1e-6) {
            continue;
          }
          const notch = a >= 0 && b >= 0 && d > 0;
          const got = shaped(r, x, y);
          if (notch || contains(-D.corner_inside, D.out, d)) {
            seen[d > 0 ? 1 : 0]++;
            assert.deepEqual(got, E(want), `r ${r}: ${a},${b} in from the corner (d ${d})`);
          } else {
            seen[2 + (d > 0 ? 1 : 0)]++;
            assert.equal(got, undefined, `r ${r}: ${a},${b} in from the corner (d ${d}) is no grip`);
          }
        }
      }
      assert.ok(seen.every((s) => s > 20), `r ${r}: each side of each limit sampled: ${seen}`);
    }
  }
});

test("the_reach_along_each_edge", () => {
  for (const [r, reach] of [[R, 22.5], [10, 12.5], [4, 12], [0, 12]]) {
    for (const [[cx, cy], [dx, dy], want] of CORNERS) {
      const sideX = dx > 0 ? LEFT : RIGHT;
      const sideY = dy > 0 ? TOP : BOTTOM;
      for (const depth of [-3.5, -1, 1, 2.5]) {
        const x = cx + dx * depth;
        const alongY = (l) => cy + dy * l;
        assert.deepEqual(shaped(r, x, alongY(reach - 0.5)), E(want), `r ${r}: ${depth} in from the side, ${reach - 0.5} along`);
        assert.deepEqual(shaped(r, x, alongY(reach + 0.5)), E(sideX), `r ${r}: ${depth} in from the side, ${reach + 0.5} along`);
        const y = cy + dy * depth;
        const alongX = (l) => cx + dx * l;
        assert.deepEqual(shaped(r, alongX(reach - 0.5), y), E(want), `r ${r}: ${depth} in from the top or bottom, ${reach - 0.5} along`);
        assert.deepEqual(shaped(r, alongX(reach + 0.5), y), E(sideY), `r ${r}: ${depth} in from the top or bottom, ${reach + 0.5} along`);
      }
    }
  }
});

test("inside_past_the_band_is_the_windows", () => {
  for (const [[cx, cy], [dx, dy]] of CORNERS) {
    const deep = cross(R) + (D.corner_inside + 0.5) / Math.SQRT2;
    const [x, y] = [cx + dx * deep, cy + dy * deep];
    assert.ok(Math.abs(sd(R, x, y) + D.corner_inside + 0.5) < 0.3, `${x},${y}: ${sd(R, x, y)}`);
    assert.equal(shaped(R, x, y), undefined, `shaped, ${D.corner_inside + 0.5} inside the curve at ${x},${y}`);
  }
  assert.equal(shaped(R, X0 + 3.5, 200), undefined);
  assert.equal(shaped(R, 250, Y1 - 3.5), undefined);
});

// The explicit cases of grips.rs's tests, as a table: [the test, the call, the point, the part].
const S = (r) => (p) => grip(D, win(), r, undefined, true, p);
const F = (p) => grip(D, win(), R, rect(X0, Y0, W, 28), true, p);
const MAXIMIZED = (radius, bar) => (p) => grip(D, win(), radius, bar, false, p);
const SMALL = (p) => grip(D, rect(0, 0, 16, 16), R, undefined, true, p);
const FLUSH = (p) => grip(D, rect(0, 100, 300, 200), R, undefined, true, p);
const AT = (rc) => (p) => grip(D, rc, R, undefined, true, p);
const WITH = (g) => (p) => grip(g, win(), R, undefined, true, p);
const WITH0 = (g) => (p) => grip(g, win(), 0, undefined, true, p);
const BAR_RECT = rect(X0, Y0, W, 28);
const DEEP = cross(R) + 4 / Math.SQRT2;
const MID = Y0 + H / 2;
const CASES = [
  ["a_framed_window", F, [250, Y0 + 2], E(TOP)],
  ["a_framed_window", F, [250, Y0 + 3.5], BAR],
  ["a_framed_window: the corner's square, inside the curve", F, [X0 + 8, Y0 + 5], E(TOP | LEFT)],
  ["a_framed_window: the corner's square, inside the curve", F, [X1 - 8, Y0 + 5], E(TOP | RIGHT)],
  ["a_framed_window: the bar past the corner's diagonal", F, [X0 + 16, Y0 + 16], BAR],
  ["a_framed_window", F, [250, Y0 + 10], BAR],
  ["a_framed_window: the content", F, [250, Y0 + 100], undefined],
  ["a_framed_window: the bottom notch is not the content's", F, [X0 + 1, Y1 - 1], E(BOTTOM | LEFT)],
  ["a_framed_window", F, [X0 - 3, 200], E(LEFT)],
  ["a_framed_window", F, [X0 + 2, 200], E(LEFT)],
  ["a_framed_window", F, [250, Y1 + 3], E(BOTTOM)],
  ...[[X0 + 0.5, Y0 + 0.5], [250, Y0 + 1], [X0 + 10, Y0 + 2], [X1 - 0.5, Y0 + 0.5]].map((p) =>
    ["a_maximized_window_has_no_grips: the bar", MAXIMIZED(0, BAR_RECT), p, BAR]),
  ...[[X0 - 3, 200], [X0 + 1, 200], [250, Y1 + 3], [X0 - 3, Y0 - 3], [X0 + 0.5, Y1 - 0.5], [250, 200]].flatMap((p) => [
    ["a_maximized_window_has_no_grips: nothing", MAXIMIZED(0, BAR_RECT), p, undefined],
    ["a_maximized_window_has_no_grips: a shaped one, nothing", MAXIMIZED(R, undefined), p, undefined],
  ]),
  ["a_small_window: its middle is the window's", SMALL, [8, 8], undefined],
  ["a_small_window: its notch", SMALL, [0.5, 0.5], E(TOP | LEFT)],
  ["a_small_window", SMALL, [4, -2], E(TOP | LEFT)],
  ["a_small_window", SMALL, [12, -2], E(TOP | RIGHT)],
  ["a_small_window", SMALL, [-2, 12], E(BOTTOM | LEFT)],
  ["a_small_window", SMALL, [15.5, 15.5], E(BOTTOM | RIGHT)],
  ["a_corner_at_the_screens_corner", AT(rect(0, 0, 300, 200)), [0, 0], E(TOP | LEFT)],
  ["a_corner_at_the_screens_corner", AT(rect(980, 0, 300, 200)), [1280 - 0.01, 0], E(TOP | RIGHT)],
  ["a_corner_at_the_screens_corner", AT(rect(980, 600, 300, 200)), [1280 - 0.01, 800 - 0.01], E(BOTTOM | RIGHT)],
  ["a_corner_at_the_screens_corner", AT(rect(0, 600, 300, 200)), [0, 800 - 0.01], E(BOTTOM | LEFT)],
  ...[140, 200, 260].flatMap((y) => [0, 1, 2.5].map((x) => ["a_window_flush_with_the_screens_edge", FLUSH, [x, y], E(LEFT)])),
  ["the_values_move_the_lines: out 8", WITH({ ...D, out: 8 }), [X0 - 7.5, MID], E(LEFT)],
  ["the_values_move_the_lines: out 4", WITH(D), [X0 - 7.5, MID], undefined],
  ["the_values_move_the_lines: inside 0, the window's at once", WITH({ ...D, inside: 0 }), [X0 + 0.5, MID], undefined],
  ["the_values_move_the_lines: inside 0", WITH({ ...D, inside: 0 }), [X0 - 0.5, MID], E(LEFT)],
  ["the_values_move_the_lines: inside 6", WITH({ ...D, inside: 6 }), [X0 + 5.5, MID], E(LEFT)],
  ["the_values_move_the_lines: 4 inside the curve", WITH(D), [X0 + DEEP, Y0 + DEEP], E(TOP | LEFT)],
  ["the_values_move_the_lines: corner_inside 2, 4 inside the curve is the window's", WITH({ ...D, corner_inside: 2 }), [X0 + DEEP, Y0 + DEEP], undefined],
  ["the_values_move_the_lines: corner_reach 30", WITH({ ...D, corner_reach: 30 }), [X0 + 29.5, Y0 - 1], E(TOP | LEFT)],
  ["the_values_move_the_lines: corner_reach the curve", WITH(D), [X0 + 29.5, Y0 - 1], E(TOP)],
  ["the_values_move_the_lines: corner_min 20, radius 0", WITH0({ ...D, corner_min: 20 }), [X0 + 19.5, Y0 - 1], E(TOP | LEFT)],
  ["the_values_move_the_lines: corner_min 12, radius 0", WITH0(D), [X0 + 19.5, Y0 - 1], E(TOP)],
];

test("the explicit cases: a_framed_window, a_maximized_window_has_no_grips, a_small_window, a_corner_at_the_screens_corner, a_window_flush_with_the_screens_edge, the_values_move_the_lines", () => {
  for (const [name, call, [x, y], want] of CASES) {
    assert.deepEqual(call(pt(x, y)), want, `${name}: ${x},${y}`);
  }
  assert.equal(CASES.length, 57);
});

test("every_size", () => {
  for (const [w, h] of [[1, 1], [2, 3], [5, 40], [16, 16], [19, 21], [20, 200], [40, 40], [64, 30], [300, 200]]) {
    for (const r of [0, 4, 10, R, 32]) {
      const rc = rect(50, 50, w, h);
      const [x0, y0, x1, y1] = [50, 50, 50 + w, 50 + h];
      const [hx, hy] = [w / 2, h / 2];
      const rr = Math.min(r, Math.min(hx, hy));
      const m = Math.min(hx, hy);
      const span = rr >= m ? m : Math.min(1.25 * rr, m);
      const reach = (side) => Math.max(Math.min(Math.max(1.25 * rr, D.corner_min), side / 3), span);
      const [rx, ry] = [reach(w), reach(h)];
      const n = 4;
      const [sx, sy] = [(w + 20) * n, (h + 20) * n];
      for (let i = 0; i < sx; i++) {
        for (let j = 0; j < sy; j++) {
          const [x, y] = [x0 - 10 + (i + 0.37) / n, y0 - 10 + (j + 0.61) / n];
          const inRect = x >= x0 && x < x1 && y >= y0 && y < y1;
          const d = sdContinuous(x - x0 - hx, y - y0 - hy, hx, hy, rr);
          const corner = (x < x0 + rx || x >= x1 - rx) && (y < y0 + ry || y >= y1 - ry);
          const near = (v) => Math.abs(d - v) < 1e-6;
          if (near(0) || near(D.out) || near(-D.inside) || near(-D.corner_inside)) {
            continue;
          }
          const want = corner ? contains(-D.corner_inside, D.out, d) || (inRect && d > 0) : contains(-D.inside, D.out, d);
          const got = grip(D, rc, r, undefined, true, pt(x, y));
          const where = `${w}x${h} r ${r}: ${x},${y} (d ${d})`;
          if (got === undefined) {
            assert.ok(!want, `${where} should be a grip`);
            continue;
          }
          assert.equal(got.kind, "edges", where);
          const e = got.edges;
          assert.ok(want, `${where} is a grip (${e}) and should not be`);
          assert.ok(e !== 0, `${where}: no edge`);
          assert.ok((e & (LEFT | RIGHT)) !== (LEFT | RIGHT) && (e & (TOP | BOTTOM)) !== (TOP | BOTTOM), `${where}: ${e}`);
          assert.ok(x >= x0 || (e & LEFT) !== 0, `${where} left of it: ${e}`);
          assert.ok(x < x1 || (e & RIGHT) !== 0, `${where} right of it: ${e}`);
          assert.ok(y >= y0 || (e & TOP) !== 0, `${where} above it: ${e}`);
          assert.ok(y < y1 || (e & BOTTOM) !== 0, `${where} below it: ${e}`);
        }
      }
    }
  }
});

test("values_out_of_range_are_refused", () => {
  assert.deepEqual(newGrips(4, 3, 6, undefined, 12), D);
  assert.equal(typeof newGrips(0, 0, 0, 0, 0), "object");
  for (const [g, name] of [
    [newGrips(-1, 3, 6, undefined, 12), "out"],
    [newGrips(16.5, 3, 6, undefined, 12), "out"],
    [newGrips(4, 12.5, 6, undefined, 12), "inside"],
    [newGrips(4, 3, NaN, undefined, 12), "corner_inside"],
    [newGrips(4, 3, 6, 65, 12), "corner_reach"],
    [newGrips(4, 3, 6, undefined, -2), "corner_min"],
  ]) {
    assert.ok(typeof g === "string" && g.startsWith(name), `${name}: ${JSON.stringify(g)}`);
  }
});

// Read from the framework's own sources, as the Rust test reads them.
test("our_controls_keep_their_presses", () => {
  const read = (path) => readFileSync(new URL(path, import.meta.url), "utf8");
  const context = read("../../../packages/components/src/window-context.ts");
  const scale = read("../../../packages/components/src/scale.ts");
  const number = (text, key) => {
    const at = text.indexOf(key);
    assert.ok(at >= 0, `${key} not found in the framework's source`);
    const digits = text.slice(at + key.length).trimStart().match(/^[0-9.]+/);
    assert.ok(digits, `${key}: no number after it`);
    return Number(digits[0]);
  };
  const windowRadius = number(context, "export const WINDOW_RADIUS =");
  const inset = number(context, "export const TOOLBAR_INSET =");
  assert.equal(windowRadius, R, "the framework's window radius is the frame's");
  let least = Infinity;
  for (const size of ["small: {", "regular: {", "large: {"]) {
    const at = scale.indexOf(size);
    assert.ok(at >= 0, `${size} not found in scale.ts`);
    const end = scale.indexOf("}", at);
    const line = scale.slice(at, end < 0 ? scale.length : end);
    const [height, radius] = [number(line, "height:"), number(line, "radius:")];
    const bar = height + 2 * inset;
    const shapes = [[[X1 - inset - height, Y0 + inset], [height, height], radius], [[X0 + bar / 2 - 6, Y0 + bar / 2 - 6], [12, 12], 6]];
    for (const [[sx, sy], [sw, sh], sr] of shapes) {
      const n = 96;
      for (let i = 0; i <= n; i++) {
        for (let j = 0; j <= n; j++) {
          const [x, y] = [sx + (sw * i) / n, sy + (sh * j) / n];
          if (sdContinuous(x - sx - sw / 2, y - sy - sh / 2, sw / 2, sh / 2, sr) > 0) {
            continue;
          }
          least = Math.min(least, -sd(R, x, y) - Math.max(D.corner_inside, D.inside));
          assert.equal(shaped(R, x, y), undefined, `${size} a control's point ${x},${y} (${-sd(R, x, y)} inside the window) is under a grip`);
        }
      }
    }
  }
  assert.ok(least > 1, `our controls are ${least} points clear of the corner's diagonal`);
});

// Not of grips.rs: the line the entry shows, in the form control.rs's `set_grips` reads.
test("the control socket's line", () => {
  assert.equal(setGripsLine(D), '{"cmd": "set_grips", "out": 4, "inside": 3, "corner_inside": 6, "corner_reach": "curve", "corner_min": 12}');
  const line = setGripsLine({ ...D, out: 5.5, corner_reach: 30 });
  assert.equal(line, '{"cmd": "set_grips", "out": 5.5, "inside": 3, "corner_inside": 6, "corner_reach": 30, "corner_min": 12}');
  // One JSON object, as the socket reads a line.
  assert.deepEqual(JSON.parse(line), { cmd: "set_grips", out: 5.5, inside: 3, corner_inside: 6, corner_reach: 30, corner_min: 12 });
});
