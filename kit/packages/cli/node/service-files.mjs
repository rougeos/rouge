// The session's files for an app with a window (docs/proposals/app-lifetime.md, section 4,
// "Starting on demand"; T486): made at build time from the app's declaration (its package.json's
// `kit` section) and where the app is installed, as `kit-react shell-piece` makes a piece's file.
//
//   kit-react service-files --installed /usr/lib/rouge/apps/files [--bundle dist/app.mjs]
//                           [--launcher /usr/bin/kit-react] --out DIR
//
// Writes three files under DIR, and the app's icon when it has one, at the paths they have under
// /usr/share and /usr/lib:
//
// - applications/<id>.desktop: the app's desktop entry. Its Exec is our own start, which stays
//   until the running app has answered. Not `DBusActivatable` (T1315): a launcher that reads that
//   calls the bus itself, and one that ends at once (`gio launch`) is gone before the app can ask
//   who called, so it is refused: the rule that a caller is identified stays strict
//   (kit_core::launch, rule 1). Our own launcher calls the bus, by the line `X-Rouge-OnBus=true`.
//   An app with `kit.opensWithin` (Files) says `DBusActivatable=true` all the same: its caller is to
//   hear that a folder was not opened (D504), which `Exec` cannot tell GIO's callers.
//   The kinds the app opens (`kit.opens`, T558) are its `MimeType=`, which every standard caller
//   reads before it asks an app to open a file, and its Exec ends with `--files %F`, the paths a
//   launcher that runs it opens; an app that opens nothing has neither. The schemes of the links it
//   takes (`kit.links`, T646) are in the same line, as `x-scheme-handler/SCHEME`, and such an app's
//   Exec ends with `--uris %U` instead: `%F` drops a link. An app that only shows files
//   (`kit.opensReadOnly`, D239) says so in a line of ours, `X-Rouge-OpensReadOnly=true`.
//   An app with an icon (`kit.icon`, T869) is named in it as its icon: `Icon=<id>`.
// - icons/hicolor/scalable/apps/<id>.svg: that icon, the drawing in the app's folder as it is, at the
//   place it has in a Flatpak too (icon.mjs). One that is not there, or no square SVG, is refused.
// - dbus-1/services/<id>.service: the bus starts the app through the user manager
//   (`SystemdService=`), never by itself (`Exec=/bin/false`).
// - systemd/user/app-<id>.service: the unit, named as spec 32 names an app's unit (the id escaped
//   as systemd escapes a unit name, no instance, never a launcher's name before the id), in
//   app.slice. It starts with `--from-bus` (T558): the call the bus holds, or the launch a start
//   through the unit hands over, is the app's first launch, checked before any of the app's code
//   runs; with none (the unit started by hand, at sign-in, after a crash) it goes on as a start
//   with none. An app that runs without a window (`kit.runsWithoutWindow`) starts with none
//   (`--windowless`), and is started again after a crash, more and more slowly when it
//   crashes again, and it follows the graphical session (T574): ordered after its target, stopped
//   with it; an app without the field starts with its window and ends with it, and is not
//   restarted. No unit has a start limit (T693). A start that ends before it owns its name has the
//   launches that wait for it answered by the unit's `ExecStopPost=` (T714). The unit is Type=dbus,
//   BusName= the app's id: it follows the app's name (T579).
//
// `kit.usesNetwork` writes nothing here either: it too is a request to a package's sandbox.
//
// `kit.usesAppsService` writes nothing here. It is a request to a package's sandbox, and an app of
// the image runs outside any: it reaches the service's socket as any program of the person does
// (os/docs/apps-service.md). It is not refused, so that one declaration serves both.
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { readDeclaration, refuseUnknownFields, unitName, unitNameProblem } from "./declaration.mjs";
import { iconPath, readIcon } from "./icon.mjs";

export { systemdEscape, unitName } from "./declaration.mjs";
import { DEFAULT_LAUNCHER, pathProblem } from "./piece.mjs";

/** A line of a desktop entry or a unit: no line break, which would start another key. */
export function oneLine(what, v) {
  if (/[\r\n]/.test(v)) throw new Error(`${what} holds a line break`);
  return v;
}

/** The desktop entry's line of the kinds the app opens (`kit.opens`) and the links it takes
 *  (`kit.links`), none for an app with neither. */
export function mimeTypes(decl) {
  const kinds = [...(decl.opens ?? []), ...(decl.links ?? []).map((scheme) => `x-scheme-handler/${scheme}`)];
  return kinds.length ? [`MimeType=${kinds.map((k) => oneLine("MimeType", k)).join(";")};`] : [];
}

