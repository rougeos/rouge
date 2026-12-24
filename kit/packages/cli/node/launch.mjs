// Starts an app in one Node process (specs/13-app-framework.md, section 4).
//
//   launch({ bundle })              the production bundle
//   launch({ dev, css })            dev mode: Vite and React Fast Refresh (dev-worker.mjs)
//   launch({ bundle, thread })      thread: "worker" (the default), "interface" or "single"
//   launch({ ..., size, titleBar }) the window's first size ("WIDTHxHEIGHT") and its title bar
//                                   ("shown" or "hidden": without it, the app drawing its own bar,
//                                   docs/protocol.md, "The window's title bar"), over the app's
//                                   own kit.size and kit.titleBar (declaration.mjs, windowOf)
//   launch({ ..., windowless })     an app that runs without a window (kit.runsWithoutWindow)
//                                   started with none (KIT_WINDOWLESS; docs/app-structure.md, "An
//                                   app that runs without a window")
//   launch({ ..., fromBus })        started by the session's bus for a call it holds (its unit's
//                                   start, `--from-bus`): that call is the launch, and one refused
//                                   ends the start with 0 before any of the app's code runs (T558)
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
// A start that cannot load its app ends with one line naming the file and a failing exit code
// (start-failure.mjs, T384): a bundle or entry that cannot be read before any window opens (an
// Error thrown from here, which cli.mjs prints), one that throws while loading once the window
// is open, from whichever thread loaded it.
//
// Environment: KIT_TITLE sets the window title; KIT_TITLE_BAR, `shown` or `hidden`, the title bar
// when neither the `titleBar` option nor kit.titleBar says (it is then set from them, for the
// native module); KIT_INSPECT serves the inspect interface;
// other variables pass through to the backend.
import { closeSync, existsSync, fstatSync, writeSync } from "node:fs";
import { Worker } from "node:worker_threads";
import { createRequire } from "node:module";
import { homedir } from "node:os";
import { resolve, dirname } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { addonPath } from "@rouge-kit/react/addon";
import { FONT_FILES, fontsOf, warnMissingFonts } from "./fonts.mjs";
import { readDeclaration, applyDeclaration, windowOf } from "./declaration.mjs";
import { giveDevFolders } from "./dev-folders.mjs";
import { bundleProblem } from "./interface-line.mjs";
import { failStart, unreadable } from "./start-failure.mjs";

const here = dirname(fileURLToPath(import.meta.url));

// A built app's worker, given to Node as text (`eval`), not as a file: on the image the launcher
// is one bundled file (os/elements/kit/launcher.bst) with no file of this folder beside it, so a
// worker file named from here would not exist there. It imports the app's bundle, which then runs
// in the worker as it would as the worker's own file (the same workerData, argv and environment);
// a bundle that fails while loading ends the start with the line and the status failStart gives
// (start-failure.mjs). So does a thread that ends once the bundle has loaded and before the app draws:
// what the app awaits first failed, or it gave up (`process.exit`). Nothing else would hear of it: the
// renderer reports the thread's end only from the first `render` on (`__kitReportsAppErrors`,
// packages/react/src/reconciler.ts), and this process would stay with no window (T306). Text that
// esbuild leaves alone: `require` here is the worker's own.
const APP_WORKER = `
const { workerData } = require("node:worker_threads");
const { writeSync } = require("node:fs");
const { pathToFileURL } = require("node:url");
const host = () => require(process.env.KIT_ADDON);
const end = (why, code) => {
  host().appLoaded?.(false);
  try {
    writeSync(2, "kit-react start: the app's bundle " + workerData.bundle + " " + why + "\\n");
  } finally {
    host().exitNow(code);
  }
};
let failure = "";
process.on("uncaughtExceptionMonitor", (e) => { failure = ": " + (e?.stack ?? e); });
process.on("exit", (code) => {
  if (!globalThis.__kitReportsAppErrors) end("ended before it drew anything, with status " + code + failure, code);
});
import(pathToFileURL(workerData.bundle).href).then(() => host().appLoaded?.(true), (e) => end("failed to load: " + (e?.stack ?? e), 1));
`;

