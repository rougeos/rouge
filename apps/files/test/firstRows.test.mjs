import assert from "node:assert/strict";
import fs from "node:fs";
import promises, { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { syncBuiltinESMExports } from "node:module";
import { join } from "node:path";
import { test } from "node:test";
import { setImmediate as turn, setTimeout as delay } from "node:timers/promises";
import { fileURLToPath, pathToFileURL } from "node:url";
import { styleCompilerEsbuild } from "@rouge-kit/style/plugins";
import { build } from "esbuild";
import { DETAIL_BATCH } from "../src/folderReading.ts";
import { drawOwnSvg } from "./iconHost.mjs";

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
        export { FilesWindows } from "./src/windowState.ts";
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
  const { startFiles, FilesWindows, LiveDb } = await import(pathToFileURL(bundle).href);
  await mkdir(home);
  const names = Array.from({ length: 80 }, (_, i) => "File-" + i);
  for (const name of [".first", ...names]) await writeFile(join(home, name), "a");
  t.mock.method(fs, "watch", (path, options, notify) => {
    // The listing's watch, not the one on the account's standard folders.
    if (String(path).startsWith(home)) changed = notify;
    return { close() {}, on() {} };
  });
  const lstat = promises.lstat;
  let reads = 0;
  t.mock.method(promises, "lstat", async (path, options) => {
    const info = await lstat(path, options);
    // Only the rows' readings: the window also watches the account's standard folders.
    if (Buffer.isBuffer(path) && path.toString().startsWith(home)) {
      reads++;
      if (gate) {
        stalled = true;
        await gate.promise;
      }
    }
    return info;
  });
  syncBuiltinESMExports();
  let window, list, records = [], visible = 20;
  const frames = [];
  globalThis.__kitHost = {
    drawOwnSvg,
    connect(listener) { send = event => listener(JSON.stringify(event)); },
    request() { return "null"; },
    dropBytes() {},
    apply(batch) {
      for (const [op, id, start, count, items] of JSON.parse(batch).ops) {
        if (op === "c" && start === "window") window = id;
        if (op === "rd" && (id === list || items.some(item => item.key === names[0]))) {
          list = id;
          records.splice(start, count, ...items);
          frames.push(records.slice(0, visible).map(({ c0, c1, c2, c3 }) => [c0, c1, c2, c3]));
        }
      }
    },
  };
  const db = await LiveDb.open(":memory:");
  const session = await startFiles(home, db);
  // Freeze the opening and busy timers while real file operations complete.
  // The test's own bounded waits still use the real clock.
  const pause = delay;
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const until = async ready => {
    for (let i = 0; !ready() && i < 200; i++) await pause(5);
    assert.ok(ready());
  };
  const observe = t.mock.method(session.cache, "observeDetails");
  const open = async key => {
    frames.length = 0;
    records = [];
    reads = 0;
    const before = observe.mock.callCount();
    const opening = session.open(key);
    if (gate) {
      // A previous visit can still hold the read. Wait for this visit's
      // observations before advancing its deadline.
      await until(() => stalled && observe.mock.callCount() > before);
      const opened = opening.then(() => true);
      t.mock.timers.tick(15);
      assert.equal(await Promise.race([opened, turn(false)]), false, "opened before 16 ms");
      assert.equal(frames.length, 0);
      t.mock.timers.tick(1);
      assert.equal(await Promise.race([opened, turn(false)]), true, "still waiting at 16 ms");
    }
    await opening;
    await until(() => frames.length);
    send({ t: "range", id: list, first: 0, last: visible });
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
    t.mock.timers.tick(25);
    await turn();
    for (const frame of frames) assert.deepEqual(frame, first);
    assert.equal(reads, DETAIL_BATCH);
    close();
  }

  gate = Promise.withResolvers();
  const first = await open();
  assert.ok(stalled);
  assert.deepEqual(first[0].slice(0, 3), [".next", "", ""]);
  // The busy delay starts with the read, 16 ms before opening.
  t.mock.timers.tick(99 - 16);
  await turn();
  assert.equal(records[0].c2, "");
  t.mock.timers.tick(1);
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
  gate = undefined;
  await until(() => records[0].c2 === "5 bytes");
  assert.ok(!frames.some(frame => frame[0]?.[2] === "3 bytes"));
  close();

  // Capture one row beyond the estimate.
  observe.mock.restore();
  const windows = new FilesWindows(db);
  t.mock.method(session.cache, "observeDetails", (_path, _listing, _row, receive) => {
    receive({ mtimeNs: 1n, size: 1n });
    return () => {};
  });
  for (const [height, count] of [[600, 24], [1000, 42], [2200, 64]]) {
    const key = windows.create();
    windows.save(key, { path: "", selected: [], direction: "descending" });
    windows.resize(key, { width: 980, height });
    visible = count + 1;
    const rows = await open(key);
    assert.deepEqual(rows.map(row => row[0]), names.slice(-visible).reverse());
    assert.ok(rows.slice(0, count).every(row => row[2] === "1 byte"));
    assert.equal(rows[count][2], "");
    close();
  }
});
