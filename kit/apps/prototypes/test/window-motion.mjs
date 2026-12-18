// The window animations' page (T146, apps/prototypes/windows/), in a headless agent canvas
// (Linux, the build machine's session):
// - no label in the panel runs under its control, light and dark;
// - it opens and closes: the window is drawn after Open and gone after Close;
// - held at 0, 0.5 and 1 of "Top first (tilt)"'s opening, the window's top and bottom edges are
//   where motion.ts says, measured in the renderer's picture against a plain wallpaper: at 0
//   nothing (it starts invisible, at the dock icon); at 0.5 the top edge nearer its place than the bottom edge is, and
//   the bottom edge narrower (tipped away); at 1 the window at rest;
// - an opening closed halfway through (in slow motion) moves on from where it was drawn: no
//   sample jumps;
// - with reduced motion, a close only fades: no scale and no move.
//
//   node apps/prototypes/test/window-motion.mjs [out folder] [--pictures]
// `--pictures` also writes held frames of every animation at scale 2, light and dark, to the out
// folder, and checks nothing more. The exit status is the number of failed checks.
import { mkdirSync } from "node:fs";
import { join, resolve } from "node:path";
import { canvas } from "@rouge-kit/canvas/control";
import { stopHeadless } from "../../../packages/canvas/node/control/session.mjs";
import { readPng, at } from "../../../packages/components/test/picture.mjs";
import { defaultSettings, edges, scrubPose } from "../windows/motion.ts";
import { DOCK, GEOMETRY, MENU_H, PLAIN, WIN } from "../windows/layout.ts";

const kit = resolve(import.meta.dirname, "../../..");
const args = process.argv.slice(2);
const pictures = args.includes("--pictures");
const out = resolve(args.find((a) => !a.startsWith("--")) ?? join(kit, "build/window-motion"));
mkdirSync(out, { recursive: true });
let failed = 0;
const check = (name, ok, detail) => { if (!ok) failed++; console.log(`${ok ? "PASS" : "FAIL"} window-motion.${name}: ${detail}`); };
// Known gaps of the painter the check runs on: printed as GAP, neither a pass nor a failure; a
// check listed here that passes fails, so that whoever closes the gap removes it from the list.
const software = (process.env.RUNE_CPU_FIRST ?? "only") === "only";
const GAPS = software ? {
  "tilt-drawn": "T156: the software painter does not draw a perspective turn",
  "stretch-drawn": "T156: the software painter does not draw a scale along one axis",
} : {};
const checkOrGap = (name, ok, detail) => {
  const gap = GAPS[name];
  if (!gap) return check(name, ok, detail);
  if (ok) { failed++; console.log(`FAIL window-motion.${name}: drawn, but still listed as a gap (${gap}); remove it from GAPS. ${detail}`); return; }
  console.log(`GAP window-motion.${name} (${gap.split(":")[0]}):${gap.slice(gap.indexOf(":") + 1)}. ${detail}`);
};
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const ENTRY = "Prototypes/Windows/Windows: opening and closing (try)";
const plain = [1, 3, 5].map((i) => parseInt(PLAIN.slice(i, i + 2), 16));

/** The window's silhouette in a picture of the desktop: for each row, the first and last pixel
 *  that is far from the plain wallpaper (the window's light chrome and content), in points. */
function silhouette(file, scale) {
  const pic = readPng(file);
  const rows = [];
  for (let y = 0; y < pic.h; y++) {
    let first = -1, last = -1;
    for (let x = 0; x < pic.w; x++) {
      const p = at(pic, x, y);
      const far = Math.abs(p[0] - plain[0]) + Math.abs(p[1] - plain[1]) + Math.abs(p[2] - plain[2]) > 90 && p[0] + p[1] + p[2] > plain[0] + plain[1] + plain[2];
      if (far) { if (first < 0) first = x; last = x; }
    }
    rows.push(first < 0 ? null : [first / scale, (last + 1) / scale]);
  }
  return rows.map((r, y) => r && { y: y / scale, x0: r[0], x1: r[1], w: r[1] - r[0] });
}

/** The window's drawn top and bottom edges (y in desktop points, and width a few points in). */
function drawnEdges(rows) {
  // Rows under the menu bar and above the dock that show the window.
  const win = rows.filter((r) => r && r.y >= MENU_H + 1 && r.y < DOCK.y - 1 && r.w > 20);
  if (!win.length) return null;
  const top = win[0], bottom = win[win.length - 1];
  const inset = (r, by) => win.find((x) => Math.abs(x.y - (r.y + by)) < 0.6) ?? r;
  return { top: top.y, bottom: bottom.y + 0.5, topW: inset(top, 12).w, bottomW: inset(bottom, -12).w };
}

