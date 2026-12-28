import assert from "node:assert/strict";
import { EventEmitter, on } from "node:events";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { join } from "node:path";
import { after, test } from "node:test";
import { fileURLToPath, pathToFileURL } from "node:url";
import { build } from "esbuild";
import { act, createElement } from "react";
import { appsService } from "@rouge-kit/system";
import { startFakeService } from "@rouge-kit/system/testing";

const app = fileURLToPath(new URL("..", import.meta.url));
const root = join(app, "../../build");
await mkdir(root, { recursive: true });
const dir = await mkdtemp(join(root, "settings-updates-"));
after(() => rm(dir, { recursive: true, force: true }));
const bundle = join(dir, "updates.mjs");
await build({
  stdin: {
    contents: `export { appUpdates, useAppUpdates } from "./useAppUpdates.ts";
      export { render } from "@rouge-kit/react";`,
    resolveDir: join(app, "src"),
  },
  outfile: bundle, platform: "node", format: "esm", bundle: true,
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
});

globalThis.__kitHost = { connect() {}, apply() {}, request() { return "null"; }, dropBytes() {} };
globalThis.IS_REACT_ACT_ENVIRONMENT = true;
const { appUpdates, useAppUpdates, render } = await import(pathToFileURL(bundle).href);
const ready = value => ({ status: "ready", updates: { kind: "value", value } });
const missing = reason => ({ status: "ready", updates: { kind: "missing", reason } });

async function fixture(t) {
  const events = new EventEmitter();
  const requests = on(events, "call");
  const fake = await startFakeService(appsService.watch.service, call => events.emit("call", call));
  t.after(async () => {
    await act(async () => render(null));
    await requests.return();
    await fake.stop();
  });

  // Wait for the actual decoder, including for a snapshot that must cause no render.
  const readings = on(events, "read");
  t.after(() => readings.return());
  const shared = appUpdates({
    watch: {
      ...fake.at(appsService.watch),
      read(value) {
        const decoded = appsService.watch.read(value);
        events.emit("read", decoded);
        return decoded;
      },
    },
    setUpdates: fake.at(appsService.setUpdates),
  });
  const views = [{ renders: 0 }, { renders: 0 }];
  function Read({ index }) {
    views[index].current = useAppUpdates(shared);
    views[index].renders++;
    return null;
  }
  const show = (...indices) => act(async () => render(indices.map(index => createElement(Read, { key: index, index }))));
  async function next(method) {
    const [call] = (await requests.next()).value;
    assert.equal(call.method, method);
    assert.equal(call.isFollowed, method === "Watch");
    return call;
  }

  const update = (watch, fields, jobs = []) => act(async () => {
    watch.progress({ jobs, open_mark: "one", ...fields });
    await readings.next();
  });

  await show(0);
  const watch = await next("Watch");
  assert.equal(views[0].current.state.status, "checking");
  return { watch, show, next, update, calls: fake.calls, first: views[0], second: views[1] };
}

test("two pages follow one switch, ignoring job progress and retiring closed handlers", { timeout: 5000 }, async t => {
  const { watch, update, show, next, calls, first, second } = await fixture(t);
  await update(watch, { updates: "off" });
  assert.deepEqual(first.current.state, ready("off"));
  await show(0, 1);
  assert.equal(first.current.state, second.current.state);
  const renders = [first.renders, second.renders];
  for (const percent of [0, 20, 100]) {
    await update(watch, { updates: "off" }, [
      { job: "1", kind: "update", by: "itself", id: "org.example.Draw", step: "downloading", percent },
    ]);
  }
  assert.deepEqual([first.renders, second.renders], renders);
  const old = first.current;
  await show(1);
  await act(async () => { old.set(true); old.check(); });
  await update(watch, { updates: "on" });
  assert.deepEqual(second.current.state, ready("on"));
  assert.deepEqual(calls, ["Watch"]);
  await show();
  await watch.left;
  await show(0);
  const reopened = await next("Watch");
  assert.equal(first.current.state.status, "checking");
  await update(reopened, { updates_missing: "not-readable" });
  assert.deepEqual(first.current.state, missing("not-readable"));
  await update(reopened, { updates: "later" });
  assert.deepEqual(first.current.state, missing("not-known"));
  assert.deepEqual(calls, ["Watch", "Watch"]);
});

