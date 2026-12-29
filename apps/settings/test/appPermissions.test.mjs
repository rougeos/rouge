import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { join } from "node:path";
import { after, test } from "node:test";
import { fileURLToPath, pathToFileURL } from "node:url";
import { build } from "esbuild";
import { act, createElement } from "react";
import { startFakeAnswers } from "@rouge-kit/system/testing";

const app = fileURLToPath(new URL("..", import.meta.url));
const root = join(app, "../../build");
await mkdir(root, { recursive: true });
const dir = await mkdtemp(join(root, "app-permissions-"));
after(() => rm(dir, { recursive: true, force: true }));
const bundle = join(dir, "page.mjs");
await build({
  stdin: {
    contents: 'export { useAppPermissions } from "./useAppPermissions.ts"; export { render } from "@rouge-kit/react";',
    resolveDir: join(app, "src"),
  },
  outfile: bundle, platform: "node", format: "esm", bundle: true,
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
});

globalThis.__kitHost = { connect() {}, apply() {}, request() { return "null"; }, dropBytes() {} };
globalThis.IS_REACT_ACT_ENVIRONMENT = true;
const { useAppPermissions, render } = await import(pathToFileURL(bundle).href);

const word = "reauthentication";
const value = value => ({ kind: "value", value });
const done = value => ({ kind: "done", value });
const missing = { kind: "missing", reason: "not-known" };
const installed = id => ({
  id, place: "account", commit: "build", installation: value("first"), source: "example", name: missing,
});
const access = id => ({ ...installed(id), asks: value([word]), isFirstStart: value(false) });
const saved = (id, state, microphone) => ({
  id,
  words: [
    ...(state ? [{ word, state, mayAsk: true }] : []),
    ...(microphone ? [{ word: "microphone", state: microphone, mayAsk: false }] : []),
  ],
});
const id = "app.example.One";

async function fixture(t, options = {}, socket) {
  const calls = { lists: 0, reads: [], saves: [], access: [], watches: [] };
  const state = {
    apps: [installed(id)], answers: [saved(id, "yes")], revision: 7, isCurrent: true,
    ...options,
  };
  const source = {
    answers: {
      list: {
        family: "permissions-test", name: "answers.list",
        observe(onValue, onNoService) {
          state.publish = () => state.noService ? onNoService() : onValue({ apps: state.answers, revision: state.revision });
          return () => { state.publish = undefined; };
        },
      },
      async refresh() {
        if (state.isCurrent) state.publish();
        return { isCurrent: state.isCurrent };
      },
    },
    async list(signal) {
      calls.lists++;
      return state.list ? state.list(signal) : done({ apps: state.apps, imageApps: "known" });
    },
    async access(id, signal) {
      calls.access.push(id);
      return state.access ? state.access(id, signal) : done(access(id));
    },
    async read(id, { signal }) {
      calls.reads.push(id);
      return { kind: "read", apps: [saved(id, "unanswered")], revision: state.revision };
    },
    follow(signal, update) {
      const { promise, resolve } = Promise.withResolvers();
      signal.addEventListener("abort", resolve, { once: true });
      calls.watches.push({ signal, update, end: resolve });
      update({ jobs: [] });
      return promise;
    },
  };
  const writer = {
    async save(app, changes, { revision, signal }) {
      calls.saves.push({ app, changes, revision });
      return state.save(signal);
    },
  };
  if (socket) {
    source.answers = socket.answers;
    source.read = socket.service.read;
  }
  function Page() {
    state.page = useAppPermissions(socket?.service ?? writer, source);
    return null;
  }
  const close = () => act(async () => render(null));
  t.after(close);
  await act(async () => render(createElement(Page)));
  return { state, calls, close, source };
}

