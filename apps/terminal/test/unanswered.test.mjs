// A session whose holder did not answer in time may be there (T3246): it is asked for again before a
// first shell is started beside it, or its place in what was kept is lost. The real workspace; the
// terminals and the service are stand-ins, and the clock is the test's.
import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { join } from "node:path";
import { after, test } from "node:test";
import { pathToFileURL } from "node:url";
import { styleCompilerEsbuild } from "@rouge-kit/style/plugins";
import { build } from "esbuild";
import { createElement } from "react";
import { act, create } from "react-test-renderer";

const scratch = join(import.meta.dirname, "../../../build");
await mkdir(scratch, { recursive: true });
const folder = await mkdtemp(join(scratch, "terminal-unanswered-"));
after(() => rm(folder, { recursive: true, force: true }));
const bundle = join(folder, "screen.mjs");
await build({
  stdin: {
    contents: `
      export { Terminal } from "./terminal.tsx";
      export { native } from "@rouge-kit/react";
      export { Button, SectionRow, TerminalView } from "@rouge-kit/components";`,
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

let serial = 0;
const terminals = new Map();
globalThis.__kitHost = {
  connect() {},
  apply() {},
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
const { Terminal, native, Button, SectionRow, TerminalView } = await import(pathToFileURL(bundle).href);

// Lets what is under way finish, with no timer of the clock that the test holds.
const settle = () => act(async () => {
  for (let i = 0; i < 20; i++) {
    await new Promise(setImmediate);
  }
});

function host(id, { sessions = [], unanswered, state = "running" } = {}) {
  return {
    id, name: id, state, folders: [], ended: [], ...(unanswered && { unanswered }),
    sessions: sessions.map(id => ({ id, name: "", windows: 0 })),
  };
}

const pane = (environment, session) => ({ environment, session });
const column = (...panes) => ({ id: panes[0].session, panes });
const kept = (environment, ...columns) => ({
  id: `${environment}:${columns[0].id}`, environment, activeTab: columns[0].id,
  tabs: [{ id: columns[0].id, activePane: columns[0].id, columns }],
});
const panesIn = row => row.sessions.flatMap(session => session.tabs.flatMap(tab =>
  tab.columns.flatMap(item => item.panes.map(each => `${each.environment}:${each.session}`))));

/** Each List answers with the next of `lists`, and with the last from then on. */
async function open(t, lists, { layout } = {}) {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  t.mock.method(native, "publishCommands", () => {});
  t.mock.method(native, "focusFirst", async () => true);
  const saved = { layout, rows: [], save(next) { saved.rows.push(next); } };
  const connected = [];
  let asked = 0;
  const service = {
    list: t.mock.fn(async () => ({ kind: "done", value: structuredClone(lists[Math.min(asked++, lists.length - 1)]) })),
    create: t.mock.fn(async environment => ({ kind: "done", value: { environment, session: "new" } })),
    waitForSetup: t.mock.fn(),
    connect(pair, terminal, size, signal, onRefresh, onLive) {
      connected.push(`${pair.environment}:${pair.session}`);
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
  let root;
  await act(async () => { root = create(createElement(Terminal, { service, saved })); });
  await settle();
  let isOpen = true;
  const close = async () => {
    if (isOpen) {
      isOpen = false;
      await act(() => root.unmount());
    }
  };
  t.after(close);
  const rows = () => root.root.findAllByType(SectionRow).map(row => row.props.testID);
  const button = id => root.root.findAllByType(Button).find(node => node.props.testID === id)?.props;
  return {
    saved, service, connected, close, button,
    isWaiting: () => rows().includes("terminal-loading") && root.root.findAllByType(Button).length === 0,
    created: () => service.create.mock.calls.map(call => call.arguments[0]),
    asked: () => service.list.mock.callCount(),
    screens: () => root.root.findAllByType(TerminalView).map(node => node.props.testID),
    press: async id => {
      await act(async () => { button(id).onPress(); });
      await settle();
    },
    async pass(ms) {
      await act(() => t.mock.timers.tick(ms));
      await settle();
    },
  };
}

const silent = [host("w", { unanswered: ["a"] }), host("r", { state: "stopped" })];

test("one that answers is shown as any other, and no shell is started beside it", async t => {
  const ui = await open(t, [silent, silent, [host("w", { sessions: ["a"] })]]);
  assert.ok(ui.isWaiting());
  await ui.pass(1_999);
  assert.equal(ui.asked(), 1);
  await ui.pass(1);
  assert.equal(ui.asked(), 2);
  assert.ok(ui.isWaiting());
  assert.deepEqual(ui.saved.rows, []);
  await ui.pass(2_000);
  assert.deepEqual(ui.connected, ["w:a"]);
  assert.deepEqual(ui.screens(), ["terminal-screen-a"]);
  assert.equal(ui.saved.rows.at(-1).selected, "w:a");
  await ui.pass(60_000);
  assert.equal(ui.asked(), 3);
  assert.deepEqual(ui.created(), []);
});

test("one that has ended: the first shell starts, once", async t => {
  const ui = await open(t, [silent, [host("w"), host("r")]]);
  assert.deepEqual(ui.created(), []);
  await ui.pass(2_000);
  assert.deepEqual(ui.created(), ["w"]);
  assert.deepEqual(ui.connected, ["w:new"]);
  await ui.pass(60_000);
  assert.equal(ui.asked(), 2);
});

test("one that never answers: after ten seconds the page with its button, which works", async t => {
  const ui = await open(t, [silent]);
  for (let i = 0; i < 4; i++) {
    await ui.pass(2_000);
  }
  // Nothing is offered meanwhile, as while a first shell is made.
  assert.ok(ui.isWaiting());
  await ui.pass(2_000);
  assert.equal(ui.asked(), 6);
  assert.equal(ui.button("terminal-new-w").isDisabled, false);
  await ui.pass(60_000);
  assert.equal(ui.asked(), 6);
  assert.deepEqual(ui.created(), []);
  await ui.press("terminal-new-w");
  assert.deepEqual(ui.created(), ["w"]);
  assert.deepEqual(ui.connected, ["w:new"]);
});

test("closing the window while waiting asks nothing more and starts nothing", async t => {
  const ui = await open(t, [silent, [host("w")]]);
  await ui.pass(1_000);
  await ui.close();
  await ui.pass(60_000);
  assert.equal(ui.asked(), 1);
  assert.deepEqual(ui.created(), []);
  assert.deepEqual(ui.saved.rows, []);
});

test("one in an environment that Terminal would not start in holds up nothing", async t => {
  const ui = await open(t, [[host("w"), host("r", { unanswered: ["x"] })]]);
  assert.deepEqual(ui.created(), ["w"]);
  await ui.pass(60_000);
  assert.equal(ui.asked(), 1);
});

for (const [name, quiet, all] of [
  ["the only one", [host("w", { unanswered: ["a"] })], [host("w", { sessions: ["a"] })]],
  ["one beside another in a split", [host("w", { sessions: ["b"], unanswered: ["a"] })],
    [host("w", { sessions: ["a", "b"] })]],
  ["one in another environment than the first", [host("r"), host("w", { unanswered: ["a"] })],
    [host("r"), host("w", { sessions: ["a"] })]],
]) {
  test(`a kept session that has not answered keeps its place: ${name}`, async t => {
    const columns = name.includes("split") ? [column(pane("w", "a")), column(pane("w", "b"))] : [column(pane("w", "a"))];
    const ui = await open(t, [quiet, all], { layout: { sessions: [kept("w", ...columns)], selected: "w:a" } });
    assert.ok(ui.isWaiting());
    assert.deepEqual(ui.saved.rows, []);
    await ui.pass(2_000);
    assert.deepEqual(panesIn(ui.saved.rows.at(-1)), columns.map(each => `w:${each.id}`));
    assert.equal(ui.saved.rows.at(-1).selected, "w:a");
    assert.deepEqual(ui.connected, columns.map(each => `w:${each.id}`));
    assert.deepEqual(ui.created(), []);
  });
}
