// Keep Files, Kit's reconciler and the store together. The producer and the
// window host are controlled. No source or destination is opened by a job.
import assert from "node:assert/strict";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { test } from "node:test";
import { setTimeout as delay } from "node:timers/promises";
import { fileURLToPath, pathToFileURL } from "node:url";
import { styleCompilerEsbuild } from "@rouge-kit/style/plugins";
import { build } from "esbuild";
import { drawOwnSvg } from "./iconHost.mjs";

async function transferHost(t, identify) {
  const app = fileURLToPath(new URL("..", import.meta.url));
  const root = join(app, "../../build");
  await mkdir(root, { recursive: true });
  const dir = await mkdtemp(join(root, "files-transfers-"));
  const home = join(dir, "Home");
  const bundle = join(dir, "transfers.mjs");
  const previous = globalThis.__kitHost;
  let send;
  t.after(async () => {
    send?.({ t: "closing", reason: "quit" });
    globalThis.__kitHost = previous;
    delete globalThis.__kitWindow;
    delete globalThis.__kitSurfaces;
    delete globalThis.__kitInput;
    delete globalThis.__kitDisplayScale;
    await rm(dir, { recursive: true, force: true });
  });
  await mkdir(join(home, "Work", "Archive"), { recursive: true });
  const destination = join(home, "Work", "Report.pdf");
  await writeFile(destination, "existing");
  await writeFile(join(home, "Report.pdf"), "source");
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
    plugins: [styleCompilerEsbuild(), {
      name: "standard-folders",
      setup(b) {
        b.onResolve({ filter: /^@rouge-kit\/system$/ }, ({ importer }) =>
          importer.endsWith("/useStandardFolders.ts") ? { path: "roles", namespace: "test" } : undefined);
        b.onLoad({ filter: /.*/, namespace: "test" }, () => ({
          contents: `export const folders = { standard: {} };
            export const useSystemValue = () => ({ kind: "value", value: {} });`,
        }));
      },
    }],
  });
  const { startFiles, LiveDb } = await import(pathToFileURL(bundle).href);
  const ops = [];
  const requests = [];
  globalThis.__kitHost = {
    drawOwnSvg,
    isCommandLogo() { return true; },
    connect(listener) { send = event => listener(JSON.stringify(event)); },
    apply(batch) { ops.push(...JSON.parse(batch).ops); },
    request(json) { requests.push(JSON.parse(json)); return "null"; },
    dropBytes() {},
  };
  const db = await LiveDb.open(":memory:");
  const session = await startFiles(home, db, undefined, identify);
  const queue = session.cache.transfers;
  const calls = [];
  t.mock.method(queue, "produce", (request, { signal, onProgress }) => {
    const work = Promise.withResolvers();
    calls.push({
      request, signal, finish: work.resolve,
      write: (completedBytes, phase = "copying") => onProgress({ phase, completedBytes, totalBytes: 1000 }),
    });
    return work.promise;
  });
  const start = (name, operation = "copy", source = "") => queue.enqueue({ name, operation, source, destination: "Work" }, {
    sourceParent: Uint8Array.of(1), destinationParent: Uint8Array.of(2), item: Uint8Array.of(3),
  });
  const until = async ready => {
    for (let i = 0; !ready() && i < 250; i++) await delay(10);
    assert.ok(ready(), String(ready));
  };
  const created = id => ops.findLast(op => op[0] === "c" && op[3].id === id);
  const removed = id => ops.some(op => op[0] === "d" && op[2] === id);
  const windows = () => ops.filter(op => op[0] === "c" && op[2] === "window" && !removed(op[1]));
  const group = () => windows().find(op => op[3].window.id === "transfers")?.[1];
  const browser = () => windows().find(op => op[3].window.id !== "transfers")?.[1];
  const property = (id, key) => {
    const latest = ops.findLast(op => op[1] === id && (op[0] === "c" || (op[0] === "u" && key in op[2])));
    return latest && (latest[0] === "c" ? latest[3] : latest[2])[key];
  };
  const frame = () => property(group(), "window");
  const text = value => ops.some(op => {
    const props = op[0] === "u" ? op[2] : op[0] === "c" ? op[3] : undefined;
    return props?.text?.replace(/[\u2066-\u2069]/gu, "") === value;
  });
  const close = root => send({ t: "windowclosed", root, hold: "asked" });
  const press = (root, id) => send({ t: "press", root, id: created(id)[1] });
  await session.open();
  await until(() => browser() && created("files-sidebar"));
  return { home, destination, session, queue, calls, start, until, created, removed, windows, group, browser, property,
    frame, text, close, press, ops, send, requests, db };
}

