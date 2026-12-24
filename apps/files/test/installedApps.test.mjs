import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { join } from "node:path";
import { after, test } from "node:test";
import { fileURLToPath, pathToFileURL } from "node:url";
import { build } from "esbuild";
import { createElement } from "react";
import { act, create } from "react-test-renderer";

const app = fileURLToPath(new URL("..", import.meta.url));
const root = join(app, "../../build");
await mkdir(root, { recursive: true });
const dir = await mkdtemp(join(root, "files-apps-"));
after(() => rm(dir, { recursive: true, force: true }));
const bundle = join(dir, "apps.mjs");
await build({
  stdin: {
    contents: `export { useInstalledApps } from "./src/useInstalledApps.ts";
      export { apps } from "@rouge-kit/system";`,
    resolveDir: app,
  },
  outfile: bundle,
  platform: "node",
  format: "esm",
  bundle: true,
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
});
globalThis.__kitHost = {};
globalThis.IS_REACT_ACT_ENVIRONMENT = true;
const { apps, useInstalledApps } = await import(pathToFileURL(bundle).href);
const alpha = ["org.example.Alpha", "Maps", 1, 0, "maps.png", "one"];
const beta = ["org.example.Beta", "Maps", 1];
const image = ["org.example.System", "System", 3];
const alias = ["maps-window", "Maps", 0];
const hidden = ["org.example.Hidden", "Hidden", 5];

// Keep Kit's reader, subscriptions, request and result handling. Replace
// the source of the lines and the native host before mounting any reader.
async function browser(t) {
  const source = apps.names;
  let publish, unavailable;
  t.mock.property(apps, "names", {
    family: source.family, name: source.name,
    observe(read, none) {
      publish = rows => read(source.read({ apps: rows, iconFolders: ["/generated"] }, 0));
      unavailable = none;
      return () => {};
    },
  });
  const calls = [];
  globalThis.__kitHost = {
    OpenRequest: class {
      giveUp() {
        this.aborted = true;
        return [this.onAbort];
      }
    },
    startApp(id, request) {
      const { promise, resolve, reject } = Promise.withResolvers();
      calls.push({ id, request, answer: result => resolve([result]), reject });
      return promise;
    },
  };
  let current, view;
  function Read() {
    current = useInstalledApps();
    return null;
  }
  await act(() => { view = create(createElement(Read)); });
  const close = () => act(() => { view?.unmount(); view = undefined; });
  t.after(close);
  return {
    get current() { return current; },
    calls, close,
    list: (...rows) => act(() => publish(rows)),
    publish,
    unavailable: () => act(() => unavailable()),
    start: index => act(() => { void current.start(current.rows.value[index]); }),
  };
}

test("image first, aliases, unlisted entries, namesakes and changed icons use the canonical id", async t => {
  const b = await browser(t);
  assert.equal(b.current.rows.kind, "unknown");
  await b.unavailable();
  assert.equal(b.current.rows.kind, "noService");
  await b.list();
  assert.deepEqual(b.current.rows, { kind: "value", value: [] });
  await b.list(image);
  assert.equal(b.current.rows.value[0].isSystemApp, true);
  await b.list(alpha, beta, image, alias, hidden);
  const rows = b.current.rows.value;
  assert.deepEqual(rows.map(row => row.id), [alpha[0], beta[0], image[0]]);
  assert.equal(rows[0].name, rows[1].name);
  assert.deepEqual(rows[0].icon, { folder: "/generated", file: "maps.png", stamp: "one" });
  assert.equal(rows[1].icon, undefined);
  await b.list(beta, [alpha[0], "Atlas", 1, 0, "maps.png", "two"]);
  const selected = b.current.rows.value.find(row => row.id === rows[0].id);
  assert.equal(selected.name, "Atlas");
  assert.equal(selected.icon.stamp, "two");
  await b.current.start(rows[0]);
  await b.current.start({ ...selected, id: alias[0] });
  assert.equal(b.calls.length, 0);
});

