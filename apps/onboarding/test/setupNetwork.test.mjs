// Real subscriptions and password handle with a generated host. A Window exercises the
// confirmation guard until T2956 also supports it on the setup program’s shell surface.
import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { join } from "node:path";
import { after, test } from "node:test";
import { pathToFileURL } from "node:url";
import { build } from "esbuild";
import { act, createElement } from "react";

const root = join(import.meta.dirname, "../../../build");
await mkdir(root, { recursive: true });
const dir = await mkdtemp(join(root, "setup-network-"));
after(() => rm(dir, { recursive: true, force: true }));
const bundle = join(dir, "network.mjs");
await build({
  stdin: {
    contents: `export { useSetupNetwork } from "./useSetupNetwork.ts";
      export { Window, render } from "@rouge-kit/react";`,
    resolveDir: join(import.meta.dirname, "../src"),
  },
  outfile: bundle, platform: "node", format: "esm", bundle: true,
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
});

let send;
const ids = new Map();
globalThis.__kitHost = {
  connect(listener) { send = event => listener(JSON.stringify(event)); },
  apply(batch) {
    for (const [op, id, type, props] of JSON.parse(batch).ops) {
      if (op === "c") {
        ids.set(props.id, id);
        if (type === "input") {
          assert.equal(props.secure, true);
        }
      } else if (op === "cp") {
        queueMicrotask(() => send({ t: "password", id, empty: true, same: false }));
      }
    }
  },
  request() { return "null"; },
  dropBytes() {},
};
globalThis.IS_REACT_ACT_ENVIRONMENT = true;
const { Window, render, useSetupNetwork } = await import(pathToFileURL(bundle).href);

async function open(t, hasService = true) {
  let nearby = { kind: "asking" };
  let refresh;
  const page = {
    calls: [],
    checks: 0,
    list(...networks) {
      nearby = { kind: "list", networks, isLooking: false, isComplete: true };
      refresh();
    },
    stop() { nearby = { kind: "ended", reason: "lost" }; refresh(); },
    press(early) { send({ t: "press", id: ids.get("join"), early }); },
    fill() { send({ t: "password", id: ids.get("password"), empty: false, same: false }); },
    expire() { send({ t: "password", id: ids.get("password"), empty: true, same: false, expired: true }); },
  };
  const request = method => (...args) => {
    const { promise, resolve } = Promise.withResolvers();
    page.calls.push({ method, args, resolve });
    return promise;
  };
  const network = {
    state: {
      name: "network.state", family: "setup test",
      observe(value, noService) {
        page.report = wifi => value({ wifi });
        page.noService = noService;
        return () => { page.hasStopped = true; };
      },
    },
    nearby: {
      current: () => nearby,
      subscribe(change) {
        page.isLooking = true;
        refresh = change;
        return () => { page.isLooking = false; nearby = { kind: "asking" }; };
      },
      askAgain() { page.checks++; nearby = { kind: "asking" }; refresh(); },
    },
    join: request("join"), joinWithPassword: request("joinWithPassword"), leave: request("leave"),
  };
  function Read() {
    page.view = useSetupNetwork(hasService ? network : undefined);
    return createElement(Window, { title: "Test", onClose() {} },
      createElement("view", { testID: "join", onPress: page.view.join }),
      page.view.needsPassword && createElement("input", { testID: "password", password: page.view.password }));
  }
  await act(async () => render(createElement(Read)));
  t.after(async () => act(async () => render(null)));
  if (hasService) {
    await act(async () => page.report({ isOn: true }));
  }
  return page;
}

const guest = { name: { text: "Guest", bytes: "R3Vlc3Q=" }, security: "open", bars: 3, hasWrongPassword: false };
const locked = { ...guest, security: "password" };
const other = { ...locked, name: { text: "Guest", bytes: "R3Vlc3Qg" } };

test("no service leaves setup offline without a scan or a write", async t => {
  const page = await open(t, false);
  assert.equal(page.view.nearby, undefined);
  assert.deepEqual(page.view.rows, []);
  await act(async () => page.press());
  assert.deepEqual(page.calls, []);
});

test("scan only while a working radio and the page are present, retry an ended scan once", async t => {
  const page = await open(t);
  assert.ok(page.isLooking);
  await act(async () => page.stop());
  await act(async () => { page.view.checkAgain(); page.view.checkAgain(); });
  assert.equal(page.checks, 1);
  await act(async () => page.report({ isOn: true, heldOffBy: "switch" }));
  assert.equal(page.isLooking, false);
  await act(async () => page.noService());
  assert.equal(page.view.nearby, undefined);
  await act(async () => render(null));
  assert.ok(page.hasStopped);
  assert.deepEqual(page.calls, []);
});

