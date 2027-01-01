// A live Settings controller. Keep the service's reply and the watched list
// independent so either can arrive first, or fail without the other.
import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { join } from "node:path";
import { after, test } from "node:test";
import { pathToFileURL } from "node:url";
import { setTimeout as sleep } from "node:timers/promises";
import { startFakeEnvironments } from "@rouge-kit/system/testing";
import { build } from "esbuild";
import { act, createElement } from "react";

const app = join(import.meta.dirname, "..");
const root = join(app, "../../build");
await mkdir(root, { recursive: true });
const dir = await mkdtemp(join(root, "settings-environments-"));
after(() => rm(dir, { recursive: true, force: true }));
const bundle = join(dir, "environments.mjs");
await build({
  stdin: {
    contents: `
      export { useEnvironments } from "./useEnvironments.ts";
      export { useEnvironmentLinks } from "./useEnvironmentLinks.ts";
      export { setupSummary } from "./environmentSetup.ts";
      export { Window, render } from "@rouge-kit/react";
      export { environmentsAt } from "@rouge-kit/system/environments";`,
    resolveDir: join(app, "src"),
  },
  outfile: bundle,
  platform: "node",
  format: "esm",
  bundle: true,
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
});

let send;
let windowId;
globalThis.__kitHost = {
  connect(hear) {
    send = (event) => hear(JSON.stringify(event));
  },
  apply(batch) {
    for (const [op, id, tag] of JSON.parse(batch).ops) {
      if (op === "c" && tag === "window") {
        windowId = id;
      }
    }
  },
  request() {
    return "null";
  },
  dropBytes() {},
};
globalThis.IS_REACT_ACT_ENVIRONMENT = true;
const { useEnvironments, useEnvironmentLinks, environmentsAt, render, setupSummary, Window } = await import(pathToFileURL(bundle).href);

const images = [
  { id: "z", image: "example/z:1", name: "Z 1", isDefault: false },
  { id: "a", image: "example/a:2", name: "A 2", isDefault: true },
];
const folders = ["/user/Projects"];
const tools = {
  id: "a",
  name: "Tools",
  color: "blue",
  image: "example/old:1",
  folders,
  state: "running",
};

async function open(t, overrides = {}) {
  const state = {
    writes: [],
    scans: [],
    reads: 0,
    images: { kind: "read", images },
    result: { kind: "done" },
    ...overrides,
  };
  const source = {
    environments: {
      list: {
        family: "test environments",
        name: "environments.list",
        observe(report, unavailable, failed) {
          state.list = (...environments) => report({ kind: "read", environments });
          state.refuse = () => report({ kind: "refused", reason: "notAllowed" });
          state.unavailable = unavailable;
          state.failed = failed;
          state.list(tools);
          return () => {
            state.hasStopped = true;
          };
        },
      },
      async refresh() {
        state.reads++;
        return state.read?.() ?? { isCurrent: true };
      },
    },
    async images({ signal }) {
      state.scans.push(signal);
      return state.images;
    },
  };
  const writer = Object.fromEntries(
    ["create", "rename", "setColor", "setFolders", "fetch", "stop", "remove"].map((method) => [
      method,
      async (...args) => {
        state.writes.push([method, ...args]);
        return state.result;
      },
    ]),
  );
  function Read() {
    state.page = useEnvironments(writer, source);
    return null;
  }
  state.close = () => act(async () => render(null));
  t.after(state.close);
  await act(async () =>
    render(createElement(Window, { title: "Test", onClose() {} }, createElement(Read))),
  );
  return state;
}

test("the list follows changes and focus without reloading the image choices", async (t) => {
  const state = await open(t);
  assert.equal(state.page.status, "ready");
  assert.equal(state.page.imagesStatus, "ready");
  assert.deepEqual(state.page.images, images);
  assert.deepEqual(state.page.environments, [{ ...tools, isRestartNeeded: false }]);
  const { clearProblem } = state.page;
  await act(async () => state.list({ ...tools, name: "Website" }));
  assert.equal(state.page.environments[0].name, "Website");
  const before = state.reads;
  assert.ok(windowId);
  await act(async () => send({ t: "windowfocus", root: windowId, on: true, ms: 1 }));
  assert.equal(state.reads, before + 1);
  assert.equal(state.scans.length, 1);
  await act(async () => state.page.refresh());
  assert.equal(state.scans.length, 2);
  assert.equal(state.page.clearProblem, clearProblem);
});

