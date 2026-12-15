// dev/launch.mjs for the Preact and Solid dev modes: Rune on the main thread, the app in a worker
// running opt/renderers/dev-worker-alt.mjs (RR_RENDERER=preact|solid).
//   node opt/renderers/launch-dev.mjs --dev app/src/main.tsx [--size 1000x700] [-- rune flags...]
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
const launchedAt = Date.now();

const addon = process.env.RUNE_REACT_ADDON ?? resolve(here, "../../rune_react_host.node");
process.env.RUNE_REACT_ADDON = addon;
const host = createRequire(import.meta.url)(addon);
const worker = new Worker(resolve(here, "dev-worker-alt.mjs"), {
  workerData: { entry: resolve(opt("--dev", "app/src/main.tsx")), launchedAt },
  env: { ...process.env, RR_LAUNCHED_AT: String(launchedAt) },
});
worker.on("error", (e) => { process.stderr.write(`worker error: ${e?.stack ?? e}\n`); });
host.run(process.env.RR_TITLE ?? "Rune dev", w, h, runeArgs);
process.exit(0);
