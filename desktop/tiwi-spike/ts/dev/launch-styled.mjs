// The React layer's dev/launch.mjs, starting dev-worker-styled.mjs in dev mode.
// Starts an app: Rune on this (main) thread, the app's JavaScript in a worker thread.
//
//   node dev/launch.mjs --bundle dist/app.mjs [--size 800x600] [-- rune flags...]
//   node dev/launch.mjs --dev app/src/main.tsx                 (Vite + React Fast Refresh)
//   bun  dev/launch.mjs ...                                     (same, on Bun)
//
// Why a worker: Rune builds its event loop on the main thread, as macOS requires of any window,
// and its `run` never returns while the window is open. JavaScript gets its own thread and
// event loop, so a blocked script never stalls a frame. Environment: RUNE_CPU_FIRST etc. pass
// through to Rune; RR_TITLE sets the window title.
import { Worker } from "node:worker_threads";
import { createRequire } from "node:module";
import { resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const argv = process.argv.slice(2);
const dd = argv.indexOf("--");
const runeArgs = dd >= 0 ? argv.slice(dd + 1) : [];
const own = dd >= 0 ? argv.slice(0, dd) : argv;
const opt = (k, d) => { const i = own.indexOf(k); return i >= 0 ? own[i + 1] : d; };
const [w, h] = opt("--size", "1000x760").split("x").map(Number);
const dev = opt("--dev");
const bundle = opt("--bundle", "dist/app.mjs");
const launchedAt = Date.now();

const addon = process.env.RUNE_REACT_ADDON ?? resolve(here, "../rune_react_host.node");
process.env.RUNE_REACT_ADDON = addon;
const host = createRequire(import.meta.url)(addon);

const workerFile = dev ? resolve(here, "dev-worker-styled.mjs") : resolve(bundle);
const worker = new Worker(workerFile, {
  workerData: { entry: dev ? resolve(dev) : null, launchedAt },
  env: { ...process.env, RR_LAUNCHED_AT: String(launchedAt) },
});
worker.on("error", (e) => { process.stderr.write(`worker error: ${e?.stack ?? e}\n`); });

host.run(process.env.RR_TITLE ?? "React on Rune", w, h, runeArgs); // blocks until the window closes
process.exit(0);