test("a failed read keeps the last list read-only, a refusal or missing service is distinct from empty", async (t) => {
  const state = await open(t);
  await act(async () => state.failed());
  assert.equal(state.page.status, "failed");
  assert.deepEqual(state.page.environments, [{ ...tools, isRestartNeeded: false }]);
  await act(async () => state.page.setFolders(tools, ["/user/New"]));
  assert.deepEqual(state.writes, []);
  await act(async () => state.refuse());
  assert.equal(state.page.status, "refused");
  await act(async () => state.unavailable());
  assert.equal(state.page.status, "unavailable");
  await act(async () => state.list());
  assert.equal(state.page.status, "ready");
  assert.deepEqual(state.page.environments, []);
});

test("image failures leave saved environments readable and cannot enable an unlisted image or color", async (t) => {
  const state = await open(t);
  for (const [kind, status] of [
    ["refused", "refused"],
    ["noService", "unavailable"],
    ["notRead", "failed"],
    ["unsupported", "unsupported"],
  ]) {
    state.images = { kind, reason: "failed" };
    await act(async () => state.page.refresh());
    assert.equal(state.page.imagesStatus, status);
    assert.deepEqual(state.page.images, []);
    assert.equal(state.page.status, "ready");
    await act(async () => state.page.create("Website", "a", folders));
    await act(async () => state.page.setColor(tools, "orange"));
  }
  assert.deepEqual(state.writes, []);
});

test("creating sends the selected image and exact folders once, even when the next reading times out", async (t) => {
  const state = await open(t);
  const pending = Promise.withResolvers();
  state.result = pending.promise;
  state.read = () => ({ isCurrent: false });
  let saved;
  await act(async () => {
    saved = state.page.create("Website", "z", folders);
    assert.equal(await state.page.create("Website", "z", folders), undefined);
    state.page.setColor(tools, "orange");
  });
  assert.equal(state.page.isSaving, true);
  assert.deepEqual(state.writes, [["create", "Website", folders, { image: "z" }]]);
  await act(async () => {
    pending.resolve({ kind: "done", environment: "site" });
    assert.equal(await saved, "site");
  });
  assert.equal(state.page.isSaving, false);
  assert.equal(state.page.status, "failed");
  assert.equal(state.page.problem, undefined);
  await act(async () => state.list(tools));
  state.result = { kind: "done" };
  await act(async () => assert.equal(await state.page.rename(tools, "Tools 2"), true));
  assert.equal(state.page.status, "failed");
  assert.deepEqual(state.writes[1], ["rename", "a", "Tools 2"]);
});

test("an edit cannot overwrite a changed name, color or folder list, or target a missing environment", async (t) => {
  const state = await open(t);
  const before = state.page;
  await act(async () => {
    state.list({ ...tools, name: "Website" });
    assert.equal(await before.rename(tools, "Other"), false);
    state.list({ ...tools, color: "pink" });
    before.setColor(tools, "blue");
    state.list({ ...tools, folders: ["/user/Other"] });
    before.setFolders(tools, []);
    state.list();
    before.setFolders(tools, folders);
  });
  assert.equal(state.page.problem, "changed");
  assert.deepEqual(state.writes, []);
});

test("a refused path is preserved, and a folder change needing a restart follows only that running environment", async (t) => {
  const state = await open(t);
  state.result = { kind: "refused", reason: "folder", folder: "/outside" };
  await act(async () => state.page.setFolders(tools, ["/outside"]));
  assert.equal(state.page.problem, "folder");
  assert.equal(state.page.refusedFolder, "/outside");
  assert.equal(state.page.environments[0].isRestartNeeded, false);
  await act(async () => state.page.clearProblem());
  assert.equal(state.page.refusedFolder, undefined);
  state.result = { kind: "done", isRestartNeeded: true };
  await act(async () => state.page.setFolders(tools, ["/user/New"]));
  assert.deepEqual(state.writes[1], ["setFolders", "a", ["/user/New"]]);
  assert.equal(state.page.environments[0].isRestartNeeded, true);
  await act(async () => state.list({ ...tools, folders: ["/user/New"] }));
  await act(async () => state.page.setColor({ ...tools, folders: ["/user/New"] }, "red"));
  assert.deepEqual(state.writes[2], ["setColor", "a", "red"]);
  assert.equal(state.page.environments[0].isRestartNeeded, true);
  await act(async () => state.list({ ...tools, folders: ["/user/New"], state: "stopped" }));
  assert.equal(state.page.environments[0].isRestartNeeded, false);
});

