// kit-canvas film: a movement as pictures at exact times, with no window on screen (T2924;
// docs/pictures.md, "A movement"). A canvas entry, or an app's bundle, is started on the renderer's
// off-screen host, on a Mac and on Linux alike; the window's animation clock is then moved by the tool alone (inspect's
// `clock`), so every frame is exactly at its time however slow the machine, and two runs of the
// same film are the same pictures. The app's own timers go by real time.
import { spawn } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { describeFonts, fontsProblem } from "@rouge-kit/cli/fonts";
import { readPng, writePng } from "@rouge-kit/inspect/png";
import { localeEnv } from "./options.mjs";
import { watchOver } from "./reaper.mjs";
import { bundleCanvas, call, findNode, waitFor } from "./snapshot.mjs";
import { inspectFault, removeSocketFolder, socketFolder, WORK_SOCKET } from "./socket-folder.mjs";
import { strip } from "./strip.mjs";

const KIT = resolve(dirname(fileURLToPath(import.meta.url)), "../../..");

/** The window of an entry's film: as a snapshot's, for the largest stage. */
const WINDOW = [1940, 1100];
/** The clock moves as a display of 60 frames a second would move it, whatever the frames asked. */
const STEP_MS = 1000 / 60;

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const log = (s) => process.stderr.write(`[film] ${s}\n`);

/** `times`: the frames' times in ms (film-options.mjs); `trigger`: the input at time 0; `measure`:
 *  test ids whose rectangles are written for each frame. */
