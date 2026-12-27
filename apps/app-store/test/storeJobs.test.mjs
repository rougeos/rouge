import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { join } from "node:path";
import { after, test } from "node:test";
import { pathToFileURL } from "node:url";
import { build } from "esbuild";
import { createElement } from "react";
import { act, create } from "react-test-renderer";

const app = join(import.meta.dirname, "..");
const scratch = join(app, "../../build");
await mkdir(scratch, { recursive: true });
const folder = await mkdtemp(join(scratch, "store-jobs-"));
after(() => rm(folder, { recursive: true, force: true }));
const bundle = join(folder, "controller.mjs");
await build({
  stdin: {
    contents: `
      export { appsService } from "@rouge-kit/system";
      export { storeJobs, useStoreJobs } from "./src/useStoreJobs.ts";
    `,
    resolveDir: app,
  },
  outfile: bundle,
  platform: "node",
  format: "esm",
  bundle: true,
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
  banner: { js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
});
const { appsService, storeJobs, useStoreJobs } = await import(pathToFileURL(bundle).href);
globalThis.IS_REACT_ACT_ENVIRONMENT = true;

const first = { id: "org.example.Sketch", source: "sample" };
const other = { id: "org.example.Mail", source: "sample" };
const manual = { job: "personal", kind: "install", ...other, by: "person" };
const automatic = { job: "background", kind: "update", ...first, by: "itself" };
const finished = { step: "done", changed: true, restart: false };
const closed = { kind: "unknown", reason: "closed" };

// Deliver even after cancellation, as a callback already on its way might.
// Every list goes through Kit's public Watch reader.
function session(t) {
  const calls = [];
  const source = storeJobs((method, parameters, { signal, onProgress }) => {
    assert.equal(method, appsService.watch);
    assert.deepEqual(parameters, {});
    const { promise, resolve } = Promise.withResolvers();
    calls.push({
      signal,
      send: (jobs, mark = "one") => act(() => onProgress(method.read({ jobs, updates: "on", open_mark: mark }))),
      end: result => act(async () => resolve(result)),
    });
    return promise;
  });
  const readers = [[], []];
  function Page({ index, selection }) {
    readers[index].push(useStoreJobs(source, selection));
    return null;
  }
  let root;
  t.after(() => act(() => root?.unmount()));
  return {
    calls,
    readers,
    view: (index = 0) => readers[index].at(-1),
    show: (...pages) => act(() => {
      const views = pages.map((selection, index) => createElement(Page, { key: index, index, selection }));
      if (root) root.update(views);
      else root = create(views);
    }),
  };
}

test("two pages share one Watch, including a preempted download and a missed Waiting step", async t => {
  const s = session(t);
  await s.show(first, other);
  assert.equal(s.calls.length, 1);
  const [stream] = s.calls;
  assert.equal(s.view().snapshot.kind, "unknown");
  assert.equal(s.view().page, undefined);
  await stream.send([]);
  assert.deepEqual(s.view().snapshot, { kind: "value", value: { jobs: [], updates: { kind: "value", value: "on" }, openMark: { kind: "value", value: "one" }, sourcesMark: { kind: "missing", reason: "not-known" } } });
  assert.deepEqual(s.view().page, []);
  const renders = s.readers[0].length;
  await stream.send([]);
  assert.equal(s.readers[0].length, renders);
  // An app that ended or started changes the mark alone, and is heard.
  await stream.send([], "two");
  assert.deepEqual(s.view().snapshot.value.openMark, { kind: "value", value: "two" });
  await stream.send([{ ...automatic, step: "downloading", percent: 82 }]);
  assert.equal(s.view().page[0].percent, 82);
  await stream.send([{ ...manual, step: "downloading", percent: 51 }, { ...automatic, step: "waiting" }]);
  assert.equal(s.view().snapshot, s.view(1).snapshot);
  assert.equal(s.view().page[0].step, "waiting");
  assert.equal(s.view().page[0].percent, undefined);
  assert.equal(s.view(1).page[0].percent, 51);

  await s.show(other);
  assert.equal(stream.signal.aborted, false);
  assert.equal(s.view().page[0].job, manual.job);
  await stream.send([{ ...manual, ...finished }, { ...automatic, step: "downloading", percent: 31 }]);
  await s.show(first);
  assert.equal(s.view().page[0].percent, 31);
  await stream.send([{ ...manual, ...finished }, { ...automatic, step: "downloading", percent: 3 }]);
  assert.equal(s.view().page[0].job, automatic.job);
  assert.equal(s.view().page[0].percent, 3);
  assert.equal(s.calls.length, 1);
});

test("a completed group leaves each failure, shared work and next-launch result on its own row", async t => {
  const s = session(t);
  await s.show(first, other);
  const [stream] = s.calls;
  const jobs = [
    { ...automatic, job: "later", by: "person", ...finished, restart: true },
    { job: "shared", kind: "update", by: "person", id_missing: "shared", ...finished },
    { ...manual, kind: "update", step: "failed", error: "Interrupted" },
    { ...automatic, by: "person", step: "failed", error: "NoFramework", too_old: "app" },
    { job: "group", kind: "update_all", by: "person", id_missing: "many", ...finished },
  ];
  await stream.send(jobs);
  const rows = s.view().snapshot.value.jobs;
  assert.deepEqual(rows.map(row => row.job), jobs.map(row => row.job));
  assert.equal(rows[1].appId.reason, "shared");
  assert.equal(rows[4].appId.reason, "many");
  assert.equal(rows[4].step, "done");
  assert.deepEqual(s.view().page, [rows[0], rows[3]]);
  assert.equal(s.view().page[0].needsRestart, true);
  assert.equal(s.view().page[1].error, "NoFramework");
  assert.equal(s.view().page[1].tooOld, "app");
  assert.equal(s.view(1).page[0].error, "Interrupted");
  await stream.send([jobs[0]]);
  assert.equal(s.view().page.length, 1);
  assert.deepEqual(s.view(1).page, []);
});

test("a repeated removal without a source stays visible without claiming a source", async t => {
  const s = session(t);
  await s.show(first, { id: first.id });
  await s.calls[0].send([
    { id: first.id, job: "repeat", kind: "remove", by: "person", ...finished, changed: false },
    { ...first, job: "old", kind: "remove", by: "person", ...finished },
  ]);
  assert.deepEqual(s.view().page.map(row => row.job), ["old"]);
  assert.deepEqual(s.view(1).page.map(row => row.job), ["repeat", "old"]);
  assert.equal(s.view(1).page[0].source, undefined);
  assert.equal(s.view(1).page[0].hasChanged, false);
});

test("a disconnect retires the reading and callbacks, closing the last reader cancels reconnect", async t => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const s = session(t);
  const tick = ms => act(() => { t.mock.timers.tick(ms); });
  await s.show(first, other);
  const [old] = s.calls;
  const past = [{ ...automatic, step: "downloading", percent: 94 }];
  await old.send(past);
  await old.end(closed);
  assert.equal(s.view().snapshot.kind, "unknown");
  assert.equal(s.view(1).page, undefined);
  await old.send(past);
  assert.equal(s.view().page, undefined);
  await tick(1_000);
  assert.equal(s.calls.length, 2);
  const fresh = s.calls[1];
  await fresh.send([{ ...automatic, step: "waiting" }]);
  await old.send(past);
  assert.equal(s.view().page[0].step, "waiting");
  await s.show();
  assert.equal(fresh.signal.aborted, true);
  await s.show(first);
  assert.equal(s.view().snapshot.kind, "unknown");
  const reopened = s.calls[2];
  await fresh.send(past);
  await fresh.end(closed);
  await reopened.end({ kind: "notSent", reason: "noService" });
  assert.equal(s.view().snapshot.kind, "noService");
  await tick(1_000);
  assert.equal(s.calls.length, 4);
  await s.calls[3].send([]);
  assert.deepEqual(s.view().page, []);
  await s.calls[3].end(closed);
  await s.show();
  await tick(60_000);
  assert.equal(s.calls.length, 4);
});
