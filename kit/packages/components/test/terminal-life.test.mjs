// How long a native terminal lives: as long as the component of its `useTerminal`, with a view or
// without one (docs/terminal.md). React, the hook and the view run as an app's do, over the native
// module's terminal calls; a terminal's thread is counted where the system names it (Linux). No
// window: what a view asks of the tree goes nowhere.
import assert from "node:assert/strict";
import { afterEach, test } from "node:test";
import { build } from "esbuild";
import { mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync } from "node:fs";
import { createRequire } from "node:module";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { createElement as h, StrictMode } from "react";
import { addonPath } from "../../react/node/addon.mjs";

mkdirSync(fileURLToPath(new URL("../node_modules", import.meta.url)), { recursive: true });
const dir = mkdtempSync(fileURLToPath(new URL("../node_modules/.test-", import.meta.url)));
await build({
  stdin: {
    contents: `export { render } from "../../react/src/index.ts";
      export { useTerminal } from "../src/useTerminal.ts";
      export { TerminalView } from "../src/terminalView.tsx";`,
    resolveDir: fileURLToPath(new URL(".", import.meta.url)),
    loader: "ts",
  },
  outfile: join(dir, "terminal.mjs"),
  bundle: true,
  platform: "node",
  format: "esm",
  jsx: "automatic",
  jsxImportSource: "react",
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
  logLevel: "error",
});
process.on("exit", () => rmSync(dir, { recursive: true, force: true }));

const native = createRequire(import.meta.url)(addonPath());
let open = 0;
/** How often a view has gone. */
let gone = 0;
globalThis.__kitHost = {
  connect() {},
  apply() {},
  request() { return "null"; },
  dropBytes() {},
  terminalOpen: (source, onNews) => (open++, native.terminalOpen(source, onNews)),
  terminalClose: id => (open--, native.terminalClose(id)),
  terminalShown: (id, isShown) => ((gone += isShown ? 0 : 1), native.terminalShown(id, isShown)),
  ...Object.fromEntries(["terminalWrite", "terminalReset", "terminalGoLive", "terminalSetSize", "terminalAnswered", "terminalAct"].map(name => [name, (...given) => native[name](...given)])),
};
const { render, useTerminal, TerminalView } = await import(pathToFileURL(join(dir, "terminal.mjs")).href);

/** The terminals' threads that run now; undefined where the system does not say. */
function threads() {
  if (process.platform !== "linux") {
    return undefined;
  }
  return readdirSync("/proc/self/task").filter(task => {
    try {
      return readFileSync(`/proc/self/task/${task}/comm`, "utf8").trim() === "kit-terminal";
    } catch {
      return false;
    }
  }).length;
}

/** Waits for `count` terminals, open and running. */
async function terminals(count) {
  const end = performance.now() + 20_000;
  while ((open !== count || (threads() ?? count) !== count) && performance.now() < end) {
    await new Promise(resolve => setTimeout(resolve, 5));
  }
  assert.deepEqual([open, threads() ?? count], [count, count]);
}

const nothing = () => {};
const written = async () => "written";
let handle;
const App = ({ isShown }) => {
  const terminal = useTerminal();
  handle = terminal;
  return isShown ? h(TerminalView, { terminal, label: "Terminal", onInput: written, onResize: written, onInputRefused: nothing, onTitleChange: nothing, onBell: nothing, onOpenLink: nothing }) : null;
};

// A case that failed leaves nothing mounted for the next.
afterEach(() => render(null));

for (const [mode, wrap, again] of [["as it ships", app => app, 0], ["with React's second run of effects", app => h(StrictMode, null, app), 1]]) {
  test(`a terminal lives as long as its hook, ${mode}`, async () => {
    const before = gone;
    render(wrap(h(App, { isShown: true })));
    await terminals(1);
    // That React did take the view and the hook away once and bring them back.
    assert.equal(gone - before, again);
    render(wrap(h(App, { isShown: false })));
    // Long enough for an end that was put off.
    await new Promise(resolve => setTimeout(resolve, 20));
    await terminals(1);
    render(wrap(h(App, { isShown: true })));
    await terminals(1);
    render(null);
    await terminals(0);
  });

  test(`a handle that no view ever showed frees its terminal with its hook, ${mode}`, async () => {
    render(wrap(h(App, { isShown: false })));
    await new Promise(resolve => setTimeout(resolve, 20));
    await terminals(0);
    await handle.write(new TextEncoder().encode("p kept\n"));
    await terminals(1);
    const before = handle;
    render(null);
    await terminals(0);
    await before.write(new Uint8Array([1]));
    before.reset();
    await terminals(0);
  });
}