const c = await canvas({ folders: [join(kit, "apps/prototypes")], start: true });
try {
  await c.open(ENTRY);
  if (pictures) {
    for (const appearance of ["light", "dark"]) {
      await c.stage({ appearance, scale: 2 });
      for (const kind of ["top", "stretch", "glide", "fade", "dock"]) {
        for (const tilt of kind === "top" ? [3, 6] : [null]) {
          const s = defaultSettings(kind);
          const open = tilt === null ? null : { ...s.open, tilt };
          for (const from of kind === "top" || kind === "stretch" ? ["dock", "place", "center"] : ["dock"]) {
            for (const side of from === "dock" ? ["open", "close"] : ["open"]) for (const hold of [0.15, 0.3, 0.5, 0.75]) {
              await c.knobs({ kind, from, open, close: null, holdSide: side, hold, wallpaper: "picture", chrome: "material" });
              const name = `${kind}${tilt === null ? "" : `-${tilt}deg`}${from === "dock" ? "" : `-from-${from}`}-${side}-${hold.toFixed(2)}-${appearance}.png`;
              await c.shot("#wa-desktop", { pad: 0, out: join(out, name) });
            }
          }
        }
      }
    }
    await c.knobs({ hold: null, from: "dock" });
    console.log(`pictures in ${out}`);
  } else {
    await c.stage({ appearance: "light", scale: 1 });
    await c.knobs({ kind: "top", open: null, close: null, wallpaper: "plain", chrome: "opaque", hold: null, shown: true, slow: 1, reduce: false });

    // No label in the panel runs under its control. A row's label has a fixed width (the panel's
    // first column), so its own box never overlaps; its text's natural width is read by letting the
    // label size to its text for a moment (an override), against where the control was drawn.
    for (const appearance of ["light", "dark"]) {
      await c.stage({ appearance, scale: 1 });
      const rows = [];
      (function walk(n) {
        const [label, cell] = n.children ?? [];
        const control = (function first(x) { if (x?.id?.startsWith("wa-")) return x; for (const k of x?.children ?? []) { const f = first(k); if (f) return f; } return null; })(cell);
        if (n.kind === "view" && label?.kind === "text" && cell?.kind === "view" && control) rows.push({ label: label.id, name: label.text ?? label.id, control: control.id });
        else for (const k of n.children ?? []) walk(k);
      })({ children: await c.tree() });
      const box = async (id) => (await c.measure(`#${id}`, { ink: false })).bounds.points;
      for (const r of rows) { r.box = await box(r.label); r.at = (await box(r.control))[0]; }
      // Rows only: a label above its control (a radio group's) is not in a column beside it.
      rows.splice(0, rows.length, ...rows.filter((r) => r.at >= r.box[0] + r.box[2] - 0.5));
      for (const r of rows) await c.try(`#${r.label}`, "w-auto");
      for (const r of rows) r.natural = (await box(r.label))[2];
      await c.reset();
      const over = rows.filter((r) => r.box[0] + r.natural > r.at - 2);
      check(`labels-${appearance}`, rows.length >= 10 && over.length === 0,
        `${rows.length} rows; ${over.length ? over.map((r) => `"${r.name}" is ${r.natural.toFixed(1)} pt wide in a ${r.box[2]} pt column, its control at +${(r.at - r.box[0]).toFixed(1)}`).join("; ") : "every label ends before its control"}`);
    }
    await c.stage({ appearance: "light", scale: 1 });

    // Opens and closes.
    const drawnNow = () => c.find("#wa-files").then((r) => (r.matches ?? 1) > 0).catch(() => false);
    await c.knobs({ shown: false });
    await sleep(800);
    check("closes", !(await drawnNow()), "after Close, the window's content is gone");
    await c.knobs({ shown: true });
    await sleep(800);
    check("opens", await drawnNow(), "after Open, the window's content is drawn");

    // Held points of Top first (tilt)'s opening, against motion.ts.
    const s = defaultSettings("top");
    for (const hold of [0, 0.5, 1]) {
      await c.knobs({ holdSide: "open", hold });
      const shot = await c.shot("#wa-desktop", { pad: 0, scale: 1, out: join(out, `held-${hold}.png`) });
      const d = drawnEdges(silhouette(shot.path, 1));
      const e = edges(scrubPose(s, "open", GEOMETRY, hold), GEOMETRY, s.perspective);
      const want = { top: WIN.y + e.top.y, bottom: WIN.y + WIN.h + e.bottom.y, topW: e.top.w, bottomW: e.bottom.w };
      const fmt = (x) => x && `top ${x.top.toFixed(1)}, bottom ${x.bottom.toFixed(1)}, widths ${x.topW.toFixed(1)} / ${x.bottomW.toFixed(1)}`;
      if (hold === 0) { check("held-0", !d, `at 0 the window is ${d ? `drawn (${fmt(d)})` : "not drawn (it starts invisible, at the dock icon)"}`); continue; }
      const ok = !!d && Math.abs(d.top - want.top) <= 2.5 && Math.abs(d.bottom - want.bottom) <= 2.5 && Math.abs(d.topW - want.topW) <= 4 && Math.abs(d.bottomW - want.bottomW) <= 4;
      check(`held-${hold}`, ok, `drawn ${fmt(d) ?? "nothing"}; motion.ts ${fmt(want)} (points)`);
    }
    // From the center of the screen, at 0.3, with the plain zoom (From the dock's kind, which has
    // no tilt): the top edge still below its place and the bottom edge above its own (both edges
    // travel outward, as on the phone), where motion.ts says.
    {
      const sc = { ...defaultSettings("dock"), from: "center" };
      await c.knobs({ kind: "dock", from: "center", holdSide: "open", hold: 0.3 });
      const shot = await c.shot("#wa-desktop", { pad: 0, scale: 1, out: join(out, "held-center-0.3.png") });
      const d = drawnEdges(silhouette(shot.path, 1));
      const e = edges(scrubPose(sc, "open", GEOMETRY, 0.3), GEOMETRY, sc.perspective);
      const want = { top: WIN.y + e.top.y, bottom: WIN.y + WIN.h + e.bottom.y };
      check("held-center-0.3", !!d && Math.abs(d.top - want.top) <= 2.5 && Math.abs(d.bottom - want.bottom) <= 2.5 && d.top > WIN.y + 10 && d.bottom < WIN.y + WIN.h - 10,
        `drawn top ${d?.top.toFixed(1)}, bottom ${d?.bottom.toFixed(1)}; motion.ts top ${want.top.toFixed(1)}, bottom ${want.bottom.toFixed(1)}; at rest ${WIN.y} and ${WIN.y + WIN.h} (points)`);
    }

    // The tilt is drawn: Glide at 12 degrees, held at its start (opacity 0.4, full size, tipped
    // about its top edge), draws the bottom edge narrower and higher than the top edge's width
    // and the rest height, by what motion.ts says.
    {
      const g = defaultSettings("glide");
      const open = { ...g.open, tilt: 12, scale: 1 };
      await c.knobs({ kind: "glide", from: "dock", open, holdSide: "open", hold: 0 });
      const shot = await c.shot("#wa-desktop", { pad: 0, scale: 1, out: join(out, "held-tilt-12.png") });
      const d = drawnEdges(silhouette(shot.path, 1));
      const e = edges(scrubPose({ ...g, open }, "open", GEOMETRY, 0), GEOMETRY, g.perspective);
      const want = { bottom: WIN.y + WIN.h + e.bottom.y, narrower: e.top.w - e.bottom.w };
      checkOrGap("tilt-drawn", !!d && Math.abs(d.bottom - want.bottom) <= 2.5 && Math.abs((d.topW - d.bottomW) - want.narrower) <= 4,
        `drawn bottom ${d?.bottom.toFixed(1)}, bottom narrower than top by ${d ? (d.topW - d.bottomW).toFixed(1) : "?"}; motion.ts bottom ${want.bottom.toFixed(1)}, narrower by ${want.narrower.toFixed(1)} (points)`);
    }

    // The stretch is drawn: Top first (stretch) held at 0.3, where the window is drawn taller than
    // the plain zoom would draw it; its bottom edge where motion.ts says.
    {
      const st = defaultSettings("stretch");
      await c.knobs({ kind: "stretch", from: "dock", open: null, holdSide: "open", hold: 0.3 });
      const shot = await c.shot("#wa-desktop", { pad: 0, scale: 1, out: join(out, "held-stretch-0.3.png") });
      const d = drawnEdges(silhouette(shot.path, 1));
      const e = edges(scrubPose(st, "open", GEOMETRY, 0.3), GEOMETRY, st.perspective);
      const want = { top: WIN.y + e.top.y, bottom: WIN.y + WIN.h + e.bottom.y };
      checkOrGap("stretch-drawn", !!d && Math.abs(d.top - want.top) <= 2.5 && Math.abs(d.bottom - want.bottom) <= 2.5,
        `drawn top ${d?.top.toFixed(1)}, bottom ${d?.bottom.toFixed(1)}; motion.ts top ${want.top.toFixed(1)}, bottom ${want.bottom.toFixed(1)} (points)`);
      await c.knobs({ kind: "top", open: null, hold: null, from: "dock" });
    }

    // An opening closed halfway through, ten times slower: the window's zoom and place move on
    // from where they are drawn, with no sample jumping. (The control's knobs request waits for
    // the page to settle, so the page turns the opening back itself: the knob turnBack; and an
    // element is sampled only if it is drawn when sampling starts.)
    // The opening is held at its very start (the window drawn, invisible), then let go.
    await c.knobs({ slow: 10, turnBack: true, shown: true, holdSide: "open", hold: 0 });
    const turn = await c.drawn("#wa-zoom", { for: 4500, during: { op: "knobs", set: { hold: null } } });
    // Judged by speed, not by step, so that a slow runner sampling less often is judged alike:
    // at ten times slower the zoom changes at most about 0.001 a millisecond and the place about
    // 0.5 pt; a jump back to a start or an end is many times that.
    const seen = turn.samples.filter((x) => x.bounds && x.scale != null);
    let rateScale = 0, ratePlace = 0, peak = 0, widest = 0;
    // Over spans of at least 50 ms (samples closer than a frame see a whole frame's step at once).
    for (let i = 0, j = 0; i < seen.length; i++) {
      if (i > 0) widest = Math.max(widest, seen[i].t - seen[i - 1].t);
      peak = Math.max(peak, seen[i].scale);
      while (j < seen.length && seen[j].t - seen[i].t < 50) j++;
      if (j >= seen.length) continue;
      const dt = seen[j].t - seen[i].t;
      rateScale = Math.max(rateScale, Math.abs(seen[j].scale - seen[i].scale) / dt);
      ratePlace = Math.max(ratePlace, Math.max(Math.abs(seen[j].bounds[1] - seen[i].bounds[1]), Math.abs(seen[j].bounds[0] - seen[i].bounds[0])) / dt);
    }
    const last = seen.at(-1);
    check("turn-back", seen.length > 20 && widest <= 250 && rateScale < 0.003 && ratePlace < 1.5 && peak > 0.5 && peak < 0.999 && last.scale < peak - 0.2,
      `${seen.length} samples (at most ${widest} ms apart) of the window's zoom while an opening turned back halfway: fastest change ${(rateScale * 1000).toFixed(2)} a second in scale and ${(ratePlace * 1000).toFixed(0)} pt a second in place; it grew to ${peak.toFixed(3)} and was at ${last?.scale.toFixed(3)} at the end of sampling`);
    await c.knobs({ slow: 1, turnBack: false, shown: true });

    // Reduced motion: a close only fades (the window's scale and place are sampled in one close,
    // its opacity in another).
    await c.knobs({ reduce: true, shown: true });
    await sleep(500);
    const still = await c.drawn("#wa-zoom", { for: 600, during: { op: "knobs", set: { shown: false } } });
    const scales = still.samples.filter((x) => x.scale != null).map((x) => x.scale);
    const boxes = still.samples.filter((x) => x.bounds).map((x) => x.bounds.join(","));
    await c.knobs({ shown: true });
    await sleep(500);
    const fade = await c.drawn("#wa-fade", { for: 600, during: { op: "knobs", set: { shown: false } } });
    const fades = fade.samples.filter((x) => x.opacity != null).map((x) => x.opacity);
    const between = fades.filter((o) => o > 0.02 && o < 0.98).length;
    check("reduce-motion", scales.length > 3 && scales.every((k) => Math.abs(k - 1) < 1e-3) && new Set(boxes).size <= 1 && between > 0,
      `scales seen ${[...new Set(scales.map((k) => k.toFixed(3)))].join(", ")}; places seen ${new Set(boxes).size}; ${between} samples part-way through the fade`);
    await c.knobs({ reduce: false, shown: true });
  }
} finally {
  const rec = c.record ?? null;
  c.close();
  if (rec) await stopHeadless(rec).catch(() => {});
}
process.exitCode = failed;
