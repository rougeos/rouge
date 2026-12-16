// Starts an app in one Node process (specs/13-app-framework.md, section 4).
//
//   launch({ bundle })              the production bundle
//   launch({ dev, css })            dev mode: Vite and React Fast Refresh (dev-worker.mjs)
//   launch({ bundle, single: true }) Linux only: one JavaScript context (see below)
//
// The usual model: the drawing loop runs on this, the main thread (macOS requires it of every
// window), and blocks until the window closes; the app's JavaScript runs in a worker thread
// with its own event loop, so a busy script never stalls a frame. The cost is a second
// JavaScript context that only waits.
//
// The single-context variant (Linux, and the native module built against the patched renderer,
// patches/rune/README.md): the drawing loop runs on a thread of the native module's own and the
// app runs here, on the main thread, with no worker.
//
// Environment: KIT_TITLE sets the window title; KIT_INSPECT serves the inspect interface;
// other variables pass through to the backend.
import { Worker } from "node:worker_threads";
import { existsSync } from "node:fs";
import { createRequire } from "node:module";
import { resolve, dirname } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { addonPath } from "./addon.mjs";

const here = dirname(fileURLToPath(import.meta.url));

// The design language's fonts (kit/fonts/fetch.sh), used when they have been fetched and the
// environment names no others (KIT_FONT_INTERFACE, KIT_FONT_CODE; kit_core::backend::Fonts).
function defaultFonts() {
  const dir = resolve(here, "../../../fonts/files");
  const pick = (k, files) => {
    if (process.env[k] !== undefined) return;
    const found = files.map((f) => resolve(dir, f)).filter((p) => existsSync(p));
    if (found.length) process.env[k] = found.join(":");
  };
  pick("KIT_FONT_INTERFACE", ["InterVariable.ttf", "InterVariable-Italic.ttf"]);
  pick("KIT_FONT_CODE", ["FiraCode-VF.ttf"]);
}

/** `devOptions` pass through to dev mode (dev-worker.mjs: refreshDirs, bubble, plugins, watch). */
export async function launch({ bundle, dev, css, size = "1000x760", single = false, backendArgs = [], devOptions = {} }) {
  const [w, h] = size.split("x").map(Number);
  const launchedAt = Date.now();
  process.env.KIT_LAUNCHED_AT = String(launchedAt);
  defaultFonts();
  const addon = addonPath();
  process.env.KIT_ADDON = addon; // the worker finds it here
  const host = createRequire(import.meta.url)(addon);
  const title = process.env.KIT_TITLE ?? "kit";

  if (single) {
    if (dev) throw new Error("the single-context variant runs a production bundle only");
    if (process.platform !== "linux") throw new Error("the single-context variant is Linux only");
    globalThis.__kitHost = host; // the platform module reuses it
    host.runOnThread(title, w, h, backendArgs);
    await import(pathToFileURL(resolve(bundle)).href);
    return;
  }

  const workerFile = dev ? resolve(here, "dev-worker.mjs") : resolve(bundle);
  const worker = new Worker(workerFile, {
    workerData: { ...devOptions, entry: dev ? resolve(dev) : null, css: css ? resolve(css) : null, launchedAt },
    env: { ...process.env },
  });
  worker.on("error", (e) => { process.stderr.write(`worker error: ${e?.stack ?? e}\n`); });
  host.run(title, w, h, backendArgs); // blocks until the window closes
  process.exit(0);
}
