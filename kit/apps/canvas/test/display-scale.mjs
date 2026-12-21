// The display scale pictures are shown one picture pixel on one device pixel at scale 2 (T289;
// entries/displayScale.canvas.tsx): in a snapshot of the "Lab/Display scale" entries at scale 2,
// the region where each picture is drawn is the picture itself, byte for byte.
//
//   node packages/canvas/node/cli.mjs snapshot apps/canvas --only "Lab/Display scale/*" --scale 2 --out <dir>
//   node apps/canvas/test/display-scale.mjs <dir>
//
// For each picture element in the entries "Exact and shrunk at 1.25", "… at 1.5", "… at 1.75" and
// "The 1 pt line", in light and dark (the dark picture lies over the light one and shows in dark):
// - its box is half the picture's pixel size in points and starts on a whole device pixel;
// - every pixel of the box in the snapshot equals the picture's (8-bit RGB), and the largest
//   difference and the count of pixels that differ are printed whatever the verdict.
// The flipping picture shows its first choice ("Exact") in a snapshot. Exit status: the number of
// failed checks.
import { readFileSync, readdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { readPng } from "../../../packages/components/test/picture.mjs";

const [dir] = process.argv.slice(2);
const PICTURES = join(dirname(fileURLToPath(import.meta.url)), "..", "entries", "display-scale");
const SCALE = 2;
const ENTRIES = ["exact-and-shrunk-at-1-25", "exact-and-shrunk-at-1-5", "exact-and-shrunk-at-1-75", "the-1-pt-line"];

let failed = 0;
const check = (name, ok, detail) => {
  if (!ok) {
    failed++;
  }
  console.log(`${ok ? "PASS" : "FAIL"} ${name}: ${detail}`);
};

/** The picture file an element shows: `scene-1.5-exact-light` is scene-1.5-exact.light.png, and the
 *  flipping one (`scene-1.5-flip-light`) shows the exact picture until it is flipped. */
const pictureOf = (id) => {
  const m = /^(.*)-(light|dark)$/.exec(id);
  return `${m[1].replace(/-flip$/, "-exact")}.${m[2]}.png`;
};

const files = readdirSync(dir);
for (const slug of ENTRIES) {
  const tree = files.find(f => f.endsWith(`--${slug}.tree.json`));
  if (!tree) {
    check(`display-scale.${slug}`, false, `no snapshot of the entry in ${dir}`);
    continue;
  }
  const root = JSON.parse(readFileSync(join(dir, tree), "utf8"));
  const [ox, oy] = root.bounds;
  const nodes = [];
  (function walk(n) {
    if (n.id && /^(scene|lines)-.*-(light|dark)$/.test(n.id)) {
      nodes.push(n);
    }
    for (const c of n.children ?? []) {
      walk(c);
    }
  })(root);
  for (const mode of ["light", "dark"]) {
    const shot = readPng(join(dir, tree.replace(/\.tree\.json$/, `.${mode}.png`)), SCALE);
    const shown = nodes.filter(n => n.id.endsWith(`-${mode}`));
    // The tree is the light one; the dark pictures lie exactly over the light ones.
    const placed = mode === "light" ? shown : nodes.filter(n => n.id.endsWith("-light")).map(n => ({ ...n, id: n.id.replace(/-light$/, "-dark") }));
    if (!placed.length) {
      check(`display-scale.${slug}.${mode}`, false, "no picture elements in the snapshot's tree");
      continue;
    }
    for (const n of placed) {
      const pic = readPng(join(PICTURES, pictureOf(n.id)));
      const [bx, by, bw, bh] = [n.bounds[0] - ox, n.bounds[1] - oy, n.bounds[2], n.bounds[3]].map(v => v * SCALE);
      const whole = [bx, by, bw, bh].every(v => Math.abs(v - Math.round(v)) < 1e-3);
      const sized = Math.round(bw) === pic.w && Math.round(bh) === pic.h;
      let max = 0;
      let differ = 0;
      let worst = "";
      const [x0, y0] = [Math.round(bx), Math.round(by)];
      for (let y = 0; y < pic.h; y++) {
        for (let x = 0; x < pic.w; x++) {
          const i = (y * pic.w + x) * 4;
          const j = ((y0 + y) * shot.w + (x0 + x)) * 4;
          let d = 0;
          for (let c = 0; c < 3; c++) {
            d = Math.max(d, Math.abs(pic.px[i + c] - shot.px[j + c]));
          }
          if (d > 0) {
            differ++;
          }
          if (d > max) {
            max = d;
            worst = `at ${x},${y}: ${[0, 1, 2].map(c => pic.px[i + c]).join(",")} in the picture, ${[0, 1, 2].map(c => shot.px[j + c]).join(",")} drawn`;
          }
        }
      }
      check(`display-scale.${n.id}`, whole && sized && max === 0,
        `box ${[bx, by, bw, bh].map(v => +v.toFixed(2)).join(",")} px (${whole ? "on whole pixels" : "off the pixel grid"}, picture ${pic.w} by ${pic.h}); ` +
        `${differ} of ${pic.w * pic.h} pixels differ, largest difference ${max}${worst ? ` (${worst})` : ""}`);
    }
  }
}
process.exit(failed);
