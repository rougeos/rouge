// Loaded before an app's code by memory.py (NODE_OPTIONS=--import): each isolate, the main thread's
// and the app's worker's, writes V8's own count of its heap to $KIT_HEAP_V8.THREAD, once a second.
import { writeFileSync } from "node:fs";
import { getHeapStatistics } from "node:v8";
import { isMainThread } from "node:worker_threads";

const out = `${process.env.KIT_HEAP_V8}.${process.pid}.${isMainThread ? "main" : "app"}`;
setInterval(() => {
  const h = getHeapStatistics();
  writeFileSync(out, JSON.stringify({ used: h.used_heap_size, held: h.total_physical_size, external: h.external_memory }));
}, 1000).unref();
