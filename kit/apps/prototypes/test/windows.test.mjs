// The window animations' arithmetic (T146, windows/motion.ts): the springs, the plans and where
// the window's edges are at a held point. The page and its behaviour check rest on these numbers.
import { test } from "node:test";
import assert from "node:assert/strict";
import { defaultSettings, edges, plan, planSettle, scrubPose, springAt, settleTime, stretchFor, turnedBack } from "../windows/motion.ts";

const G = { w: 600, h: 380, icon: 48, dock: [-81, 262] };
const near = (a, b, eps, what) => assert.ok(Math.abs(a - b) <= eps, `${what}: ${a} against ${b}`);

test("springs are SwiftUI's: critically damped at bounce 0, overshooting above", () => {
  near(springAt([0.5, 0], 0.5), 1 - Math.exp(-2 * Math.PI) * (1 + 2 * Math.PI), 1e-9, "at its duration");
  assert.ok(Math.max(...Array.from({ length: 100 }, (_, i) => springAt([0.3, 0.1], i * 0.006))) > 1, "a bounce of 0.1 overshoots");
  assert.ok(settleTime([0.3, 0]) > 0.3 && settleTime([0.3, 0]) < 0.6, "a 0.3 s spring settles within 0.6 s");
});

test("Top first (tilt), opening: the top edge is home before the bottom edge", () => {
  const s = defaultSettings("top");
  const p = plan(s, "open", G);
  assert.equal(p.hidden.pivot, "top");
  assert.equal(p.hidden.rotx, -6);
  assert.ok(p.springs.tilt[0] > p.springs.travel[0], "the tilt is the slower spring");
  // At the start: the icon's size, at the icon.
  const e0 = edges(scrubPose(s, "open", G, 0), G, s.perspective);
  near(e0.top.w, 48, 1, "the start's top edge is the icon's width");
  // Halfway: the top edge is within 3% of the window's height of its place, the bottom edge
  // further off, and the bottom edge narrower than the top edge (tipped away).
  const mid = scrubPose(s, "open", G, 0.5);
  const e = edges(mid, G, s.perspective);
  assert.ok(Math.abs(e.top.y) < Math.abs(e.bottom.y), `top ${e.top.y} nearer home than bottom ${e.bottom.y}`);
  assert.ok(e.bottom.w < e.top.w, `bottom ${e.bottom.w} narrower than top ${e.top.w}`);
  assert.ok(mid.rotx < 0, "still tilted at 0.5");
  // At 1: at rest.
  const e1 = edges(scrubPose(s, "open", G, 1), G, s.perspective);
  assert.deepEqual([e1.top.y, e1.bottom.y, e1.top.w, e1.bottom.w], [0, 0, 600, 600]);
});

test("Top first (tilt), closing: the top edge leaves first, about the bottom edge", () => {
  const s = defaultSettings("top");
  const p = plan(s, "close", G);
  assert.equal(p.hidden.pivot, "bottom");
  assert.ok(p.hidden.rotx > 0);
  assert.ok(p.springs.tilt[0] < p.springs.travel[0], "the tilt is the quicker spring");
});

test("Top first (stretch) puts the far edge where the tilt does, with no narrowing", () => {
  const s = defaultSettings("stretch");
  const p = plan(s, "open", G);
  assert.equal(p.hidden.rotx, 0);
  near(p.hidden.sy, stretchFor(6, G.h, s.perspective), 1e-12, "the stretch");
  const tilt = edges({ ...p.hidden, rotx: -6, sy: 1, scale: 1, dx: 0, dy: 0 }, G, s.perspective);
  const stretch = edges({ ...p.hidden, scale: 1, dx: 0, dy: 0 }, G, s.perspective);
  near(stretch.bottom.y, tilt.bottom.y, 1e-6, "bottom edge height");
  near(stretch.bottom.w, 600, 1e-9, "the stretch keeps the width");
  const t = plan(defaultSettings("top"), "open", G);
  assert.deepEqual(p.springs, t.springs, "the same timings");
});

test("a turn back keeps the opening's pivot and ends invisible", () => {
  const s = { ...defaultSettings("glide") };
  const back = turnedBack(plan(s, "open", G));
  assert.equal(back.pivot, "top");
  assert.equal(back.opacity, 0);
});

test("reduced motion is a short fade and nothing else", () => {
  for (const kind of ["fade", "top", "stretch", "glide", "dock"]) {
    const s = { ...defaultSettings(kind), reduce: true };
    for (const dir of ["open", "close"]) {
      const p = plan(s, dir, G);
      assert.deepEqual({ ...p.hidden, opacity: 1 }, { opacity: 1, dx: 0, dy: 0, scale: 1, rotx: 0, sy: 1, pivot: "top" }, `${kind} ${dir}`);
      assert.deepEqual([p.springs.travel, p.springs.zoom, p.springs.tilt], [null, null, null]);
      near(planSettle(p), 0.15 * 1.47, 0.05, "about 0.2 s");
    }
  }
});

test("slow motion stretches every spring", () => {
  const a = plan(defaultSettings("top"), "open", G), b = plan({ ...defaultSettings("top"), slow: 10 }, "open", G);
  near(b.springs.tilt[0], a.springs.tilt[0] * 10, 1e-9, "tilt");
  near(planSettle(b), planSettle(a) * 10, 0.05, "settle");
});
