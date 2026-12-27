// The control server's hot updates and build errors (server.mjs): every request first waits for
// the files saved so far to reach the app, and fails with the build error of one that does not
// compile.
import { existsSync, statSync } from "node:fs";
import { relative } from "node:path";
import { findEntryFiles } from "../discover.mjs";
import { KIT } from "./session.mjs";
import { MODULE_FILE, mtime, sleep } from "./helpers.mjs";

// The watcher (chokidar, inside Vite) drops a change of a file that comes less than this after the
// last one it reported for it, and never reports it: two saves of a file that close, and the
// second is ours to tell. A change it did not drop is reported well within the second figure.
const DROPPED_MS = 50, REPORT_MS = 100;

export function updates(cx) {
  const { vite, env, folders, ins, app, waitUntil, atRest } = cx;

  const seen = new Map(); // file -> mtime when the watcher last reported it
  const reportedAt = new Map(); // file -> when that was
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
    if (cx.resolver?.files?.has(file)) cx.resolver = null;
    try { seen.set(file, statSync(file).mtimeMs); } catch { seen.delete(file); }
    reportedAt.set(file, Date.now());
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

  async function waitApp(ms = 30000) {
    const end = Date.now() + ms;
    while (!app()?.info()?.loaded) {
      if (Date.now() > end) throw new Error("the canvas app did not start (see its log)");
      await sleep(25);
    }
    return app();
  }

  /** Waits until React has committed everything and the frame is idle. One that does not come is
   *  no error, since an entry may move for ever; it is said (waits.mjs). A request that starts a
   *  longer motion says how long it may take (`rest`, server.mjs). */
  async function settle() {
    const a = app();
    let c = a.commits(), stable = 0;
    await sleep(8);
    await waitUntil("canvas.commits", () => {
      const n = a.commits();
      stable = n === c ? stable + 1 : 0;
      c = n;
      return stable >= 2;
    }, { ms: 800, every: 8, why: () => "React did not stop committing" });
    await atRest("canvas.idle", ins, cx.rest);
  }

  /** Whether the watcher dropped the last save of `f` (above), so that waiting for it is no use. */
  function isDropped(f) {
    const m = mtime(f);
    return m - (reportedAt.get(f) ?? -Infinity) < DROPPED_MS && Date.now() - m >= REPORT_MS;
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
    const isListed = () => {
      const nowKnown = new Set((app().info().files ?? []).map((f) => f.file));
      return onDisk.length === nowKnown.size && onDisk.every((f) => nowKnown.has(f));
    };
    await waitUntil("canvas.watcher", () => {
      pending = pending.filter((f) => mtime(f) > (seen.get(f) ?? 0));
      return pending.every(isDropped) && (!entryChange || isListed());
    }, {
      ms: 3000,
      every: 10,
      why: () => [
        pending.length ? `the watcher did not report ${pending.map((f) => relative(KIT, f)).join(", ")}` : "",
        entryChange && !isListed() ? "the entry list did not follow the entry files" : "",
      ].filter(Boolean).join("; "),
    });
    const watchMs = Date.now() - t0;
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
      await waitUntil("canvas.update", reached, {
        ms: 3000 - (Date.now() - firstChange),
        every: 5,
        why: () => `the update of ${updated.map((f) => relative(KIT, f)).join(", ")} did not reach the app within 3 s of the save`,
      });
      // Overrides are for trying values: a hot update clears them.
      await ins.call({ op: "clear" }).catch(() => {});
    }
    changes = changes.filter((c) => c.t >= Date.now());
    lastSync = Date.now();
    await settle();
    return { updated: updated.map((f) => relative(KIT, f)), ms: Date.now() - t0, watchMs, missed: pending.map((f) => relative(KIT, f)) };
  }

  return { waitApp, settle, sync };
}