test("a list that says which need a restart gives the note to a page opened anew, and takes it away", async (t) => {
  const state = await open(t);
  await act(async () => state.list({ ...tools, isRestartNeeded: true }));
  assert.equal(state.page.environments[0].isRestartNeeded, true);
  await act(async () => state.list({ ...tools, isRestartNeeded: false }));
  assert.equal(state.page.environments[0].isRestartNeeded, false);
});

test("where the list says it, an earlier answer to a folder change does not keep the note", async (t) => {
  const state = await open(t, { result: { kind: "done", isRestartNeeded: true } });
  await act(async () => state.list({ ...tools, isRestartNeeded: false }));
  await act(async () => state.page.setFolders(tools, ["/user/New"]));
  await act(async () =>
    state.list({ ...tools, folders: ["/user/New"], isRestartNeeded: false }),
  );
  assert.equal(state.writes.length, 1);
  assert.equal(state.page.environments[0].isRestartNeeded, false);
});

test("a removal is gone only when the system says so, or when a list that was read lacks it", async (t) => {
  const state = await open(t, { result: { kind: "refused", reason: "failed" } });
  let isRemoved;
  await act(async () => { isRemoved = await state.page.remove("a"); });
  assert.equal(isRemoved, false);
  assert.deepEqual(state.page.removeRequest, { environment: "a", state: "failed" });
  state.result = { kind: "notKnown" };
  await act(async () => { isRemoved = await state.page.remove("a"); });
  assert.equal(isRemoved, false);
  assert.deepEqual(state.page.removeRequest, { environment: "a", state: "unconfirmed" });
  await act(async () => state.page.clearProblem());
  assert.equal(state.page.removeRequest, undefined);
  state.result = { kind: "done" };
  await act(async () => { isRemoved = await state.page.remove("a"); });
  assert.equal(isRemoved, true);
  assert.deepEqual(state.page.removeRequest, { environment: "a", state: "removed" });
  assert.deepEqual(state.writes, [["remove", "a"], ["remove", "a"], ["remove", "a"]]);
});

test("a missing reply reads again without retrying or claiming it was saved", async (t) => {
  const state = await open(t, { result: { kind: "notKnown" } });
  const before = state.reads;
  await act(async () => assert.equal(await state.page.rename(tools, "Site"), false));
  assert.equal(state.page.problem, "notKnown");
  assert.ok(state.reads > before);
  await act(async () => state.list({ ...tools, name: "Site" }));
  assert.equal(state.page.environments[0].name, "Site");
  assert.deepEqual(state.writes, [["rename", "a", "Site"]]);
});

test("retry and unmount retire older image replies and actions", async (t) => {
  const pending = Promise.withResolvers();
  const state = await open(t, { images: pending.promise });
  assert.equal(state.page.imagesStatus, "loading");
  state.images = { kind: "read", images };
  await act(async () => state.page.refresh());
  assert.equal(state.scans[0].aborted, true);
  await act(async () => pending.resolve({ kind: "unsupported" }));
  assert.equal(state.page.imagesStatus, "ready");
  await state.close();
  assert.ok(state.hasStopped);
  state.page.setFolders(tools, ["/user/New"]);
  assert.equal(await state.page.create("Website", "z", folders), undefined);
  assert.deepEqual(state.writes, []);
});

test("a late focus timeout cannot hide a newer refusal or a subsequent list reading", async (t) => {
  const state = await open(t);
  for (const status of ["refused", "ready"]) {
    const focus = Promise.withResolvers();
    state.read = () => focus.promise;
    await act(async () => send({ t: "windowfocus", root: windowId, on: true, ms: 1 }));
    await act(async () => (status === "ready" ? state.list(tools) : state.refuse()));
    await act(async () => focus.resolve({ isCurrent: false }));
    assert.equal(state.page.status, status);
  }
});

test("a reply after closing the page cannot navigate it or start a new reading", async (t) => {
  const state = await open(t);
  const pending = Promise.withResolvers();
  state.result = pending.promise;
  const before = state.reads;
  let saved;
  await act(async () => {
    saved = state.page.create("Website", "z", folders);
  });
  await state.close();
  pending.resolve({ kind: "done", environment: "site" });
  assert.equal(await saved, undefined);
  assert.equal(state.reads, before);
  assert.equal(state.writes.length, 1);
});

// T2987.
const failed = { ...tools, setup: { kind: "failed", reason: "noNetwork" } };

