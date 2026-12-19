// The canvas's line heights, ours and macOS's (T212; design/tokens.md, "macOS's line heights"),
// in a headless canvas of its own on the whole of kit/. Inside the build machine, from kit/:
//   node apps/canvas/test/line-scale.mjs [--measure] [PICTURES]
//
// 1. The switch: one text's line height in each setting, flipped live and back (PASS or FAIL).
// With --measure (every entry; about 15 minutes, so not in the workflow):
// 2. Fixed-height controls (buttons, fields, menu items, rows, options, tooltips, boxes) of the
//    component, pattern and prototype entries: each drawn in both settings at scales 1 and 2,
//    compared pixel for pixel. A control as high in both and drawn differently (its text moved,
//    or went soft) is a REPORT line.
// 3. What changes height: for every entry, how many texts take another line, and how far up the
//    lowest text's baseline moves (REPORT lines).
// 4. With PICTURES, a picture of each entry with flowing text in both settings, light and dark,
//    at scale 2, in PICTURES/line-scale/ (the workflow's pictures job: kit-pictures-<arch>).
import { Canvas, startHeadless, stopHeadless } from "../../../packages/canvas/node/control/client.mjs";
import { describeFonts, requireFonts } from "@rouge-kit/cli/fonts";
import { fileURLToPath } from "node:url";
import { dirname, join } from "node:path";
import { mkdirSync } from "node:fs";

requireFonts("the line-scale check");
console.log(describeFonts());
const kit = join(dirname(fileURLToPath(import.meta.url)), "../../..");
const args = process.argv.slice(2);
const doMeasure = args.includes("--measure");
const folder = args.find((a) => !a.startsWith("--"));
const pictures = folder ? join(folder, "line-scale") : null;
// The entries whose controls are compared, the first few of each role, and where their pictures go.
const CONTROLS = /^(Foundations\/Layout|Components|Patterns|Prototypes)\//;
const PER_ROLE = 4;
const tmp = join(kit, "tests/results/line-scale");
mkdirSync(tmp, { recursive: true });
const FIXED = ["button", "textbox", "menuitem", "row", "option", "treeitem", "tooltip", "checkbox", "radio", "switch", "columnheader", "tab"];
// Entries with flowing text, for pictures: dialogs, the prototypes (Messages, Files, the desktop,
// Tasks), lists, tooltips, the code view, menus, popovers, the type pages.
const FLOWING = /^(Components\/(Dialog|Tooltip|Code view|Popover|Text|List and Table|Menu)|Prototypes\/(Messages|Files|Desktop|Tasks)|Foundations\/Type) \//;
const r2 = (x) => Math.round(x * 100) / 100;
const slug = (s) => s.replace(/[^a-zA-Z0-9]+/g, "-").replace(/^-|-$/g, "").toLowerCase();
let failures = 0;
const t0 = Date.now();

