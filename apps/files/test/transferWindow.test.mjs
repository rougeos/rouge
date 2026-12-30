// Keep Files, Kit's reconciler and the store together. The producer and the
// window host are controlled. No source or destination is opened by a job.
import assert from "node:assert/strict";
import { mkdir, mkdtemp, readFile, rename, rm, writeFile } from "node:fs/promises";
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
    frame, text, close, press, ops, send, requests };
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

test("the browser File menu sends an exact Home selection through the local folder chooser", { timeout: 60000 }, async t => {
  const proof = value => ({ kind: "identified", identity: Uint8Array.of(value) });
  const identify = async (_, names) => ({
    directory: proof(1), entries: names.map(name => proof(name === "Work" ? 2 : 3)),
  });
  const { home, destination, session, queue, calls, until, created, windows, group, browser, property,
    text, close, press, ops, send } = await transferHost(t, identify);
  const { cache } = session;
  const first = browser();
  const menu = id => ops.findLast(op => op[0] === "cm" && op[2] === first)?.[1]?.menus
    .find(menu => menu.title === "File")?.items.find(item => item.id === id);
  const choose = id => send({ t: "menuitem", root: first, number: menu(id).number });
  const dialog = () => windows().find(op => op[3].window.id.startsWith("dialog:"))?.[1];
  const rows = (key = "Report.pdf") => ops.findLast(op => op[0] === "rd" && op[4].some(row => row.key === key));
  // In the browser, the row's context menu precedes its primary press.
  const select = (root, id, key, count = 1) => send({ t: "row", root, id, key, count, action: root === first ? 1 : 0 });
  await until(() => menu("file.copyTo") && rows());
  const table = rows()[1];
  assert.equal(rows()[4].find(row => row.key === "Report.pdf").c0, "Report");
  assert.equal(menu("file.copyTo").isEnabled, false);
  select(first, table, "Work");
  await until(() => rows("Work")[4].some(row => row.key === "Work" && row.isSelected));
  assert.equal(menu("file.moveTo").isEnabled, false);
  choose("file.moveTo");
  assert.equal(dialog(), undefined);
  select(first, table, "Report.pdf");
  await until(() => menu("file.copyTo").isEnabled && menu("file.moveTo").isEnabled);
  const open = async operation => {
    const id = operation === "copy" ? "file.copyTo" : "file.moveTo";
    await until(() => menu(id).isEnabled && cache.get(""));
    const previous = created("file-dialog-table-list");
    choose(id);
    await until(() => dialog() && created("file-dialog-table-list") !== previous);
    const root = dialog();
    assert.equal(property(root, "window").restorable, false);
    assert.equal(property(root, "window").title, operation === "copy" ? "Copy To" : "Move To");
    assert.equal(menu("file.copyTo").isEnabled, false);
    assert.equal(menu("file.moveTo").isEnabled, false);
    assert.ok(text("Choose a folder") && text("Choose Folder"));
    assert.ok(property(created("file-dialog-open")[1], "disabled"));
    send({ t: "windowshown", root, ms: 1, shown: "display" });
    select(root, created("file-dialog-table-list")[1], "Work");
    await until(() => !property(created("file-dialog-open")[1], "disabled"));
    return root;
  };

  press(await open("copy"), "file-dialog-cancel");
  await until(() => !dialog());
  await open("move");
  select(first, table, "Work");
  await until(() => !dialog());
  select(first, table, "Report.pdf");
  // Replacing a chosen subfolder leaves the source listing unchanged.
  const picking = await open("move");
  select(picking, created("file-dialog-table-list")[1], "Work", 2);
  await until(() => rows("Archive"));
  select(picking, rows("Archive")[1], "Archive");
  await until(() => !property(created("file-dialog-open")[1], "disabled"));
  const archive = join(home, "Work", "Archive");
  await rename(archive, archive + "-old");
  await mkdir(archive);
  await cache.prepareForOpen("Work");
  await until(() => text("Select the folder again.") && property(created("file-dialog-open")[1], "disabled"));
  press(picking, "file-dialog-open");
  assert.equal(dialog(), picking);
  press(picking, "file-dialog-cancel");
  await until(() => !dialog());

  await open("copy");
  await writeFile(join(home, "Work", "replacement"), "replacement");
  await rename(join(home, "Work", "replacement"), join(home, "Report.pdf"));
  await cache.prepareForOpen("");
  await until(() => !dialog() && created("files-change-confirm"));
  press(first, "files-change-confirm");
  assert.deepEqual(queue.requests.read(), []);

  // Linux runs Files' normal admission checks with controlled Kit identities.
  // Elsewhere only the group handoff is available. In both, the producer
  // is held so a close cannot interrupt the jobs or touch any files.
  if (process.platform === "linux") {
    globalThis.__kitHost.identifyEntries = async (_, names, lengths) => lengths.length
      ? { kinds: [0, 0], values: [1, 1], identities: Buffer.of(1, 3) }
      : { kinds: [0], values: [1], identities: Buffer.of(2) };
  } else {
    for (const [method, operation] of [["startCopies", "copy"], ["startMoves", "move"]]) {
      t.mock.method(cache, method, async (source, target) => {
        const id = queue.enqueue({ operation, source: source.path, destination: target.path, name: source.entries[0].name }, {
          sourceParent: proof(1).identity, destinationParent: target.chosenIdentity, item: proof(3).identity,
        });
        return { kind: "queued", ids: [id] };
      });
    }
  }
  for (const operation of ["copy", "move"]) {
    const root = await open(operation);
    send({ t: "press", root, id: created("file-dialog-open")[1], early: "repeat" });
    assert.equal(dialog(), root);
    press(root, "file-dialog-open");
    await until(() => !dialog() && group() && calls.at(-1)?.request.operation === operation);
    const { request } = calls.at(-1);
    assert.deepEqual([request.name, request.targetName, request.source, request.destination],
      ["Report.pdf", "Report.pdf", "", "Work"]);
  }
  close(await open("copy"));
  await until(() => !dialog());
  await open("move");
  close(first);
  await until(() => windows().length === 1 && group());
  assert.equal(calls.length, 2);
  assert.deepEqual(queue.snapshot().transfers.map(row => row.operation), ["copy", "move"]);
  for (const job of calls) {
    assert.equal(job.signal.aborted, false);
    job.finish({ kind: "exists" });
  }
  await until(() => queue.snapshot().transfers.every(row => row.conflict));
  assert.equal(await readFile(destination, "utf8"), "existing");
  assert.equal(await readFile(join(home, "Report.pdf"), "utf8"), "replacement");
});
