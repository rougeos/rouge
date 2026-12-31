// Use the real Settings window and Kit password handle. The host reports only whether the field is empty.
import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { join } from "node:path";
import { after, test } from "node:test";
import { setTimeout as sleep } from "node:timers/promises";
import { pathToFileURL } from "node:url";
import { styleCompilerEsbuild } from "@rouge-kit/style/plugins";
import { startFakeAccounts } from "@rouge-kit/system/testing";
import { build } from "esbuild";
import { act, createElement } from "react";

const app = join(import.meta.dirname, "..");
const root = join(app, "../../build");
await mkdir(root, { recursive: true });
const dir = await mkdtemp(join(root, "settings-developer-"));
after(() => rm(dir, { recursive: true, force: true }));
const bundle = join(dir, "settings.mjs");
await build({
  stdin: {
    contents: `export { canStartSettings, waitForAccount } from "./useAccount.ts";
      export { Settings } from "./settings.tsx";
      export { useDeveloperMode } from "./useDeveloperMode.ts";
      export { useBatteryStatus } from "./useBatteryStatus.ts";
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
const { canStartSettings, waitForAccount, Settings, useDeveloperMode, useBatteryStatus, useSleepTimes, fake, Fakes, realOf, render } =
  await import(pathToFileURL(bundle).href);

const id = name => {
  const op = ops.findLast(op => op[0] === "c" && op[3].id === "settings-" + name);
  assert.ok(op, name);
  return op[1];
};
const press = name => send({ t: "press", id: id(name) });
const fill = () => send({ t: "password", id: id("developer-password"), empty: false, same: false });
const submit = () => press("developer-enable-confirm");
const own = { id: "self", revision: 7, isAdministrator: true, isSignedIn: true, may: ["setDevMode"], hasDevMode: false };

function source() {
  const accounts = {
    list: {
      family: "test accounts", name: "accounts.list",
      observe(value, noService, unknown) {
        accounts.report = changes => {
          const list = { own: { ...own, ...changes }, others: [{ ...own, id: "other" }] };
          accounts.reading = { kind: "value", value: list };
          value(list);
        };
        accounts.noService = noService;
        accounts.unknown = unknown;
        return () => { accounts.stopped = true; };
      },
    },
    reads: 0,
    async read() { accounts.reads++; return accounts.reading; },
  };
  return accounts;
}

test("startup waits through missing service and unsigned accounts on the desktop, then releases the watch", async () => {
  const accounts = source();
  const ready = waitForAccount(accounts, "Example:Rouge");
  accounts.noService();
  assert.equal(canStartSettings(accounts, "Example:Rouge"), false);
  accounts.unknown();
  assert.equal(canStartSettings(accounts, undefined), false);
  accounts.report({ isSignedIn: false });
  assert.equal(canStartSettings(accounts, "Example:Rouge"), false);
  accounts.report({ isSignedIn: true });
  const release = await ready;
  assert.equal(typeof release, "function");
  assert.ok(!accounts.stopped);
  accounts.unknown();
  assert.equal(canStartSettings(accounts, "Example:Rouge"), false);
  release();
  assert.equal(accounts.stopped, true);
});

test("startup on the desktop times out without an account, while standalone Settings accepts no service", async () => {
  for (const desktop of ["Rouge", undefined]) {
    const accounts = source();
    const ready = waitForAccount(accounts, desktop, 10);
    accounts.noService();
    const release = await ready;
    if (desktop === "Rouge") assert.equal(release, undefined);
    else release();
    assert.equal(accounts.stopped, true);
  }
});

async function until(condition) {
  const end = performance.now() + 5000;
  while (!condition()) {
    assert.ok(performance.now() < end, String(condition));
    await act(async () => sleep(5));
  }
}

async function open(t, fixture) {
  ops.length = 0;
  const page = { calls: [] };
  const accounts = fixture?.accounts ?? source();
  const request = method => (change, options) => {
    const { promise, resolve } = Promise.withResolvers();
    page.calls.push({ method, change, signal: options?.signal });
    page.answer = resolve;
    return promise;
  };
  const accountsService = fixture?.service ?? { turnOnDevMode: request("on"), turnOffDevMode: request("off") };
  const fakes = [
    fake(useBatteryStatus, () => ({ status: "unknown" })),
    fake(useSleepTimes, () => ({ state: { status: "checking" } })),
    fake(useDeveloperMode, (...args) => {
      page.state = realOf(useDeveloperMode)(...args);
      return page.state;
    }),
  ];
  await act(async () => render(createElement(Fakes, { fakes }, createElement(Settings, { accounts, accountsService }))));
  t.after(async () => act(async () => render(null)));
  if (fixture) await until(() => ops.some(op => op[0] === "c" && op[3].id === "settings-area-account"));
  else await act(async () => accounts.report());
  await act(async () => press("area-account"));
  assert.equal(page.state.isOn, false);
  return { page, accounts };
}

async function enable() {
  await act(async () => press("developer-mode"));
  await act(async () => fill());
}

test("a changed account invalidates an open confirmation even if the press arrives in the same turn", async t => {
  const { page, accounts } = await open(t);
  for (const change of [{ may: [] }, { isAdministrator: false }, { hasDevMode: undefined },
    { id: "replacement" }, { revision: 8 }, { isSignedIn: false }, "unknown", "noService"]) {
    await enable();
    assert.equal(page.state.password.isEmpty, false);
    await act(async () => {
      if (typeof change === "string") accounts[change]();
      else accounts.report(change);
      submit();
    });
    assert.deepEqual(page.calls, []);
    assert.equal(page.state.password.isEmpty, true);
    assert.equal(page.state.isConfirming, false);
    if (!change.id && !change.revision) {
      assert.equal(page.state.isOn, undefined);
      assert.equal(page.state.canChange, false);
    }
    await act(async () => accounts.report());
    await act(async () => press("area-account"));
  }
});

test("cancel and a wrong password clear the protected handle, and a stale press cannot retry", async t => {
  const { page } = await open(t);
  await act(async () => press("developer-mode"));
  await act(async () => submit());
  assert.deepEqual(page.calls, []);
  await act(async () => fill());
  const field = id("developer-password");
  const input = ops.findLast(op => op[0] === "c" && op[1] === field);
  assert.equal(input[3].secure, true);
  await act(async () => { press("developer-enable-cancel"); submit(); });
  assert.equal(page.state.password.isEmpty, true);
  assert.deepEqual(page.calls, []);
  await enable();
  await act(async () => { submit(); submit(); });
  assert.equal(page.state.isPending, true);
  assert.equal(page.calls.length, 1);
  assert.equal(page.calls[0].change.password, page.state.password);
  await act(async () => page.answer({ kind: "refused", reason: "wrong" }));
  assert.equal(page.state.password.isEmpty, true);
  assert.equal(page.state.result?.reason, "wrong");
  assert.equal(page.state.isOn, false);
  assert.equal(page.calls.length, 1);
});

test("Hide clears the field while the window keeps one pending request across visits", async t => {
  const { page, accounts } = await open(t);
  await enable();
  await act(async () => submit());
  assert.equal(page.state.isPending, true);
  await act(async () => press("developer-enable-cancel"));
  assert.equal(page.state.isConfirming, false);
  assert.equal(page.state.password.isEmpty, true);
  await act(async () => press("area-battery"));
  await act(async () => press("area-account"));
  await act(async () => press("developer-mode"));
  assert.equal(page.state.isConfirming, false);
  assert.equal(page.state.isPending, true);
  assert.equal(page.state.canChange, false);
  assert.equal(page.calls.length, 1);
  assert.equal(page.calls[0].signal.aborted, false);
  await act(async () => page.answer({ kind: "done", revision: 8 }));
  await act(async () => accounts.report({ revision: 8, hasDevMode: true }));
  assert.equal(page.state.isOn, true);
  assert.equal(page.state.canChange, true);
  assert.equal(page.calls.length, 1);
});

for (const result of [{ kind: "done", revision: 8 }, { kind: "notKnown" }]) {
  test(result.kind + " cannot turn the switch on until the account confirms it", async t => {
    const { page, accounts } = await open(t);
    await enable();
    await act(async () => submit());
    const before = accounts.reads;
    await act(async () => page.answer(result));
    assert.ok(accounts.reads > before);
    assert.equal(page.state.isOn, false);
    assert.equal(page.state.canChange, false);
    await act(async () => press("developer-mode"));
    assert.equal(page.state.isConfirming, false);
    assert.equal(page.state.password.isEmpty, true);
    if (result.kind === "notKnown") {
      const previous = accounts.reads;
      await act(async () => press("developer-refresh"));
      assert.equal(accounts.reads, previous + 1);
    }
    await act(async () => accounts.report({ revision: 8, hasDevMode: true }));
    assert.equal(page.state.isOn, true);
    assert.equal(page.calls.length, 1);
    await act(async () => press("developer-mode"));
    await act(async () => press("developer-stop-cancel"));
    assert.equal(page.state.isOn, true);
    assert.equal(page.calls.length, 1);
  });
}

test("the account file and service confirm both changes, with a protected field only for Turn On", async t => {
  const sent = [];
  const account = { own: true, account: "self", revision: 7, name: "tester", administrator: true,
    signed_in: true, dev_mode: false, may: ["dev_mode"] };
  const fixture = await startFakeAccounts({ version: 1, complete: true, accounts: [account] }, (call, serve) => {
    sent.push(call.parameters);
    void serve();
  });
  t.after(fixture.stop);
  const { page } = await open(t, fixture);
  await enable();
  await act(async () => submit());
  await until(() => page.state.isOn && page.state.canChange);
  await act(async () => press("developer-mode"));
  await act(async () => press("developer-stop-confirm"));
  await until(() => page.state.isOn === false && page.state.canChange);
  assert.deepEqual(fixture.calls, ["SetDevMode", "SetDevMode"]);
  assert.deepEqual(sent, [
    { revision: 7, dev_mode: true, password: { isEmpty: false, isSame: false } },
    { revision: 8, dev_mode: false },
  ]);
});
