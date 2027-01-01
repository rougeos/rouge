// Many files at once: what Select All, Copy, Paste gives the queue. With a reader, as the window has.
import { mkdir, readdir, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { transferReadings } from "../../src/useTransfers.ts";
import { home, say, session, tree } from "./common.mjs";

const count = Number(process.argv[2]);
const h = await home();
const names = Array.from({ length: count }, (_, i) => `IMG_${String(i).padStart(6, "0")}.jpg`);
for (let i = 0; i < count; i += 500) await Promise.all(names.slice(i, i + 500).map(n => writeFile(join(h, "From", n), n)));
const database = join(h, "db.sqlite");
const s = await session(h, database);
const source = transferReadings(s.queue);
let reads = 0;
source.subscribe({}, () => { reads++; source.get(); });

let last = performance.now(), stall = 0;
const beat = setInterval(() => { const now = performance.now(); stall = Math.max(stall, now - last); last = now; }, 10);
const start = performance.now();
await delay(30);
const answer = await s.cache.paste(names.map(n => `From/${n}`), "To");
await delay(30);
say(count, "files: paste() took", Math.round(performance.now() - start), "ms; longest the thread was held", Math.round(stall), "ms", answer.kind);
stall = 0;
const limit = Number(process.argv[3] ?? 600) * 1000;
let arrived = 0;
while (performance.now() - start < limit) {
  await delay(5000);
  arrived = (await readdir(join(h, "To"))).length;
  say(count, "files:", arrived, "arrived after", Math.round((performance.now() - start) / 1000), "s; longest held", Math.round(stall), "ms; reads", reads, "rss MB", Math.round(process.memoryUsage().rss / 1e6));
  stall = 0;
  if (arrived === count && s.queue.snapshot().transfers.every(r => r.result)) break;
}
clearInterval(beat);
// The rows of finished copies are cleared from view, as the window does after three seconds.
s.queue.clearFinished(s.queue.snapshot().transfers);
s.db.raw.close();
const again = await session(h, database);
let t = performance.now();
const saved = again.requests.read();
say(count, "files: next start reads", saved.length, "saved rows in", Math.round(performance.now() - t), "ms");
// One more small paste in that later run.
await writeFile(join(h, "From", "one more"), "x");
const later = transferReadings(again.queue);
later.subscribe({}, () => later.get());
t = performance.now();
await again.cache.paste(["From/one more"], "To");
while (!again.queue.snapshot().transfers[0]?.result) await delay(2);
say(count, "files: one more file in the next run took", Math.round(performance.now() - t), "ms");
process.exit(0);
