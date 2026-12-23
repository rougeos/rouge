// Icons at scale 1, centering measured (T041; docs/icons-at-1x.md, "Centered lines"): for the
// whole set at the controls' sizes, whether each way of drawing keeps an icon's mirror symmetry,
// and how far it moves the ink's center of mass off the icon's center (src/icon-fit.ts).
//
//   node packages/components/test/icons-at-1x-center.ts [--json out.json]
//
// An icon is symmetric about its vertical (or horizontal) center line when every pixel's coverage
// equals its mirror's to within one sample of the model's 8 × 8 (1/64): the model, not the
// renderer's pixels. "Before" is today's drawing. The shift is measured, along each axis, over the
// icons symmetric about that axis before, whose ink is then centered: |center of mass − center|,
// in device pixels. "Within 1/8" repeats the count with a looser test (each pixel within 8
// samples of its mirror), to show how far off the ones that fail are. Also counts: the icons with
// a straight stem on a center line, those where that stem shares a subpath with another straight
// stem, and for each way the icons with two parallel stems less than one clear pixel apart.
import { writeFileSync } from "node:fs";
import * as icons from "@rouge-kit/icons";
import { drawing, raster, mirrored, crowded, sharesCenterStem, type FitMode } from "../src/icon-fit.ts";

const jsonAt = process.argv.indexOf("--json");
const MODES: FitMode[] = ["today", "width", "fitted", "mixed", "centerSoft", "center2px", "fitted2px"];

type Any = { name: string; o: string; f?: string };
const set: Any[] = [...new Map(Object.values(icons as Record<string, Any>).filter((i) => i && typeof i.o === "string").map((i) => [i.name, i])).values()];

const median = (xs: number[]) => { const s = [...xs].sort((a, b) => a - b); return s.length ? s[(s.length - 1) >> 1] : NaN; };
const r2 = (v: number) => Math.round(v * 100) / 100;

const symmetric = (cov: Float32Array, px: number, axis: 0 | 1) => mirrored(cov, px, axis);

function centerOfMass(cov: Float32Array, px: number): [number, number] {
  let s = 0, sx = 0, sy = 0;
  for (let y = 0; y < px; y++) for (let x = 0; x < px; x++) { const v = cov[y * px + x]; s += v; sx += v * (x + 0.5); sy += v * (y + 0.5); }
  return s ? [sx / s, sy / s] : [px / 2, px / 2];
}

const rows: Record<string, unknown>[] = [];
for (const px of [16, 14, 12]) {
  for (const filled of [false, true]) {
    const list = set.filter((i) => !filled || i.f);
    const before = list.map((i) => { const cov = raster(drawing(i as never, px, 1.75, filled, "today")); return [symmetric(cov, px, 0), symmetric(cov, px, 1)] as const; });
    const line: Record<string, unknown> = { px, kind: filled ? "filled" : "outline", icons: list.length, symmetricBefore: { lr: before.filter((b) => b[0]).length, tb: before.filter((b) => b[1]).length } };
    for (const mode of MODES) {
      let keptLr = 0, keptTb = 0, looseLr = 0, looseTb = 0, crowd = 0;
      const shiftLr: number[] = [], shiftTb: number[] = [], lost: string[] = [], tight: string[] = [];
      list.forEach((i, n) => {
        const d = drawing(i as never, px, 1.75, filled, mode);
        const cov = raster(d);
        const [cx, cy] = centerOfMass(cov, px);
        if (crowded(d)) { crowd++; tight.push(i.name); }
        if (before[n][0]) {
          if (symmetric(cov, px, 0)) keptLr++; else lost.push(i.name);
          if (mirrored(cov, px, 0, 1 / 8)) looseLr++;
          shiftLr.push(Math.abs(cx - px / 2));
        }
        if (before[n][1]) {
          if (symmetric(cov, px, 1)) keptTb++; else lost.push(i.name);
          if (mirrored(cov, px, 1, 1 / 8)) looseTb++;
          shiftTb.push(Math.abs(cy - px / 2));
        }
      });
      line[mode] = {
        keptLr, keptTb, looseLr, looseTb, crowded: crowd,
        shiftLrMedian: r2(median(shiftLr)), shiftLrWorst: r2(Math.max(...shiftLr)), shiftTbMedian: r2(median(shiftTb)), shiftTbWorst: r2(Math.max(...shiftTb)),
        lost: [...new Set(lost)], tight,
      };
    }
    if (!filled) {
      const centerSoft = list.filter((i) => drawing(i as never, px, 1.75, false, "centerSoft").subpaths.some((s) => s.width !== undefined));
      line.withCenterStem = centerSoft.length;
      line.sharedSubpath = list.filter((i) => sharesCenterStem(i as never, px)).map((i) => i.name);
    }
    rows.push(line);
  }
}

for (const r of rows) {
  const b = r.symmetricBefore as { lr: number; tb: number };
  console.log(`\n${r.px} px ${r.kind} (${r.icons} icons): symmetric before, left-right ${b.lr}, top-bottom ${b.tb}` + (r.kind === "outline" ? `; with a center stem ${r.withCenterStem}; center stem sharing a subpath ${(r.sharedSubpath as string[]).length}` : ""));
  for (const m of MODES) {
    const v = r[m] as Record<string, number>;
    console.log(`  ${m.padEnd(10)} kept L-R ${String(v.keptLr).padStart(4)} (within 1/8 ${String(v.looseLr).padStart(4)})  T-B ${String(v.keptTb).padStart(4)} (${String(v.looseTb).padStart(4)}) | shift L-R median ${v.shiftLrMedian.toFixed(2)} worst ${v.shiftLrWorst.toFixed(2)} | T-B median ${v.shiftTbMedian.toFixed(2)} worst ${v.shiftTbWorst.toFixed(2)} | crowded ${v.crowded}`);
  }
}
const at = (px: number, kind: string) => rows.find((r) => r.px === px && r.kind === kind)!;
const shared = at(16, "outline").sharedSubpath as string[];
console.log(`\ncenter stem sharing a subpath with another stem, at 16 px: ${shared.join(", ")}`);
for (const m of ["centerSoft", "center2px"]) for (const px of [16, 14, 12]) console.log(`${m} ${px} px, symmetric before and not after: ${((at(px, "outline")[m] as { lost: string[] }).lost).join(", ")}`);
for (const px of [16, 14, 12]) console.log(`fitted2px ${px} px, crowded and not crowded today: ${((at(px, "outline").fitted2px as { tight: string[] }).tight.filter((n) => !(at(px, "outline").today as { tight: string[] }).tight.includes(n))).length}`);
if (jsonAt > 0) writeFileSync(process.argv[jsonAt + 1], JSON.stringify(rows, null, 1));
