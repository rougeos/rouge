// The globals a Node program expects, for the QuickJS-ng host: timers (setTimeout, setInterval,
// setImmediate), queueMicrotask, console, performance, a small `process`. Built on `__host.*`.
// The Rust loop calls __hostTick with what arrived and __hostNext for the next timer's delay.
(() => {
  const h = globalThis.__host;
  const timers = new Map();
  let nextId = 1;
  const add = (fn, ms, args, repeat) => {
    const id = nextId++;
    timers.set(id, { at: h.now() + Math.max(0, +ms || 0), fn, args, repeat: repeat ? Math.max(1, +ms || 0) : 0 });
    return id;
  };
  const handle = (id) => ({ id, unref() { return this; }, ref() { return this; }, hasRef: () => true, [Symbol.toPrimitive]: () => id });
  globalThis.setTimeout = (fn, ms, ...args) => handle(add(fn, ms, args, false));
  globalThis.setInterval = (fn, ms, ...args) => handle(add(fn, ms, args, true));
  globalThis.setImmediate = (fn, ...args) => handle(add(fn, 0, args, false));
  const clear = (t) => void timers.delete(typeof t === "object" && t ? t.id : t);
  globalThis.clearTimeout = clear;
  globalThis.clearInterval = clear;
  globalThis.clearImmediate = clear;
  globalThis.queueMicrotask = (fn) => void Promise.resolve().then(fn);

  const fmt = (a) => a.map((x) => (typeof x === "string" ? x : x instanceof Error ? x.stack || String(x) : (() => { try { return JSON.stringify(x); } catch { return String(x); } })())).join(" ");
  globalThis.console = {
    log: (...a) => h.write(1, fmt(a) + "\n"), info: (...a) => h.write(1, fmt(a) + "\n"), debug: (...a) => h.write(1, fmt(a) + "\n"),
    warn: (...a) => h.write(2, fmt(a) + "\n"), error: (...a) => h.write(2, fmt(a) + "\n"),
  };
  const origin = h.epochMs() - h.now();
  globalThis.performance = { timeOrigin: origin, now: () => h.now() };
  const env = new Proxy({}, { get: (_, k) => (typeof k === "string" ? h.env(k) ?? undefined : undefined), has: (_, k) => typeof k === "string" && h.env(k) != null });
  globalThis.process = {
    env, pid: h.pid(), platform: "linux", arch: "arm64", versions: { quickjs: "ng" }, argv: [],
    exit: (c) => h.exit(c ?? 0),
    cwd: () => h.cwd(),
    nextTick: (fn, ...args) => queueMicrotask(() => fn(...args)),
    cpuUsage: (prev) => { const [user, system] = h.cpuUsage(); return prev ? { user: user - prev.user, system: system - prev.system } : { user, system }; },
    memoryUsage: () => ({ rss: h.rss(), heapUsed: h.heapBytes(), heapTotal: h.heapBytes(), external: 0, arrayBuffers: 0 }),
    on() {}, once() {}, emitWarning() {},
  };

  // Listeners registered by the shims (opt/qjs/shims): Rune events, probe lines, watch events.
  globalThis.__qjs = { onEvent: null, onLine: new Map(), onWatch: new Map() };
  globalThis.__hostTick = (events, lines, watches) => {
    const q = globalThis.__qjs;
    for (const e of events) { try { q.onEvent && q.onEvent(e); } catch (err) { console.error(err); } }
    for (const [id, l] of lines) { try { q.onLine.get("*")?.(+id, l); } catch (err) { console.error(err); } }
    for (const [id, f] of watches) { try { q.onWatch.get(+id)?.(f); } catch (err) { console.error(err); } }
    const now = h.now();
    for (const [id, t] of [...timers]) {
      if (t.at <= now && timers.has(id)) {
        if (t.repeat) t.at = now + t.repeat; else timers.delete(id);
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
