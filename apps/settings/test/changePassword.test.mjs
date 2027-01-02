// Settings' real handlers and Kit password handles, with the host standing in for the native fields.
// Only the host knows when the entries agree. No password text goes into these events.
import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { join } from "node:path";
import { after, test } from "node:test";
import { pathToFileURL } from "node:url";
import { styleCompilerEsbuild } from "@rouge-kit/style/plugins";
import { startFakeAccounts } from "@rouge-kit/system/testing";
import { build } from "esbuild";
import { act, createElement } from "react";

const app = join(import.meta.dirname, "..");
const root = join(app, "../../build");
await mkdir(root, { recursive: true });
const dir = await mkdtemp(join(root, "settings-password-"));
after(() => rm(dir, { recursive: true, force: true }));
const bundle = join(dir, "settings.mjs");
await build({
  stdin: {
    contents: `export { Settings } from "./settings.tsx";
      export { useChangePassword } from "./useChangePassword.ts";
      export { useBatteryStatus } from "./useBatteryStatus.ts";
      export { useSettingsWindow } from "./useSettingsWindow.ts";
      export { useSleepTimes } from "./useSleepTimes.ts";
      export { fake, Fakes, realOf, render } from "@rouge-kit/react";`,
    resolveDir: join(app, "src"),
  },
  outfile: bundle, platform: "node", format: "esm", bundle: true,
  jsx: "automatic", jsxImportSource: "@rouge-kit/react",
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
  plugins: [styleCompilerEsbuild({ css: join(app, "src/app.css") })],
});

const ops = [];
// The window's places: the sidebar's rows are the core's, so a test goes to a page as a press on one does.
let nav;
let send;
globalThis.__kitHost = {
  connect(listener) { send = event => listener(JSON.stringify(event)); },
  apply(batch) {
    for (const op of JSON.parse(batch).ops) {
      ops.push(op);
      if (op[0] === "cp") {
        queueMicrotask(() => send({ t: "password", id: op[1], empty: true, same: false }));
      }
    }
  },
  request() { return "null"; },
  dropBytes() {},
};
globalThis.IS_REACT_ACT_ENVIRONMENT = true;
const { Settings, useChangePassword, useBatteryStatus, useSleepTimes, useSettingsWindow, fake, Fakes, realOf, render } =
  await import(pathToFileURL(bundle).href);

const fields = ["current", "new", "repeat"];
const id = name => ops.findLast(op => op[0] === "c" && op[3].id === "settings-" + name)?.[1];
const field = name => id("password-" + name);
const press = (name, early) => send({ t: "press", id: id(name), early });
const click = early => press("password-submit", early);
const enter = (early, name = "repeat") => send({ t: "submit", id: field(name), v: "", early });
const fill = (name, same = false) => send({ t: "password", id: field(name), empty: false, same });
const complete = () => { fill("current"); fill("new"); fill("repeat", true); };
const own = { id: "self", revision: 7, isSignedIn: true, may: ["setPassword"] };
const filled = { isEmpty: false, isSame: false };

function assertEmpty({ password, newPassword, repeat }) {
  assert.ok(password.isEmpty && newPassword.isEmpty && repeat.isEmpty);
}

// Deliver list changes and button presses in either order within one React turn.
async function open(t, service) {
  ops.length = 0;
  const page = { calls: [] };
  const accounts = {
    list: {
      family: "test accounts", name: "accounts.list",
      observe(onValue, onNoService, onUnknown) {
        page.report = changes => onValue({ own: { ...own, ...changes }, others: [{ id: "other", may: ["setPassword"] }] });
        page.noService = onNoService;
        page.unknown = onUnknown;
        return () => {};
      },
    },
  };
  const accountsService = {
    setPassword(change, options) {
      page.calls.push(change);
      page.signal = options?.signal;
      if (service) {
        page.reply = service.setPassword(change, options);
        return page.reply;
      }
      const { promise, resolve } = Promise.withResolvers();
      page.answer = resolve;
      return promise;
    },
  };
  const fakes = [
    fake(useSettingsWindow, (...args) => {
      nav = realOf(useSettingsWindow)(...args);
      return nav;
    }),
    fake(useBatteryStatus, () => ({ status: "unknown" })),
    fake(useSleepTimes, () => ({ state: { status: "checking" } })),
    fake(useChangePassword, (...args) => {
      page.state = realOf(useChangePassword)(...args);
      return page.state;
    }),
  ];
  await act(async () => render(createElement(Fakes, { fakes }, createElement(Settings, { accounts, accountsService }))));
  t.after(async () => act(async () => render(null)));
  await act(async () => nav.show({ page: "password" }));
  assert.equal(page.state.status, "unknown");
  await act(async () => page.report());
  assert.equal(page.state.status, "ready");
  return page;
}