/** The desktop entry's line of an app that only shows files (`kit.opensReadOnly`, D239), none for any
 *  other. It is for an app of the image and one outside Flatpak; an installed Flatpak's entry loses it,
 *  and says the same by a tag (package.mjs, `metadata`). Who gives such an app a file reads it there, and gives it for reading alone. The base
 *  system's check of the image's entries knows the key and refuses a misspelt one
 *  (os/tools/desktop-entries-check, OWN_KEYS). */
export const opensReadOnly = (decl) => (decl.opensReadOnly ? ["X-Rouge-OpensReadOnly=true"] : []);

/**
 * The three files of text for the app whose declaration is `decl` (readDeclaration), as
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
      ...(decl.icon ? [`Icon=${decl.id}`] : []),
      // Every standard launcher runs this, with what it opens for %F or %U (nothing for a plain
      // start), so that an open reaches the app as one: never a plain start.
      `Exec=${start}${decl.links?.length ? " --uris %U" : decl.opens?.length ? " --files %F" : ""}`,
      ...mimeTypes(decl),
      ...opensReadOnly(decl),
      ...(decl.opensWithin ? ["DBusActivatable=true"] : []),
      // Read by our launcher alone (kit_core::entries), which stays for its answer. The base
      // system's check of the image's entries knows the key (os/tools/desktop-entries-check).
      "X-Rouge-OnBus=true",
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
      // No start limit, for any app (T693). The manager counts every start toward one, a person's
      // clicks after clean ends too, and does not tell the bus when it refuses the next: the bus
      // then holds that call, and every one after it, for its own 120 s (seen on the lab machine,
      // 2026-12-23, with three starts a minute; systemd's default is five in 10 s). Nothing needs
      // one: a kept app that crashes is started again more and more slowly (below), and the
      // others are started only by a call.
      "StartLimitIntervalSec=0",
      // A kept app follows the graphical session (T574): the target is active only while a compositor
      // is ready (specs/34-session.md, section 3), so the app starts with a display to open its
      // window on, and stops with the session, and while the compositor restarts. What starts it
      // again then is the image's link in the target's `.wants`; a launch does in any case.
      ...(kept ? ["After=graphical-session.target", "PartOf=graphical-session.target"] : []),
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
      // (bus.rs, Claim::Yielded), so that this does not start it again and again.
      "Type=dbus",
      `BusName=${decl.id}`,
      "Slice=app.slice",
      `ExecStart=${start}${kept ? " --windowless" : ""} --from-bus`,
      // Each time the unit stops (T714): a start that ended before it owned the app's name is told to
      // the launches the bus holds for it, which it would otherwise hold for its own 120 s
      // (did-not-start.mjs). It is this and not OnFailure= with a unit of its own, because the
      // manager starts the app again only once it has ended, so the two never ask for the name at
      // the same time. `-`: whatever becomes of it, the unit's own result stands.
      `ExecStopPost=-${launcher} did-not-start ${decl.id}`,
      // After a crash: started again 1 s later, then after longer and longer, up to 30 s, in five
      // steps. A call does not wait for that: it has the unit started at once (measured by the base
      // system on the lab machine, 2026-12-23: 32 to 36 ms after each of six crashes).
      ...(kept ? ["Restart=on-failure", "RestartSec=1", "RestartSteps=5", "RestartMaxDelaySec=30s"] : []),
      "TimeoutStopSec=5",
      "",
    ].join("\n"),
  };
}

/** `kit-react service-files`: the app in `dir`, its files and its icon written under `out`; their paths.
 *  Refuses a field that is none of the declaration's, and an icon that is not there or no square SVG,
 *  as a package does, and then writes nothing. */
export function writeServiceFiles(dir, out, opts) {
  if (!out) throw new Error("--out DIR is missing: the folder the files are written under");
  const decl = readDeclaration(dir);
  const files = serviceFiles(decl, opts);
  const file = join(dir, "package.json");
  refuseUnknownFields(file, JSON.parse(readFileSync(file, "utf8")).kit);
  if (decl.helper) throw new Error(`${file}: kit.helper: only a package carries a helper yet, not an app of the image`);
  if (decl.icon) files[iconPath(decl.id)] = readIcon(dir, decl.icon);
  for (const [path, content] of Object.entries(files)) {
    mkdirSync(dirname(join(out, path)), { recursive: true });
    writeFileSync(join(out, path), content);
  }
  return Object.keys(files);
}