test("Kit’s socket keeps one account revision across both controls and leaves notifications alone", async t => {
  const writes = [];
  const socket = await startFakeAnswers({ [id]: false }, (call, serve) => {
    if (call.method === "Save") writes.push(call.parameters);
    serve();
  });
  const { service } = socket;
  try {
    const before = await service.read(id);
    assert.equal(before.kind, "read");
    const initial = await service.save(id, [{ word, yes: false }, { word: "microphone", yes: true }], {
      revision: before.revision,
    });
    assert.equal(initial.kind, "kept");
    const { state, close } = await fixture(t, {}, socket);
    const untilReady = async () => {
      const end = performance.now() + 5000;
      while (state.page.status === "loading" || state.page.saving) {
        assert.ok(performance.now() < end, "no confirmed permission reading");
        await act(async () => new Promise(resolve => setTimeout(resolve, 10)));
      }
      assert.equal(state.page.status, "ready");
      return [state.page.identity[0].state, state.page.microphone[0].state];
    };
    assert.deepEqual(await untilReady(), ["no", "yes"]);
    await act(async () => state.page.set(id, "microphone", false));
    assert.deepEqual(await untilReady(), ["no", "no"]);
    await act(async () => state.page.set(id, word, true));
    assert.deepEqual(await untilReady(), ["yes", "no"]);
    assert.deepEqual(writes.slice(1), [
      { app: id, origin: "settings", answers: [{ word: "microphone", yes: false }], revision: initial.revision },
      { app: id, origin: "settings", answers: [{ word, yes: true }], revision: initial.revision + 1 },
    ]);
    const after = await service.read(id);
    assert.equal(after.kind, "read");
    assert.equal(after.revision, initial.revision + 2);
    assert.deepEqual(after.apps[0].words.map(({ word, state }) => [word, state]),
      [["notifications", "no"], ["microphone", "no"], ["reauthentication", "yes"]]);
    await close();
  } finally {
    await socket.stop();
  }
});

test("installed apps with an answer or a declaration only, with a first question in place of an old answer", async t => {
  const { state, calls } = await fixture(t, {
    apps: [
      { ...installed(id), name: value("  Ap\u202ep\nOne ") },
      ...["first", "former", "other", "new", "old-service", "missing", "unreadable"].map(installed),
    ],
    answers: [
      saved(id, "yes"), saved("first", "yes"), saved("former", "no"), saved("other", "unanswered"),
      saved("gone", "yes"), { id: "old-service", words: [] }, saved("missing", "no"), saved("unreadable", "yes"),
    ],
    access(id) {
      const result = access(id);
      if (id === "first") result.isFirstStart = value(true);
      if (id === "former" || id === "other") result.asks = value([]);
      if (id === "missing") result.isFirstStart = missing;
      if (id === "unreadable") result.commit = "another-build";
      return done(result);
    },
  });
  assert.equal(state.page.status, "ready");
  assert.deepEqual(state.page.identity.map(row => [row.id, row.state]), [
    [id, "yes"], ["first", "pending"], ["former", "no"], ["new", "unanswered"],
    ["old-service", "unavailable"], ["missing", "unavailable"], ["unreadable", "unavailable"],
  ]);
  assert.equal(state.page.identity[0].name, "\u2068App One\u2069");
  assert.equal(state.page.identity[1].name, "first");
  assert.deepEqual(calls.reads, ["new"]);
  for (const app of ["first", "gone", "other", "missing", "old-service", "unreadable", "former"]) {
    state.page.set(app, word, false);
  }
  assert.equal(calls.lists, 1);
  assert.equal(calls.saves.length, 0);
});

