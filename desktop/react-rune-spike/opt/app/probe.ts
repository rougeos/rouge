// The proof's probe (app/src/probe.ts) with the optimisation round's ops added: "filter" (set
// the 1,000-row filter), "mode" (switch to a screen: app, filter, s300, blank) and the component
// execution counter. Started only when RR_PROBE names a path.
import { createServer } from "node:net";
import { unlinkSync } from "node:fs";
import { native, request, stats, notifyOnNextCommit, heapBytes, runtimeName } from "rune-react";
import { getDb } from "live-query";
import { bumpBench, toggleTask, type Task } from "../../app/src/db";

const g = globalThis as any;
let armed: Promise<{ seq: number; ms: number }> | null = null;

// The heap size is read only when asked (`gc`): on Bun, bun:jsc heapStats() costs about 5 ms,
// which the proof's probe counted inside every timed interaction (see opt/README.md).
async function snapshot(heap = false) {
  const mem = process.memoryUsage();
  return {
    runtime: runtimeName,
    js: { ...stats },
    host: native.stats(),
    heapBytes: heap ? await heapBytes() : -1,
    rssBytes: mem.rss,
    rowRenders: { bench: g.__benchRowRenders ?? 0, task: g.__taskRowRenders ?? 0 },
    renders: g.__renders ?? 0,
    db: { ...getDb().stats },
  };
}

function delta(a: any, b: any): any {
  const out: any = {};
  for (const k in b) {
    if (typeof b[k] === "number" && typeof a?.[k] === "number") out[k] = Math.round((b[k] - a[k]) * 1000) / 1000;
    else if (b[k] && typeof b[k] === "object") out[k] = delta(a?.[k], b[k]);
  }
  return out;
}

/** Runs a write, waits for the frame that shows it, and reports where the time went. */
async function timed(write: () => void) {
  const before = await snapshot();
  const cpu0 = process.cpuUsage();
  const wall0 = Date.now();
  const t0 = performance.now();
  const shown = notifyOnNextCommit();
  write();
  const writeMs = performance.now() - t0;
  // The commit runs in a microtask after the write publishes; wait for it, then for the frame.
  const { ms } = await shown;
  const after = await snapshot();
  const cpu = process.cpuUsage(cpu0);
  return {
    writeToFrameMs: Math.round((ms - wall0) * 10) / 10,
    writeAndQueryMs: Math.round(writeMs * 100) / 100,
    processCpuMs: Math.round((cpu.user + cpu.system) / 100) / 10,
    delta: delta(before, after),
  };
}

export function startProbe(path: string) {
  try { unlinkSync(path); } catch {}
  const server = createServer((sock) => {
    let buf = "";
    sock.on("data", async (d) => {
      buf += d;
      let i;
      while ((i = buf.indexOf("\n")) >= 0) {
        const line = buf.slice(0, i);
        buf = buf.slice(i + 1);
        let reply: unknown;
        try {
          const m = JSON.parse(line);
          switch (m.op) {
            case "stats": reply = await snapshot(); break;
            case "arm": armed = notifyOnNextCommit(); reply = { armed: true, now: Date.now() }; break;
            case "armed": reply = armed ? await armed : null; armed = null; break;
            case "bench-bump": reply = await timed(() => bumpBench(m.id)); break;
            case "toggle": {
              const t = getDb().get<Task>("SELECT id, title, notes, done FROM tasks WHERE id = ?", [m.id]) as Task;
              reply = await timed(() => toggleTask(t));
              break;
            }
            case "filter": reply = await timed(() => g.__setFilter(m.q)); break;
            case "mode": reply = await timed(() => g.__setMode(m.mode)); break;
            case "marks": reply = request({ op: "marks" }); break;
            case "value": reply = native.value(m.name); break;
            case "appearance": reply = request({ op: "appearance", dark: m.dark }); break;
            case "block": { const end = Date.now() + m.ms; while (Date.now() < end) {} reply = { blocked: m.ms }; break; }
            case "gc": g.gc?.(); (g.Bun as any)?.gc?.(true); reply = await snapshot(true); break;
            default: reply = { error: `unknown op ${m.op}` };
          }
        } catch (e) {
          reply = { error: String((e as Error)?.stack ?? e) };
        }
        sock.write(JSON.stringify(reply) + "\n");
      }
    });
  });
  server.listen(path);
  server.unref();
}
