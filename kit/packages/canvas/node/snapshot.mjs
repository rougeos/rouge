// kit-canvas snapshot: every entry (or those matching --only) rendered to PNG files in light and
// dark at its preferred size, with no window on screen, through the framework's inspect
// interface only (docs/backend.md). Writes index.json and index.html (a contact sheet) to --out.
//
// How: the canvas app is bundled in snapshot mode with the entry files found under the folders,
// started in a headless Wayland session of its own (sway with an output sized for the largest
// stage, never on screen; any session already running is left alone), and driven entry by entry: read `snap-info`, wait until the
// entry is idle, take a picture of `canvas-frame`, switch the appearance, take another, press
// `snap-next`. On macOS the renderer's own offscreen host replaces sway (no window either).
import { build } from "esbuild";
import { interfaceLine } from "@rouge-kit/cli/interface-line";
import { codeMessages, compileCatalogs, languagesOf, packagesOf, writeCatalogs } from "@rouge-kit/cli/catalogs";
import { spawn, execFileSync } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync, readdirSync } from "node:fs";
import { createConnection } from "node:net";
import { tmpdir } from "node:os";
import { dirname, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { styleCompilerEsbuild } from "@rouge-kit/style/plugins";
import { entriesModule } from "./discover.mjs";
import { hasCatalog, localeEnv } from "./options.mjs";
import { inspectFault, removeSocketFolder, socketFolder, WORK_SOCKET } from "./socket-folder.mjs";
import { describeFonts, fontsProblem } from "@rouge-kit/cli/fonts";
import { watchOver } from "./reaper.mjs";

const here = dirname(fileURLToPath(import.meta.url));
const KIT = resolve(here, "../../..");
const APP = join(KIT, "apps/canvas");
const VIRTUAL = "virtual:canvas-entries";

/** The largest stage size plus the info row: the snapshot window's size in points. */
const WINDOW = [1940, 1100];

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const log = (s) => process.stderr.write(`[snapshot] ${s}\n`);

// ------------------------------------------------------------------ the bundle

export async function bundleCanvas(folders, outfile) {
  const t0 = performance.now();
  const r = await build({
    entryPoints: [join(APP, "src/main.tsx")],
    outfile,
    bundle: true,
    platform: "node",
    format: "esm",
    target: "es2023",
    jsx: "automatic",
    jsxImportSource: "@rouge-kit/react",
    define: { "process.env.NODE_ENV": '"production"' },
    external: ["bun:sqlite", "bun:jsc", "node:*"],
    banner: { js: interfaceLine() + "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
    // The workspace's packages, at the repository's root (beside kit/), for entries outside it.
    nodePaths: [join(dirname(KIT), "node_modules")],
    plugins: [
      {
        name: "canvas-entries",
        setup(b) {
          b.onResolve({ filter: /^virtual:canvas-entries$/ }, () => ({ path: VIRTUAL, namespace: "canvas" }));
          b.onLoad({ filter: /.*/, namespace: "canvas" }, () => ({ contents: entriesModule(folders, { hot: false }), loader: "js", resolveDir: KIT }));
        },
      },
      rawText(),
      styleCompilerEsbuild({ css: join(APP, "src/app.css") }),
    ],
    logLevel: "error",
    metafile: true,
  });
  // The translations of the packages shown, as an app's build writes them (KIT_LANG picks one).
  const inputs = Object.keys(r.metafile.inputs).filter((path) => !path.includes(":")).map((path) => resolve(path));
  const packages = packagesOf(inputs);
  const catalogs = compileCatalogs({ app: APP, packages });
  writeCatalogs(outfile, catalogs);
  return { ms: Math.round(performance.now() - t0), warnings: r.warnings.length, shown: packagesOf(entryInputs(r.metafile.inputs)), languages: Object.keys(catalogs) };
}

/** The files the entries are made of: what they import, and what that imports. The canvas's own
 *  window is in the bundle too, and draws nothing of a picture. */
function entryInputs(inputs) {
  const reached = new Set([`canvas:${VIRTUAL}`]);
  for (const path of reached) {
    for (const { path: next } of inputs[path]?.imports ?? []) reached.add(next);
  }
  return [...reached].filter((path) => !path.includes(":")).map((path) => resolve(path));
}

/** `import text from "./file?raw"`: the file's text as a string, as Vite gives it in dev mode
 *  (the code examples show their own source this way, apps/canvas/examples). */
export function rawText() {
  return {
    name: "raw-text",
    setup(b) {
      b.onResolve({ filter: /\?raw$/ }, (a) => ({ path: resolve(a.resolveDir, a.path.slice(0, -4)), namespace: "raw-text" }));
      b.onLoad({ filter: /.*/, namespace: "raw-text" }, (a) => ({ contents: readFileSync(a.path, "utf8"), loader: "text" }));
    },
  };
}

// ------------------------------------------------------------------ the session

export function startSession(dir, sockets, scale) {
  // macOS: no compositor; the renderer draws offscreen on the GPU (its headless host, below).
  if (process.platform === "darwin") return { ready: async () => ({}), stop: () => {} };
  const xdg = join(sockets, "xdg");
  mkdirSync(xdg, { recursive: true, mode: 0o700 });
  const [w, h] = WINDOW.map((v) => Math.ceil(v * scale) + 64);
  writeFileSync(join(dir, "sway.conf"), `output HEADLESS-1 resolution ${w}x${h} scale ${scale} bg #808080 solid_color\ndefault_border none\nfocus_follows_mouse no\nfor_window [title=".*"] floating enable, move position 0 0\n`);
  const env = { ...process.env, XDG_RUNTIME_DIR: xdg, WLR_BACKENDS: "headless", WLR_LIBINPUT_NO_DEVICES: "1", WLR_RENDERER: "pixman" };
  delete env.DISPLAY;
  delete env.WAYLAND_DISPLAY;
  const sway = spawn("sway", ["-c", join(dir, "sway.conf")], { env, stdio: "ignore", detached: true });
  return {
    async ready() {
      for (let i = 0; i < 100; i++) {
        const sock = readdirSync(xdg).find((f) => /^wayland-\d+$/.test(f));
        if (sock) return { XDG_RUNTIME_DIR: xdg, WAYLAND_DISPLAY: sock };
        if (sway.exitCode !== null) break;
        await sleep(100);
      }
      throw new Error("the headless compositor (sway) did not start; is sway installed?");
    },
    group: -sway.pid,
    stop: () => { try { process.kill(-sway.pid); } catch {} },
  };
}

// ------------------------------------------------------------------ the inspect interface

export function call(path, req, timeoutMs = 30000) {
  return new Promise((resolveP, reject) => {
    const s = createConnection(path);
    let buf = "";
    const t = setTimeout(() => { s.destroy(); reject(new Error(`${req.op}: no answer in ${timeoutMs} ms`)); }, timeoutMs);
    s.on("connect", () => s.write(JSON.stringify(req) + "\n"));
    s.on("data", (d) => {
      buf += d;
      const i = buf.indexOf("\n");
      if (i < 0) return;
      clearTimeout(t);
      s.end();
      const r = JSON.parse(buf.slice(0, i));
      if ("error" in r) reject(new Error(`${req.op}: ${r.error}`));
      else resolveP(r.ok);
    });
    s.on("error", (e) => { clearTimeout(t); reject(e); });
  });
}

export function findNode(n, id) {
  if (n.id === id) return n;
  for (const c of n.children ?? []) {
    const f = findNode(c, id);
    if (f) return f;
  }
  return null;
}

export function infoIn(tree) {
  const n = findNode(tree, "snap-info");
  return n?.label ? JSON.parse(n.label) : null;
}

export const info = async (sock) => infoIn(await call(sock, { op: "tree" }));

export async function waitFor(sock, pred, ms, what) {
  const end = Date.now() + ms;
  let last = null;
  while (Date.now() < end) {
    try { last = await info(sock); } catch { last = null; }
    if (last && pred(last)) return last;
    await sleep(40);
  }
  throw new Error(`timed out waiting for ${what}${last ? ` (last: ${JSON.stringify(last).slice(0, 200)})` : ""}`);
}

/** How long an entry has to be ready, its own pictures with it. */
const READY_MS = 10000;

/** Waits for the window to settle; an entry that loops never does, so a timeout is not fatal. */
async function settle(sock, s) {
  try { await call(sock, { op: "idle", timeout: s }, (s + 5) * 1000); return true; } catch { return false; }
}

/** Pictures the entry in the window, and gives the tree and the page's word (`now`) from after it. Where
 *  pictures of the entry's own (`renderPicture`) were due at `before` or have been asked for since, they are
 *  waited for, to the time `end`, and it is pictured again. */
async function picture(sock, path, before, end) {
  for (;;) {
    const isIdle = await settle(sock, 3);
    await call(sock, { op: "snapshot", path, id: "canvas-frame" });
    const tree = await call(sock, { op: "tree" });
    const now = infoIn(tree) ?? before;
    const isWhole = !before.picturesDue && !now.picturesDue && now.picturesAsked === before.picturesAsked;
    if (isWhole || now.error || Date.now() >= end) return { isIdle, isWhole, tree, now };
    before = await waitFor(sock, (x) => !x.picturesDue || x.error, end - Date.now(), "the entry's own pictures").catch(() => now);
  }
}

// ------------------------------------------------------------------ the languages

/** For each language asked for, the packages shown whose texts are drawn in English all the same.
 *  Throws for a language that has no catalog at all. */
function checkLocales(locales, { shown, languages }) {
  const missing = locales.filter((tag) => !hasCatalog(tag, languages));
  if (missing.length) throw new Error(`--locale: no catalog for ${missing.join(", ")} in what is shown; there is ${["en", ...languages].join(", ")}`);
  const withTexts = shown.filter((dir) => codeMessages(dir).size);
  return locales.map((locale) => ({ locale, inEnglish: withTexts.filter((dir) => !hasCatalog(locale, languagesOf(dir))).map((dir) => relative(dirname(KIT), dir)) }));
}

// ------------------------------------------------------------------ the run

const slug = (s) => s.replace(/[^a-zA-Z0-9]+/g, "-").replace(/^-|-$/g, "").toLowerCase();

/** `locales`: the languages to draw in, one after the other (options.mjs), each picture named with
 *  its own; `now`: the time of the run, for what reads it (src/fake.ts `runNow`); without them the caller's environment is what the canvas reads. */
export async function snapshot({ folders, out, only, scale = 1, timeout = 20, keep = false, onePerFile = false, locales, now }) {
  // Pictures to compare and measure: only with the framework's fonts, named in the index.
  const problem = fontsProblem("kit-canvas snapshot");
  if (problem) throw new Error(problem);
  const fonts = describeFonts();
  log(fonts);
  const t0 = performance.now();
  mkdirSync(out, { recursive: true });
  const work = mkdtempSync(join(tmpdir(), "kit-canvas-snap-"));
  // Where the sockets go: the work folder, or a shorter one when its path is too long for them.
  let sockets;
  try { sockets = socketFolder(work, WORK_SOCKET); } catch (e) { rmSync(work, { recursive: true, force: true }); throw e; }
  const bundle = join(work, "canvas.mjs");
  const b = await bundleCanvas(folders, bundle);
  log(`bundled the canvas and its entries in ${b.ms} ms`);
  let languages;
  try {
    languages = locales && checkLocales(locales, b);
  } catch (e) {
    removeSocketFolder(sockets);
    if (!keep) rmSync(work, { recursive: true, force: true });
    log(`error: ${e.message}`);
    return { failed: 1, error: e.message };
  }
  for (const { locale, inEnglish } of languages ?? []) {
    if (inEnglish.length) log(`${locale}: drawn in English, for want of translations: ${inEnglish.join(", ")}`);
  }

  const session = startSession(work, sockets, scale);
  // The compositor runs in its own process group and the canvas is a separate process: neither
  // ends with this one. If this process is stopped by a signal (a time limit, Ctrl-C, a killed
  // parent) the `finally` below never runs, so stop them here too, then end with the signal's code.
  let app = null;
  let reaper = null;
  const stopAll = () => {
    try { app?.kill("SIGTERM"); } catch {}
    session.stop();
    removeSocketFolder(sockets);
    if (!keep) rmSync(work, { recursive: true, force: true });
  };
  const onSignal = (sig) => { stopAll(); process.kill(process.pid, sig); };
  const signals = ["SIGINT", "SIGTERM", "SIGHUP"];
  for (const s of signals) process.once(s, onSignal);
  let sessionEnv;
  try { sessionEnv = await session.ready(); } catch (e) { stopAll(); for (const s of signals) process.off(s, onSignal); throw e; }
  const sock = join(sockets, "inspect.sock");
  // macOS: the renderer's offscreen headless host (a backend flag), at the scale asked, on the
  // GPU; no window is shown. Linux: the headless sway above, with the software painter.
  const mac = process.platform === "darwin";
  const headless = mac ? ["--", "--realtime", "--scale", String(scale)] : [];
  const painter = process.env.RUNE_CPU_FIRST ?? (mac ? undefined : "only");
  const results = [];
  const fileErrors = [];
  const used = new Set();
  let appLog = "";
  let failure = null;
  let tStart = 0;
  /** A canvas of its own for each language: an app's language is chosen as it starts. */
  const draw = async (locale) => {
    rmSync(sock, { force: true });
    appLog = "";
    const env = { ...process.env, ...sessionEnv, KIT_INSPECT: sock, KIT_CANVAS_MODE: "snapshot", KIT_CANVAS_ONLY: only ?? "", KIT_CANVAS_ONE_PER_FILE: onePerFile ? "1" : "", KIT_CANVAS_NOW: now ?? "", KIT_TITLE: "Canvas snapshots", ...(painter ? { RUNE_CPU_FIRST: painter } : {}) };
    app = spawn(process.execPath, [join(KIT, "packages/cli/node/cli.mjs"), "start", "--bundle", bundle, "--size", `${WINDOW[0]}x${WINDOW[1]}`, ...headless], {
      env: locale ? localeEnv(locale, env) : env,
      stdio: ["ignore", "ignore", "pipe"],
    });
    reaper?.done();
    reaper = watchOver([app.pid, session.group], [work, sockets]);
    const ended = new Promise((r) => app.once("exit", r));
    app.stderr.on("data", (d) => { appLog += d; });
    for (let i = 0; i < 200 && !existsSync(sock) && !inspectFault(appLog, sock) && app.exitCode === null; i++) await sleep(50);
    const fault = inspectFault(appLog, sock);
    if (fault) throw new Error(fault);
    if (!existsSync(sock)) throw new Error("the canvas did not open its inspect socket");
    let cur = await waitFor(sock, (x) => x.loaded, timeout * 1000, "the entries to load");
    // The same files in every language: told once.
    if (!fileErrors.length) fileErrors.push(...(cur.fileErrors ?? []));
    tStart ||= performance.now();
    while (!cur.done) {
      const te = performance.now();
      const end = Date.now() + READY_MS;
      cur = await waitFor(sock, (x) => x.ready || x.error || x.done, READY_MS, `the fixture of ${cur.id}`).catch(() => cur);
      let name = `${slug(cur.group)}--${slug(cur.title)}${locale ? `.${locale}` : ""}`;
      while (used.has(name)) name += "-";
      used.add(name);
      const shots = {};
      let idle = true, isWhole = true, last = cur;
      for (const mode of ["light", "dark"]) {
        await call(sock, { op: "appearance", dark: mode === "dark" });
        const file = `${name}.${mode}.png`;
        const taken = await picture(sock, join(out, file), last, end);
        idle &&= taken.isIdle;
        isWhole &&= taken.isWhole;
        last = taken.now;
        shots[mode] = file;
        // The frame's accessibility tree with bounds, so checks can measure elements in the picture.
        if (mode === "light") {
          const frame = findNode(taken.tree, "canvas-frame");
          if (frame) writeFileSync(join(out, `${name}.tree.json`), JSON.stringify(frame));
        }
      }
      const error = last.error || cur.error || (!last.ready ? "its fixture never became ready" : isWhole ? null : `the pictures it draws itself were not all there after ${READY_MS / 1000} s`);
      results.push({ id: cur.id, title: cur.title, group: cur.group, ...(locale ? { locale } : {}), file: cur.file, size: cur.size, light: shots.light, dark: shots.dark, error, settled: idle, ms: Math.round(performance.now() - te) });
      log(`${error ? "FAIL" : "ok  "} ${cur.group} / ${cur.title}${locale ? ` [${locale}]` : ""} (${Math.round(performance.now() - te)} ms${idle ? "" : ", still moving"})${error ? `: ${error.split("\n")[0]}` : ""}`);
      const index = cur.index;
      await call(sock, { op: "act", id: "snap-next" });
      cur = await waitFor(sock, (x) => x.index !== index, 10000, "the next entry");
    }
    app.kill("SIGTERM");
    await Promise.race([ended, sleep(2000)]);
  };
  try {
    for (const locale of locales ?? [undefined]) await draw(locale);
    const perEntry = results.length ? Math.round((performance.now() - tStart) / results.length) : 0;
    const summary = {
      folders: folders.map((f) => relative(process.cwd(), f) || "."),
      scale,
      fonts,
      ...(languages ? { locales: languages } : {}),
      ...(now ? { now } : {}),
      entries: results.length,
      failed: results.filter((r) => r.error).length + fileErrors.length,
      msTotal: Math.round(performance.now() - t0),
      msPerEntry: perEntry,
      bundleMs: b.ms,
      fileErrors,
      results,
    };
    writeFileSync(join(out, "index.json"), JSON.stringify(summary, null, 2) + "\n");
    writeFileSync(join(out, "index.html"), contactSheet(summary));
    log(`${results.length} entries, ${summary.failed} failed, ${perEntry} ms per entry (light and dark), ${(summary.msTotal / 1000).toFixed(1)} s in all; ${join(out, "index.html")}`);
    for (const e of fileErrors) log(`FAIL ${e.file}: ${e.message}`);
    // A run that drew nothing is no proof of anything.
    if (!results.length && !fileErrors.length) {
      log(`FAIL no entry was drawn: none in ${summary.folders.join(", ")}${only ? ` matches ${only}` : ""}`);
      return { ...summary, failed: 1 };
    }
    return summary;
  } catch (e) {
    failure = e;
    log(`error: ${e.message}`);
    log(`the canvas's output:\n${appLog.split("\n").slice(-30).join("\n")}`);
    return { failed: 1, error: e.message };
  } finally {
    for (const s of signals) process.off(s, onSignal);
    app?.kill("SIGTERM");
    await sleep(200);
    reaper?.done();
    session.stop();
    removeSocketFolder(sockets);
    if (!keep) rmSync(work, { recursive: true, force: true });
    else log(`kept ${work}`);
    if (failure && keep) writeFileSync(join(work, "canvas.log"), appLog);
  }
}

const esc = (s) => String(s).replace(/[&<>"]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" })[c]);

function contactSheet(s) {
  let html = `<!DOCTYPE html><html><head><meta charset="utf-8"><title>Canvas snapshots</title><style>
body{font:13px/18px system-ui,sans-serif;margin:24px;background:#f5f5f5;color:#1a1a1a}
h1{font-size:16px;margin:0 0 4px}h2{font-size:13px;color:#6b6b6b;margin:28px 0 8px;font-weight:500}
.e{background:#fff;border:1px solid #e5e5e5;border-radius:10px;padding:12px;margin:0 0 12px}
.t{font-weight:500}.m{color:#8a8a8a}.err{color:#c53a3a;white-space:pre-wrap;font:12px/18px ui-monospace,monospace}
.p{display:flex;gap:12px;margin-top:8px;flex-wrap:wrap}.p img{max-width:48%;height:auto;border:1px solid #e5e5e5;border-radius:6px}
</style></head><body><h1>Canvas snapshots</h1><div class="m">${s.entries} entries, ${s.failed} failed, ${s.msPerEntry} ms per entry, scale ${s.scale}</div><div class="m">${esc(s.fonts ?? "")}</div>`;
  for (const e of s.fileErrors) html += `<div class="e"><div class="t">${esc(e.file)}</div><div class="err">${esc(e.message)}</div></div>`;
  let group = null;
  for (const r of s.results) {
    if (r.group !== group) { group = r.group; html += `<h2>${esc(group)}</h2>`; }
    html += `<div class="e"><span class="t">${esc(r.title)}</span> <span class="m">${r.locale ? `${esc(r.locale)} · ` : ""}${esc(r.file)} · ${r.size.join("×")}</span>`;
    if (r.error) html += `<div class="err">${esc(r.error)}</div>`;
    html += `<div class="p"><img src="${esc(r.light)}" alt="light"><img src="${esc(r.dark)}" alt="dark"></div></div>`;
  }
  return html + "</body></html>\n";
}
