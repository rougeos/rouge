// Real workspace, Kit views and terminal hooks. Only the native engine and the environment service
// are stand-ins. No user environment, app database or desktop window is opened here.
import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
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
      export { decode, fromWidths, keepPanes, resized, serialize, sharesOf, split } from "./layout.ts";
      export { LiveDb } from "@rouge-kit/live-query";
      export { setLanguage } from "@rouge-kit/intl";
      export { fake, Fakes, native, useViewSize, Window } from "@rouge-kit/react";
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
const { decode, fromWidths, keepPanes, resized, serialize, sharesOf, split, fake, Fakes, useViewSize, Terminal, Restored, openWindowState, LiveDb, setLanguage, native, Window, CommandWindow,
  Button, CommandContextMenu, ContextMenu, Dialog, IconButton, Menu, SectionRow, Spinner, SplitView, Tabs, TerminalView } = await import(pathToFileURL(bundle).href);

function host(id, sessions = [], state = "running") {
  return { id, name: id, state, folders: [], ended: [], sessions: sessions.map(id => ({ id, name: "", windows: 0 })) };
}

async function mount(t, environments, saved, { sample, hasLayout = true, createNodeMock, isCommandLogo = true } = {}) {
  const shown = new Set();
  const notify = new Map();
  const answers = [];
  const tell = (id, news) => act(() => { notify.get(id)({ reset: 1, ...news }); });
  const measure = (id, columns, rows) => notify.get(id)({ is: "measured", reset: 0, columns, rows });
  const actions = [];
  const closed = [];
  const output = [];
  let serial = 0;
  const requests = [];
  globalThis.__kitHost = {
    // Our desktop: the logo key is Command.
    isCommandLogo: () => isCommandLogo,
    request: json => {
      requests.push(JSON.parse(json));
      return "";
    },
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
    registry: () => props(CommandWindow).registry,
    windowCloses: () => requests.filter(request => request.op === "closeWindow").length,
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
  await act(() => ui.props(SplitView).onResize("new1", 0.4));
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
  assert.equal(ui.props(SplitView).panes[0].share, 0.4);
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

test("a paste waits for explicit confirmation, with no button for a Return still coming", async t => {
  const ui = await mount(t, [host("web", ["one"])]);
  await ui.tell(1, { is: "confirmPaste", ticket: 1, lines: 1 });
  assert.deepEqual(ui.answers, []);
  assert.equal(String(ui.props(Dialog).description), "Pasting 1 line with a final line break may run the command right away.");
  assert.equal(ui.props(Dialog).loss, "warned");
  assert.equal(!!ui.control(Button, "terminal-paste-cancel").isDefault, false);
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

test("a press for a stopped environment starts one shell, also when pressed twice before it is drawn", async t => {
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
  // A shell elsewhere and a choice owed: nothing starts or is chosen by itself.
  const saved = { layout: { sessions: [], needsChoice: true }, save(layout) { this.layout = layout; } };
  const environments = [host("web"), host("zsh", ["other"])];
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

const near = (got, want) => assert.deepEqual(got.map(value => Math.round(value * 1e6) / 1e6), want.map(value => Math.round(value * 1e6) / 1e6));
const columns = (...sizes) => sizes.map((size, i) => ({ id: `c${i}`, panes: [{ environment: "web", session: `c${i}` }], ...size }));
const tab = (...sizes) => ({ id: "c0", activePane: "c0", columns: columns(...sizes) });

test("a column keeps its part of the window: a new one takes an equal part, a closed one gives its room in proportion", () => {
  near(sharesOf(columns({}, {}, {})), [1 / 3, 1 / 3, 1 / 3]);
  // While no divider was moved all stay equal, and nothing is said of it.
  const equal = split(tab({}, {}), { environment: "web", session: "new" }, "right");
  assert.deepEqual(equal.columns.map(column => column.share), [undefined, undefined, undefined]);
  const moved = split(tab({ share: 0.75 }, { share: 0.25 }), { environment: "web", session: "new" }, "right");
  near(moved.columns.map(column => column.share), [0.5, 1 / 3, 1 / 6]);
  assert.equal(moved.columns[1].id, "new");
  const session = { id: "web:c0", environment: "web", activeTab: "c0", tabs: [tab({ share: 0.5 }, { share: 0.3 }, { share: 0.2 })] };
  near(sharesOf(keepPanes(session, pair => pair.session !== "c1").tabs[0].columns), [5 / 7, 2 / 7]);
  // A pane below another changes no width.
  near(sharesOf(split(tab({ share: 0.75 }, { share: 0.25 }), { environment: "web", session: "new" }, "below").columns), [0.75, 0.25]);
  // What a divider says; the last column has what the others leave.
  near(resized(tab({}, {}, {}), { c0: 0.5, c1: 0.2 }).columns.map(column => column.share), [0.5, 0.2, 0.3]);
});

test("an older Terminal's widths become shares that draw the same, and what cannot be used gives equal parts", () => {
  // It drew 396 | the rest in any window; with widths saved, those and the rest. The first held the
  // window's 8 pt.
  near(fromWidths(tab({ width: 308 }, { width: 200 }, {}), 1000).columns.map(column => column.share), [0.3, 0.2, 0.5]);
  near(fromWidths(tab({ width: 508 }, {}, {}), 1000).columns.map(column => column.share), [0.5, 0.264, 0.236]);
  // Too narrow for them: the later ones gave way first, down to 120.
  near(fromWidths(tab({ width: 408 }, { width: 300 }, {}), 600).columns.map(column => column.share), [360 / 600, 120 / 600, 120 / 600]);
  assert.deepEqual(fromWidths(tab({ width: 408 }, { width: 300 }, {}), 300).columns.map(column => [column.share, column.width]), [[undefined, undefined], [undefined, undefined], [undefined, undefined]]);
  assert.deepEqual(fromWidths(tab({ width: 400 }), 800).columns.map(column => Object.keys(column)), [["id", "panes"]]);

  const row = sizes => JSON.stringify({ selected: "web:c0", sessions: [{ id: "web:c0", environment: "web", activeTab: "c0", tabs: [tab(...sizes)] }] });
  for (const wrong of [-1, 0, null, "wide", {}]) {
    const read = decode(row([{ share: wrong }, { share: 0.5, width: wrong }])).sessions[0].tabs[0].columns;
    assert.deepEqual(read.map(column => column.width), [undefined, undefined]);
    near(sharesOf(read), [0.5, 0.5]);
  }
  near(sharesOf(decode(row([{ share: 3 }, { share: 1 }])).sessions[0].tabs[0].columns), [0.75, 0.25]);
  near(sharesOf(decode(row([{ share: 1e308 }, { share: 1e308 }])).sessions[0].tabs[0].columns), [0.5, 0.5]);
  // What is saved now has no `width`: an older Terminal reads it, with equal columns.
  assert.equal(serialize(decode(row([{ share: 0.7 }, { share: 0.3 }]))).includes("width"), false);
});

test("saved widths are drawn as they were until the window's first layout, then kept as shares of it", async t => {
  const pairs = ["a", "b", "c"].map(session => ({ environment: "web", session }));
  const layout = { selected: "web:a", sessions: [{ id: "web:a", environment: "web", activeTab: "a", tabs: [{
    id: "a", activePane: "a", columns: [{ id: "a", width: 308, panes: [pairs[0]] }, { id: "b", panes: [pairs[1]] }, { id: "c", panes: [pairs[2]] }],
  }] }] };
  const saved = [];
  let size;
  const fakes = [fake(useViewSize, () => size)];
  const state = { layout, save: next => saved.push(next) };
  const ui = await mount(t, [host("web", ["a", "b", "c"])], undefined, { sample: createElement("none") });
  await ui.stop();
  const draw = () => createElement(Fakes, { fakes }, createElement(Terminal, { service: ui.service, saved: state }));
  let root;
  await act(() => { root = create(draw()); });
  const panes = () => root.root.findByType(SplitView).props.panes.map(pane => [pane.width, pane.share]);
  assert.deepEqual(panes(), [[308, undefined], [264, undefined], [undefined, undefined]]);
  size = { width: 1210, height: 700 };
  await act(() => root.update(draw()));
  assert.deepEqual(panes(), [[undefined, 0.25], [undefined, 0.22], [undefined, undefined]]);
  near(saved.at(-1).sessions[0].tabs[0].columns.map(column => column.share), [0.25, 0.22, 0.53]);
  assert.equal(saved.at(-1).sessions[0].tabs[0].columns.some(column => "width" in column), false);
  await act(() => root.unmount());
});

// Only the shells' areas are given an element, so that what takes the keyboard can be counted.
const shellAreas = element => element.props.role === "none" && element.type === "view" ? {} : null;

// Command-W, and with Shift, as the window's keys (T3156).
const PRESS = { key: "w", cmd: true, ctrl: false, shift: false, alt: false, repeat: false };
const closeKey = (ui, more) => act(() => ui.registry().key({ ...PRESS, ...more }));
const fileRows = ui => ui.registry().snapshot().menus.find(menu => menu.title === "File").items
  .filter(row => row.kind === "command" && (row.id === "file.close" || row.id === "window.close"))
  .map(row => `${row.title} ${row.shortcut ?? "-"}${row.isEnabled ? "" : " (off)"}`);

test("Command-W closes the pane, then its tab, then the window, and the File menu says which", async t => {
  const ui = await mount(t, [host("web", ["one", "other"]), host("rust", ["one"])], undefined, { createNodeMock: shellAreas });
  await ui.add();
  await ui.press("terminal-split-right");
  assert.deepEqual(ui.screens(), ["terminal-screen-new1", "terminal-screen-new2"]);
  assert.deepEqual(fileRows(ui), ["Close Pane Mod+W", "Close Window Shift+Mod+W"]);
  const focused = native.focusFirst.mock.callCount();
  await closeKey(ui);
  assert.deepEqual(ui.screens(), ["terminal-screen-new1"]);
  assert.equal(ui.props(Tabs).selected, "new1");
  assert.ok(native.focusFirst.mock.callCount() > focused);
  assert.deepEqual(ui.detached, ["new2"]);
  assert.deepEqual(fileRows(ui), ["Close Tab Mod+W", "Close Window Shift+Mod+W"]);
  await closeKey(ui);
  assert.deepEqual(ui.screens(), ["terminal-screen-one"]);
  assert.deepEqual(ui.detached, ["new2", "new1"]);
  // Five sessions are in the menu, one of them in front, and no other holds the window open.
  assert.equal(ui.props(Menu).entries.filter(entry => entry.value?.includes(":")).length, 5);
  assert.deepEqual(fileRows(ui), ["Close Window Mod+W"]);
  assert.equal(ui.windowCloses(), 0);
  await closeKey(ui);
  assert.equal(ui.windowCloses(), 1);
  assert.deepEqual(ui.screens(), ["terminal-screen-one"]);
  assert.equal(ui.service.create.mock.callCount(), 2);
});

test("the tab beside the closed one is shown, as the tab's own close does", async t => {
  const ui = await mount(t, [host("web", ["one"])]);
  await ui.add();
  await ui.add();
  await ui.select("new1");
  await closeKey(ui);
  assert.equal(ui.props(Tabs).selected, "new2");
  await closeKey(ui);
  assert.deepEqual(ui.screens(), ["terminal-screen-one"]);
});

test("Shift-Command-W closes the window at once, and Control-W is not the window's", async t => {
  const ui = await mount(t, [host("web", ["one"])]);
  await ui.press("terminal-split-right");
  for (const shift of [false, true]) {
    await closeKey(ui, { cmd: false, ctrl: true, shift });
  }
  assert.equal(ui.windowCloses(), 0);
  assert.equal(ui.screens().length, 2);
  await closeKey(ui, { shift: true });
  assert.equal(ui.windowCloses(), 1);
  assert.equal(ui.screens().length, 2);
  assert.deepEqual(ui.detached, []);
});

test("a held Command-W closes one thing", async t => {
  const ui = await mount(t, [host("web", ["one"])]);
  await ui.press("terminal-split-right");
  await ui.press("terminal-split-right");
  await closeKey(ui);
  for (let i = 0; i < 5; i++) {
    await closeKey(ui, { repeat: true });
  }
  assert.equal(ui.screens().length, 2);
  assert.equal(ui.windowCloses(), 0);
});

test("with nothing open, Command-W closes the window", async t => {
  const ui = await mount(t, [host("web", [], "stopped")]);
  assert.deepEqual(fileRows(ui), ["Close Window Mod+W"]);
  await closeKey(ui);
  assert.equal(ui.windowCloses(), 1);
});

test("while a shell is being opened, the key waits beside a shell and closes a window with none", async t => {
  const ui = await mount(t, [host("web", ["one"])]);
  const held = Promise.withResolvers();
  ui.service.create.mock.mockImplementationOnce(() => held.promise);
  await ui.add();
  assert.deepEqual(fileRows(ui), ["Close Window Shift+Mod+W"]);
  await closeKey(ui);
  assert.equal(ui.windowCloses(), 0);
  await act(async () => held.resolve({ kind: "notSent" }));
  assert.deepEqual(fileRows(ui), ["Close Window Mod+W"]);

  await ui.press("terminal-split-right");
  const again = Promise.withResolvers();
  ui.service.create.mock.mockImplementationOnce(() => again.promise);
  await ui.add();
  assert.deepEqual(fileRows(ui), ["Close Pane Mod+W (off)", "Close Window Shift+Mod+W"]);
  await closeKey(ui);
  assert.equal(ui.screens().length, 2);
  await act(async () => again.resolve({ kind: "notSent" }));
});

test("while the first shell is being opened, with none shown, Command-W closes the window", async t => {
  const none = await mount(t, [host("web", [], "stopped")]);
  none.service.create.mock.mockImplementationOnce(() => new Promise(() => {}));
  await none.press("terminal-new-web");
  await closeKey(none);
  assert.equal(none.windowCloses(), 1);
});

test("behind the paste question, neither key closes anything", async t => {
  const ui = await mount(t, [host("web", ["one"])]);
  await ui.tell(1, { is: "confirmPaste", ticket: 1, lines: 2 });
  assert.deepEqual(fileRows(ui), ["Close Window Mod+W (off)"]);
  await closeKey(ui);
  await closeKey(ui, { shift: true });
  assert.equal(ui.windowCloses(), 0);
  assert.equal(ui.has("terminal-paste"), true);
  assert.deepEqual(ui.answers, []);
  await ui.press("terminal-paste-cancel");

  await ui.press("terminal-split-right");
  await ui.tell(2, { is: "confirmPaste", ticket: 1, lines: 2 });
  assert.deepEqual(fileRows(ui), ["Close Pane Mod+W (off)", "Close Window Shift+Mod+W (off)"]);
  await closeKey(ui);
  assert.equal(ui.screens().length, 2);
  assert.equal(ui.has("terminal-paste"), true);
});

test("a pane whose shell has ended closes as any other", async t => {
  const ui = await mount(t, [host("web", ["one"])]);
  await ui.press("terminal-split-right");
  await act(async () => { ui.sessions[1].finish({ kind: "ended" }); });
  await closeKey(ui);
  assert.deepEqual(ui.screens(), ["terminal-screen-one"]);
  await act(async () => { ui.sessions[0].finish({ kind: "ended" }); });
  await closeKey(ui);
  assert.equal(ui.windowCloses(), 1);
});

test("the arrows in the row of tabs, then Command-W: the tab closes and the keyboard goes into a shell", async t => {
  const ui = await mount(t, [host("web", ["one"])], undefined, { createNodeMock: shellAreas });
  await ui.add();
  await ui.select("one", "arrow");
  const focused = native.focusFirst.mock.callCount();
  await closeKey(ui);
  assert.deepEqual(ui.screens(), ["terminal-screen-new1"]);
  assert.ok(native.focusFirst.mock.callCount() > focused);
});

test("after closing down to the window, Terminal opens again on the shell that was left", async t => {
  t.mock.method(LiveDb, "openState", async (name, options) => {
    const db = await LiveDb.open(join(folder, `close-${name}`), options);
    return "reason" in db ? db : { db };
  });
  const saved = await openWindowState();
  const ui = await mount(t, [host("web", ["one"])], saved);
  await ui.add();
  await ui.press("terminal-split-right");
  await closeKey(ui);
  await closeKey(ui);
  await closeKey(ui);
  assert.equal(ui.windowCloses(), 1);
  await ui.stop();
  saved.db.raw.close();
  const reopened = await openWindowState();
  t.after(() => reopened.db.raw.close());
  await ui.start(reopened);
  assert.deepEqual(ui.screens(), ["terminal-screen-one"]);
  assert.equal(ui.has("terminal-error"), false);
  assert.equal(ui.service.create.mock.callCount(), 2);
});

test("with the shortcuts on Control, Control-Shift-W stays Close Window's and closes no pane", async t => {
  const { platform } = process;
  Object.defineProperty(process, "platform", { value: "linux" });
  t.after(() => Object.defineProperty(process, "platform", { value: platform }));
  const ui = await mount(t, [host("web", ["one"])], undefined, { isCommandLogo: false });
  assert.deepEqual(fileRows(ui), ["Close Window Shift+Mod+W"]);
  await ui.press("terminal-split-right");
  assert.deepEqual(fileRows(ui), ["Close Pane -", "Close Window Shift+Mod+W"]);
  await closeKey(ui, { ctrl: true });
  assert.equal(ui.windowCloses(), 0);
  await closeKey(ui, { ctrl: true, shift: true });
  assert.equal(ui.windowCloses(), 1);
  assert.equal(ui.screens().length, 2);
});

const arrow = (ui, key, more) => closeKey(ui, { key: `Arrow${key}`, ...more });
const windowRows = ui => {
  const [panes, , previous, next] = ui.registry().snapshot().menus.find(menu => menu.title === "Window").items;
  return [...panes.items, previous, next].map(row => `${row.title} ${row.shortcut ?? "-"}${row.isEnabled ? "" : " (off)"}`);
};
const ALL_OFF = [
  "Select Pane Above Mod+Up (off)", "Select Pane Below Mod+Down (off)", "Select Pane to the Left Mod+Left (off)",
  "Select Pane to the Right Mod+Right (off)", "Show Previous Tab Shift+Mod+Left (off)", "Show Next Tab Shift+Mod+Right (off)",
];

// Tab "one": "one" at the left, "new1" above "new2" at the right. Tab "new3": one pane.
async function twoTabs(t) {
  const saved = layoutStore();
  const ui = await mount(t, [host("web", ["one"])], saved, { createNodeMock: shellAreas });
  await ui.press("terminal-split-right");
  await ui.press("terminal-split-below");
  await ui.add();
  const at = () => inUse(ui, saved).pane;
  // Each press: the pane in use afterwards. One that moves takes the keyboard.
  const walk = async (keys, more) => {
    const seen = [];
    for (const key of keys) {
      const before = at();
      const focused = native.focusFirst.mock.callCount();
      await arrow(ui, key, more);
      assert.equal(native.focusFirst.mock.callCount() > focused, at() !== before, `${key} from ${before}`);
      seen.push(at());
    }
    return seen;
  };
  return { ui, at, walk };
}

test("Command with an arrow goes from pane to pane, and on to the tab beside at an edge", async t => {
  const { ui, at, walk } = await twoTabs(t);
  assert.equal(at(), "new3");
  // Right off the last tab, round to the first, at its left column.
  assert.deepEqual(await walk(["Right", "Right", "Down", "Down", "Up", "Up"]),
    ["one", "new1", "new2", "new2", "new1", "new1"]);
  // The lower of two is left for the one beside it, and beside a whole height the upper is come to.
  assert.deepEqual(await walk(["Down", "Left", "Right", "Right"]), ["new2", "one", "new1", "new3"]);
  // Back: at its right column.
  assert.deepEqual(await walk(["Left", "Left", "Left"]), ["new1", "one", "new3"]);
  assert.deepEqual(await walk(["Up", "Down"]), ["new3", "new3"]);
  assert.deepEqual(ui.detached, []);
});

test("Shift-Command-Left and Right show the tab beside, in the pane last in use there, held or not", async t => {
  const { ui, at, walk } = await twoTabs(t);
  assert.deepEqual(await walk(["Left", "Down"]), ["new1", "new2"]);
  assert.deepEqual(await walk(["Right", "Left", "Left"], { shift: true }), ["new3", "new2", "new3"]);
  assert.deepEqual(await walk(["Right"], { shift: true, repeat: true }), ["new2"]);
  assert.equal(ui.props(Tabs).selected, "one");
});

test("with one tab and one pane the arrows do nothing, and the rows are off", async t => {
  const ui = await mount(t, [host("web", ["one"])]);
  assert.deepEqual(windowRows(ui), ALL_OFF);
  for (const key of ["Up", "Down", "Left", "Right"]) {
    for (const shift of [false, true]) {
      assert.equal(ui.registry().key({ ...PRESS, key: `Arrow${key}`, shift }), false);
    }
  }
  await ui.press("terminal-split-right");
  assert.deepEqual(windowRows(ui), ALL_OFF.map(row => row.startsWith("Select Pane to the Left") ? row.replace(" (off)", "") : row));
});

test("arrows with Control, Option or alone are not the window's, nor any behind the paste question", async t => {
  const { ui, at } = await twoTabs(t);
  for (const key of ["ArrowLeft", "ArrowRight", "ArrowUp", "ArrowDown"]) {
    for (const more of [{ cmd: false }, { cmd: false, shift: true }, { cmd: false, ctrl: true }, { cmd: false, alt: true }, { alt: true }]) {
      assert.equal(ui.registry().key({ ...PRESS, key, ...more }), false);
    }
  }
  await ui.tell(4, { is: "confirmPaste", ticket: 1, lines: 2 });
  await arrow(ui, "Left");
  await arrow(ui, "Left", { shift: true });
  assert.equal(at(), "new3");
  assert.equal(ui.has("terminal-paste"), true);
});

test("where the language is read from the right, left is still left on the screen", async t => {
  // A catalog with no words of its own: the text stays English, read from the right.
  const catalogs = join(folder, "catalogs");
  await mkdir(catalogs, { recursive: true });
  await writeFile(join(catalogs, "ar.json"), JSON.stringify({ messages: {} }));
  setLanguage("ar", catalogs);
  t.after(() => setLanguage("en"));
  const { ui, walk } = await twoTabs(t);
  // The screen's left column is the last one, so "right" from the first column leaves the tab.
  assert.deepEqual(await walk(["Left", "Left", "Right"]), ["one", "new1", "one"]);
  const rows = ui.registry().snapshot().menus.at(-1).items.slice(2, 4);
  assert.deepEqual(rows.map(row => row.shortcut), ["Shift+Mod+Left", "Shift+Mod+Right"]);
});

// The rows of a menu that have these ids; one that its handler leaves out is not in the menu bar.
const menuRows = (ui, title, match) => ui.registry().snapshot().menus.find(menu => menu.title === title).items
  .filter(row => row.kind === "command" && match.test(row.id) && !row.isHidden)
  .map(row => `${row.title} ${row.shortcut ?? "-"}${row.isEnabled ? "" : " (off)"}`);
const tabRows = ui => menuRows(ui, "Window", /^window\.showTab/);
const splitRows = ui => menuRows(ui, "File", /^file\.split/);
const digit = (ui, number, more) => closeKey(ui, { key: String(number), ...more });

test("Command-D splits to the right, with Shift below, once for a held key", async t => {
  const ui = await mount(t, [host("web", ["one"])], undefined, { createNodeMock: shellAreas });
  assert.deepEqual(splitRows(ui), ["Split Right Mod+D", "Split Below Shift+Mod+D"]);
  await closeKey(ui, { key: "d" });
  assert.deepEqual(ui.screens(), ["terminal-screen-one", "terminal-screen-new1"]);
  assert.equal(ui.props(SplitView).panes.length, 2);
  await closeKey(ui, { key: "d", shift: true });
  assert.equal(ui.props(SplitView).panes.length, 2);
  assert.equal(ui.screens().length, 3);
  await closeKey(ui, { key: "d", repeat: true });
  await closeKey(ui, { key: "d", shift: true, repeat: true });
  assert.equal(ui.service.create.mock.callCount(), 2);
});

test("splitting is off where its buttons are off, and with nothing to split", async t => {
  const ui = await mount(t, [host("web", ["one"])]);
  ui.service.create.mock.mockImplementationOnce(() => Promise.withResolvers().promise);
  await closeKey(ui, { key: "d" });
  assert.equal(ui.control(IconButton, "terminal-split-right").isDisabled, true);
  assert.deepEqual(splitRows(ui), ["Split Right Mod+D (off)", "Split Below Shift+Mod+D (off)"]);
  await closeKey(ui, { key: "d" });
  assert.equal(ui.service.create.mock.callCount(), 1);
  await ui.stop();
  const empty = await mount(t, []);
  assert.deepEqual(splitRows(empty), ["Split Right Mod+D (off)", "Split Below Shift+Mod+D (off)"]);
  assert.deepEqual(tabRows(empty), ["Show Tab 1 Mod+1 (off)"]);
});

test("Command with a digit shows that tab, and the menu has a row for each tab there is", async t => {
  const ui = await mount(t, [host("web", ["one"])], undefined, { createNodeMock: shellAreas });
  assert.deepEqual(tabRows(ui), ["Show Tab 1 Mod+1"]);
  await ui.add();
  await ui.add();
  assert.deepEqual(tabRows(ui), ["Show Tab 1 Mod+1", "Show Tab 2 Mod+2", "Show Tab 3 Mod+3"]);
  await digit(ui, 1);
  assert.equal(ui.props(Tabs).selected, "one");
  await digit(ui, 3);
  assert.equal(ui.props(Tabs).selected, "new2");
  await digit(ui, 2);
  assert.equal(ui.props(Tabs).selected, "new1");
  await digit(ui, 9);
  assert.equal(ui.props(Tabs).selected, "new1");
  await closeKey(ui, {});
  assert.deepEqual(tabRows(ui), ["Show Tab 1 Mod+1", "Show Tab 2 Mod+2"]);
});

test("more than nine tabs have nine rows, and the ninth is the ninth", async t => {
  const ui = await mount(t, [host("web", ["one"])], undefined, { createNodeMock: shellAreas });
  for (let i = 0; i < 10; i++) {
    await ui.add();
  }
  assert.equal(tabRows(ui).length, 9);
  await digit(ui, 9);
  assert.equal(ui.props(Tabs).selected, "new8");
});

for (const [choice, isCommandLogo, held, shortcuts] of [
  ["Command", true, {}, ["Copy Mod+C", "Paste Mod+V"]],
  ["Control", false, { cmd: true, ctrl: true, shift: true }, ["Copy Shift+Mod+C", "Paste Shift+Mod+V"]],
]) {
  test(`Edit shows the shell's own keys for Copy and Paste, with ${choice}, and each acts once`, async t => {
    const platform = process.platform;
    if (!isCommandLogo) {
      Object.defineProperty(process, "platform", { value: "linux" });
      t.after(() => Object.defineProperty(process, "platform", { value: platform }));
    }
    const ui = await mount(t, [host("web", ["one"])], undefined, { isCommandLogo });
    const edit = () => menuRows(ui, "Edit", /^edit\.(copy|paste)$/);
    assert.deepEqual(edit(), [`${shortcuts[0]} (off)`, shortcuts[1]]);
    // Nothing selected: the key copies nothing.
    await closeKey(ui, { key: "c", ...held });
    await closeKey(ui, { key: "v", ...held });
    assert.deepEqual(ui.actions, [[1, "paste"]]);
    await ui.tell(1, { is: "selection", isSelected: true });
    await closeKey(ui, { key: "c", ...held });
    await closeKey(ui, { key: "v", repeat: true, ...held });
    assert.deepEqual(ui.actions, [[1, "paste"], [1, "copy"]]);
    if (!isCommandLogo) {
      assert.deepEqual(splitRows(ui), ["Split Right -", "Split Below -"]);
      assert.deepEqual(tabRows(ui), ["Show Tab 1 -"]);
      for (const key of ["d", "1"]) {
        assert.equal(ui.registry().key({ ...PRESS, ...held, key }), false);
        assert.equal(ui.registry().key({ ...PRESS, key, ctrl: true }), false);
      }
    }
  });
}
