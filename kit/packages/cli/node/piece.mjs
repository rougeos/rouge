// A piece of the desktop's declaration for the compositor (desktop/compositor/README.md, "The
// shell's pieces from folders"): the file `NAME.shell` that the element installing a shell app
// puts in /usr/share/rouge/shell.d/, made at build time from the app's own declaration (its
// package.json's `kit` section, `hasWindow: false`) and where the app is installed. The
// compositor knows nothing of package.json: it reads this file only.
//
//   kit-react shell-piece --name shell --installed /usr/lib/rouge/apps/shell
//                         [--bundle dist/app.mjs] [--launcher /usr/bin/kit-react] [--order 20]
//                         [--reserves] [--out FILE]
//
// --reserves: the app's shell surface keeps space from windows (ShellSurface's isSpaceReserved),
// written as `reserves = yes`. The compositor then holds the session's READY=1 until that space
// counts, so that the session's first windows are placed above it (T351). The surface's declared
// thickness puts that space in its first commit (T390); without `reserves = yes` the compositor
// would not wait for the piece to start at all.
//
// From the declaration, not from a flag: `kit.reservingSurfaces` writes that line too, and `zones =`
// with those surfaces, for a piece that has several: the compositor waits for the space of each
// (T780). `kit.readsShellFeed` writes `feed = yes`, and the
// compositor hands that piece its feed to the shell's pieces (the focused window; T431). The
// command is always an argv launch (no shell), which a piece that gets the feed must be.
// `kit.drawsLock` writes `lock = yes` (T2218), `kit.drawsPersonalSetup` writes `personal_setup = yes`
// (T2964).
//
// The command it writes is `<launcher> start --app <installed> --bundle <installed>/<bundle>`.
// The compositor splits a command on blanks and runs it with no shell, so every path must be
// absolute and hold no blank: the command refuses otherwise, with the reason.
import { readDeclaration } from "./declaration.mjs";

/** The default program that starts an app on our image. */
export const DEFAULT_LAUNCHER = "/usr/bin/kit-react";

/** Why `p` cannot be a path in a piece's command, or undefined when it can. */
export function pathProblem(what, p) {
  if (typeof p !== "string" || p === "") return `${what} is missing`;
  if (!p.startsWith("/")) return `${what} ${JSON.stringify(p)} is not an absolute path`;
  if (/\s/.test(p)) return `${what} ${JSON.stringify(p)} holds a blank (the compositor splits the command on blanks)`;
  return undefined;
}

/**
 * The text of the piece's file for the app whose declaration is `decl` (readDeclaration). Throws,
 * with the reason, on an app that has a window, a bad name, order or path.
 */
export function shellPiece(decl, { name, installed, bundle = "dist/app.mjs", launcher = DEFAULT_LAUNCHER, order = 500, reserves = false }) {
  if (decl.hasWindow !== false) throw new Error(`the app has a window (kit.hasWindow is not false): only a piece of the desktop gets a shell piece`);
  if (typeof name !== "string" || !/^[A-Za-z0-9-]{1,64}$/.test(name)) throw new Error(`--name ${JSON.stringify(name)}: letters, digits and -, at most 64 (the shell surface's name)`);
  if (decl.drawsLock && reserves) throw new Error("--reserves: the piece that draws the locked screen keeps no space from windows (kit.drawsLock)");
  const o = Number(order);
  if (!Number.isInteger(o) || o < 0 || o > 999) throw new Error(`--order ${JSON.stringify(order)}: a whole number from 0 to 999`);
  const installedNoSlash = typeof installed === "string" ? installed.replace(/\/+$/, "") : installed;
  const bundlePath = typeof bundle === "string" && bundle.startsWith("/") ? bundle : `${installedNoSlash}/${bundle}`;
  for (const [what, p] of [["--launcher", launcher], ["--installed", installedNoSlash], ["the bundle", bundlePath]]) {
    const problem = pathProblem(what, p);
    if (problem) throw new Error(problem);
  }
  const who = decl.id ? `${decl.name ?? decl.id} (${decl.id})` : decl.name ?? name;
  return [
    `# ${who}: written by kit-react shell-piece from the app's package.json; do not edit.`,
    `command = ${launcher} start --app ${installedNoSlash} --bundle ${bundlePath}`,
    `order = ${o}`,
    ...(reserves || decl.reservingSurfaces ? ["reserves = yes"] : []),
    ...(decl.reservingSurfaces ? [`zones = ${decl.reservingSurfaces.map((s) => `${decl.id}.${s}`).join(" ")}`] : []),
    ...(decl.drawsLock ? ["lock = yes"] : []),
    ...(decl.drawsPersonalSetup ? ["personal_setup = yes"] : []),
    ...(decl.readsShellFeed ? ["feed = yes"] : []),
    ...(decl.readsShellFeed && decl.takesSystemKeys ? ["keys = system"] : []),
    ...(decl.readsShellFeed && decl.readsAppStates ? ["apps = yes"] : []),
    ...(decl.readsShellFeed && decl.locksScreen ? ["may_lock = yes"] : []),
    ...(decl.readsShellFeed && decl.ordersSessionEnd ? ["ends = yes"] : []),
    ...(decl.readsShellFeed && decl.restoresApps ? ["restores = yes"] : []),
    ...(decl.readsShellFeed && decl.showsAwakeApps ? ["awake = yes"] : []),
    ...(decl.readsShellFeed && decl.showsAppMenus ? ["app_menus = yes"] : []),
    ...(decl.readsShellFeed && decl.launcherSurface ? [`launcher = ${decl.id}.${decl.launcherSurface}`] : []),
    ...(decl.readsShellFeed && decl.switcherSurface ? [`switcher = ${decl.id}.${decl.switcherSurface}`] : []),
    ...(decl.readsShellFeed && decl.wordsSurface ? [`words = ${decl.id}.${decl.wordsSurface}`] : []),
    ...(decl.readsShellFeed && decl.dockSurface ? [`dock = ${decl.id}.${decl.dockSurface}`] : []),
    ...(decl.readsShellFeed && decl.areaSurface ? [`area = ${decl.id}.${decl.areaSurface}`] : []),
    ...(decl.readsShellFeed && decl.questionSurface ? [`questions = ${decl.id}.${decl.questionSurface}`] : []),
    ...(decl.readsShellFeed && decl.memorySurface ? [`memory = ${decl.id}.${decl.memorySurface}`] : []),
    ...(decl.readsShellFeed && decl.bannerSurface ? [`banners = ${decl.id}.${decl.bannerSurface}`] : []),
    ...(decl.menuSurface ? [`menu = ${decl.id}.${decl.menuSurface}`] : []),
    "",
  ].join("\n");
}

/** `kit-react shell-piece`: the app in `dir` (its package.json), the options of the command. */
export function shellPieceOf(dir, opts) {
  return shellPiece(readDeclaration(dir), opts);
}