test("one scan finds saved microphone choices independently of the launch questions", async t => {
  const { state, calls } = await fixture(t, {
    apps: [
      { ...installed(id), name: value("  Reco\u202erder ") },
      ...["both", "first", "unanswered", "old-service", "not-started", "missing"].map(installed),
      { ...installed("unverified"), installation: missing },
    ],
    answers: [
      saved("both", "unanswered", "no"), saved(id, undefined, "yes"), saved("first", "yes", "yes"),
      saved("unanswered", "no", "unanswered"), saved("old-service", "yes"), saved("gone", "yes", "yes"),
      saved("not-started", undefined, "no"), saved("missing", "yes", "yes"), saved("unverified", "no", "no"),
    ],
    access(app) {
      const result = access(app);
      if (app === id || app === "not-started") result.asks = value([]);
      if (app === "first" || app === "not-started") result.isFirstStart = value(true);
      if (app === "unanswered") result.asks = value(["microphone"]);
      if (app === "missing") result.isFirstStart = missing;
      return done(result);
    },
  });
  assert.equal(state.page.status, "ready");
  assert.equal(state.page.isIncomplete, true);
  assert.deepEqual(state.page.microphone, [
    { id, name: "\u2068Recorder\u2069", state: "yes" },
    { id: "both", name: "both", state: "no" },
  ]);
  assert.deepEqual(state.page.identity.map(row => [row.id, row.state]), [
    ["both", "unanswered"], ["first", "pending"], ["unanswered", "no"], ["old-service", "yes"],
    ["missing", "unavailable"], ["unverified", "unavailable"],
  ]);
  assert.equal(calls.watches.length, 1);
  assert.deepEqual(calls.access, state.apps.map(app => app.id));
  assert.deepEqual(calls.reads, []);
  for (const app of ["first", "unanswered", "old-service", "gone", "not-started", "missing", "unverified"]) {
    state.page.set(app, "microphone", true);
    state.page.set(app, "microphone", false);
  }
  state.page.set(id, "microphone", true);
  state.page.set(id, word, true);
  state.page.set("both", "notifications", true);
  assert.equal(calls.lists, 1);
  assert.equal(calls.saves.length, 0);
});

test("a microphone write disables both lists and a change elsewhere retires both callbacks", async t => {
  const reply = Promise.withResolvers();
  const { state, calls } = await fixture(t, {
    answers: [saved(id, "yes", "no")],
    save: () => reply.promise,
  });
  const original = state.page;
  await act(async () => {
    original.set(id, "microphone", true);
    original.set(id, word, false);
  });
  assert.deepEqual(state.page.saving, { id, word: "microphone" });
  assert.equal(state.page.microphone[0].state, "no");
  await act(async () => {
    state.page.set(id, word, false);
    state.answers = [saved(id, "yes", "yes")];
    state.revision++;
    state.publish();
    reply.resolve({ kind: "kept", app: state.answers[0], revision: state.revision });
  });
  assert.equal(state.page.microphone[0].state, "yes");
  const previous = state.page;
  await act(async () => {
    state.answers = [saved(id, "no", "no")];
    state.revision++;
    state.publish();
    previous.set(id, "microphone", false);
    previous.set(id, word, false);
  });
  assert.equal(state.page.microphone[0].state, "no");
  assert.equal(state.page.identity[0].state, "no");
  assert.deepEqual(calls.saves, [{ app: id, changes: [{ word: "microphone", yes: true }], revision: 7 }]);
});

test("an explicit no writes one word once and waits for a confirmed reading", async t => {
  const reply = Promise.withResolvers();
  const { state, calls } = await fixture(t, { answers: [], revision: 0, save: () => reply.promise });
  const original = state.page;
  assert.equal(original.identity[0].state, "unanswered");
  await act(async () => {
    original.set(id, word, false);
    original.set(id, word, true);
  });
  assert.deepEqual(state.page.saving, { id, word });
  assert.equal(state.page.identity[0].state, "unanswered");
  assert.deepEqual(calls.saves, [{ app: id, changes: [{ word, yes: false }], revision: 0 }]);
  await act(async () => {
    state.answers = [saved(id, "no")];
    state.revision++;
    state.publish();
    reply.resolve({ kind: "kept", app: state.answers[0], revision: state.revision });
  });
  assert.equal(state.page.identity[0].state, "no");
  assert.equal(state.page.saving, undefined);
  await act(async () => original.set(id, word, true));
  assert.equal(calls.saves.length, 1);
});

test("a change in another window retires callbacks immediately, including a press waiting for List", async t => {
  const { state, calls } = await fixture(t);
  const original = state.page;
  await act(async () => {
    state.revision++;
    state.publish();
    original.set(id, word, false);
  });
  assert.equal(calls.saves.length, 0);
  const check = Promise.withResolvers();
  state.list = () => check.promise;
  await act(async () => state.page.set(id, word, false));
  await act(async () => {
    state.list = undefined;
    state.revision++;
    state.answers = [saved(id, "no")];
    state.publish();
    check.resolve(done({ apps: state.apps, imageApps: "known" }));
  });
  assert.equal(calls.saves.length, 0);
  assert.equal(state.page.problem, "changed");
  assert.equal(state.page.identity[0].state, "no");
});

