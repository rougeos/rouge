// A removed subtree leaves none of its host nodes behind (src/reconciler.ts, `forget`; T541). The
// fault this guards: only the removed subtree's root was taken out of the map that events are
// looked up in, so every descendant stayed reachable with its props (its handlers, a template
// list's records): about 4 MB a window's open and close in a kept app (T552's Files).
// The reconciler is compiled with esbuild and runs against a fake native host
// (`globalThis.__kitHost`): no window, no native module.
import { test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { queryObjects, setFlagsFromString } from "node:v8";
import { runInNewContext } from "node:vm";
import { createElement as h, useState } from "react";

// Inside the package (gitignored by node_modules), so `react` resolves from kit's node_modules.
mkdirSync(fileURLToPath(new URL("../node_modules", import.meta.url)), { recursive: true });
const dir = mkdtempSync(fileURLToPath(new URL("../node_modules/.test-", import.meta.url)));
await build({
  entryPoints: [fileURLToPath(new URL("../src/reconciler.ts", import.meta.url))],
  outfile: join(dir, "reconciler.mjs"),
  bundle: true,
  platform: "node",
  format: "esm",
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
  logLevel: "error",
});
process.on("exit", () => rmSync(dir, { recursive: true, force: true }));

globalThis.__kitHost = {
  connect() {},
  apply() {},
  request() { return "null"; },
  dropBytes() {},
};
const { render, stats, HostNode } = await import(pathToFileURL(join(dir, "reconciler.mjs")).href);

// React removes a subtree in its commit and visits each of its host nodes afterwards, in the
// passive effects it flushes after the commit: some turns of the event loop, more on a busy
// machine. So a test waits for the count it expects; the limit is only for giving up.
const GIVE_UP_MS = 30_000;
async function counts(expected, what = "the nodes in the map") {
  const end = performance.now() + GIVE_UP_MS;
  while (stats.nodes !== expected && performance.now() < end) await new Promise((r) => setImmediate(r));
  assert.equal(stats.nodes, expected, what);
}
setFlagsFromString("--expose-gc");
const gc = runInNewContext("gc");
const live = () => {
  gc();
  gc();
  return queryObjects(HostNode, { format: "count" });
};

// A page of rows, each a view holding a pressable view with its handler and a line of text: three
// levels under the removed subtree's root, as a window's content is.
const Page = () =>
  h("view", { id: "page" },
    Array.from({ length: 50 }, (_, i) =>
      h("view", { key: i },
        h("view", { onPress: () => i },
          h("text", null, `Row ${i}`)))));
/** The page's nodes: its root, and three a row. */
const PAGE = 1 + 50 * 3;
/** The nodes that stay: the app's view and its line of text. */
const KEPT = 2;

let setShown;
const App = () => {
  const [isShown, show] = useState(false);
  setShown = show;
  return h("view", { id: "kept" }, h("text", null, "kept"), isShown ? h(Page) : null);
};

test("a removed subtree's host nodes are all forgotten, its root and every descendant", async () => {
  render(h(App));
  await counts(KEPT, "the kept part is mounted");

  setShown(true);
  await counts(KEPT + PAGE, "the page's nodes are in the map while it is shown");

  setShown(false);
  await counts(KEPT, "the map is back to what it held before the page, exactly");
  assert.equal(live(), KEPT, "and no host node of the page is still alive");
});

test("thirty shows and removals leave the map where it started", async () => {
  for (let i = 0; i < 30; i++) {
    setShown(true);
    await counts(KEPT + PAGE);
    setShown(false);
    await counts(KEPT);
  }
  assert.equal(live(), KEPT);
});

test("unmounting the whole tree forgets every host node", async () => {
  render(null);
  await counts(0);
  assert.equal(live(), 0);
});
