// Real workspace, Kit views and terminal hooks. Only the native engine and the environment service
// are stand-ins. No user environment, app database or desktop window is opened here.
import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { join } from "node:path";
import { after, test } from "node:test";
import { pathToFileURL } from "node:url";
import { styleCompilerEsbuild } from "@rouge-kit/style/plugins";
import { startFakeEnvironments } from "@rouge-kit/system/testing";
import { build } from "esbuild";
import { createElement } from "react";
import { act, create } from "react-test-renderer";

const scratch = join(import.meta.dirname, "../../../build");
await mkdir(scratch, { recursive: true });
const folder = await mkdtemp(join(scratch, "terminal-"));
after(() => rm(folder, { recursive: true, force: true }));
const bundle = join(folder, "screen.mjs");
await build({
  stdin: {
    contents: `
      export { Terminal } from "./terminal.tsx";
      export { Restored } from "./terminal.canvas.tsx";
      export { openWindowState } from "./windowState.ts";
      export { listEnvironments, newSession } from "./sessions.ts";
      export { environmentsAt } from "@rouge-kit/system/environments";
      export { LiveDb } from "@rouge-kit/live-query";
      export { native, Window } from "@rouge-kit/react";
      export { CommandWindow } from "@rouge-kit/commands";
      export { Button, CommandContextMenu, ContextMenu, Dialog, IconButton, Menu, SectionRow, Spinner, SplitView, Tabs, TerminalView } from "@rouge-kit/components";`,
    resolveDir: join(import.meta.dirname, "../src"),
  },
  outfile: bundle,
  platform: "node",
  format: "esm",
  jsx: "automatic",
  jsxImportSource: "@rouge-kit/react",
  bundle: true,
  external: ["react", "react/*", "bun:*"],
  banner: { js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
  plugins: [styleCompilerEsbuild()],
});

globalThis.IS_REACT_ACT_ENVIRONMENT = true;
process.env.KIT_LANG = "en";
const { environmentsAt, listEnvironments, newSession, Terminal, Restored, openWindowState, LiveDb, native, Window, CommandWindow,
  Button, CommandContextMenu, ContextMenu, Dialog, IconButton, Menu, SectionRow, Spinner, SplitView, Tabs, TerminalView } = await import(pathToFileURL(bundle).href);

function host(id, sessions = [], state = "running") {
  return { id, name: id, state, folders: [], ended: [], sessions: sessions.map(id => ({ id, name: "", windows: 0 })) };
}

// Where no test says otherwise, nothing is said of any environment's setup.
const SILENT = {
  list: { family: "silent", name: "environments.list", observe: () => () => {} },
  refresh: async () => ({ isCurrent: true }),
};

async function mount(t, environments, saved, { sample, hasLayout = true, createNodeMock, live } = {}) {
  const shown = new Set();
  const notify = new Map();
  const answers = [];
  const tell = (id, news) => act(() => { notify.get(id)({ reset: 1, ...news }); });
  const measure = (id, columns, rows) => notify.get(id)({ is: "measured", reset: 0, columns, rows });
  const actions = [];
  const closed = [];
  const output = [];
  let serial = 0;
  globalThis.__kitHost = {
    terminalOpen: (_, hear) => {
      notify.set(++serial, hear);
      return serial;
    },
    terminalPasteAnswered: (id, ticket, isPasted) => answers.push([id, ticket, isPasted]),
    terminalShown(id, visible) {
      if (visible) {
        shown.add(id);
        if (hasLayout) measure(id, 110, 30);
      } else {
        shown.delete(id);
      }
      return 0;
    },
    terminalAct: (id, type) => actions.push([id, type]),
    terminalClose: id => closed.push(id),
    terminalReset: () => 1,
    terminalWrite: (id, bytes) => { output.push([id, new TextDecoder().decode(bytes)]); },
    terminalGoLive: () => {},
  };
  t.mock.method(native, "publishCommands", () => {});
  t.mock.method(native, "focusFirst", async () => true);
  const sessions = [];
  const detached = [];
  const waits = [];
  const service = {
    setups: SILENT,
    waitForSetup: t.mock.fn((environment, { signal, onSetup }) => {
      const { promise, resolve } = Promise.withResolvers();
      waits.push({
        environment, signal,
        tell: setup => act(() => onSetup(setup)),
        end: end => act(async () => { resolve(end); }),
      });
      return promise;
    }),
    list: t.mock.fn(async () => ({ kind: "done", value: environments })),
    create: t.mock.fn(async environment => {
      const session = `new${service.create.mock.callCount() + 1}`;
      const entry = environments.find(row => row.id === environment);
      entry.state = "running";
      entry.sessions.push({ id: session, name: "", windows: 0 });
      return { kind: "done", value: { environment, session } };
    }),
    connect(pair, terminal, size, signal, onRefresh, onLive) {
      const { promise, resolve } = Promise.withResolvers();
      sessions.push({ ...pair, terminal, size, finish: resolve });
      terminal.reset();
      terminal.goLive();
      onLive(true);
      return {
        finished: promise,
        onResize: async () => "written",
        onInput: async () => "written",
        detach: async () => {
          detached.push(pair.session);
          resolve({ kind: "detached" });
        },
      };
    },
  };
  Object.assign(service, live);
  let root;
  const stop = async () => {
    if (root) {
      await act(() => root.unmount());
      root = undefined;
    }
  };
  t.after(async () => {
    await stop();
    delete globalThis.__kitHost;
  });
  const start = async state => {
    await act(() => { root = create(sample ?? createElement(Terminal, { service, saved: state }), { createNodeMock }); });
  };
  await start(saved);
  const props = type => root.root.findByType(type).props;
  const control = (type, id) => root.root.findAllByType(type).find(item => item.props.testID === id)?.props;
  return {
    root: () => root.root,
    sessions, service, detached, waits, shown, actions, output, closed, stop, start, props, control, tell, answers, measure,
    has: id => root.root.findAll(node => node.props.testID === id).length > 0,
    screens: () => root.root.findAllByType(TerminalView).map(node => node.props.testID),
    press: id => act(() => { (control(IconButton, id) ?? control(Button, id)).onPress(); }),
    choose: id => act(() => props(Menu).onAction(id)),
    add: () => act(() => props(Tabs).onNew()),
    select: (id, by = "press") => act(() => props(Tabs).onSelect(id, by)),
  };
}

test("attachment waits for the pane's measured size, once per terminal", async t => {
  const ui = await mount(t, [host("web", ["one"])], undefined, { hasLayout: false });
  assert.deepEqual([...ui.shown], [1]);
  assert.equal(ui.sessions.length, 0);
  await act(() => ui.measure(1, 87, 22));
  assert.deepEqual(ui.sessions.map(item => item.size), [{ columns: 87, rows: 22 }]);
  await act(() => ui.measure(1, 110, 30));
  assert.equal(ui.sessions.length, 1);
  await ui.stop();
  assert.deepEqual(ui.detached, ["one"]);
});

test("a pane closed before layout never attaches, even on a late measurement", async t => {
  const ui = await mount(t, [host("web", ["one"])], undefined, { hasLayout: false });
  assert.deepEqual([...ui.shown], [1]);
  await ui.stop();
  await act(() => ui.measure(1, 87, 22));
  assert.deepEqual(ui.sessions, []);
  assert.deepEqual(ui.detached, []);
});

test("new tabs and splits retain hidden terminals, edit only the selected pane and restore exact pairs", async t => {
  t.mock.method(LiveDb, "openState", async (name, options) => {
    const db = await LiveDb.open(join(folder, name), options);
    return "reason" in db ? db : { db };
  });
  const saved = await openWindowState();
  const ui = await mount(t, [host("web", ["one", "other"]), host("rust", ["one"])], saved);
  assert.deepEqual(ui.screens(), ["terminal-screen-one"]);
  assert.equal(ui.service.create.mock.callCount(), 0);
  assert.equal(ui.sessions.length, 1);
  await ui.add();
  assert.deepEqual(ui.screens(), ["terminal-screen-new1"]);
  assert.deepEqual([...ui.shown], [2]);
  await ui.sessions[0].terminal.write(new TextEncoder().encode("hidden output"));
  assert.deepEqual(ui.output, [[1, "hidden output"]]);
  await ui.select("one");
  assert.deepEqual([...ui.shown], [1]);
  await ui.select("new1");
  await ui.press("terminal-split-right");
  await ui.press("terminal-split-below");
  assert.deepEqual(ui.screens(), ["terminal-screen-new1", "terminal-screen-new2", "terminal-screen-new3"]);
  assert.deepEqual(ui.detached, []);
  const registry = ui.props(CommandWindow).registry;
  for (const key of ["c", "v", "a", "w", "t", "n"]) {
    assert.equal(registry.key({ key, cmd: true, ctrl: true, shift: false, alt: false }), false);
  }
  await ui.tell(4, { is: "selection", isSelected: true });
  const edit = registry.snapshot().menus.find(menu => String(menu.title) === "Edit");
  for (const item of edit.items.filter(row => row.kind === "command")) {
    assert.equal(registry.runMenuItem(item.number), true);
  }
  assert.deepEqual(ui.actions, [[4, "copy"], [4, "paste"], [4, "selectAll"], [4, "clearHistory"]]);
  await act(() => ui.props(SplitView).onResize("new1", 316));
  await act(() => ui.props(Window).onResizeEnd({ width: 940, height: 640 }));
  await ui.choose("rust:one");
  assert.deepEqual([...ui.shown], [5]);
  await ui.choose("web:one");
  assert.deepEqual([...ui.shown], [2, 3, 4]);
  assert.equal(ui.sessions.length, 5);
  await ui.stop();
  assert.deepEqual(ui.detached.sort(), ["new1", "new2", "new3", "one", "one"]);
  assert.equal(ui.closed.length, 5);
  saved.db.raw.close();
  const reopened = await openWindowState();
  t.after(() => reopened.db.raw.close());
  await ui.start(reopened);
  assert.deepEqual(ui.props(Window).initialSize, { width: 940, height: 640 });
  assert.equal(ui.props(Tabs).selected, "new1");
  assert.equal(ui.props(SplitView).panes[0].width, 316);
  assert.deepEqual(ui.screens(), ["terminal-screen-new1", "terminal-screen-new2", "terminal-screen-new3"]);
  assert.deepEqual(ui.sessions.slice(5).map(item => item.session), ["new1", "new2", "new3"]);
  await ui.select("one");
  await ui.select("new1");
  assert.deepEqual(ui.sessions.slice(5).map(item => item.session), ["new1", "new2", "new3", "one"]);
  assert.equal(ui.service.create.mock.callCount(), 3);
  await ui.press("terminal-close-pane");
  assert.deepEqual(ui.detached.slice(5), ["new3"]);
  await ui.choose("web:new3");
  assert.deepEqual(ui.screens(), ["terminal-screen-new3"]);
  await ui.choose("web:one");
  await act(() => ui.props(Tabs).onClose("one", "new1"));
  assert.deepEqual(ui.detached.slice(5), ["new3", "one"]);
  assert.equal(ui.props(Tabs).selected, "new1");
  assert.deepEqual(ui.screens(), ["terminal-screen-new1", "terminal-screen-new2"]);
});

test("a paste waits for explicit confirmation, with Cancel as the default even for a final Return", async t => {
  const ui = await mount(t, [host("web", ["one"])]);
  await ui.tell(1, { is: "confirmPaste", ticket: 1, lines: 1 });
  assert.deepEqual(ui.answers, []);
  assert.equal(String(ui.props(Dialog).description), "Pasting 1 line with a final line break may run the command right away.");
  assert.equal(ui.control(Button, "terminal-paste-cancel").isDefault, true);
  assert.equal(ui.control(Button, "terminal-paste-confirm").isDefault, false);
  await ui.press("terminal-paste-cancel");
  assert.equal(ui.has("terminal-paste"), false);
  assert.deepEqual(ui.answers, [[1, 1, false]]);

  await ui.tell(1, { is: "confirmPaste", ticket: 2, lines: 4 });
  assert.equal(String(ui.props(Dialog).description), "Pasting 4 lines may run commands right away.");
  const confirm = ui.control(Button, "terminal-paste-confirm").onPress;
  await act(() => { confirm(); confirm(); });
  assert.equal(ui.has("terminal-paste"), false);
  assert.deepEqual(ui.answers, [[1, 1, false], [1, 2, true]]);
});

test("a dropped paste or hidden tab cannot answer a later question", async t => {
  const ui = await mount(t, [host("web", ["one"])]);
  await ui.tell(1, { is: "confirmPaste", ticket: 1, lines: 2 });
  const stale = ui.props(Dialog).onConfirm;
  await ui.tell(1, { is: "pasteDropped", ticket: 1 });
  assert.equal(ui.has("terminal-paste"), false);
  await ui.tell(1, { is: "confirmPaste", ticket: 2, lines: 3 });
  await act(stale);
  assert.equal(ui.has("terminal-paste"), true);
  const hidden = ui.props(Dialog).onConfirm;
  await ui.add();
  assert.equal(ui.has("terminal-paste"), false);
  await ui.tell(2, { is: "confirmPaste", ticket: 1, lines: 1 });
  await act(hidden);
  assert.equal(ui.has("terminal-paste"), true);
  await ui.press("terminal-paste-confirm");
  assert.deepEqual(ui.answers, [[2, 1, true]]);

  await ui.tell(2, { is: "confirmPaste", ticket: 2, lines: 2 });
  const closed = ui.props(Dialog).onConfirm;
  await ui.stop();
  await act(closed);
  assert.deepEqual(ui.answers, [[2, 1, true]]);
});

test("a lost connection cancels its paste, and a new connection can ask again in the same pane", async t => {
  const ui = await mount(t, [host("web", ["one"])]);
  await ui.press("terminal-split-right");
  await ui.tell(2, { is: "confirmPaste", ticket: 1, lines: 3 });
  const stale = ui.props(Dialog).onConfirm;
  await act(async () => { ui.sessions[1].finish({ kind: "disconnected" }); });
  assert.equal(ui.has("terminal-paste"), false);
  assert.deepEqual(ui.answers, [[2, 1, false]]);
  await ui.press("terminal-screen-new1-refresh");
  await ui.tell(3, { is: "confirmPaste", ticket: 1, lines: 1 });
  await act(stale);
  await ui.press("terminal-paste-confirm");
  assert.deepEqual(ui.answers, [[2, 1, false], [3, 1, true]]);
});

test("a stopped environment needs one explicit press, including a delayed double press", async t => {
  const ui = await mount(t, [host("web", [], "stopped")]);
  assert.equal(ui.service.create.mock.callCount(), 0);
  assert.deepEqual(ui.screens(), []);
  const button = ui.control(Button, "terminal-new-web");
  assert.equal(String(button.children), "Start and Open Shell");
  await act(() => { button.onPress(); button.onPress(); });
  await act(() => button.onPress());
  assert.equal(ui.service.create.mock.callCount(), 1);
  assert.deepEqual(ui.screens(), ["terminal-screen-new1"]);
});

test("an uncertain start lists candidates but never guesses or repeats the request", async t => {
  const ui = await mount(t, [host("web")]);
  ui.service.create.mock.mockImplementationOnce(async () => ({
    kind: "uncertain", refreshed: { kind: "done", value: [host("web", ["maybe"])] },
  }));
  await ui.press("terminal-new-web");
  assert.equal(ui.has("terminal-error"), true);
  assert.equal(ui.service.create.mock.callCount(), 1);
  assert.deepEqual(ui.screens(), []);
  await ui.choose("web:maybe");
  assert.deepEqual(ui.screens(), ["terminal-screen-maybe"]);
  assert.equal(ui.has("terminal-error"), false);
});

test("a missing saved environment never falls through to an unrelated shell", async t => {
  const layout = { selected: "old:one", sessions: [{ id: "old:one", environment: "old", tabs: [] }] };
  const ui = await mount(t, [host("new", ["one"])], { layout, save() {} });
  assert.equal(ui.has("terminal-error"), true);
  assert.equal(ui.sessions.length, 0);
  assert.equal(ui.service.create.mock.callCount(), 0);
  await ui.choose("new:one");
  assert.equal(ui.sessions[0].environment, "new");
});

test("no environments and a failed refresh are distinct, both without a shell", async t => {
  const ui = await mount(t, []);
  assert.equal(ui.has("terminal-empty"), true);
  assert.equal(String(ui.control("text", "terminal-empty-detail").children),
    "You need an administrator account. In Settings → Account, check that Developer Mode is on for your account.");
  ui.service.list.mock.mockImplementationOnce(async () => ({ kind: "notSent" }));
  await ui.press("terminal-refresh");
  assert.equal(ui.has("terminal-empty"), false);
  assert.equal(ui.has("terminal-error"), true);
  assert.match(String(ui.control("text", "terminal-error").children), /Couldn’t load/);
  ui.service.list.mock.mockImplementationOnce(async () => ({
    kind: "failed", parameters: { reason: "not_in_dev_mode" },
  }));
  await ui.press("terminal-refresh");
  assert.equal(String(ui.control("text", "terminal-error").children),
    "You need an administrator account. Turn on Developer Mode for your account in Settings → Account.");
  assert.equal(ui.sessions.length, 0);
  assert.equal(ui.service.create.mock.callCount(), 0);
});

test("the scripted preview uses the same workspace without a real service", async t => {
  const ui = await mount(t, [], undefined, { sample: createElement(Restored.render) });
  assert.deepEqual(ui.screens(), ["terminal-screen-serve", "terminal-screen-check", "terminal-screen-branch"]);
  await ui.select("site");
  assert.deepEqual(ui.screens(), ["terminal-screen-site"]);
  await ui.add();
  assert.deepEqual(ui.screens(), ["terminal-screen-pane-1"]);
  assert.equal(ui.sessions.length, 0);
  await ui.stop();
});

test("a failed pane can reattach after List without replaying its healthy neighbor", async t => {
  const environments = [host("web", ["one"])];
  const ui = await mount(t, environments);
  await ui.press("terminal-split-right");
  await act(async () => { ui.sessions[1].finish({ kind: "disconnected" }); });
  assert.equal(ui.has("terminal-screen-new1-error"), true);
  await ui.press("terminal-screen-new1-refresh");
  assert.equal(ui.service.list.mock.callCount(), 2);
  assert.deepEqual(ui.sessions.map(item => item.session), ["one", "new1", "new1"]);
  assert.deepEqual(ui.detached, []);
  assert.equal(ui.has("terminal-screen-new1-error"), false);
  environments[0].state = "stopped";
  await act(async () => { ui.sessions[2].finish({ kind: "ended" }); });
  await ui.press("terminal-screen-new1-refresh");
  assert.deepEqual(ui.screens(), []);
  assert.equal(ui.service.create.mock.callCount(), 1);
  assert.equal(String(ui.control(Button, "terminal-new-web").children), "Start and Open Shell");
});

test("a lost start still needs a choice after refresh or restart", async t => {
  const saved = { save(layout) { this.layout = layout; } };
  const environments = [host("web")];
  const ui = await mount(t, environments, saved);
  ui.service.create.mock.mockImplementationOnce(async () => ({
    kind: "uncertain", refreshed: { kind: "notSent" },
  }));
  await ui.press("terminal-new-web");
  assert.equal(ui.control(Button, "terminal-new-web").isDisabled, true);
  environments[0] = host("web", ["maybe"]);
  await ui.press("terminal-refresh");
  assert.deepEqual(ui.screens(), []);
  await ui.stop();
  await ui.start(saved);
  assert.deepEqual(ui.screens(), []);
  await ui.choose("web:maybe");
  assert.deepEqual(ui.screens(), ["terminal-screen-maybe"]);
  assert.equal(ui.has("terminal-error"), false);
  assert.equal(ui.service.create.mock.callCount(), 1);
});

test("closing before a start answers cancels the request and never consumes the late answer", async t => {
  const ui = await mount(t, [host("web")]);
  const pending = Promise.withResolvers();
  ui.service.create.mock.mockImplementationOnce(() => pending.promise);
  await ui.press("terminal-new-web");
  const signal = ui.service.create.mock.calls[0].arguments[2];
  await ui.stop();
  assert.equal(signal.aborted, true);
  await act(() => pending.resolve({ kind: "done", value: { environment: "web", session: "late" } }));
  assert.equal(ui.sessions.length, 0);
});

test("NewSession refused outside Developer Mode gives the Settings route, not an outage", async t => {
  const ui = await mount(t, [host("web")]);
  ui.service.create.mock.mockImplementationOnce(async () => ({
    kind: "failed", parameters: { reason: "not_in_dev_mode" },
  }));
  await ui.press("terminal-new-web");
  assert.equal(String(ui.control("text", "terminal-error").children),
    "You need an administrator account. Turn on Developer Mode for your account in Settings → Account.");
  assert.equal(ui.sessions.length, 0);
});

const preparing = async () => ({
  kind: "failed", error: "com.rougeos.Environments.Refused", parameters: { reason: "preparing" },
});

// A first account's environment: its image isn't there, and the first request starts the download.
async function firstShell(t, environments = [host("web", [], "stopped")], saved) {
  const ui = await mount(t, environments, saved);
  ui.service.create.mock.mockImplementationOnce(preparing);
  return ui;
}

const downloadRow = ui => ui.control(SectionRow, "terminal-download-row");
const ready = { kind: "ready" };

test("a shell that waits for the first download opens once, with only the sizes the service gives", async t => {
  const ui = await firstShell(t);
  const start = ui.control(Button, "terminal-new-web").onPress;
  await act(async () => { start(); start(); });
  await act(async () => { start(); });
  assert.equal(ui.service.create.mock.callCount(), 1);
  assert.equal(ui.waits.length, 1);
  assert.equal(ui.waits[0].environment, "web");
  assert.equal(ui.has("terminal-error"), false);
  assert.equal(String(downloadRow(ui).detail), "Downloading…");
  assert.equal(downloadRow(ui).value, undefined);
  assert.equal(ui.control(Spinner, "terminal-download").value, undefined);
  await ui.waits[0].tell({ kind: "fetching", received: 48_000_000 });
  assert.match(String(downloadRow(ui).value), /^\W*48\sMB\W* downloaded$/);
  assert.equal(ui.control(Spinner, "terminal-download").value, undefined);
  await ui.waits[0].tell({ kind: "fetching", received: 96_000_000, total: 320_000_000 });
  assert.match(String(downloadRow(ui).value), /96\sMB.* of about .*320\sMB/);
  assert.equal(ui.control(Spinner, "terminal-download").value, 0.3);
  await ui.waits[0].tell({ kind: "fetching", received: 96_000_000, total: 400_000_000 });
  assert.equal(ui.control(Spinner, "terminal-download").value, 0.24);
  await act(async () => { start(); });
  assert.equal(ui.service.create.mock.callCount(), 1);
  await ui.waits[0].end(ready);
  assert.equal(ui.service.create.mock.callCount(), 2);
  assert.deepEqual(ui.service.create.mock.calls.map(call => call.arguments[0]), ["web", "web"]);
  assert.deepEqual(ui.screens(), ["terminal-screen-new2"]);
  assert.equal(ui.sessions.length, 1);
  assert.equal(ui.has("terminal-download-row"), false);
});

test("a second preparing reply ends the wait, and Retry is a new press", async t => {
  const ui = await firstShell(t);
  ui.service.create.mock.mockImplementationOnce(preparing, 1);
  await ui.press("terminal-new-web");
  await ui.waits[0].end(ready);
  assert.equal(ui.service.create.mock.callCount(), 2);
  assert.equal(ui.waits.length, 1);
  assert.match(String(downloadRow(ui).detail), /interrupted/);
  assert.equal(ui.has("terminal-download"), false);
  assert.deepEqual(ui.screens(), []);
  await ui.press("terminal-retry");
  assert.equal(ui.service.create.mock.callCount(), 3);
  assert.deepEqual(ui.screens(), ["terminal-screen-new3"]);
});

test("each way a download can end without an image says so and offers Retry", async t => {
  for (const [end, message] of [
    [{ kind: "failed", reason: "noNetwork" }, /reach the download server/],
    [{ kind: "failed", reason: "diskFull" }, /disk is full/],
    [{ kind: "failed", reason: "notFound" }, /isn’t available/],
    [{ kind: "failed", reason: "broken" }, /download failed/],
    [{ kind: "failed", reason: "failed" }, /download failed/],
    [{ kind: "waiting" }, /interrupted/],
    [{ kind: "unavailable", reason: "noService" }, /isn’t available/],
  ]) {
    await t.test(`${end.kind} ${end.reason ?? ""}`, async t => {
      const ui = await firstShell(t);
      await ui.press("terminal-new-web");
      await ui.waits[0].end(end);
      assert.match(String(downloadRow(ui).detail), message);
      assert.equal(ui.has("terminal-download"), false);
      assert.equal(ui.service.create.mock.callCount(), 1);
      ui.service.create.mock.mockImplementationOnce(preparing);
      const retry = ui.control(Button, "terminal-retry").onPress;
      await act(async () => { retry(); retry(); });
      assert.equal(ui.service.create.mock.callCount(), 2);
      assert.equal(ui.waits.length, 2);
      assert.equal(ui.has("terminal-download"), true);
      await ui.waits[1].end(ready);
      assert.deepEqual(ui.screens(), ["terminal-screen-new3"]);
      assert.equal(ui.service.create.mock.callCount(), 3);
    });
  }
});

test("a removed environment or lost Developer Mode ends the wait without a spinner", async t => {
  for (const [end, message] of [
    [{ kind: "noEnvironment" }, /no longer available/],
    [{ kind: "unavailable", reason: "notInDevMode" }, /Turn on Developer Mode/],
  ]) {
    await t.test(end.kind, async t => {
      const ui = await firstShell(t);
      await ui.press("terminal-new-web");
      await ui.waits[0].end(end);
      assert.match(String(ui.control("text", "terminal-error").children), message);
      assert.equal(ui.has("terminal-download-row"), false);
      assert.equal(ui.service.create.mock.callCount(), 1);
    });
  }
});

test("closing during the wait never starts a shell later", async t => {
  const ui = await firstShell(t);
  await ui.press("terminal-new-web");
  await ui.stop();
  assert.equal(ui.waits[0].signal.aborted, true);
  await ui.waits[0].end(ready);
  assert.equal(ui.service.create.mock.callCount(), 1);
  assert.equal(ui.sessions.length, 0);
});

test("a lost reply after the download is never asked again", async t => {
  const environments = [host("web", [], "stopped")];
  const ui = await firstShell(t, environments);
  ui.service.create.mock.mockImplementationOnce(async () => ({ kind: "uncertain", refreshed: { kind: "notSent" } }), 1);
  await ui.press("terminal-new-web");
  await ui.waits[0].end(ready);
  assert.equal(ui.service.create.mock.callCount(), 2);
  assert.match(String(ui.control("text", "terminal-error").children), /may have started/);
  assert.equal(ui.control(Button, "terminal-new-web").isDisabled, true);
  assert.equal(ui.has("terminal-download-row"), false);
  assert.equal(ui.waits.length, 1);
});

test("closing a tab, pressing the selected tab and closing the menu ask for the keyboard back", async t => {
  const ui = await mount(t, [host("web", ["one"])]);
  await ui.add();
  // The test renderer has no element to focus: read what the panes are asked.
  const asked = () => ui.root().findAll(node => typeof node.type === "function" && node.props.focusRequest !== undefined)[0].props.focusRequest;
  let before = asked();
  await act(() => ui.props(Tabs).onClose("one", "new1"));
  assert.equal(asked(), before + 1);
  before = asked();
  await ui.select("new1");
  assert.equal(asked(), before + 1);
  before = asked();
  await act(() => ui.props(Menu).onOpenChange(true));
  assert.equal(asked(), before);
  await act(() => ui.props(Menu).onOpenChange(false));
  assert.equal(asked(), before + 1);
});

// What the person is looking at and typing into: the saved selection, the terminals on screen
// and the calls that move the keyboard.
function inUse(ui, saved) {
  const { selected, sessions } = saved.layout;
  const session = sessions.find(item => item.id === selected);
  const tab = session?.tabs.find(item => item.id === session.activeTab);
  return {
    selected, tab: tab?.id, pane: tab?.activePane,
    shown: [...ui.shown], focused: native.focusFirst.mock.callCount(),
  };
}

const layoutStore = () => ({ save(layout) { this.layout = layout; } });
const entry = (ui, value) => ui.props(Menu).entries.find(item => item.value === value);

// A download for rust, started from a shell of web that the person then goes back to.
async function away(t) {
  const saved = layoutStore();
  const ui = await mount(t, [host("web", ["one"]), host("rust", [], "stopped")], saved);
  ui.service.create.mock.mockImplementationOnce(preparing);
  await ui.choose("new-rust");
  assert.deepEqual(ui.screens(), []);
  assert.equal(ui.has("terminal-download"), true);
  await ui.choose("web:one");
  return { ui, saved };
}

test("a shell that arrives after another one was chosen waits in the menu", async t => {
  const { ui, saved } = await away(t);
  assert.deepEqual(ui.screens(), ["terminal-screen-one"]);
  assert.equal(ui.control(IconButton, "terminal-split-right").isDisabled, true);
  await ui.add();
  await ui.choose("new-web");
  assert.equal(ui.service.create.mock.callCount(), 1);
  await ui.choose("download");
  assert.equal(ui.has("terminal-download"), true);
  await ui.choose("web:one");
  const before = inUse(ui, saved);
  await ui.waits[0].end(ready);
  assert.equal(ui.service.create.mock.callCount(), 2);
  assert.deepEqual(inUse(ui, saved), before);
  assert.deepEqual(ui.screens(), ["terminal-screen-one"]);
  assert.equal(entry(ui, "rust:new2").isChecked, false);
  await ui.choose("rust:new2");
  assert.deepEqual(ui.screens(), ["terminal-screen-new2"]);
  assert.deepEqual(ui.detached, []);
});

test("a failure behind another shell leaves it in front, and the menu leads to the reason", async t => {
  const { ui, saved } = await away(t);
  const before = inUse(ui, saved);
  await ui.waits[0].end({ kind: "failed", reason: "diskFull" });
  assert.deepEqual(inUse(ui, saved), before);
  assert.deepEqual(ui.screens(), ["terminal-screen-one"]);
  assert.equal(ui.has("terminal-download-row"), false);
  for (let visit = 0; visit < 2; visit++) {
    assert.equal(String(entry(ui, "download").label), "Retry");
    await ui.choose("download");
    assert.match(String(downloadRow(ui).detail), /disk is full/);
    assert.equal(ui.service.create.mock.callCount(), 1);
    await ui.choose("web:one");
    assert.deepEqual(ui.screens(), ["terminal-screen-one"]);
  }
  await ui.choose("download");
  await ui.press("terminal-retry");
  assert.deepEqual(ui.screens(), ["terminal-screen-new2"]);
});

// A new tab or split whose image went missing, with the person back in the session before it ends.
for (const [name, press] of [["tab", ui => ui.add()], ["split", ui => ui.press("terminal-split-right")]]) {
  test(`a ${name} that arrives behind another tab changes neither the tab nor the pane in use`, async t => {
    const saved = layoutStore();
    const ui = await mount(t, [host("web", ["one"])], saved);
    await ui.add();
    ui.service.create.mock.mockImplementationOnce(preparing);
    await press(ui);
    assert.equal(ui.has("terminal-download"), true);
    await ui.choose("web:one");
    await ui.select("one");
    const before = inUse(ui, saved);
    assert.equal(before.tab, "one");
    await ui.waits[0].end(ready);
    assert.deepEqual(inUse(ui, saved), before);
    const { tabs } = saved.layout.sessions[0];
    const panes = tabs.flatMap(tab => tab.columns.flatMap(column => column.panes.map(pane => pane.session)));
    assert.deepEqual(panes.sort(), ["new1", "new3", "one"]);
  });
}

test("a new tab whose image went missing opens in its session after the download", async t => {
  const ui = await mount(t, [host("web", ["one"])]);
  ui.service.create.mock.mockImplementationOnce(preparing);
  await ui.add();
  assert.equal(ui.has("terminal-download"), true);
  await ui.waits[0].end(ready);
  assert.deepEqual(ui.screens(), ["terminal-screen-new2"]);
  assert.deepEqual(ui.props(Tabs).tabs.map(tab => tab.id), ["one", "new2"]);
});

// The menus over the shells, one for each pane on screen.
function shellMenu(ui, session) {
  const id = `terminal-menu-${session}`;
  const menu = ui.root().findAllByType(CommandContextMenu).find(node => node.props.testID === id);
  const drawn = () => menu.findByType(ContextMenu).props;
  // Asking for the items of a menu is what makes its pane the one in use: ask as part of an act.
  const asked = async () => {
    let list;
    await act(() => { list = drawn().entries([]); });
    return list;
  };
  return {
    entries: async () => (await asked()).filter(item => !item.separator).map(item => [String(item.label), !item.isDisabled]),
    // As Kit does on a right press: the items are asked for, then the menu opens.
    open: async () => {
      await act(() => { menu.props.items([]); });
      await act(() => menu.props.onOpenChange(true));
    },
    close: () => act(() => menu.props.onOpenChange(false)),
    choose: async label => {
      const { value } = (await asked()).find(item => String(item.label) === label);
      await act(() => drawn().onAction(value, []));
    },
  };
}

test("each shell has a context menu with the Edit menu's four commands", async t => {
  const ui = await mount(t, [host("web", ["one"])]);
  const menu = shellMenu(ui, "one");
  assert.deepEqual(await menu.entries(), [["Copy", false], ["Paste", true], ["Select All", true], ["Clear History", true]]);
  const edit = ui.props(CommandWindow).registry.snapshot().menus.find(item => String(item.title) === "Edit");
  assert.deepEqual(edit.items.filter(item => item.kind === "command").map(item => String(item.title)),
    (await menu.entries()).map(([label]) => label));
  await menu.choose("Paste");
  await menu.choose("Select All");
  await menu.choose("Clear History");
  assert.deepEqual(ui.actions, [[1, "paste"], [1, "selectAll"], [1, "clearHistory"]]);
});

test("Copy is on only while something is selected, in the shell's menu and the Edit menu alike", async t => {
  const ui = await mount(t, [host("web", ["one"])]);
  const registry = () => ui.props(CommandWindow).registry;
  const isEditCopyOn = () => registry().snapshot().menus.find(item => String(item.title) === "Edit")
    .items.find(item => String(item.title) === "Copy").isEnabled;
  const isCopyOn = async () => (await shellMenu(ui, "one").entries())[0][1];
  assert.deepEqual([await isCopyOn(), isEditCopyOn()], [false, false]);
  await ui.tell(1, { is: "selection", isSelected: true });
  assert.deepEqual([await isCopyOn(), isEditCopyOn()], [true, true]);
  await shellMenu(ui, "one").choose("Copy");
  assert.deepEqual(ui.actions, [[1, "copy"]]);
  await ui.tell(1, { is: "selection", isSelected: false });
  assert.deepEqual([await isCopyOn(), isEditCopyOn()], [false, false]);
});

test("a menu that opens over another pane makes it the one in use, and one that stays shut does not", async t => {
  const saved = layoutStore();
  const ui = await mount(t, [host("web", ["one"])], saved);
  await ui.press("terminal-split-right");
  const pane = () => inUse(ui, saved).pane;
  assert.equal(pane(), "new1");
  // Kit says `false` as the menu mounts.
  await shellMenu(ui, "one").close();
  assert.equal(pane(), "new1");
  await shellMenu(ui, "one").open();
  assert.equal(pane(), "one");
  await shellMenu(ui, "one").choose("Select All");
  assert.deepEqual(ui.actions, [[1, "selectAll"]]);
});

test("the arrows stay in the row of tabs, and a press of a tab goes into its shell", async t => {
  // Only the shells' areas are given an element, so that what takes the keyboard can be counted.
  const createNodeMock = element => element.props.role === "none" && element.type === "view" ? {} : null;
  const ui = await mount(t, [host("web", ["one"])], undefined, { createNodeMock });
  await ui.add();
  await ui.add();
  const taken = () => native.focusFirst.mock.callCount();
  let before = taken();
  assert.notEqual(before, 0);
  await ui.select("new1", "arrow");
  await ui.select("one", "arrow");
  await ui.select("one", "arrow");
  assert.deepEqual(ui.screens(), ["terminal-screen-one"]);
  assert.equal(taken(), before);
  await ui.select("new2", "press");
  assert.deepEqual(ui.screens(), ["terminal-screen-new2"]);
  assert.equal(taken(), before + 1);
  await ui.select("new1", "arrow");
  before = taken();
  await ui.select("new1", "press");
  assert.equal(taken(), before + 1);
  // What asks for a shell from the row of tabs gets the keyboard there.
  await ui.select("one", "arrow");
  before = taken();
  await ui.press("terminal-split-right");
  assert.equal(taken(), before + 1);
});

test("after a shell's menu closes the keyboard is in the shell, also from the row of tabs", async t => {
  const createNodeMock = element => element.props.role === "none" && element.type === "view" ? {} : null;
  const ui = await mount(t, [host("web", ["one"])], undefined, { createNodeMock });
  await ui.add();
  const taken = () => native.focusFirst.mock.callCount();
  let before = taken();
  await shellMenu(ui, "new1").close();
  assert.equal(taken(), before);
  await shellMenu(ui, "new1").open();
  assert.equal(taken(), before);
  await shellMenu(ui, "new1").close();
  assert.equal(taken(), before + 1);
  // The keyboard leaves the row of tabs as the menu opens, before the menu takes it.
  await ui.select("one", "arrow");
  before = taken();
  await shellMenu(ui, "one").open();
  assert.equal(taken(), before + 1);
});

// T2987. A download that the system started by itself, over Kit's stand-in for the service: Terminal's
// own List and NewSession, Kit's followed list and Kit's wait. The list is followed as from the
// sandbox, which does not see the service's file.
const ID = "0123456789ab";
const pause = ms => act(() => new Promise(resolve => setTimeout(resolve, ms)));

async function until(isSo, what) {
  const giveUp = performance.now() + 5000;
  while (!isSo()) {
    assert.ok(performance.now() < giveUp, `not seen: ${what}`);
    await pause(20);
  }
}

async function early(t, setup, { onCall, environment } = {}) {
  const fake = await startFakeEnvironments(
    { environments: [{ id: ID, name: "Development", folders: ["/home/ada/Projects"], setup, ...environment }] }, onCall,
  );
  const previous = process.env.XDG_RUNTIME_DIR;
  process.env.XDG_RUNTIME_DIR = fake.folder;
  const { developmentEnvironments, developmentEnvironmentsService } =
    environmentsAt({ file: "/nonexistent/requests", socket: { path: fake.path } });
  const ui = await mount(t, [], undefined, { live: {
    list: listEnvironments, create: newSession, setups: developmentEnvironments,
    waitForSetup: developmentEnvironmentsService.waitForSetup,
  } });
  // After the screen's own end, which the harness registered first.
  t.after(async () => {
    await ui.stop();
    if (previous === undefined) delete process.env.XDG_RUNTIME_DIR;
    else process.env.XDG_RUNTIME_DIR = previous;
    await fake.stop();
  });
  const row = () => ui.control(SectionRow, `terminal-environment-${ID}`);
  const count = method => fake.calls.filter(name => name === method).length;
  /** The calls that come in `ms`. */
  const during = async ms => {
    const before = fake.calls.length;
    await pause(ms);
    return fake.calls.slice(before);
  };
  await until(() => !ui.has("terminal-loading"), "the first list");
  return { ...ui, fake, row, count, during };
}

const press = ui => ui.press(`terminal-new-${ID}`);

test("a download that already runs shows before a press, and its bytes follow about once a second", async t => {
  const ui = await early(t, { kind: "fetching", received: 96_000_000, total: 320_000_000 });
  await until(() => ui.row()?.value, "the bytes");
  assert.equal(String(ui.row().detail), "Downloading…");
  assert.equal(ui.row().isStatus, true);
  assert.match(String(ui.row().value), /96\sMB.* of about .*320\sMB/);
  ui.fake.setSetup(ID, { kind: "fetching", received: 128_000_000, total: 320_000_000 });
  await until(() => /128/.test(ui.row().value), "the next bytes");
  const calls = await ui.during(3000);
  t.diagnostic(`calls in 3 s of a download, not pressed: ${calls.join(" ")}`);
  assert.ok(calls.length >= 2 && calls.length <= 4, String(calls));
  assert.deepEqual([...new Set(calls)], ["List"]);
  // Of unknown size.
  ui.fake.setSetup(ID, { kind: "fetching", received: 48_000_000 });
  await until(() => /downloaded/.test(ui.row().value), "no total");
  assert.match(String(ui.row().value), /^\W*48\sMB\W* downloaded$/);
  ui.fake.setSetup(ID, { kind: "ready" });
  await until(() => String(ui.row().detail) === "Stopped", "ready");
  assert.equal(ui.row().value, undefined);
  await pause(300);
  assert.deepEqual(await ui.during(2500), []);
});

test("one press on a running download follows it from its bytes and opens one shell", async t => {
  const ui = await early(t, { kind: "fetching", received: 96_000_000, total: 320_000_000 });
  await until(() => ui.row()?.value, "the bytes");
  await press(ui);
  // At once: no wait, no "Checking" row and no request for a shell.
  assert.match(String(downloadRow(ui).value), /96\sMB.* of about .*320\sMB/);
  assert.equal(ui.has("terminal-loading"), false);
  assert.equal(ui.control(Spinner, "terminal-download").value, 0.3);
  assert.equal(ui.count("NewSession"), 0);
  await pause(300);
  const calls = await ui.during(3000);
  t.diagnostic(`calls in 3 s of a download, pressed: ${calls.join(" ")}`);
  assert.ok(calls.length >= 2 && calls.length <= 4, String(calls));
  assert.deepEqual([...new Set(calls)], ["List"]);
  ui.fake.setSetup(ID, { kind: "ready" });
  await until(() => ui.sessions.length === 1, "the shell");
  assert.equal(ui.count("NewSession"), 1);
  await pause(300);
  assert.deepEqual(await ui.during(2500), []);
});

test("closing the window or losing the environment ends the following", async t => {
  await t.test("closed", async t => {
    const ui = await early(t, { kind: "fetching" });
    await until(() => ui.count("List") >= 3, "following");
    await ui.stop();
    await new Promise(resolve => setTimeout(resolve, 300));
    const before = ui.fake.calls.length;
    await new Promise(resolve => setTimeout(resolve, 2500));
    assert.equal(ui.fake.calls.length, before);
  });
  await t.test("removed", async t => {
    const ui = await early(t, { kind: "fetching" });
    await until(() => ui.count("List") >= 3, "following");
    ui.fake.set({ environments: [] });
    await until(() => !ui.row(), "the row gone");
    await pause(300);
    assert.deepEqual(await ui.during(2500), []);
  });
});

for (const [reason, message] of [
  ["noNetwork", /reach the download server/], ["diskFull", /disk is full/], ["notFound", /isn’t available/],
  ["broken", /download failed/], ["failed", /download failed/],
]) {
  test(`a download that failed by itself says why before a press: ${reason}`, async t => {
    const ui = await early(t, { kind: "failed", reason });
    await until(() => downloadRow(ui), "the failure");
    assert.match(String(downloadRow(ui).detail), message);
    assert.equal(ui.has("terminal-download"), false);
    await pause(300);
    assert.deepEqual(await ui.during(1500), []);
    // Retry is one press: one request, which starts the download again, then one for the shell.
    await act(async () => {
      downloadRow(ui).children.props.onPress();
      downloadRow(ui).children.props.onPress();
    });
    await until(() => ui.has("terminal-download") && ui.count("NewSession") === 1, "fetching again");
    await pause(1200);
    ui.fake.setSetup(ID, { kind: "ready" });
    await until(() => ui.sessions.length === 1, "the shell");
    assert.equal(ui.count("NewSession"), 2);
  });
}

test("a download that fails under a press keeps the reason, and one restarted elsewhere shows again", async t => {
  const ui = await early(t, { kind: "fetching", received: 1_000_000 });
  await until(() => ui.row()?.value, "the bytes");
  await press(ui);
  ui.fake.setSetup(ID, { kind: "failed", reason: "diskFull" });
  await until(() => ui.has("terminal-download") === false, "failed");
  assert.match(String(downloadRow(ui).detail), /disk is full/);
  assert.equal(ui.count("NewSession"), 0);
  // Settings pressed Retry. The list is read again at a press of Refresh.
  ui.fake.setSetup(ID, { kind: "fetching", received: 2_000_000 });
  await ui.press("terminal-refresh");
  await until(() => ui.row()?.value, "following again");
  assert.equal(downloadRow(ui), undefined);
  assert.equal(ui.count("NewSession"), 0);
});

test("waiting with no reason, and with a reason this reader does not know, are as before", async t => {
  for (const reason of [undefined, "aReasonOfLater"]) {
    await t.test(String(reason), async t => {
      const raw = { environments: [{ id: ID, name: "Development", folders: [], state: "stopped", apps: [], sessions: [], ended: [],
        setup: { state: "waiting", ...(reason && { reason }) } }] };
      const ui = await early(t, { kind: "waiting" }, { onCall: (call, serve) => call.method === "List" ? call.answer(raw) : serve() });
      await pause(300);
      assert.equal(String(ui.row().detail), "The first shell needs a download.");
      assert.deepEqual(await ui.during(2500), []);
      const read = await ui.fake.developmentEnvironmentsService.read();
      assert.deepEqual(read.environments[0].setup, { kind: "waiting" });
    });
  }
});

test("a download held on a metered connection says so, and one press asks for the shell", async t => {
  const ui = await early(t, { kind: "waiting", isMetered: true });
  await until(() => String(ui.row()?.detail) === "To save data, waits for another network.", "held");
  assert.equal(ui.row().value, undefined);
  await pause(300);
  assert.deepEqual(await ui.during(2500), []);
  await press(ui);
  await until(() => ui.count("NewSession") === 1, "the request for a shell");
});

for (const [name, setup] of [["ready", { state: "ready" }], ["from a service that says nothing of setup", undefined]]) {
  test(`nothing more is asked of an environment ${name}`, async t => {
    const raw = { environments: [{ id: ID, name: "Development", folders: [], state: "stopped", apps: [], sessions: [], ended: [], setup }] };
    const ui = await early(t, { kind: "ready" }, { onCall: (call, serve) => call.method === "List" ? call.answer(raw) : serve() });
    assert.equal(String(ui.row().detail), "Stopped");
    await pause(300);
    assert.deepEqual(ui.fake.calls, ["List"]);
    assert.deepEqual(await ui.during(2500), []);
  });
}

const WAITING = "Waiting for the network…";
const running = (received, isWaitingForNetwork) => ({ kind: "fetching", received, total: 320_000_000, isWaitingForNetwork });

test("a running download that loses the network says so before a press, each time, and goes on by itself", async t => {
  const ui = await early(t, running(96_000_000));
  await until(() => ui.row()?.value, "the bytes");
  for (const received of [96_000_000, 128_000_000]) {
    ui.fake.setSetup(ID, running(received, true));
    await until(() => String(ui.row().detail) === WAITING, "waiting for the network");
    // The amount stays, and it is no failure: the line is told, the amount is not.
    assert.match(String(ui.row().value), new RegExp(`${received / 1_000_000}\\sMB.* of about .*320\\sMB`));
    assert.equal(ui.row().isStatus, true);
    assert.equal(ui.row().isWarning, undefined);
    ui.fake.setSetup(ID, running(received + 32_000_000));
    await until(() => String(ui.row().detail) === "Downloading…", "back");
  }
  assert.equal(ui.count("NewSession"), 0);
});

test("one press while a download waits for the network asks for nothing until it is ready", async t => {
  const ui = await early(t, running(96_000_000, true));
  await until(() => String(ui.row()?.detail) === WAITING, "waiting for the network");
  const start = ui.control(Button, `terminal-new-${ID}`).onPress;
  await act(async () => { start(); start(); });
  await act(async () => { start(); });
  const spinner = () => ui.control(Spinner, "terminal-download");
  for (const [isWaiting, detail] of [[true, WAITING], [undefined, "Downloading…"], [true, WAITING]]) {
    ui.fake.setSetup(ID, running(96_000_000, isWaiting));
    await until(() => String(downloadRow(ui).detail) === detail, detail);
    // The ring keeps its share and stands where it is.
    assert.equal(spinner().value, 0.3);
    assert.equal(!!spinner().isStill, !!isWaiting);
    assert.equal(downloadRow(ui).isWarning, false);
    assert.equal(downloadRow(ui).isStatus, true);
    assert.equal(ui.has("terminal-retry"), false);
  }
  assert.equal(ui.count("NewSession"), 0);
  ui.fake.setSetup(ID, { kind: "ready" });
  await until(() => ui.sessions.length === 1, "the shell");
  assert.equal(ui.count("NewSession"), 1);
});

test("a download that waits for the network can still fail, or lose its environment", async t => {
  for (const name of ["failed", "removed"]) {
    await t.test(name, async t => {
      const ui = await early(t, running(96_000_000));
      await until(() => ui.row()?.value, "the bytes");
      await press(ui);
      ui.fake.setSetup(ID, running(96_000_000, true));
      await until(() => String(downloadRow(ui).detail) === WAITING, "waiting for the network");
      if (name === "failed") {
        ui.fake.setSetup(ID, { kind: "failed", reason: "noNetwork" });
        await until(() => ui.has("terminal-download") === false, "failed");
        assert.match(String(downloadRow(ui).detail), /reach the download server/);
        assert.equal(ui.has("terminal-retry"), true);
      } else {
        ui.fake.set({ environments: [] });
        await until(() => !downloadRow(ui), "the row gone");
        assert.match(String(ui.control("text", "terminal-error").children), /no longer available/);
      }
      assert.equal(ui.count("NewSession"), 0);
    });
  }
});

test("the menu says what the row says of a download that waits for the network", async t => {
  const { ui } = await away(t);
  await ui.waits[0].tell(running(96_000_000, true));
  assert.equal(String(entry(ui, "download").label), WAITING);
  await ui.waits[0].tell(running(128_000_000));
  assert.equal(String(entry(ui, "download").label), "Downloading…");
});