// The design language's fonts (committed in kit/fonts/files), used when they are there and the
// environment names no others (KIT_FONT_INTERFACE, KIT_FONT_CODE, KIT_FONT_SCRIPTS;
// kit_core::backend::Fonts).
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

/** The largest descriptor number taken from the environment: Linux's default ceiling
 *  (fs.nr_open), well inside the native call's 32 bits. */
const MOST_DESCRIPTOR = 1048576;

/**
 * What a piece of the shell holds (docs/shell-surfaces.md, "What a piece hands its children";
 * T431): its display connection (WAYLAND_SOCKET) and, for a piece that declares
 * `readsShellFeed`, the compositor's feed (ROUGE_SHELL_FEED), both inherited descriptors named in
 * the environment. Called first, right after the native module is loaded, before anything that
 * could start a program. Nothing fails open:
 *
 * - a number is taken only if it is a whole number from 3 to MOST_DESCRIPTOR and names an open
 *   socket (fstat). What is not is left alone, not closed, with a line: closing a number that
 *   is not ours could close the runtime's own;
 * - each is marked close-on-exec by the native module (Node marks inherited descriptors so at
 *   its own start today, seen on Linux; this does not rely on it). One that cannot be is closed:
 *   the display then ends the start with its line, since a piece cannot run without it;
 * - a native module too old to mark them ends the start with one line naming it, while either
 *   variable is set;
 * - the feed's variable is removed from the process's environment, and a feed handed to an app
 *   that does not declare it is closed (the compositor keeps a line waiting for every open end);
 * - for an app that draws nothing (`hasSurfaces: false`, the painter) the renderer never
 *   connects, so the display's variable is removed here too and its number kept for the
 *   painter's own connection (platform.ts, takeShellDisplay); elsewhere it stays in the main
 *   thread's environment for the renderer, whose connection removes it.
 *
 * Neither variable goes into the worker's copy of the environment (`workerEnv`). Returns the
 * numbers kept: the feed's for an app that reads it, the display's for an app that draws nothing.
 */
function takeShellDescriptors(host, decl, addon) {
  const stop = (message) => {
    writeSync(2, `kit-react start: ${message}\n`);
    if (host.exitNow) host.exitNow(1);
    process.exit(1);
  };
  const isSet = (k) => process.env[k] !== undefined;
  if (!isSet("WAYLAND_SOCKET") && !isSet("ROUGE_SHELL_FEED")) return {};
  if (typeof host.closeOnExec !== "function") {
    stop(`the native module ${addon} cannot protect the shell's descriptors (it has no closeOnExec): it is older than this launcher; build it again`);
  }
  /** The number `value` names, if it is one of ours to take; else undefined, said. */
  const taken = (name, value) => {
    if (value === undefined) return undefined;
    const fd = /^\d{1,7}$/.test(value) ? Number(value) : NaN;
    if (!(fd >= 3 && fd <= MOST_DESCRIPTOR)) {
      process.stderr.write(`kit: ${name}=${value.slice(0, 32)} is not a descriptor from 3 to ${MOST_DESCRIPTOR}: left alone\n`);
      return undefined;
    }
    let isSocket;
    try {
      isSocket = fstatSync(fd).isSocket();
    } catch {
      process.stderr.write(`kit: ${name}=${fd} is not an open descriptor: left alone\n`);
      return undefined;
    }
    if (!isSocket) {
      process.stderr.write(`kit: ${name}=${fd} is not a socket: left alone\n`);
      return undefined;
    }
    if (!host.closeOnExec(fd)) {
      closeSync(fd);
      if (name === "WAYLAND_SOCKET") stop(`the display connection the shell handed (WAYLAND_SOCKET=${fd}) could not be made close-on-exec: closed`);
      process.stderr.write(`kit: ${name}=${fd} could not be made close-on-exec: closed\n`);
      return undefined;
    }
    return fd;
  };
  const display = taken("WAYLAND_SOCKET", process.env.WAYLAND_SOCKET);
  let feed = taken("ROUGE_SHELL_FEED", process.env.ROUGE_SHELL_FEED);
  delete process.env.ROUGE_SHELL_FEED;
  if (feed !== undefined && !decl.readsShellFeed) {
    closeSync(feed);
    process.stderr.write("kit: the compositor handed a feed to an app that does not declare kit.readsShellFeed: closed\n");
    feed = undefined;
  }
  if (decl.hasSurfaces === false) {
    delete process.env.WAYLAND_SOCKET;
    return { feed, display };
  }
  return { feed };
}

