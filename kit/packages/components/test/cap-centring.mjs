// Labels centred by their cap height, measured from the font (the canvas control API's measure:
// the text's laid-out baseline and cap top), not from the ink, whose top depends on the letters
// (an ascender in "Default", none in "Item"). For the scale in use, every label of every control
// at every size in the "Control sizes" entry: the cap height's centre within TOL of the control's
// centre, at scale 2 and at scale 1. Inside the build machine, from kit/:
//   node packages/components/test/cap-centring.mjs
//
// Baselines land on device pixels, so the tolerance is per scale: a quarter point at scale 2; at
// scale 1, 0.3 pt, as a whole pixel allows no better for 13 pt Inter in 24 (0.27 low; 0.23 high
// at scale 2). The baseline read is the laid-out one: the text box's top unrounded, which the
// renderer rounds to the device pixel when it draws. At scale 2 the session's output holds the row only up to about 960 pt: controls
// beyond it are measured at scale 1 only. The workflow's pictures job runs it; each label prints a
// PASS or FAIL line.
import { Canvas, startHeadless, stopHeadless } from "../../canvas/node/control/client.mjs";
import { CONTROL_SIZES } from "../src/scale.ts";
import { describeFonts, requireFonts } from "@rouge-kit/cli/fonts";
import { fileURLToPath } from "node:url";
import { dirname, join } from "node:path";

requireFonts("the cap-height centring test");
console.log(describeFonts());
const WHAT = ["button", "default", "icon-label", "select", "segments", "checkbox", "radio", "switch", "field"];
const TOL = { 2: 0.25, 1: 0.3 };
// Known, at scale 1, where macOS's lines (D98) put the laid-out baseline between pixels and the
// renderer draws the text on the pixel it had before D98 (the pictures are the same: T212 compared
// every control's pixels in both scales). Small (12 pt text in 20): drawn on the pixel whose cap
// centre is 0.63 pt low, as T207 found for the small field; no whole pixel centres it closer than
// 0.37 high or 0.63 low, and 0.37 high would be out of tolerance at scale 2. Regular (13 in 24):
// the laid-out baseline is 0.125 pt below the drawn one, which reads 0.27 low as before D98.
// Large writes the same 13 pt on the same 16 pt line, starting on a whole point of its 28 (T1601),
// and reads as regular does.
const KNOWN = Object.fromEntries(WHAT.flatMap((w) => [[`1 size-small-${w}`, 0.65], [`1 size-regular-${w}`, 0.45], [`1 size-large-${w}`, 0.45]]));
const here = dirname(fileURLToPath(import.meta.url));
// A headless canvas of its own, wide enough for the entry's rows (the default window is 1000 pt).
const rec = await startHeadless({ folders: [join(here, "..")], size: "1600x900" });
const c = new Canvas(rec);
let failures = 0, measured = 0;
try {
  for (const scale of [1, 2]) {
    await c.open("Control sizes", { scale });
    for (const size of CONTROL_SIZES) {
      for (const what of WHAT) {
        const id = `size-${size}-${what}`;
        let m;
        try { m = await c.measure(`#${id}`, { scale }); }
        catch (e) {
          if (scale === 2 && /outside the frame/.test(e.message)) continue;
          failures++; console.log(`FAIL cap-centring @${scale} ${id}: ${e.message}`); continue;
        }
        const [, y, , h] = m.bounds.points;
        // The label: the first text with a cap height (a field's placeholder; a segmented
        // control's first segment).
        const texts = m.text ?? [];
        const t = texts.find((x) => typeof x.capTop === "number");
        if (!t) {
          failures++;
          console.log(`FAIL cap-centring @${scale} ${id}: ${texts.length ? "the text has no cap top (no font metrics: are the fonts loaded?)" : "no text"}`);
          continue;
        }
        measured++;
        const dy = Math.round(((t.capTop + t.baseline) / 2 - (y + h / 2)) * 100) / 100;
        const known = KNOWN[`${scale} ${id}`];
        const ok = Math.abs(dy) <= TOL[scale];
        const held = !ok && known !== undefined && Math.abs(dy) <= known;
        if (!ok && !held) failures++;
        console.log(`${ok ? "PASS" : held ? "KNOWN" : "FAIL"} cap-centring @${scale} ${id}: cap centre ${dy > 0 ? "+" : ""}${dy} pt from the control's centre (baseline ${t.baseline}, cap top ${t.capTop}, ${t.font.size}/${t.font.line_height})`);
      }
    }
  }
} finally {
  c.close();
  await stopHeadless(rec);
}
console.log(`${measured} measured, ${failures} failures`);
process.exitCode = failures ? 1 : 0; // not process.exit(): see checks.mjs
