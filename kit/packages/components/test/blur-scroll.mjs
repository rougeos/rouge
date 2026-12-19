// A blur follows what scrolls under it (T061; D70): in a headless agent canvas (Linux, the
// build machine's session), the "Blur test: scroller, popup, …" entry's scroller is moved by its
// knob to several places, each in one update. The frame drawn for that update is the last one
// the window draws (it is idle after), so it is what a shot reads: the bar over the scroller must
// show a blur of what the scroller shows now, pixel for pixel as a frame drawn whole (after a
// switch to dark and back, which repaints the whole window) shows it. A painter that kept the
// bar's last blur, or repainted the bar without what scrolled within the blur's reach outside
// it, fails here. The bar's mean colour must also change from place to place: the places show
// different things under the bar (stripes and checker, checker, checker and text, blocks, the red
// band; 0 and 20 pt both showed stripes and checker, whose means differ by a level at most, T212).
//
//   node test/blur-scroll.mjs [out folder]
// The exit status is the number of failed checks.
import { mkdirSync } from "node:fs";
import { join, resolve } from "node:path";
import { canvas } from "@rouge-kit/canvas/control";
import { stopHeadless } from "../../canvas/node/control/session.mjs";
import { readPng, at } from "./picture.mjs";

const kit = resolve(import.meta.dirname, "../../..");
const out = resolve(process.argv[2] ?? join(kit, "build/blur-scroll"));
mkdirSync(out, { recursive: true });
let failed = 0;
const check = (name, ok, detail) => { if (!ok) failed++; console.log(`${ok ? "PASS" : "FAIL"} ${name}: ${detail}`); };

const c = await canvas({ folders: [join(kit, "apps/prototypes")], start: true });
try {
  await c.open("Lab/Blur test/Blur test: scroller, popup, clip, fractions, nesting");
  await c.stage({ appearance: "light", scale: 1 });
  const means = [];
  for (const y of [0, 40, 60, 120, 300, -1, 0]) {
    await c.knobs({ scroll: y });
    const live = await c.shot("#case-scroll", { pad: 0, out: join(out, `live-${y}.png`) });
    await c.stage({ appearance: "dark" });
    await c.stage({ appearance: "light" });
    const whole = await c.shot("#case-scroll", { pad: 0, out: join(out, `whole-${y}.png`) });
    const a = readPng(live.path), b = readPng(whole.path);
    let worst = 0, sum = [0, 0, 0], n = 0;
    for (let py = 0; py < Math.min(a.h, 60); py++) for (let px = 0; px < a.w; px++) {
      const p = at(a, px, py), q = at(b, px, py);
      worst = Math.max(worst, Math.abs(p[0] - q[0]), Math.abs(p[1] - q[1]), Math.abs(p[2] - q[2]));
      sum[0] += p[0]; sum[1] += p[1]; sum[2] += p[2]; n++;
    }
    const mean = sum.map((v) => Math.round(v / n));
    means.push(mean.join(","));
    check(`blur-scroll.${y}`, a.w === b.w && a.h === b.h && worst <= 2,
      `scrolled to ${y < 0 ? "the end" : `${y} pt`}: the bar as drawn in the frame of the scroll against a frame drawn whole, largest difference ${worst}/255; the bar's mean rgb(${mean})`);
  }
  check("blur-scroll.changes", new Set(means).size >= 6, `the bar's mean colour at each place: ${means.join(" | ")}`);
} finally {
  const rec = c.record ?? null;
  c.close();
  if (rec) await stopHeadless(rec).catch(() => {});
}
process.exitCode = failed;
