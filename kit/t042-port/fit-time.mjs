// T042, temporary (removed before landing): how long opening each entry sized `content` takes in
// agent mode, and the window it ends at, opened twice (the second must be the same size).
import { Canvas, startHeadless, stopHeadless } from "../packages/canvas/node/control/client.mjs";
import { join } from "node:path";

const kit = join(import.meta.dirname, "..");
const rec = await startHeadless({ folders: [join(kit, "packages/components"), join(kit, "apps/prototypes")], size: "1600x900" });
const c = new Canvas(rec);
try {
  const list = await c.entries();
  const items = (list.entries ?? list).filter((e) => e.size === "content");
  const times = [], moved = [];
  for (const e of items) {
    const t0 = Date.now();
    await c.open(e.title, { scale: 1 });
    times.push(Date.now() - t0);
    const w1 = (await c.status()).window;
    await c.open(e.title, { scale: 1 });
    const w2 = (await c.status()).window;
    if (JSON.stringify(w1) !== JSON.stringify(w2)) moved.push([e.title, w1, w2]);
  }
  times.sort((a, b) => a - b);
  const sum = times.reduce((a, b) => a + b, 0);
  console.log(`FIT-TIME entries ${times.length} total ${sum} ms median ${times[times.length >> 1]} ms max ${times[times.length - 1]} ms`);
  console.log(`FIT-MOVED ${moved.length} ${JSON.stringify(moved).slice(0, 600)}`);
} finally {
  c.close();
  await stopHeadless(rec);
}
