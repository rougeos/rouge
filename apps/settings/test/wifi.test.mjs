// Exercise the actual subscriptions and native password handle over generated readings.
// Neither the network service nor a native window is involved.
import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { join } from "node:path";
import { after, test } from "node:test";
import { pathToFileURL } from "node:url";
import { build } from "esbuild";
import { act, createElement } from "react";

const root = join(import.meta.dirname, "../../../build");
await mkdir(root, { recursive: true });
const dir = await mkdtemp(join(root, "settings-wifi-"));
after(() => rm(dir, { recursive: true, force: true }));
const bundle = join(dir, "wifi.mjs");
await build({
  stdin: {
    contents: `export { useWifi } from "./useWifi.ts";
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
const { Window, render, useWifi } = await import(pathToFileURL(bundle).href);

async function open(t) {
  let nearby = { kind: "asking" };
  let refresh;
  let onPress;
  const page = {
    calls: [],
    checks: 0,
    list(next) { nearby = next; refresh(); },
    press(handler, early) {
      onPress = handler;
      send({ t: "press", id: ids.get("button"), early });
    },
    fill() { send({ t: "password", id: ids.get("field"), empty: false, same: false }); },
    submit() { send({ t: "submit", id: ids.get("field"), v: "" }); },
  };
  const request = method => (...args) => {
    const { promise, resolve } = Promise.withResolvers();
    page.calls.push([method, ...args]);
    page.answer = resolve;
    return promise;
  };
  const service = {
    state: {
      name: "network.state", family: "generated wifi",
      observe(value, noService, unknown) {
        page.report = wifi => value({ wifi });
        page.noService = noService;
        page.unknown = unknown;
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
      askAgain() { page.checks++; page.list({ kind: "asking" }); },
    },
    setWifi: request("setWifi"), leave: request("leave"),
    join: request("join"), joinWithPassword: request("joinWithPassword"),
  };

  function Read() {
    page.state = useWifi(service);
    return createElement(Window, { title: "Test", onClose() {} },
      createElement("view", { testID: "button", onPress: () => onPress() }),
      page.state.prompt && createElement("input", { testID: "field", password: page.state.password, onSubmit: page.state.onSubmit }));
  }
  await act(async () => render(createElement(Read)));
  t.after(async () => act(async () => render(null)));
  return page;
}

const on = { isOn: true };
const first = { name: { text: "Guest", bytes: "R3Vlc3Q=" }, security: "open", bars: 3, hasWrongPassword: false };
const second = { ...first, name: { text: "Guest", bytes: "R3Vlc3Qg" } };
const locked = { ...first, security: "password" };
const saved = { ...locked, savedId: "known" };
const list = (...networks) => ({ kind: "list", networks, isLooking: false, isComplete: true });

test("scan only with a working radio, ask again explicitly and stop on leaving the page", async t => {
  const page = await open(t);
  assert.equal(page.state.value.kind, "unknown");
  assert.equal(page.state.onSwitch, undefined);
  await act(async () => page.noService());
  assert.equal(page.state.value.kind, "noService");
  await act(async () => page.report(undefined));
  assert.equal(page.state.value.kind, "value");
  assert.equal(page.state.onSwitch, undefined);
  await act(async () => page.report({ ...on, heldOffBy: "switch" }));
  assert.equal(page.state.onSwitch, undefined);
  assert.equal(page.state.nearby, undefined);
  await act(async () => page.report({ isOn: false }));
  const stale = page.state.onSwitch;
  await act(async () => { page.report(on); stale(true); });
  assert.equal(page.isLooking, true);
  assert.equal(page.state.nearby.kind, "asking");
  await act(async () => page.list({ kind: "ended", reason: "lost" }));
  assert.equal(page.checks, 0);
  await act(async () => { page.state.onCheck(); page.state.onCheck(); });
  assert.equal(page.checks, 1);
  await act(async () => { page.state.onSwitch(false); page.state.onSwitch(false); });
  assert.equal(page.state.value.value.wifi.isOn, true);
  assert.equal(page.state.pending, "switch");
  await act(async () => page.answer({ kind: "refused", reason: "notAllowed" }));
  assert.equal(page.state.answer.reason, "notAllowed");
  await act(async () => page.unknown());
  assert.equal(page.isLooking, false);
  await act(async () => page.report(on));
  const old = page.state.onSwitch;
  await act(async () => render(null));
  old(false);
  assert.equal(page.hasStopped, true);
  assert.equal(page.isLooking, false);
  assert.deepEqual(page.calls, [["setWifi", false]]);
});

test("same-looking networks keep separate identities and a lost join is never repeated", async t => {
  const page = await open(t);
  await act(async () => page.report({ ...on, joined: first }));
  await act(async () => page.list(list(first, second, saved, { ...first, security: "enterprise" })));
  const stale = page.state.rows[0];
  assert.deepEqual(page.state.rows.map(r => r.number), [2, 3, 4]);
  assert.equal(page.state.rows[2].canJoin, false);
  await act(async () => {
    page.list(list(saved, second));
    page.press(() => page.state.onJoin(stale));
  });
  assert.equal(page.state.rows[0].target, second);
  await act(async () => {
    page.press(() => page.state.onJoin(stale));
    page.press(() => page.state.onJoin(page.state.rows[1]), "repeat");
    page.press(() => page.state.onJoin(page.state.rows[1]));
    page.press(() => page.state.onJoin(page.state.rows[0]));
  });
  assert.deepEqual(page.calls, [["join", saved]]);
  assert.equal(page.state.pending, "join");
  assert.equal(page.state.onLeave, undefined);
  await act(async () => page.answer({ kind: "notKnown" }));
  assert.equal(page.state.value.value.wifi.joined, first);
  assert.equal(page.state.answer.kind, "notKnown");
  await act(async () => page.report({ ...on, joining: saved, joined: first }));
  assert.equal(page.state.onLeave, undefined);
  await act(async () => page.report({ ...on, joined: saved }));
  await act(async () => page.press(page.state.onLeave));
  await act(async () => page.answer({ kind: "done" }));
  assert.equal(page.state.value.value.wifi.joined, saved);
  await act(async () => page.report(on));
  await act(async () => page.press(() => page.state.onJoin(page.state.rows[0])));
  assert.deepEqual(page.calls, [["join", saved], ["leave"], ["join", second]]);
  await act(async () => page.answer({ kind: "done", isSaved: false }));
  assert.equal(page.state.answer.isSaved, false);
});

test("a changed saved ID retires the field, and only a fresh private handle can join", async t => {
  const page = await open(t);
  await act(async () => page.report(on));
  await act(async () => page.list(list({ ...saved, hasWrongPassword: true })));
  const choose = () => page.press(() => page.state.onJoin(page.state.rows[0]));
  await act(async () => choose());
  assert.equal(page.state.prompt.target.savedId, saved.savedId);
  await act(async () => page.fill());
  await act(async () => { page.list(list(locked)); page.submit(); });
  assert.equal(page.state.password.isEmpty, true);
  assert.equal(page.state.prompt, undefined);
  await act(async () => choose());
  await act(async () => page.submit());
  assert.equal(page.state.invalid, "empty");
  assert.deepEqual(page.calls, []);
  await act(async () => { page.fill(); page.submit(); page.submit(); });
  assert.deepEqual(page.calls, [["joinWithPassword", locked, page.state.password]]);
  assert.deepEqual(page.state.password.toJSON(), { isEmpty: false, isSame: false });
  await act(async () => page.answer({ kind: "notJoined", reason: "wrongPassword" }));
  assert.equal(page.state.password.isEmpty, true);
  assert.equal(page.state.invalid, "wrong");
  await act(async () => { page.fill(); page.state.onCancel(); page.submit(); });
  assert.equal(page.state.prompt, undefined);
  assert.equal(page.state.password.isEmpty, true);
  assert.equal(page.calls.length, 1);
});
