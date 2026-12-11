// Minimal runtime for the QuickJS-ng host: timers, microtasks, console, process and
// performance, built on a handful of host functions (`__host.*`). This is everything the
// React bundle needs that a browser or Node would otherwise provide.
(() => {
  const h = globalThis.__host;
  const timers = new Map();
  let nextId = 1;
  globalThis.setTimeout = (fn, ms = 0, ...args) => {
    const id = nextId++;
    timers.set(id, { at: h.now() + Math.max(0, +ms || 0), fn, args });
    return id;
  };
  globalThis.clearTimeout = (id) => void timers.delete(id);
  globalThis.setInterval = (fn, ms = 0, ...args) => {
    const id = nextId++;
    const tick = () => { timers.set(id, { at: h.now() + ms, fn: () => { tick(); fn(...args); }, args: [] }); };
    tick();
    return id;
  };
  globalThis.clearInterval = globalThis.clearTimeout;
  globalThis.queueMicrotask = (fn) => void Promise.resolve().then(fn);
  const fmt = (a) => a.map((x) => (typeof x === "string" ? x : (() => { try { return JSON.stringify(x); } catch { return String(x); } })())).join(" ");
  globalThis.console = {
    log: (...a) => h.print(fmt(a)), info: (...a) => h.print(fmt(a)), debug: (...a) => h.print(fmt(a)),
    warn: (...a) => h.eprint(fmt(a)), error: (...a) => h.eprint(fmt(a) + (a[0] && a[0].stack ? "\n" + a[0].stack : "")),
  };
  const origin = h.epochMs();
  const t0 = h.now();
  globalThis.performance = { timeOrigin: origin, now: () => h.now() - t0 };
  globalThis.process = {
    env: new Proxy({}, { get: (_, k) => (typeof k === "string" ? h.env(k) : undefined) }),
    exit: (c) => h.exit(c ?? 0),
    pid: h.pid(),
    versions: { quickjs: "ng" },
    on() {},
  };
  // Called by the Rust loop with the events that arrived; runs due timers; returns ms until
  // the next timer, or -1 if none.
  globalThis.__hostTick = (events) => {
    for (const e of events) {
      try { globalThis.__onEvent && globalThis.__onEvent(e); } catch (err) { console.error(err); }
    }
    const now = h.now();
    for (const [id, t] of [...timers]) {
      if (t.at <= now) {
        timers.delete(id);
        try { t.fn(...t.args); } catch (err) { console.error(err); }
      }
    }
  };
  globalThis.__hostNext = () => {
    let next = -1;
    const now = h.now();
    for (const t of timers.values()) {
      const d = Math.max(0, t.at - now);
      if (next < 0 || d < next) next = d;
    }
    return next;
  };
})();