const rec = await startHeadless({ folders: [kit], size: "1400x900" });
const c = new Canvas(rec);
try {
  // 1. The switch, on the Control sizes entry's buttons.
  await c.open("Control sizes", { scale: 1 });
  const want = { ours: { small: 16, regular: 18, large: 20 }, macos: { small: 15, regular: 16, large: 17 } };
  for (const lines of ["ours", "macos", "ours"]) {
    const st = await c.stage({ lines });
    if (st.settings.lines !== lines) { failures++; console.log(`FAIL line-scale.switch ${lines}: the stage says ${st.settings.lines}`); }
    for (const size of ["small", "regular", "large"]) {
      const m = await c.measure(`#size-${size}-button`, { ink: false });
      const lh = m.text?.[0]?.font?.line_height;
      const ok = lh === want[lines][size];
      if (!ok) failures++;
      console.log(`${ok ? "PASS" : "FAIL"} line-scale.switch ${lines} ${size}: the button's label on a ${lh} pt line (want ${want[lines][size]}), height ${m.bounds.points[3]}`);
    }
  }

  const { entries } = await c.entries();
  const shown = entries.filter((e) => !e.hidden);
  console.log(`line-scale: ${shown.length} entries`);
  const heights = [];
  for (const e of shown) {
    for (const scale of doMeasure ? [1, 2] : []) {
      const seen = {};
      for (const lines of ["ours", "macos"]) {
        try {
          await c.open(e.id, { scale, lines, appearance: "light" });
        } catch (err) { console.log(`REPORT line-scale.entry ${e.title}: could not open (${err.message})`); break; }
        const all = (await c.measure("entry", { ink: false }).catch(() => null))?.text ?? [];
        // Fixed-height controls (the first few of each role), each a picture of its own.
        const shots = new Map();
        if (CONTROLS.test(`${e.group} / ${e.title}`)) {
          for (const role of FIXED) {
            const f = await c.find(`role=${role}`).catch(() => null);
            for (const a of (f?.all ?? []).slice(0, PER_ROLE)) {
              const out = join(tmp, `${slug(e.id)}-${slug(a.id)}-${scale}-${lines}.png`);
              const r = await c.shot(`#${a.id}`, { scale, pad: 0, out }).catch(() => null);
              if (r) shots.set(a.id, { role, path: r.path, h: a.points[3], at: a.points.slice(0, 2) });
            }
          }
        }
        seen[lines] = { texts: new Map(all.map((t) => [t.id, t])), shots };
      }
      if (!seen.ours || !seen.macos) continue;
      // 2. Each control drawn the same, pixel for pixel, in both settings.
      // What differs, by cause: only the translucent backdrop behind the control (at most a few
      // levels: what is under a menu moved), the control itself moved with its container (a
      // centred dialog that grew shorter, a field below flowing text; its pixels then shift as a
      // whole, possibly to a half point), or its text within it (the rest: the failure).
      let checked = 0, differ = 0, backdrop = 0, moved = 0;
      for (const [id, a] of seen.ours.shots) {
        const b = seen.macos.shots.get(id);
        if (!b || a.h !== b.h) continue;
        checked++;
        const d = await c.diff(a.path, b.path).catch((err) => ({ error: err.message }));
        if (d.same) continue;
        const why = d.error ? "error" : d.maxDifference <= 8 ? "backdrop" : `${a.at}` !== `${b.at}` ? "moved" : "text";
        if (why === "backdrop") backdrop++;
        else if (why === "moved") moved++;
        else differ++;
        console.log(`REPORT line-scale.control @${scale} ${e.group} / ${e.title} ${a.role}#${id} (${a.h} pt high, at ${a.at} then ${b.at}): ${why}: ${d.error ?? `${d.pixels} pixels differ, box ${JSON.stringify(d.box)}, at most ${d.maxDifference}`}`);
      }
      if (checked) console.log(`${differ ? "REPORT" : "PASS"} line-scale.controls @${scale} ${e.group} / ${e.title}: ${checked} controls; ${differ} with their text drawn differently, ${moved} moved with their container, ${backdrop} with only their backdrop different`);
      // 3. What changes height (in points, so once).
      if (scale === 1) {
        let changed = 0, lowOurs = -Infinity, lowMac = -Infinity;
        for (const [id, t] of seen.ours.texts) {
          const tm = seen.macos.texts.get(id);
          if (!tm) continue;
          if (t.font?.line_height !== tm.font?.line_height) changed++;
          lowOurs = Math.max(lowOurs, t.baseline);
          lowMac = Math.max(lowMac, tm.baseline);
        }
        const up = Number.isFinite(lowOurs) ? r2(lowOurs - lowMac) : 0;
        heights.push({ title: `${e.group} / ${e.title}`, changed, up, texts: seen.ours.texts.size });
        console.log(`REPORT line-scale.entry ${e.group} / ${e.title}: ${changed} of ${seen.ours.texts.size} texts on another line; the lowest baseline ${up > 0 ? `${up} pt higher` : up < 0 ? `${-up} pt lower` : "where it was"}`);
      }
    }
    // 4. Pictures.
    if (pictures && FLOWING.test(`${e.group} / ${e.title}`)) {
      mkdirSync(pictures, { recursive: true });
      for (const lines of ["ours", "macos"]) {
        await c.open(e.id, { scale: 2, lines });
        await c.shot("entry", { appearance: "both", out: join(pictures, `${slug(e.group)}--${slug(e.title)}.${lines}.png`) }).catch((err) => console.log(`REPORT line-scale.picture ${e.title}: ${err.message}`));
      }
    }
  }
  heights.sort((a, b) => b.up - a.up);
  if (doMeasure) console.log("line-scale: entries by how much higher their lowest text sits under macOS's line heights:");
  for (const h of heights) if (h.changed) console.log(`  ${h.up} pt  ${h.title} (${h.changed} of ${h.texts} texts)`);
  await c.stage({ lines: "ours" });
} finally {
  c.close();
  await stopHeadless(rec);
}
console.log(`line-scale: ${Math.round((Date.now() - t0) / 1000)} s`);
process.exit(failures ? 1 : 0);
