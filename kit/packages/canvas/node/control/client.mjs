// The control API from JavaScript: `import { canvas } from "@rouge-kit/canvas/control"`.
//
//   const c = await canvas();                       // the headless canvas for kit/ (kit-canvas start)
//   await c.open("Lab/Fixtures/Demo button");
//   const m = await c.measure("cell=Primary/Rest >> role=button");
//   assert.ok(Math.abs(m.ink.offCenter.x) <= 0.25);
//   c.close();
//
// Each method sends one request (server.mjs) and resolves with its result. Every request first
// waits for saved files to be hot-updated and the frame to settle; a save that does not compile
// rejects with the build error (`err.kind === "build"`). `c.last` holds the last answer's extras:
// `{ sync: { updated, ms }, entryError, ms, waits }`; a wait that ran out on the way (waits.mjs) is
// printed on stderr too, as `WAIT <name> <ms> ms: <why>`.
import { createConnection } from "node:net";
import { resolve } from "node:path";
import { findSession, startHeadless, stopHeadless, listSessions, runDir, KIT } from "./session.mjs";
import { waitLine, waits } from "./waits.mjs";

// The headless sessions, for checks and benches that start and stop one themselves; `runDir` is
// where each keeps its log.
export { startHeadless, stopHeadless, listSessions, findSession, runDir };
// A check's own waits, which say so when they run out (kit/docs/ci.md).
export { waits };

export class Canvas {
  constructor(record, { live = false } = {}) {
    this.record = record;
    this.live = live;
    this.last = null;
    this.sock = null;
    this.buf = "";
    this.queue = [];
  }

  async connect() {
    if (this.sock) return;
    await new Promise((res, rej) => {
      const s = createConnection(this.record.control);
      s.setEncoding("utf8");
      s.on("connect", () => { this.sock = s; res(); });
      s.on("error", (e) => { rej(new Error(`cannot reach the canvas at ${this.record.control}: ${e.message}`)); for (const q of this.queue.splice(0)) q.rej(e); this.sock = null; });
      s.on("close", () => { for (const q of this.queue.splice(0)) q.rej(new Error("the canvas closed the connection")); this.sock = null; });
      s.on("data", (d) => {
        this.buf += d;
        let i;
        while ((i = this.buf.indexOf("\n")) >= 0) {
          const line = this.buf.slice(0, i);
          this.buf = this.buf.slice(i + 1);
          const q = this.queue.shift();
          if (!q) continue;
          const r = JSON.parse(line);
          for (const w of r.waits ?? []) process.stderr.write(waitLine(w) + "\n");
          if ("error" in r) { const e = new Error(r.error); e.kind = r.kind; q.rej(e); }
          else { this.last = { sync: r.sync, entryError: r.entryError, ms: r.ms, ...(r.waits ? { waits: r.waits } : {}) }; q.res(r.ok); }
        }
      });
    });
  }

  /** One request: `{op, ...args}`. */
  async request(op, args = {}) {
    await this.connect();
    return new Promise((res, rej) => {
      // A request that never answers would leave the caller waiting: give up after a minute,
      // and close the connection (later answers would no longer match their requests).
      const timer = setTimeout(() => { rej(new Error(`the canvas did not answer ${op} within 60 s`)); this.close(); }, this.timeoutMs ?? 60000);
      this.queue.push({ res: (v) => { clearTimeout(timer); res(v); }, rej: (e) => { clearTimeout(timer); rej(e); } });
      this.sock.write(JSON.stringify({ op, ...args, live: this.live || undefined }) + "\n");
    });
  }

  close() { this.sock?.end(); this.sock = null; }

  status() { return this.request("status"); }
  /** The recent drags' delay from input to frame, with its stages (docs/protocol.md, "Drag delay"). */
  drags() { return this.request("drags"); }
  /** Waits for saved files to be applied (every request does this first). */
  sync() { return this.request("sync"); }
  entries() { return this.request("entries"); }
  /** Entries listed and every entry file that failed to load: `{ok, loading, entries, files, failed: [{file, message}]}`; `loading` until the first entry list has arrived. */
  health() { return this.request("health"); }
  open(entry, stage) { return this.request("open", { entry, stage }); }
  /** `{ appearance: "light"|"dark", size: "800x600"|"entry"|…, background, zoom, scale: 1|2|3 }` */
  stage(opts) { return this.request("stage", opts); }
  /** `rest`: seconds the entry's own motion may take, when a knob starts one of more than 3. */
  knobs(set, { rest } = {}) { return this.request("knobs", { set, rest }); }
  /** `states`: `["press", "focus"]` or `{ press: true, hover: false }`. */
  state(target, states) { return this.request("state", { target, states }); }
  /** Tries classes (or `{ style }`) on an element, without touching files. */
  try(target, classes, { replace = false } = {}) { return this.request("override", typeof classes === "string" ? { target, classes, replace } : { target, style: classes.style, replace }); }
  overrides() { return this.request("overrides"); }
  reset(target) { return this.request("reset", { target }); }
  find(target) { return this.request("find", { target }); }
  node(target) { return this.request("node", { target }); }
  tree() { return this.request("tree"); }
  /** `{ pad, scale, appearance: "light"|"dark"|"both", magnify, grid, overlays: [...], out, label }` */
  shot(target, opts = {}) { return this.request("shot", { target, ...opts }); }
  measure(target, opts = {}) { return this.request("measure", { target, ...opts }); }
  relate(a, b, opts = {}) { return this.request("relate", { a, b, ...opts }); }
  sample(at, against) { return this.request("sample", typeof at === "string" && !/^[\d.]+,[\d.]+$/.test(at) ? { target: at, against } : { at, against }); }
  /** What is drawn now; with `{ for: ms, during: {op, …}, rest }` a series of samples (motion). */
  drawn(target, opts = {}) { return this.request("drawn", { target, ...opts }); }
  contrast(target) { return this.request("contrast", { target }); }
  diff(a, b, opts = {}) { return this.request("diff", { a: a && resolve(a), b: b && resolve(b), ...opts }); }
  /** A shot now against a saved baseline. */
  compare(target, baseline, opts = {}) { return this.request("diff", { target, baseline, ...opts }); }
  baseline(name, target, opts = {}) { return this.request("baseline", { name, target, ...opts }); }
  sheet(target, opts = {}) { return this.request("sheet", { target, ...opts }); }
  source(target) { return this.request("source", { target }); }
}

/**
 * Connects to a running canvas: the headless one for these folders (default kit/), or with
 * `live: true` the one open on a screen. With `start: true`, starts a headless one if none runs.
 */
export async function canvas({ folders = [KIT], live = false, session, start = false } = {}) {
  folders = folders.map((f) => resolve(f));
  let rec;
  try { rec = findSession({ folders, live, name: session }); }
  catch (e) {
    if (!start || live) throw e;
    rec = await startHeadless({ folders });
  }
  const c = new Canvas(rec, { live });
  await c.connect();
  return c;
}
