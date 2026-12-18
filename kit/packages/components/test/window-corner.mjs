// The window's corner on drawn pixels (T014; design/tokens.md, "Corners"), from the snapshot of
// "Window corners: compare":
//
//   node test/window-corner.mjs <snapshot folder> [scale]
//
// - The corner at the window radius (`corner-window`, black on white) has the outline of macOS 27's
//   window corner, measured from a window's own mask at scale 1 in the test VM: at every pixel row
//   of the corner, the outline's place (the row's clear area) within 0.35 pt of macOS's. Checked at
//   scale 1, where the measurement was made; at other scales the corner is checked against the
//   same outline averaged over a point's rows.
// - The window's controls sit on the corner's diagonal: the close control's centre 19 pt from the
//   frame's left and top edges in a title bar, 22 with a toolbar of large controls, centred on them
//   in its 44 pt bar (T126; macOS 27: 16 and 26 in its 32 and 52 pt bars).
// The exit status is the number of failed checks.
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { readPng, devBox, at } from "./picture.mjs";

const [dir, scaleArg = "1"] = process.argv.slice(2);
const scale = Number(scaleArg);
let failed = 0;
const check = (name, ok, detail) => { if (!ok) failed++; console.log(`${ok ? "PASS" : "FAIL"} ${name}: ${detail}`); };

// macOS 27.0.1, every window kind, top left corner: the clear area of each pixel row (points, at
// scale 1), rows 1 to 23; row 0 is left out (a lighter hairline), rows from 24 on are 0.
const MACOS = [10.05, 7.90, 6.42, 5.26, 4.28, 3.47, 2.73, 2.14, 1.73, 1.37, 0.95, 0.85, 0.72, 0.59, 0.47, 0.37, 0.30, 0.23, 0.18, 0.14, 0.10, 0.06, 0.03];

const file = readdirSync(dir).find((f) => /window-corners-compare\.tree\.json$/.test(f));
if (!file) { console.log(`FAIL no "Window corners: compare" entry in ${dir}`); process.exit(1); }
const slug = file.replace(/\.tree\.json$/, "");
const tree = JSON.parse(readFileSync(join(dir, file), "utf8"));
const pic = readPng(join(dir, `${slug}.light.png`), scale);
const [ox, oy] = tree.bounds;
const byId = {};
(function walk(n) { if (n.id) byId[n.id] = n; for (const c of n.children ?? []) walk(c); })(tree);

// The corner: the clear area of each point-tall row of the top left corner, in points.
const corner = byId["corner-window"];
if (!corner) check("window-corner.found", false, "no corner-window in the tree");
else {
  const box = [corner.bounds[0] - ox, corner.bounds[1] - oy, corner.bounds[2], corner.bounds[3]];
  const [x0, y0] = devBox(pic, box);
  const per = Math.round(scale);
  const rows = [];
  for (let row = 0; row < 26; row++) {
    let clear = 0;
    for (let sub = 0; sub < per; sub++) {
      for (let x = 0; x < 32 * per; x++) {
        const p = at(pic, x0 + x, y0 + row * per + sub);
        clear += Math.min(1, Math.max(0, (p[0] + p[1] + p[2]) / 3 / 255));
      }
    }
    rows.push(clear / per / per);
  }
  const gaps = MACOS.map((m, i) => Math.abs(rows[i + 1] - m));
  const worst = Math.max(...gaps);
  check("window-corner.macos-outline", worst <= 0.35,
    `largest gap ${worst.toFixed(2)} pt at row ${gaps.indexOf(worst) + 1}; ours ${rows.slice(1, 12).map((v) => v.toFixed(2)).join(" ")}; macOS ${MACOS.slice(0, 11).join(" ")}`);
}

for (const [id, want] of [["corner-after-title", 19], ["corner-after-toolbar", 22]]) {
  const frame = byId[id], close = byId[`${id}-close`];
  if (!frame || !close) { check(`window-corner.controls.${id}`, false, "frame or close control not in the tree"); continue; }
  const cx = close.bounds[0] + close.bounds[2] / 2 - frame.bounds[0], cy = close.bounds[1] + close.bounds[3] / 2 - frame.bounds[1];
  check(`window-corner.controls.${id}`, Math.abs(cx - want) <= 0.5 && Math.abs(cy - want) <= 0.5, `close control's centre at ${cx}, ${cy}; wanted ${want}, ${want}`);
}
// Not process.exit(): it tears the process down while the engine's own threads are still at work,
// and now and then (4 runs in 40 here, on both architectures) the process then never ends. The
// script leaves no handle open, so it ends by itself (see checks.mjs).
process.exitCode = failed;
