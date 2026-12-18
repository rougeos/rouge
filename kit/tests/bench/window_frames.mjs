// What a window's open and close animation costs a frame (T146): in a headless agent canvas, the
// entry "Windows: opening and closing (try)" looping its opening and closing, at each scale, with
// translucent and opaque chrome, for each animation named. The drawn frames of a few seconds are
// recorded through the inspect interface (`lists` with `record`), as tests/bench/blur_frames.mjs
// does, and the update (the view, layout, paint), the encode (the renderer's drawing: the CPU
// painter's tiles, or the GPU's command encoding) and their sum are reported as median and 95th
// percentile in milliseconds, one JSON line each. The loop holds the window open and closed for
// half a second between moves, when nothing is drawn: the frames recorded are the animation's, and
// `interval` (the time between drawn frames, gaps over 200 ms left out) says whether it kept the
// display's pace.
//
//   node tests/bench/window_frames.mjs [--scales 1,2] [--chromes material,opaque] [--kinds top,stretch,fade] [--seconds 4]
import { resolve, join } from "node:path";
import { canvas } from "@rouge-kit/canvas/control";
import { inspectClient } from "../../packages/canvas/node/control/inspect-client.mjs";
import { stopHeadless } from "../../packages/canvas/node/control/session.mjs";
import { loadavg } from "node:os";

const kit = resolve(import.meta.dirname, "../..");
const arg = (name, d) => { const i = process.argv.indexOf(`--${name}`); return i > 0 ? process.argv[i + 1] : d; };
const scales = arg("scales", "1,2").split(",").map(Number);
const chromes = arg("chromes", "material,opaque").split(",");
const kinds = arg("kinds", "top,stretch,fade").split(",");
const seconds = Number(arg("seconds", "4"));
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const stats = (xs) => {
  xs = xs.filter((x) => typeof x === "number").sort((a, b) => a - b);
  if (!xs.length) return null;
  const q = (p) => xs[Math.min(xs.length - 1, Math.round(p * (xs.length - 1)))];
  return { median: +q(0.5).toFixed(2), p95: +q(0.95).toFixed(2), worst: +xs[xs.length - 1].toFixed(2) };
};

const c = await canvas({ folders: [join(kit, "apps/prototypes")], start: true });
try {
  await c.open("Prototypes/Windows/Windows: opening and closing (try)");
  const ins = inspectClient(c.record.inspect);
  for (const scale of scales) {
    await c.stage({ scale });
    for (const chrome of chromes) for (const kind of kinds) {
      await c.knobs({ kind, chrome, wallpaper: "picture", open: null, close: null, hold: null, slow: 1, reduce: false, shown: true, loop: true });
      await sleep(800);
      await ins.call({ op: "lists", record: true });
      await sleep(seconds * 1000);
      const rec = await ins.call({ op: "lists", record: false });
      await c.knobs({ loop: false, shown: true });
      const f = rec.frames;
      const span = f.length > 1 ? (f[f.length - 1].at - f[0].at) / 1000 : seconds;
      const gaps = f.slice(1).map((x, i) => x.at - f[i].at);
      console.log(JSON.stringify({
        scale, chrome, kind, frames: f.length, fps: +(f.length / span).toFixed(1),
        interval: stats(gaps.filter((g) => g < 200)),
        update: stats(f.map((x) => x.update)), encode: stats(f.map((x) => x.encode)),
        total: stats(f.map((x) => (x.update ?? 0) + (x.encode ?? 0))), load: loadavg()[0].toFixed(2),
      }));
      await sleep(600);
    }
  }
} finally {
  const rec = c.record ?? null;
  c.close();
  if (rec) await stopHeadless(rec).catch(() => {});
}
