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
// - with reduced motion, a close only fades: no scale and no move;
// - the opacity's controls (T183): with nothing touched, every kind's held frames draw today's
//   opacity and scale (window-motion-today.json, taken before the controls); held at points of a
//   fade on a linear, an eased and a custom curve with a delay, opening and closing, the drawn
//   opacity is the curve's; in slow motion a delayed fade waits, then rises on its curve; an
//   opening on stepped fades closed halfway through does not jump; the opacity panels' labels fit;
// - held part-way through an opening and a closing, the chrome's backdrop is still blurred,
//   light and dark (T182).
//
//   node apps/prototypes/test/window-motion.mjs [out folder] [--pictures] [--live]
// `--pictures` also writes held frames of every animation at scale 2, light and dark, to the out
// folder, and checks nothing more. `--live` runs on the canvas open on this screen (`kit-canvas
// dev apps/prototypes`) instead of a headless one: the GPU painter on macOS, with RUNE_CPU_FIRST=off
// in both. The exit status is the number of failed checks.
import { mkdirSync } from "node:fs";
import { join, resolve } from "node:path";
import { canvas } from "@rouge-kit/canvas/control";
import { stopHeadless } from "../../../packages/canvas/node/control/session.mjs";
import { readPng, at } from "../../../packages/components/test/picture.mjs";
import { readFileSync } from "node:fs";
import { bezierAt, defaultFade, defaultSettings, edges, plan, scrubPose, scrubSpan } from "../windows/motion.ts";
import { DOCK, GEOMETRY, MENU_H, PLAIN, WIN } from "../windows/layout.ts";

const kit = resolve(import.meta.dirname, "../../..");
const args = process.argv.slice(2);
const pictures = args.includes("--pictures");
const live = args.includes("--live");
const out = resolve(args.find((a) => !a.startsWith("--")) ?? join(kit, "build/window-motion"));
mkdirSync(out, { recursive: true });
let failed = 0;
const check = (name, ok, detail) => { if (!ok) failed++; console.log(`${ok ? "PASS" : "FAIL"} window-motion.${name}: ${detail}`); };
// Known gaps of the painter the check runs on: printed as GAP, neither a pass nor a failure; a
// check listed here that passes fails, so that whoever closes the gap removes it from the list.
const software = (process.env.RUNE_CPU_FIRST ?? "only") === "only";
const blurred = ["top", "fade"].flatMap((kind) => ["open", "close"].flatMap((side) => ["light", "dark"].map((a) => `blurred-${kind}-${side}-${a}`)));
const GAPS = {
  // Until the pin moves to a renderer with the change: then these pass, fail as listed, and go.
  ...Object.fromEntries(blurred.map((name) => [name, "T182: the renderer at the pin does not yet carry the see-through backdrop blur (patches/rune/proposed/see-through-backdrop-blur.patch)"])),
  ...(software ? {
    "tilt-drawn": "T156: the software painter does not draw a perspective turn",
    "stretch-drawn": "T156: the software painter does not draw a scale along one axis",
    // It draws a layer it cannot turn flat, and the blurs in it unblurred.
    ...Object.fromEntries(blurred.filter((name) => name.startsWith("blurred-top-")).map((name) => [name, "T156: the software painter does not draw a perspective turn, nor the blur inside one"])),
    // The change is the GPU painter's: a blur inside a fading layer reads that layer alone here.
    ...Object.fromEntries(blurred.filter((name) => name.startsWith("blurred-fade-")).map((name) => [name, "T182: the software painter still draws a blur inside a fading layer over that layer alone (the change is the GPU painter's)"])),
  } : {}),
};
const checkOrGap = (name, ok, detail) => {
  const gap = GAPS[name];
  if (!gap) return check(name, ok, detail);
  if (ok) { failed++; console.log(`FAIL window-motion.${name}: drawn, but still listed as a gap (${gap}); remove it from GAPS. ${detail}`); return; }
  console.log(`GAP window-motion.${name} (${gap.split(":")[0]}):${gap.slice(gap.indexOf(":") + 1)}. ${detail}`);
};
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const ENTRY = "Prototypes/Windows/Windows: opening and closing (try)";
const plain = [1, 3, 5].map((i) => parseInt(PLAIN.slice(i, i + 2), 16));
const TODAY = JSON.parse(readFileSync(new URL("./window-motion-today.json", import.meta.url), "utf8"));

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

