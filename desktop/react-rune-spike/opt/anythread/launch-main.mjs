// Variant (ii) of step 1, Linux only: no worker and no second isolate. Rune's event loop runs on a
// native thread the addon starts (`runOnThread`, which needs Rune patched by
// rune-any-thread.patch), and the app's bundle runs here, on the process's main thread.
//
//   node opt/anythread/launch-main.mjs --bundle dist-opt/app.mjs [--size 800x600] [-- rune flags...]
//   bun  opt/anythread/launch-main.mjs ...
// Environment: RUNE_REACT_ADDON names the patched addon (default: addons/anythread.node).
// Also the main module of opt/libnode's launcher (RR_RUNE_ON_MAIN=1), with the unpatched addon.
import { createRequire } from "node:module";
import { resolve, dirname } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const argv = process.argv.slice(2);
const dd = argv.indexOf("--");
const runeArgs = dd >= 0 ? argv.slice(dd + 1) : [];
const own = dd >= 0 ? argv.slice(0, dd) : argv;
const opt = (k, d) => { const i = own.indexOf(k); return i >= 0 ? own[i + 1] : d; };
const [w, h] = opt("--size", "1000x760").split("x").map(Number);
const bundle = opt("--bundle", "dist-opt/app.mjs");
process.env.RR_LAUNCHED_AT = String(Date.now());

const addon = process.env.RUNE_REACT_ADDON ?? resolve(here, "../../addons/anythread.node");
process.env.RUNE_REACT_ADDON = addon;
const host = createRequire(import.meta.url)(addon);
globalThis.__runeReactHost = host; // platform.ts reuses it
// Under the native launcher (opt/libnode) Rune already runs on the process's main thread.
if (!process.env.RR_RUNE_ON_MAIN) host.runOnThread(process.env.RR_TITLE ?? "React on Rune", w, h, runeArgs);
await import(pathToFileURL(resolve(bundle)).href);