test("one write survives closing one reader and uses the saved answer before the fresh Watch", { timeout: 5000 }, async t => {
  const { watch, update, show, next, calls, first, second } = await fixture(t);
  await update(watch, { updates: "on" });
  await show(0, 1);
  const old = second.current;
  await act(async () => { first.current.set(false); old.set(false); old.check(); });
  const write = await next("SetUpdates");
  assert.deepEqual(write.parameters, { on: false });
  await watch.left;
  assert.equal(first.current.state, second.current.state);
  assert.equal(first.current.state.status, "pending");
  await show(1);
  let fresh;
  await act(async () => {
    write.answer({ updates: "on" });
    fresh = await next("Watch");
  });
  assert.deepEqual(second.current.state, ready("on"));
  await act(async () => old.set(false));
  await update(fresh, { updates: "off" });
  assert.deepEqual(second.current.state, ready("off"));
  assert.deepEqual(calls, ["Watch", "SetUpdates", "Watch"]);
});

test("a lost reply checks once, accepts the first fresh reading and never retries the write", { timeout: 5000 }, async t => {
  const { watch, update, show, next, calls, first, second } = await fixture(t);
  await update(watch, { updates: "on" });
  await show(0, 1);
  await act(async () => first.current.set(false));
  const write = await next("SetUpdates");
  let fresh;
  await act(async () => {
    write.close();
    fresh = await next("Watch");
  });
  assert.deepEqual(second.current.state, { status: "checking", lost: { kind: "unknown", reason: "closed" } });
  await act(async () => { second.current.set(false); first.current.check(); });
  await update(fresh, { updates: "on" });
  assert.deepEqual(first.current.state, ready("on"));
  await update(fresh, { updates: "off" });
  assert.deepEqual(second.current.state, ready("off"));
  assert.deepEqual(calls, ["Watch", "SetUpdates", "Watch"]);
});

test("a refused change from an unreadable setting stays unreadable until a different answer", { timeout: 5000 }, async t => {
  const { watch, update, next, first } = await fixture(t);
  const unreadable = { updates_missing: "not-readable" };
  await update(watch, unreadable);
  await act(async () => first.current.set(true));
  const write = await next("SetUpdates");
  let fresh;
  await act(async () => {
    write.fail("NoRoom");
    fresh = await next("Watch");
  });
  const refused = first.current.state;
  assert.equal(refused.refusal.kind, "failed");
  assert.deepEqual(refused.updates, missing("not-readable").updates);
  await update(fresh, unreadable);
  assert.equal(first.current.state, refused);
  await update(fresh, { updates: "on" });
  assert.deepEqual(first.current.state, ready("on"));
});

test("a failed Watch requires an explicit check, and a write from the previous visit stays retired", { timeout: 5000 }, async t => {
  const { watch, update, next, first, show, calls } = await fixture(t);
  await act(async () => { watch.fail("Busy"); await watch.left; });
  assert.equal(first.current.state.status, "unavailable");
  assert.equal(first.current.state.failure.kind, "failed");
  await act(async () => first.current.check());
  const retry = await next("Watch");
  await update(retry, { updates: "off" });
  await act(async () => first.current.set(true));
  const write = await next("SetUpdates");
  await show();
  await write.left;
  await show(0);
  await update(await next("Watch"), { updates: "off" });
  await act(async () => write.answer({ updates: "on" }));
  assert.deepEqual(first.current.state, ready("off"));
  assert.deepEqual(calls, ["Watch", "Watch", "SetUpdates", "Watch"]);
});

test("an uncertain change followed by an unreadable setting implies neither on nor off", { timeout: 5000 }, async t => {
  const { watch, update, next, first, calls } = await fixture(t);
  await update(watch, { updates: "off" });
  await act(async () => first.current.set(false));
  await act(async () => first.current.set(true));
  const write = await next("SetUpdates");
  assert.deepEqual(write.parameters, { on: true });
  let fresh;
  await act(async () => {
    write.answer({ updates: "on", updates_missing: "not-readable" });
    fresh = await next("Watch");
  });
  assert.deepEqual(first.current.state, { status: "checking", lost: { kind: "unknown", reason: "unreadable" } });
  await update(fresh, { updates_missing: "not-readable" });
  assert.deepEqual(first.current.state, missing("not-readable"));
  await act(async () => { fresh.close(); await fresh.left; });
  assert.equal(first.current.state.status, "unavailable");
  assert.deepEqual(calls, ["Watch", "SetUpdates", "Watch"]);
});
