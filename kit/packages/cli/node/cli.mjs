#!/usr/bin/env node
// Run, develop and bundle a React app on the framework.
//
//   kit-react start [--bundle dist/app.mjs] [--size WxH] [--title-bar shown|hidden] [--interface | --worker | --single] [--windowless] [--from-bus] [--open PATH ...] [--new-instance] [-- backend flags | --files PATH... | --uris URI-OR-PATH...]
//   kit-react dev   [--entry src/main.tsx] [--css src/app.css] [--size WxH] [--title-bar shown|hidden]
//                   under the id <id>.Devel, with data and cache folders of its own (node/dev-folders.mjs)
//   kit-react build [--entry src/main.tsx] [--out dist/app.mjs] [--css src/app.css]
//   kit-react start --app DIR ...   start the app installed in DIR (its package.json), from anywhere
//   kit-react intl extract | check [--release] [--all] | add LANGUAGE | todo LANGUAGE [--json]
//                   the translation files of the package in this folder (node/intl.mjs)
//   kit-react create FOLDER --id ID --name NAME
//                   a new app in FOLDER, copied from the template app (node/create.mjs,
//                   docs/making-an-app.md)
//   kit-react shell-piece --name NAME --installed DIR [--bundle dist/app.mjs] [--launcher PATH]
//                         [--order N] [--reserves] [--out FILE]
//                   the compositor's declaration of this app as a piece of the desktop
//                   (node/piece.mjs); written to FILE, or to standard output
//   kit-react service-files --installed DIR [--bundle dist/app.mjs] [--launcher PATH] --out DIR
//                   the app's desktop entry, its bus service file, its user unit and its icon
//                   (node/service-files.mjs), written under the --out folder
//   kit-react package --framework FILE --arch x86_64|aarch64 --out DIR [--id ID]
//                     [--helper FILE --helper-licenses DIR]
//                   the folder this app's Flatpak is made from (node/package.mjs), built,
//                   checked against its declaration and written in the new folder DIR; --id,
//                   another id than the app's own, for a trial build; --helper, the program that
//                   kit.helper declares, compiled for that architecture, and the folder of its licenses
//
//   did-not-start   run by an app's unit as it stops, never by hand (did-not-start.mjs)
//
// The app's JavaScript runs in a worker thread by default (D76); --interface runs it on the
// interface thread instead, an option that works on Linux (launch.mjs, docs/threads.md). --single (Linux only): one JavaScript context; needs the native module built against the
// patched renderer (patches/rune/README.md). Backend flags after `--` are passed through
// unchanged and are for diagnostics only. An app states its window's first size and its title bar
// in its package.json (kit.size, kit.titleBar); --size and --title-bar override them, for
// development (--title-bar hidden: the window without its title bar, the app drawing its own,
// docs/protocol.md, "The window's title bar"). --windowless starts
// an app that runs without a window (kit.runsWithoutWindow) with none: it opens one when it
// wants (docs/app-structure.md, "An app that runs without a window"). An app with an id is one
// process (Linux): a start while it runs hands it its launch (show the app, or --open these files
// or folders, repeatable) and ends; --new-instance, for tests and development only, starts a
// process of its own that owns nothing (docs/app-structure.md, "Launches").
// --uris is the same, but takes addresses too (open-paths.mjs).
// --files, the last of a start's own flags: every argument after it is a path to open, none
// included (a desktop entry's %F; open-paths.mjs).
const [cmd, ...argv] = process.argv.slice(2);
// Read once, with the one table of options that take a value (open-paths.mjs, readArgs): a value
// is never read as an option.
const { readArgs } = await import("./open-paths.mjs");
const { items, end, files, areUris, backendArgs } = readArgs(argv);
const own = argv.slice(0, end);
const opt = (k, d) => { const it = items.find((x) => x.name === k); return it ? it.value : d; };
const flag = (k) => items.some((x) => x.name === k);

// A start that cannot begin (no such folder, a bundle that cannot be read, an invalid
// declaration) ends with one line and a failing code (T384).
const startFailed = (e) => {
  process.stderr.write(`kit-react ${cmd}: ${e.message}\n`);
  process.exit(1);
};