test("one Files transfer window follows the queue and keeps results when its last browser closes", { timeout: 60000 }, async t => {
  const { destination, session, queue, calls, start, until, created, removed, windows, group, browser, property,
    frame, text, close, press, requests } = await transferHost(t);
  let now = 0;
  t.mock.method(queue, "now", () => now);
  const first = browser();

  const copy = start("Report.pdf");
  await until(() => group() && created("stop-" + copy));
  assert.deepEqual(frame().size, [428, 108]);
  assert.equal(frame().should_animate_resize, true);
  assert.equal(property(first, "window").should_animate_resize, undefined);
  assert.equal(frame().restorable, false);
  assert.notEqual(frame().closable, false);
  const [left] = calls;
  left.write(0);
  now = 1100;
  left.write(110);
  await until(() => text("100 bytes/s"));
  close(group());
  await until(() => !group() && created("files-transfers-show"));
  const move = start("Draft.txt", "move");
  await until(() => text("2 transfers"));
  assert.equal(group(), undefined);
  assert.equal(browser(), first);
  assert.equal(calls.length, 2);
  press(first, "files-transfers-show");
  await until(() => group() && created("progress-" + move));
  assert.deepEqual(frame().size, [428, 182]);
  assert.equal(created("stop-" + move), undefined);
  assert.equal(queue.snapshot().transfers[1].bytesPerSecond, undefined);

  // The request brings back even a minimized window. Browser close must
  // not replace the existing group, its controls or either operation.
  const restored = group();
  const stop = created("stop-" + copy);
  close(first);
  await until(() => !browser() && frame()?.closable === false);
  assert.equal(group(), restored);
  assert.equal(frame().minimizable, false);
  assert.ok(requests.some(request => request.op === "bringForward" && request.root === restored));
  assert.equal(created("stop-" + copy), stop);
  assert.equal(calls.length, 2);

  t.mock.timers.enable({ apis: ["setTimeout"] });
  t.mock.method(performance, "now", () => now);
  const tick = ms => { now += ms; t.mock.timers.tick(ms); };
  const success = { kind: "moved", destinationStatus: "confirmed" };
  calls[1].finish(success);
  await until(() => text("Finished"));
  assert.deepEqual(frame().size, [428, 182]);
  tick(2000);
  press(restored, "stop-" + copy);
  await until(() => left.signal.aborted && text("Stopping…"));
  assert.equal(property(stop[1], "disabled"), true);
  left.finish({ kind: "canceled" });
  await until(() => text("Stopped"));
  tick(999);
  assert.equal(queue.snapshot().transfers.length, 2);
  tick(1);
  await until(() => frame()?.size[1] === 108);
  assert.equal(group(), restored);
  assert.equal(frame().should_animate_resize, true);
  assert.deepEqual(queue.snapshot().transfers.map(row => row.id), [copy]);
  assert.deepEqual(queue.requests.read().find(row => row.request.id === move).result, success);
  assert.equal(await readFile(destination, "utf8"), "existing");

  const warning = start("Map.txt", "move");
  await until(() => frame()?.size[1] === 182);
  assert.equal(group(), restored);
  assert.equal(frame().should_animate_resize, true);
  const conflict = start("note.pdf");
  calls[2].finish({ kind: "moved", destinationStatus: "changed" });
  calls[3].finish({ kind: "exists" });
  await until(() => created("skip-" + conflict) && text("Moved. The destination changed."));
  const clean = start("source.pdf");
  calls[4].finish({ kind: "copied", completedBytes: 10, isShared: false });
  await until(() => created("progress-" + clean));
  assert.deepEqual(frame().size, [428, 326]);
  tick(3000);
  await until(() => frame()?.size[1] === 254);
  assert.equal(frame().closable, false);
  assert.deepEqual(queue.snapshot().transfers.map(row => row.id), [copy, warning, conflict]);
  assert.equal(queue.requests.read().find(row => row.request.id === clean).result.kind, "copied");
  press(group(), "keep-" + conflict);
  await until(() => calls.length === 6);
  assert.equal(calls[5].request.targetName, "note 2.pdf");
  calls[5].finish({ kind: "exists" });
  await until(() => text("Keep both as note 3.pdf"));
  press(group(), "skip-" + conflict);
  await until(() => text("Skipped"));
  assert.notEqual(frame().closable, false);
  close(group());
  await until(() => !group());
  assert.deepEqual(queue.requests.read().map(row => row.request.id), [move, clean]);

  // A selection can still be admitted after the last browser has gone.
  const last = start("Final.txt");
  await until(() => created("stop-" + last));
  assert.equal(frame().closable, false);
  calls[6].write(1000, "finalizing");
  await until(() => text("Finishing…"));
  tick(4000);
  assert.equal(frame().closable, false);
  assert.equal(queue.snapshot().bytesPerSecond, undefined);
  calls[6].finish({ kind: "copied", completedBytes: 1000, isShared: false });
  await until(() => created("progress-" + last + "-fill"));
  tick(3000);
  await until(() => windows().length === 0);
  assert.deepEqual(queue.requests.read().map(row => row.request.id), [move, clean, last]);
  assert.equal(calls.length, 7);

  // With the window collapsed, removing the last browser brings back
  // the same jobs in a standalone window until the queue clears.
  await session.open();
  await until(() => browser() && browser() !== first);
  const next = start("Again.pdf");
  await until(() => created("stop-" + next));
  const before = created("files-transfers-show");
  close(group());
  await until(() => !group() && created("files-transfers-show") !== before);
  close(browser());
  await until(() => !browser() && frame()?.closable === false);
  assert.equal(frame().minimizable, false);
  assert.equal(calls.length, 8);
  assert.equal(calls[7].signal.aborted, false);
  assert.deepEqual(queue.snapshot().transfers.map(row => row.id), [next]);
  calls[7].finish({ kind: "copied", isShared: false, completedBytes: 5 });
  await until(() => created("progress-" + next + "-fill"));
  tick(3000);
  await until(() => windows().length === 0);
  assert.deepEqual(queue.requests.read().map(row => row.request.id), [move, clean, last, next]);

  // Staying collapsed must not leave a completed group in the sidebar.
  await session.open();
  await until(() => browser());
  const docked = start("Summary.txt");
  await until(() => created("stop-" + docked));
  const previousButton = created("files-transfers-show");
  close(group());
  await until(() => !group() && created("files-transfers-show") !== previousButton);
  const button = created("files-transfers-show");
  calls[8].finish({ kind: "copied", isShared: false, completedBytes: 10 });
  await until(() => queue.snapshot().transfers[0]?.result?.kind === "copied" && text("Summary.txt"));
  tick(2999);
  assert.equal(removed(button[1]), false);
  tick(1);
  await until(() => removed(button[1]));
  assert.equal(group(), undefined);
  assert.equal(windows().length, 1);
  assert.deepEqual(queue.requests.read().map(row => row.request.id), [move, clean, last, next, docked]);
});

