// The toolbar title's trial spacings (T212, "Toolbar title: under macOS's lines (compare)"),
// measured: for each candidate at scales 1 and 2, the pair's picture and its layout numbers, then
// toolbar-spacing.py reads the ink. Inside the build machine, from kit/:
//   node packages/components/test/toolbar-spacing.mjs | python3 packages/components/test/toolbar-spacing.py
import { Canvas, startHeadless, stopHeadless } from "../../canvas/node/control/client.mjs";
import { requireFonts } from "@rouge-kit/cli/fonts";
import { fileURLToPath } from "node:url";
import { dirname, join } from "node:path";
import { mkdirSync } from "node:fs";

requireFonts("the toolbar spacing measure");
const here = dirname(fileURLToPath(import.meta.url));
const kit = join(here, "../../..");
const out = join(kit, "tests/results/toolbar-spacing");
mkdirSync(out, { recursive: true });
const rec = await startHeadless({ folders: [kit], size: "1000x900" });
const c = new Canvas(rec);
try {
  for (const scale of [1, 2]) {
    await c.open("Toolbar title: under macOS's lines (compare)", { scale, appearance: "light" });
    const shares = (await c.find("role=button name=Share")).all;
    for (const [k, id] of ["today", "gap", "macos", "lines"].entries()) {
      const group = await c.measure(`#spacing-${id}`, { scale });
      const path = join(out, `${id}-${scale}.png`);
      await c.shot(`#spacing-${id}`, { scale, pad: 0, out: path });
      const t = group.text ?? [];
      console.log(JSON.stringify({
        id, scale, path, group: group.bounds.points, control: shares[k]?.points,
        texts: t.map((x) => ({ baseline: x.baseline, capTop: x.capTop, font: `${x.font?.size}/${x.font?.line_height ?? x.font?.lineHeight}` })),
      }));
    }
  }
} finally {
  c.close();
  await stopHeadless(rec);
}
