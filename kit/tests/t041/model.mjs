// T041, a trial: `model.mjs cases` writes every icon at the sizes in use; `model.mjs compare FILE` reads the core's fits of
// them and compares each with the model's, number by number.
import { readFileSync } from "node:fs";
import * as icons from "../../packages/icons/src/index.ts";
const { drawing, pathLayers, raster } = await import(process.env.MODEL ?? "./icon-fit.ts");
const SIZES = [[16, 1.75], [14, 1.75], [12, 1.75], [16, 2], [14, 2.5], [12, 2], [12, 3], [10, 3], [8, 3], [24, 1.75], [15, 1.75], [20, 1.5], [32, 1.75]];
const set = Object.values(icons).filter((i) => i && typeof i === "object" && typeof i.o === "string");
const cases = SIZES.flatMap(([px, stroke]) => set.flatMap((i) => [[i, px, stroke, false], ...(i.f ? [[i, px, stroke, true]] : [])]));
if (process.argv[2] === "cases") process.stdout.write(cases.map(([i, px, s, f]) => [px, s, f ? 1 : 0, 24, i.o, i.f ?? ""].join("\t")).join("\n") + "\n");
else {
  const lines = readFileSync(process.argv[3], "utf8").split("\n").slice(0, cases.length);
  let same = 0, unfitted = 0, close = 0, longest = 0; const bad = [];
  cases.forEach(([i, px, stroke, filled], k) => {
    const today = JSON.stringify(drawing(i, px, stroke, filled, "today")), d = drawing(i, px, stroke, filled, "centerSoft");
    const want = i.o === "" || JSON.stringify(d) === today && !filled ? "-" : pathLayers(d).map((l) => `${l.width}:${l.data}`).join("|");
    longest = Math.max(longest, want.length);
    if (lines[k] === want) return want === "-" ? unfitted++ : same++;
    const nums = (s) => s.match(/-?[\d.]+(?:e-?\d+)?/g)?.map(Number) ?? [];
    const [a, b] = [nums(lines[k] ?? ""), nums(want)];
    const shape = (s) => s.replace(/-?[\d.]+(?:e-?\d+)?/g, "#");
    if (shape(lines[k] ?? "") === shape(want) && a.every((v, j) => Math.abs(v - b[j]) <= 0.0011)) return close++;
    bad.push(`${i.name} ${px}/${stroke} ${filled ? "filled" : "outline"}`);
    if (bad.length <= 6) console.log(bad.at(-1), "\n  core ", (lines[k] ?? "").slice(0, 300), "\n  model", want.slice(0, 300));
  });
  console.log(`${cases.length} drawings of ${set.length} icons: ${same} fitted alike to the digit, ${close} within a thousandth of a pixel, ${unfitted} left as they are by both, ${bad.length} different; the longest path ${longest}`);
  if (bad.length) { console.log(bad.slice(0, 60).join(", ")); if (bad.length > 17) process.exit(1); }
}