test("selecting a row is not confirmation and a lost reply never implies a connection", async t => {
  const page = await open(t);
  await act(async () => page.list(guest, locked, other));
  const before = page.view.rows;
  assert.equal(new Set(before.map(row => row.id)).size, 3);
  await act(async () => { page.list(other, guest, locked); page.view.choose(before[0]); });
  assert.equal(page.view.prompt, undefined);
  assert.deepEqual(page.view.rows.map(row => row.target), [guest, locked, other]);
  await act(async () => page.view.choose(page.view.rows[0]));
  await act(async () => { page.press("focus"); page.press("repeat"); });
  assert.deepEqual(page.calls, []);
  await act(async () => { page.press(); page.press(); });
  assert.equal(page.calls.length, 1);
  assert.equal(page.calls[0].method, "join");
  assert.deepEqual(page.calls[0].args, [guest]);
  await act(async () => page.calls[0].resolve({ kind: "notKnown" }));
  assert.equal(page.view.result.kind, "notKnown");
  assert.equal(page.view.rows[0].isConnected, false);
  await act(async () => page.report({ isOn: true, joined: guest }));
  assert.equal(page.view.rows[0].isConnected, true);
  assert.equal(page.calls.length, 1);
});

test("changing a saved profile or cancelling before Join drops the private field", async t => {
  const page = await open(t);
  await act(async () => page.list(locked));
  await act(async () => page.view.choose(page.view.rows[0]));
  await act(async () => page.press());
  await act(async () => page.fill());
  await act(async () => { page.list({ ...locked, savedId: "given" }); page.press(); });
  assert.equal(page.view.prompt, undefined);
  assert.equal(page.view.password.isEmpty, true);
  await act(async () => page.list(locked));
  await act(async () => page.view.choose(page.view.rows[0]));
  await act(async () => { page.fill(); page.view.dismiss(); page.press(); });
  assert.equal(page.view.password.isEmpty, true);
  assert.deepEqual(page.calls, []);
});

test("a protected join takes the native handle once and a retry needs fresh input", async t => {
  const page = await open(t);
  await act(async () => page.list(locked));
  await act(async () => page.view.choose(page.view.rows[0]));
  await act(async () => { page.fill(); page.press(); page.press(); });
  assert.equal(page.calls[0].method, "joinWithPassword");
  assert.deepEqual(page.calls[0].args, [locked, page.view.password]);
  assert.deepEqual(page.view.password.toJSON(), { isEmpty: false, isSame: false });
  await act(async () => page.calls[0].resolve({ kind: "notJoined", reason: "wrongPassword" }));
  assert.equal(page.view.password.isEmpty, true);
  assert.equal(page.view.result.reason, "wrongPassword");
  await act(async () => page.press());
  assert.equal(page.calls.length, 1);
  await act(async () => { page.fill(); page.press(); });
  await act(async () => page.calls[1].resolve({ kind: "refused", reason: "notAllowed" }));
  assert.equal(page.view.result.kind, "refused");
  assert.equal(page.view.prompt, undefined);
  assert.equal(page.view.password.isEmpty, true);
});

for (const reason of ["close", "expire", "lost network"]) {
  test(`a late reply after ${reason} leaves another field untouched`, async t => {
    const page = await open(t);
    await act(async () => page.list(locked, other));
    await act(async () => page.view.choose(page.view.rows[0]));
    await act(async () => { page.fill(); page.press(); });
    await act(async () => {
      if (reason === "close") {
        page.view.dismiss();
      } else if (reason === "expire") {
        page.expire();
      } else {
        page.list(other);
      }
    });
    assert.equal(page.view.prompt, undefined);
    assert.equal(page.view.password.isEmpty, true);
    await act(async () => page.view.choose(page.view.rows.find(row => row.target === other)));
    await act(async () => page.fill());
    await act(async () => page.calls[0].resolve({ kind: "notJoined", reason: "wrongPassword" }));
    assert.equal(page.view.password.isEmpty, false);
    assert.equal(page.view.prompt.target, other);
    assert.equal(page.view.result, undefined);
    assert.equal(page.calls.length, 1);
  });
}

test("list IDs reveal no network bytes and survive an earlier row disappearing", async t => {
  const page = await open(t);
  await act(async () => page.list(guest, locked, other));
  const before = page.view.rows.map(row => row.id);
  assert.ok(before.every(id => /^\d+$/.test(id)));
  await act(async () => page.list(other, locked));
  assert.deepEqual(page.view.rows.map(row => row.id), before.slice(1));
  await act(async () => page.list({ ...locked, savedId: "new" }, other));
  assert.equal(page.view.rows[0].id, before[2]);
  assert.ok(!before.includes(page.view.rows[1].id));
});

test("saved connection with a refused password can be retried only with a fresh protected field", async t => {
  const page = await open(t);
  const saved = { ...locked, savedId: "known" };
  await act(async () => page.list(saved));
  await act(async () => page.view.choose(page.view.rows[0]));
  assert.equal(page.view.needsPassword, false);
  await act(async () => page.press());
  await act(async () => page.calls[0].resolve({ kind: "notJoined", reason: "wrongPassword" }));
  assert.equal(page.view.needsPassword, true);
  await act(async () => page.press());
  assert.equal(page.calls.length, 1);
  await act(async () => { page.fill(); page.press(); });
  assert.equal(page.calls[1].method, "joinWithPassword");
  await act(async () => page.report({ isOn: true, joined: saved }));
  assert.equal(page.view.rows[0].isConnected, true);
  assert.equal(page.view.prompt, undefined);
  await act(async () => page.calls[1].resolve({ kind: "done", isSaved: false }));
  assert.equal(page.view.result.isSaved, false);
});
