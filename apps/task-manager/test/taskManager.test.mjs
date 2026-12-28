// Exercise the screen and Kit's actual table over generated launches. No window host or service.
import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { join } from "node:path";
import { after, test } from "node:test";
import { pathToFileURL } from "node:url";
import { styleCompilerEsbuild } from "@rouge-kit/style/plugins";
import { build } from "esbuild";
import { createElement } from "react";
import { act, create } from "react-test-renderer";

const app = join(import.meta.dirname, "..");
const scratch = join(app, "../../build");
await mkdir(scratch, { recursive: true });
const folder = await mkdtemp(join(scratch, "task-manager-"));
after(() => rm(folder, { recursive: true, force: true }));
const bundle = join(folder, "screen.mjs");
await build({
  stdin: {
    contents: `
      export { TaskManager } from "./src/taskManager.tsx";
      export { Running } from "./src/taskManager.canvas.tsx";
      export { useTaskManager } from "./src/useTaskManager.ts";
      export { fake, Fakes, native, Window } from "@rouge-kit/react";
      export { CommandWindow } from "@rouge-kit/commands";
      export { Button, Dialog, SearchField, Table, useAppIcons } from "@rouge-kit/components";`,
    resolveDir: app,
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

// A local clock different from UTC also on CI. Node runs each test file in its own process.
process.env.TZ = "Pacific/Honolulu";
process.env.LC_ALL = "en_US.UTF-8";
process.env.KIT_LANG = "en";
globalThis.IS_REACT_ACT_ENVIRONMENT = true;
const { Button, CommandWindow, Dialog, fake, Fakes, native, Running, SearchField, Table, TaskManager, useAppIcons, useTaskManager, Window } =
  await import(pathToFileURL(bundle).href);

async function mount(t, screen) {
  t.mock.method(native, "publishCommands", () => {});
  t.mock.method(native, "focusFirst", async () => true);
  let tree;
  t.after(async () => { await act(() => tree?.unmount()); });
  await act(() => { tree = create(screen); });
  const props = type => tree.root.findByType(type).props;
  const list = () => props("tlist");
  const press = (key, role) => {
    const find = node => node.props.role === role ? [node] : (node.children ?? []).flatMap(find);
    const [action] = find(list().template);
    return act(() => list().onRowAction(key, action.on.press, { count: 1 }));
  };
  return {
    props,
    rows: () => list().items,
    update: next => act(() => tree.update(next)),
    select: key => press(key, "row"),
    toggle: key => press(key, "button"),
    button: id => tree.root.findAllByType(Button).find(node => node.props.testID === "taskManager-" + id).props,
    dialogs: () => tree.root.findAllByType(Dialog),
  };
}

const first = { id: "one", name: "Original", startedAt: 0, cpu: 0, memoryBytes: 0 };
const second = { id: "two", name: "Studio", startedAt: undefined, cpu: undefined, memoryBytes: undefined };
const studio = { app: { id: "studio", name: "Studio" }, cpu: 1.2, memoryBytes: 20_000_000, launches: [first, second] };
const other = { app: { id: "other", name: "Other" }, cpu: undefined, memoryBytes: 0 };
const screen = (activity, saved) => createElement(Fakes, {
  fakes: [fake(useTaskManager, () => ({ activity, isSample: false }))],
}, createElement(TaskManager, { saved, isAppWindow: true, testID: "taskManager" }));
const live = (rows, saved) => screen({ kind: "value", value: rows }, saved);

test("loading, unavailable and empty activity stay distinct even with no window database", async t => {
  const ui = await mount(t, screen({ kind: "unknown" }));
  assert.equal(ui.props(Window).isLoading, true);
  assert.equal(String(ui.props(Table).emptyText), "Reading app activity…");
  await ui.update(live([studio]));
  await ui.select("studio");
  await ui.update(screen({ kind: "noService" }));
  assert.equal(ui.props(Window).isLoading, false);
  assert.equal(String(ui.props(Table).emptyText), "App activity is unavailable");
  assert.deepEqual(ui.props(Table).selected, []);
  assert.equal(ui.props(SearchField).isDisabled, true);
  await ui.update(live([]));
  assert.equal(String(ui.props(Table).emptyText), "No running apps");
  assert.equal(ui.props(SearchField).isDisabled, false);
  await act(() => ui.props(SearchField).onChange("studio"));
  assert.equal(String(ui.props(Table).emptyText), "No matching apps");
  await ui.update(live([studio, other]));
  assert.deepEqual(ui.rows().map(row => row.key), ["studio"]);
  assert.deepEqual(ui.props(Table).selected, []);
});

test("live activity keeps group totals, separate launches, local times and missing readings", async t => {
  const ui = await mount(t, live([studio, other]));
  assert.deepEqual(ui.rows().map(row => [row.key, row.plate, row.isParent, row.c1, row.c2]), [
    ["studio", true, true, "120.0%", "20 MB"], ["other", true, false, "—", "0 MB"],
  ]);
  await ui.select("studio");
  assert.deepEqual(ui.props(Table).expanded, []);
  await ui.toggle("studio");
  assert.deepEqual(ui.props(Table).selected, ["studio"]);
  assert.deepEqual(ui.rows().slice(1, 3).map(row => [row.key, row.g0.name, row.c0, row.c1, row.c2]), [
    ["studio/one", "clock", "Original · 2:00 PM", "0.0%", "0 MB"],
    ["studio/two", "clock", "Studio · —", "—", "—"],
  ]);
  await ui.select("studio/one");
  await act(() => ui.props(Table).onSort({ column: "memory", direction: "ascending" }));
  assert.deepEqual(ui.rows().map(row => row.key), ["other", "studio", "studio/one", "studio/two"]);
  assert.deepEqual(ui.props(Table).selected, ["studio/one"]);
  for (const id of ["quit", "force"]) {
    assert.equal(ui.button(id).isDisabled, true);
    await act(() => ui.button(id).onPress());
  }
  assert.equal(ui.dialogs().length, 0);
  const { registry } = ui.props(CommandWindow);
  const commands = [];
  await act(() => {
    registry.setWindowActions({ close: () => commands.push("close"), quit: () => commands.push("quit") });
    for (const key of ["w", "q"]) {
      registry.key({ key, cmd: true, ctrl: registry.platform === "other", shift: false, alt: false });
    }
  });
  assert.deepEqual(commands, ["close", "quit"]);
  assert.deepEqual(ui.props(Table).selected, ["studio/one"]);
});

test("a replacement with identical readings cannot inherit either selection", async t => {
  const ui = await mount(t, live([studio]));
  await ui.toggle("studio");
  const replacement = { ...studio, launches: [{ ...first, id: "new" }, second] };
  for (const key of ["studio/one", "studio"]) {
    await ui.select(key);
    assert.deepEqual(ui.props(Table).selected, [key]);
    await ui.update(live([replacement]));
    assert.deepEqual(ui.props(Table).selected, []);
    await ui.update(live([studio]));
    assert.deepEqual(ui.props(Table).selected, []);
  }
  await ui.update(live([{ ...studio, launches: [first, { ...second, startedAt: Number.MAX_VALUE }] }]));
  assert.equal(ui.rows().at(-1).c0, "Studio · —");
});

test("a restored search, order and size apply on the first render, without restoring a selection", async t => {
  const view = { search: "original", sort: { column: "memory", direction: "ascending" }, size: { width: 550, height: 320 } };
  const ui = await mount(t, live([studio, other], { view, db: { run() {} } }));
  assert.deepEqual(ui.props(Window).initialSize, view.size);
  assert.equal(ui.props(SearchField).value, view.search);
  assert.deepEqual(ui.props(Table).sort, view.sort);
  assert.deepEqual(ui.rows().map(row => row.key), ["studio"]);
  assert.deepEqual(ui.props(Table).selected, []);
  await ui.select("studio");
  await act(() => ui.props(SearchField).onChange("other"));
  assert.deepEqual(ui.rows().map(row => row.key), ["other"]);
  assert.deepEqual(ui.props(Table).selected, []);
});

test("the canvas clears a collapsed child and quits only the selected sample processes", async t => {
  // Keep the canvas controller, replacing only its native icon decoding.
  const { fakes, children } = Running.render().props;
  const icons = fake(useAppIcons, () => ({ pictures: new Map() }));
  const ui = await mount(t, createElement(Fakes, { fakes: [...fakes, icons] }, children));
  const labels = () => ["quit", "force"].map(id => String(ui.button(id).children));
  assert.deepEqual(labels(), ["Quit", "Force Quit…"]);
  const { columns, rows } = ui.props(Table);
  assert.equal(columns[0].app(rows[0]).icon.file, "Videos");
  await ui.select("splice-room/s1");
  assert.equal(ui.button("quit").isDisabled, false);
  await ui.toggle("splice-room");
  assert.deepEqual(ui.props(Table).selected, []);
  assert.equal(ui.button("quit").isDisabled, true);
  await ui.toggle("splice-room");
  await ui.select("splice-room/s1");
  await act(() => ui.button("force").onPress());
  assert.match(String(ui.props(Dialog).description), /Splice Room.*8:12 AM/);
  assert.equal(String(ui.props(Dialog).confirmLabel), "Force Quit");
  await act(() => ui.props(Dialog).onCancel());
  assert.deepEqual(ui.props(Table).selected, ["splice-room/s1"]);
  await act(() => ui.button("quit").onPress());
  assert.equal(native.focusFirst.mock.callCount(), 1);
  assert.deepEqual(ui.props(Table).selected, []);
  assert.equal(ui.rows().find(row => row.key === "splice-room").c2, "280 MB");
  await ui.select("browser");
  assert.deepEqual(labels(), ["Quit", "Force Quit…"]);
  await act(() => ui.button("force").onPress());
  assert.match(String(ui.props(Dialog).description), /3 processes.*Horizon/);
  assert.equal(ui.props(Dialog).isDestructive, true);
  await act(() => ui.props(Dialog).onConfirm());
  assert.equal(ui.rows().some(row => row.key === "browser"), false);
  assert.equal(native.focusFirst.mock.callCount(), 2);
});
