// Use the real Settings window and Kit password handle. The host reports only whether the field is empty.
import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { join } from "node:path";
import { after, test } from "node:test";
import { setTimeout as sleep } from "node:timers/promises";
import { pathToFileURL } from "node:url";
import { styleCompilerEsbuild } from "@rouge-kit/style/plugins";
import { startFakeAccounts, startFakeEnvironments } from "@rouge-kit/system/testing";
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
      export { useEnvironments } from "./useEnvironments.ts";
      export { useEnvironmentLinks } from "./useEnvironmentLinks.ts";
      export { useEnvironmentFolders } from "./useEnvironmentFolders.ts";
      export { useProjectsFolder } from "./useProjectsFolder.ts";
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
const labels = new Map();
let send;
let nextDrawing = 0;
globalThis.__kitHost = {
  connect(listener) { send = event => listener(JSON.stringify(event)); },
  apply(batch) {
    for (const op of JSON.parse(batch).ops) {
      ops.push(op);
      if (op[0] === "c" && op[3].text !== undefined) labels.set(op[1], op[3].text);
      if (op[0] === "u" && "text" in op[2]) labels.set(op[1], op[2].text);
      if (op[0] === "t") labels.set(op[1], op[2]);
      if (op[0] === "d") labels.delete(op[2]);
      if (op[0] === "fp") {
        queueMicrotask(() => send({ t: "focusplace", ask: op[2] }));
      }
      if (op[0] === "cp") {
        queueMicrotask(() => send({ t: "password", id: op[1], empty: true, same: false }));
      }
    }
  },
  drawOwnSvg() { return { id: ++nextDrawing, release() {} }; },
  request() { return "null"; },
  dropBytes() {},
};
globalThis.IS_REACT_ACT_ENVIRONMENT = true;
const {
  canStartSettings, waitForAccount, Settings, useDeveloperMode, useBatteryStatus, useSleepTimes,
  useEnvironments, useEnvironmentLinks, useEnvironmentFolders, useProjectsFolder, fake, Fakes, realOf, render, useSettingsWindow,
} = await import(pathToFileURL(bundle).href);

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

async function open(t, fixture, extra = []) {
  ops.length = 0;
  labels.clear();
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
    ...extra,
    fake(useSettingsWindow, (...args) => {
      nav = realOf(useSettingsWindow)(...args);
      return nav;
    }),
    fake(useBatteryStatus, () => ({ status: "unknown" })),
    fake(useSleepTimes, () => ({ state: { status: "checking" } })),
    fake(useDeveloperMode, (...args) => {
      page.state = realOf(useDeveloperMode)(...args);
      return page.state;
    }),
  ];
  await act(async () => render(createElement(Fakes, { fakes }, createElement(Settings, { accounts, accountsService }))));
  t.after(async () => act(async () => render(null)));
  if (!fixture) await act(async () => accounts.report());
  await act(async () => nav.show({ page: "account" }));
  if (fixture) await until(() => page.state?.isOn === false);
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
    await act(async () => nav.show({ page: "account" }));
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
  await act(async () => nav.show({ page: "battery" }));
  await act(async () => nav.show({ page: "account" }));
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