const c = await canvas({ folders: [join(kit, "apps/prototypes")], ...(live ? { live: true } : { start: true }) });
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
    // With both opacity panels on a custom curve, which shows every row the page has (T183).
    const labelsFit = async (name, least) => {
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
        check(`${name}-${appearance}`, rows.length >= least && over.length === 0,
          `${rows.length} rows; ${over.length ? over.map((r) => `"${r.name}" is ${r.natural.toFixed(1)} pt wide in a ${r.box[2]} pt column, its control at +${(r.at - r.box[0]).toFixed(1)}`).join("; ") : "every label ends before its control"}`);
      }
    };
    {
      const t = defaultSettings("top");
      await c.knobs({ openFade: { ...defaultFade(t, "open", GEOMETRY), curve: "custom" }, closeFade: { ...defaultFade(t, "close", GEOMETRY), curve: "custom" } });
      await labelsFit("labels", 29);
      await c.knobs({ openFade: null, closeFade: null });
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

    // The chrome's backdrop stays blurred while the window moves and fades (T182). At held points
    // of an opening and a closing, what the picture wallpaper adds under the sidebar (the frame
    // over the picture minus the same frame over the plain wallpaper) is compared with the sharp
    // wallpaper's own detail there: how much of that detail shows through, as the regression of
    // the one's differences between pixels 4 points apart on the other's (so the sidebar's text,
    // which does not follow the wallpaper, drops out). Blurred, only what shows through the
    // window's opacity: (1 - opacity), and a little more. Unblurred, the sharp wallpaper shows
    // through the tint too, about 0.08 more (the sidebar's tint hides most of it).
    {
      const shotAt = async (name) => readPng((await c.shot("#wa-desktop", { pad: 0, scale: 1, out: join(out, name) })).path);
      // `[over, plain]` and the sharp wallpaper's `[picture, plain]`, over the rows' sidebar spans
      // ([y, x0, x1] in points).
      const showing = ([o, p], [wp, wq], spans) => {
        const d = (a, b, x, y) => { const u = at(a, x, y), v = at(b, x, y); return [0, 1, 2].map((k) => u[k] - v[k]); };
        let num = 0, den = 0;
        for (const [y, x0, x1] of spans) for (let x = x0; x + 4 < x1; x++) {
          const s0 = d(o, p, x, y), w0 = d(wp, wq, x, y);
          for (const [dx, dy] of [[4, 0], [0, 4]]) {
            const s1 = d(o, p, x + dx, y + dy), w1 = d(wp, wq, x + dx, y + dy);
            for (let k = 0; k < 3; k++) { const ds = s0[k] - s1[k], dw = w0[k] - w1[k]; num += ds * dw; den += dw * dw; }
          }
        }
        return den > 0 ? num / den : NaN;
      };
      const points = [["top", "open", 0.3], ["top", "close", 0.15], ["fade", "open", 0.5], ["fade", "close", 0.1]];
      // The sharp wallpaper, with no window, for each appearance.
      await c.knobs({ kind: "top", from: "dock", open: null, close: null, hold: null, shown: false, chrome: "material" });
      await sleep(900);
      const sharp = {};
      for (const appearance of ["light", "dark"]) {
        await c.stage({ appearance, scale: 1 });
        await c.knobs({ wallpaper: "picture" });
        const pic = await shotAt(`blur-wallpaper-picture-${appearance}.png`);
        await c.knobs({ wallpaper: "plain" });
        sharp[appearance] = [pic, await shotAt(`blur-wallpaper-plain-${appearance}.png`)];
      }
      await c.knobs({ shown: true });
      for (const [kind, side, hold] of points) {
        const pose = scrubPose(defaultSettings(kind), side, GEOMETRY, hold);
        // Where the window is: the pixels its opaque chrome changes on the plain wallpaper, light
        // (against the same desktop without it, so a screen's color profile changes nothing).
        await c.stage({ appearance: "light", scale: 1 });
        await c.knobs({ kind, holdSide: side, hold, wallpaper: "plain", chrome: "opaque" });
        const where = await shotAt(`blur-${kind}-${side}-${hold}-where.png`), empty = sharp.light[1];
        const rows = [];
        for (let y = MENU_H + 1; y < Math.min(DOCK.y - 1, where.h); y++) {
          let x0 = -1, x1 = -1;
          for (let x = 0; x < where.w; x++) {
            const u = at(where, x, y), v = at(empty, x, y);
            if (Math.abs(u[0] - v[0]) + Math.abs(u[1] - v[1]) + Math.abs(u[2] - v[2]) > 90) { if (x0 < 0) x0 = x; x1 = x + 1; }
          }
          if (x0 >= 0 && x1 - x0 > 20) rows.push({ y, x0, w: x1 - x0 });
        }
        const top = rows[0]?.y ?? 0, bottom = rows.at(-1)?.y ?? 0;
        // The sidebar: from a third to three quarters of the way down, from 5% to 20% across.
        const spans = rows.filter((r) => r.y >= top + (bottom - top) / 3 && r.y + 4 < top + (bottom - top) * 0.75)
          .map((r) => [Math.round(r.y), Math.round(r.x0 + r.w * 0.05), Math.round(r.x0 + r.w * 0.2)]);
        for (const appearance of ["light", "dark"]) {
          await c.stage({ appearance, scale: 1 });
          await c.knobs({ chrome: "material", wallpaper: "picture" });
          const over = await shotAt(`blur-${kind}-${side}-${hold}-${appearance}.png`);
          await c.knobs({ wallpaper: "plain" });
          const plainShot = await shotAt(`blur-${kind}-${side}-${hold}-${appearance}-plain.png`);
          const ratio = showing([over, plainShot], sharp[appearance], spans), limit = 1 - pose.opacity + 0.03;
          const name = `blurred-${kind}-${side}-${appearance}`;
          const detail = `held at ${hold} of the ${side === "open" ? "opening" : "closing"} (opacity ${pose.opacity.toFixed(2)}, scale ${pose.scale.toFixed(2)}, turn ${pose.rotx.toFixed(1)} degrees), ${(ratio * 100).toFixed(0)}% of the sharp wallpaper's detail shows through the sidebar (${spans.length} rows); at most ${(limit * 100).toFixed(0)}% when blurred`;
          const ok = spans.length >= 20 && ratio <= limit;
          checkOrGap(name, ok, detail);
        }
      }
      await c.stage({ appearance: "light", scale: 1 });
      await c.knobs({ kind: "top", open: null, hold: null, from: "dock", wallpaper: "plain", chrome: "opaque", shown: true });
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

    // The opacity's controls (T183). With nothing touched, every kind's held frames draw the
    // opacity and the scale they drew before the controls (at two of the four held points of
    // window-motion-today.json, early and halfway, where the opacity moves most; the unit tests
    // hold all four against motion.ts).
    {
      const off = [];
      let n = 0;
      for (const [name, poses] of Object.entries(TODAY.poses)) {
        const [kind, side] = name.split(" ");
        for (const [i, hold] of TODAY.holds.entries()) {
          if (hold !== 0.15 && hold !== 0.5) continue;
          await c.knobs({ kind, from: "dock", open: null, close: null, openFade: null, closeFade: null, holdSide: side, hold });
          const fade = await c.drawn("#wa-fade"), zoom = await c.drawn("#wa-zoom");
          const [opacity, , , scale] = poses[i];
          n++;
          if (!(Math.abs(fade.opacity - opacity) <= 0.002 && Math.abs(zoom.scale - scale) <= 0.002)) off.push(`${name} at ${hold}: opacity ${fade.opacity} (today ${opacity}), scale ${zoom.scale} (today ${scale})`);
        }
      }
      check("opacity-untouched", n === 20 && off.length === 0, off.length ? off.join("; ") : `${n} held frames of every kind, opening and closing, draw today's opacity and scale`);
    }

    // Held points of a fade on a chosen curve: the drawn opacity is the curve's. The expectation
    // is worked out here from the curve's definition (linear, CSS's ease-out, a custom cubic), the
    // delay and the duration; motion.ts gives only the span the scrubber's 0 to 1 covers.
    {
      const CASES = [
        { name: "linear", fade: { hidden: 0.2, delay: 0.06, duration: 0.15, curve: "linear", points: [0.25, 0.1, 0.25, 1] }, at: (x) => x },
        { name: "ease-out", fade: { hidden: 0, delay: 0.03, duration: 0.12, curve: "easeOut", points: [0.25, 0.1, 0.25, 1] }, at: (x) => bezierAt([0, 0, 0.58, 1], x) },
        { name: "custom", fade: { hidden: 0.1, delay: 0.04, duration: 0.2, curve: "custom", points: [0.7, 0.1, 0.2, 0.9] }, at: (x) => bezierAt([0.7, 0.1, 0.2, 0.9], x) },
      ];
      for (const side of ["open", "close"]) for (const k of CASES) {
        const key = side === "open" ? "openFade" : "closeFade";
        const s = { ...defaultSettings("top"), [key]: k.fade };
        const span = scrubSpan(plan(s, side, GEOMETRY));
        const off = [];
        for (const hold of [0.2, 0.45, 0.8]) {
          await c.knobs({ kind: "top", from: "dock", open: null, close: null, openFade: null, closeFade: null, [key]: k.fade, holdSide: side, hold });
          const x = Math.min(1, Math.max(0, (hold * span - k.fade.delay) / k.fade.duration));
          const shown = k.fade.hidden + (1 - k.fade.hidden) * k.at(x);
          const want = side === "open" ? shown : 1 - (1 - k.fade.hidden) * k.at(x);
          const got = (await c.drawn("#wa-fade")).opacity;
          if (!(Math.abs(got - want) <= 0.01)) off.push(`at ${hold} (${Math.round(hold * span * 1000)} ms): ${got}, the curve ${want.toFixed(3)}`);
        }
        check(`opacity-held-${side}-${k.name}`, off.length === 0, off.length ? off.join("; ") : `3 held points of the ${k.name} fade after ${k.fade.delay * 1000} ms, over ${k.fade.duration * 1000} ms, from ${k.fade.hidden}: the drawn opacity is the curve's`);
      }
      await c.knobs({ hold: null, openFade: null, closeFade: null });
    }

    // Played, ten times slower: a linear fade 100 ms late waits at its start, then is halfway
    // 100 + 100 ms in (2 s at 10×), as the page steps it.
    {
      const fade = { hidden: 0.2, delay: 0.1, duration: 0.2, curve: "linear", points: [0.25, 0.1, 0.25, 1] };
      // Held at the opening's start (drawn, so that it is sampled), then let go.
      await c.knobs({ kind: "fade", from: "dock", open: null, close: null, openFade: fade, closeFade: null, slow: 10, shown: true, holdSide: "open", hold: 0 });
      const run = await c.drawn("#wa-fade", { for: 3600, during: { op: "knobs", set: { hold: null } } });
      const seen = run.samples.filter((x) => x.opacity != null);
      const t0 = seen[0]?.t ?? 0;
      const early = seen.filter((x) => x.t - t0 < 800);
      const half = seen.find((x) => x.opacity >= 0.6);
      const at = half ? half.t - t0 : null;
      await c.knobs({ slow: 1, openFade: null, kind: "top", shown: true });
      check("opacity-slow-delay", seen.length > 20 && early.length > 3 && early.every((x) => x.opacity <= 0.22) && at !== null && Math.abs(at - 2000) <= 300 && seen.at(-1).opacity >= 0.99,
        `${seen.length} samples; the first 800 ms at ${[...new Set(early.map((x) => x.opacity))].join(", ")}; halfway at ${at} ms (2000 expected); ${seen.at(-1)?.opacity} at the end`);
    }

    // An opening on a stepped fade closed halfway through, ten times slower, on a stepped close:
    // the opacity moves on from where it is drawn, with no sample jumping.
    {
      const openFade = { hidden: 0, delay: 0.05, duration: 0.3, curve: "linear", points: [0.25, 0.1, 0.25, 1] };
      const closeFade = { hidden: 0, delay: 0, duration: 0.25, curve: "easeIn", points: [0.25, 0.1, 0.25, 1] };
      await c.knobs({ kind: "top", open: null, close: null, openFade, closeFade, slow: 10, turnBack: true, shown: true, holdSide: "open", hold: 0 });
      const turn = await c.drawn("#wa-fade", { for: 4500, during: { op: "knobs", set: { hold: null } } });
      const seen = turn.samples.filter((x) => x.opacity != null);
      let rate = 0, peak = 0;
      for (let i = 0, j = 0; i < seen.length; i++) {
        peak = Math.max(peak, seen[i].opacity);
        while (j < seen.length && seen[j].t - seen[i].t < 50) j++;
        if (j < seen.length) rate = Math.max(rate, Math.abs(seen[j].opacity - seen[i].opacity) / (seen[j].t - seen[i].t));
      }
      // At ten times slower the opening's fade changes about 0.0003 a millisecond, the close's at
      // most about 0.0008; a jump to either end is many times that.
      check("opacity-turn-back", seen.length > 20 && rate < 0.002 && peak > 0.2 && peak < 0.95 && seen.at(-1).opacity < peak - 0.1,
        `${seen.length} samples; fastest change ${(rate * 1000).toFixed(2)} a second; it rose to ${peak} and was at ${seen.at(-1)?.opacity} at the end of sampling`);
      await c.knobs({ slow: 1, turnBack: false, openFade: null, closeFade: null, shown: true });
    }
  }
} finally {
  const rec = c.record ?? null;
  c.close();
  if (rec && !live) await stopHeadless(rec).catch(() => {});
}
process.exitCode = failed;
// A live canvas's connection can keep the process waiting.
if (live) process.exit(failed);