export async function film({ folders, only, bundle, out, times, scale = 2, size, appearance = "light", locale, now, reducedMotion = false, trigger, measure = [], cols, keep = false, timeout = 20 }) {
  const problem = fontsProblem("kit-canvas film");
  if (problem) throw new Error(problem);
  const t0 = performance.now();
  mkdirSync(out, { recursive: true });
  const work = mkdtempSync(join(tmpdir(), "kit-film-"));
  let sockets, app, reaper;
  let appLog = "";
  // Stopped by a signal, or left by the program that started this one: end what was started.
  const stop = () => {
    try { app?.kill("SIGKILL"); } catch {}
    reaper?.done();
    if (sockets) removeSocketFolder(sockets);
    if (!keep) rmSync(work, { recursive: true, force: true });
  };
  const onSignal = (sig) => { stop(); process.kill(process.pid, sig); };
  const signals = ["SIGINT", "SIGTERM", "SIGHUP"];
  for (const s of signals) process.once(s, onSignal);
  const parent = process.ppid;
  const orphaned = setInterval(() => { if (process.ppid !== parent) { log("the program that started this one is gone"); stop(); process.exit(1); } }, 500);
  orphaned.unref();
  try {
    sockets = socketFolder(work, WORK_SOCKET);
    let file = bundle && resolve(bundle);
    if (!file) {
      file = join(work, "canvas.mjs");
      await bundleCanvas(folders, file);
    } else if (!existsSync(file)) throw new Error(`no such bundle: ${bundle}`);
    const sock = join(sockets, "inspect.sock");
    let env = { ...process.env, KIT_INSPECT: sock, KIT_TITLE: "Film" };
    // The renderer's off-screen host, on Linux as on a Mac: it draws with the GPU (in software
    // where there is none), and only it steps by the clock it is given; the software painter of a
    // Linux window goes by real time.
    delete env.RUNE_CPU_FIRST;
    delete env.WAYLAND_DISPLAY;
    delete env.DISPLAY;
    if (!bundle) env = { ...env, KIT_CANVAS_MODE: "snapshot", KIT_CANVAS_ONLY: only ?? "", KIT_CANVAS_ONE_PER_FILE: "", KIT_CANVAS_NOW: now ?? "", KIT_CANVAS_HELD: "1", ...(size ? { KIT_CANVAS_SIZE: size.join("x") } : {}) };
    else env.KIT_NEW_INSTANCE = "test";
    if (locale) env = localeEnv(locale, env);
    const windowSize = (bundle ? size : WINDOW)?.join("x");
    // A built app's declaration is the package.json beside its dist folder.
    const appDir = bundle && existsSync(join(dirname(file), "..", "package.json")) ? join(dirname(file), "..") : process.cwd();
    const args = [join(KIT, "packages/cli/node/cli.mjs"), "start", "--bundle", file, ...(windowSize ? ["--size", windowSize] : []), "--", "--realtime", "--scale", String(scale)];
    app = spawn(process.execPath, args, { cwd: appDir, env, stdio: ["ignore", "ignore", "pipe"] });
    reaper = watchOver([app.pid], [work, sockets]);
    app.stderr.on("data", (d) => { appLog += d; });
    for (let i = 0; i < timeout * 20 && !existsSync(sock) && !inspectFault(appLog, sock) && app.exitCode === null; i++) await sleep(50);
    const fault = inspectFault(appLog, sock);
    if (fault) throw new Error(fault);
    if (!existsSync(sock)) throw new Error("the app did not open its inspect socket");

    /** The renderer's clock after the last move, in seconds. */
    let seconds = 0;
    const clock = async (advance) => { ({ t: seconds } = await call(sock, { op: "clock", advance })); };
    const idle = () => call(sock, { op: "idle", timeout: 3 }, 8000).catch(() => {});
    const press = (id) => call(sock, { op: "act", id });
    const set = async () => {
      await call(sock, { op: "appearance", dark: appearance === "dark" });
      // Said either way: the machine's own setting is not the film's.
      await call(sock, { op: "reduced_motion", on: reducedMotion });
    };
    const input = async () => {
      // A release is filmed from a press that has come to rest.
      if (trigger.type === "up") {
        await call(sock, { op: "input", ...trigger, type: "down" });
        await sleep(100);
        await idle();
      }
      await clock(0);
      await call(sock, { op: "input", ...trigger });
    };

    let entry;
    if (!bundle) {
      const loaded = await waitFor(sock, (x) => x.loaded, timeout * 1000, "the entries to load");
      for (const e of loaded.fileErrors ?? []) log(`FAIL ${e.file}: ${e.message}`);
      if (loaded.total !== 1) throw new Error(`a film is of one entry; ${loaded.total} match${only ? ` ${only}` : ""}: name one with --only`);
      entry = { title: loaded.title, group: loaded.group, file: loaded.file };
      await set();
      // Without an input, the film is of the entry appearing: the clock stands before it does.
      if (!trigger) await clock(0);
      await press("snap-start");
      const shown = await waitFor(sock, (x) => x.ready || x.error, timeout * 1000, `the fixture of ${loaded.id}`);
      if (shown.error) throw new Error(shown.error);
      if (trigger) {
        await idle();
        await input();
      } else await clock(0);
    } else {
      await idle();
      await set();
      if (trigger) {
        await idle();
        await input();
      } else {
        log("a bundle with nothing to start it: time 0 is when the tool reached the app, not its first frame");
        await clock(0);
      }
    }

    const frames = [];
    let at = 0;
    const zero = seconds;
    const tFrames = performance.now();
    for (const [i, t] of times.entries()) {
      while (t - at > 1e-3) {
        const step = Math.min(STEP_MS, t - at);
        await clock(step);
        at += step;
      }
      const name = `frame-${String(i).padStart(3, "0")}.png`;
      const area = bundle ? {} : { id: "canvas-frame" };
      await call(sock, { op: "snapshot", path: join(out, name), ...area });
      const rects = {};
      if (measure.length) {
        const origin = bundle ? [0, 0] : findNode(await call(sock, { op: "tree" }), "canvas-frame").bounds;
        const drawn = await call(sock, { op: "drawn", ids: measure });
        const local = (r) => r && [r[0] - origin[0], r[1] - origin[1], r[2], r[3]].map((v) => Math.round(v * 100) / 100);
        for (const id of measure) {
          const d = drawn[id];
          rects[id] = d && { ...d, bounds: local(d.bounds), ...(d.target ? { target: local(d.target) } : {}) };
        }
      }
      // `clock`: what the renderer's own clock says has passed since time 0, in ms.
      frames.push({ t, clock: Math.round((seconds - zero) * 1e6) / 1e3, file: name, ...(measure.length ? { rects } : {}) });
    }
    const msFrames = Math.round(performance.now() - tFrames);
    for (const id of measure) if (frames.every((f) => !f.rects[id])) log(`nothing with the test id ${id} was drawn in any frame`);
    writePng(join(out, "strip.png"), strip(frames.map((f) => ({ t: f.t, img: readPng(join(out, f.file)) })), cols));
    const summary = {
      ...(bundle ? { bundle: relative(process.cwd(), file) } : { entry }),
      scale,
      appearance,
      ...(locale ? { locale } : {}),
      ...(reducedMotion ? { reducedMotion } : {}),
      trigger: trigger ?? "appearing",
      clock: "virtual",
      fonts: describeFonts(),
      msFrames,
      msTotal: Math.round(performance.now() - t0),
      frames,
    };
    writeFileSync(join(out, "film.json"), JSON.stringify(summary, null, 2) + "\n");
    log(`${frames.length} frames to ${frames.at(-1).t} ms in ${(msFrames / 1000).toFixed(1)} s (${(summary.msTotal / 1000).toFixed(1)} s in all); ${join(out, "strip.png")}`);
    return { failed: 0 };
  } catch (e) {
    log(`error: ${e.message}`);
    if (/unknown inspect op "(clock|input)"/.test(e.message)) log("the native module is older than `film`: build it again (kit/tests/tools/ci module, or snapshot-mac --build)");
    else if (appLog) log(`the app's output:\n${appLog.split("\n").slice(-30).join("\n")}`);
    return { failed: 1, error: e.message };
  } finally {
    clearInterval(orphaned);
    for (const s of signals) process.off(s, onSignal);
    app?.kill("SIGTERM");
    if (app && app.exitCode === null) await Promise.race([new Promise((r) => app.once("exit", r)), sleep(2000)]);
    stop();
  }
}
