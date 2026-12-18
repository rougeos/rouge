// The window animations' arithmetic (T146, windows/motion.ts): the springs, the plans and where
// the window's edges are at a held point. The page and its behaviour check rest on these numbers.
import { test } from "node:test";
import { readFileSync } from "node:fs";
import assert from "node:assert/strict";
import { bezierAt, defaultFade, defaultSettings, describe, edges, fadeAt, plan, planSettle, scrubPose, scrubSpan, springAt, settleTime, turnedBack } from "../windows/motion.ts";
import { GEOMETRY } from "../windows/layout.ts";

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

// The opacity set from the page (T183).

// Today's held poses with nothing touched, taken from main before T183: what the owner has seen,
// which nothing may change unless a control is moved (the behaviour check reads them too).
const TODAY = JSON.parse(readFileSync(new URL("./window-motion-today.json", import.meta.url), "utf8"));

test("untouched, every kind holds the poses it held before the opacity's controls", () => {
  const r = (x) => +x.toFixed(4) + 0;
  for (const [name, want] of Object.entries(TODAY.poses)) {
    const [kind, dir] = name.split(" ");
    const got = TODAY.holds.map((h) => { const p = scrubPose(defaultSettings(kind), dir, GEOMETRY, h); return [p.opacity, p.dx, p.dy, p.scale, p.rotx, p.sy].map(r); });
    assert.deepEqual(got, want, name);
  }
});

test("a kind's own fade, set from the page, plans exactly as untouched", () => {
  for (const kind of ["fade", "top", "stretch", "glide", "dock"]) for (const dir of ["open", "close"]) for (const slow of [1, 5, 10]) {
    const s = { ...defaultSettings(kind), slow };
    const set = { ...s, [dir === "open" ? "openFade" : "closeFade"]: defaultFade(s, dir, GEOMETRY) };
    assert.deepEqual(plan(set, dir, GEOMETRY), plan(s, dir, GEOMETRY), `${kind} ${dir} ${slow}x`);
  }
  // The kinds' own: from 0 (Glide's opening from 0.4), on a spring of a share of the movement.
  near(defaultFade(defaultSettings("top"), "open", GEOMETRY).duration, 0.09, 1e-9, "Top first opens its fade in 0.3 of 300 ms");
  assert.equal(defaultFade(defaultSettings("glide"), "open", GEOMETRY).hidden, 0.4);
  assert.equal(defaultFade(defaultSettings("glide"), "close", GEOMETRY).hidden, 0);
});

test("cubic curves are CSS's", () => {
  for (const x of [0, 0.1, 0.37, 0.5, 0.9, 1]) near(bezierAt([0, 0, 1, 1], x), x, 1e-9, `linear at ${x}`);
  near(bezierAt([0.42, 0, 0.58, 1], 0.5), 0.5, 1e-9, "ease in and out is symmetric");
  near(bezierAt([0.42, 0, 0.58, 1], 0.25) + bezierAt([0.42, 0, 0.58, 1], 0.75), 1, 1e-9, "about its middle");
  assert.ok(bezierAt([0.42, 0, 1, 1], 0.5) < 0.5 && bezierAt([0, 0, 0.58, 1], 0.5) > 0.5, "ease in is late, ease out early");
  // CSS's ease at 0.5 is about 0.8024.
  near(bezierAt([0.25, 0.1, 0.25, 1], 0.5), 0.8024, 1e-3, "ease");
});

