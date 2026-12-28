// Toolbar controls one size up (T013; scale.ts, TOOLBAR_SIZE), from the snapshot of
// "Toolbar: control size (compare)":
//
//   node test/toolbar-size.mjs <snapshot folder> [scale]
//
// In the first window (no size given) the Back button, the view control and the search field are
// drawn 28 pt tall, the sidebar rows' height; in the second (size="regular") 24 pt. Measured on the
// pixels: the run of rows, down the control's middle, that differ from the toolbar's
// background. Light and dark. And, from the layout, the bar's 8 pt (T454): between the view
// control and the search field stands the group of two actions, 8 from each. The exit status is the number of failed checks.
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { readPng, devBox, at } from "./picture.mjs";

const [dir, scaleArg = "1"] = process.argv.slice(2);
const scale = Number(scaleArg);
let failed = 0;
const check = (name, ok, detail) => { if (!ok) failed++; console.log(`${ok ? "PASS" : "FAIL"} ${name}: ${detail}`); };
const dist = (a, b) => Math.max(Math.abs(a[0] - b[0]), Math.abs(a[1] - b[1]), Math.abs(a[2] - b[2]));

const file = readdirSync(dir).find((f) => /toolbar-control-size-compare\.tree\.json$/.test(f));
if (!file) { console.log(`FAIL toolbar-size.found: no "Toolbar: control size (compare)" entry in ${dir}`); process.exit(1); }
const tree = JSON.parse(readFileSync(join(dir, file), "utf8"));
const [ox, oy] = tree.bounds;
const found = { Back: [], View: [], Search: [] };
(function walk(n) {
  if (n.role === "button" && n.label === "Back") found.Back.push(n);
  if (n.role === "radiogroup" && n.label === "View") found.View.push(n);
  if (n.role === "textbox" && n.label === "Search") found.Search.push(n);
  for (const c of n.children ?? []) walk(c);
})(tree);

for (const mode of ["light", "dark"]) {
  const pic = readPng(join(dir, file.replace(".tree.json", `.${mode}.png`)), scale);
  for (const [what, nodes] of Object.entries(found)) {
    if (nodes.length !== 2) { check(`toolbar-size.${what}.${mode}`, false, `${nodes.length} found, wanted 2`); continue; }
    nodes.sort((a, b) => a.bounds[1] - b.bounds[1]);
    nodes.forEach((n, i) => {
      const want = i === 0 ? 28 : 24;
      const [x, y, w, h] = n.bounds;
      // The column down the control's middle (clear of its rounded corners; an icon or text there
      // lies inside the fill, so the fill's first and last rows still bound the run), from 4 pt
      // above it to 4 pt below (inside the bar: the controls are 8 from its top, T126); the
      // background is its top pixel.
      const [cx, top] = devBox(pic, [x + w / 2 - ox, y - 4 - oy, 0, 0]);
      const [, bottom] = devBox(pic, [0, y + h + 4 - oy, 0, 0]);
      const bg = at(pic, cx, top);
      let first = -1, last = -1;
      for (let yy = top; yy < bottom; yy++) if (dist(at(pic, cx, yy), bg) > 3) { if (first < 0) first = yy; last = yy; }
      const drawn = first < 0 ? 0 : (last - first + 1) / scale;
      check(`toolbar-size.${what}.${i === 0 ? "default" : "regular"}.${mode}`, Math.abs(drawn - want) <= 1 / scale && Math.abs(h - want) < 0.01,
        `laid out ${h} pt, drawn ${drawn} pt; wanted ${want}`);
    });
  }
}
const actions = [];
(function walk(n) {
  if (n.role === "button" && (n.label === "New Folder" || n.label === "Share")) actions.push(n);
  for (const c of n.children ?? []) walk(c);
})(tree);
actions.sort((a, b) => a.bounds[1] - b.bounds[1] || a.bounds[0] - b.bounds[0]);
if (found.View.length !== 2 || found.Search.length !== 2 || actions.length !== 4) {
  check("toolbar-size.spacing", false, `view ${found.View.length}, search ${found.Search.length}, actions ${actions.length}; wanted 2, 2, 4`);
} else {
  found.View.forEach((view, i) => {
    const [first, last] = [actions[2 * i].bounds, actions[2 * i + 1].bounds];
    const search = found.Search[i].bounds;
    const before = first[0] - (view.bounds[0] + view.bounds[2]);
    const after = search[0] - (last[0] + last[2]);
    check(`toolbar-size.spacing.${i === 0 ? "default" : "regular"}`, Math.abs(before - 8) < 0.01 && Math.abs(after - 8) < 0.01,
      `${before} pt before the actions, ${after} pt after; wanted 8`);
  });
}
// Not process.exit(): it tears the process down while the engine's own threads are still at work,
// and now and then (4 runs in 40 here, on both architectures) the process then never ends. The
// script leaves no handle open, so it ends by itself (see checks.mjs).
process.exitCode = failed;