test("Keep Both updates the other offer without accepting it or reusing a stale click", async t => {
  const { queue, calls, start, until, group, text, press } = await transferHost(t);
  const north = start("Same.txt", "copy", "North");
  const south = start("Same.txt", "move", "South");
  for (const call of calls) call.finish({ kind: "exists", sizes: { incoming: 5, existing: 5 } });
  const rows = () => queue.snapshot().transfers;
  await until(() => rows().every(row => row.conflict?.proposal?.key === "Same 2.txt"));
  await until(() => text("Copying North/Same.txt to Work") && text("Moving South/Same.txt to Work")
    && text("Work/Same.txt already exists") && text("Keep both as Same 2.txt"));
  assert.equal(text("5 bytes vs. 5 bytes"), false);
  const stale = rows()[1].conflict;
  press(group(), "keep-" + north);
  await until(() => calls.length === 3);
  assert.equal(calls[2].request.targetName, "Same 2.txt");
  assert.equal(rows()[1].conflict.proposal.key, "Same 3.txt");
  queue.keepBoth(stale);
  queue.skip(stale);
  assert.equal(calls.length, 3);
  assert.equal(rows()[1].attempt, 1);
  await until(() => text("Keep both as Same 3.txt"));
  calls[2].finish({ kind: "copied", completedBytes: 5, isShared: false });
  await until(() => text("Finished"));
  press(group(), "keep-" + south);
  await until(() => calls.length === 4);
  assert.equal(calls[3].request.targetName, "Same 3.txt");
  calls[3].finish({ kind: "exists" });
  await until(() => text("Work/Same 3.txt already exists") && text("Keep both as Same 4.txt"));
  press(group(), "skip-" + south);
  await until(() => text("Skipped"));
});

