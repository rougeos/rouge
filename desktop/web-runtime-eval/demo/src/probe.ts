// Measurement hooks. Nothing runs unless the harness asks: no timers, no animation frames at idle.
// The harness reaches them through the DevTools protocol (Runtime.evaluate on window.__probe), and the
// start-up report goes to a local collector named by ?report=.
import { renameTask } from "./data";

const params = new URLSearchParams(location.search);
const report = params.get("report");
const tag = params.get("tag") ?? "";

export function post(kind: string, data: Record<string, unknown>) {
  if (!report) return;
  const body = JSON.stringify({ kind, tag, app: params.get("app"), at: Date.now(), ...data });
  fetch(report, { method: "POST", body, mode: "no-cors", keepalive: true }).catch(() => {});
}

/** Called once React has committed the first screen. */
export function firstCommit() {
  const committed = performance.timeOrigin + performance.now();
  requestAnimationFrame(() => {
    const frame = performance.timeOrigin + performance.now();
    const done = (fcp?: number) => post("startup", {
      timeOrigin: performance.timeOrigin,
      committedAbs: committed,
      frameAbs: frame,
      fcpAbs: fcp === undefined ? null : performance.timeOrigin + fcp,
    });
    const fcp = performance.getEntriesByName("first-contentful-paint")[0];
    if (fcp) return done(fcp.startTime);
    let fired = false;
    new PerformanceObserver((l) => {
      const e = l.getEntriesByName("first-contentful-paint")[0];
      if (e && !fired) { fired = true; done(e.startTime); }
    }).observe({ type: "paint", buffered: true });
    setTimeout(() => { if (!fired) { fired = true; done(); } }, 2000);
  });
}

// Click to frame: from the input event's own timestamp to the end of the first frame that ran
// after the handler (the frame's main-thread work done; compositing and presentation not included),
// plus the Event Timing API's duration (to presentation, rounded to 8 ms, reported only at >= 16 ms).
const clicks: { toFrame: number; handler: number }[] = [];
const slowEvents: { name: string; duration: number }[] = [];
let pending: number | null = null;
addEventListener("click", (e) => {
  pending = e.timeStamp;
  const ts = e.timeStamp;
  const handlerStart = performance.now();
  requestAnimationFrame(() => {
    const ch = new MessageChannel();
    ch.port1.onmessage = () => clicks.push({ toFrame: performance.now() - ts, handler: handlerStart - ts });
    ch.port2.postMessage(0);
  });
}, true);
try {
  new PerformanceObserver((l) => {
    for (const e of l.getEntries()) slowEvents.push({ name: e.name, duration: e.duration });
  }).observe({ type: "event", durationThreshold: 16, buffered: false } as PerformanceObserverInit);
} catch { /* WebKit has no Event Timing */ }

// Frame counting on demand only (a running rAF loop would itself keep the page busy).
let frames = 0;
let counting = false;
const tick = () => { if (!counting) return; frames++; requestAnimationFrame(tick); };

(window as any).__probe = {
  ready: () => document.readyState === "complete",
  startFrames: () => { frames = 0; counting = true; requestAnimationFrame(tick); return true; },
  stopFrames: () => { counting = false; return frames; },
  clicks: () => { const c = clicks.splice(0); return c; },
  slowEvents: () => slowEvents.splice(0),
  renameTask: (id: number, title: string) => { renameTask(id, title); return true; },
  heap: () => (performance as any).memory?.usedJSHeapSize ?? null,
  pending: () => pending,
};