/**
 * An app that runs without a window lives long with little to do, and the C library's allocator
 * would keep a pool of memory for each of its threads (eight times the processors, at most): in
 * the workflow's container that was 78 MB of a kept process's 88 MB private, which
 * `malloc_trim` did not give back; with two pools, 36 MB, and its frames as quick (T486,
 * docs/proposals/app-lifetime.md, section 2). The allocator reads its limit as the process
 * starts, before any of this runs, so on Linux the launcher starts itself again once, in the
 * same process (`execve`), with MALLOC_ARENA_MAX=2, unless the environment already sets it (a
 * unit file may, and saves that start). `execve` takes its arguments as text: when a path of `open`
 * is not, all of them go beside the arguments (KIT_KEPT_OPEN, T663). Nothing has been started
 * by then: the command line, the imports and the bundle's read (`unreadable`, a file opened and
 * closed) are all that ran.
 *
 * A program the app starts inherits MALLOC_ARENA_MAX=2, as it inherits the KIT_ variables
 * (KIT_APP_ID, KIT_RUNS_WITHOUT_WINDOW, KIT_WINDOWLESS and the rest): an app that starts others'
 * programs clears from their environment what it does not mean to pass.
 */
function keptArenas(launchedAt, open) {
  if (process.platform !== "linux" || process.env.MALLOC_ARENA_MAX !== undefined) return;
  if (typeof process.execve !== "function") {
    process.stderr.write("kit: this Node has no process.execve: the app runs with the allocator's default pools (MALLOC_ARENA_MAX unset)\n");
    return;
  }
  const kept = open.some((path) => typeof path !== "string") ? { KIT_KEPT_OPEN: open.map((path) => Buffer.from(path).toString("hex")).join(",") } : {};
  process.execve(process.execPath, [process.execPath, ...process.execArgv, ...process.argv.slice(1)], { ...process.env, ...kept, MALLOC_ARENA_MAX: "2", KIT_KEPT_AT: String(launchedAt) });
}

/** The paths of a start made again by keptArenas, when one of them is not text; else undefined, and
 *  the arguments name them. Checked like any start's own open, whoever set the variable. */
export function takeKeptOpen() {
  const kept = process.env.KIT_KEPT_OPEN;
  delete process.env.KIT_KEPT_OPEN; // not handed to a program the app starts
  return kept?.split(",").map((path) => Buffer.from(path, "hex"));
}

/**
 * Whether this start is a second instance of its app, for tests and development only
 * (--new-instance, or KIT_NEW_INSTANCE): it owns no name and serves nothing, and two instances
 * share the app's database (D501). Refused for an app that runs without a window, unless it is a
 * development start (dev mode, a `.Devel` id) or the test harness says so (KIT_NEW_INSTANCE=test):
 * such an app's one process is what keeps its state.
 */
function newInstanceAllowed(decl, { dev, newInstance }) {
  const env = process.env.KIT_NEW_INSTANCE;
  delete process.env.KIT_NEW_INSTANCE; // not handed to a program the app starts
  if (env !== undefined && env !== "1" && env !== "test") throw new Error(`KIT_NEW_INSTANCE is 1 or test, not ${JSON.stringify(env)}`);
  if (!newInstance && env === undefined) return false;
  if (decl.runsWithoutWindow && !dev && env !== "test") {
    throw new Error("--new-instance is refused for an app that runs without a window (kit.runsWithoutWindow): its one process keeps its state; use dev mode, or the test harness");
  }
  return true;
}

/**
 * Before any of the app's code runs (docs/app-structure.md, "Launches"; Linux): an app with an id
 * and a window is its id's one process. If it runs already, this start hands it its launch (show
 * the app, or open `open`) and ends with 0; if the name is held by a process that is not the
 * app's, or that does not answer, it says so and ends with 1, having sent nothing. A piece of the
 * desktop, an app without an id, a second instance for tests and macOS (not yet) own nothing.
 */
