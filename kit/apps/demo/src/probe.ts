// Measurement hooks for the benchmarks (tests/bench): a Unix socket in the app's worker, started only when
// DEMO_PROBE names a path. One JSON request per line, one JSON reply per line.
import { createServer } from "node:net";
import { unlinkSync } from "node:fs";
import { native, request, stats, notifyOnNextCommit, heapBytes, runtimeName } from "@rouge-kit/react";
import { getDb } from "@rouge-kit/live-query";
import { bumpBench, toggleTask, type Task } from "./db";

const g = globalThis as any;
let armed: Promise<{ seq: number; ms: number }> | null = null;

async function snapshot() {
  const mem = process.memoryUsage();
  return {
    runtime: runtimeName,
    js: { ...stats },
    host: native.stats(),
    heapBytes: await heapBytes(),
    rssBytes: mem.rss,
    rowRenders: { bench: g.__benchRowRenders ?? 0, task: g.__taskRowRenders ?? 0 },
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
            case "value": reply = native.value(m.name); break;
            case "appearance": reply = request({ op: "appearance", dark: m.dark }); break;
            case "block": { const end = Date.now() + m.ms; while (Date.now() < end) {} reply = { blocked: m.ms }; break; }
            case "gc": g.gc?.(); (g.Bun as any)?.gc?.(true); reply = await snapshot(); break;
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
