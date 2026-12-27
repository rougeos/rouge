// The standard motion's page (T291, apps/canvas/entries/motion-standard.canvas.tsx), in a
// headless agent canvas (Linux, the build machine's session), read frame by frame with the
// inspect interface's `drawn`:
// - for the candidates (A, B, C) and today's values, each of the six motions played both ways
//   moves (samples between its start and its end), ends exactly at rest where layout puts it
//   (place, size, scale or opacity), with the travel the page gives it;
// - in the sets proposed without bounce (the candidates), no sample passes the target;
// - every reference set's popover opens and comes to rest;
// - in slow motion a spring takes about five times as long;
// - with reduced motion the panel does not travel: it fades in place;
// - the first motion after an instant commit that changed nothing travels (it used to jump).
//
//   node apps/canvas/test/motion-set.mjs [--live]
// The exit status is the number of failed checks.
import { join, resolve } from "node:path";
import { canvas, stopHeadless } from "@rouge-kit/canvas/control";
import { PLACES, SETS, restTime, setById } from "../entries/motion-set.ts";

const kit = resolve(import.meta.dirname, "../../..");
const live = process.argv.includes("--live");
// `--sets=a,today` plays only these sets (to look into one); every set by default.
const only = process.argv.find((a) => a.startsWith("--sets="))?.slice(7).split(",");
// `--trace=c.panel.in` prints that motion's samples (time and value), to look into one.
const trace = process.argv.find((a) => a.startsWith("--trace="))?.slice(8);
const ENTRY = "Foundations/Motion/Motion: the standard set (compare)";
let failed = 0;
let current = "";
const check = (name, ok, detail) => { if (!ok) failed++; console.log(`${ok ? "PASS" : "FAIL"} motion-set.${name}: ${detail}`); };
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

// What each motion moves, how it is read, its travel, and the purposes whose curves time it.
const MOTIONS = [
  { key: "panel", id: "ms-panel", read: (d) => d.bounds?.[0], travel: PLACES.panel.hidden - PLACES.panel.shown, uses: [["move", "space"]] },
  { key: "popover", id: "ms-popover", read: (d) => d.scale, travel: 1 - PLACES.popover.scale, uses: [["appear", "space"], ["appear", "fade"]], fade: "ms-popover-fade", isScaled: true },
  { key: "card", id: "ms-card", read: (d) => d.bounds?.[2], travel: PLACES.card.large[0] - PLACES.card.small[0], uses: [["resize", "space"]] },
  { key: "toggle", id: "ms-thumb", read: (d) => d.bounds?.[0], travel: PLACES.toggle.on - PLACES.toggle.off, uses: [["state", "space"], ["state", "fade"]] },
  { key: "row", id: "ms-row", read: (d) => d.bounds?.[3], travel: PLACES.row.h, uses: [["resize", "space"], ["dismiss", "space"], ["dismiss", "fade"]] },
  { key: "notice", id: "ms-notice", read: (d) => d.bounds?.[0], travel: PLACES.notice.hidden - PLACES.notice.shown, uses: [["dismiss", "space"], ["dismiss", "fade"]], fade: "ms-notice-fade" },
];
const ALL_IN = Object.fromEntries(MOTIONS.map((m) => [m.key, true]));
const TOL = { place: 0.05, scale: 0.0005 };

/** How long a motion of this set takes to come to rest, both ways, in ms. */
const span = (set, m) => Math.max(...m.uses.flatMap(([p, part]) => ["in", "out"].map((w) => restTime(set.uses[p][part][w])))) * 1000;

