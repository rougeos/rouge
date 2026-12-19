// A picture of every entry, light and dark side by side, at scales 1 and 2, and its SHA-256: two
// runs' outputs compared line by line say which entries draw differently (T212, the proof that the
// new default draws what main's "macOS" line setting drew). Inside the build machine, from kit/:
//   node apps/canvas/test/entry-hashes.mjs [--lines macos]
import { Canvas, startHeadless, stopHeadless } from "../../../packages/canvas/node/control/client.mjs";
import { requireFonts } from "@rouge-kit/cli/fonts";
import { fileURLToPath } from "node:url";
import { dirname, join } from "node:path";
import { createHash } from "node:crypto";
import { mkdirSync, readFileSync } from "node:fs";

requireFonts("the entry hashes");
const kit = join(dirname(fileURLToPath(import.meta.url)), "../../..");
const args = process.argv.slice(2);
const lines = args.includes("--lines") ? args[args.indexOf("--lines") + 1] : undefined;
const tmp = join(kit, "tests/results/entry-hashes");
mkdirSync(tmp, { recursive: true });
const rec = await startHeadless({ folders: [kit], size: "1400x900" });
const c = new Canvas(rec);
try {
  const { entries } = await c.entries();
  for (const e of entries.filter((x) => !x.hidden)) {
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
