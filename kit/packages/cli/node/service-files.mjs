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
//   knows the interface calls the app on the session bus; one that does not runs its Exec.
// - dbus-1/services/<id>.service: the bus starts the app through the user manager
//   (`SystemdService=`), never by itself (`Exec=/bin/false`).
// - systemd/user/app-<id>.service: the unit, named as spec 32 names an app's unit (the id escaped
//   as systemd escapes a unit name, no instance, never a launcher's name before the id), in
//   app.slice. An app that runs without a window (`kit.runsWithoutWindow`) starts with none
//   (`--windowless`) and the allocator's two pools (MALLOC_ARENA_MAX=2, which saves the
//   launcher's new start), and is started again after a crash, three times a minute at most; an
//   app without the field starts with its window and ends with it, and is not restarted.
import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { readDeclaration } from "./declaration.mjs";
import { DEFAULT_LAUNCHER, pathProblem } from "./piece.mjs";

/** A string escaped as systemd escapes a unit name (kit_core::launch::systemd_escape): ASCII
 *  letters, digits, `:`, `_` and `.` kept (but a `.` first), `/` written `-`, every other byte
 *  `\xNN`. */
export function systemdEscape(s) {
  let out = "";
  for (const [i, b] of [...Buffer.from(s, "utf8")].entries()) {
    const c = String.fromCharCode(b);
    if (c === "/") out += "-";
    else if (c === "." && i === 0) out += "\\x2e";
    else if (/[A-Za-z0-9:_.]/.test(c)) out += c;
    else out += `\\x${b.toString(16).padStart(2, "0")}`;
  }
  return out;
}

/** The user unit of the app `id` (kit_core::launch::unit_name). */
export function unitName(id) {
  return `app-${systemdEscape(id)}.service`;
}

/** A line of a desktop entry or a unit: no line break, which would start another key. */
function oneLine(what, v) {
  if (/[\r\n]/.test(v)) throw new Error(`${what} holds a line break`);
  return v;
}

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
      `Exec=${start}`,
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
      ...(kept ? ["StartLimitBurst=3", "StartLimitIntervalSec=60"] : []),
      "",
      "[Service]",
      // Not Type=dbus: systemd stops such a unit when its name goes, and the app lets its name go
      // first thing in its closing (200 ms) so that a launch then starts it again.
      "Type=exec",
      "Slice=app.slice",
      `ExecStart=${start}${kept ? " --windowless" : ""}`,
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
