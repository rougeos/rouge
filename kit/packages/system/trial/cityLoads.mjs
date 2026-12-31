// Loading and letting go of the list of cities over and over (T2962): the longest time in which nothing else
// could run while it was read, and the memory that stays. `node --expose-gc trial/cityLoads.mjs`.
import { setTimeout as sleep } from "node:timers/promises";
import v8 from "node:v8";
import { citySearcher } from "../src/cities.ts";
import { startFakeCities } from "../src/citiesTesting.ts";
import { madeList } from "./madeCities.mjs";

const fake = startFakeCities({ list: madeList(), keepFor: 10 });
const mb = (bytes) => (bytes / 1e6).toFixed(1);
let longest = 0;
let last = performance.now();
let isMeasuring = true;
(function turn() {
  const now = performance.now();
  longest = Math.max(longest, now - last);
  last = now;
  if (isMeasuring) setImmediate(turn);
})();
const memory = (what) => {
  globalThis.gc?.();
  globalThis.gc?.();
  const { rss, heapTotal, arrayBuffers } = process.memoryUsage();
  console.log(`${what}: resident ${mb(rss)} MB, heap set aside ${mb(heapTotal)} MB, buffers ${mb(arrayBuffers)} MB, malloc ${mb(v8.getHeapStatistics().malloced_memory)} MB`);
};
await sleep(100);
memory("before");
for (let load = 1; load <= 8; load += 1) {
  const searcher = citySearcher();
  longest = 0;
  last = performance.now();
  const from = performance.now();
  await new Promise((resolve) => {
    const stop = searcher.subscribe(() => {
      resolve();
      queueMicrotask(stop);
    });
    searcher.ask("san", "en");
  });
  const took = performance.now() - from;
  await sleep(100);
  memory(`load ${load}: ${took.toFixed(0)} ms, longest block ${longest.toFixed(1)} ms; let go`);
}
isMeasuring = false;
fake.stop();
