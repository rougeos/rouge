// Starts an app in one Node process (specs/13-app-framework.md, section 4).
//
//   launch({ bundle })              the production bundle
//   launch({ dev, css })            dev mode: Vite and React Fast Refresh (dev-worker.mjs)
//   launch({ bundle, thread })      thread: "interface" (the default), "worker" or "single"
//
// Where the app's JavaScript runs (docs/threads.md):
//
// - "interface", the default for a production bundle: on the interface thread. The drawing loop
//   runs on this, the main thread (macOS requires it of every window), and Node's event loop is
//   run from inside it (crates/node-host/src/here.rs), so the window never shows a state the app
//   has not produced. A busy script stalls drawing until it returns. `launch` must be called
//   before any await on real I/O, because Node's loop must not be running already.
// - "worker": the drawing loop on the main thread, the app in a worker thread with its own event
//   loop; drawing goes on while a script is busy, and waits for the app where it must (rows).
//   The default in dev mode for now (Vite runs in the worker). KIT_THREAD=worker asks for it.
// - "single" (Linux, the native module built against the patched renderer,
//   patches/rune/README.md): the drawing loop on a thread of the native module's own and the app
//   here, on the main thread; kept for comparison.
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
export async function launch({ bundle, dev, css, size = "1000x760", single = false, thread, backendArgs = [], devOptions = {} }) {
  // KIT_THREAD is a preference for production bundles; dev mode runs in a worker for now.
  thread ??= single ? "single" : dev ? "worker" : process.env.KIT_THREAD || "interface";
  const [w, h] = size.split("x").map(Number);
  const launchedAt = Date.now();
  process.env.KIT_LAUNCHED_AT = String(launchedAt);
  defaultFonts();
  const addon = addonPath();
  process.env.KIT_ADDON = addon; // the worker finds it here
  const host = createRequire(import.meta.url)(addon);
  const title = process.env.KIT_TITLE ?? "kit";

  if (thread === "interface") {
    if (dev) throw new Error("dev mode runs the app in a worker for now (docs/threads.md)");
    globalThis.__kitHost = host; // the platform module reuses it
    const url = pathToFileURL(resolve(bundle)).href;
    const trace = process.env.KIT_HERE_TRACE ? (m) => process.stderr.write(`kit-here: ${m}\n`) : () => {};
    const start = () => {
      trace("importing the app");
      import(url).then(() => trace("app loaded"), (e) => {
        process.stderr.write(`app failed to load: ${e?.stack ?? e}\n`);
        host.quit();
      });
    };
    // Started from a tick, not from here: this code may be running inside a promise reaction
    // (an awaited import), and promise reactions cannot run while one is running, so the app's
    // would never run. Ticks run outside them, and before Node's event loop has started.
    await new Promise(() => process.nextTick(() => {
      if (performance.nodeTiming.loopStart !== -1) {
        throw new Error("the interface-thread model starts before Node's event loop has (await no I/O before launch)");
      }
      host.runHere(title, w, h, backendArgs, start, process._tickCallback);
      process.exit(0);
    }));
  }

  if (thread === "single") {
    if (dev) throw new Error("the single-context variant runs a production bundle only");
    if (process.platform !== "linux") throw new Error("the single-context variant is Linux only");
    globalThis.__kitHost = host; // the platform module reuses it
    host.runOnThread(title, w, h, backendArgs);
    await import(pathToFileURL(resolve(bundle)).href);
    return;
  }

  if (thread !== "worker") throw new Error(`unknown thread model: ${thread}`);
  const workerFile = dev ? resolve(here, "dev-worker.mjs") : resolve(bundle);
  const worker = new Worker(workerFile, {
    workerData: { ...devOptions, entry: dev ? resolve(dev) : null, css: css ? resolve(css) : null, launchedAt },
    env: { ...process.env },
  });
  worker.on("error", (e) => { process.stderr.write(`worker error: ${e?.stack ?? e}\n`); });
  host.run(title, w, h, backendArgs); // blocks until the window closes
  process.exit(0);
}