test("a stepped fade waits for its delay, then follows its curve; the scrubber holds it", () => {
  const s = { ...defaultSettings("top"), openFade: { hidden: 0.2, delay: 0.1, duration: 0.2, curve: "linear", points: [0.25, 0.1, 0.25, 1] } };
  const p = plan(s, "open", GEOMETRY);
  assert.equal(p.springs.fade, null, "not on the renderer's spring");
  assert.deepEqual(p.fade, { delay: 0.1, duration: 0.2, curve: "linear", points: [0, 0, 1, 1] });
  assert.equal(p.hidden.opacity, 0.2);
  assert.equal(fadeAt(p.fade, 0.05), 0);
  near(fadeAt(p.fade, 0.2), 0.5, 1e-9, "halfway");
  assert.equal(fadeAt(p.fade, 0.4), 1);
  // The span holds the fade's end when it is later than the springs' (0.3 × 1.35 s here).
  near(scrubSpan(p), Math.max(0.405, 0.3), 1e-9, "span");
  for (const h of [0.1, 0.3, 0.5, 0.7]) {
    const t = h * scrubSpan(p);
    near(scrubPose(s, "open", GEOMETRY, h).opacity, 0.2 + 0.8 * Math.min(1, Math.max(0, (t - 0.1) / 0.2)), 1e-9, `held at ${h}`);
  }
  // Slow motion stretches the delay and the duration; reduced motion keeps the curve, drops the
  // delay and stays short.
  assert.deepEqual(plan({ ...s, slow: 10 }, "open", GEOMETRY).fade, { delay: 1, duration: 2, curve: "linear", points: [0, 0, 1, 1] });
  const reduced = plan({ ...s, reduce: true }, "open", GEOMETRY);
  assert.deepEqual(reduced.fade, { delay: 0, duration: 0.15, curve: "linear", points: [0, 0, 1, 1] });
  assert.deepEqual([reduced.springs.travel, reduced.springs.zoom, reduced.springs.tilt], [null, null, null]);
  // A spring with no delay stays the renderer's.
  const spring = plan({ ...s, openFade: { ...s.openFade, curve: "spring", delay: 0, duration: 0.25 } }, "open", GEOMETRY);
  assert.deepEqual([spring.springs.fade, spring.fade], [[0.25, 0], undefined]);
});

test("closing: the end opacity, and a turn back ends there too", () => {
  const s = { ...defaultSettings("fade"), closeFade: { hidden: 0.3, delay: 0.05, duration: 0.1, curve: "easeIn", points: [0.25, 0.1, 0.25, 1] } };
  const p = plan(s, "close", GEOMETRY);
  assert.equal(p.hidden.opacity, 0.3);
  near(scrubPose(s, "close", GEOMETRY, 1).opacity, 0.3, 1e-9, "at its end");
  const t = 0.5 * scrubSpan(p);
  near(scrubPose(s, "close", GEOMETRY, 0.5).opacity, 1 - 0.7 * bezierAt([0.42, 0, 1, 1], (t - 0.05) / 0.1), 1e-9, "eased, halfway through the span");
  assert.equal(turnedBack(plan(s, "open", GEOMETRY), p.hidden.opacity).opacity, 0.3);
});

test("the settings line holds every setting", () => {
  const line = describe(defaultSettings("top"), GEOMETRY);
  assert.equal(line, "top, from dock, perspective 1200 pt | opening 300 ms, tilt 6°, lag 1.35×, scale 0, rise 0 pt, slight; opacity 0 to 1, delay 0 ms, 90 ms, spring | closing 240 ms, tilt 4°, lag 1.35×, scale 0, drop 0 pt, smooth; opacity 1 to 0, delay 0 ms, 216 ms, spring");
  const custom = describe({ ...defaultSettings("glide"), closeFade: { hidden: 0, delay: 0.04, duration: 0.12, curve: "custom", points: [0.3, -0.2, 0.7, 1.1] } }, GEOMETRY);
  assert.ok(custom.includes("opacity 0.4 to 1, delay 0 ms, 160 ms, spring") && custom.includes("opacity 1 to 0, delay 40 ms, 120 ms, custom(0.3, -0.2, 0.7, 1.1)"), custom);
  assert.equal(describe(defaultSettings("none"), GEOMETRY), "none");
  assert.ok(describe({ ...defaultSettings("dock"), reduce: true, from: "center" }, GEOMETRY).startsWith("dock, from center, perspective 1200 pt, reduced motion | "), "reduced motion and the origin are in it");
});
