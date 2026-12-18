// The canvas's control API, served from inside a running canvas (kit/apps/canvas/AGENTS.md).
//
// It runs in the canvas's app thread, next to Vite (started by vite-plugin.mjs when the canvas
// is launched with KIT_CANVAS_CONTROL), so it sees every save, hot update and build error. It
// drives the canvas app through the bridge the app registers (apps/canvas/src/control.ts), and
// looks and measures through the framework's inspect interface only (KIT_INSPECT): pictures
// come from our renderer, never from a screen.
//
// Protocol: one JSON request per line on a Unix socket, `{"op": ..., ...}`, answered with
// `{"ok": result}` or `{"error": message}`. Requests run one at a time. Before answering, every
// request waits for the files saved so far to be hot-updated and the frame to settle, and fails
// with the build error if a saved file does not compile. In a live canvas (one the owner has
// open), requests that change what is shown are refused unless they carry `"live": true`.
import { createServer } from "node:net";
import { mkdirSync, readFileSync, rmSync, statSync, existsSync, copyFileSync, writeFileSync, writeSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, dirname, isAbsolute, join, relative, resolve } from "node:path";
import { execFileSync } from "node:child_process";
import { findEntryFiles, matchesOnly } from "../discover.mjs";
import { inspectClient } from "@rouge-kit/inspect";
import { resolveTarget } from "./targets.mjs";
import { readPng, writePng, Img } from "@rouge-kit/inspect/png";
import * as im from "@rouge-kit/inspect/image";
import { metricsFor } from "./fontinfo.mjs";
import { fileLine } from "./srcmap.mjs";
import { KIT, writeRecord, removeRecord } from "./session.mjs";

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const r1 = (v) => Math.round(v * 10) / 10;
const r2 = (v) => Math.round(v * 100) / 100;
const r3 = (v) => Math.round(v * 1000) / 1000;
const slug = (s) => String(s).replace(/[^a-zA-Z0-9]+/g, "-").replace(/^-|-$/g, "").slice(0, 60).toLowerCase() || "stage";

/** Device-pixel facts about one edge or length in points. */
/** Files Vite compiles as modules when imported bare (a file of another kind is read with a query). */
const MODULE_FILE = /\.(m?[jt]sx?|c[jt]s|json|css)$/;
const onGrid = (v, s) => Math.abs(v * s - Math.round(v * s)) < 0.01;

