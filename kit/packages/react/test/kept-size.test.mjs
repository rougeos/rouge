// The size a `<Window>` is first shown at, and the one the person leaves it at (`initialSize` and
// `onResizeEnd`, T565): the first goes with the batch that carries the content, the second comes as
// the backend's `windowresized` to the window that is open. The reconciler is compiled with esbuild
// and runs against a fake native host, as in min-size.test.mjs.
import { test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { createElement as h } from "react";

mkdirSync(fileURLToPath(new URL("../node_modules", import.meta.url)), { recursive: true });
const dir = mkdtempSync(fileURLToPath(new URL("../node_modules/.test-", import.meta.url)));
process.on("exit", () => rmSync(dir, { recursive: true, force: true }));
const batches = [];
let tell;
globalThis.__kitHost = { connect(onEvent) { tell = onEvent; }, apply(json) { batches.push(JSON.parse(json)); }, request: () => "null", dropBytes() {} };
process.env.KIT_RUNS_WITHOUT_WINDOW = "1";
await build({
  entryPoints: [fileURLToPath(new URL("../src/index.ts", import.meta.url))],
  outfile: join(dir, "react.mjs"),
  bundle: true,
  platform: "node",
  format: "esm",
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
  logLevel: "error",
});
const kit = await import(pathToFileURL(join(dir, "react.mjs")).href);

const turns = async () => { for (let i = 0; i < 20; i++) await new Promise((r) => setImmediate(r)); };
const window = (initialSize, onResizeEnd, id = "a") => h(kit.Window, { key: id, onClose() {}, initialSize, onResizeEnd }, h("view", {}));
/** What a batch says of the window's first size, as its element has it: null for none. */
const saidOf = (batch) => batch.ops.flatMap(([op, , a, b]) => {
  const said = op === "c" && a === "window" ? b.window : op === "u" ? a.window : undefined;
  return said ? [said.first_size ?? null] : [];
});
/** The batches of one render that said something of the window. */
const sent = async (element) => {
  batches.length = 0;
  kit.render(element);
  await turns();
  return batches.filter((b) => saidOf(b).length);
};
const resized = async (width, height) => {
  tell(JSON.stringify({ t: "windowresized", width, height }));
  await turns();
};

test("the size goes with the batch that carries the content", async () => {
  const first = await sent(window({ width: 740, height: 520 }));
  assert.equal(first.length, 1);
  assert.deepEqual(saidOf(first[0]), [[740, 520]]);
  assert.ok(first[0].ops.some(([op, , kind]) => op === "c" && kind === "view"), "in the content's own batch");
});

test("the person's size is told to the handler of the last render, and the next window has its own", async () => {
  const told = [];
  await sent(window(undefined, (s) => told.push(["first", s])));
  await sent(window(undefined, (s) => told.push(["last", s])));
  await resized(700, 500);
  assert.deepEqual(told, [["last", { width: 700, height: 500 }]]);

  await sent(null);
  await resized(600, 400);
  assert.equal(told.length, 1, "no window is open");
  assert.deepEqual((await sent(window({ width: 700, height: 500 }, undefined, "b"))).flatMap(saidOf), [[700, 500]]);
  await resized(610, 410); // a window with no handler
  assert.deepEqual((await sent(window(undefined, undefined, "d"))).flatMap(saidOf), [null], "it goes with its window");
  await sent(null);
});

test("a handler that throws does not stop the next", async () => {
  let n = 0;
  await sent(window(undefined, () => { n++; if (n === 1) throw new Error("expected by the test"); }, "c"));
  await resized(500, 400);
  await resized(501, 401);
  assert.equal(n, 2);
});

test("a size the app gives goes with the window, again only when its value changes, and is not sent when it is none", async () => {
  const given = (size) => h(kit.Window, { key: "g", onClose() {}, size }, h("view", {}));
  const sizes = () => batches.flatMap((batch) => batch.ops.flatMap(([op, , a, b]) => {
    const said = op === "c" && a === "window" ? b.window : op === "u" ? a.window : undefined;
    return said ? [said.size ?? null] : [];
  }));
  await sent(given({ width: 440, height: 175 }));
  assert.deepEqual(sizes(), [[440, 175]]);
  await sent(given({ width: 440, height: 175 }));
  assert.deepEqual(sizes(), [], "a new object with the same numbers is no change");
  await sent(given({ width: 680, height: 480 }));
  assert.deepEqual(sizes(), [[680, 480]]);
  await sent(given({ width: 0, height: 480 }));
  assert.deepEqual(sizes(), [null], "what is no size counts as none");
  await sent(null);
});