function claimInstance(host, decl, { open, windowless, isNewInstance, fromBus }) {
  if (decl.actions) process.env.KIT_ACTIONS = decl.actions.map((a) => (a.input === "text" ? `${a.name}:text` : a.name)).join(",");
  else delete process.env.KIT_ACTIONS;
  const isSingle = process.platform === "linux" && !!process.env.KIT_APP_ID && decl.hasWindow !== false && !isNewInstance;
  if (typeof host.claimInstance !== "function") {
    if (isSingle || open.length > 0) process.stderr.write("kit: the native module has no claimInstance: it is older than this launcher; this start owns nothing\n");
    return;
  }
  let claim;
  try {
    claim = host.claimInstance(process.env.KIT_APP_ID, open.map((path) => Buffer.from(path)), windowless, isSingle, fromBus);
  } catch (e) {
    process.stderr.write(`kit-react start: ${e.message}\n`);
    process.exit(1);
  }
  // Forwarded: the running app has the launch. Answered: started by the bus for a call that was
  // refused, and answered; nothing was shown and none of the app's code ran (T558). Yielded: the
  // app's own unit found its name held by another process, said in one line; ends with 0 so that
  // the service manager does not start it again until its limit (T579).
  if (claim === "forwarded" || claim === "answered" || claim === "yielded") process.exit(0);
  // The native module has read the activation token this start came with, for the app's first
  // window (launches.rs, T511): gone from here on, so that no program the app starts is handed it.
  delete process.env.XDG_ACTIVATION_TOKEN;
}

/** The environment the app's worker starts with: the process's, without the variables that name
 *  the shell's descriptors, so that a child the app starts names none of them. */
function workerEnv() {
  return Object.fromEntries(Object.entries(process.env).filter(([k]) => k !== "WAYLAND_SOCKET" && k !== "ROUGE_SHELL_FEED" && k !== TEST_SHOWS));
}

/** Our checks' variable for a window shown before its content (docs/environment.md): read by the
 *  native module as it makes the window, then taken from this process's environment, so that
 *  neither the app's code nor a program it starts (another app's launch among them) has it. */
const TEST_SHOWS = "KIT_TEST_SHOW_BEFORE_CONTENT";

