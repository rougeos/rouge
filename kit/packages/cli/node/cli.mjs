#!/usr/bin/env node
// Run, develop and bundle a React app on the framework.
//
//   kit-react start [--bundle dist/app.mjs] [--size WxH] [--title-bar shown|hidden] [--interface | --worker | --single] [-- backend flags]
//   kit-react dev   [--entry src/main.tsx] [--css src/app.css] [--size WxH] [--title-bar shown|hidden]
//   kit-react build [--entry src/main.tsx] [--out dist/app.mjs] [--css src/app.css]
//
// The app's JavaScript runs in a worker thread by default (D76); --interface runs it on the
// interface thread instead, an option that works on Linux (launch.mjs, docs/threads.md). --single (Linux only): one JavaScript context; needs the native module built against the
// patched renderer (patches/rune/README.md). Backend flags after `--` are passed through
// unchanged and are for diagnostics only. --title-bar hidden opens the window without its title
// bar, the app drawing its own (docs/protocol.md, "The window's title bar").
const [cmd, ...argv] = process.argv.slice(2);
const dd = argv.indexOf("--");
const backendArgs = dd >= 0 ? argv.slice(dd + 1) : [];
const own = dd >= 0 ? argv.slice(0, dd) : argv;
const opt = (k, d) => { const i = own.indexOf(k); return i >= 0 ? own[i + 1] : d; };
const flag = (k) => own.includes(k);

switch (cmd) {
  case "start": {
    const { launch } = await import("./launch.mjs");
    await launch({ bundle: opt("--bundle", "dist/app.mjs"), size: opt("--size"), titleBar: opt("--title-bar"), thread: flag("--interface") ? "interface" : flag("--worker") ? "worker" : flag("--single") ? "single" : undefined, backendArgs });
    break;
  }
  case "dev": {
    const { launch } = await import("./launch.mjs");
    await launch({ dev: opt("--entry", "src/main.tsx"), css: opt("--css", "src/app.css"), size: opt("--size"), titleBar: opt("--title-bar"), backendArgs });
    break;
  }
  case "build": {
    const { bundle } = await import("./build.mjs");
    // An invalid declaration fails the build, not the start.
    (await import("./declaration.mjs")).readDeclaration();
    await bundle({ entry: opt("--entry", "src/main.tsx"), outfile: opt("--out", "dist/app.mjs"), css: opt("--css", "src/app.css") });
    break;
  }
  default:
    process.stderr.write("usage: kit-react start|dev|build [options] (see the top of this file)\n");
    process.exit(2);
}
