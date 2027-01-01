import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { join } from "node:path";
import { after, test } from "node:test";
import { setTimeout as sleep } from "node:timers/promises";
import { fileURLToPath, pathToFileURL } from "node:url";
import { startFakeEnvironments } from "@rouge-kit/system/testing";
import { build } from "esbuild";
import { act, createElement } from "react";

const app = fileURLToPath(new URL("..", import.meta.url));
const root = join(app, "../../build");
await mkdir(root, { recursive: true });
const dir = await mkdtemp(join(root, "settings-links-"));
after(() => rm(dir, { recursive: true, force: true }));
const bundle = join(dir, "links.mjs");
await build({
  stdin: {
    contents:
      'export { useEnvironmentLinks } from "./useEnvironmentLinks.ts"; export { render } from "@rouge-kit/react";',
    resolveDir: join(app, "src"),
  },
  outfile: bundle,
  platform: "node",
  format: "esm",
  bundle: true,
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
});

globalThis.__kitHost = {
  connect() {},
  apply() {},
  request() {
    return "null";
  },
  dropBytes() {},
};
globalThis.IS_REACT_ACT_ENVIRONMENT = true;
const { useEnvironmentLinks, render } = await import(pathToFileURL(bundle).href);

const editor = "org.example.Editor";
const tools = { id: "a", name: "Tools" };
const website = { id: "b", name: "Website" };
const installed = (id, value = "first") => ({
  id,
  place: "account",
  source: "example",
  commit: "build",
  installation: { kind: "value", value },
});

async function until(condition) {
  const end = performance.now() + 5_000;
  while (!condition()) {
    assert.ok(performance.now() < end, String(condition));
    await act(async () => sleep(5));
  }
}

async function fixture(t) {
  const state = {
    installed: [
      { ...installed(editor), isRunning: true },
      { ...installed("refused"), isRunning: false },
      installed("new"),
      installed("other"),
    ],
    writes: [],
    checks: [],
    lists: 0,
    statuses: [],
  };
  const fake = await startFakeEnvironments(
    {
      environments: [tools, website],
      links: { [editor]: [website.id, tools.id], refused: [], removed: [tools.id] },
      linkableApps: [editor, "refused", "removed", "new"],
    },
    (call, serve) => {
      if (call.method === "Link" || call.method === "Unlink") {
        state.writes.push([call.method, call.parameters]);
        if (state.onWrite) {
          return state.onWrite(call);
        }
      }
      if (call.method === "Links" && state.onRead) {
        return state.onRead(call);
      }
      serve();
    },
  );
  const source = {
    links: { list: fake.links.list, refresh: () => state.refresh ?? fake.links.refresh() },
    linkableApps: ({ signal }) =>
      state.onApps?.(signal) ?? fake.linksService.linkableApps({ signal }),
    names: {
      family: "test-app-names",
      name: "apps.names",
      observe(publish) {
        publish({
          names: new Map([
            [editor, "Ed\u202eitor"],
            ["new", "\u200b"],
          ]),
        });
        state.isWatchingNames = true;
        return () => {
          state.isWatchingNames = false;
        };
      },
    },
    follow(changed) {
      state.changed = changed;
      return {
        mark: () => () => !!state.changed,
        stop: () => {
          state.changed = undefined;
        },
      };
    },
    async list() {
      state.lists++;
      return (
        state.inventory ?? { kind: "done", value: { apps: state.installed, imageApps: "known" } }
      );
    },
    async readApp(id, { signal }) {
      state.checks.push(signal);
      return (
        state.check ?? { kind: "installed", app: state.installed.find((app) => app.id === id) }
      );
    },
  };
  function Read() {
    state.page = useEnvironmentLinks(fake.linksService, source);
    state.statuses.push(state.page.status);
    return null;
  }
  const close = () => act(async () => render(null));
  t.after(async () => {
    await close();
    await fake.stop();
  });
  const ready = () => until(() => state.page.status === "ready" && !state.page.saving);
  await act(async () => render(createElement(Read)));
  await ready();
  return { state, fake, close, ready };
}

