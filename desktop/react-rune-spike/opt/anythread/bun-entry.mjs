// Entry of a Bun single-file executable with bytecode (`bun build --compile --bytecode`), in the
// any-thread design: Rune on a native thread (patched Rune), the app on the main thread, the
// bundle compiled into the executable. Built by opt/anythread/build-bun-exe.sh.
//   rr-bun-app --bundle ignored --size 800x600 -- <rune flags>
import { createRequire } from "node:module";

const argv = process.argv.slice(2);
const dd = argv.indexOf("--");
const runeArgs = dd >= 0 ? argv.slice(dd + 1) : [];
const own = dd >= 0 ? argv.slice(0, dd) : argv;
const opt = (k, d) => { const i = own.indexOf(k); return i >= 0 ? own[i + 1] : d; };
const [w, h] = opt("--size", "1000x760").split("x").map(Number);
process.env.RR_LAUNCHED_AT = String(Date.now());

const host = createRequire(import.meta.url)(process.env.RUNE_REACT_ADDON);
globalThis.__runeReactHost = host;
host.runOnThread(process.env.RR_TITLE ?? "React on Rune", w, h, runeArgs);
await import("../../dist-opt/app.mjs");
