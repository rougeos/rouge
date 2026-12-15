// Start-up marks (only when RR_MARKS is set): wall time, this thread's CPU time (Linux
// /proc/thread-self/schedstat) and the process's CPU time, one JSON line on stderr per mark.
// The reconciler calls globalThis.__rrMark at its first render and commit (see opt/README.md).
import { readFileSync, writeSync } from "node:fs";

const seen = new Set<string>();

function threadCpuMs() {
  try { return Number(String(readFileSync("/proc/thread-self/schedstat")).split(" ")[0]) / 1e6; } catch { return -1; }
}

export function mark(name: string, once = true) {
  // Read at each call, not at evaluation: a start-up snapshot evaluates this module at build time.
  if (!process.env.RR_MARKS || (once && seen.has(name))) return;
  seen.add(name);
  const cpu = process.cpuUsage();
  const ms = performance.timeOrigin + performance.now();
  writeSync(2, JSON.stringify({ event: "mark", name, ms: Math.round(ms * 10) / 10, thr: Math.round(threadCpuMs() * 10) / 10, proc: Math.round((cpu.user + cpu.system) / 100) / 10 }) + "\n");
}

(globalThis as any).__rrMark = mark;
mark("worker-start");