export function startControl({ vite, folders, css }) {
  const sockPath = process.env.KIT_CANVAS_CONTROL;
  if (!sockPath || globalThis.__kitControlServer) return;
  // Dev mode's source positions are sent relative to the workspace (jsx-dev-runtime.ts).
  globalThis.__kitSourceRoot = KIT + "/";
  const mode = process.env.KIT_CANVAS_MODE === "agent" ? "agent" : "live";
  const name = process.env.KIT_CANVAS_SESSION_NAME ?? basename(sockPath, ".sock");
  const ins = inspectClient(process.env.KIT_INSPECT);
  const env = vite.environments?.ssr;
  const outRoot = process.env.KIT_CANVAS_OUT ?? join(KIT, "tests/results/canvas-control");
  const baselines = process.env.KIT_CANVAS_BASELINES ?? join(KIT, "tests/results/canvas-control/baselines");
  const tmp = join(process.env.KIT_CANVAS_SESSION_DIR ?? tmpdir(), "snaps");
  mkdirSync(tmp, { recursive: true });

  // ---------------------------------------------------------------- hot updates and build errors

  const seen = new Map(); // file -> mtime when the watcher last reported it
  let changes = []; // {file, t}
  let lastRefreshAt = 0;
  let lastSync = Date.now();
  const broken = new Set(); // files whose last build failed: checked again on every request
  const orig = globalThis.__scheduleRefresh;
  if (orig) globalThis.__scheduleRefresh = (...a) => { lastRefreshAt = Date.now(); return orig(...a); };
  // When a React refresh last replaced components (dev-worker.mjs): a saved stylesheet reaches
  // the screen through one, after other refreshes that may replace none.
  let lastUpdatedAt = 0;
  globalThis.__kitRefreshed = (r) => { if (r.updated > 0) lastUpdatedAt = Date.now(); };
  // The modules the style compiler hot-updates for a saved stylesheet (packages/style).
  let styleUpdate = { t: 0, files: [] };
  globalThis.__kitStyleUpdated = (u) => { styleUpdate = { t: Date.now(), files: u.files }; };
  const onChange = (file) => {
    // A saved stylesheet the `try` resolver read (the design tokens): read it again.
    if (resolver?.files?.has(file)) resolver = null;
    try { seen.set(file, statSync(file).mtimeMs); } catch { seen.delete(file); }
    // The canvas reloads entry files itself (its entry list's version moves) rather than
    // through a React refresh: either tells that the update reached the app.
    changes.push({ file, t: Date.now(), version: globalThis.__kitCanvasApp?.info()?.version ?? 0 });
  };
  vite.watcher.on("change", onChange);
  vite.watcher.on("add", onChange);
  vite.watcher.on("unlink", onChange);

  function graphFiles() {
    const map = env?.moduleGraph?.fileToModulesMap;
    return map ? [...map.keys()].filter((f) => f.startsWith("/") && !f.includes("/node_modules/")) : [];
  }
  const mtime = (f) => { try { return statSync(f).mtimeMs; } catch { return -1; } };

  async function buildError(file) {
    // A file read as text (`?raw`) also has a bare node in the graph, there only so that a save
    // updates its reader; it is never compiled, and compiling it as a script fails (T196). So a
    // node is compiled again only by the url it was loaded with: one with a query, or a file
    // Vite compiles as a module.
    const compiled = (url) => url.includes("?") || MODULE_FILE.test(url);
    const mods = [...(env?.moduleGraph?.getModulesByFile(file) ?? [])].filter((m) => compiled(m.url));
    // A module whose last update failed may have left the graph: compile it by its path.
    const urls = mods.length ? mods.map((m) => m.url) : existsSync(file) && MODULE_FILE.test(file) ? [`/@fs${file}`] : [];
    // Compile it again from disk: a transform cached before the watcher's invalidation landed
    // would say the save compiles.
    for (const m of mods) env.moduleGraph.invalidateModule(m);
    for (const url of urls) {
      try { await env.transformRequest(url); } catch (e) {
        const loc = e.loc ? `${relative(KIT, e.loc.file ?? file)}:${e.loc.line}:${(e.loc.column ?? 0) + 1}: ` : `${relative(KIT, file)}: `;
        return `${loc}${String(e.message ?? e).replace(/^\[[^\]]+\]\s*/, "")}${e.frame ? `\n${e.frame}` : ""}`;
      }
    }
    return null;
  }

  const app = () => globalThis.__kitCanvasApp;
  async function waitApp(ms = 30000) {
    const end = Date.now() + ms;
    while (!app()?.info()?.loaded) {
      if (Date.now() > end) throw new Error("the canvas app did not start (see its log)");
      await sleep(25);
    }
    return app();
  }

  /** Waits until React has committed everything and the frame is idle. */
  async function settle(timeoutS = 3) {
    const a = app();
    let c = a.commits(), stable = 0;
    for (let i = 0; i < 100 && stable < 2; i++) {
      await sleep(8);
      const n = a.commits();
      stable = n === c ? stable + 1 : 0;
      c = n;
    }
    try { await ins.call({ op: "idle", timeout: timeoutS }, (timeoutS + 5) * 1000); return true; } catch { return false; }
  }

  /**
   * Waits for saved files to be applied. Returns `{ updated, ms }`; throws with the build error
   * text when a saved file does not compile.
   */
  async function sync() {
    const t0 = Date.now();
    await waitApp();
    // Files saved that the watcher has not reported yet: modules, and the stylesheets the style
    // compiler read (packages/style), which are in no module graph.
    const graph = [...graphFiles(), ...(globalThis.__kitStyleSheets ?? [])];
    let pending = [];
    for (const f of graph) {
      const m = mtime(f);
      if (!seen.has(f)) seen.set(f, m);
      else if (m > seen.get(f)) pending.push(f);
    }
    // Entry files added or removed.
    const known = new Set((app().info().files ?? []).map((f) => f.file));
    const onDisk = findEntryFiles(folders);
    const entryChange = onDisk.length !== known.size || onDisk.some((f) => !known.has(f));
    const end = Date.now() + 3000;
    while ((pending.length || entryChange) && Date.now() < end) {
      pending = pending.filter((f) => mtime(f) > (seen.get(f) ?? 0));
      const nowKnown = new Set((app().info().files ?? []).map((f) => f.file));
      const listed = onDisk.length === nowKnown.size && onDisk.every((f) => nowKnown.has(f));
      if (!pending.length && (!entryChange || listed)) break;
      await sleep(10);
    }
    const watchMs = Date.now() - t0;
    let slow = null;
    for (const f of pending) { onChange(f); vite.watcher.emit("change", f); } // the watcher missed it: tell Vite
    const inGraph = new Set(graphFiles());
    const entrySet = new Set(onDisk);
    // A stylesheet (the design tokens) is not in the module graph: the style compiler compiles
    // every module again when one is saved, so it counts as an update too.
    const fresh = changes.filter((c) => c.t >= lastSync - 50 && (inGraph.has(c.file) || entrySet.has(c.file) || known.has(c.file) || c.file.endsWith(".css")));
    const updated = [...new Set(fresh.map((c) => c.file))];
    const errors = [];
    for (const f of new Set([...updated, ...broken])) {
      // A file deleted since is not broken any more (the entry list drops it).
      if (!existsSync(f)) { broken.delete(f); continue; }
      if (f.endsWith(".css")) continue; // compiled into modules, whose errors are reported for them
      const e = await buildError(f);
      if (e) { errors.push(e); broken.add(f); } else broken.delete(f);
    }
    if (errors.length) {
      lastSync = Date.now();
      changes = [];
      const err = new Error(`a saved file does not compile:\n${errors.join("\n")}`);
      err.kind = "build";
      throw err;
    }
    if (updated.length) {
      // Wait for the hot update to reach React: a refresh after the first change of this batch
      // (an editor's save often arrives as two events, and the second may not cause a refresh).
      const firstChange = Math.min(...fresh.map((c) => c.t));
      const v0 = Math.min(...fresh.map((c) => c.version ?? 0));
      // A saved stylesheet: the style compiler names the modules it hot-updates. Entry files
      // among them reach the app through the canvas's reload of its entries (the version moves),
      // the others through a React refresh that replaces components; wait for each that applies.
      const sheet = fresh.some((c) => c.file.endsWith(".css"));
      const sheetReached = () => {
        if (styleUpdate.t < firstChange) return false;
        const entries = styleUpdate.files.some((f) => entrySet.has(f) || known.has(f));
        const others = styleUpdate.files.some((f) => !entrySet.has(f) && !known.has(f));
        return (!entries || (app().info().version ?? 0) > v0) && (!others || lastUpdatedAt >= styleUpdate.t);
      };
      const reached = () => sheet ? sheetReached() : lastRefreshAt >= firstChange || (app().info().version ?? 0) > v0;
      while (!reached() && Date.now() - firstChange < 3000) await sleep(5);
      if (!reached()) slow = "the update did not reach the app within 3 s";
      // Overrides are for trying values: a hot update clears them.
      await ins.call({ op: "clear" }).catch(() => {});
    }
    changes = changes.filter((c) => c.t >= Date.now());
    lastSync = Date.now();
    await settle();
    return { updated: updated.map((f) => relative(KIT, f)), ms: Date.now() - t0, watchMs, missed: pending.map((f) => relative(KIT, f)), ...(slow ? { slow } : {}) };
  }

  // ---------------------------------------------------------------- the stage

  const requireLive = (req, what) => {
    if (mode === "live" && !req.live) throw new Error(`this canvas is the one open on a screen; ${what} changes what is shown there. Add --live (JSON: "live": true) to do it anyway.`);
  };

  async function tree() {
    const [nodes, layout] = await Promise.all([ins.call({ op: "nodes" }), ins.call({ op: "layout" })]);
    return { nodes, layout };
  }

  async function target(t) {
    const { nodes, layout } = await tree();
    if (/\bsrc=/.test(String(t ?? ""))) {
      // `src=` names the file's own lines: take recorded positions back to them first.
      const all = [];
      const w = (ns) => { for (const n of ns ?? []) { if (n.src) all.push(n); w(n.children); } };
      w(nodes);
      for (const n of all) n.src = await placeSrc(n.src);
    }
    const r = resolveTarget(t, { nodes, layout });
    return { ...r, scale: layout.scale, layout, nodes };
  }

  function stageError(nodes) {
    let msg = null;
    const walk = (ns) => { for (const n of ns ?? []) { if (n.id === "canvas-error") msg = n.label ?? "the entry failed"; walk(n.children); } };
    walk(nodes);
    return msg;
  }

  async function setApp(patch) {
    await app().set(patch);
    await settle();
    if (mode === "agent") await fitWindow();
  }

  // The headless canvas's window is fitted to the stage, so frames stay cheap to paint.
  const MARGIN = 24;
  let swayOutput = null;
  async function fitWindow() {
    const info = app().info();
    const size = info.frameSize ?? [800, 600];
    const zoom = info.settings.scale ?? 1;
    const want = [Math.ceil(size[0] * zoom + MARGIN * 2), Math.ceil(size[1] * zoom + MARGIN * 2)];
    const layout = await ins.call({ op: "layout" });
    if (Math.abs(layout.window[0] - want[0]) < 1 && Math.abs(layout.window[1] - want[1]) < 1) return;
    await fitOutput(want, layout.scale);
    await ins.call({ op: "resize", width: want[0], height: want[1] });
    for (let i = 0; i < 100; i++) {
      const l = await ins.call({ op: "layout" });
      if (Math.abs(l.window[0] - want[0]) < 1 && Math.abs(l.window[1] - want[1]) < 1) break;
      await sleep(20);
    }
    await settle();
  }

  function swaymsg(cmd) {
    if (!process.env.SWAYSOCK) throw new Error("no compositor to change the device scale of");
    return execFileSync("swaymsg", ["-s", process.env.SWAYSOCK, cmd], { encoding: "utf8" });
  }

  /** The headless output must hold the window at the device scale. */
  async function fitOutput([w, h], scale) {
    if (mode !== "agent" || !process.env.SWAYSOCK) return;
    const need = [Math.ceil(Math.max(w, 400) * scale) + 64, Math.ceil(Math.max(h, 300) * scale) + 64];
    if (swayOutput && swayOutput[0] >= need[0] && swayOutput[1] >= need[1] && swayOutput[2] === scale) return;
    swaymsg(`output HEADLESS-1 resolution ${need[0]}x${need[1]} scale ${scale}`);
    swayOutput = [...need, scale];
  }

  async function setScale(s) {
    if (![1, 2, 3].includes(s)) throw new Error("scale is 1, 2 or 3 (device pixels per point)");
    const layout = await ins.call({ op: "layout" });
    if (layout.scale === s) return;
    if (mode !== "agent") throw new Error(`the device scale of a canvas on a screen is the screen's (${layout.scale}); use the headless canvas (kit-canvas start) for other scales`);
    swayOutput = null;
    await fitOutput(layout.window, s);
    for (let i = 0; i < 150; i++) {
      const l = await ins.call({ op: "layout" });
      if (l.scale === s) break;
      await sleep(20);
    }
    await settle();
  }

  async function setAppearance(a) {
    if (a !== "light" && a !== "dark") throw new Error(`appearance is light or dark, not ${a}`);
    const dark = a === "dark";
    if (app().info().settings.dark !== dark) await setApp({ dark });
  }

  // ---------------------------------------------------------------- pictures

  /** A picture of an area in window points, from the renderer: `{img, origin, scale}`. */
  async function capture(area) {
    const [x, y, w, h] = area;
    const ax = Math.floor(x), ay = Math.floor(y), aw = Math.ceil(x + w) - ax, ah = Math.ceil(y + h) - ay;
    const file = join(tmp, `snap-${process.pid}-${Date.now()}-${Math.random().toString(36).slice(2, 7)}.png`);
    await ins.call({ op: "snapshot", path: file, rect: [ax, ay, aw, ah] });
    const full = readPng(file);
    rmSync(file, { force: true });
    const s = full.width / aw;
    const dx = Math.floor((x - ax) * s + 1e-6), dy = Math.floor((y - ay) * s + 1e-6);
    const dw = Math.ceil((x + w - ax) * s - 1e-6) - dx, dh = Math.ceil((y + h - ay) * s - 1e-6) - dy;
    return { img: im.crop(full, dx, dy, dw, dh), origin: [ax + dx / s, ay + dy / s], scale: s };
  }

  function outPath(req, base) {
    if (req.out) { mkdirSync(dirname(resolve(req.out)), { recursive: true }); return resolve(req.out); }
    mkdirSync(outRoot, { recursive: true });
    return join(outRoot, `${base}.png`);
  }

  /** Bounds of a rectangle (window points) relative to the stage, in points and device pixels. */
  function bounds(rect, frame, s) {
    const p = [rect[0] - frame[0], rect[1] - frame[1], rect[2], rect[3]];
    return {
      points: p.map(r3),
      device: p.map((v) => r2(v * s)),
      onPixelGrid: { left: onGrid(p[0], s), top: onGrid(p[1], s), right: onGrid(p[0] + p[2], s), bottom: onGrid(p[1] + p[3], s) },
    };
  }

  async function nodeInfo(id) {
    return id ? ins.call({ op: "node", id }).catch(() => null) : null;
  }

  /** The text elements at or under a target, with their baselines and font metrics. */
  function texts(t) {
    const out = [];
    const want = new Set();
    const collect = (n) => { if (n.kind === "text" || n.kind === "input") want.add(n.id); for (const c of n.children ?? []) collect(c); };
    if (t.node) collect(t.node);
    for (const e of t.layout.elements) {
      if (!want.has(e.id) || e.baseline == null || !e.font) continue;
      const fm = metricsFor({ mono: /mono|code/i.test(e.font.family ?? "") });
      const capH = fm?.capHeight ? (fm.capHeight / fm.unitsPerEm) * e.font.size : null;
      const xH = fm?.xHeight ? (fm.xHeight / fm.unitsPerEm) * e.font.size : null;
      out.push({ id: e.id, rect: e.rect, baseline: e.baseline, capTop: capH == null ? null : e.baseline - capH, xTop: xH == null ? null : e.baseline - xH, font: e.font });
    }
    return out;
  }

  /**
   * A device scale for one request (`scale` on shot, measure, baseline, diff): set for the
   * request and put back after it. `kit-canvas stage --scale` sets it for good.
   */
  async function atScale(req, f) {
    if (!req.scale) return f();
    const was = (await ins.call({ op: "layout" })).scale;
    await setScale(Number(req.scale));
    try { return await f(); } finally { if (was !== Number(req.scale)) await setScale(was); }
  }

  const shoot = (req) => atScale(req, () => shootNow(req));
  async function shootNow(req) {
    const before = app().info().settings.dark ? "dark" : "light";
    const looks = req.appearance === "both" ? ["light", "dark"] : [req.appearance ?? before];
    if (looks.some((a) => a !== before)) requireLive(req, "switching the appearance");
    const k = Math.max(1, Math.floor(Number(req.magnify ?? 1)));
    const pad = Number(req.pad ?? 0);
    const overlays = new Set(req.overlays ?? []);
    const pics = [];
    let info = null;
    try {
      for (const look of looks) {
        await setAppearance(look);
        const t = await target(req.target);
        const s = t.scale;
        const area = [t.rect[0] - pad, t.rect[1] - pad, t.rect[2] + 2 * pad, t.rect[3] + 2 * pad];
        const cap = await capture(area);
        let img = im.magnify(cap.img, k, { grid: req.grid !== false });
        // Overlays, at their exact place on the magnified picture.
        const P = (x, y) => [(x - cap.origin[0]) * s * k, (y - cap.origin[1]) * s * k];
        let rOff = 0;
        if (overlays.size) {
          const [bx, by] = P(t.rect[0], t.rect[1]);
          const bw = t.rect[2] * s * k, bh = t.rect[3] * s * k;
          if (overlays.has("bounds")) im.rect(img, bx, by, bw, bh, im.COLORS.bounds);
          if (overlays.has("padding") && t.id) {
            const n = await nodeInfo(t.id);
            const p = n?.style?.padding ?? [0, 0, 0, 0], b = n?.style?.borderWidth ?? [0, 0, 0, 0];
            im.rect(img, bx + (p[3] + b[3]) * s * k, by + (p[0] + b[0]) * s * k, bw - (p[1] + p[3] + b[1] + b[3]) * s * k, bh - (p[0] + p[2] + b[0] + b[2]) * s * k, im.COLORS.padding);
          }
          if (overlays.has("center")) im.cross(img, bx + bw / 2, by + bh / 2, Math.max(4, 3 * k), im.COLORS.center);
          if (overlays.has("baseline") || overlays.has("baselines")) {
            for (const tx of texts(t)) {
              const [x0, yb] = P(tx.rect[0], tx.baseline), [x1] = P(tx.rect[0] + tx.rect[2], 0);
              im.hline(img, x0, x1, yb, im.COLORS.baseline);
              if (tx.capTop != null) im.hline(img, x0, x1, P(0, tx.capTop)[1], im.COLORS.cap, 0.7);
            }
          }
          if (overlays.has("ink")) {
            const ink = inkOf(cap.img, t, cap.origin, s, null);
            if (ink.box) im.rect(img, ink.box[0] * k, ink.box[1] * k, ink.box[2] * k, ink.box[3] * k, im.COLORS.ink);
          }
          if (overlays.has("rulers")) {
            const r = im.rulers(img, k, { every: 8 });
            img = r.img; rOff = r.offset;
          }
        }
        if (req.label) im.label(img, look, 4 + rOff, 4 + rOff, [255, 255, 255], 2, [0, 0, 0]);
        pics.push(img);
        info = { t, cap, s };
      }
    } finally {
      if (looks.length > 1 || looks[0] !== before) await setAppearance(before);
    }
    const img = pics.length > 1 ? im.sideBySide(pics, { gap: 8 * Math.max(1, Math.min(k, 4)) }) : pics[0];
    if (img.width * img.height > 40e6) throw new Error(`the picture would be ${img.width}×${img.height}; magnify less or shoot a smaller part`);
    const { t, cap, s } = info;
    const path = outPath(req, `${slug(req.target ?? "stage")}${req.appearance ? "." + req.appearance : ""}${k > 1 ? `.x${k}` : ""}`);
    writePng(path, img);
    return {
      path,
      size: [img.width, img.height],
      scale: s,
      magnify: k,
      appearance: looks,
      target: { id: t.id ?? null, matches: t.matches, ...bounds(t.rect, t.frame, s) },
      origin: bounds([cap.origin[0], cap.origin[1], cap.img.width / s, cap.img.height / s], t.frame, s).points,
    };
  }

  // ---------------------------------------------------------------- measuring

  /**
   * Ink inside an element: pixels that differ from its background, inside its own box minus its
   * border and rounded corners (so the box's own edge is not counted). Coordinates are device
   * pixels of `img`, whose top-left is `origin` (window points).
   */
  function inkOf(img, t, origin, s, style, opts = {}) {
    const bx = (t.rect[0] - origin[0]) * s, by = (t.rect[1] - origin[1]) * s, bw = t.rect[2] * s, bh = t.rect[3] * s;
    const rad = style?.radius ?? 0;
    const r = (Array.isArray(rad) ? Math.max(...rad) : rad) * s;
    const bwid = Math.max(...(style?.borderWidth ?? [0])) * s;
    const inset = opts.inset ?? (bwid > 0 || r > 0 ? bwid + 1 : 0);
    const x0 = bx + inset, y0 = by + inset, x1 = bx + bw - inset, y1 = by + bh - inset, rr = Math.max(0, r - inset);
    const mask = (x, y) => {
      const px = x + 0.5, py = y + 0.5;
      if (px < x0 || py < y0 || px > x1 || py > y1) return false;
      const cx = Math.max(x0 + rr - px, 0, px - (x1 - rr)), cy = Math.max(y0 + rr - py, 0, py - (y1 - rr));
      return cx * cx + cy * cy <= rr * rr + 1e-6;
    };
    const ink = im.ink(img, { mask, threshold: opts.threshold ?? 24 });
    return { ...ink, boxDevice: [bx, by, bw, bh] };
  }

  const measure = (req) => atScale(req, () => measureNow(req));
  async function measureNow(req) {
    const t = await target(req.target);
    const s = t.scale;
    const node = t.id ? await nodeInfo(t.id) : null;
    const out = {
      id: t.id ?? null,
      matches: t.matches,
      scale: s,
      bounds: bounds(t.rect, t.frame, s),
      src: await placeSrc(node?.src),
      path: node?.path?.map((p) => `${p.kind}${p.id && !/^n\d+$/.test(p.id) ? "#" + p.id : ""}${p.role ? `[${p.role}]` : ""}`).join(" > ") ?? null,
      style: node?.style ?? null,
      font: node?.font ?? null,
      states: node?.states ?? [],
    };
    const tx = texts(t);
    if (tx.length) {
      out.text = tx.map((x) => ({
        id: x.id,
        baseline: r3(x.baseline - t.frame[1]),
        baselineDevice: r2((x.baseline - t.frame[1]) * s),
        baselineOnPixelGrid: onGrid(x.baseline - t.frame[1], s),
        capTop: x.capTop == null ? null : r3(x.capTop - t.frame[1]),
        xTop: x.xTop == null ? null : r3(x.xTop - t.frame[1]),
        font: x.font,
      }));
    }
    if (req.ink !== false) {
      const cap = await capture(t.rect);
      const ink = inkOf(cap.img, t, cap.origin, s, node?.style, { threshold: req.threshold });
      if (ink.box) {
        const [bx, by, bw, bh] = ink.boxDevice;
        const [ix, iy, iw, ih] = ink.box;
        const off = { left: ix - bx, right: bx + bw - (ix + iw), top: iy - by, bottom: by + bh - (iy + ih) };
        out.ink = {
          background: im.toHex(ink.background),
          pixels: ink.pixels,
          box: bounds([cap.origin[0] + ix / s, cap.origin[1] + iy / s, iw / s, ih / s], t.frame, s),
          offsets: Object.fromEntries(Object.entries(off).map(([k, v]) => [k, r1(v)])),
          offCenter: { x: r1((off.left - off.right) / 2), y: r1((off.top - off.bottom) / 2) },
          massOffCenter: { x: r1(ink.center[0] - (bx + bw / 2)), y: r1(ink.center[1] - (by + bh / 2)) },
          unit: "device pixels",
        };
      } else out.ink = { background: im.toHex(ink.background), pixels: 0 };
    }
    return out;
  }

  async function relate(req) {
    const { nodes, layout } = await tree();
    const a = resolveTarget(req.a, { nodes, layout }), b = resolveTarget(req.b, { nodes, layout });
    const s = layout.scale;
    const [ax, ay, aw, ah] = a.rect, [bx, by, bw, bh] = b.rect;
    const pt = (v) => ({ points: r3(v), device: r2(v * s) });
    const out = {
      a: { id: a.id ?? null, ...bounds(a.rect, a.frame, s) },
      b: { id: b.id ?? null, ...bounds(b.rect, b.frame, s) },
      gap: {
        horizontal: bx >= ax + aw ? pt(bx - (ax + aw)) : ax >= bx + bw ? pt(ax - (bx + bw)) : null,
        vertical: by >= ay + ah ? pt(by - (ay + ah)) : ay >= by + bh ? pt(ay - (by + bh)) : null,
      },
      edges: { left: pt(bx - ax), right: pt(bx + bw - (ax + aw)), top: pt(by - ay), bottom: pt(by + bh - (ay + ah)) },
      centers: { x: pt(bx + bw / 2 - (ax + aw / 2)), y: pt(by + bh / 2 - (ay + ah / 2)) },
      scale: s,
    };
    const ta = texts({ ...a, layout }), tb = texts({ ...b, layout });
    if (ta.length && tb.length) out.baselines = pt(tb[0].baseline - ta[0].baseline);
    if (req.inkCenters) {
      const ma = await measure({ target: req.a }), mb = await measure({ target: req.b });
      out.inkCenters = { a: ma.ink?.offCenter ?? null, b: mb.ink?.offCenter ?? null };
    }
    return out;
  }

  async function colorAt(spec, t0) {
    if (typeof spec === "string" && spec.startsWith("#")) return im.parseHex(spec);
    let x, y;
    if (Array.isArray(spec)) [x, y] = [t0.frame[0] + spec[0], t0.frame[1] + spec[1]];
    else {
      const t = await target(spec);
      [x, y] = [t.rect[0] + t.rect[2] / 2, t.rect[1] + t.rect[3] / 2];
    }
    const c = await capture([x, y, 1 / t0.scale, 1 / t0.scale]);
    return c.img.at(0, 0);
  }

  async function sample(req) {
    const t0 = await target("stage");
    const at = typeof req.at === "string" ? req.at.split(",").map(Number) : req.at;
    const c = await colorAt(at ?? req.target, t0);
    const out = { color: im.toHex(c) };
    if (req.against) {
      const b = await colorAt(typeof req.against === "string" && /^[\d.]+,[\d.]+$/.test(req.against) ? req.against.split(",").map(Number) : req.against, t0);
      out.against = im.toHex(b);
      out.contrast = r2(im.contrast(c, b));
    }
    return out;
  }

  /** Contrast of an element's ink against its background. */
  async function contrastOf(req) {
    const t = await target(req.target);
    const node = t.id ? await nodeInfo(t.id) : null;
    const cap = await capture(t.rect);
    const ink = inkOf(cap.img, t, cap.origin, t.scale, node?.style);
    if (!ink.box) return { background: im.toHex(ink.background), ink: null, contrast: null };
    // The ink colour: the pixel that differs most from the background.
    let best = null, bd = -1;
    for (let y = ink.box[1]; y < ink.box[1] + ink.box[3]; y++) for (let x = ink.box[0]; x < ink.box[0] + ink.box[2]; x++) {
      const p = cap.img.at(x, y), d = Math.abs(p[0] - ink.background[0]) + Math.abs(p[1] - ink.background[1]) + Math.abs(p[2] - ink.background[2]);
      if (d > bd) { bd = d; best = p; }
    }
    return { background: im.toHex(ink.background), ink: im.toHex(best), contrast: r2(im.contrast(best, ink.background)) };
  }

  // ---------------------------------------------------------------- comparing

  async function diffOp(req) {
    let a, b, aPath, bPath;
    if (req.baseline) {
      bPath = join(baselines, `${slug(req.baseline)}.png`);
      if (!existsSync(bPath)) throw new Error(`no baseline ${req.baseline} (save one with: kit-canvas baseline ${req.baseline} <target>)`);
      const shot = await shoot({ ...req, out: join(tmp, "diff-now.png") });
      aPath = shot.path;
      [a, b] = [readPng(bPath), readPng(aPath)];
    } else {
      [aPath, bPath] = [resolve(req.a), resolve(req.b)];
      [a, b] = [readPng(aPath), readPng(bPath)];
    }
    const d = im.diff(a, b, { threshold: Number(req.threshold ?? 0) });
    const path = outPath(req, `diff-${slug(req.baseline ?? basename(aPath, ".png"))}`);
    writePng(path, d.img);
    return { path, pixels: d.pixels, box: d.box, maxDifference: d.maxDifference, sizes: d.sizes, same: d.pixels === 0, a: req.baseline ? bPath : aPath, b: aPath === bPath ? null : req.baseline ? aPath : bPath };
  }

  async function baseline(req) {
    mkdirSync(baselines, { recursive: true });
    const r = await shoot({ ...req, out: join(baselines, `${slug(req.name)}.png`) });
    return { ...r, name: req.name };
  }

  /** One element across the variants (or every match of a target), in light and dark. */
  async function sheet(req) {
    const before = app().info().settings.dark ? "dark" : "light";
    const looks = req.appearance && req.appearance !== "both" ? [req.appearance] : ["light", "dark"];
    if (looks.some((a) => a !== before)) requireLive(req, "switching the appearance");
    const pad = Number(req.pad ?? 8);
    const k = Math.max(1, Math.floor(Number(req.magnify ?? 1)));
    const blocks = [];
    let cells = null;
    try {
      for (const look of looks) {
        await setAppearance(look);
        const t = await target(req.target ?? "stage");
        let list = req.target ? t.all : t.layout.elements.filter((e) => e.id.startsWith("variants-cell:")).map((e) => ({ id: e.id, rect: e.rect }));
        if (!list.length) throw new Error("nothing to put on a sheet: the entry has no variants grid; name a target that matches several elements");
        if (req.inner && !req.target) {
          // The element inside each cell, not the cell's box.
          const byId = new Map(t.layout.elements.map((e) => [e.id, e]));
          const kids = (id) => { let f = null; const w = (ns) => { for (const n of ns ?? []) { if (n.id === id) f = n; w(n.children); } }; w(t.nodes); return f?.children ?? []; };
          list = list.map((c) => { const ch = kids(c.id)[0]; return ch && byId.get(ch.id) ? { id: c.id, rect: byId.get(ch.id).rect } : c; });
        }
        // Each element is labelled by the variants cell it sits in, when it sits in one.
        const cellOf = new Map();
        const walk = (ns, cell) => { for (const n of ns ?? []) { const c = n.id.startsWith("variants-cell:") ? n.id : cell; if (c) cellOf.set(n.id, c); walk(n.children, c); } };
        walk(t.nodes, null);
        cells = list.map((c) => {
          const m = /^variants-cell:(.*)\/(.*)$/.exec(cellOf.get(c.id) ?? c.id);
          return { id: c.id, row: m ? m[1] : c.id, col: m ? m[2] : "", rect: c.rect };
        });
        const pics = [];
        for (const c of cells) {
          const cap = await capture([c.rect[0] - pad, c.rect[1] - pad, c.rect[2] + 2 * pad, c.rect[3] + 2 * pad]);
          pics.push(im.magnify(cap.img, k, { grid: false }));
        }
        blocks.push({ look, pics });
      }
    } finally {
      if (looks.some((a) => a !== before)) await setAppearance(before);
    }
    // Rows and columns from the cells' labels.
    const rows = [...new Set(cells.map((c) => c.row))], cols = [...new Set(cells.map((c) => c.col))];
    const cw = Math.max(...blocks[0].pics.map((p) => p.width)), ch = Math.max(...blocks[0].pics.map((p) => p.height));
    const labelW = Math.max(40, ...rows.map((r) => r.length * 8 + 8)), head = 16, gap = 6;
    const blockW = labelW + cols.length * (cw + gap);
    const W = blocks.length * blockW + (blocks.length - 1) * 16, H = head + 14 + rows.length * (ch + gap);
    const out = im.fill(new Img(W, H), [200, 200, 200, 255]);
    blocks.forEach((b, bi) => {
      const x0 = bi * (blockW + 16);
      im.label(out, b.look, x0 + 4, 3, [30, 30, 30], 2);
      cols.forEach((c, ci) => im.label(out, c.slice(0, Math.floor(cw / 4)), x0 + labelW + ci * (cw + gap), head, [60, 60, 60], 1));
      rows.forEach((r, ri) => im.label(out, r.slice(0, Math.floor(labelW / 4) - 1), x0 + 2, head + 14 + ri * (ch + gap) + 4, [60, 60, 60], 1));
      cells.forEach((c, i) => im.paste(out, b.pics[i], x0 + labelW + cols.indexOf(c.col) * (cw + gap), head + 14 + rows.indexOf(c.row) * (ch + gap)));
    });
    const path = outPath(req, `sheet-${slug(app().info().current ?? "entry")}`);
    writePng(path, out);
    return { path, size: [W, H], rows, columns: cols, appearances: looks, cells: cells.map((c) => c.id) };
  }

  // ---------------------------------------------------------------- adjusting

  let resolver = null;
  async function getResolver() {
    if (!resolver) {
      const { createResolver } = await import("@rouge-kit/style/resolve");
      resolver = await createResolver({ cssFile: css });
    }
    return resolver;
  }
  async function compile(classes) {
    await getResolver();
    const { style, issues } = resolver.resolveClasses(classes.split(/\s+/).filter(Boolean));
    const errors = issues.filter((i) => i.level === "error");
    if (errors.length) throw new Error(`the classes do not compile:\n${errors.map((e) => `${e.cls}: ${e.message}`).join("\n")}`);
    return style;
  }

  async function sourceOf(req) {
    const t = await target(req.target);
    if (!t.id) throw new Error("a rectangle has no source");
    const n = await nodeInfo(t.id);
    const src = await placeSrc(n?.src);
    const at = src?.at, use = src?.use;
    if (!at && !use) return { id: t.id, src: null, note: "no source positions: is the canvas in dev mode (kit-canvas dev or start)?" };
    const line = (file, l) => { try { return readFileSync(file, "utf8").split("\n")[l - 1]?.trim() ?? null; } catch { return null; } };
    const out = { id: t.id, kind: n.kind };
    if (at) out.element = { file: relative(KIT, at[0]), line: at[1], column: at[2], code: line(at[0], at[1]) };
    if (use) {
      out.component = { name: use[3] ?? null, usedAt: { file: relative(KIT, use[0]), line: use[1], column: use[2], code: line(use[0], use[1]) } };
      // A styled component: find its declaration (`const Name = tiwi...`) in that file or what it imports.
      const tag = /<([A-Z][\w.]*)/.exec(line(use[0], use[1]) ?? "")?.[1];
      if (tag) {
        out.component.tag = tag;
        const decl = findDeclaration(use[0], tag);
        if (decl) out.component.declaredAt = decl;
      }
    }
    out.path = n.path?.map((p) => p.id).join(" > ");
    return out;
  }

  /** Source positions as recorded (after the style compiler) taken back to the file's own lines. */
  async function placeSrc(src) {
    if (!src) return null;
    const r = await getResolver();
    const fix = (p) => {
      if (!p) return p;
      const file = isAbsolute(p[0]) ? p[0] : join(KIT, p[0]);
      const f = fileLine(file, p[1], p[2], r, mtime(file));
      return [file, f.line, f.column, ...p.slice(3)];
    };
    return { at: fix(src.at), use: fix(src.use) };
  }

  function findDeclaration(file, name, depth = 0) {
    let text;
    try { text = readFileSync(file, "utf8"); } catch { return null; }
    const lines = text.split("\n");
    const re = new RegExp(`^\\s*(export\\s+)?(const|function|let)\\s+${name}\\b`);
    const i = lines.findIndex((l) => re.test(l));
    if (i >= 0) return { file: relative(KIT, file), line: i + 1, code: lines[i].trim(), tiwi: /tiwi[.(]/.test(lines[i]) };
    if (depth > 2) return null;
    const imp = new RegExp(`import\\s*\\{[^}]*\\b${name}\\b[^}]*\\}\\s*from\\s*["'](\\.[^"']+)["']`).exec(text);
    if (!imp) return null;
    for (const ext of ["", ".tsx", ".ts", "/index.tsx", "/index.ts"]) {
      const f = resolve(dirname(file), imp[1] + ext);
      if (existsSync(f) && statSync(f).isFile()) return findDeclaration(f, name, depth + 1);
    }
    return null;
  }

  // ---------------------------------------------------------------- requests

  function entryList() {
    const info = app().info();
    return {
      current: info.current,
      entries: info.items.map((i) => ({ ...i, current: i.id === info.current })),
      fileErrors: info.errors,
    };
  }

  function findEntry(pattern) {
    const { items } = app().info();
    const p = String(pattern);
    const lc = p.toLowerCase();
    return items.find((i) => i.id === p) ?? items.find((i) => i.title.toLowerCase() === lc || `${i.group}/${i.title}`.toLowerCase() === lc)
      ?? items.find((i) => matchesOnly(p.includes("*") ? p : `*${p}*`, i));
  }

  // ---------------------------------------------------------------- health
  // Entry files that failed to load (a missing module, a syntax error, an import that throws):
  // each new failure is written to the canvas's log as an `entry-error` line, and `health`
  // answers with all of them, so a canvas that opened with broken entries says so.
  const logged = new Set();
  function logEntryErrors() {
    const info = app()?.info();
    if (!info?.loaded) return;
    const now = new Set();
    for (const e of info.errors ?? []) {
      const k = `${e.file}\n${e.message}`;
      now.add(k);
      if (!logged.has(k)) writeSync(2, JSON.stringify({ event: "entry-error", file: e.file, message: e.message }) + "\n");
    }
    logged.clear();
    for (const k of now) logged.add(k);
  }
  setInterval(logEntryErrors, 250).unref?.();

  // `loading` until the first entry list has arrived: until then 0 entries is not a result.
  function health() {
    const info = app()?.info();
    if (!info?.loaded) return { ok: false, loading: true, entries: 0, files: info?.files?.length ?? 0, failed: [], unlisted: [] };
    logEntryErrors();
    const failed = info.errors ?? [];
    // Entry files on disk that the list does not hold (once, files added while the canvas ran
    // dropped out of it at a later update, and health went on saying ok: T192).
    const listed = new Set(info.files.map((f) => f.file));
    const unlisted = findEntryFiles(folders).filter((f) => !listed.has(f)).map((f) => relative(KIT, f));
    return { ok: failed.length === 0 && unlisted.length === 0, loading: false, entries: info.items.length, files: info.files.length, failed, unlisted, assistive: info.assistive ?? false };
  }

  function status() {
    const info = app()?.info();
    return {
      name, mode, pid: process.pid, folders,
      current: info?.current ?? null,
      settings: info?.settings ?? null,
      frameSize: info?.frameSize ?? null,
    };
  }

  const OPS = {
    hello: async () => status(),
    status: async () => {
      const layout = await ins.call({ op: "layout" });
      return { ...status(), scale: layout.scale, window: layout.window, overrides: await ins.call({ op: "overrides" }), stats: app().info().stats ?? null };
    },
    sync: async () => ({}),
    // Read only, and answered at once: what the window recorded of the recent drags.
    drags: async () => ins.call({ op: "drags" }),
    health: async () => health(),
    entries: async () => entryList(),
    open: async (req) => {
      requireLive(req, "opening an entry");
      const e = findEntry(req.entry);
      if (!e) throw new Error(`no entry matches ${JSON.stringify(req.entry)}; \`kit-canvas entries\` lists them`);
      if (app().info().current !== e.id) {
        await ins.call({ op: "clear" }).catch(() => {});
        await setApp({ selected: e.id });
      }
      if (req.stage) await OPS.stage({ ...req.stage, live: req.live });
      const info = app().info();
      const err = stageError((await tree()).nodes);
      return { entry: e, frameSize: info.frameSize, error: err };
    },
    stage: async (req) => {
      const patch = {};
      if (req.appearance) { if (!["light", "dark"].includes(req.appearance)) throw new Error("appearance is light or dark"); patch.dark = req.appearance === "dark"; }
      if (req.size) {
        const m = /^(\d+)x(\d+)$/.exec(String(req.size));
        patch.size = m && !["800x600", "1280x800", "1920x1080"].includes(req.size) ? [Number(m[1]), Number(m[2])] : req.size === "entry" ? "preferred" : req.size;
      }
      if (req.background) patch.background = req.background === "entry" ? "preferred" : req.background;
      // Zoom: the canvas's magnification of the stage, 0.25 to 8, about the stage's centre
      // (control.ts, `zoom`).
      if (req.zoom) patch.zoom = Number(req.zoom);
      if (Object.keys(patch).length || req.scale) requireLive(req, "changing the stage");
      if (Object.keys(patch).length) await setApp(patch);
      if (req.scale) await setScale(Number(req.scale));
      const layout = await ins.call({ op: "layout" });
      return { settings: app().info().settings, frameSize: app().info().frameSize, scale: layout.scale };
    },
    knobs: async (req) => {
      if (req.set && Object.keys(req.set).length) {
        requireLive(req, "changing the entry's knobs");
        await app().setKnobs(req.set);
        await settle();
      }
      return app().info().knobs;
    },
    state: async (req) => {
      requireLive(req, "forcing a state");
      const t = await target(req.target);
      if (!t.id) throw new Error("states are forced on an element, not a rectangle");
      const states = req.states;
      const r = await ins.call({ op: "force", id: t.id, states });
      await settle();
      return { id: t.id, states: r.states };
    },
    override: async (req) => {
      requireLive(req, "trying a style");
      const t = await target(req.target);
      if (!t.id) throw new Error("styles are tried on an element, not a rectangle");
      let style = req.style ?? null;
      if (req.classes != null) style = await compile(req.classes);
      const list = await ins.call({ op: "override", id: t.id, style, replace: !!req.replace, label: req.classes ?? null });
      await settle();
      return { id: t.id, style, overrides: list };
    },
    overrides: async () => ins.call({ op: "overrides" }),
    reset: async (req) => {
      requireLive(req, "clearing overrides");
      let id = null;
      if (req.target) id = (await target(req.target)).id;
      const list = await ins.call(id ? { op: "clear", id } : { op: "clear" });
      await settle();
      return { overrides: list };
    },
    find: async (req) => {
      const t = await target(req.target);
      return { id: t.id ?? null, matches: t.matches, ...bounds(t.rect, t.frame, t.scale), all: (t.all ?? []).map((a) => ({ id: a.id, ...bounds(a.rect, t.frame, t.scale) })) };
    },
    node: async (req) => {
      const t = await target(req.target);
      return nodeInfo(t.id);
    },
    tree: async () => {
      const { nodes } = await tree();
      const strip = (ns) => (ns ?? []).map(({ parent, children, ...n }) => (children?.length ? { ...n, children: strip(children) } : n));
      let frame = null;
      const w = (ns) => { for (const n of ns ?? []) { if (n.id === "canvas-frame") frame = n; w(n.children); } };
      w(nodes);
      return strip(frame ? [frame] : nodes);
    },
    shot: shoot,
    measure,
    relate,
    sample,
    drawn: drawnOp,
    contrast: contrastOf,
    diff: diffOp,
    baseline,
    sheet,
    source: sourceOf,
  };

  // ---------------------------------------------------------------- motion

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
    const t = await target(req.target);
    if (!t.id) throw new Error("drawn needs an element, not a rectangle");
    const [fx, fy] = t.frame;
    const rel = (r) => r && [r3(r[0] - fx), r3(r[1] - fy), r3(r[2]), r3(r[3])];
    const conv = (d) => d && { bounds: rel(d.bounds), target: rel(d.target), opacity: r3(d.opacity), scale: r3(d.scale), fill: d.fill ?? null, moving: !!d.moving, exiting: !!d.exiting };
    if (!req.for) return conv(await ins.call({ op: "drawn", id: t.id }));
    sampler ??= inspectClient(process.env.KIT_INSPECT);
    const span = Math.min(Number(req.for), 10000);
    let during = null, failed = null;
    if (req.during) {
      const op = OPS[req.during.op];
      if (!op || req.during.op === "drawn") throw new Error(`during: unknown request ${JSON.stringify(req.during.op)}`);
      during = Promise.resolve().then(() => op({ ...req.during, live: req.live })).catch((e) => { failed = e; });
    }
    const t0 = Date.now(), samples = [];
    while (Date.now() - t0 < span) samples.push({ t: Date.now() - t0, ...conv(await sampler.call({ op: "drawn", id: t.id })) });
    await during;
    if (failed) throw failed;
    await settle();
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

  // ---------------------------------------------------------------- the socket

  let chain = Promise.resolve();
  async function run(req) {
    const op = OPS[req.op];
    if (!op) throw new Error(`unknown request ${JSON.stringify(req.op)}; known: ${Object.keys(OPS).join(", ")}`);
    const t0 = Date.now();
    // `health` answers at once while the entries are still loading (it says so).
    const quick = req.op === "hello" || req.op === "drags" || (req.op === "health" && !app()?.info()?.loaded);
    // `health` reports a file that does not compile with the others that failed to load, rather
    // than failing itself.
    const s = quick ? null : req.op === "health" ? await sync().catch((e) => (e.kind === "build" ? { build: e.message } : Promise.reject(e))) : await sync();
    const result = await op(req);
    if (req.op === "health" && s?.build) Object.assign(result, { ok: false, build: s.build });
    // The entry's own error (it threw while rendering) is reported with every answer.
    const err = quick ? null : stageError((await ins.call({ op: "nodes" }).catch(() => [])));
    return { result, sync: s, entryError: err, ms: Date.now() - t0 };
  }

  rmSync(sockPath, { force: true });
  mkdirSync(dirname(sockPath), { recursive: true, mode: 0o700 });
  const srv = createServer((conn) => {
    conn.setEncoding("utf8");
    let buf = "";
    conn.on("data", (d) => {
      buf += d;
      let i;
      while ((i = buf.indexOf("\n")) >= 0) {
        const line = buf.slice(0, i);
        buf = buf.slice(i + 1);
        if (!line.trim()) continue;
        let req;
        try { req = JSON.parse(line); } catch (e) { conn.write(JSON.stringify({ error: `not JSON: ${e.message}` }) + "\n"); continue; }
        chain = chain.then(async () => {
          try {
            const r = await run(req);
            conn.write(JSON.stringify({ ok: r.result, sync: r.sync, entryError: r.entryError, ms: r.ms }) + "\n");
          } catch (e) {
            conn.write(JSON.stringify({ error: e.message, kind: e.kind ?? null }) + "\n");
          }
        });
      }
    });
    conn.on("error", () => {});
  });
  srv.listen(sockPath, () => {
    writeRecord({
      name, mode, pid: process.pid, folders, control: sockPath, inspect: process.env.KIT_INSPECT,
      swayPid: process.env.KIT_CANVAS_SWAY_PID ? Number(process.env.KIT_CANVAS_SWAY_PID) : null,
      dir: process.env.KIT_CANVAS_SESSION_DIR ?? null, startedAt: new Date().toISOString(),
    });
  });
  // The record and the socket go with the canvas's app thread, which is where this server runs:
  // said in the log, since the window may stay open after it (docs/threads.md, "Busy state").
  const bye = (code) => {
    try { removeRecord(name); rmSync(sockPath, { force: true }); } catch {}
    try { writeSync(2, JSON.stringify({ event: "control-closed", session: name, why: `the canvas's app thread is ending (exit code ${code})` }) + "\n"); } catch {}
  };
  process.on("exit", bye);
  globalThis.__kitControlServer = srv;
  // In agent mode, the window starts fitted to the first entry.
  if (mode === "agent") waitApp(60000).then(() => settle()).then(() => fitWindow()).catch(() => {});
}
