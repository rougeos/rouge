// Step 2, the shared runtime: N copies of the app bundle as workers of one runtime process, each
// rendering into a stub host (ops are accepted and dropped; each commit that asks is "presented"
// at once), so the JavaScript side of N apps in one process can be measured without N Rune
// windows (our host has one window per process). Prints one JSON line when all have committed.
//   node opt/shared/shared.mjs N [bundle=dist-opt/app.mjs]      (or bun)
import { Worker, isMainThread, workerData } from "node:worker_threads";
import { resolve } from "node:path";
import { pathToFileURL, fileURLToPath } from "node:url";
import { mkdirSync } from "node:fs";

if (isMainThread) {
  const n = Number(process.argv[2] ?? 1);
  const bundle = resolve(process.argv[3] ?? "dist-opt/app.mjs");
  mkdirSync("run/shared", { recursive: true });
  let ready = 0;
  const t0 = performance.now();
  for (let i = 0; i < n; i++) {
    const w = new Worker(fileURLToPath(import.meta.url), {
      workerData: { bundle, i },
      env: { ...process.env, DEMO_DB: resolve(`run/shared/app-${i}.db`), DEMO_TAB: process.env.DEMO_TAB ?? "basics", RR_PROBE: "", RR_MARKS: "" },
    });
    w.on("message", (m) => {
      if (m === "first-frame" && ++ready === n) process.stdout.write(JSON.stringify({ apps: n, ms: Math.round(performance.now() - t0) }) + "\n");
    });
    w.on("error", (e) => process.stderr.write(`worker ${i}: ${e?.stack ?? e}\n`));
  }
  setInterval(() => {}, 1 << 30);
} else {
  const { parentPort } = await import("node:worker_threads");
  let onEvent = null;
  let told = false;
  globalThis.__runeReactHost = {
    run() {},
    connect(cb) { onEvent = cb; },
    apply(batch) {
      const b = JSON.parse(batch);
      if (b.notify) setTimeout(() => onEvent?.(JSON.stringify({ t: "presented", seq: b.seq, ms: Date.now() })), 0);
      if (!told) { told = true; setTimeout(() => parentPort.postMessage("first-frame"), 50); }
      return b.ops.length;
    },
    request: () => "{}",
    quit() {},
  };
  await import(pathToFileURL(workerData.bundle).href);
}