test("reinstall of the same build blocks the write even before its watch event", async t => {
  const { state, calls } = await fixture(t, { answers: [saved(id, "yes", "no")] });
  assert.equal(state.page.microphone[0].state, "no");
  state.apps = [{ ...installed(id), installation: value("second") }];
  state.access = id => done({ ...access(id), isFirstStart: value(true) });
  await act(async () => state.page.set(id, "microphone", true));
  assert.equal(calls.saves.length, 0);
  assert.equal(state.page.problem, "changed");
  assert.deepEqual(state.page.microphone, []);
  assert.equal(state.page.identity[0].state, "pending");
});

test("a late kept reply cannot replace a new install or an absent app", async t => {
  const reply = Promise.withResolvers();
  const { state, calls } = await fixture(t, { save: () => reply.promise });
  const { update } = calls.watches[0];
  await act(async () => state.page.set(id, word, false));
  const job = { job: "one", step: "done", hasChanged: true };
  await act(async () => {
    state.apps = [];
    state.revision = 9;
    state.answers = [];
    update({ jobs: [job] });
    reply.resolve({ kind: "kept", revision: 8, app: saved(id, "no") });
  });
  assert.deepEqual(state.page.identity, []);
  const lists = calls.lists;
  await act(async () => update({ jobs: [job, { job: "two", step: "downloading" }] }));
  assert.equal(calls.lists, lists);
  state.apps = [installed(id)];
  state.access = id => done({ ...access(id), isFirstStart: value(true) });
  await act(async () => update({ jobs: [job, { ...job, job: "two" }] }));
  assert.equal(state.page.identity[0].state, "pending");
});

test("changed and refused writes keep the latest reading and require a deliberate new press", async t => {
  const { state, calls } = await fixture(t);
  state.save = () => {
    state.revision++;
    return { kind: "refused", reason: "changed" };
  };
  await act(async () => state.page.set(id, word, false));
  assert.equal(state.page.problem, "changed");
  assert.equal(state.page.identity[0].state, "yes");
  assert.equal(calls.saves.length, 1);
  state.save = () => ({ kind: "refused", reason: "full" });
  await act(async () => state.page.set(id, word, false));
  assert.equal(state.page.problem, "refused");
  assert.equal(state.page.identity[0].state, "yes");
  assert.deepEqual(calls.saves.map(s => s.revision), [7, 8]);
});

test("a lost reply leaves no editable state until a fresh read, with no repeated write", async t => {
  const { state, calls } = await fixture(t, { answers: [saved(id, "yes", "yes")], save: () => ({ kind: "notKnown" }) });
  const original = state.page;
  await act(async () => original.set(id, "microphone", false));
  assert.equal(state.page.status, "unavailable");
  assert.equal(state.page.problem, "unknown");
  assert.deepEqual(state.page.identity, []);
  assert.deepEqual(state.page.microphone, []);
  await act(async () => {
    state.answers = [saved(id, "no")];
    state.revision++;
    state.publish();
    original.set(id, word, false);
  });
  assert.equal(state.page.status, "unavailable");
  state.isCurrent = false;
  await act(async () => state.page.refresh());
  assert.equal(state.page.status, "unavailable");
  state.isCurrent = true;
  await act(async () => state.page.refresh());
  assert.equal(state.page.identity[0].state, "no");
  assert.equal(calls.saves.length, 1);
});

test("missing services, a missing word and an ended watch disable changes", async t => {
  const { state, calls, source } = await fixture(t, { noService: true });
  assert.equal(state.page.status, "unavailable");
  state.noService = false;
  state.answers = [];
  source.read = async () => ({ kind: "read", apps: [{ id, words: [] }], revision: 7 });
  await act(async () => state.page.refresh());
  assert.equal(state.page.identity[0].state, "unavailable");
  state.page.set(id, word, true);
  assert.equal(calls.saves.length, 0);
  await act(async () => calls.watches.at(-1).end());
  assert.equal(state.page.status, "unavailable");
});