switch (cmd) {
  case "start": {
    // An installed app is started from its own folder, where its declaration is.
    const { launch } = await import("./launch.mjs");
    const { checkAppFolder, openPaths, startBytes } = await import("./open-paths.mjs");
    try {
      // Against the folder the start was made in, before --app's: the bus's paths, nothing folded.
      const open = openPaths(own, process.cwd(), files, () => startBytes(argv), areUris);
      checkAppFolder(own, process.cwd());
      if (opt("--app")) process.chdir(opt("--app"));
      await launch({ bundle: opt("--bundle", "dist/app.mjs"), size: opt("--size"), titleBar: opt("--title-bar"), windowless: flag("--windowless"), fromBus: flag("--from-bus"), open, newInstance: flag("--new-instance"), thread: flag("--interface") ? "interface" : flag("--worker") ? "worker" : flag("--single") ? "single" : undefined, backendArgs });
    } catch (e) {
      startFailed(e);
    }
    break;
  }
  case "dev": {
    const { launch } = await import("./launch.mjs");
    try {
      await launch({ dev: opt("--entry", "src/main.tsx"), css: opt("--css", "src/app.css"), size: opt("--size"), titleBar: opt("--title-bar"), backendArgs });
    } catch (e) {
      startFailed(e);
    }
    break;
  }
  case "build": {
    const { bundle } = await import("./build.mjs");
    // An invalid declaration fails the build, not the start.
    const { APP_ID_NAMESPACE, readDeclaration } = await import("./declaration.mjs");
    const { id } = readDeclaration();
    // Said here alone, where an app is made: a trial package's id is outside on purpose (T883),
    // and every start of it reads the declaration again.
    if (id && !id.startsWith(`${APP_ID_NAMESPACE}.`)) process.stderr.write(`kit-react build: kit.id ${id} is outside ${APP_ID_NAMESPACE}, our apps' namespace\n`);
    await bundle({ entry: opt("--entry", "src/main.tsx"), outfile: opt("--out", "dist/app.mjs"), css: opt("--css", "src/app.css") });
    break;
  }
  case "intl": {
    // In build.mjs, which the launcher leaves out: it parses the app's code.
    const { intlCommand } = await import("./build.mjs");
    process.exitCode = intlCommand(argv);
    break;
  }
  case "create": {
    const { createApp, APPS } = await import("./create.mjs");
    const { dirname } = await import("node:path");
    const folder = own[0] && !own[0].startsWith("--") ? own[0] : undefined;
    try {
      const dir = createApp({ folder, id: opt("--id"), name: opt("--name") });
      // A folder of apps/ is a package of the root's workspace: in the lock once installed.
      const install = dirname(dir) === APPS ? "tools/yarn install at the repository's root (adds it to the lock); then in" : "In";
      process.stdout.write(`Created ${opt("--name")} (${opt("--id")}) in ${folder}. ${install} that folder: kit-react build, then kit-react start --bundle dist/app.mjs; kit-react dev for hot reload (kit/docs/making-an-app.md).\n`);
    } catch (e) {
      process.stderr.write(`kit-react create: ${e.message}\n`);
      process.exit(1);
    }
    break;
  }
  case "shell-piece": {
    const { shellPieceOf } = await import("./piece.mjs");
    let text;
    try {
      text = shellPieceOf(process.cwd(), { name: opt("--name"), installed: opt("--installed"), bundle: opt("--bundle"), launcher: opt("--launcher"), order: opt("--order"), reserves: flag("--reserves") });
    } catch (e) {
      process.stderr.write(`kit-react shell-piece: ${e.message}\n`);
      process.exit(1);
    }
    if (opt("--out")) (await import("node:fs")).writeFileSync(opt("--out"), text);
    else process.stdout.write(text);
    break;
  }
  case "service-files": {
    const { writeServiceFiles } = await import("./service-files.mjs");
    try {
      const written = writeServiceFiles(process.cwd(), opt("--out"), { installed: opt("--installed"), bundle: opt("--bundle"), launcher: opt("--launcher") });
      process.stdout.write(written.join("\n") + "\n");
    } catch (e) {
      process.stderr.write(`kit-react service-files: ${e.message}\n`);
      process.exit(1);
    }
    break;
  }
  case "did-not-start": {
    (await import("./did-not-start.mjs")).didNotStart(argv[0]);
    break;
  }
  case "package": {
    const { packageApp } = await import("./package.mjs");
    // Given with nothing after it, it is refused as empty, never read as not given.
    const given = (name) => { const it = items.find((x) => x.name === name); return it && (it.value ?? ""); };
    try {
      const id = await packageApp({ dir: process.cwd(), out: opt("--out"), framework: opt("--framework"), arch: opt("--arch"), id: given("--id"), helper: given("--helper"), helperLicenses: given("--helper-licenses") });
      process.stdout.write(`${opt("--out")}: the package of ${id} for ${opt("--arch")}\n`);
    } catch (e) {
      process.stderr.write(`kit-react package: ${e.message}\n`);
      process.exit(1);
    }
    break;
  }
  default:
    process.stderr.write("usage: kit-react start|dev|build|intl|create|shell-piece|service-files|package [options] (see the top of this file)\n");
    process.exit(2);
}
