// Icons at scale 1, measured (T041; docs/icons-at-1x.md): for each size and stroke the controls
// use, the share of touched pixels that are fully opaque ("crisp") and where straight stems' edges
// fall against the pixel grid, today and for each way of fitting them (src/icon-fit.ts).
//
//   node packages/components/test/icons-at-1x.ts [--all] [--json out.json]
//
// Without --all: the dozen icons of the canvas comparison. With --all: every icon of the set
// (outline), and every filled twin. Pixels come from icon-fit's rasteriser (area coverage from
// 8 × 8 samples a pixel); `test/icons-at-1x-drawn.mjs` checks it against the renderer's own.
import { writeFileSync } from "node:fs";
import * as icons from "@rouge-kit/icons";
import { drawing, raster, crisp, stemOffsets, type FitMode } from "../src/icon-fit.ts";
import { COMPARED, SIZES } from "../src/icon-fit-cases.ts";

const all = process.argv.includes("--all");
const jsonAt = process.argv.indexOf("--json");
// --scale 1.5: the same sizes on a display at that scale (sizes whose pixel count is not whole
// are left out: the icon's box itself does not land on whole pixels there).
const scaleAt = process.argv.indexOf("--scale");
const scale = scaleAt > 0 ? Number(process.argv[scaleAt + 1]) : 1;
const MODES: FitMode[] = ["today", "width", "fitted", "mixed"];

type Any = { name: string; o: string; f?: string };
const set: Any[] = all
  ? [...new Map(Object.values(icons as Record<string, Any>).filter((i) => i && typeof i.o === "string").map((i) => [i.name, i])).values()]
  : COMPARED.map((n) => (icons as Record<string, Any>)[n]);

const median = (xs: number[]) => { const s = [...xs].sort((a, b) => a - b); return s.length ? s[(s.length - 1) >> 1] : NaN; };
const r2 = (v: number) => Math.round(v * 100) / 100;

const rows: Record<string, unknown>[] = [];
for (const { px: pt, stroke, use } of SIZES) {
  const px = pt * scale;
  if (!Number.isInteger(px)) { console.log(`${pt} pt at ${scale}: ${px} px, not whole; left out`); continue; }
  for (const filled of [false, true]) {
    if (filled && stroke !== 1.75) continue; // a twin is the same at every stroke
    const list = set.filter((i) => (filled ? i.f : i.o)); // a drawing that is only filled has no outline
    const line: Record<string, unknown> = { px, stroke: filled ? "filled" : stroke, use, icons: list.length };
    for (const mode of MODES) {
      const cr: number[] = [], offs: number[] = [];
      let lightest = 1;
      for (const i of list) {
        const d = drawing(i as never, px, stroke, filled, mode);
        const c = crisp(raster(d));
        cr.push(c);
        offs.push(...stemOffsets(d));
        lightest = Math.min(lightest, c);
      }
      const onGrid = offs.filter((o) => o < 0.05).length / (offs.length || 1);
      line[mode] = { crisp: r2(median(cr)), crispLow: r2(Math.min(...cr)), crispHigh: r2(Math.max(...cr)), stemEdgesOnGrid: r2(onGrid), stemEdgeOffset: r2(offs.reduce((a, b) => a + b, 0) / (offs.length || 1)), width: r2(drawing(list[0] as never, px, stroke, filled, mode).width) };
    }
    rows.push(line);
  }
}

for (const r of rows) {
  const f = (m: FitMode) => { const v = r[m] as Record<string, number>; return `${v.crisp.toFixed(2)} (${v.crispLow.toFixed(2)}–${v.crispHigh.toFixed(2)}) edges on grid ${v.stemEdgesOnGrid.toFixed(2)}, off ${v.stemEdgeOffset.toFixed(2)} px, line ${v.width}`; };
  console.log(`${String(r.px).padStart(2)} px ${String(r.stroke).padEnd(6)} n=${String(r.icons).padEnd(4)} | today ${f("today")} | width ${f("width")} | fitted ${f("fitted")} | mixed ${f("mixed")}   [${r.use}]`);
}
if (!all && scale === 1) {
  console.log("\nper icon, crisp today → width → fitted:");
  for (const { px, stroke } of SIZES.filter((s) => s.stroke === 1.75)) {
    for (const filled of [false, true]) {
      const parts = set.filter((i) => !filled || i.f).map((i) => `${i.name}${filled ? "·f" : ""} ${MODES.map((m) => crisp(raster(drawing(i as never, px, stroke, filled, m))).toFixed(2)).join("→")}`);
      console.log(`${px} px ${filled ? "filled " : "outline"}: ${parts.join(", ")}`);
    }
  }
}
if (jsonAt > 0) writeFileSync(process.argv[jsonAt + 1], JSON.stringify(rows, null, 1));
