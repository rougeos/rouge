// What a `<Window>` says for the desktop to know it again (`id` and `isRestorable`, T426; src/window.tsx):
// its `id`, from the first render on, and nothing more unless it is not to be known. The reconciler is
// compiled with esbuild and runs against a fake native host, as in min-size.test.mjs.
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

// The lines of the framework's log, which goes to standard error in one write each.
const lines = [];
const write = fs.writeSync;
fs.writeSync = (fd, text, ...more) => (fd === 2 ? lines.push(String(text)) : write(fd, text, ...more));
syncBuiltinESMExports();

const batches = [];
globalThis.__kitHost = { connect() {}, apply(json) { batches.push(JSON.parse(json)); }, request: () => "null", dropBytes() {} };
process.env.KIT_RUNS_WITHOUT_WINDOW = "1";

/** The package as an app loads it: what each render says of a window, as its element has it. */
async function load(name, mode = "development") {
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
  const kit = await import(pathToFileURL(join(dir, `${name}.mjs`)).href);
  const says = async (props) => {
    batches.length = 0;
    lines.length = 0;
    kit.render(props && h(kit.Window, { onClose() {}, ...props }, h("view", {})));
    for (let i = 0; i < 20; i++) await new Promise((r) => setImmediate(r));
    return batches.flatMap((b) => b.ops).flatMap(([op, , a, b]) => {
      const said = op === "c" && a === "window" ? b.window : op === "u" ? a.window : undefined;
      return said ? [{ id: said.id, restorable: said.restorable }] : [];
    });
  };
  return { says };
}

const LATE = /<Window id>: another id than at its first render/;

test("a window says its id, and that it is not restorable where it is not", async () => {
  const { says } = await load("says");
  assert.deepEqual(await says({ id: "one", key: "a" }), [{ id: "one", restorable: undefined }]);
  assert.deepEqual(await says({ id: "one", key: "a", isRestorable: true }), [], "the default says nothing");
  assert.deepEqual(await says({ id: "two", key: "b", isRestorable: false }), [{ id: "two", restorable: false }]);
  assert.deepEqual(lines, []);
});

test("an id that comes late is said once in development, and never in a release build", async () => {
  const { says } = await load("late");
  await says({ key: "a" });
  assert.deepEqual(lines, []);
  await says({ key: "a", id: "late" });
  assert.equal(lines.filter((line) => LATE.test(line)).length, 1, lines.join(""));
  await says({ key: "a", id: "later" });
  assert.deepEqual(lines.filter((line) => LATE.test(line)), []);
  const release = await load("release", "production");
  await release.says({ key: "a" });
  await release.says({ key: "a", id: "late" });
  assert.deepEqual(lines.filter((line) => LATE.test(line)), []);
});