test("Developer Mode opens the live Environments page and each editor keeps its other link", async t => {
  const projects = join(dir, "Projects");
  const second = join(dir, "Other");
  const editor = "org.example.Editor";
  const installed = {
    id: editor, place: "account", source: "example", commit: "build", installation: { kind: "value", value: "first" },
  };
  const writes = [];
  const service = await startFakeEnvironments({
    environments: [
      { id: "dev", name: "Development", folders: [projects], image: "old.example/system:1" },
      { id: "tools", name: "Tools", folders: [second] },
      { id: "earlier", name: "Earlier", folders: [], image: "example/past:13" },
    ],
    images: [
      { id: "small", name: "Small", image: "example/small:1", isDefault: false },
      { id: "full", name: "Full", image: "example/full:1", isDefault: true },
    ],
    pastImages: [{ name: "Debian 13", image: "example/past:13" }],
    links: { [editor]: ["dev", "tools"] },
    linkableApps: [editor],
  }, (call, serve) => {
    if (["Create", "SetColor", "Rename", "SetFolders", "Unlink", "Link"].includes(call.method)) {
      writes.push([call.method, call.parameters]);
    }
    serve();
  });
  const data = {
    environments: service.developmentEnvironments,
    images: service.developmentEnvironmentsService.images,
  };
  // The environments may already be on screen while eligibility is still being read.
  const eligibility = Promise.withResolvers();
  const inventory = {
    links: service.links,
    linkableApps: async options => {
      await eligibility.promise;
      return service.linksService.linkableApps(options);
    },
    names: {
      family: "test", name: "apps.names",
      observe(publish) {
        publish({ names: new Map([[editor, "Editor"]]) });
        return () => {};
      },
    },
    follow: () => ({ mark: () => () => true, stop() {} }),
    list: async () => ({ kind: "done", value: { apps: [installed, { ...installed, id: "other" }], imageApps: "known" } }),
    readApp: async () => ({ kind: "installed", app: installed }),
  };
  let page;
  let links;
  let chosen;
  const { accounts } = await open(t, undefined, [
    fake(useEnvironments, () => {
      page = realOf(useEnvironments)(service.developmentEnvironmentsService, data);
      return page;
    }),
    fake(useEnvironmentLinks, () => {
      links = realOf(useEnvironmentLinks)(service.linksService, inventory);
      return links;
    }),
    fake(useProjectsFolder, () => ({ isPending: false, path: projects })),
    fake(useEnvironmentFolders, (paths, isDisabled, change) => ({
      home: dir, places: [{ kind: "projects", path: projects }], canChoose: !isDisabled,
      isChoosing: false, choose: () => { if (chosen) change([...paths, chosen]); },
    })),
  ]);
  t.after(service.stop);
  const hit = name => act(async () => press("environments-" + name));
  const type = name => act(async () => send({ t: "input", id: id("environments-name"), v: name, seq: 1 }));
  const ready = () => until(() => page?.status === "ready" && page.imagesStatus === "ready" &&
    !page.isSaving && links?.status === "ready" && !links.saving);
  const has = name => ops.some(op => op[0] === "c" && op[3].id === "settings-environments-" + name);
  const text = word => Array.from(labels.values()).some(label => label?.includes(word));
  assert.ok(!ops.some(op => op[0] === "c" && op[3].id === "settings-tabs-environments"));
  await act(async () => accounts.report({ revision: 8, hasDevMode: true }));
  await act(async () => nav.show({ page: "environments" }));
  await until(() => page?.status === "ready");
  assert.ok(text("old.example/system:1"));
  assert.ok(text("1 folder"));
  assert.ok(!text("0 apps"));
  await act(async () => eligibility.resolve());
  await ready();
  assert.ok(text("1 folder, 1 app"));
  assert.ok(text("Debian 13"));
  assert.ok(!text("example/past:13"));
  await hit("new");
  assert.ok(text("Full"));
  await type("Website");
  await hit("image");
  const choices = ops.filter(op => op[0] === "c" && /^settings-environments-image-list-.+-label$/.test(op[3].id))
    .map(op => op[3].id.slice("settings-environments-image-list-".length, -"-label".length));
  assert.deepEqual([...new Set(choices)].sort(), ["full", "small"]);
  await hit("image-list-small");
  await hit("draft-add"); // Cancel
  chosen = second;
  await hit("draft-add");
  await act(async () => send({ t: "press", id: id("environments-edit-confirm"), early: true }));
  assert.deepEqual(writes, []);
  await hit("edit-confirm");
  await ready();
  assert.deepEqual(writes, [["Create", { name: "Website", image: "small", folders: [projects, second] }]]);
  const created = page.environments.find(one => one.name === "Website");
  assert.equal(created.image, "example/small:1");
  assert.ok(has("rename"));
  await hit("rename");
  await type("Site");
  await hit("edit-confirm");
  await ready();
  await hit("color-purple");
  await ready();
  await hit("folders-remove-1");
  await ready();
  const changed = page.environments.find(one => one.id === created.id);
  assert.equal(changed.name, "Site");
  assert.equal(changed.color, "purple");
  assert.deepEqual(changed.folders, [projects]);
  await act(async () => nav.back());
  await hit("dev");
  assert.ok(!has("other"));
  await hit(editor);
  assert.ok(text("New commands will run in"));
  await hit("confirm-confirm");
  await ready();
  assert.deepEqual(links.apps[0].linked, ["tools"]);
  await hit(editor);
  await hit("confirm-confirm");
  await ready();
  assert.deepEqual(links.apps[0].linked, ["tools", "dev"]);
  assert.deepEqual(writes.map(([name]) => name), ["Create", "Rename", "SetColor", "SetFolders", "Unlink", "Link"]);
  const before = ops.length;
  await act(async () => accounts.report({ revision: 9, hasDevMode: false }));
  // With the mode off again the window is on the account, where Developer Mode is, with no tabs.
  assert.equal(nav.place.page, "environments");
  // The account is drawn a moment after the page under it is gone.
  await until(() => ops.slice(before).some(op => op[0] === "c" && op[3].id === "settings-developer-mode"));
});
