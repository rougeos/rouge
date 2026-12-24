// The size a `<Window>` gives its content (`initialContentSize`, T668; src/reconciler.ts,
// contentSizeNow): sent with the batch that carries the content, again when it changes, as none
// when the window goes; not at all under a start's own `--size`; and what is not a size is said
// once and counts as none. The reconciler is compiled with esbuild and runs against a fake native
// host, as in early-close.test.mjs.
import { test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import fs, { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { syncBuiltinESMExports } from "node:module";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { createElement as h } from "react";

mkdirSync(fileURLToPath(new URL("../node_modules", import.meta.url)), { recursive: true });
const dir = mkdtempSync(fileURLToPath(new URL("../node_modules/.test-", import.meta.url)));
process.on("exit", () => rmSync(dir, { recursive: true, force: true }));
// The package's log writes to the process's standard error (platform.ts, log): its lines about the
// size are kept here.
const lines = [];
const writeSync = fs.writeSync;
fs.writeSync = (fd, text, ...rest) => (fd === 2 && String(text).includes("initialContentSize") ? lines.push(String(text)) : writeSync(fd, text, ...rest));
syncBuiltinESMExports();

const batches = [];
globalThis.__kitHost = { connect() {}, apply(json) { batches.push(JSON.parse(json)); }, request: () => "null", dropBytes() {} };

/** The package as an app loads it, with a thread's window of its own. */
async function load(name, { mode = "development", env = {} } = {}) {
  await build({
    entryPoints: [fileURLToPath(new URL("../src/index.ts", import.meta.url))],
    outfile: join(dir, `${name}.mjs`),
    bundle: true,
    platform: "node",
    format: "esm",
    define: { "process.env.NODE_ENV": JSON.stringify(mode) },
    external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
    logLevel: "error",
  });
  delete globalThis.__kitWindow;
  Object.assign(process.env, { KIT_RUNS_WITHOUT_WINDOW: "1" }, env);
  const kit = await import(pathToFileURL(join(dir, `${name}.mjs`)).href);
  for (const k of Object.keys(env)) delete process.env[k];
  const window = (initialContentSize, id = "a") => h(kit.Window, { key: id, onClose() {}, initialContentSize }, h("view", {}));
  /** What the batches of one render said of the size: each `content_size` sent, in order. */
  const sent = async (element) => {
    batches.length = 0;
    kit.render(element);
    for (let i = 0; i < 20; i++) await new Promise((r) => setImmediate(r));
    return batches.filter((b) => "content_size" in b);
  };
  return { window, sent };
}

test("the size goes with the batch that carries the content, then only when it changes", async () => {
  const { window, sent } = await load("sent");
  const first = await sent(window({ width: 864, height: 540 }));
  assert.equal(first.length, 1);
  assert.deepEqual(first[0].content_size, { width: 864, height: 540 });
  assert.ok(first[0].ops.length > 0, "in the content's own batch");
  assert.equal(first[0].tells_late_size, true, "in development");
  assert.deepEqual(await sent(window({ width: 864, height: 540 })), [], "the same size in a new object");
  assert.deepEqual((await sent(window({ width: 864, height: 540, isProportional: true }))).map((b) => b.content_size), [{ width: 864, height: 540, is_proportional: true }]);
  assert.deepEqual((await sent(window(undefined))).map((b) => b.content_size), [null]);
});

test("a window that goes takes its size with it", async () => {
  const { window, sent } = await load("gone");
  await sent(window({ width: 864, height: 540 }));
  assert.deepEqual((await sent(null)).map((b) => b.content_size), [null]);
  assert.deepEqual(await sent(window(undefined, "b")), [], "the next gives none");
});

test("what is not a size is said once and counts as none", async () => {
  const { window, sent } = await load("bad");
  lines.length = 0;
  for (const bad of [{ width: 0, height: 540 }, { width: 864, height: -1 }, { width: Number.NaN, height: 1 }, { width: 1, height: Number.POSITIVE_INFINITY }]) {
    assert.deepEqual(await sent(window(bad)), [], JSON.stringify(bad));
  }
  assert.equal(lines.length, 1, lines.join(""));
  assert.match(lines[0], /0 by 540 is not a size/);
});

test("a start's own --size wins, and a release build says nothing of a late one", async () => {
  const asked = await load("asked", { env: { KIT_SIZE_ASKED: "1" } });
  assert.deepEqual(await asked.sent(asked.window({ width: 864, height: 540 })), []);
  const release = await load("release", { mode: "production" });
  const [batch] = await release.sent(release.window({ width: 864, height: 540 }));
  assert.deepEqual(batch.content_size, { width: 864, height: 540 });
  assert.equal("tells_late_size" in batch, false);
});
