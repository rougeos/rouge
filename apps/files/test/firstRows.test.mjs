import assert from "node:assert/strict";
import fs from "node:fs";
import promises, { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { syncBuiltinESMExports } from "node:module";
import { join } from "node:path";
import { test } from "node:test";
import { setTimeout as delay } from "node:timers/promises";
import { fileURLToPath, pathToFileURL } from "node:url";
import { styleCompilerEsbuild } from "@rouge-kit/style/plugins";
import { build } from "esbuild";
import { DETAIL_BATCH } from "../src/folderReading.ts";

// Capture the real Table records sent to Kit before reporting any viewport.
// Control the watch so a same-turn rename always races its notification.
test("List opens with the first details and gives a stalled read only a short head start", async t => {
  const app = fileURLToPath(new URL("..", import.meta.url));
  const root = join(app, "../../build");
  await mkdir(root, { recursive: true });
  const dir = await mkdtemp(join(root, "files-first-"));
  const home = join(dir, "Home");
  const bundle = join(dir, "first.mjs");
  const previous = globalThis.__kitHost;
  let send, changed, gate, stalled;
  t.after(async () => {
    gate?.resolve();
    send?.({ t: "closing", reason: "quit" });
    globalThis.__kitHost = previous;
    t.mock.restoreAll();
    syncBuiltinESMExports();
    await rm(dir, { recursive: true, force: true });
  });
  await build({
    stdin: {
      contents: `export { startFiles } from "./src/startFiles.tsx";
        export { LiveDb } from "@rouge-kit/live-query";`,
      resolveDir: app,
    },
    outfile: bundle,
    platform: "node",
    format: "esm",
    jsx: "automatic",
    jsxImportSource: "@rouge-kit/react",
    bundle: true,
    external: ["react", "react/*", "bun:*"],
    banner: { js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
    plugins: [styleCompilerEsbuild()],
  });
  const { startFiles, LiveDb } = await import(pathToFileURL(bundle).href);
  await mkdir(home);
  const names = Array.from({ length: 40 }, (_, i) => "File-" + i);
  for (const name of [".first", ...names]) await writeFile(join(home, name), "a");
  t.mock.method(fs, "watch", (_, options, notify) => {
    changed = notify;
    return { close() {}, on() {} };
  });
  const lstat = promises.lstat;
  let reads = 0;
  t.mock.method(promises, "lstat", async (path, options) => {
    const info = await lstat(path, options);
    if (Buffer.isBuffer(path)) {
      reads++;
      if (gate) {
        stalled = true;
        await gate.promise;
      }
    }
    return info;
  });
  syncBuiltinESMExports();
  let window, list, records = [];
  const frames = [];
  globalThis.__kitHost = {
    connect(listener) { send = event => listener(JSON.stringify(event)); },
    request() { return "null"; },
    dropBytes() {},
    apply(batch) {
      for (const [op, id, start, count, items] of JSON.parse(batch).ops) {
        if (op === "c" && start === "window") window = id;
        if (op === "rd" && (id === list || items.some(item => item.key === names[0]))) {
          list = id;
          records.splice(start, count, ...items);
          frames.push(records.slice(0, 20).map(({ c0, c1, c2, c3 }) => [c0, c1, c2, c3]));
        }
      }
    },
  };
  const session = await startFiles(home, await LiveDb.open(":memory:"));
  const until = async ready => {
    for (let i = 0; !ready() && i < 200; i++) await delay(5);
    assert.ok(ready());
  };
  const open = async () => {
    frames.length = 0;
    records = [];
    reads = 0;
    await session.open();
    await until(() => frames.length);
    send({ t: "range", id: list, first: 0, last: 20 });
    return frames[0];
  };
  const close = () => send({ t: "windowclosed", root: window });
  for (const [marker, bytes] of [[".first", "1 byte"], [".first", "3 bytes"], [".next", "3 bytes"]]) {
    if (marker === ".next") fs.renameSync(join(home, ".first"), join(home, marker));
    else if (bytes === "3 bytes") await writeFile(join(home, marker), "abc");
    const first = await open();
    assert.deepEqual(first.map(row => row[0]), [marker, ...names.slice(0, 19)]);
    assert.equal(first[0][2], bytes);
    assert.ok(first.every(([, date]) => date && date !== "…" && date !== "Unknown"));
    assert.ok(first.slice(1).every(([, , size]) => size === "1 byte"));
    await delay(25);
    for (const frame of frames) assert.deepEqual(frame, first);
    assert.equal(reads, DETAIL_BATCH);
    close();
  }

  gate = Promise.withResolvers();
  const first = await open();
  assert.ok(stalled);
  assert.deepEqual(first[0].slice(0, 3), [".next", "", ""]);
  await until(() => records[0].c2 === "…");
  gate.resolve();
  gate = undefined;
  await until(() => records[0].c2 === "3 bytes");
  close();

  // Retire a held batch, open the same listing again and then replace it.
  // Even unchanged rows have to belong to the new listing.
  gate = Promise.withResolvers();
  stalled = false;
  await open();
  assert.ok(stalled);
  close();
  await writeFile(join(home, ".next"), "today");
  await open();
  fs.renameSync(join(home, ".next"), join(home, ".last"));
  changed("rename", ".next");
  await until(() => records[0].c0 === ".last");
  gate.resolve();
  await until(() => records[0].c2 === "5 bytes");
  assert.ok(!frames.some(frame => frame[0]?.[2] === "3 bytes"));
  close();
});
