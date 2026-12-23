// The session's files for an app with a window (docs/proposals/app-lifetime.md, section 4,
// "Starting on demand"; T486): made at build time from the app's declaration (its package.json's
// `kit` section) and where the app is installed, as `kit-react shell-piece` makes a piece's file.
//
//   kit-react service-files --installed /usr/lib/rouge/apps/files [--bundle dist/app.mjs]
//                           [--launcher /usr/bin/kit-react] --out DIR
//
// Writes three files under DIR, at the paths they have under /usr/share and /usr/lib:
//
// - applications/<id>.desktop: the app's desktop entry, `DBusActivatable=true`: a launcher that
//   knows the interface calls the app on the session bus; one that does not runs its Exec. The
//   kinds it opens (`kit.opens`, T558) are its `MimeType=`, which every standard caller reads
//   before it asks an app to open a file, and its Exec ends with `--files %F`, the paths a
//   launcher that runs it opens; an app that opens nothing has neither.
// - dbus-1/services/<id>.service: the bus starts the app through the user manager
//   (`SystemdService=`), never by itself (`Exec=/bin/false`).
// - systemd/user/app-<id>.service: the unit, named as spec 32 names an app's unit (the id escaped
//   as systemd escapes a unit name, no instance, never a launcher's name before the id), in
//   app.slice. It starts with `--from-bus` (T558): the call the bus holds, or the launch a start
//   through the unit hands over, is the app's first launch, checked before any of the app's code
//   runs; with none (the unit started by hand, at sign-in, after a crash) it goes on as a start
//   with none. An app that runs without a window (`kit.runsWithoutWindow`) starts with none
//   (`--windowless`) and the allocator's two pools (MALLOC_ARENA_MAX=2, which saves the
//   launcher's new start), and is started again after a crash, three times a minute at most; an
//   app without the field starts with its window and ends with it, and is not restarted. The unit
//   is Type=dbus, BusName= the app's id: it follows the app's name (T579).
import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { readDeclaration, unitName, unitNameProblem } from "./declaration.mjs";

export { systemdEscape, unitName } from "./declaration.mjs";
import { DEFAULT_LAUNCHER, pathProblem } from "./piece.mjs";

/** A kept app's unit is started again after a crash, at most this many times in this many
 *  seconds; launches that start it count too. */
export const START_LIMIT_BURST = 3;
export const START_LIMIT_INTERVAL_S = 60;

/** A line of a desktop entry or a unit: no line break, which would start another key. */
export function oneLine(what, v) {
  if (/[\r\n]/.test(v)) throw new Error(`${what} holds a line break`);
  return v;
}

/** The desktop entry's line of the kinds the app opens (`kit.opens`), none for an app that opens
 *  nothing. */
export const mimeTypes = (decl) => (decl.opens?.length ? [`MimeType=${decl.opens.map((k) => oneLine("kit.opens", k)).join(";")};`] : []);

/**
 * The three files for the app whose declaration is `decl` (readDeclaration), as
 * `{ path: text }`, paths relative to the output folder. Throws, with the reason, on an app with
 * no id or no window, or a path that is not absolute or holds a blank.
 */
export function serviceFiles(decl, { installed, bundle = "dist/app.mjs", launcher = DEFAULT_LAUNCHER }) {
  if (!decl.id) throw new Error("the app has no id (kit.id): it owns no name on the session bus");
  if (decl.hasWindow === false) throw new Error("the app has no window (kit.hasWindow is false): a piece of the desktop is started by the compositor (kit-react shell-piece)");
  const dir = typeof installed === "string" ? installed.replace(/\/+$/, "") : installed;
  const bundlePath = typeof bundle === "string" && bundle.startsWith("/") ? bundle : `${dir}/${bundle}`;
  for (const [what, p] of [["--launcher", launcher], ["--installed", dir], ["the bundle", bundlePath]]) {
    const problem = pathProblem(what, p);
    if (problem) throw new Error(problem);
  }
  const name = oneLine("kit.name", decl.name ?? decl.id);
  const unitProblem = unitNameProblem(decl.id);
  if (unitProblem) throw new Error(`the app's id ${decl.id}: ${unitProblem}`);
  const unit = unitName(decl.id);
  const start = `${launcher} start --app ${dir} --bundle ${bundlePath}`;
  const header = `# ${name} (${decl.id}): written by kit-react service-files from the app's package.json; do not edit.`;
  const kept = !!decl.runsWithoutWindow;
  return {
    [`applications/${decl.id}.desktop`]: [
      header,
      "[Desktop Entry]",
      "Type=Application",
      `Name=${name}`,
      // A launcher that does not call the bus runs this, with the paths it opens for %F (none
      // for a plain start), so that an open reaches the app as one: never a plain start.
      `Exec=${start}${decl.opens?.length ? " --files %F" : ""}`,
      ...mimeTypes(decl),
      "DBusActivatable=true",
      "",
    ].join("\n"),
    [`dbus-1/services/${decl.id}.service`]: [
      header,
      "[D-BUS Service]",
      `Name=${decl.id}`,
      "Exec=/bin/false",
      `SystemdService=${unit}`,
      "",
    ].join("\n"),
    [`systemd/user/${unit}`]: [
      header,
      "[Unit]",
      `Description=${name}`,
      // Refused calls cannot spend this: a start by the bus whose calls are all refused stays
      // QUIET_FOR (60 s, crates/backend-rune/src/bus.rs) after the last, no less than this
      // interval, so it outlives the interval it began in, and a valid call goes to it while it
      // lives: a valid call's start after it finds no other start in its interval, whatever
      // starts of its own the app had before. The other units keep systemd's default (5 in 10 s),
      // whose interval it outlives too. A test reads both numbers.
      ...(kept ? [`StartLimitBurst=${START_LIMIT_BURST}`, `StartLimitIntervalSec=${START_LIMIT_INTERVAL_S}`] : []),
      "",
      "[Service]",
      // Type=dbus with the app's name (T579): the unit follows the name. The app lets its name go
      // as its closing's first act; the manager then stops it (that signal is the closing already
      // under way, which runs its handlers to their end and exits 0) and queues a start behind
      // the stop, so the bus holds a launch that comes meanwhile for the next process, with no
      // gap. Under Type=exec such a launch found the unit still active, nothing started, and the
      // bus's start stayed pending two minutes (measured by the base system, lab machine,
      // 2026-12-22). The unit is started once the name is owned, which the app does before any of
      // its code runs. A start that finds the name held by another process ends with status 0
      // (bus.rs, Claim::Yielded), so that this does not start it again until its limit.
      "Type=dbus",
      `BusName=${decl.id}`,
      "Slice=app.slice",
      `ExecStart=${start}${kept ? " --windowless" : ""} --from-bus`,
      ...(kept ? ["Environment=MALLOC_ARENA_MAX=2", "Restart=on-failure", "RestartSec=1"] : []),
      "TimeoutStopSec=5",
      "",
    ].join("\n"),
  };
}

/** `kit-react service-files`: the app in `dir`, its files written under `out`; their paths. */
export function writeServiceFiles(dir, out, opts) {
  if (!out) throw new Error("--out DIR is missing: the folder the three files are written under");
  const files = serviceFiles(readDeclaration(dir), opts);
  for (const [path, text] of Object.entries(files)) {
    mkdirSync(dirname(join(out, path)), { recursive: true });
    writeFileSync(join(out, path), text);
  }
  return Object.keys(files);
}