/** `devOptions` pass through to dev mode (dev-worker.mjs: refreshDirs, bubble, plugins, watch). */
export async function launch({ bundle, dev, css, size, single = false, thread, titleBar, windowless = false, fromBus = false, open = [], newInstance = false, backendArgs = [], devOptions = {} }) {
  // KIT_THREAD chooses for production bundles; dev mode runs in a worker.
  thread ??= single ? "single" : dev ? "worker" : process.env.KIT_THREAD || "worker";
  const file = resolve(dev ?? bundle);
  const why = unreadable(file);
  if (why) throw new Error(`cannot read the app's ${dev ? "entry" : "bundle"} ${file}: ${why}`);
  // Before the app's name is taken, a window, and any of its code (docs/interface-number.md).
  const mismatch = dev ? undefined : bundleProblem(file);
  if (mismatch) throw new Error(`cannot start the app's bundle ${file}: ${mismatch}`);
  // The start's time survives the one new start below (keptArenas).
  const launchedAt = Number(process.env.KIT_KEPT_AT) || Date.now();
  delete process.env.KIT_KEPT_AT;
  process.env.KIT_LAUNCHED_AT = String(launchedAt);
  // First: what the shell handed this process, before anything that could start a program. Only
  // a file is read before it (the declaration, for readsShellFeed and hasSurfaces) and the native
  // module loaded, which starts nothing.
  const decl = readDeclaration();
  // The first size and the title bar: a flag, then the declaration (kit.size, kit.titleBar).
  const win = windowOf(decl, { size, titleBar }, process.env.KIT_TITLE_BAR);
  const [w, h] = win.size;
  // A size asked of this start wins over the one the app gives its window's content
  // (`<Window initialContentSize>`, packages/react/src/reconciler.ts).
  if (size !== undefined) process.env.KIT_SIZE_ASKED = "1";
  else delete process.env.KIT_SIZE_ASKED;
  if (decl.runsWithoutWindow) {
    // The interface thread runs Node's loop through the window's state, which such an app gives
    // up while it has no window (docs/threads.md).
    if (thread !== "worker") throw new Error(`an app that runs without a window (kit.runsWithoutWindow) runs its JavaScript in a worker, not on the ${thread} thread`);
    // Not in dev mode: a .Devel app's memory is not what the pools are for, and a second start
    // under a watcher or a debugger would lose them.
    if (!dev) keptArenas(launchedAt, open);
  } else if (windowless) {
    throw new Error("--windowless is for an app that runs without a window (kit.runsWithoutWindow in its package.json)");
  }
  if (windowless) process.env.KIT_WINDOWLESS = "1";
  else delete process.env.KIT_WINDOWLESS;
  const isNewInstance = newInstanceAllowed(decl, { dev: !!dev, newInstance });
  const addon = addonPath();
  const host = createRequire(import.meta.url)(addon);
  const { feed: shellFeed, display: shellDisplay } = takeShellDescriptors(host, decl, addon);
  globalThis.__kitShellFeed = shellFeed; // where the app runs on this thread (platform.ts, shellFeed)
  globalThis.__kitShellDisplay = shellDisplay; // the painter's own connection (platform.ts, takeShellDisplay)
  defaultFonts();
  defaultAutocorrect();
  applyDeclaration(decl, { dev: !!dev });
  if (dev && decl.id) giveDevFolders(process.env, { id: process.env.KIT_APP_ID, home: homedir() });
  if (fromBus && (dev || isNewInstance || !decl.id)) throw new Error("--from-bus is for an installed app's own start by the session's bus: it needs an id, and no dev mode or second instance");
  claimInstance(host, decl, { open, windowless, isNewInstance, fromBus });
  process.env.KIT_ADDON = addon; // the worker finds it here
  const title = process.env.KIT_TITLE ?? "kit";
  // Read by the native module when it opens the window (kit_core::backend::TitleBar).
  if (win.titleBar !== undefined) {
    process.env.KIT_TITLE_BAR = win.titleBar;
  }

  // A piece of the desktop that draws nothing (kit.hasSurfaces false, the painter): its script
  // runs here, with no drawing loop to open a connection of its own.
  if (decl.hasSurfaces === false) {
    if (dev) throw new Error("an app that draws nothing has no dev mode; build it and start the bundle");
    globalThis.__kitHost = host; // the platform module reuses it
    try {
      await import(pathToFileURL(file).href);
    } catch (e) {
      failStart(host, "start", `the app's bundle ${file} failed to load`, e);
    }
    return;
  }

  if (thread === "interface") {
    if (dev) throw new Error("dev mode runs the app in a worker for now (docs/threads.md)");
    globalThis.__kitHost = host; // the platform module reuses it
    const url = pathToFileURL(file).href;
    const trace = process.env.KIT_HERE_TRACE ? (m) => process.stderr.write(`kit-here: ${m}\n`) : () => {};
    const start = () => {
      delete process.env[TEST_SHOWS]; // read as the window was made (runHere), before this
      trace("importing the app");
      import(url).then(() => { trace("app loaded"); host.appLoaded?.(true); }, (e) => failStart(host, "start", `the app's bundle ${file} failed to load`, e));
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
    delete process.env[TEST_SHOWS]; // read as the call made the window's settings
    try {
      await import(pathToFileURL(file).href);
      host.appLoaded?.(true);
    } catch (e) {
      failStart(host, "start", `the app's bundle ${file} failed to load`, e);
    }
    return;
  }

  if (thread !== "worker") throw new Error(`unknown thread model: ${thread}`);
  // dev-worker.mjs is named by path: dev mode is not on the image.
  const worker = new Worker(dev ? resolve(here, "dev-worker.mjs") : APP_WORKER, {
    eval: !dev,
    workerData: { ...devOptions, entry: dev ? file : null, bundle: dev ? null : file, css: css ? resolve(css) : null, launchedAt, shellFeed },
    env: workerEnv(),
    // The command line's arguments, as the app sees them on the interface thread: an app reads its
    // own by name (`--wallpaper PATH`), before `--` (the backend's).
    argv: process.argv.slice(2),
  });
  worker.on("error", (e) => { process.stderr.write(`worker error: ${e?.stack ?? e}\n`); });
  host.run(title, w, h, backendArgs); // blocks until the window closes
  process.exit(0);
}
