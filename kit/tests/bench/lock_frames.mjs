// What the lock screen's animated backgrounds cost (T205): in a headless agent canvas, the entry
// "Lab/Lock screen/Lock screen backgrounds: frame cost" (a background alone, the whole stage) at
// each size, background and density, moving and still. For each, the drawn frames of a few seconds
// are recorded through the inspect interface (`lists` with `record`, as blur_frames.mjs does), and
// the update (view, layout, paint), the encode (the painter's work) and their sum are reported as
// median and 95th percentile in milliseconds, with the frames per second and the canvas process's
// processor use over the same seconds (from /proc: user and system time, in cores), one JSON line
// each. "still" is the same picture with the loops off: what the screen costs when nothing moves;
// the light bands are also measured without their glows (`glows: false`). The dust (T223) is drawn
// by our own GPU code: on macOS the GPU's use is sampled too (`ioreg`'s "Device Utilization %", the
// whole GPU's, every 250 ms), and the spread of the intervals between frames is reported.
//
// `--live` measures the canvas already open (`kit-canvas dev`, on a screen: macOS) instead of
// starting a headless one (Linux).
//
//   node tests/bench/lock_frames.mjs [--sizes 1920x1080,2560x1440] [--backgrounds bands,dunes,dust,wallpaper]
//                                    [--densities medium,high] [--scale 1] [--seconds 4] [--live]
import { resolve, join } from "node:path";
import { readFileSync } from "node:fs";
import { execFileSync } from "node:child_process";
import { canvas, stopHeadless } from "@rouge-kit/canvas/control";
import { inspectClient } from "@rouge-kit/inspect";
import { loadavg } from "node:os";

const kit = resolve(import.meta.dirname, "../..");
const arg = (name, d) => { const i = process.argv.indexOf(`--${name}`); return i > 0 ? process.argv[i + 1] : d; };
const sizes = arg("sizes", "1920x1080,2560x1440").split(",");
const backgrounds = arg("backgrounds", "bands,dunes,dust,wallpaper").split(",");
const live = process.argv.includes("--live");
const densities = arg("densities", "medium,high").split(",");
const scale = Number(arg("scale", "1"));
const seconds = Number(arg("seconds", "4"));
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const stats = (xs) => {
  xs = xs.filter((x) => typeof x === "number").sort((a, b) => a - b);
  if (!xs.length) return null;
  const at = (q) => xs[Math.min(xs.length - 1, Math.round(q * (xs.length - 1)))];
  return { median: +at(0.5).toFixed(2), p95: +at(0.95).toFixed(2) };
};
// The process's user and system time in seconds (Linux: /proc, clock ticks of 1/100 s; macOS: ps).
const cpu = (pid) => {
  try {
    if (process.platform === "darwin") {
      const t = execFileSync("ps", ["-o", "cputime=", "-p", String(pid)], { encoding: "utf8" }).trim();
      return t.split(":").reduce((a, x) => a * 60 + Number(x), 0);
    }
    const f = readFileSync(`/proc/${pid}/stat`, "utf8").split(") ")[1].split(" ");
    return (Number(f[11]) + Number(f[12])) / 100;
  } catch { return null; }
};
// The whole GPU's use in percent (macOS), as the driver reports it; null elsewhere.
const gpu = () => {
  if (process.platform !== "darwin") return null;
  try {
    const m = execFileSync("ioreg", ["-r", "-d", "1", "-c", "IOAccelerator"], { encoding: "utf8" }).match(/"Device Utilization %"=(\d+)/);
    return m ? Number(m[1]) : null;
  } catch { return null; }
};

const c = await canvas({ folders: [join(kit, "apps/prototypes")], ...(live ? { live: true } : { start: true }) });
try {
  await c.open("Lab/Lock screen/Lock screen backgrounds: frame cost");
  const ins = inspectClient(c.record.inspect);
  const pid = c.record.pid;
  for (const size of sizes) {
    const st = await c.stage({ size, scale });
    console.log(JSON.stringify({ size, frameSize: st.frameSize, scale: st.scale, painter: process.env.RUNE_CPU_FIRST ? "cpu" : "default" }));
    for (const background of backgrounds) {
      for (const density of background === "wallpaper" ? ["medium"] : densities) {
        for (const [moving, glows] of background === "wallpaper" ? [[false, true]] : background === "bands" ? [[true, true], [true, false], [false, true]] : [[true, true], [false, true]]) {
          await c.knobs({ background, density, size, moving, glows });
          await sleep(500);
          const t0 = cpu(pid), w0 = Date.now();
          await ins.call({ op: "lists", record: true });
          const used = [];
          for (const end = Date.now() + seconds * 1000; Date.now() < end; await sleep(250)) used.push(gpu());
          const rec = await ins.call({ op: "lists", record: false });
          const t1 = cpu(pid), w1 = Date.now();
          const f = rec.frames;
          const span = f.length > 1 ? (f[f.length - 1].at - f[0].at) / 1000 : seconds;
          console.log(JSON.stringify({
            size, scale, background, density, moving, glows, frames: f.length, fps: +(f.length / span).toFixed(1),
            update: stats(f.map((x) => x.update)), encode: stats(f.map((x) => x.encode)),
            total: stats(f.map((x) => (x.update ?? 0) + (x.encode ?? 0))),
            interval: stats(f.slice(1).map((x, i) => x.at - f[i].at)),
            gpu: used.some((x) => x !== null) ? +(used.filter((x) => x !== null).reduce((a, b) => a + b, 0) / used.filter((x) => x !== null).length).toFixed(1) : null,
            cores: t0 === null || t1 === null ? null : +((t1 - t0) / ((w1 - w0) / 1000)).toFixed(2),
            load: loadavg()[0].toFixed(2),
          }));
        }
      }
    }
  }
} finally {
  const rec = c.record ?? null;
  c.close();
  if (rec && !live) await stopHeadless(rec).catch(() => {});
}
