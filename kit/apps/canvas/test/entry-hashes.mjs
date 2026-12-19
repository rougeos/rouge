// A picture of every entry, light and dark side by side, at scales 1 and 2, and its SHA-256: two
// runs' outputs compared line by line say which entries draw differently (T212, the proof that the
// new default draws what main's "macOS" line setting drew). Inside the build machine, from kit/:
//   node apps/canvas/test/entry-hashes.mjs [--lines macos] [--audit] [--only REGEX]
import { Canvas, startHeadless, stopHeadless } from "../../../packages/canvas/node/control/client.mjs";
import { requireFonts } from "@rouge-kit/cli/fonts";
import { fileURLToPath } from "node:url";
import { dirname, join } from "node:path";
import { createHash } from "node:crypto";
import { mkdirSync, readFileSync } from "node:fs";

requireFonts("the entry hashes");
const kit = join(dirname(fileURLToPath(import.meta.url)), "../../..");
const args = process.argv.slice(2);
const audit = args.includes("--audit");
const only = args.includes("--only") ? new RegExp(args[args.indexOf("--only") + 1]) : null;
// macOS's line for Inter or Fira Code at `size` (design/tokens.md, "Line heights").
const macos = (size, mono) => {
  const [a, d] = mono ? [1800 / 1950, 600 / 1950] : [1984 / 2048, 494 / 2048];
  return Math.round(size * a) + Math.round(size * d);
};
const lines = args.includes("--lines") ? args[args.indexOf("--lines") + 1] : undefined;
const tmp = join(kit, "tests/results/entry-hashes");
mkdirSync(tmp, { recursive: true });
const rec = await startHeadless({ folders: [kit], size: "1400x900" });
const c = new Canvas(rec);
try {
  const { entries } = await c.entries();
  for (const e of entries.filter((x) => !x.hidden && (!only || only.test(`${x.group} / ${x.title}`)))) {
    if (audit) {
      // Every text whose line is neither macOS's for its size nor one of the ratios kept (normal
      // 1.25, leading-none 1, leading-snug 1.375, the display sizes' Tailwind ratios).
      try {
        await c.open(e.id, { scale: 1 });
        const texts = (await c.measure("entry", { ink: false })).text ?? [];
        const odd = new Map();
        for (const t of texts) {
          const f = t.font ?? {}, size = f.size, line = f.line_height ?? f.lineHeight;
          if (line === macos(size, f.mono) || [1, 1.25, 1.375, 1.5, 4 / 3, 1.2, 1.1].some((r) => Math.abs(line - r * size) < 0.01)) continue;
          const k = `${size}/${line}${f.mono ? " mono" : ""} (macOS ${macos(size, f.mono)})`;
          odd.set(k, (odd.get(k) ?? 0) + 1);
        }
        for (const [k, n] of odd) console.log(`AUDIT ${e.group} / ${e.title}: ${n} texts at ${k}`);
      } catch (err) { console.log(`AUDIT error ${e.group} / ${e.title}: ${err.message}`); }
      continue;
    }
    for (const scale of [1, 2]) {
      try {
        await c.open(e.id, { scale, ...(lines ? { lines } : {}) });
        const out = join(tmp, `${scale}.png`);
        await c.shot("entry", { appearance: "both", out });
        console.log(`HASH ${scale} ${createHash("sha256").update(readFileSync(out)).digest("hex").slice(0, 16)} ${e.group} / ${e.title}`);
      } catch (err) {
        console.log(`HASH ${scale} error ${e.group} / ${e.title}: ${err.message}`);
      }
    }
  }
} finally {
  c.close();
  await stopHeadless(rec);
}
