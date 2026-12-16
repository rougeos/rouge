// Our icon rendering against a reference renderer (resvg), per icon, at the snapshot's scale.
//
//   node test/icons-vs-resvg.mjs <snapshot folder> <resvg binary> [scale]
//
// For each labelled icon of the "Icons against resvg" entry, renders the same path data as an SVG
// (24 grid, stroke 1.75, round caps and joins, or the filled twin) with resvg at the icon's device
// size, and compares coverage pixel by pixel: the mean and largest difference (0 to 1) and the
// shift between the two inks' centres, in device pixels.
import { readFileSync, writeFileSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { execFileSync } from "node:child_process";
import * as icons from "@rouge-kit/icons";
import { readPng, devBox, at, round } from "./picture.mjs";

const [dir, resvg, scaleArg = "2"] = process.argv.slice(2);
const scale = Number(scaleArg);
const slug = "components-foundations--icons-against-resvg";
const tree = JSON.parse(readFileSync(join(dir, `${slug}.tree.json`), "utf8"));
const pic = readPng(join(dir, `${slug}.light.png`), scale);
const [ox, oy] = tree.bounds;
const tmp = mkdtempSync(join(tmpdir(), "icons-resvg-"));
const camel = (n) => n.replace(/-([a-z0-9])/g, (_, x) => x.toUpperCase());

const found = [];
(function walk(n) { if (n.role === "image" && /@\d+$/.test(n.label ?? "")) found.push(n); for (const c of n.children ?? []) walk(c); })(tree);

const coverage = (p, bg = 255) => (bg - (p[0] + p[1] + p[2]) / 3) / bg;
const rows = [];
for (const n of found) {
  const [name, size] = n.label.split("@");
  const filled = name.endsWith("-filled");
  const icon = icons[camel(filled ? name.slice(0, -7) : name)];
  const box = [n.bounds[0] - ox, n.bounds[1] - oy, n.bounds[2], n.bounds[3]];
  const [x0, y0, x1, y1] = devBox(pic, box);
  const px = x1 - x0;
  const body = filled
    ? `<path d="${icon.f}" fill="#000"/>`
    : `<path d="${icon.o}" fill="none" stroke="#000" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/>`;
  const svg = join(tmp, "i.svg"), png = join(tmp, "i.png");
  writeFileSync(svg, `<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24"><rect width="24" height="24" fill="#fff"/>${body}</svg>`);
  execFileSync(resvg, ["-w", String(px), "-h", String(px), svg, png]);
  const ref = readPng(png, 1);
  let sum = 0, max = 0, wa = 0, xa = 0, ya = 0, wb = 0, xb = 0, yb = 0;
  for (let y = 0; y < px; y++) for (let x = 0; x < px; x++) {
    const a = Math.max(0, coverage(at(pic, x0 + x, y0 + y))), b = Math.max(0, coverage(at(ref, x, y)));
    const d = Math.abs(a - b); sum += d; max = Math.max(max, d);
    wa += a; xa += a * x; ya += a * y; wb += b; xb += b * x; yb += b * y;
  }
  rows.push({ icon: n.label, device_px: px, mean_diff: round(sum / (px * px)), max_diff: round(max), ink_ratio: round(wa / wb), centre_shift: [round(xa / wa - xb / wb), round(ya / wa - yb / wb)] });
}
rmSync(tmp, { recursive: true });
for (const r of rows) console.log(JSON.stringify(r));
const worst = rows.reduce((m, r) => Math.max(m, Math.abs(r.centre_shift[0]), Math.abs(r.centre_shift[1])), 0);
console.log(`\n${rows.length} icons; largest centre shift ${worst} device px; mean difference ${round(rows.reduce((s, r) => s + r.mean_diff, 0) / rows.length)}`);