test("Retry and Download Anyway ask for the download once a press, and for none that runs or is there", async (t) => {
  const state = await open(t);
  for (const setup of [{ kind: "failed", reason: "diskFull" }, { kind: "waiting", isMetered: true }]) {
    await act(async () => state.list({ ...tools, setup }));
    state.writes.length = 0;
    await act(async () => {
      state.page.download("a");
      state.page.download("a");
    });
    assert.deepEqual(state.writes, [["fetch", "a"]]);
    assert.equal(state.page.problem, undefined);
  }
  state.writes.length = 0;
  for (const setup of [{ kind: "fetching", received: 1 }, { kind: "ready" }]) {
    await act(async () => state.list({ ...tools, setup }));
    await act(async () => state.page.download("a"));
  }
  await act(async () => state.page.download("gone"));
  assert.deepEqual(state.writes, []);
  assert.equal(state.page.problem, undefined);
});

test("a lost or refused download is said, never shown as done or asked again by itself", async (t) => {
  const state = await open(t);
  await act(async () => state.list(failed));
  for (const [result, problem] of [
    [{ kind: "notKnown" }, "notKnown"],
    [{ kind: "refused", reason: "failed" }, "download"],
    [{ kind: "refused", reason: "notSent" }, "download"],
    [{ kind: "refused", reason: "noEnvironment" }, "noEnvironment"],
  ]) {
    state.result = result;
    state.writes.length = 0;
    const reads = state.reads;
    await act(async () => state.page.download("a"));
    assert.equal(state.page.problem, problem);
    // The list is read again and is what says how it stands.
    assert.equal(state.reads, reads + 1);
    assert.deepEqual(state.page.environments, [{ ...failed, isRestartNeeded: false }]);
    await act(async () => sleep(1100));
    assert.deepEqual(state.writes, [["fetch", "a"]]);
    await act(async () => state.page.clearProblem());
  }
});

test("over Kit's stand-in: no call at rest, and during a download only the lists about once a second", async (t) => {
  const id = "0123456789ab";
  const fake = await startFakeEnvironments({ environments: [{ id, name: "Development", setup: { kind: "failed", reason: "noNetwork" } }] });
  const own = environmentsAt({ file: fake.file, socket: { path: fake.path } });
  const appNames = { family: "names", name: "apps.names", observe: () => () => {} };
  const links = {
    links: own.links, linkableApps: own.linksService.linkableApps, names: appNames,
    list: async () => ({ kind: "done", value: { apps: [], imageApps: "known" } }),
    follow: () => ({ mark: () => () => true, stop: () => {} }),
    readApp: async () => ({ kind: "failed" }),
  };
  const source = { environments: own.developmentEnvironments, images: own.developmentEnvironmentsService.images };
  const page = {};
  const linkStates = [];
  function Read() {
    page.environments = useEnvironments(own.developmentEnvironmentsService, source);
    linkStates.push(useEnvironmentLinks(own.linksService, links).status);
    return null;
  }
  t.after(async () => {
    await act(async () => render(null));
    await fake.stop();
  });
  await act(async () => render(createElement(Window, { title: "Test", onClose() {} }, createElement(Read))));
  const during = async (ms) => {
    const before = fake.calls.length;
    await act(async () => sleep(ms));
    return fake.calls.slice(before);
  };
  const until = async (isSo) => {
    const end = performance.now() + 5000;
    while (!isSo()) {
      assert.ok(performance.now() < end, String(isSo));
      await act(async () => sleep(10));
    }
  };
  await until(() => page.environments.status === "ready" && linkStates.at(-1) === "ready");
  await act(async () => sleep(300));
  assert.deepEqual(await during(2500), []);

  await act(async () => page.environments.download(id));
  await until(() => page.environments.environments[0].setup.kind === "fetching" && !page.environments.isSaving);
  assert.equal(fake.calls.filter((name) => name === "Fetch").length, 1);
  await act(async () => sleep(1200));
  linkStates.length = 0;
  fake.setSetup(id, { kind: "fetching", received: 5, total: 9 });
  const calls = await during(3000);
  t.diagnostic(`calls in 3 s of a download: ${calls.join(" ")}`);
  assert.deepEqual([...new Set(calls)].sort(), ["Links", "List"]);
  assert.ok(calls.length >= 6 && calls.length <= 12, String(calls));
  // The bytes arrive, and the app links are not started over.
  assert.equal(page.environments.environments[0].setup.received, 5);
  assert.deepEqual([...new Set(linkStates)], ["ready"]);
  // Neither does the network going or coming.
  for (const isWaitingForNetwork of [true, undefined]) {
    fake.setSetup(id, { kind: "fetching", received: 5, total: 9, isWaitingForNetwork });
    await until(() => page.environments.environments[0].setup.isWaitingForNetwork === isWaitingForNetwork);
  }
  assert.deepEqual([...new Set(linkStates)], ["ready"]);

  fake.setSetup(id, { kind: "ready" });
  await until(() => page.environments.environments[0].setup.kind === "ready");
  await act(async () => sleep(1500));
  assert.deepEqual(await during(2500), []);
});