test("installed apps, including a refusal and no answer, follow renames and installation changes", async (t) => {
  const { state, fake, close, ready } = await fixture(t);
  assert.deepEqual(state.page.apps, [
    {
      id: editor,
      name: "\u2068Editor\u2069",
      isRunning: true,
      linked: ["b", "a"],
      hasRefused: false,
    },
    { id: "refused", name: "refused", isRunning: false, linked: [], hasRefused: true },
    { id: "new", name: "new", isRunning: undefined, linked: [], hasRefused: false },
  ]);
  const before = state.page;
  before.changeLink("other", "a", true);
  assert.equal(state.checks.length, 0);
  fake.set({ environments: [tools, { ...website, name: "Site", color: "purple" }] });
  await until(() => state.page.environments[1]?.name === "\u2068Site\u2069");
  assert.equal(state.page.environments[1].color, "purple");
  assert.deepEqual(state.page.apps[0].linked, ["b", "a"]);
  before.changeLink(editor, "b", false);
  assert.equal(state.checks.length, 0);
  fake.set({ links: { [editor]: ["a"] } });
  await until(() => state.page.apps[0]?.linked.length === 1);
  assert.deepEqual(state.page.apps[0].linked, ["a"]);
  assert.equal(fake.calls.filter((name) => name === "Apps").length, 1);
  fake.set({ linkableApps: ["another"] });
  state.installed = [installed("another")];
  await act(async () => state.changed());
  await until(() => state.page.apps[0]?.id === "another");
  assert.deepEqual(
    state.page.apps.map((app) => app.id),
    ["another"],
  );
  assert.equal(fake.calls.filter((name) => name === "Apps").length, 2);
  const last = state.page;
  await close();
  assert.equal(state.changed, undefined);
  assert.equal(state.isWatchingNames, false);
  assert.deepEqual(await fake.links.refresh(), { isCurrent: false });
  last.changeLink("another", "b", true);
  assert.equal(state.checks.length, 0);
});

test("unlink names just one environment, promotes the next, and linking again appends", async (t) => {
  const { state, ready, fake } = await fixture(t);
  const { changeLink } = state.page;
  changeLink(editor, undefined, false);
  changeLink(editor, "a", undefined);
  changeLink(editor, "missing", false);
  changeLink("removed", "a", false);
  changeLink(editor, "b", true);
  changeLink("refused", "b", false);
  assert.equal(state.checks.length, 0);
  state.installed = [{ ...installed(editor), isRunning: false }, ...state.installed.slice(1)];
  await act(async () => {
    changeLink(editor, "b", false);
    changeLink(editor, "a", false);
  });
  await ready();
  assert.deepEqual(state.page.apps[0].linked, ["a"]);
  assert.equal(state.page.apps[0].isRunning, false);
  await act(async () => state.page.changeLink(editor, "b", true));
  await ready();
  assert.deepEqual(state.page.apps[0].linked, ["a", "b"]);
  assert.deepEqual(state.writes, [
    ["Unlink", { app: editor, environment: "b" }],
    ["Link", { app: editor, environment: "b" }],
  ]);
  assert.equal(fake.calls.filter((name) => name === "Apps").length, 1);
  state.installed = [installed(editor)];
  await act(async () => state.page.refresh());
  await until(() => state.page.apps[0].isRunning === undefined);
  assert.equal(fake.calls.filter((name) => name === "Apps").length, 2);
});

test("a replacement installation found while reading links must qualify again", async (t) => {
  const { state, fake } = await fixture(t);
  const old = state.page;
  state.installed = [installed(editor, "replacement"), ...state.installed.slice(1)];
  fake.set({ linkableApps: ["new"], links: { [editor]: ["b"] } });
  await until(() => state.page.status === "ready" && state.page !== old);
  assert.deepEqual(
    state.page.apps.map((app) => app.id),
    ["new"],
  );
  old.changeLink(editor, "b", false);
  state.page.changeLink(editor, "b", false);
  assert.deepEqual(state.checks, []);
  assert.deepEqual(state.writes, []);
});