test("leaving the page cancels a bounded scan and retires every callback", async t => {
  const { state, calls, close } = await fixture(t);
  const page = state.page;
  const gate = Promise.withResolvers();
  state.apps = Array.from({ length: 50 }, (_, i) => installed(String(i)));
  state.access = () => gate.promise;
  calls.access.length = 0;
  await act(async () => page.refresh());
  assert.equal(calls.access.length, 4);
  await close();
  assert.equal(state.publish, undefined);
  assert.ok(calls.watches[0].signal.aborted);
  await act(async () => {
    gate.resolve(done(access(id)));
    page.refresh();
    page.set(id, word, false);
  });
  assert.equal(calls.access.length, 4);
  assert.equal(calls.watches.length, 1);
  assert.equal(calls.saves.length, 0);
});

test("an unsupported write disables every change until a new, supported reading", async t => {
  const { state, calls } = await fixture(t, { save: () => ({ kind: "refused", reason: "unknownWord" }) });
  const first = state.page;
  await act(async () => first.set(id, word, false));
  assert.equal(state.page.problem, "refused");
  assert.equal(state.page.status, "unavailable");
  await act(async () => first.refresh());
  assert.equal(state.page.status, "unavailable");
  state.answers = [{ id, words: [] }];
  await act(async () => state.page.refresh());
  assert.equal(state.page.identity[0].state, "unavailable");
  state.page.set(id, word, true);
  assert.equal(calls.saves.length, 1);
});

test("an unreadable declaration without a saved choice cannot claim that no apps asked", async t => {
  const { state, calls } = await fixture(t, {
    answers: [],
    access: id => done({ ...access(id), asks: missing }),
  });
  assert.equal(state.page.status, "ready");
  assert.equal(state.page.isIncomplete, true);
  assert.deepEqual(state.page.identity, []);
  state.access = id => done({ ...access(id), asks: value([]) });
  await act(async () => state.page.refresh());
  assert.equal(state.page.status, "ready");
  assert.equal(state.page.isIncomplete, false);
  assert.deepEqual(state.page.identity, []);
  assert.equal(calls.reads.length, 0);
});

test("a missing launch declaration leaves verified microphone choices usable", async t => {
  const { state, calls } = await fixture(t, {
    apps: [installed(id), installed("mismatch"), installed("other")],
    answers: [saved(id, undefined, "yes"), saved("mismatch", undefined, "yes"), saved("other", "yes", "no")],
    access(app) {
      const result = access(app);
      if (app === id) result.asks = missing;
      if (app === "mismatch") result.commit = "different";
      return done(result);
    },
    save: () => ({ kind: "refused", reason: "full" }),
  });
  assert.equal(state.page.status, "ready");
  assert.equal(state.page.isIncomplete, true);
  assert.deepEqual(state.page.identity.map(row => row.id), ["other"]);
  assert.deepEqual(state.page.microphone.map(row => row.id), [id, "other"]);
  await act(async () => {
    state.page.set("mismatch", "microphone", false);
    state.page.set(id, "microphone", false);
  });
  assert.deepEqual(calls.saves, [{ app: id, changes: [{ word: "microphone", yes: false }], revision: 7 }]);
  assert.equal(state.page.problem, "refused");
});

test("an unverified first start hides the old microphone answer until a fresh reading", async t => {
  const { state, calls } = await fixture(t, {
    answers: [saved(id, undefined, "no")],
    access: app => done({ ...access(app), asks: value([]), isFirstStart: missing }),
  });
  assert.equal(state.page.isIncomplete, true);
  assert.deepEqual(state.page.microphone, []);
  state.page.set(id, "microphone", true);
  assert.equal(calls.saves.length, 0);
  state.access = app => done({ ...access(app), asks: value([]) });
  await act(async () => state.page.refresh());
  assert.equal(state.page.isIncomplete, false);
  assert.equal(state.page.microphone[0].state, "no");
});
