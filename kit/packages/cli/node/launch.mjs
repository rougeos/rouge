// Starts an app in one Node process (specs/13-app-framework.md, section 4).
//
//   launch({ bundle })              the production bundle
//   launch({ dev, css })            dev mode: Vite and React Fast Refresh (dev-worker.mjs)
//   launch({ bundle, thread })      thread: "worker" (the default), "interface" or "single"
//   launch({ ..., titleBar })       titleBar: "shown" (the default) or "hidden": the window without
//                                   its title bar, the app drawing its own bar (docs/protocol.md,
//                                   "The window's title bar"; KIT_TITLE_BAR says the same)
//
// Where the app's JavaScript runs (docs/threads.md):
//
// - "worker", the default (D76): the drawing loop on the main thread, the app in a worker thread
//   with its own event loop; drawing goes on while a script is busy (scrolling included), and
//   waits for the app where it must (rows). Each React commit reaches the interface in one pass.
// - "interface", an option (KIT_THREAD=interface, `kit-react start --interface`): on the
//   interface thread. The drawing loop runs on this, the main thread, and Node's event loop is
//   run from inside it (crates/node-host/src/here.rs), so a busy script stalls drawing until it
//   returns. Works on Linux; on macOS it does not draw a real window's first frame
//   (docs/threads.md). `launch` must be called before any await on real I/O. Production bundles
//   only.
// - "single" (Linux, the native module built against the patched renderer,
//   patches/rune/README.md): the drawing loop on a thread of the native module's own and the app
//   here, on the main thread; kept for comparison.
//
// The app's declaration, the `kit` section of the package.json in the current folder
// (declaration.mjs), gives its id, its name and whether it has a window.
//
// Environment: KIT_TITLE sets the window title; KIT_TITLE_BAR, `shown` or `hidden`, the title bar
// (the `titleBar` option sets it); KIT_INSPECT serves the inspect interface;
// other variables pass through to the backend.
import { existsSync } from "node:fs";
import { Worker } from "node:worker_threads";
import { createRequire } from "node:module";
import { resolve, dirname } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { addonPath } from "@rouge-kit/react/addon";
import { FONT_FILES, fontsOf, warnMissingFonts } from "./fonts.mjs";
import { readDeclaration, applyDeclaration } from "./declaration.mjs";

const here = dirname(fileURLToPath(import.meta.url));

// The design language's fonts (committed in kit/fonts/files), used when they are there and the
// environment names no others (KIT_FONT_INTERFACE, KIT_FONT_CODE; kit_core::backend::Fonts).
// Missing ones are named in one line; the app still opens, with the renderer's default font.
function defaultFonts() {
  warnMissingFonts();
  for (const k of Object.keys(FONT_FILES)) {
    if (process.env[k] !== undefined) continue;
    const found = fontsOf(k);
    if (found.length) process.env[k] = found.join(":");
  }
}

// The autocorrect word lists (D216, T343), from the checkout when the environment names none
// (KIT_AUTOCORRECT_DIR; an installed system has them under /usr/share/rouge-kit/autocorrect,
// which the backend reads after this; crates/autocorrect/README.md).
function defaultAutocorrect() {
  const dir = resolve(here, "../../../crates/autocorrect/data");
  if (process.env.KIT_AUTOCORRECT_DIR === undefined && existsSync(dir)) process.env.KIT_AUTOCORRECT_DIR = dir;
}

/** `devOptions` pass through to dev mode (dev-worker.mjs: refreshDirs, bubble, plugins, watch). */
export async function launch({ bundle, dev, css, size = "1000x760", single = false, thread, titleBar, backendArgs = [], devOptions = {} }) {
  // KIT_THREAD chooses for production bundles; dev mode runs in a worker.
  thread ??= single ? "single" : dev ? "worker" : process.env.KIT_THREAD || "worker";
  const [w, h] = size.split("x").map(Number);
  const launchedAt = Date.now();
  process.env.KIT_LAUNCHED_AT = String(launchedAt);
  defaultFonts();
  defaultAutocorrect();
  applyDeclaration(readDeclaration(), { dev: !!dev });
  const addon = addonPath();
  process.env.KIT_ADDON = addon; // the worker finds it here
  const host = createRequire(import.meta.url)(addon);
  const title = process.env.KIT_TITLE ?? "kit";
  // Read by the native module when it opens the window (kit_core::backend::TitleBar).
  if (titleBar !== undefined) {
    if (titleBar !== "shown" && titleBar !== "hidden") throw new Error(`titleBar: expected "shown" or "hidden", got ${titleBar}`);
    process.env.KIT_TITLE_BAR = titleBar;
  }

  // A piece of the desktop that draws nothing (kit.hasSurfaces false, the painter): its script
  // runs here, with no drawing loop to open a connection of its own.
  if (readDeclaration().hasSurfaces === false) {
    if (dev) throw new Error("an app that draws nothing has no dev mode; build it and start the bundle");
    globalThis.__kitHost = host; // the platform module reuses it
    await import(pathToFileURL(resolve(bundle)).href);
    return;
  }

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
    // The command line's arguments, as the app sees them on the interface thread: an app reads its
    // own by name (`--wallpaper PATH`), before `--` (the backend's).
    argv: process.argv.slice(2),
  });
  worker.on("error", (e) => { process.stderr.write(`worker error: ${e?.stack ?? e}\n`); });
  host.run(title, w, h, backendArgs); // blocks until the window closes
  process.exit(0);
}
