// A live Settings controller. Keep the service's reply and the watched list
// independent so either can arrive first, or fail without the other.
import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { join } from "node:path";
import { after, test } from "node:test";
import { pathToFileURL } from "node:url";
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
    contents:
      'export { useEnvironments } from "./useEnvironments.ts"; export { Window, render } from "@rouge-kit/react";',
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
const { useEnvironments, render, Window } = await import(pathToFileURL(bundle).href);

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
    ["create", "rename", "setColor", "setFolders", "stop", "remove"].map((method) => [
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
