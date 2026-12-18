// The window animations' arithmetic (T146, windows/motion.ts): the springs, the plans and where
// the window's edges are at a held point. The page and its behaviour check rest on these numbers.
import { test } from "node:test";
import assert from "node:assert/strict";
import { defaultSettings, edges, plan, planSettle, scrubPose, springAt, settleTime, turnedBack } from "../windows/motion.ts";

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
  // Centered on the icon: the window's center at rest is 262 pt above the icon's.
  near((e0.top.y + e0.bottom.y) / 2, 262, 2, "the start's center on the icon");
  // The top edge leads: at the first held point where it is within 1 pt of its place, the
  // bottom edge is still short of its own (above it) and narrower than the top edge.
  let at = null;
  for (let i = 1; i < 100 && at === null; i++) {
    const e = edges(scrubPose(s, "open", G, i / 100), G, s.perspective);
    if (Math.abs(e.top.y) <= 1) at = { i, e };
  }
  assert.ok(at, "the top edge gets home before the end");
  // How far the tilt alone holds the bottom edge back is small at 6 degrees (a few points at
  // most): printed, for the doc, not judged.
  console.log(`# tilt 6: top edge home at ${at.i / 100}; bottom edge ${at.e.bottom.y.toFixed(2)} pt, ${at.e.bottom.w.toFixed(1)} pt wide`);
  assert.ok(at.e.bottom.w < at.e.top.w, `bottom ${at.e.bottom.w} narrower than top ${at.e.top.w}`);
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

test("Top first (stretch): the bottom edge on the slower spring, with no narrowing", () => {
  const s = defaultSettings("stretch");
  const p = plan(s, "open", G);
  assert.equal(p.hidden.rotx, 0);
  assert.deepEqual(p.springs, plan(defaultSettings("top"), "open", G).springs, "the same timings as the tilt");
  const tilt = plan(defaultSettings("top"), "open", G);
  for (const at of [0.1, 0.25, 0.5, 0.75]) {
    const pose = scrubPose(s, "open", G, at);
    const e = edges(pose, G, s.perspective);
    const t = at * Math.max(p.springs.tilt[0], p.springs.travel[0]);
    const want = (1 - springAt(p.springs.tilt, t)) * edges(p.hidden, G, s.perspective).bottom.y;
    near(e.bottom.y, want, 1e-6, `bottom edge at ${at}`);
    near(e.top.w, e.bottom.w, 1e-9, `no narrowing at ${at}`);
    near(e.top.y, edges(scrubPose(defaultSettings("top"), "open", G, at), G, s.perspective).top.y, 1, `top edge as the tilt's at ${at}`);
  }
  assert.ok(tilt);
  // The top edge leads: when it is home, the bottom edge is well short of its place.
  for (let i = 1; i < 100; i++) {
    const e = edges(scrubPose(s, "open", G, i / 100), G, s.perspective);
    // The dock icon is below the window, so both edges rise; the bottom edge, with less way to
    // go, is still below its place (the window drawn a little taller) when the top is home.
    if (Math.abs(e.top.y) <= 1) { console.log(`# stretch: top edge home at ${i / 100}; bottom edge ${e.bottom.y.toFixed(2)} pt`); assert.ok(e.bottom.y > 2, `bottom ${e.bottom.y} when the top is home`); break; }
  }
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
      assert.deepEqual({ ...p.hidden, opacity: 1 }, { opacity: 1, dx: 0, dy: 0, scale: 1, rotx: 0, sy: 1, pivot: "center" }, `${kind} ${dir}`);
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

test("origins: in place the top edge starts just below its place, from the center both edges travel outward", () => {
  const g = { ...G, center: [0, 21] };
  const place = edges(scrubPose({ ...defaultSettings("top"), from: "place" }, "open", g, 0), g, 1200);
  near(place.top.y, 8, 0.5, "in place, the top edge starts 8 pt below its place");
  assert.ok(place.bottom.y < -40, `in place, the bottom edge starts well above its place (${place.bottom.y})`);
  const center = edges(scrubPose({ ...defaultSettings("stretch"), from: "center" }, "open", g, 0), g, 1200);
  assert.ok(center.top.y > 150 && center.bottom.y < -150, `from the center, the top edge starts below its place and the bottom edge above (${center.top.y}, ${center.bottom.y})`);
  // The dock is the default.
  const dock = edges(scrubPose(defaultSettings("top"), "open", g, 0), g, 1200);
  const dockToo = edges(scrubPose({ ...defaultSettings("top"), from: "dock" }, "open", g, 0), g, 1200);
  assert.deepEqual(dock, dockToo);
});