test("an empty eligible list differs from an older service, refusal, read failure and no service", async (t) => {
  const { state, ready } = await fixture(t);
  for (const [answer, status] of [
    [{ kind: "unsupported" }, "unsupported"],
    [{ kind: "refused", reason: "notAllowed" }, "refused"],
    [{ kind: "notRead", reason: "lost" }, "failed"],
    [{ kind: "noService" }, "unavailable"],
    [{ kind: "read", apps: [] }, "ready"],
  ]) {
    state.onApps = async () => answer;
    await act(async () => state.page.refresh());
    await until(() => state.page.status === status);
    assert.equal(state.page.refusal, answer.reason === "notAllowed" ? answer.reason : undefined);
    assert.deepEqual(state.page.apps, []);
    state.page.changeLink(editor, "a", false);
    assert.equal(state.checks.length, 0);
  }
  state.onApps = undefined;
  await act(async () => state.page.refresh());
  await until(() => state.page.apps.length === 3);
});

test("a newer installation reading and Close retire pending eligibility answers", async (t) => {
  const { state, ready, close } = await fixture(t);
  const signals = [];
  const pending = Promise.withResolvers();
  state.onApps = (signal) => {
    signals.push(signal);
    return pending.promise;
  };
  await act(async () => state.changed());
  await until(() => signals.length === 1);
  state.onApps = async () => ({ kind: "read", apps: ["new"] });
  await act(async () => state.changed());
  await until(() => state.page.apps[0]?.id === "new");
  assert.equal(signals[0].aborted, true);
  await act(async () => pending.resolve({ kind: "read", apps: [editor] }));
  assert.deepEqual(
    state.page.apps.map((app) => app.id),
    ["new"],
  );
  const closing = Promise.withResolvers();
  state.onApps = (signal) => {
    signals.push(signal);
    return closing.promise;
  };
  await act(async () => state.page.refresh());
  await until(() => signals.length === 2);
  await close();
  assert.equal(signals[1].aborted, true);
  closing.resolve({ kind: "read", apps: [] });
});

test("a read refusal, failed reading, missing service and empty inventory all differ", async (t) => {
  const { state, fake, ready } = await fixture(t);
  state.refresh = { isCurrent: false };
  await act(async () => state.page.refresh());
  assert.equal(state.page.status, "failed");
  assert.deepEqual(state.page.apps, []);
  state.refresh = undefined;
  state.onRead = (call) => call.fail("Refused", { reason: "not_in_dev_mode" });
  await act(async () => state.page.refresh());
  await until(() => state.page.status === "refused");
  assert.equal(state.page.refusal, "notInDevMode");
  state.onRead = (call) => call.fail("BadRequest");
  await act(async () => state.page.refresh());
  await until(() => state.page.status === "failed");
  state.onRead = undefined;
  state.inventory = { kind: "notSent", reason: "noService" };
  await act(async () => state.page.refresh());
  await until(() => state.page.status === "unavailable");
  state.inventory = undefined;
  state.installed = [];
  fake.set({ environments: [], links: {} });
  await act(async () => state.page.refresh());
  await until(() => state.page.status === "ready" && state.page.environments.length === 0);
  assert.deepEqual(state.page.apps, []);
});

test("an uncertain reply reads back the actual links without repeating a change", async (t) => {
  const { state, fake, ready } = await fixture(t);
  state.onWrite = (call) => call.fail("Refused", { reason: "no_environment" });
  await act(async () => state.page.changeLink("refused", "a", true));
  await ready();
  assert.equal(state.page.problem, "noEnvironment");
  assert.equal(state.page.apps[1].hasRefused, true);
  state.onWrite = (call) => {
    fake.set({ links: { refused: ["a"] } });
    call.fail("NotKnown");
  };
  await act(async () => state.page.changeLink("refused", "a", true));
  await ready();
  assert.equal(state.page.problem, "notKnown");
  assert.equal(state.page.apps[1].hasRefused, false);
  assert.deepEqual(state.page.apps[1].linked, ["a"]);
  await act(async () => state.page.refresh());
  await ready();
  assert.equal(state.writes.length, 2);
});

test("a reinstall of the same build or closing during the check retires a press", async (t) => {
  const { state, ready, close } = await fixture(t);
  state.installed = [installed(editor, "replacement")];
  await act(async () => state.page.changeLink(editor, "b", false));
  await ready();
  assert.equal(state.page.problem, "changed");
  const check = Promise.withResolvers();
  state.check = check.promise;
  await act(async () => state.page.changeLink(editor, "b", false));
  assert.deepEqual(state.page.saving, { appId: editor, environmentId: "b", shouldLink: false });
  await close();
  assert.equal(state.checks.at(-1).aborted, true);
  await act(async () => check.resolve({ kind: "installed", app: state.installed[0] }));
  assert.deepEqual(state.writes, []);
});

