// The canvas's line heights, ours and macOS's (T212; design/tokens.md, "macOS's line heights"),
// in a headless canvas of its own on the whole of kit/. Inside the build machine, from kit/:
//   node apps/canvas/test/line-scale.mjs [PICTURES]
//
// 1. The switch: one text's line height in each setting, flipped live and back (PASS or FAIL).
// 2. Fixed-height controls (buttons, fields, menu items, rows, options, tooltips, boxes): for every
//    entry, at scales 1 and 2, each control's text baseline from the control's top, in device
//    pixels, in both settings, and whether it is on the pixel grid. A control whose height is the
//    same in both and whose text moved or left the grid is a REPORT line with the numbers.
// 3. What changes height: for every entry, how many texts take another line, and how far up the
//    lowest text's baseline moves (REPORT lines).
// 4. With PICTURES, a picture of each entry with flowing text in both settings, light and dark,
//    at scale 2, in PICTURES/line-scale/.
import { Canvas, startHeadless, stopHeadless } from "../../../packages/canvas/node/control/client.mjs";
import { describeFonts, requireFonts } from "@rouge-kit/cli/fonts";
import { fileURLToPath } from "node:url";
import { dirname, join } from "node:path";
import { mkdirSync } from "node:fs";

requireFonts("the line-scale check");
console.log(describeFonts());
const kit = join(dirname(fileURLToPath(import.meta.url)), "../../..");
const pictures = process.argv[2] ? join(process.argv[2], "line-scale") : null;
const FIXED = ["button", "textbox", "menuitem", "row", "option", "treeitem", "tooltip", "checkbox", "radio", "switch", "columnheader", "tab"];
// Entries with flowing text, for pictures: dialogs, the prototypes, lists, tooltips, the code view.
const FLOWING = /dialog|alert|messages|files|desktop|notes|tasks|list|tooltip|code|text|table|sidebar|menu|popover|sheet|banner|card|empty/i;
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
    for (const scale of [1, 2]) {
      const seen = {};
      for (const lines of ["ours", "macos"]) {
        try {
          await c.open(e.id, { scale, lines, appearance: "light" });
        } catch (err) { console.log(`REPORT line-scale.entry ${e.title}: could not open (${err.message})`); break; }
        const all = (await c.measure("entry", { ink: false }).catch(() => null))?.text ?? [];
        // Each text's innermost fixed control, from the tree; the control's box from `find`.
        const owner = new Map();
        const walk = (ns, ctl) => {
          for (const n of ns ?? []) {
            const here = FIXED.includes(n.role) ? { id: n.id, role: n.role } : ctl;
            if (here) owner.set(n.id, here);
            walk(n.children, here);
          }
        };
        walk(await c.tree());
        const boxes = new Map();
        for (const role of FIXED) {
          const f = await c.find(`role=${role}`).catch(() => null);
          for (const a of f?.all ?? []) boxes.set(a.id, a.points);
        }
        seen[lines] = { texts: new Map(all.map((t) => [t.id, t])), owner, boxes };
      }
      if (!seen.ours || !seen.macos) continue;
      // 2. Each control's own text, against the control's top.
      let checked = 0, moved = 0, offGrid = 0;
      for (const [id, t] of seen.ours.texts) {
        const k = seen.ours.owner.get(id);
        const box = k && seen.ours.boxes.get(k.id), boxMac = k && seen.macos.boxes.get(k.id);
        const tm = seen.macos.texts.get(id);
        if (!k || !box || !boxMac || !tm || box[3] !== boxMac[3]) continue;
        checked++;
        const dOurs = (t.baseline - box[1]) * scale, dMac = (tm.baseline - boxMac[1]) * scale;
        const lost = t.baselineOnPixelGrid && !tm.baselineOnPixelGrid;
        if (Math.abs(dOurs - dMac) > 0.01 || lost) {
          if (Math.abs(dOurs - dMac) > 0.01) moved++;
          if (lost) offGrid++;
          console.log(`REPORT line-scale.control @${scale} ${e.title} ${k.role}#${k.id} text#${id}: baseline ${r2(dOurs)} px from the top in ours, ${r2(dMac)} in macOS's (${t.font?.line_height} -> ${tm.font?.line_height} pt line, ${box[3]} pt high)${lost ? ", off the pixel grid" : ""}`);
        }
      }
      console.log(`${moved || offGrid ? "REPORT" : "PASS"} line-scale.controls @${scale} ${e.title}: ${checked} control texts, ${moved} moved, ${offGrid} left the pixel grid`);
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
    if (pictures && FLOWING.test(`${e.group} ${e.title}`)) {
      mkdirSync(pictures, { recursive: true });
      for (const lines of ["ours", "macos"]) {
        await c.open(e.id, { scale: 2, lines });
        await c.shot("entry", { appearance: "both", out: join(pictures, `${slug(e.group)}--${slug(e.title)}.${lines}.png`) }).catch((err) => console.log(`REPORT line-scale.picture ${e.title}: ${err.message}`));
      }
    }
  }
  heights.sort((a, b) => b.up - a.up);
  console.log("line-scale: entries by how much higher their lowest text sits under macOS's line heights:");
  for (const h of heights) if (h.changed) console.log(`  ${h.up} pt  ${h.title} (${h.changed} of ${h.texts} texts)`);
  await c.stage({ lines: "ours" });
} finally {
  c.close();
  await stopHeadless(rec);
}
console.log(`line-scale: ${Math.round((Date.now() - t0) / 1000)} s`);
process.exit(failures ? 1 : 0);
