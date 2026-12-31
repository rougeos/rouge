// Real workspace, Kit views and terminal hooks. Only the native engine and the environment service
// are stand-ins. No user environment, app database or desktop window is opened here.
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
const folder = await mkdtemp(join(scratch, "terminal-"));
after(() => rm(folder, { recursive: true, force: true }));
const bundle = join(folder, "screen.mjs");
await build({
  stdin: {
    contents: `
      export { Terminal } from "./terminal.tsx";
      export { Restored } from "./terminal.canvas.tsx";
      export { openWindowState } from "./windowState.ts";
      export { LiveDb } from "@rouge-kit/live-query";
      export { native, Window } from "@rouge-kit/react";
      export { CommandWindow } from "@rouge-kit/commands";
      export { Button, Dialog, IconButton, Menu, SplitView, Tabs, TerminalView } from "@rouge-kit/components";`,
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
const { Terminal, Restored, openWindowState, LiveDb, native, Window, CommandWindow,
  Button, Dialog, IconButton, Menu, SplitView, Tabs, TerminalView } = await import(pathToFileURL(bundle).href);

function host(id, sessions = [], state = "running") {
  return { id, name: id, state, folders: [], ended: [], sessions: sessions.map(id => ({ id, name: "", windows: 0 })) };
}

async function mount(t, environments, saved, { sample, hasLayout = true } = {}) {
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
  const service = {
    list: t.mock.fn(async () => ({ kind: "done", value: environments })),
    create: t.mock.fn(async environment => {
      const session = `new${service.create.mock.callCount() + 1}`;
      const entry = environments.find(row => row.id === environment);
      entry.state = "running";
      entry.sessions.push({ id: session, name: "", windows: 0 });
      return { kind: "done", value: { environment, session } };
    }),
    connect(pair, terminal, size) {
      const { promise, resolve } = Promise.withResolvers();
      sessions.push({ ...pair, terminal, size, finish: resolve });
      terminal.reset();
      terminal.goLive();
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
    await act(() => { root = create(sample ?? createElement(Terminal, { service, saved: state })); });
  };
  await start(saved);
  const props = type => root.root.findByType(type).props;
  const control = (type, id) => root.root.findAllByType(type).find(item => item.props.testID === id)?.props;
  return {
    sessions, service, detached, shown, actions, output, closed, stop, start, props, control, tell, answers, measure,
    has: id => root.root.findAll(node => node.props.testID === id).length > 0,
    screens: () => root.root.findAllByType(TerminalView).map(node => node.props.testID),
    press: id => act(() => { (control(IconButton, id) ?? control(Button, id)).onPress(); }),
    choose: id => act(() => props(Menu).onAction(id)),
    add: () => act(() => props(Tabs).onNew()),
    select: id => act(() => props(Tabs).onSelect(id)),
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
    "You need an administrator account. In Settings → General, check that Developer Mode is on for your account.");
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
    "You need an administrator account. Turn on Developer Mode for your account in Settings → General.");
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
    "You need an administrator account. Turn on Developer Mode for your account in Settings → General.");
  assert.equal(ui.sessions.length, 0);
});
