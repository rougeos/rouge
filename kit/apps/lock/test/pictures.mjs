// The locked screen as its program draws it against the approved design (T2218), from the canvas's
// pictures of both:
//
//   node apps/lock/test/pictures.mjs <pictures of apps/lock> <pictures of apps/prototypes> [scale]
//
// The time, the day, the person, the field and what is under it, and the background, in light and
// dark: every pixel but the bar's corner, whose signs are the program's own (T2219 adds what opens),
// and the field's edge, which the program draws focused and a picture of the design does not. The
// gold is in both as the machine draws it: without a graphics card that is its plain form. The exit
// status is the number of failed checks.
import { join } from "node:path";
import { readPng } from "../../../packages/components/test/picture.mjs";

const [ours, approved, scaleArg = "2"] = process.argv.slice(2);
const scale = Number(scaleArg);
let failed = 0;
const check = (name, ok, detail) => {
  failed += ok ? 0 : 1;
  console.log(`${ok ? "PASS" : "FAIL"} ${name}: ${detail}`);
};

// In points of the pictures' 1440 by 900: left, top, right, bottom.
const BAR = [1000, 20, 1440, 80];
const FIELD = [592, 748, 848, 784];
const INSIDE = [600, 756, 840, 776];
const STATES = [
  ["locked", "settled"],
  ["typed-with-caps-lock", "settled-typed-with-caps-lock"],
  ["incorrect-password", "settled-refused"],
];

const isIn = ([left, top, right, bottom], x, y) => x >= left * scale && x < right * scale && y >= top * scale && y < bottom * scale;

for (const [state, design] of STATES) {
  for (const mode of ["light", "dark"]) {
    const a = readPng(join(ours, `desktop-locked-screen--${state}.${mode}.png`), scale);
    const b = readPng(join(approved, `prototypes-desktop--lock-screen-${design}.${mode}.png`), scale);
    let count = 0;
    let most = 0;
    let first;
    for (let y = 0; y < a.h; y++) {
      for (let x = 0; x < a.w; x++) {
        const at = (y * a.w + x) * 4;
        const off = Math.max(Math.abs(a.px[at] - b.px[at]), Math.abs(a.px[at + 1] - b.px[at + 1]), Math.abs(a.px[at + 2] - b.px[at + 2]));
        if (off === 0 || isIn(BAR, x, y) || (isIn(FIELD, x, y) && !isIn(INSIDE, x, y))) {
          continue;
        }
        count++;
        most = Math.max(most, off);
        first ??= [x / scale, y / scale];
      }
    }
    check(`lock.as-approved.${state}.${mode}`, a.w === b.w && a.h === b.h && count === 0,
      `${count} pixels differ, by ${most} at most, the first at ${first}; ${a.w} by ${a.h} and ${b.w} by ${b.h}`);
  }
}
process.exitCode = failed;
