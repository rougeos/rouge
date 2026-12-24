// T041, a trial: which pictures of two snapshot folders differ, pixel for pixel. same.mjs BEFORE AFTER SCALE [FILES]
import { readdirSync, mkdirSync, copyFileSync } from "node:fs";
import { join } from "node:path";
import { readPng } from "../../packages/components/test/picture.mjs";
const [before, after, scale, files] = process.argv.slice(2);
const names = readdirSync(before).filter((f) => f.endsWith(".png"));
const other = readdirSync(after).filter((f) => f.endsWith(".png"));
let same = 0; const changed = [];
for (const f of names) {
  if (!other.includes(f)) { changed.push(`${f}: missing`); continue; }
  const [a, b] = [readPng(join(before, f), 1), readPng(join(after, f), 1)];
  let n = 0;
  if (a.w !== b.w || a.h !== b.h) n = -1;
  else for (let i = 0; i < a.px.length; i += 4) if (a.px[i] !== b.px[i] || a.px[i + 1] !== b.px[i + 1] || a.px[i + 2] !== b.px[i + 2] || a.px[i + 3] !== b.px[i + 3]) n++;
  if (!n) { same++; continue; }
  changed.push(`${f}: ${n < 0 ? `size ${a.w}x${a.h}, ${b.w}x${b.h}` : `${n} pixels`}`);
  if (files) for (const [w, d] of [["before", before], ["after", after]]) { mkdirSync(join(files, w), { recursive: true }); copyFileSync(join(d, f), join(files, w, f)); }
}
console.log(`scale ${scale}: ${names.length} pictures, ${same} the same, ${changed.length} changed${other.length === names.length ? "" : `, ${other.length} after`}`);
for (const c of changed) console.log(`  ${c}`);
