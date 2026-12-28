// A small blur is drawn small (T1714, T1791; entries/smallBlurs.canvas.tsx): in a snapshot of
// "Small blurs, at rest", the text of the panel blurred by 0.1, 0.25 and 0.5 points against the
// text of the panel blurred by 1 point and of the one without a blur, in light and dark.
//
//   node packages/canvas/node/cli.mjs snapshot apps/canvas --only "Foundations/Motion/Small blurs*" --scale <scale> --out <dir>
//   node apps/canvas/test/small-blurs.mjs <dir> [scale]
//
// How sharp a text is: the squares of the steps between neighboring pixels of a row, added up over
// the panel's inside. For each of the three blurs:
// - it is no sharper than without a blur, nor than the next smaller blur (`ROUNDING` aside);
// - it is sharper than the blur of 1 point by half again at least (`MARGIN`).
// The software painter drew every blur under 1.58 device pixels that wide, and an entrance with a
// blur ended in a jump: 0.5 points were as soft as 1 point (at scale 2 a fifth sharper, so
// "sharper" alone would not tell). The renderer's patch cpu-small-layer-blurs.patch holds it.
// Exit status: the number of failed checks.
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { at, readPng } from "../../../packages/components/test/picture.mjs";

const [dir, scaleArg = "1"] = process.argv.slice(2);
const scale = Number(scaleArg);
const MARGIN = 1.5;
// The share of the unblurred text's sharpness that rounding to bytes may add.
const ROUNDING = 0.005;
// Points left out along the panel's edge, so that its corners and its hairline do not count.
const EDGE = 6;
const BLURS = ["0.1", "0.25", "0.5"];

let failed = 0;
const check = (name, ok, detail) => {
  if (!ok) {
    failed++;
  }
  console.log(`${ok ? "PASS" : "FAIL"} ${name}: ${detail}`);
};

const file = readdirSync(dir).find(f => f.endsWith("--small-blurs-at-rest.tree.json"));
if (!file) {
  check("small-blurs.found", false, `no snapshot of "Small blurs, at rest" in ${dir}`);
  process.exit(failed);
}
const root = JSON.parse(readFileSync(join(dir, file), "utf8"));
const [ox, oy] = root.bounds;
const panels = {};
(function walk(n) {
  if (n.id?.startsWith("sb-")) {
    panels[n.id.slice(3)] = n.bounds;
  }
  for (const c of n.children ?? []) {
    walk(c);
  }
})(root);

for (const mode of ["light", "dark"]) {
  const pic = readPng(join(dir, file.replace(/\.tree\.json$/, `.${mode}.png`)), scale);
  const sharpness = blur => {
    const [x, y, w, h] = panels[blur];
    const [x0, y0] = [Math.round((x - ox + EDGE) * scale), Math.round((y - oy + EDGE) * scale)];
    const [x1, y1] = [Math.round((x - ox + w - EDGE) * scale), Math.round((y - oy + h - EDGE) * scale)];
    let sum = 0;
    for (let py = y0; py < y1; py++) {
      for (let px = x0; px < x1 - 1; px++) {
        sum += (at(pic, px + 1, py)[1] - at(pic, px, py)[1]) ** 2;
      }
    }
    return sum;
  };
  const missing = ["0", ...BLURS, "1"].filter(blur => !panels[blur]);
  if (missing.length > 0) {
    check(`small-blurs.${mode}`, false, `no panel with a blur of ${missing.join(", ")} points in the tree`);
    continue;
  }
  const none = sharpness("0");
  const one = sharpness("1");
  // A panel without text would make every comparison below an empty one.
  check(`small-blurs.${mode}.text`, none > 0 && one < none, `the text blurred by 1 point has ${((100 * one) / none).toFixed(1)} % of the sharpness of the one without a blur`);
  let before = none;
  for (const blur of BLURS) {
    const sharp = sharpness(blur);
    check(`small-blurs.${mode}.${blur}`, sharp <= before + ROUNDING * none && sharp >= MARGIN * one,
      `${((100 * sharp) / none).toFixed(1)} % of the sharpness without a blur, at most ${((100 * before) / none).toFixed(1)} (the next smaller blur's); ${(sharp / one).toFixed(2)} times the one of 1 point, at least ${MARGIN}`);
    before = sharp;
  }
}
process.exit(failed);