/** Plays `m` to `isIn` and reads it: the samples' values, the value at rest, and the layout's. */
async function play(c, m, isIn, ms) {
  m = { ...m, set: current };
  const r = await c.drawn(`#${m.id}`, { for: ms, during: { op: "knobs", set: { [m.key]: isIn } } });
  // A busy runner can leave the last frame a little late: read again until it has stopped, for
  // at most a second, and report how long that took. A scaled element at rest can still be
  // reported as moving, because its drawn rectangle (scaled) differs from its layout's, which
  // the inspect interface lists as a target: for it, two reads 200 ms apart that agree, in
  // bounds, scale and opacity, are at rest.
  let end, previous, waited = 0;
  for (; waited <= 1000; waited += 200) {
    await sleep(200);
    end = await c.drawn(`#${m.id}`);
    const isStill = previous && JSON.stringify([end.bounds, end.scale, end.opacity]) === JSON.stringify([previous.bounds, previous.scale, previous.opacity]);
    if (!end.moving || (m.isScaled && isStill && end.scale !== 1)) {
      end = { ...end, moving: false };
      break;
    }
    previous = end;
  }
  const fade = m.fade ? await c.drawn(`#${m.fade}`) : null;
  if (trace === `${m.set}.${m.key}.${isIn ? "in" : "out"}`) {
    console.log(`trace ${trace}: ${r.samples.map((s) => `${s.t}:${m.read(s)?.toFixed?.(2)}${s.moving ? "" : "."}`).join(" ")}`);
  }
  return { values: r.samples.map((s) => m.read(s)).filter((v) => v != null), end, fade, waited };
}