for (const [action, submit, early] of [["Change Password", click, "focus"], ["Return", enter, "repeat"]]) {
  test(action + " focuses the first missing or mismatched field and submits only once", async t => {
    const page = await open(t);
    for (const [name, reason] of [["current", "empty"], ["new", "empty"], ["repeat", "empty"], ["repeat", "notSame"]]) {
      const start = ops.length;
      await act(async () => submit(undefined, name));
      assert.equal(page.state.invalid?.reason, reason);
      assert.equal(ops.slice(start).findLast(op => op[0] === "f")?.[1], field(name));
      assert.equal(page.calls.length, 0);
      await act(async () => fill(name, reason === "notSame"));
      assert.equal(page.state.invalid, undefined);
    }
    await act(async () => submit(early));
    assert.equal(page.calls.length, 0);
    // The last edit and Return or click can arrive before React renders again.
    await act(async () => { fill("repeat", false); submit(); });
    assert.equal(page.state.invalid?.reason, "notSame");
    assert.equal(page.calls.length, 0);
    await act(async () => fill("repeat", true));
    await act(async () => {
      submit();
      assert.equal(page.calls.length, 1);
      click();
      enter();
    });
    assert.equal(page.calls.length, 1);
    const [call] = page.calls;
    assert.equal(call.password, page.state.password);
    assert.equal(call.newPassword, page.state.newPassword);
    assert.equal(page.state.repeat.isSame, true);
    assert.deepEqual(JSON.parse(JSON.stringify(call)), { revision: 7, password: filled, newPassword: filled });
    assert.equal(page.state.isPending, true);
    await act(async () => { enter(); click(); });
    assert.equal(page.calls.length, 1);
    await act(async () => page.answer({ kind: "notKnown" }));
    assert.equal(page.state.result?.kind, "notKnown");
    assert.equal(page.state.isPending, false);
    assertEmpty(page.state);
    assert.equal(page.calls.length, 1);
  });
}

test("three private handles, with only the new one repeated, clear together on Escape, Clear or expiry", async t => {
  const page = await open(t);
  const handles = fields.map(name => {
    const [, , type, props] = ops.find(op => op[0] === "c" && op[1] === field(name));
    assert.equal(type, "input");
    assert.equal(props.secure, true);
    return props.password;
  });
  assert.equal(new Set(handles.map(handle => handle.key)).size, 3);
  assert.deepEqual(handles.map(handle => handle.repeats), [undefined, undefined, handles[1].key]);
  for (const cancel of [
    () => send({ t: "keydown", key: "Escape", id: field("new") }),
    () => press("password-clear"),
    () => send({ t: "password", id: field("current"), empty: true, same: false, expired: true }),
  ]) {
    await act(async () => complete());
    await act(async () => cancel());
    assertEmpty(page.state);
    assert.equal(page.state.invalid, undefined);
    assert.equal(page.calls.length, 0);
  }
});

test("the signed-in person's current rights, identity and revision must still match the page", async t => {
  const page = await open(t);
  for (const [change, status] of [
    [page.noService, "noService"], [page.unknown, "unknown"],
    [() => page.report({ may: ["change"] }), "notAllowed"],
    [() => page.report({ isSignedIn: false }), "notAllowed"],
    [() => page.report({ id: "replacement" }), "ready"],
    [() => page.report({ revision: 8 }), "ready"],
  ]) {
    await act(async () => complete());
    await act(async () => { change(); click(); enter(); });
    assert.equal(page.calls.length, 0);
    assert.equal(page.state.status, status);
    assert.equal(page.state.canChange, status === "ready");
    assertEmpty(page.state);
    await act(async () => page.report());
    assertEmpty(page.state);
  }
});

test("a reply for a previous account cannot clear or confirm the new person's entries", async t => {
  const page = await open(t);
  await act(async () => { complete(); enter(); });
  assert.equal(page.state.isPending, true);
  await act(async () => page.report({ id: "replacement" }));
  assert.equal(page.signal.aborted, true);
  assertEmpty(page.state);
  await act(async () => complete());
  await act(async () => page.answer({ kind: "done", revision: 8 }));
  assert.equal(page.state.result, undefined);
  assert.equal(page.state.repeat.isSame, true);
  assert.equal(page.state.canChange, true);
});

test("reopening Password preserves a pending call and the required wait, without replaying it", async t => {
  const page = await open(t);
  t.mock.timers.enable({ apis: ["Date", "setTimeout"] });
  await act(async () => { complete(); click(); });
  await act(async () => nav.show({ page: "battery" }));
  await act(async () => nav.show({ page: "password" }));
  assertEmpty(page.state);
  assert.equal(page.state.isPending, true);
  await act(async () => page.answer({ kind: "refused", reason: "wrong", seconds: 2 }));
  assert.equal(page.state.invalid, undefined);
  assert.equal(page.state.seconds, 2);
  await act(async () => complete());
  await act(async () => t.mock.timers.tick(1000));
  assert.equal(page.state.seconds, 1);
  await act(async () => { enter(); click(); });
  await act(async () => t.mock.timers.tick(1000));
  assert.equal(page.state.canChange, true);
  assert.equal(page.calls.length, 1);
  await act(async () => enter());
  assert.equal(page.calls.length, 2);
});

test("a refusal can be corrected and only a fresh press sends the change again", async t => {
  const account = { own: true, account: own.id, revision: 7, name: "reader", administrator: false, may: ["password"] };
  let sent;
  const standIn = await startFakeAccounts({ version: 1, complete: true, accounts: [account] }, (call, serve) => {
    if (standIn.calls.length === 1) {
      sent = call.parameters;
      call.fail("Refused", { reason: "wrong" });
    } else {
      void serve();
    }
  });
  t.after(standIn.stop);
  const page = await open(t, standIn.service);
  await act(async () => complete());
  await act(async () => { enter(); await page.reply; });
  assert.deepEqual(sent, { revision: 7, password: filled, new_password: filled });
  assert.equal(page.state.invalid?.reason, "wrong");
  assert.equal(page.state.password.isEmpty, true);
  assert.deepEqual(standIn.calls, ["SetPassword"]);
  await act(async () => complete());
  assert.equal(page.state.invalid, undefined);
  assert.equal(page.state.result, undefined);
  await act(async () => { click(); await page.reply; });
  await act(async () => page.report({ revision: 8 }));
  assert.deepEqual(page.state.result, { kind: "done", revision: 8 });
  assertEmpty(page.state);
  await act(async () => page.report({ revision: 9 }));
  assert.equal(page.state.result, undefined);
  assert.deepEqual(standIn.calls, ["SetPassword", "SetPassword"]);
});
