// What a backdrop blur costs a frame (T061, Part 3): in a headless agent canvas, the entry
// "Materials/Blur test/Blur test: frame cost" (content sliding under a bar or a popup, each over a
// backdrop blur) at each stage size, scale and radius; radius 0 is the same screen without the
// blur. For each, the drawn frames of a few seconds are recorded through the inspect interface
// (`lists` with `record`), and the update (the view, layout, paint), the encode (the renderer's
// drawing: the CPU painter's tiles, or the GPU's command encoding) and their sum are reported as
// median and 95th percentile, in milliseconds, one JSON line each.
//
//   node tests/bench/blur_frames.mjs [--sizes 800x600,1600x1000] [--scale 2] [--radii 0,8,20,30,60]
//                                    [--over "bar,popup,bar in a layer,self"] [--seconds 3]
import { resolve, join } from "node:path";
import { canvas } from "@rouge-kit/canvas/control";
import { inspectClient } from "../../packages/canvas/node/control/inspect-client.mjs";
import { stopHeadless } from "../../packages/canvas/node/control/session.mjs";
import { loadavg } from "node:os";

const kit = resolve(import.meta.dirname, "../..");
const arg = (name, d) => { const i = process.argv.indexOf(`--${name}`); return i > 0 ? process.argv[i + 1] : d; };
const sizes = arg("sizes", "800x600,1600x1000").split(",");
const scale = Number(arg("scale", "2"));
const radii = arg("radii", "0,8,20,30,60").split(",").map(Number);
const overs = arg("over", "bar,popup,bar in a layer,self").split(",");
const seconds = Number(arg("seconds", "3"));
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const stats = (xs) => {
  xs = xs.filter((x) => typeof x === "number").sort((a, b) => a - b);
  if (!xs.length) return null;
  const at = (q) => xs[Math.min(xs.length - 1, Math.round(q * (xs.length - 1)))];
  return { median: +at(0.5).toFixed(2), p95: +at(0.95).toFixed(2) };
};

const c = await canvas({ folders: [join(kit, "apps/prototypes")], start: true });
try {
  await c.open("Materials/Blur test/Blur test: frame cost");
  const ins = inspectClient(c.record.inspect);
  for (const size of sizes) {
    const st = await c.stage({ size, scale });
    console.log(JSON.stringify({ size, frameSize: st.frameSize, scale: st.scale }));
    for (const over of overs) for (const radius of radii) {
      await c.knobs({ radius, over, moving: true });
      await sleep(500);
      await ins.call({ op: "lists", record: true });
      await sleep(seconds * 1000);
      const rec = await ins.call({ op: "lists", record: false });
      const f = rec.frames;
      const span = f.length > 1 ? (f[f.length - 1].at - f[0].at) / 1000 : seconds;
      console.log(JSON.stringify({
        size, scale, over, radius, frames: f.length, fps: +(f.length / span).toFixed(1),
        update: stats(f.map((x) => x.update)), encode: stats(f.map((x) => x.encode)),
        total: stats(f.map((x) => (x.update ?? 0) + (x.encode ?? 0))), load: loadavg()[0].toFixed(2),
      }));
    }
  }
} finally {
  const rec = c.record ?? null;
  c.close();
  if (rec) await stopHeadless(rec).catch(() => {});
}
