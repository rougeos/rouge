// Preloaded into a shell piece by tests/bench/shell_memory.py (NODE_OPTIONS=--import): after
// T323_V8_AFTER_MS (default 8000), writes V8's own statistics of this isolate (the main thread's,
// and each worker's) to $T323_V8_DIR/<pid>-<thread>.json, once: heap spaces, code, and what Node
// counts outside the heap. Measuring only; nothing of the app is changed.
import fs from "node:fs";
import v8 from "node:v8";
import { isMainThread, threadId } from "node:worker_threads";

const dir = process.env.T323_V8_DIR;
if (dir) {
  const t = setTimeout(() => {
    try {
      const out = {
        pid: process.pid, thread: isMainThread ? "main" : `worker-${threadId}`,
        heap: v8.getHeapStatistics(), code: v8.getHeapCodeStatistics(),
        spaces: v8.getHeapSpaceStatistics().map((s) => ({ name: s.space_name, size: s.space_size, used: s.space_used_size, physical: s.physical_space_size })),
        usage: process.memoryUsage(),
        resourceUsage: process.resourceUsage(),
      };
      fs.writeFileSync(`${dir}/${process.pid}-${out.thread}.json`, JSON.stringify(out));
    } catch (e) {
      process.stderr.write(`t323-v8: ${e}\n`);
    }
  }, Number(process.env.T323_V8_AFTER_MS || 8000));
  t.unref();
}
