// The control server's motion (server.mjs): what is drawn for a target, now or over time.
import { inspectClient } from "@rouge-kit/inspect";
import { r3 } from "./helpers.mjs";

export function motion(cx) {
  const { ins } = cx;

  // Samples come on a connection of their own: the main one may be waiting for the frame to
  // settle while the motion being sampled plays.
  let sampler = null;
  /**
   * What is drawn for a target now (bounds and the layout target in stage points, opacity, scale,
   * fill, whether it is moving or exiting), or with `for` (ms) a series of samples, optionally
   * while another request (`during`: `{op, …}`, for example a knob change made by the entry's
   * own code) runs.
   */
  async function drawnOp(req) {
    const t = await cx.target(req.target);
    if (!t.id) throw new Error("drawn needs an element, not a rectangle");
    const [fx, fy] = t.frame;
    const rel = (r) => r && [r3(r[0] - fx), r3(r[1] - fy), r3(r[2]), r3(r[3])];
    const conv = (d) => d && { bounds: rel(d.bounds), target: rel(d.target), opacity: r3(d.opacity), scale: r3(d.scale), fill: d.fill ?? null, moving: !!d.moving, exiting: !!d.exiting };
    if (!req.for) return conv(await ins.call({ op: "drawn", id: t.id }));
    sampler ??= inspectClient(process.env.KIT_INSPECT);
    const span = Math.min(Number(req.for), 10000);
    let during = null, failed = null;
    if (req.during) {
      const op = cx.ops[req.during.op];
      if (!op || req.during.op === "drawn") throw new Error(`during: unknown request ${JSON.stringify(req.during.op)}`);
      during = Promise.resolve().then(() => op({ ...req.during, live: req.live })).catch((e) => { failed = e; });
    }
    const t0 = Date.now(), samples = [];
    while (Date.now() - t0 < span) samples.push({ t: Date.now() - t0, ...conv(await sampler.call({ op: "drawn", id: t.id })) });
    await during;
    if (failed) throw failed;
    await cx.settle();
    const end = conv(await ins.call({ op: "drawn", id: t.id }));
    // A summary: whether anything moved, scaled or faded on the way.
    const diff = (a, b) => JSON.stringify(a) !== JSON.stringify(b);
    const first = samples.find((s) => s.bounds) ?? null;
    return {
      id: t.id, samples, end,
      changed: {
        bounds: samples.some((s) => s.bounds && end && diff(s.bounds, end.bounds)),
        scale: samples.some((s) => s.scale != null && end && s.scale !== end.scale),
        opacity: samples.some((s) => s.opacity != null && end && s.opacity !== end.opacity),
        fromStart: !!first && !!end && (diff(first.bounds, end.bounds) || first.scale !== end.scale || first.opacity !== end.opacity),
      },
    };
  }

  return { drawnOp };
}