test("a cut-off folder copy offers Show in Files only where a folder was made, and says when it is not there", { timeout: 60000 }, async t => {
  const { db, until, created, text, group, press } = await transferHost(t);
  const items = { copied: 1, total: 2 };
  // As an earlier run left them.
  for (const [id, progress] of [
    ["counting", { phase: "discovering", completedBytes: 0, items: { copied: 0, total: 2 } }],
    // The folder now under the name is not the one the record names.
    ["replaced", { phase: "copying", completedBytes: 1, items, item: "00" }],
    // A record from before the identity was saved is never a match.
    ["old", { phase: "copying", completedBytes: 1, items }],
  ]) {
    const request = { operation: "copy", source: "", destination: "Work", name: "Archive", targetName: "Archive", id, attempt: 1, isFolder: true };
    db.run("INSERT INTO transfer_requests (id, session, batch, request, state, progress) VALUES (?, 'earlier', 'b', ?, 'claimed', ?)",
      [id, JSON.stringify(request), JSON.stringify(progress)], ["transfer_requests"]);
  }
  await until(() => group() && created("show-old") && created("show-replaced"));
  assert.ok(text("Nothing was copied."));
  assert.equal(created("show-counting"), undefined);
  const missing = "The copied folder couldn’t be located.";
  assert.equal(text(missing), false);
  press(group(), "show-replaced");
  await until(() => text(missing));
  press(group(), "show-old");
  await delay(50);
  assert.ok(text(missing));
});

test("what could not be kept is said once for each paste, and the sidebar does not call it just finished", { timeout: 60000 }, async t => {
  const { queue, calls, until, ops, group, close, text } = await transferHost(t);
  const sentence = "Not all permissions and details were kept";
  // The texts as they are now, by element.
  const shown = () => {
    const texts = new Map();
    for (const op of ops) {
      if (op[0] === "c") texts.set(op[1], op[3].text);
      else if (op[0] === "u" && "text" in op[2]) texts.set(op[1], op[2].text);
      else if (op[0] === "d") texts.delete(op[2]);
    }
    return Array.from(texts.values()).filter(value => value?.replace(/[\u2066-\u2069]/gu, "") === sentence).length;
  };
  const proof = { sourceParent: Uint8Array.of(1), destinationParent: Uint8Array.of(2), item: Uint8Array.of(3) };
  const paste = (destination, ...names) => queue.enqueueAll(
    names.map(name => ({ request: { name, operation: "copy", source: "", destination }, binding: proof })));
  const finish = async () => {
    for (let done = 0; done < 3; done++) {
      await until(() => calls[done]);
      calls[done].finish({ kind: "copied", completedBytes: 1, isShared: false, notKept: ["attributes"] });
    }
  };
  paste("First", "Holiday", "Photos");
  paste("Second", "Draft.txt");
  await finish();
  await until(() => shown() === 2);
  // Past the time a finished row stays.
  await delay(3600);
  assert.equal(shown(), 2);
  assert.deepEqual(queue.snapshot().transfers.map(row => row.destination), ["First", "Second"]);
  close(group());
  await until(() => !group());
  assert.ok(text("Review transfers"));
});

test("an incomplete folder says what is missing and, apart from it, that not all was kept", { timeout: 60000 }, async t => {
  const { calls, start, until, text } = await transferHost(t);
  start("Archive");
  await until(() => calls.length === 1);
  const folder = { copied: 1, total: 4, special: 1, failures: 3, missing: [{ path: "s", reason: "special" }], isNotKept: true };
  calls[0].finish({ kind: "failed", folder });
  await until(() => text("Not copied: s") && text("+2 more") && text("Not all permissions and details were kept"));
});
