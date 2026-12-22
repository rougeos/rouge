// Run with node apps/files/test/folderCache.bench.mjs. These are cache timings
// over generated files. Filesystem buffers may already be warm.
import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { FolderCache } from "../src/folderCache.ts";

const build = new URL("../../../build/", import.meta.url);
await mkdir(build, { recursive: true });
const home = await mkdtemp(new URL("files-bench-", build));
const samples = new Map();
const count = 1000;

function record(label, start) {
  const elapsed = performance.now() - start;
  if (!samples.has(label)) {
    samples.set(label, []);
  }
  samples.get(label).push(elapsed);
}

async function populate(path) {
  await mkdir(path, { recursive: true });
  for (let i = 0; i < count; i += 20) {
    await Promise.all(Array.from({ length: 20 }, (_, n) => writeFile(join(path, String(i + n)), "")));
  }
}

try {
  await populate(home);
  await populate(join(home, "child"));
  for (let i = 0; i < 100; i++) {
    const cache = new FolderCache(home);
    const start = performance.now();
    await cache.preload("");
    record("cold Home", start);
    const leave = cache.subscribe("", () => {});
    const click = performance.now();
    await cache.preload("child");
    record("first click to child ready", click);
    const open = performance.now();
    const child = cache.get("child");
    record("child lookup after preload", open);
    assert.equal(child.entries.length, count);
    leave();
    const reopen = performance.now();
    const snapshot = cache.get("");
    const unsubscribe = cache.subscribe("", () => {});
    record("Home lookup + resubscribe", reopen);
    assert.equal(snapshot.entries.length, count + 1);
    unsubscribe();
    cache.close();
  }
  for (const [label, times] of samples) {
    times.sort((a, b) => a - b);
    console.log(label, times.length, "runs, p50/p95 (µs)", ...[49, 94].map(i => (times[i] * 1000).toFixed(2)));
  }
} finally {
  await rm(home, { recursive: true, force: true });
}