test("over Kit's stand-in: a download held on a metered connection is said so, and can be started", async (t) => {
  const id = "0123456789ab";
  const fake = await startFakeEnvironments({ environments: [{ id, name: "Development", setup: { kind: "waiting", isMetered: true } }] });
  const own = environmentsAt({ file: fake.file, socket: { path: fake.path } });
  const source = { environments: own.developmentEnvironments, images: own.developmentEnvironmentsService.images };
  const page = {};
  function Read() {
    page.environments = useEnvironments(own.developmentEnvironmentsService, source);
    return null;
  }
  t.after(async () => {
    await act(async () => render(null));
    await fake.stop();
  });
  await act(async () => render(createElement(Window, { title: "Test", onClose() {} }, createElement(Read))));
  const until = async (isSo) => {
    const end = performance.now() + 5000;
    while (!isSo()) {
      assert.ok(performance.now() < end, String(isSo));
      await act(async () => sleep(10));
    }
  };
  await until(() => page.environments.status === "ready");
  const setup = () => page.environments.environments[0].setup;
  assert.deepEqual(setup(), { kind: "waiting", isMetered: true });
  assert.equal(String(setupSummary(setup())), "Download on hold");
  assert.equal(fake.calls.filter((name) => name === "Fetch").length, 0);

  await act(async () => page.environments.download(id));
  await until(() => setup().kind === "fetching" && !page.environments.isSaving);
  assert.equal(fake.calls.filter((name) => name === "Fetch").length, 1);
});

test("over Kit's stand-in: a download that waits for the network is said so, until it goes on or ends", async (t) => {
  const id = "0123456789ab";
  const running = (isWaitingForNetwork) => ({ kind: "fetching", received: 96_000_000, total: 320_000_000, isWaitingForNetwork });
  const fake = await startFakeEnvironments({ environments: [{ id, name: "Development", setup: running() }] });
  const own = environmentsAt({ file: fake.file, socket: { path: fake.path } });
  const source = { environments: own.developmentEnvironments, images: own.developmentEnvironmentsService.images };
  const page = {};
  function Read() {
    page.environments = useEnvironments(own.developmentEnvironmentsService, source);
    return null;
  }
  t.after(async () => {
    await act(async () => render(null));
    await fake.stop();
  });
  await act(async () => render(createElement(Window, { title: "Test", onClose() {} }, createElement(Read))));
  const until = async (isSo) => {
    const end = performance.now() + 5000;
    while (!isSo()) {
      assert.ok(performance.now() < end, String(isSo));
      await act(async () => sleep(10));
    }
  };
  await until(() => page.environments.status === "ready");
  const line = () => String(setupSummary(page.environments.environments[0].setup));
  for (let time = 0; time < 2; time++) {
    fake.setSetup(id, running(true));
    await until(() => /^Waiting for the network… .*96\sMB.* of about .*320\sMB/.test(line()));
    // Nothing to press: a press asks for nothing.
    await act(async () => page.environments.download(id));
    fake.setSetup(id, running());
    await until(() => /^Downloading… .*96\sMB/.test(line()));
  }
  fake.setSetup(id, { kind: "fetching", isWaitingForNetwork: true });
  await until(() => line() === "Waiting for the network…");
  fake.setSetup(id, { kind: "failed", reason: "noNetwork" });
  await until(() => line() === "Download failed");
  fake.setSetup(id, running(true));
  await until(() => line().startsWith("Waiting"));
  fake.setSetup(id, { kind: "ready" });
  await until(() => page.environments.environments[0].setup.kind === "ready");
  fake.setSetup(id, running(true));
  await until(() => line().startsWith("Waiting"));
  fake.set({ environments: [] });
  await until(() => page.environments.environments.length === 0);
  assert.equal(fake.calls.filter((name) => name === "Fetch").length, 0);
});
