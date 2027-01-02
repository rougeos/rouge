// With nothing kept from before and no shell running, Terminal opens on a shell with no press (T3210).
// The real app on Kit's renderer, so that each thing the window is told to draw is seen; the
// terminals and the service are stand-ins.
import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { join } from "node:path";
import { after, test } from "node:test";
import { pathToFileURL } from "node:url";
import { setTimeout as sleep } from "node:timers/promises";
import { styleCompilerEsbuild } from "@rouge-kit/style/plugins";
import { build } from "esbuild";
import { act, createElement } from "react";

const scratch = join(import.meta.dirname, "../../../build");
await mkdir(scratch, { recursive: true });
const folder = await mkdtemp(join(scratch, "terminal-first-"));
after(() => rm(folder, { recursive: true, force: true }));
const bundle = join(folder, "screen.mjs");
await build({
  stdin: {
    contents: `
      export { Terminal } from "./terminal.tsx";
      export { render } from "@rouge-kit/react";`,
    resolveDir: join(import.meta.dirname, "../src"),
  },
  outfile: bundle,
  platform: "node",
  format: "esm",
  jsx: "automatic",
  jsxImportSource: "@rouge-kit/react",
  bundle: true,
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
  banner: { js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
  plugins: [styleCompilerEsbuild()],
});

globalThis.IS_REACT_ACT_ENVIRONMENT = true;
process.env.KIT_LANG = "en";

// What the window holds, as the host is told of it, and what it held after each change.
const nodes = new Map([[0, { kids: [] }]]);
const drawn = [];
let send;
let windowId;
let serial = 0;
const terminals = new Map();
const words = (id = 0) => {
  const node = nodes.get(id);
  return [node.text, ...node.kids.map(words)].filter(Boolean).join("\n").replaceAll(/[\u2068\u2069]/g, "");
};
const detach = child => nodes.forEach(node => { node.kids = node.kids.filter(kid => kid !== child); });
globalThis.__kitHost = {
  connect(hear) {
    send = event => hear(JSON.stringify(event));
  },
  apply(batch) {
    for (const [op, id, value, before] of JSON.parse(batch).ops) {
      if (op === "c") {
        nodes.set(id, { kids: [], text: before?.text });
        if (value === "window") windowId = id;
      } else if (op === "t") {
        nodes.get(id).text = value;
      } else if (op === "u" && "text" in value) {
        nodes.get(id).text = value.text;
      } else if (op === "a") {
        detach(value);
        const { kids } = nodes.get(id);
        const at = kids.indexOf(before);
        kids.splice(at < 0 ? kids.length : at, 0, value);
      } else if (op === "d") {
        detach(value);
      }
    }
    drawn.push(words());
  },
  request: () => "null",
  dropBytes() {},
  terminalOpen: (_, hear) => {
    terminals.set(++serial, hear);
    return serial;
  },
  terminalShown(id, visible) {
    if (visible) {
      terminals.get(id)({ is: "measured", reset: 0, columns: 110, rows: 30 });
    }
    return 0;
  },
  terminalAct() {},
  terminalClose() {},
  terminalReset: () => 1,
  terminalWrite() {},
  terminalGoLive() {},
};
const { Terminal, render } = await import(pathToFileURL(bundle).href);

const settle = () => act(async () => sleep(20));
const comeBack = () => act(async () => {
  send({ t: "windowfocus", root: windowId, on: false, ms: 1 });
  send({ t: "windowfocus", root: windowId, on: true, ms: 2 });
  await sleep(20);
});

function host(id, { sessions = [], state = "stopped", needsDownload, name = id } = {}) {
  return {
    id, name, state, folders: [], ended: [], ...(needsDownload && { needsDownload }),
    sessions: sessions.map(id => ({ id, name: "", windows: 0 })),
  };
}

const done = (value, more) => ({ kind: "done", value, ...more });

/** What Terminal keeps between two openings. `layout` is the row as it was read at this one. */
function store(layout) {
  const kept = { layout, row: layout, save(next) { kept.row = next; } };
  return kept;
}

function standIn(t, environments) {
  const world = { environments, connected: [] };
  const service = {
    list: t.mock.fn(async () => done(structuredClone(world.environments))),
    create: t.mock.fn(async environment => {
      const session = `new${service.create.mock.callCount() + 1}`;
      const entry = world.environments.find(row => row.id === environment);
      entry.state = "running";
      entry.sessions.push({ id: session, name: "", windows: 0 });
      return done({ environment, session });
    }),
    waitForSetup: t.mock.fn(() => {
      const { promise, resolve } = Promise.withResolvers();
      world.endWait = end => act(async () => { resolve(end); await sleep(20); });
      return promise;
    }),
    connect(pair, terminal, size, signal, onRefresh, onLive) {
      world.connected.push(`${pair.environment}:${pair.session}`);
      const { promise, resolve } = Promise.withResolvers();
      terminal.reset();
      terminal.goLive();
      onLive(true);
      return {
        finished: promise,
        onResize: async () => "written",
        onInput: async () => "written",
        detach: async () => resolve({ kind: "detached" }),
      };
    },
  };
  return { world, service, created: () => service.create.mock.calls.map(call => call.arguments[0]) };
}

async function open(t, service, saved) {
  drawn.length = 0;
  await act(async () => { render(createElement(Terminal, { service, saved })); await sleep(20); });
  t.after(() => act(async () => render(null)));
}

const close = () => act(async () => render(null));
const BUTTONS = /New Shell|Start and Open Shell/;
const neverDrawn = what => assert.deepEqual(drawn.filter(text => what.test(text)), []);

test("the first open starts one shell in the first environment, stopped or running, and offers nothing meanwhile", async t => {
  for (const state of ["stopped", "running"]) {
    await t.test(state, async t => {
      const ui = standIn(t, [host("w", { state }), host("r", { state })]);
      const saved = store();
      await open(t, ui.service, saved);
      assert.deepEqual(ui.created(), ["w"]);
      assert.deepEqual(ui.world.connected, ["w:new1"]);
      assert.equal(saved.row.selected, "w:new1");
      assert.ok(!saved.row.needsChoice);
      neverDrawn(BUTTONS);
    });
  }
});

test("while that shell is made the window says what it said as it read the list", async t => {
  const ui = standIn(t, [host("w")]);
  const made = Promise.withResolvers();
  ui.service.create.mock.mockImplementationOnce(() => made.promise);
  await open(t, ui.service, store());
  assert.ok(words().includes("Checking development environments…"), words());
  neverDrawn(BUTTONS);
  // A return to the window asks for no second shell.
  await comeBack();
  assert.equal(ui.service.create.mock.callCount(), 1);
  assert.equal(ui.service.list.mock.callCount(), 1);
  neverDrawn(BUTTONS);
});

test("with the shell ended or closed, no second one is started in the same window", async t => {
  const ui = standIn(t, [host("w")]);
  await open(t, ui.service, store());
  ui.world.environments = [host("w")];
  await comeBack();
  await comeBack();
  assert.equal(ui.service.create.mock.callCount(), 1);
});

for (const [name, environments, more] of [
  ["an image to download", [host("w", { needsDownload: true }), host("r")]],
  ["Developer Mode off", [host("w")], { isDeveloperModeOn: false }],
  ["a session in another environment", [host("w"), host("r", { state: "running", sessions: ["one"] })]],
  ["no environment", []],
]) {
  test(`nothing is started with ${name}`, async t => {
    const ui = standIn(t, environments);
    ui.service.list.mock.mockImplementation(async () => done(structuredClone(ui.world.environments), more));
    await open(t, ui.service, store());
    assert.equal(ui.service.create.mock.callCount(), 0);
  });
}

const pane = (environment, session) => ({ environment, session });
const workspace = {
  id: "w:old", environment: "w", activeTab: "old",
  tabs: [{ id: "old", activePane: "old", columns: [{ id: "old", panes: [pane("w", "old")] }] }],
};

for (const [name, saved] of [
  ["a saved layout whose shells are gone", store({ sessions: [workspace], selected: "w:old" })],
  ["a saved layout with no shell chosen", store({ sessions: [workspace] })],
  ["a choice still owed", store({ sessions: [], needsChoice: true })],
  ["a store that could not be opened, as for a second Terminal", undefined],
]) {
  test(`nothing is started with ${name}`, async t => {
    const ui = standIn(t, [host("w")]);
    await open(t, ui.service, saved);
    assert.equal(ui.service.create.mock.callCount(), 0);
    assert.ok(BUTTONS.test(words()), words());
  });
}

test("an empty layout from an earlier opening is as good as none", async t => {
  const ui = standIn(t, [host("w")]);
  await open(t, ui.service, store({ sessions: [], needsChoice: false }));
  assert.deepEqual(ui.created(), ["w"]);
});

test("a start that fails shows the reason, and neither this window nor the next tries by itself", async t => {
  const ui = standIn(t, [host("w")]);
  ui.service.create.mock.mockImplementationOnce(async () => ({ kind: "failed", parameters: { reason: "failed" } }));
  const saved = store();
  await open(t, ui.service, saved);
  assert.ok(words().includes("Couldn’t start a shell in this environment.") && BUTTONS.test(words()), words());
  await comeBack();
  assert.equal(ui.service.create.mock.callCount(), 1);
  await close();
  await open(t, ui.service, store(saved.row));
  assert.equal(ui.service.create.mock.callCount(), 1);
});

test("a start whose outcome is not known is not asked again", async t => {
  const ui = standIn(t, [host("w")]);
  ui.service.create.mock.mockImplementationOnce(async () => ({ kind: "uncertain", refreshed: { kind: "notSent" } }));
  const saved = store();
  await open(t, ui.service, saved);
  assert.ok(words().includes("The shell may have started."), words());
  await comeBack();
  await close();
  await open(t, ui.service, store(saved.row));
  assert.equal(ui.service.create.mock.callCount(), 1);
});

test("closing the window before the answer takes no shell later, and the next opening asks for a choice", async t => {
  const ui = standIn(t, [host("w")]);
  const made = Promise.withResolvers();
  ui.service.create.mock.mockImplementationOnce(() => made.promise);
  const saved = store();
  await open(t, ui.service, saved);
  await close();
  await act(async () => made.resolve(done({ environment: "w", session: "late" })));
  assert.deepEqual(ui.world.connected, []);
  await open(t, ui.service, store(saved.row));
  assert.equal(ui.service.create.mock.callCount(), 1);
});

test("a first list that could be read only on the way back starts the shell then", async t => {
  const ui = standIn(t, [host("w")]);
  ui.service.list.mock.mockImplementationOnce(async () => ({ kind: "notSent" }));
  await open(t, ui.service, store());
  assert.equal(ui.service.create.mock.callCount(), 0);
  await comeBack();
  assert.deepEqual(ui.created(), ["w"]);
  assert.deepEqual(ui.world.connected, ["w:new1"]);
});

test("an image that went before the shell was made is followed as after a press", async t => {
  const ui = standIn(t, [host("w")]);
  ui.service.create.mock.mockImplementationOnce(async () => ({ kind: "failed", parameters: { reason: "preparing" } }));
  await open(t, ui.service, store());
  assert.equal(ui.service.waitForSetup.mock.callCount(), 1);
  await ui.world.endWait({ kind: "ready" });
  assert.deepEqual(ui.world.connected, ["w:new2"]);
});
