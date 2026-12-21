#!/usr/bin/env node
// Run, develop and bundle a React app on the framework.
//
//   kit-react start [--bundle dist/app.mjs] [--size WxH] [--min-size WxH] [--title-bar shown|hidden] [--interface | --worker | --single] [-- backend flags]
//   kit-react dev   [--entry src/main.tsx] [--css src/app.css] [--size WxH] [--min-size WxH] [--title-bar shown|hidden]
//   kit-react build [--entry src/main.tsx] [--out dist/app.mjs] [--css src/app.css]
//   kit-react start --app DIR ...   start the app installed in DIR (its package.json), from anywhere
//   kit-react shell-piece --name NAME --installed DIR [--bundle dist/app.mjs] [--launcher PATH]
//                         [--order N] [--out FILE]
//                   the compositor's declaration of this app as a piece of the desktop
//                   (node/piece.mjs); written to FILE, or to standard output
//
// The app's JavaScript runs in a worker thread by default (D76); --interface runs it on the
// interface thread instead, an option that works on Linux (launch.mjs, docs/threads.md). --single (Linux only): one JavaScript context; needs the native module built against the
// patched renderer (patches/rune/README.md). Backend flags after `--` are passed through
// unchanged and are for diagnostics only. --title-bar hidden opens the window without its title
// bar, the app drawing its own (docs/protocol.md, "The window's title bar"). --min-size is the
// smallest the window may be made, in points (without it, the renderer's default).
const [cmd, ...argv] = process.argv.slice(2);
const dd = argv.indexOf("--");
const backendArgs = dd >= 0 ? argv.slice(dd + 1) : [];
const own = dd >= 0 ? argv.slice(0, dd) : argv;
const opt = (k, d) => { const i = own.indexOf(k); return i >= 0 ? own[i + 1] : d; };
const flag = (k) => own.includes(k);

switch (cmd) {
  case "start": {
    // An installed app is started from its own folder, where its declaration is.
    if (opt("--app")) process.chdir(opt("--app"));
    const { launch } = await import("./launch.mjs");
    await launch({ bundle: opt("--bundle", "dist/app.mjs"), size: opt("--size"), minSize: opt("--min-size"), titleBar: opt("--title-bar"), thread: flag("--interface") ? "interface" : flag("--worker") ? "worker" : flag("--single") ? "single" : undefined, backendArgs });
    break;
  }
  case "dev": {
    const { launch } = await import("./launch.mjs");
    await launch({ dev: opt("--entry", "src/main.tsx"), css: opt("--css", "src/app.css"), size: opt("--size"), minSize: opt("--min-size"), titleBar: opt("--title-bar"), backendArgs });
    break;
  }
  case "build": {
    const { bundle } = await import("./build.mjs");
    // An invalid declaration fails the build, not the start.
    (await import("./declaration.mjs")).readDeclaration();
    await bundle({ entry: opt("--entry", "src/main.tsx"), outfile: opt("--out", "dist/app.mjs"), css: opt("--css", "src/app.css") });
    break;
  }
  case "shell-piece": {
    const { shellPieceOf } = await import("./piece.mjs");
    let text;
    try {
      text = shellPieceOf(process.cwd(), { name: opt("--name"), installed: opt("--installed"), bundle: opt("--bundle"), launcher: opt("--launcher"), order: opt("--order") });
    } catch (e) {
      process.stderr.write(`kit-react shell-piece: ${e.message}\n`);
      process.exit(1);
    }
    if (opt("--out")) (await import("node:fs")).writeFileSync(opt("--out"), text);
    else process.stdout.write(text);
    break;
  }
  default:
    process.stderr.write("usage: kit-react start|dev|build|shell-piece [options] (see the top of this file)\n");
    process.exit(2);
}
