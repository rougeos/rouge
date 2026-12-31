// Times and memory of the search for a city (T2962), over a made list of the real one's size and make-up,
// or over a list given by its path. Run with `node --expose-gc trial/cities.mjs [LIST]`.
//
// "block" is the longest time in which nothing else of the process could run.
import { readFileSync } from "node:fs";
import { setTimeout as sleep } from "node:timers/promises";
import { cityLooker, citySearcher } from "../src/cities.ts";
import { startFakeCities } from "../src/citiesTesting.ts";
import { madeList } from "./madeCities.mjs";

let longest = 0;
let last = performance.now();
let isMeasuring = true;
(function turn() {
  const now = performance.now();
  longest = Math.max(longest, now - last);
  last = now;
  if (isMeasuring) setImmediate(turn);
})();

async function timed(asker, asked) {
  await sleep(5);
  longest = 0;
  last = performance.now();
  const from = performance.now();
  const state = await new Promise((resolve) => {
    const stop = asker.subscribe(() => {
      const state = asker.current(asked, "en");
      if (state.kind !== "unknown" && !state.isOutdated) {
        resolve(state);
        queueMicrotask(stop);
      }
    });
    asker.ask(asked, "en");
  });
  const ms = performance.now() - from;
  await sleep(1);
  return { state, ms, block: longest };
}

const memory = () => {
  globalThis.gc?.();
  globalThis.gc?.();
  const { rss, heapUsed, arrayBuffers } = process.memoryUsage();
  return { rss, heapUsed, arrayBuffers };
};
const mb = (bytes) => (bytes / 1e6).toFixed(1);
const list = process.argv[2] === undefined ? madeList() : readFileSync(process.argv[2]);
const size = Buffer.byteLength(list);
const fake = startFakeCities({ list, keepFor: 100 });
const searcher = citySearcher();
const keep = searcher.subscribe(() => {});
await sleep(100);
const before = memory();

const say = (what, { state, ms, block }) =>
  console.log(`${what.padEnd(34)} ${ms.toFixed(1).padStart(7)} ms   block ${block.toFixed(1).padStart(5)} ms   ${state.cities?.length ?? state.kind}${state.hasMore ? "+" : ""}`);
console.log(`node ${process.version} ${process.arch}, ${(await import("node:os")).cpus().length} processors, list ${mb(size)} MB`);
say("first search (reads the list)", await timed(searcher, "san"));
const held = memory();
console.log(`memory held: heap +${mb(held.heapUsed - before.heapUsed)} MB, buffers +${mb(held.arrayBuffers - before.arrayBuffers)} MB, resident +${mb(held.rss - before.rss)} MB`);
for (const typed of ["s", "a", "b", "k", "q", "sa", "kalo", "kalomi", "zzzz", "er", "ville", "城", "서", "region", "ka region 12", "s region 3599", "a zz", "ka lo mi ta", "san francisco california"]) {
  // The slowest of nine.
  const runs = [];
  for (let i = 0; i < 9; i += 1) runs.push(await timed(searcher, i % 2 ? `${typed} ` : typed));
  runs.sort((a, b) => a.ms - b.ms);
  say(`"${typed}" median`, { ...runs[4], block: Math.max(...runs.map((run) => run.block)) });
}
say("lookup of the last number", await timed(cityLooker(), 64820));
keep();
await sleep(400);
await sleep(10);
const after = memory();
console.log(`memory after letting go: heap +${mb(after.heapUsed - before.heapUsed)} MB, buffers +${mb(after.arrayBuffers - before.arrayBuffers)} MB, resident +${mb(after.rss - before.rss)} MB`);
isMeasuring = false;
fake.stop();
