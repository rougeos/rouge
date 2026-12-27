// Where running canvases are found, and the headless session an agent keeps up.
//
// Every canvas started by `kit-canvas dev` or `kit-canvas start` serves the control API on a
// Unix socket and writes a record next to it, in the run folder:
//
//   $KIT_CANVAS_RUN, else $XDG_RUNTIME_DIR/kit-canvas, else /tmp/kit-canvas-<uid>
//     <mode>-<key>.json   {name, mode, pid, folders, control, inspect, startedAt}
//     <mode>-<key>.sock   the control socket
//
// `mode` is `agent` (the headless canvas, `kit-canvas start`) or `live` (a canvas with a window
// on a screen, `kit-canvas dev`); `key` is a hash of the folders shown, so each project has its
// own. A client finds its canvas from the folders it is given (default: kit/) and the mode, or
// from KIT_CANVAS_SESSION (a record's name or a socket path), without hunting for sockets.
// Where a folder's path is too long for a socket, the sockets are in a short folder of the main
// checkout's build/ instead (../socket-folder.mjs), and the record names them.
import { createHash } from "node:crypto";
import { spawn } from "node:child_process";
import { existsSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync, openSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { inspectFault, removeSocketFolder, socketFolder, WORK_SOCKET } from "../socket-folder.mjs";

export const KIT = resolve(fileURLToPath(new URL("../../../..", import.meta.url)));

export function runDir() {
  if (process.env.KIT_CANVAS_RUN) return resolve(process.env.KIT_CANVAS_RUN);
  if (process.env.XDG_RUNTIME_DIR && existsSync(process.env.XDG_RUNTIME_DIR)) return join(process.env.XDG_RUNTIME_DIR, "kit-canvas");
  return join(tmpdir(), `kit-canvas-${process.getuid?.() ?? "user"}`);
}

export const folderKey = (folders) => createHash("sha256").update(folders.map((f) => resolve(f)).join("\n")).digest("hex").slice(0, 10);
export const sessionName = (folders, mode) => `${mode}-${folderKey(folders)}`;

export function recordPath(name) {
  return join(runDir(), `${name}.json`);
}

function alive(pid) {
  try { process.kill(pid, 0); return true; } catch { return false; }
}

/** Every live session record; stale ones (their process gone) are removed. */
export function listSessions() {
  const dir = runDir();
  if (!existsSync(dir)) return [];
  const out = [];
  for (const f of readdirSync(dir)) {
    if (!f.endsWith(".json")) continue;
    try {
      const r = JSON.parse(readFileSync(join(dir, f), "utf8"));
      if (r.pid && alive(r.pid)) out.push(r);
      else {
        rmSync(join(dir, f), { force: true });
        rmSync(join(dir, f.replace(/\.json$/, ".sock")), { force: true });
        if (r.control) removeSocketFolder(dirname(r.control));
        process.stderr.write(`kit-canvas: removed the record of ${r.name ?? f}: its process (${r.pid}) is gone\n`);
      }
    } catch {}
  }
  return out;
}

/**
 * The session a client talks to: KIT_CANVAS_SESSION or `name` (a record's name or a socket
 * path); else the one for these folders in this mode (`live` or `agent`); else, if exactly one
 * session of that mode runs, that one.
 */
export function findSession({ folders = [KIT], live = false, name = process.env.KIT_CANVAS_SESSION } = {}) {
  if (name) {
    if (name.endsWith(".sock")) return { name: basename(name, ".sock"), control: resolve(name), mode: live ? "live" : "agent" };
    const r = listSessions().find((s) => s.name === name);
    if (!r) throw new Error(`no running canvas named ${name} (in ${runDir()})`);
    return r;
  }
  const mode = live ? "live" : "agent";
  const all = listSessions().filter((s) => s.mode === mode);
  const want = sessionName(folders, mode);
  const r = all.find((s) => s.name === want) ?? (all.length === 1 ? all[0] : null);
  if (!r) {
    const hint = live ? "Open the canvas with `kit-canvas dev` first." : "Start one with `kit-canvas start` (headless, stays up).";
    throw new Error(`no ${mode === "live" ? "open" : "headless"} canvas for ${folders.join(", ")}${all.length > 1 ? ` (${all.length} others run: ${all.map((s) => s.name).join(", ")}; name one with --session)` : ""}. ${hint}`);
  }
  return r;
}

/**
 * For `kit-canvas dev`: where this canvas serves the control API and the inspect interface,
 * unless the environment already says (KIT_CANVAS_CONTROL, KIT_INSPECT; KIT_CANVAS_CONTROL=off
 * serves none).
 */
export function prepareDev(folders) {
  const mode = process.env.KIT_CANVAS_MODE === "agent" ? "agent" : "live";
  const name = (process.env.KIT_CANVAS_SESSION_NAME ??= sessionName(folders, mode));
  mkdirSync(runDir(), { recursive: true, mode: 0o700 });
  if (process.env.KIT_CANVAS_CONTROL === "off") { delete process.env.KIT_CANVAS_CONTROL; return; }
  if (process.env.KIT_CANVAS_CONTROL !== undefined && process.env.KIT_INSPECT) return;
  const sockets = socketFolder(runDir(), `${name}.inspect.renderer`);
  process.env.KIT_CANVAS_CONTROL ??= join(sockets, `${name}.sock`);
  process.env.KIT_INSPECT ||= join(sockets, `${name}.inspect`);
}

export function writeRecord(r) {
  mkdirSync(runDir(), { recursive: true, mode: 0o700 });
  writeFileSync(recordPath(r.name), JSON.stringify(r, null, 2) + "\n");
}

export function removeRecord(name) {
  rmSync(recordPath(name), { force: true });
}

// ------------------------------------------------------------------ the headless session

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

/** The headless compositor's output: big enough for the largest stage at scale 3, never shown. */
export const OUTPUT = [2400, 1500];

/**
 * Starts a headless canvas that stays up: a sway of its own with no screen (as `snapshot` does)
 * and `kit-canvas dev` in it, in agent mode (the stage alone, no sidebar), detached from the
 * caller. Returns its record once its control socket answers.
 */
/**
 * Starts a headless canvas for these folders. `live: true` starts the owner's kind of canvas
 * (sidebar and toolbar, `--live` needed to change it) headless instead: for tests of that mode.
 */
export async function startHeadless({ folders, size = "1000x700", timeoutMs = 90000, live = false } = {}) {
  const name = sessionName(folders, live ? "live" : "agent");
  const existing = listSessions().find((s) => s.name === name);
  if (existing) return { ...existing, already: true };
  const dir = join(runDir(), name);
  rmSync(dir, { recursive: true, force: true });
  mkdirSync(dir, { recursive: true, mode: 0o700 });
  // Where the sockets go: the session's folder, or a shorter one when its path is too long.
  const sockets = socketFolder(dir, WORK_SOCKET);
  const xdg = join(sockets, "xdg");
  mkdirSync(xdg, { recursive: true, mode: 0o700 });
  const [ow, oh] = OUTPUT;
  writeFileSync(join(dir, "sway.conf"), `output HEADLESS-1 resolution ${ow}x${oh} scale 1 bg #808080 solid_color\ndefault_border none\nfocus_follows_mouse no\nfor_window [title=".*"] floating enable, move position 0 0\n`);
  const env = { ...process.env, XDG_RUNTIME_DIR: xdg, WLR_BACKENDS: "headless", WLR_LIBINPUT_NO_DEVICES: "1", WLR_RENDERER: "pixman" };
  delete env.DISPLAY;
  delete env.WAYLAND_DISPLAY;
  const logFd = openSync(join(dir, "canvas.log"), "a");
  const sway = spawn("sway", ["-c", join(dir, "sway.conf")], { env, stdio: ["ignore", logFd, logFd], detached: true });
  sway.unref();
  let wayland = null;
  for (let i = 0; i < 100 && !wayland; i++) {
    wayland = readdirSync(xdg).find((f) => /^wayland-\d+$/.test(f)) ?? null;
    if (!wayland) await sleep(100);
  }
  if (!wayland) {
    removeSocketFolder(sockets);
    throw new Error("the headless compositor (sway) did not start; is sway installed?");
  }
  const swaysock = readdirSync(xdg).map((f) => join(xdg, f)).find((f) => /sway-ipc\..*\.sock$/.test(f)) ?? "";
  const control = join(sockets === dir ? runDir() : sockets, `${name}.sock`);
  const inspect = join(sockets, "inspect.sock");
  const app = spawn(process.execPath, [join(KIT, "packages/canvas/node/cli.mjs"), "dev", ...folders, "--size", size], {
    env: {
      ...env, WAYLAND_DISPLAY: wayland, SWAYSOCK: swaysock, KIT_INSPECT: inspect, KIT_CANVAS_MODE: live ? "" : "agent", KIT_CANVAS_CONTROL: control,
      KIT_CANVAS_RUN: runDir(), KIT_CANVAS_SESSION_NAME: name, KIT_CANVAS_SESSION_DIR: dir, KIT_CANVAS_SWAY_PID: String(sway.pid), KIT_TITLE: "Canvas (agent)",
      KIT_CANVAS_STATE: join(dir, "state.json"), RUNE_CPU_FIRST: process.env.RUNE_CPU_FIRST ?? "only",
    },
    stdio: ["ignore", logFd, logFd],
    detached: true,
  });
  app.unref();
  const output = () => existsSync(join(dir, "canvas.log")) ? readFileSync(join(dir, "canvas.log"), "utf8") : "";
  const end = Date.now() + timeoutMs;
  let fault;
  while (Date.now() < end) {
    // Looked for first: the control API answers without the inspect socket, and every look would fail.
    if ((fault = inspectFault(output(), inspect))) break;
    const r = listSessions().find((s) => s.name === name);
    if (r) return r;
    if (app.exitCode !== null) break;
    await sleep(100);
  }
  try { process.kill(-app.pid); } catch {}
  try { process.kill(-sway.pid); } catch {}
  removeSocketFolder(sockets);
  removeRecord(name);
  const log = output().split("\n").slice(-30).join("\n");
  throw new Error(`the headless canvas did not start${fault ? `: ${fault}` : ""}; its log (${join(dir, "canvas.log")}):\n${log}`);
}

/** Stops a headless session: the canvas, then its compositor. */
export async function stopHeadless(r) {
  for (const pid of [r.pid, r.swayPid]) {
    if (!pid) continue;
    try { process.kill(pid, "SIGTERM"); } catch {}
  }
  for (let i = 0; i < 30 && r.pid && alive(r.pid); i++) await sleep(100);
  if (r.swayPid) try { process.kill(-r.swayPid, "SIGTERM"); } catch {}
  removeRecord(r.name);
  if (r.control) {
    rmSync(r.control, { force: true });
    removeSocketFolder(dirname(r.control));
  }
  rmSync(join(runDir(), r.name), { recursive: true, force: true }); // its compositor, log and sockets
}
