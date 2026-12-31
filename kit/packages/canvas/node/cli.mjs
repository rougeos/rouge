#!/usr/bin/env node
// The canvas: shows the entries (`*.canvas.tsx`) found under folders, with hot reload, or
// renders them to images with no window on screen (kit/apps/canvas/README.md).
//
//   kit-canvas [dev] [folder...] [--size WxH]          the canvas window (default: kit/, and the
//                                                     repository's apps/ when there is one)
//   kit-canvas snapshot [folder...] --out DIR [--only PATTERN] [--scale N] [--timeout S] [--one-per-file]
//                                                     [--locale TAG[,TAG...]] [--now TIME]
//   kit-canvas film [folder...] --only PATTERN | --bundle FILE  --out DIR
//                   (--every 16.7ms --for 600ms | --at 0,50,100)
//                   [--press ID | --hover ID | --down ID | --up ID | --key NAME]   (none: the entry appearing)
//                   [--measure ID[,ID...]] [--scale N] [--size WxH] [--appearance light|dark]
//                   [--reduce-motion] [--locale TAG] [--now TIME] [--cols N]
//                                                     a movement as pictures, off screen (docs/pictures.md)
//   kit-canvas list [folder...]                       the entry files found, one per line
//
// Environment: KIT_CANVAS_STATE names the file where the selection and the stage settings are
// kept (default: ~/.local/state/kit-canvas/<folders>.json); KIT_CANVAS_SWITCH_LOG, in dev mode, a
// file in the project where each change of entry and each hot update is recorded
// (apps/canvas/src/recorder.ts); the launcher's variables apply.
import { createHash } from "node:crypto";
import { existsSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { findEntryFiles, isInside } from "./discover.mjs";

const here = dirname(fileURLToPath(import.meta.url));
export const KIT = resolve(here, "../../..");
export const APP = join(KIT, "apps/canvas");

// On a Mac too, the canvas shows our own menus, not the system's: our design is judged here
// (docs/proposals/system-menus.md). Set before anything starts, so the commands below take it.
process.env.KIT_SYSTEM_MENUS ??= "0";

const argv = process.argv.slice(2);
// The control API's commands: start a headless canvas, look, measure, adjust (control/cli.mjs;
// kit/apps/canvas/AGENTS.md).
const control = await import("./control/cli.mjs");
if (control.COMMANDS.includes(argv[0])) process.exit(await control.main(argv));
const COMMANDS = ["dev", "snapshot", "film", "list"];
const cmd = COMMANDS.includes(argv[0]) ? argv.shift() : "dev";
const opts = {};
const folders = [];
for (let i = 0; i < argv.length; i++) {
  const a = argv[i];
  if (a === "-h" || a === "--help") { usage(0); }
  else if (a.startsWith("--")) {
    const k = a.slice(2);
    if (["keep", "one-per-file", "reduce-motion"].includes(k)) opts[k] = true;
    else opts[k] = argv[++i];
  } else folders.push(resolve(a));
}
// By default the framework's entries, and those of the repository's apps (apps/, beside kit/).
if (folders.length === 0) folders.push(KIT, ...[join(dirname(KIT), "apps"), join(dirname(KIT), "desktop/apps"), join(dirname(KIT), "tools/tasks")].filter((d) => existsSync(d)));

function usage(code) {
  process.stderr.write("usage: kit-canvas [dev] [folder...] [--size WxH]\n       kit-canvas snapshot [folder...] --out DIR [--only PATTERN] [--scale N] [--one-per-file] [--locale TAG[,TAG...]] [--now TIME]\n       kit-canvas film [folder...] (--only PATTERN | --bundle FILE) --out DIR (--every MS --for MS | --at MS,MS) [--press ID]\n       kit-canvas list [folder...]\n");
  process.exit(code);
}

export function stateFile(folders) {
  if (process.env.KIT_CANVAS_STATE) return resolve(process.env.KIT_CANVAS_STATE);
  const base = process.env.XDG_STATE_HOME || join(homedir(), ".local/state");
  const key = createHash("sha256").update(folders.join("\n")).digest("hex").slice(0, 12);
  return join(base, "kit-canvas", `${key}.json`);
}

// The switch recorder (apps/canvas/src/recorder.ts): only in dev mode, and only to a file in the
// project (the folder that holds kit/), where the launcher puts it (open-mac: build/kit-mac/).
function switchLog() {
  const p = process.env.KIT_CANVAS_SWITCH_LOG;
  if (!p) return;
  const path = resolve(p);
  if (isInside(path, dirname(KIT)) && path !== dirname(KIT)) process.env.KIT_CANVAS_SWITCH_LOG = path;
  else {
    process.stderr.write(`kit-canvas: KIT_CANVAS_SWITCH_LOG is outside the project (${path}); switches are not recorded\n`);
    delete process.env.KIT_CANVAS_SWITCH_LOG;
  }
}
if (cmd !== "dev") delete process.env.KIT_CANVAS_SWITCH_LOG;

switch (cmd) {
  case "list":
    for (const f of findEntryFiles(folders)) console.log(f);
    break;
  case "dev": {
    const { launch } = await import("@rouge-kit/cli/launch");
    process.env.KIT_TITLE ??= "Canvas";
    process.env.KIT_CANVAS_STATE = stateFile(folders);
    switchLog();
    process.env.KIT_CANVAS_FOLDERS = JSON.stringify(folders);
    (await import("./control/session.mjs")).prepareDev(folders); // the control API's socket
    await launch({
      dev: join(APP, "src/main.tsx"),
      css: join(APP, "src/app.css"),
      size: opts.size ?? "1280x800",
      devOptions: {
        canvasFolders: folders,
        // Fast Refresh for the canvas itself, the framework's components and every shown folder.
        refreshDirs: [join(KIT, "apps"), join(KIT, "packages/canvas/src"), join(KIT, "packages/components"), ...folders],
        // Entry files hand their updates to the list of entries, which re-reads them.
        bubble: "\\.canvas\\.tsx$",
        plugins: join(here, "vite-plugin.mjs"),
        // The shown folders outside the workspace, and the Rust code examples the examples'
        // pages read as text (crates/ is not watched otherwise).
        watch: [...folders.filter((f) => !isInside(f, KIT)), join(KIT, "crates/kit-macros/examples")],
      },
    });
    break;
  }
  case "snapshot": {
    if (!opts.out) usage(2);
    const { snapshot } = await import("./snapshot.mjs");
    const { fontsProblem } = await import("@rouge-kit/cli/fonts");
    const problem = fontsProblem("kit-canvas snapshot");
    if (problem) { process.stderr.write(problem + "\n"); process.exit(1); }
    const { parseLocales, parseNow } = await import("./options.mjs");
    let locales, now;
    try {
      if ("locale" in opts) locales = parseLocales(opts.locale ?? "");
      if ("now" in opts) now = parseNow(opts.now ?? "");
    } catch (e) { process.stderr.write(e.message + "\n"); process.exit(2); }
    const r = await snapshot({ locales, now, folders, out: resolve(opts.out), only: opts.only, scale: Number(opts.scale ?? 1), timeout: Number(opts.timeout ?? 20), keep: !!opts.keep, onePerFile: !!opts["one-per-file"] });
    process.exit(r.failed ? 1 : 0);
  }
  case "film": {
    if (!opts.out || (!opts.bundle && !opts.only && !folders.length)) usage(2);
    const { film } = await import("./film.mjs");
    const { frameTimes, parseSize, parseTrigger } = await import("./film-options.mjs");
    const { parseLocales, parseNow } = await import("./options.mjs");
    let asked;
    try {
      if (opts.appearance && !["light", "dark"].includes(opts.appearance)) throw new Error("--appearance is light or dark");
      asked = {
        times: frameTimes(opts),
        trigger: parseTrigger(opts),
        size: "size" in opts ? parseSize(opts.size) : undefined,
        locale: "locale" in opts ? parseLocales(opts.locale ?? "")[0] : undefined,
        now: "now" in opts ? parseNow(opts.now ?? "") : undefined,
      };
    } catch (e) { process.stderr.write(e.message + "\n"); process.exit(2); }
    const r = await film({ ...asked, folders, only: opts.only, bundle: opts.bundle, out: resolve(opts.out), scale: Number(opts.scale ?? 2), appearance: opts.appearance, reducedMotion: !!opts["reduce-motion"], measure: opts.measure?.split(",").filter(Boolean), cols: opts.cols && Number(opts.cols), keep: !!opts.keep, timeout: Number(opts.timeout ?? 20) });
    process.exit(r.failed);
  }
}