const c = await canvas({ folders: [join(kit, "apps/canvas")], ...(live ? { live: true } : { start: true }) });
try {
  await c.open(ENTRY);
  await c.stage({ appearance: "light", scale: 1 });

  // The first motion after an instant commit that changed nothing travels (T291). The control
  // API lands its changes at once (`instantly`); setting the stage to what it already is commits
  // nothing. The React renderer used to keep that commit's "land at once" for the next batch,
  // so the next motion jumped: the first motion of this check did, until the fault was fixed.
  {
    const m = MOTIONS[0];
    current = "a";
    await c.knobs({ set: "a", tempo: "proposed", slow: false, reduce: false, ...ALL_IN });
    await sleep(1200);
    await c.stage({ appearance: "light", scale: 1 });
    const before = m.read(await c.drawn(`#${m.id}`));
    const { values, end } = await play(c, m, false, span(setById("a"), m) + 400);
    const after = m.read(end);
    const lo = Math.min(before, after), hi = Math.max(before, after), margin = (hi - lo) * 0.03;
    const between = values.filter((v) => v > lo + margin && v < hi - margin).length;
    check("after-empty-instant.moves", hi - lo > 100 && between >= 2, `the panel from ${before} to ${after}: ${between} of ${values.length} samples between`);
    await c.knobs({ panel: true });
    await sleep(1000);
  }

  for (const id of ["a", "b", "c", "today"].filter((x) => !only || only.includes(x))) {
    const set = setById(id);
    current = id;
    await c.knobs({ set: id, tempo: "proposed", slow: false, reduce: false, ...ALL_IN });
    await sleep(1200);
    for (const m of MOTIONS) {
      for (const isIn of [false, true]) {
        const before = m.read(await c.drawn(`#${m.id}`));
        const { values, end, fade, waited } = await play(c, m, isIn, span(set, m) + 400);
        const after = m.read(end);
        const isScale = m.key === "popover";
        const tol = isScale ? TOL.scale : TOL.place;
        const name = `${id}.${m.key}.${isIn ? "in" : "out"}`;
        // At rest: not moving, where layout puts it, after the travel the page gives it.
        const atTarget = isScale ? Math.abs(after - (isIn ? 1 : PLACES.popover.scale)) < 1e-4
          : Math.abs(after - m.read({ bounds: end.target })) < 0.01;
        const travelled = Math.abs(Math.abs(after - before) - m.travel) < (isScale ? 1e-4 : 0.01);
        const faded = !fade || Math.abs(fade.opacity - (isIn ? 1 : 0)) < 1e-4;
        if (end.moving) {
          console.log(`still moving: ${JSON.stringify(end)}; the inner element: ${JSON.stringify(fade ?? await c.drawn(`#${m.id}-fade`).catch(() => null))}`);
        }
        check(`${name}.at-rest`, !end.moving && atTarget && travelled && faded,
          `from ${before} to ${after} (layout ${JSON.stringify(end.target)}, travel ${m.travel}); moving ${end.moving} ${waited + 200} ms after the sampling${fade ? `; opacity ${fade.opacity}` : ""}`);
        // It moved: some samples strictly between the start and the end.
        const lo = Math.min(before, after), hi = Math.max(before, after), margin = (hi - lo) * 0.03;
        const between = values.filter((v) => v > lo + margin && v < hi - margin).length;
        check(`${name}.moves`, between >= 2, `${between} of ${values.length} samples between ${before} and ${after}`);
        if (set.isSettledWithoutBounce) {
          const sign = Math.sign(after - before);
          const past = Math.max(0, ...values.map((v) => sign * (v - after)));
          check(`${name}.no-bounce`, past <= tol, `furthest past the target: ${past.toFixed(4)} (${values.length} samples)`);
        }
      }
    }
  }

  // Every reference: the popover opens and comes to rest.
  for (const set of SETS.filter((s) => s.kind === "reference")) {
    await c.knobs({ set: set.id, reduce: false, slow: false, ...ALL_IN, popover: false });
    await sleep(1600);
    const m = MOTIONS[1];
    const { end, fade } = await play(c, m, true, span(set, m) + 400);
    check(`${set.id}.popover.at-rest`, !end.moving && Math.abs(end.scale - 1) < 1e-4 && Math.abs(fade.opacity - 1) < 1e-4, `scale ${end.scale}, opacity ${fade.opacity}, moving ${end.moving}`);
  }

  // Slow motion: A's panel takes about five times as long to be 90% of the way.
  {
    const m = MOTIONS[0];
    const t90 = async (slow) => {
      const rest = slow ? 10 : undefined; // the slow panel takes about 3 s each way
      await c.knobs({ set: "a", slow, reduce: false, ...ALL_IN, panel: false }, { rest });
      await sleep(1000);
      const r = await c.drawn("#ms-panel", { for: slow ? 3500 : 900, rest, during: { op: "knobs", set: { panel: true } } });
      const xs = r.samples.filter((s) => s.bounds);
      const goal = r.end?.target?.[0] ?? xs.at(-1).bounds[0];
      const at90 = xs.find((s) => Math.abs(s.bounds[0] - goal) <= 0.1 * (PLACES.panel.hidden - PLACES.panel.shown));
      return at90?.t;
    };
    const quick = await t90(false), slow = await t90(true);
    check("slow-motion", quick > 0 && slow > 0 && slow / quick > 3.5 && slow / quick < 6.5, `90% of the way at ${quick} ms, and at ${slow} ms in slow motion`);
  }

  // Reduced motion: the panel does not travel; it fades in place.
  {
    await c.knobs({ set: "a", slow: false, reduce: true, ...ALL_IN, panel: false });
    await sleep(800);
    const place = await c.drawn("#ms-panel", { for: 700, during: { op: "knobs", set: { panel: true } } });
    const xs = new Set(place.samples.filter((s) => s.bounds).map((s) => s.bounds[0].toFixed(2)));
    await c.knobs({ panel: false });
    await sleep(800);
    const fade = await c.drawn("#ms-panel-fade", { for: 700, during: { op: "knobs", set: { panel: true } } });
    const between = fade.samples.filter((s) => s.opacity > 0.02 && s.opacity < 0.98).length;
    check("reduced-motion", xs.size === 1 && between > 0, `places seen ${[...xs].join(", ")}; ${between} samples part-way through the fade`);
    await c.knobs({ reduce: false, ...ALL_IN });
  }
} finally {
  const rec = c.record ?? null;
  c.close();
  if (rec && !live) await stopHeadless(rec).catch(() => {});
}
process.exitCode = failed;
if (live) process.exit(failed);