test("the bytes of a download reload nothing and leave an open question and its press alone", async (t) => {
  const { state, fake, ready } = await fixture(t);
  const downloading = (received) => ({ kind: "fetching", received, total: 400 });
  fake.setSetup(tools.id, downloading(1));
  await act(async () => fake.links.refresh());
  await ready();
  const before = state.page;
  const lists = state.lists;
  state.statuses.length = 0;
  for (const received of [100, 200, 300]) {
    fake.setSetup(tools.id, downloading(received));
    await act(async () => fake.links.refresh());
  }
  fake.setSetup(tools.id, { kind: "ready" });
  await act(async () => fake.links.refresh());
  await act(async () => sleep(20));
  assert.equal(state.lists, lists);
  assert.equal(fake.calls.filter((name) => name === "Apps").length, 1);
  assert.equal(state.statuses.includes("loading"), false);
  // What an open question holds on to (environmentApps.tsx).
  assert.equal(state.page.changeLink, before.changeLink);
  assert.equal(state.page.apps[0].linked, before.apps[0].linked);
  await act(async () => before.changeLink(editor, "b", false));
  await ready();
  assert.equal(state.page.problem, undefined);
  assert.deepEqual(state.writes, [["Unlink", { app: editor, environment: "b" }]]);
});

test("an environment added, renamed or removed and a link made elsewhere reload during a download", async (t) => {
  const { state, fake, ready } = await fixture(t);
  const fetching = { ...tools, setup: { kind: "fetching", received: 1, total: 400 } };
  const names = () => state.page.environments.map((one) => one.id + one.name.replace(/[\u2068\u2069]/gu, ""));
  for (const [changes, expected] of [
    [{ environments: [fetching, website, { id: "c", name: "New" }] }, ["aTools", "bWebsite", "cNew"]],
    [{ environments: [fetching, { ...website, name: "Site" }] }, ["aTools", "bSite"]],
    [{ environments: [fetching] }, ["aTools"]],
  ]) {
    const lists = state.lists;
    fake.set(changes);
    await until(() => state.page.status === "ready" && String(names()) === String(expected));
    assert.equal(state.lists, lists + 1);
  }
  const lists = state.lists;
  fake.set({ links: { refused: [tools.id] } });
  await until(() => state.page.status === "ready" && String(state.page.apps[1].linked) === tools.id);
  assert.equal(state.lists, lists + 1);
  await ready();
});

test("reading again leaves the page, its questions and a press on a switch as they are (T3064)", async (t) => {
  const { state, fake, ready } = await fixture(t);
  const before = state.page;
  state.statuses.length = 0;
  const lists = state.lists;
  await act(async () => state.changed());
  await until(() => state.lists > lists);
  await act(async () => sleep(20));
  assert.equal(state.statuses.includes("loading"), false);
  assert.equal(state.page.changeLink, before.changeLink);
  assert.equal(state.page.apps[0].linked, before.apps[0].linked);
  // Pressed while the next reading is still out.
  const slow = Promise.withResolvers();
  state.refresh = slow.promise;
  await act(async () => state.changed());
  assert.equal(state.page.status, "ready");
  state.refresh = undefined;
  await act(async () => state.page.changeLink(editor, "b", false));
  await ready();
  assert.deepEqual(state.writes, [["Unlink", { app: editor, environment: "b" }]]);
  assert.deepEqual(state.page.apps[0].linked, ["a"]);
  assert.equal(state.statuses.includes("loading"), false);
  await act(async () => slow.resolve({ isCurrent: true }));
  // The page still reads after the press cut a reading short.
  state.installed = [...state.installed, installed("removed")];
  fake.set({ linkableApps: [editor, "refused", "removed", "new"] });
  await act(async () => state.changed());
  await until(() => state.page.apps.some((app) => app.id === "removed"));
  state.installed = state.installed.filter((app) => app.id !== "removed");
  await act(async () => state.changed());
  await until(() => !state.page.apps.some((app) => app.id === "removed"));
  assert.equal(state.statuses.includes("loading"), false);
});
