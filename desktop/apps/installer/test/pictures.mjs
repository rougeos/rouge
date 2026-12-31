// What a person can read on the installer's pages, from the canvas's pictures of them:
//
//   node ../desktop/apps/installer/test/pictures.mjs <pictures of desktop/apps/installer> [scale]
//
// A checkbox has its words beside it, a list shows what is chosen, and no sentence is cut off at the
// page's edge. The names in the accessibility tree say none of that: on 2026-12-29 the box that agrees
// to lose other disks was named there and stood on the page without a word. The exit status is the
// number of failed checks.
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { readPng } from "../../../../kit/packages/components/test/picture.mjs";

const [folder, scaleArg = "2"] = process.argv.slice(2);
const scale = Number(scaleArg);
// A page's line holds 100 letters at most; a longer text that is one line tall was cut.
const LETTERS = 102;
const ONE_LINE = 20;

const all = node => [node, ...(node.children ?? []).flatMap(all)];

let failed = 0;
const seen = { checkbox: 0, list: 0, sentence: 0 };
const check = (kind, name, ok, detail) => {
  seen[kind] += 1;
  failed += ok ? 0 : 1;
  console.log(`${ok ? "PASS" : "FAIL"} installer.${kind}: ${name}: ${detail}`);
};

for (const file of readdirSync(folder).filter(f => f.endsWith(".tree.json")).sort()) {
  const slug = file.slice(0, -".tree.json".length);
  const tree = JSON.parse(readFileSync(join(folder, file), "utf8"));
  const [left, top] = tree.bounds;
  const pic = readPng(join(folder, `${slug}.light.png`));
  const inkIn = (x0, y0, x1, y1) => {
    const at = (x, y) => (Math.round(y * scale) * pic.w + Math.round(x * scale)) * 4;
    const ground = pic.px[at(x1, y0)];
    let ink = 0;
    for (let y = y0; y < y1; y += 1 / scale) for (let x = x0; x < x1; x += 1 / scale) if (Math.abs(pic.px[at(x, y)] - ground) > 60) ink += 1;
    return ink;
  };
  for (const n of all(tree)) {
    const [x, y, w, h] = [n.bounds[0] - left, n.bounds[1] - top, n.bounds[2], n.bounds[3]];
    if (n.role === "checkbox") check("checkbox", `${slug} "${n.label}"`, inkIn(x + 20, y + 2, x + 80, y + h - 2) > 40, "words beside the box");
    if (n.role === "button" && n.states?.includes("collapsed")) check("list", `${slug} "${n.label}"`, !!n.children?.some(c => c.label), "shows what is chosen");
    if (n.role === "text" && (n.label?.length ?? 0) > LETTERS) check("sentence", `${slug} "${n.label.slice(0, 40)}…"`, h > ONE_LINE, `${n.label.length} letters, ${h} pt tall, ${w} wide`);
  }
}
for (const [kind, count] of Object.entries(seen)) if (count === 0) { failed += 1; console.log(`FAIL installer.${kind}: none was found in ${folder}`); }
process.exit(failed);