test("the original press sends once and keeps each Kit answer, including uncertain delivery", async t => {
  const b = await browser(t);
  await b.list(alpha, beta);
  const app = { id: beta[0], name: beta[1] };
  for (const result of [
    { kind: "activated", app }, { kind: "started", app }, { kind: "refused", reason: "byApp", app },
    { kind: "refused", reason: "sandboxed" }, { kind: "appMissing" }, { kind: "startFailed", app }, { kind: "noAnswer", app },
  ]) {
    const before = b.calls.length;
    const { rows, start } = b.current;
    await act(() => {
      void start(rows.value[1]);
      void start(rows.value[1]);
      assert.equal(b.calls.length, before + 1);
      assert.equal(b.calls.at(-1).id, app.id);
    });
    await b.start(1);
    assert.equal(b.current.launch.result.kind, "starting");
    await act(() => b.calls.at(-1).answer(result));
    assert.deepEqual(b.current.launch, { id: app.id, result });
    await start(rows.value[1]);
    assert.equal(b.calls.length, before + 1);
  }
  await b.list([beta[0], "New name", 1]);
  assert.equal(b.current.launch.result.kind, "noAnswer");
  await b.unavailable();
  assert.equal(b.current.launch, undefined);
  await b.list(beta);
  assert.equal(b.calls.length, 7);
});

test("a newer launch retires both the older cancel action and its late reply", async t => {
  const b = await browser(t);
  await b.list(alpha, image);
  await b.start(0);
  const old = b.current.launch.result;
  await b.start(1);
  const [first, second] = b.calls;
  assert.equal(second.id, image[0]);
  old.cancel();
  assert.ok(!first.request.aborted && !second.request.aborted);
  const app = { id: image[0], name: image[1] };
  second.request.onAbort = { kind: "noAnswer", app };
  await act(() => b.current.launch.result.cancel());
  assert.equal(second.request.aborted, true);
  await act(() => {
    first.answer({ kind: "started", app: { id: alpha[0], name: alpha[1] } });
    second.answer({ kind: "activated", app });
  });
  assert.deepEqual(b.current.launch, { id: image[0], result: { kind: "noAnswer", app } });
  assert.equal(b.calls.length, 2);
});

test("cancellation before delivery, failed host and a disappearing app never retry", async t => {
  const b = await browser(t);
  await b.list(alpha);
  await b.start(0);
  b.calls[0].request.onAbort = { kind: "canceled" };
  await act(() => b.current.launch.result.cancel());
  assert.deepEqual(b.current.launch.result, { kind: "canceled" });
  await b.start(0);
  await act(() => b.calls[1].reject(Error("host gone")));
  assert.deepEqual(b.current.launch.result, { kind: "unavailable" });
  const old = b.current;
  await b.start(0);
  await b.list();
  assert.equal(b.current.launch, undefined);
  await b.list(alpha);
  await old.start(old.rows.value[0]);
  await b.current.start(old.rows.value[0]);
  await act(() => b.calls[2].answer({ kind: "appMissing" }));
  assert.equal(b.current.launch, undefined);
  const last = b.current;
  await b.close();
  await last.start(last.rows.value[0]);
  assert.equal(b.calls.length, 3);
});

test("the same id can leave and return before the next render", async t => {
  const b = await browser(t);
  await b.list(alpha);
  const old = b.current;
  await act(() => {
    b.publish([]);
    void old.start(old.rows.value[0]);
    b.publish([alpha]);
  });
  await old.start(old.rows.value[0]);
  assert.equal(b.calls.length, 0);
  await b.start(0);
  await act(() => {
    b.publish([]);
    b.publish([alpha]);
    void old.start(old.rows.value[0]);
  });
  await act(() => b.calls[0].answer({ kind: "appMissing" }));
  assert.equal(b.calls.length, 1);
  assert.equal(b.current.launch, undefined);
});
