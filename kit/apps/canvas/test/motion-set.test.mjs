// The standard motion's arithmetic (T291; apps/canvas/entries/motion-set.ts, kit/design/motion.md):
// the springs map as the references state, every curve starts at its start and ends at its
// target, the sets proposed without bounce never pass their target, and the readouts' numbers
// hold. Run by `npm test` (the unit job). The canvas's frame-by-frame check is motion-set.mjs.
import { test } from "node:test";
import assert from "node:assert/strict";
import {
  PURPOSES, REDUCED_FADE_S, SETS, at, bezierAt, physical, physics, reduced, restTime, scaled, spring, stats, stiff, summary,
} from "../entries/motion-set.ts";

const near = (a, b, tol, what) => assert.ok(Math.abs(a - b) <= tol, `${what}: ${a} is not within ${tol} of ${b}`);
const every = (fn) => {
  for (const s of SETS) {
    for (const p of PURPOSES) {
      for (const part of ["space", "fade"]) {
        for (const way of ["in", "out"]) {
          fn(s.uses[p.id][part][way], `${s.id} ${p.id} ${part} ${way}`, s);
        }
      }
    }
  }
};

test("springs map duration and bounce as the references state", () => {
  // Apple, "Spring": Spring(duration: 0.5, bounce: 0.3) has stiffness 157.9 and damping 17.6.
  const p = physics(0.5, 0.3);
  near(p.stiffness, 157.9, 0.05, "stiffness");
  near(p.damping, 17.6, 0.05, "damping");
  // Apple, "Spring": mass 1, stiffness 100, damping 10 is duration 0.63, bounce 0.5.
  const ca = physical(1, 100, 10);
  near(ca.duration, 0.63, 0.005, "Core Animation's defaults, duration");
  near(ca.bounce, 0.5, 1e-3, "Core Animation's defaults, bounce");
  // Material's spatial default (damping ratio 0.9, stiffness 700) is a 0.24 s spring, bounce 0.1.
  const m3 = stiff(700, 0.9);
  near(m3.duration, 0.2375, 1e-3, "Material's default spatial spring, duration");
  near(m3.bounce, 0.1, 1e-9, "Material's default spatial spring, bounce");
});

test("a spring with no bounce is 90% there at 0.62 of its duration and never passes", () => {
  for (const d of [0.2, 0.35, 0.5]) {
    const s = stats(spring(d));
    near(s.t90, 0.6186 * d * 1000, 1, `t90 of ${d}`);
    assert.equal(s.overshoot, 0, `a ${d} s spring with no bounce passes its target`);
  }
  // The design's springs, as the tokens describe them: about 3% and under 1% past the target.
  near(stats(spring(0.35, 0.25)).overshoot, 0.028, 0.002, "spring-expand");
  assert.ok(stats(spring(0.35, 0.15)).overshoot < 0.01, "spring-settle");
});

test("cubic curves are CSS's", () => {
  // CSS's ease at its middle, and an ease-out that ends at its target with no speed left.
  near(bezierAt([0.25, 0.1, 0.25, 1], 0.5), 0.8024, 1e-3, "ease at 0.5");
  assert.equal(bezierAt([0, 0, 0.2, 1], 1), 1);
  assert.ok(stats({ kind: "cubic", duration: 0.2, points: [0.3, 0, 1, 1], name: "accelerate" }).endSpeed > 1, "an accelerating curve ends at speed");
  assert.ok(stats({ kind: "cubic", duration: 0.2, points: [0.05, 0.7, 0.1, 1], name: "decelerate" }).endSpeed < 0.05, "a decelerating curve ends softly");
});

test("every curve of every set starts at its start and comes to rest at its target", () => {
  every((c, what) => {
    near(at(c, 0), c.kind === "none" ? 1 : 0, 1e-9, `${what} at 0`);
    const rest = restTime(c);
    assert.ok(rest < 2, `${what} takes ${rest} s to rest`);
    near(at(c, rest), 1, 0.001, `${what} at rest`);
    if (c.kind === "cubic" || c.kind === "path") {
      assert.equal(at(c, c.duration), 1, `${what} ends exactly at its target`);
    }
  });
});

test("the sets proposed without bounce never pass their target", () => {
  every((c, what, s) => {
    if (s.isSettledWithoutBounce) {
      assert.equal(stats(c).overshoot, 0, `${what} passes its target: ${summary(c)}`);
    }
  });
  // Each candidate has a value for every purpose, both ways.
  for (const s of SETS.filter((x) => x.kind === "candidate")) {
    assert.ok(s.isSettledWithoutBounce, `${s.id} is proposed with a bounce`);
  }
});

test("reduced motion: nothing travels, a fade lasts at most 180 ms", () => {
  for (const s of SETS) {
    for (const p of PURPOSES) {
      const r = reduced(s.uses[p.id]);
      assert.equal(r.space.in.kind, "none");
      assert.equal(r.space.out.kind, "none");
      for (const c of [r.fade.in, r.fade.out]) {
        assert.ok(c.kind === "cubic" && c.duration <= REDUCED_FADE_S + 1e-9 && c.duration > 0, `${s.id} ${p.id}: ${JSON.stringify(c)}`);
      }
    }
  }
});

test("slow motion stretches a spring without changing its shape", () => {
  const a = spring(0.3), b = scaled(a, 5);
  for (const t of [0.02, 0.1, 0.2, 0.4]) {
    near(at(b, t * 5), at(a, t), 1e-12, `at ${t}`);
  }
});
