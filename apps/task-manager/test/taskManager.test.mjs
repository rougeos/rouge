// Exercise the screen and Kit's actual table over generated launches. No window host or service.
import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { after, test } from "node:test";
import { pathToFileURL } from "node:url";
import { messageId } from "../../../kit/packages/intl/src/transform.mjs";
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
      export { apps } from "@rouge-kit/system";
      export { fake, Fakes, native, Window } from "@rouge-kit/react";
      export { CommandWindow } from "@rouge-kit/commands";
      export { setLanguage } from "@rouge-kit/intl";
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
const { apps, Button, CommandWindow, Dialog, fake, Fakes, native, Running, SearchField, setLanguage, Table, TaskManager, useAppIcons, useTaskManager, Window } =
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
    activity: () => tree.root.findByType(Table).parent.props,
    rows: () => list().items,
    update: next => act(() => tree.update(next)),
    select: key => press(key, "row"),
    toggle: key => press(key, "button"),
    button: id => tree.root.findAllByType(Button).find(node => node.props.testID === "taskManager-" + id).props,
    dialogs: () => tree.root.findAllByType(Dialog),
    status: () => tree.root.findAll(node => node.props.testID === "taskManager-status" && node.type === "text")
      .map(node => node.children.join("")).join(""),
  };
}

const first = { id: "one", starts: ["one"], name: "Original", startedAt: 0, cpu: 0, memoryBytes: 0 };
const second = { id: "two", starts: ["two"], name: "Studio", startedAt: undefined, cpu: undefined, memoryBytes: undefined };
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
  await ui.select("other");
  for (const id of ["quit", "force"]) {
    assert.equal(ui.button(id).isDisabled, true);
    await act(() => ui.button(id).onPress());
  }
  assert.equal(ui.dialogs().length, 0);
});

test("groups and copies sort by the displayed tenths, with missing readings last", async t => {
  const idle = { ...other, cpu: 0, memoryBytes: 20_000_000 };
  const busy = { cpu: 0.0004, memoryBytes: 20_049_999 };
  const group = {
    ...studio, ...busy,
    launches: [{ ...first, memoryBytes: idle.memoryBytes }, { ...second, ...busy }],
  };
  const missing = { app: { id: "away", name: "Away" } };
  const ui = await mount(t, live([group, missing, idle]));
  await ui.toggle("studio");
  const keys = () => ui.rows().map(row => row.key);
  const tied = ["other", "studio", "studio/one", "studio/two", "away"];
  assert.deepEqual(keys(), tied);
  assert.deepEqual(ui.rows().slice(0, 4).map(row => row.c1), Array(4).fill("0.0%"));
  await act(() => ui.props(Table).onSort({ column: "memory", direction: "descending" }));
  assert.deepEqual(keys(), tied);
  await ui.update(live([{ ...group, memoryBytes: 20_050_000 }, missing, idle]));
  assert.deepEqual(keys(), ["studio", "studio/one", "studio/two", "other", "away"]);
  await act(() => ui.props(Table).onSort({ column: "cpu", direction: "ascending" }));
  await ui.update(live([{ ...group, cpu: 0 }, missing, { ...idle, ...busy }]));
  assert.deepEqual(keys(), tied);
  // Intl rounds 0.5005 to 50.1%, though multiplying it by 1,000 gives just under 500.5.
  await ui.update(live([{ ...studio, cpu: 0.5004 }, { ...idle, cpu: 0.5005 }]));
  assert.deepEqual(ui.rows().filter(row => row.plate).map(row => row.c1), ["50.0%", "50.1%"]);
});

test("pointer motion briefly holds the order while readings, exits and launches stay live", async t => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const ui = await mount(t, live([studio, { ...other, cpu: 0 }]));
  const move = x => act(() => ui.activity().onPointerMove({ x, y: 60 }));
  const tick = ms => act(() => { t.mock.timers.tick(ms); });
  const keys = () => ui.rows().map(row => row.key);
  await move(40);
  await tick(300);
  const high = { ...other, cpu: 3 };
  await ui.update(live([high, studio]));
  assert.deepEqual(ui.rows().map(row => row.c1), ["120.0%", "300.0%"]);
  await move(50);
  await tick(300);
  assert.deepEqual(keys(), ["studio", "other"]);
  await ui.update(live([high, { ...studio, cpu: undefined }]));
  assert.deepEqual(ui.rows().map(row => row.c1), ["—", "300.0%"]);
  await tick(500);
  assert.deepEqual(keys(), ["other", "studio"]);
  await move(60);
  await ui.update(live([studio, { ...other, cpu: 0 }]));
  assert.deepEqual(keys(), ["other", "studio"]);
  await act(() => ui.activity().onHoverChange(false));
  assert.deepEqual(keys(), ["studio", "other"]);
  await move(70);
  await ui.update(live([high, studio]));
  await act(() => ui.props(Table).onSort({ column: "name", direction: "ascending" }));
  assert.deepEqual(keys(), ["other", "studio"]);
  await act(() => ui.props(Table).onSort({ column: "cpu", direction: "descending" }));
  await ui.select("studio");
  await move(80);
  await ui.update(live([{ ...studio, launches: [second] }]));
  assert.deepEqual(keys(), ["studio"]);
  assert.deepEqual(ui.props(Table).selected, []);
});

test("a replacement with identical readings cannot inherit either selection", async t => {
  const ui = await mount(t, live([studio]));
  await ui.toggle("studio");
  const replacement = { ...studio, launches: [{ ...first, id: "new", starts: ["new"] }, second] };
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
  assert.equal(ui.props(Dialog).loss, "chosen");
  await act(() => ui.props(Dialog).onConfirm());
  assert.equal(ui.rows().some(row => row.key === "browser"), false);
  assert.equal(native.focusFirst.mock.callCount(), 2);
});

// The real window, table and controllers. All reads and both writers are
// replaced before mounting, so a test can never reach the desktop.
const one = { id: "studio", name: "Studio", start: "one", starts: ["one", "sandbox"], startedAt: 0 };
const two = { ...one, start: "two", starts: ["two"], startedAt: 1_000_000 };

async function withActions(t, ...copies) {
  const sources = {};
  for (const key of ["running", "names", "copies"]) {
    const { family, name } = apps[key];
    t.mock.property(apps, key, {
      family, name,
      observe(read, none) {
        sources[key] = { read, none };
        return () => { delete sources[key]; };
      },
    });
  }
  const quit = t.mock.fn(async group => group.map(() => "asked"));
  const forceQuit = t.mock.fn(async () => ({ kind: "done" }));
  const ui = await mount(t, createElement(TaskManager, {
    isAppWindow: true, actions: { quit, forceQuit }, testID: "taskManager",
  }));
  const names = staysWithoutWindow => sources.names.read({
    apps: new Map([["studio", { isSystem: true, isUnlisted: false, staysWithoutWindow }]]),
    names: new Map([["studio", "Studio"]]), icons: new Map(), isWhole: true,
  });
  await act(() => {
    names(false);
    sources.running.read([{ id: "studio", cpu: 1.2, memory: 20_000_000 }]);
    sources.copies.read({ copies });
  });
  return {
    ...ui, quit, forceQuit,
    setStaysWithoutWindow: value => act(() => names(value)),
    publish: (...copies) => sources.copies.read({ copies }),
    refresh: (...copies) => act(() => sources.copies.read({ copies })),
    disconnect: () => act(sources.copies.none),
    forced: () => forceQuit.mock.calls.map(call => call.arguments[0]),
    press: id => act(() => ui.button(id).onPress()),
    enabled: () => ["quit", "force"].map(id => !ui.button(id).isDisabled),
  };
}

test("Quit asks once for the selected copy, leaves unsaved work to it and never escalates", async t => {
  const ui = await withActions(t, one, two);
  assert.deepEqual(ui.enabled(), [false, false]);
  await ui.toggle("studio");
  await ui.select("studio/one");
  assert.deepEqual(ui.enabled(), [true, true]);
  const pending = Promise.withResolvers();
  ui.quit.mock.mockImplementationOnce(() => pending.promise);
  const press = ui.button("quit").onPress;
  await act(() => { press(); press(); });
  assert.equal(ui.quit.mock.callCount(), 1);
  assert.deepEqual(ui.quit.mock.calls[0].arguments[0], [{ starts: ["one", "sandbox"] }]);
  assert.deepEqual(ui.enabled(), [false, false]);
  assert.match(ui.status(), /Asking.*Studio/);
  await act(() => pending.resolve(["noWindow"]));
  // A visible X11 window can belong to the display server's launch.
  assert.match(ui.status(), /Couldn’t ask.*Studio.*to quit/);
  assert.doesNotMatch(ui.status(), /no open window|Force Quit/);
  assert.deepEqual(ui.props(Table).selected, ["studio/one"]);
  assert.deepEqual(ui.enabled(), [true, true]);
  assert.equal(ui.dialogs().length, 0);
  assert.deepEqual(ui.forced(), []);
  await ui.press("quit");
  assert.match(ui.status(), /Asked.*Studio/);
  assert.equal(ui.rows().length, 3);
  await ui.refresh(two);
  assert.equal(ui.status(), "");
  assert.deepEqual(ui.props(Table).selected, []);
  assert.deepEqual(ui.forced(), []);
});

test("Quit explains why an app that closes its windows stays listed and can still be stopped", async t => {
  const ui = await withActions(t, { ...one, isInstalled: true });
  await ui.setStaysWithoutWindow(true);
  await ui.select("studio");
  await ui.press("quit");
  assert.match(ui.status(), /Asked.*Studio.*close.*windows.*background/);
  const [[copy], kept] = ui.quit.mock.calls[0].arguments;
  await act(() => kept(copy, "answering"));
  assert.match(ui.status(), /background/);
  await act(() => kept(copy, "notAnswering"));
  assert.match(ui.status(), /Studio.*not responding.*Force Quit/);
  ui.quit.mock.mockImplementationOnce(async () => ["noWindow"]);
  await ui.press("quit");
  assert.match(ui.status(), /Studio.*no windows to close/);
  assert.deepEqual(ui.enabled(), [true, true]);
  assert.deepEqual(ui.forced(), []);
  await ui.refresh();
  assert.equal(ui.status(), "");
});

test("a later installation cannot change what Quit asked the selected copy to do", async t => {
  const ui = await withActions(t, { ...one, isInstalled: true });
  await ui.setStaysWithoutWindow(true);
  await ui.select("studio");
  const pending = Promise.withResolvers();
  ui.quit.mock.mockImplementationOnce(() => pending.promise);
  await ui.press("quit");
  await ui.setStaysWithoutWindow(false);
  await act(() => pending.resolve(["asked"]));
  assert.match(ui.status(), /Studio.*close.*windows.*background/);
  await ui.refresh({ ...two, isInstalled: true });
  assert.equal(ui.status(), "");
});

test("Quit only uses the installed app’s declaration for copies of that installation", async t => {
  const ui = await withActions(t, { ...one, isInstalled: false }, { ...two, isInstalled: true });
  await ui.setStaysWithoutWindow(true);
  await ui.select("studio");
  await ui.press("quit");
  assert.match(ui.status(), /Asked.*Studio.*to quit/);
  await ui.toggle("studio");
  await ui.select("studio/one");
  await ui.press("quit");
  assert.match(ui.status(), /Asked.*Studio.*to quit/);
  ui.quit.mock.mockImplementationOnce(async () => ["noWindow"]);
  await ui.press("quit");
  assert.match(ui.status(), /Couldn’t ask.*Studio.*to quit/);
  await ui.select("studio/two");
  await ui.press("quit");
  assert.match(ui.status(), /Studio.*close.*windows.*background/);
});

test("a partial Quit stays distinct even when the app normally stays in the background", async t => {
  const ui = await withActions(t, { ...one, isInstalled: true }, { ...two, isInstalled: true });
  await ui.setStaysWithoutWindow(true);
  await ui.select("studio");
  ui.quit.mock.mockImplementationOnce(async () => ["asked", "noWindow"]);
  await ui.press("quit");
  assert.match(ui.status(), /Some processes.*Studio/);
});

test("a hang reported before Quit returns offers Force Quit until the copy recovers", async t => {
  const ui = await withActions(t, one);
  await ui.select("studio");
  const pending = Promise.withResolvers();
  ui.quit.mock.mockImplementationOnce(() => pending.promise);
  await ui.press("quit");
  const [[copy], kept] = ui.quit.mock.calls[0].arguments;
  await act(() => kept(copy, "notAnswering"));
  await act(() => pending.resolve(["asked"]));
  assert.match(ui.status(), /Studio.*not responding.*Force Quit/);
  assert.doesNotMatch(ui.status(), /may .*sav/);
  assert.deepEqual(ui.enabled(), [true, true]);
  assert.equal(ui.dialogs().length, 0);
  assert.deepEqual(ui.forced(), []);
  await act(() => kept(copy, "answering"));
  assert.match(ui.status(), /Studio.*still open.*saving/);
  assert.doesNotMatch(ui.status(), /not responding|Force Quit/);
});

test("a group keeps each copy’s last reply and drops the warning when the hung copy exits", async t => {
  const ui = await withActions(t, one, two);
  await ui.select("studio");
  await ui.press("quit");
  const [[a, b], kept] = ui.quit.mock.calls[0].arguments;
  await act(() => kept(a, "notAnswering"));
  await act(() => kept(b, "answering"));
  assert.match(ui.status(), /not responding.*Force Quit.*all selected processes/);
  assert.doesNotMatch(ui.status(), /may .*sav/);
  await ui.refresh({ ...one, starts: ["sandbox"] }, two);
  assert.match(ui.status(), /not responding/);
  await ui.refresh(two);
  assert.match(ui.status(), /Studio.*still open.*saving/);
  assert.doesNotMatch(ui.status(), /not responding|Force Quit/);
  await ui.refresh();
  assert.equal(ui.status(), "");
  assert.deepEqual(ui.forced(), []);
});

test("group Quit keeps the last original copy selected before the desktop replies", async t => {
  const ui = await withActions(t, one, two);
  await ui.select("studio");
  const pending = Promise.withResolvers();
  ui.quit.mock.mockImplementationOnce(() => pending.promise);
  await ui.press("quit");
  const [[copy], kept] = ui.quit.mock.calls[0].arguments;
  await ui.refresh(one);
  assert.deepEqual(ui.props(Table).selected, ["studio"]);
  assert.deepEqual(ui.enabled(), [false, false]);
  await act(() => pending.resolve(["asked", "asked"]));
  await act(() => kept(copy, "notAnswering"));
  assert.match(ui.status(), /not responding.*Force Quit/);
  assert.deepEqual(ui.enabled(), [true, true]);
  assert.deepEqual(ui.forced(), []);
  await ui.press("force");
  const warning = ui.props(Dialog);
  assert.match(String(warning.description), /Studio.*Unsaved work/);
  assert.doesNotMatch(String(warning.description), /2 processes/);
  await act(warning.onConfirm);
  assert.deepEqual(ui.forced(), ["one", "sandbox"]);
});

test("group Quit tracks departures in stages without picking up a returning launch", async t => {
  const three = { ...two, start: "three", starts: ["three"] };
  const ui = await withActions(t, one, two, three);
  await ui.select("studio");
  await ui.press("quit");
  await ui.refresh(three, two);
  assert.deepEqual(ui.props(Table).selected, ["studio"]);
  await ui.refresh(two);
  assert.deepEqual(ui.enabled(), [true, true]);
  assert.equal(String(ui.button("force").label), "Force Quit Studio…");
  await ui.refresh(one, two);
  assert.deepEqual(ui.props(Table).selected, []);
  assert.deepEqual(ui.forced(), []);
});

test("group Quit never selects a replacement or a launch with new or uncertain units", async t => {
  const ui = await withActions(t, one, two);
  for (const next of [{ ...two, start: "new", starts: ["new"] }, { ...two, starts: ["two", "extra"] },
    { ...two, isLaunchUnsure: true }]) {
    await ui.select("studio");
    await ui.press("quit");
    await ui.refresh(next);
    assert.deepEqual(ui.props(Table).selected, []);
    await ui.refresh(two);
    assert.deepEqual(ui.enabled(), [false, false]);
    await ui.refresh(one, two);
  }
  assert.deepEqual(ui.forced(), []);
});

// T3067. An app picked while it starts: the desktop learns of its launch, then of its sandbox's unit.
const young = { ...one, starts: ["one"] };

test("an app picked before its launches are known takes them over when they arrive", async t => {
  const ui = await withActions(t);
  await ui.select("studio");
  assert.deepEqual(ui.enabled(), [false, false]);
  await ui.refresh(young);
  assert.deepEqual(ui.props(Table).selected, ["studio"]);
  assert.deepEqual(ui.enabled(), [true, true]);
  await ui.refresh(one);
  assert.deepEqual(ui.props(Table).selected, ["studio"]);
  assert.equal(ui.status(), "");
  await ui.press("force");
  await act(ui.props(Dialog).onConfirm);
  assert.deepEqual(ui.forced(), ["one", "sandbox"]);
});

test("a picked launch stays picked as its units grow, and both actions take the newest", async t => {
  const ui = await withActions(t, young, two);
  for (const key of ["studio", "studio/one"]) {
    await ui.toggle("studio");
    await ui.select(key);
    await ui.refresh(one, two);
    assert.deepEqual(ui.props(Table).selected, [key]);
    assert.equal(ui.status(), "");
    await ui.press("quit");
    assert.deepEqual(ui.quit.mock.calls.at(-1).arguments[0][0], { starts: ["one", "sandbox"] });
    await ui.refresh(young, two);
    await ui.toggle("studio");
  }
});

test("units that grow while Force Quit asks close the question", async t => {
  const ui = await withActions(t, young);
  await ui.select("studio");
  await ui.press("force");
  const warning = ui.props(Dialog);
  await ui.refresh(one);
  assert.equal(ui.dialogs().length, 0);
  assert.deepEqual(ui.props(Table).selected, []);
  assert.match(ui.status(), /processes changed/);
  await act(warning.onConfirm);
  assert.deepEqual(ui.forced(), []);
});

test("launches that arrive for a pick are refused unless they surely began before it", async t => {
  const ui = await withActions(t);
  for (const next of [{ ...young, startedAt: Date.now() + 60_000 }, { ...young, startedAt: undefined }]) {
    await ui.refresh();
    await ui.select("studio");
    await ui.refresh(next);
    assert.deepEqual(ui.props(Table).selected, []);
    assert.deepEqual(ui.enabled(), [false, false]);
    assert.match(ui.status(), /processes changed/);
  }
  assert.deepEqual(ui.forced(), []);
});

test("a run that ended, a copy that came or went and a lost unit let the pick go and say so", async t => {
  const ui = await withActions(t, one);
  for (const [before, after] of [
    [[one], [{ ...one, start: "new", starts: ["new"] }]],
    [[one], [one, two]],
    [[one, two], [one]],
    [[one], [young]],
    [[young], [{ ...one, starts: ["sandbox"] }]],
    [[young], [{ ...one, isLaunchUnsure: true }]],
  ]) {
    await ui.refresh(...before);
    await ui.select("studio");
    await ui.refresh(...after);
    assert.deepEqual(ui.props(Table).selected, []);
    assert.deepEqual(ui.enabled(), [false, false]);
    assert.match(ui.status(), /processes changed/);
  }
  await ui.refresh(one, two);
  await ui.toggle("studio");
  await ui.select("studio/one");
  await ui.refresh(two);
  assert.match(ui.status(), /processes changed/);
});

test("a pick that ends by the person's own Force Quit is not called changed", async t => {
  const ui = await withActions(t, one, two);
  await ui.select("studio");
  await ui.press("force");
  await act(ui.props(Dialog).onConfirm);
  await ui.refresh(two);
  assert.deepEqual(ui.props(Table).selected, []);
  assert.equal(ui.status(), "");
});

test("only the original group selection can follow a Quit request", async t => {
  const ui = await withActions(t, one, two);
  await ui.select("studio");
  await ui.refresh(two);
  assert.deepEqual(ui.props(Table).selected, []);
  for (const keys of [[], ["studio"]]) {
    await ui.refresh(one, two);
    await ui.select("studio");
    const pending = Promise.withResolvers();
    ui.quit.mock.mockImplementationOnce(() => pending.promise);
    await ui.press("quit");
    await act(() => ui.props(Table).onSelectionChange(keys));
    await ui.refresh(two);
    await act(() => pending.resolve(["asked", "asked"]));
    assert.deepEqual(ui.props(Table).selected, []);
    assert.deepEqual(ui.enabled(), [false, false]);
  }
});

test("a group shrinking after Quit invalidates an open Force Quit confirmation", async t => {
  const ui = await withActions(t, one, two);
  await ui.select("studio");
  await ui.press("quit");
  await ui.press("force");
  const warning = ui.props(Dialog);
  await ui.refresh(two);
  assert.equal(ui.dialogs().length, 0);
  await act(warning.onConfirm);
  assert.deepEqual(ui.forced(), []);
  assert.match(ui.status(), /processes changed/);
});

test("two surviving scopes of a single launch keep separate replies", async t => {
  const a = { ...one, starts: ["first"] };
  const b = { ...one, starts: ["second"] };
  const ui = await withActions(t, a, b);
  await ui.select("studio");
  await ui.press("quit");
  const [[first, second], kept] = ui.quit.mock.calls[0].arguments;
  await act(() => kept(first, "notAnswering"));
  await act(() => kept(second, "unknown"));
  assert.match(ui.status(), /not responding/);
  await ui.refresh(b);
  assert.match(ui.status(), /Studio.*still open/);
  assert.doesNotMatch(ui.status(), /not responding|saving|Force Quit/);
});

test("a window that stays open after Quit cannot change the status of a later request", async t => {
  const ui = await withActions(t, one);
  await ui.select("studio");
  await ui.press("quit");
  const [copies, kept] = ui.quit.mock.calls[0].arguments;
  await act(() => kept(copies[0], "answering"));
  assert.match(ui.status(), /Studio.*still open.*saving/);
  assert.deepEqual(ui.enabled(), [true, true]);
  await ui.press("quit");
  await act(() => kept(copies[0], "notAnswering"));
  assert.match(ui.status(), /Asked.*Studio/);
  const [next, stillOpen] = ui.quit.mock.calls[1].arguments;
  await act(() => stillOpen(next[0], "unknown"));
  assert.match(ui.status(), /Studio.*still open/);
  assert.doesNotMatch(ui.status(), /may .*sav|not responding|Force Quit/);
  await ui.refresh(two);
  await act(() => stillOpen(next[0], "notAnswering"));
  assert.equal(ui.status(), "");
  assert.deepEqual(ui.forced(), []);
});

test("Force Quit requires a current warning and includes only the chosen copy’s live units", async t => {
  const survivor = { ...one, starts: ["sandbox"] };
  const ui = await withActions(t, survivor, two);
  await ui.toggle("studio");
  await ui.select("studio/one");
  await ui.press("force");
  assert.deepEqual(ui.forced(), []);
  const firstWarning = ui.props(Dialog);
  assert.equal(firstWarning.loss, "chosen");
  assert.match(String(firstWarning.description), /Studio.*2:00 PM.*Unsaved work/);
  await act(firstWarning.onCancel);
  assert.deepEqual(ui.props(Table).selected, ["studio/one"]);
  await ui.press("force");
  await act(firstWarning.onConfirm);
  assert.deepEqual(ui.forced(), []);
  const confirm = ui.props(Dialog).onConfirm;
  await act(() => { confirm(); confirm(); });
  assert.deepEqual(ui.forced(), ["sandbox"]);
  assert.equal(ui.quit.mock.callCount(), 0);
  assert.equal(ui.dialogs().length, 0);
  await ui.refresh(two);
  assert.deepEqual(ui.props(Table).selected, []);
  assert.deepEqual(ui.enabled(), [false, false]);
});

test("a group action excludes replacements, new units and choices lost with the feed", async t => {
  const ui = await withActions(t, one, two);
  for (const next of [{ ...one, start: "new", starts: ["new"] }, { ...one, starts: ["one", "other"] }]) {
    await ui.select("studio");
    await ui.press("force");
    const warning = ui.props(Dialog);
    assert.match(String(warning.description), /2 processes.*Studio/);
    await ui.refresh(next, two);
    assert.equal(ui.dialogs().length, 0);
    assert.deepEqual(ui.props(Table).selected, []);
    assert.match(ui.status(), /processes changed/);
    await act(warning.onConfirm);
    assert.deepEqual(ui.forced(), []);
    await ui.refresh(one, two);
  }
  await ui.select("studio");
  await ui.press("force");
  const warning = ui.props(Dialog);
  await ui.disconnect();
  await act(warning.onConfirm);
  assert.deepEqual(ui.forced(), []);
  assert.deepEqual(ui.enabled(), [false, false]);
  await ui.select("studio");
  assert.deepEqual(ui.enabled(), [false, false]);
});

test("a group with uncertain helpers has no count or children but can quit all its original units", async t => {
  const helper = { ...two, isLaunchUnsure: true };
  const ui = await withActions(t, one, helper);
  assert.equal(ui.rows()[0].isParent, false);
  assert.doesNotMatch(ui.rows()[0].c0, /process/);
  await ui.select("studio");
  assert.deepEqual(ui.enabled(), [true, true]);
  ui.quit.mock.mockImplementationOnce(async () => ["asked", "noWindow"]);
  await ui.press("quit");
  assert.deepEqual(ui.quit.mock.calls[0].arguments[0], [{ starts: ["one", "sandbox"] }, { starts: ["two"] }]);
  assert.match(ui.status(), /Some processes.*Studio/);
  assert.deepEqual(ui.forced(), []);
  await ui.press("force");
  assert.match(String(ui.props(Dialog).description), /Studio.*Unsaved work in this app/);
  await ui.refresh(helper, { ...one, starts: ["sandbox", "one"] });
  await act(ui.props(Dialog).onConfirm);
  assert.deepEqual(ui.forced(), ["one", "sandbox", "two"]);
});

test("an update between the warning and its press can invalidate the choice before React redraws", async t => {
  const ui = await withActions(t, one, two);
  await ui.select("studio");
  await ui.press("force");
  const confirm = ui.props(Dialog).onConfirm;
  await act(() => {
    ui.publish(one, two, { ...two, start: "helper", starts: ["helper"], isLaunchUnsure: true });
    confirm();
  });
  assert.deepEqual(ui.forced(), []);
  assert.deepEqual(ui.props(Table).selected, []);
  assert.match(ui.status(), /processes changed/);
});

test("refused or uncertain requests show a reason and never trigger a retry", async t => {
  const ui = await withActions(t, one);
  await ui.select("studio");
  for (const [result, reason] of [["refused", /refused/], ["refused", /refused/], ["gone", /no longer running/]]) {
    ui.quit.mock.mockImplementationOnce(async () => [result]);
    await ui.press("quit");
    assert.match(ui.status(), reason);
    assert.deepEqual(ui.forced(), []);
  }
  const pending = Promise.withResolvers();
  ui.forceQuit.mock.mockImplementation(async start => {
    if (start === "one") {
      throw new Error("unconfirmed");
    }
    return pending.promise;
  });
  await ui.press("force");
  await act(ui.props(Dialog).onConfirm);
  assert.match(ui.status(), /Stopping.*Studio/);
  assert.deepEqual(ui.enabled(), [false, false]);
  await act(() => pending.resolve({ kind: "done" }));
  assert.match(ui.status(), /didn’t confirm/);
  assert.deepEqual(ui.enabled(), [true, true]);
  assert.deepEqual(ui.forced(), ["one", "sandbox"]);
  assert.equal(ui.quit.mock.callCount(), 3);
});

test("a partial Force Quit never removes a running row or retries another unit", async t => {
  const ui = await withActions(t, one, two);
  await ui.select("studio");
  ui.forceQuit.mock.mockImplementation(async start => start === "two"
    ? { kind: "refused", detail: "not stopped" } : { kind: "done" });
  await ui.press("force");
  await act(ui.props(Dialog).onConfirm);
  assert.match(ui.status(), /Some processes.*Studio/);
  assert.deepEqual(ui.forced(), ["one", "sandbox", "two"]);
  assert.equal(ui.rows().length, 1);
  assert.deepEqual(ui.enabled(), [true, true]);
  await ui.refresh(two);
  assert.deepEqual(ui.enabled(), [false, false]);
  await ui.select("studio");
  assert.equal(ui.status(), "");
  ui.forceQuit.mock.mockImplementation(async () => ({ kind: "unavailable" }));
  await ui.press("force");
  await act(ui.props(Dialog).onConfirm);
  assert.match(ui.status(), /Couldn’t send.*Studio/);
  assert.deepEqual(ui.forced(), ["one", "sandbox", "two", "two"]);
  assert.equal(ui.quit.mock.callCount(), 0);
});

test("Find gives the search field the keyboard with its words selected, and is off behind a dialog", async t => {
  const asked = [];
  // Whether the field's words are selected is what typing goes by.
  let isSelected = false;
  t.mock.method(native, "publishCommands", () => {});
  t.mock.method(native, "focusFirst", async () => true);
  t.mock.method(native, "focus", node => asked.push(["focus", node.testID]));
  t.mock.method(native, "edit", (node, edit) => { isSelected = edit === "selectAll"; asked.push([edit, node.testID]); });
  let tree;
  t.after(async () => { await act(() => tree?.unmount()); });
  const withQuit = activity => createElement(Fakes, {
    fakes: [fake(useTaskManager, () => ({ activity, isSample: false, onQuit: () => {}, clearRequest: () => {} }))],
  }, createElement(TaskManager, { isAppWindow: true, testID: "taskManager" }));
  await act(() => {
    tree = create(withQuit({ kind: "value", value: [studio, other] }), {
      createNodeMock: element => element.type === "input" ? { testID: element.props.testID } : null,
    });
  });
  const { registry } = tree.root.findByType(CommandWindow).props;
  const key = async () => {
    let took;
    await act(() => { took = registry.key({ key: "f", shift: false, cmd: true, ctrl: registry.platform !== "mac", alt: false, repeat: false }); });
    return took;
  };
  const search = () => tree.root.find(node => node.type === "input" && node.props.testID === "taskManager-search").props;
  const type = text => act(() => {
    search().onChangeText(isSelected ? text : search().value + text);
    isSelected = false;
  });

  assert.deepEqual(registry.resolveMenuBar().map(menu => String(menu.title)), ["Task Manager", "File", "Edit"]);
  await type("stu");
  // From the table, and from the search field itself.
  for (const [isInField, words] of [[false, "oth"], [true, "orig"]]) {
    await act(() => registry.setField(isInField ? { can: ["selectAll"], edit: () => {} } : undefined));
    asked.length = 0;
    assert.equal(await key(), true);
    assert.deepEqual(asked, [["focus", "taskManager-search"], ["selectAll", "taskManager-search"]]);
    await type(words);
    assert.equal(search().value, words);
  }

  await act(() => registry.setField(undefined));
  await type("");
  const table = tree.root.findByType("tlist").props;
  const find = node => node.props.role === "row" ? [node] : (node.children ?? []).flatMap(find);
  await act(() => table.onRowAction("studio", find(table.template)[0].on.press, { count: 1 }));
  await act(() => tree.root.findAllByType(Button).find(node => node.props.testID === "taskManager-force").props.onPress());
  assert.equal(tree.root.findAllByType(Dialog).length, 1);
  asked.length = 0;
  assert.equal(await key(), false);
  assert.deepEqual(asked, []);
  await act(() => tree.root.findByType(Dialog).props.onCancel());
  assert.equal(await key(), true);

  await act(() => tree.update(withQuit({ kind: "unknown" })));
  assert.equal(await key(), false);
});

test("search finds a name whose accents are apart by typing it, and the other way round, in the language of now", async t => {
  const named = (id, name) => ({ app: { id, name }, cpu: 0, memoryBytes: 0, launches: [] });
  const ui = await mount(t, live([
    named("apart", "Caf\u00e9".normalize("NFD")), named("composed", "R\u00e9sum\u00e9"), named("dotless", "KIRIK"),
  ]));
  const find = async words => {
    await act(() => ui.props(SearchField).onChange(words));
    // A table with no rows draws its words and no list.
    return ui.props(Table).rows.map(row => row.key);
  };
  assert.deepEqual(await find("caf\u00e9"), ["apart"]);
  assert.deepEqual(await find("r\u00e9sum\u00e9".normalize("NFD")), ["composed"]);

  // Turkish lowers I to a dotless i: the rows follow a change of language while the app runs.
  assert.deepEqual(await find("k\u0131r\u0131k"), []);
  const catalogs = join(folder, "catalogs");
  await mkdir(catalogs);
  await writeFile(join(catalogs, "tr.json"), JSON.stringify({ language: "tr", isDeclared: true, messages: {} }));
  assert.equal(setLanguage("tr", catalogs), "tr");
  t.after(() => setLanguage("en"));
  assert.deepEqual(await find("k\u0131r\u0131k "), ["dotless"]);
});

test("rows, figures and the order of names follow a change of language while the window is open", async t => {
  const named = (id, name, launches = []) => ({ app: { id, name }, cpu: 1.2, memoryBytes: 20_000_000, launches });
  const two = [{ ...second, id: "a" }, { ...second, id: "b", starts: ["b"] }];
  const activity = { kind: "value", value: [named("zebra", "Zebra"), named("oil", "\u00d6l", two)] };
  const saved = { view: { search: "", sort: { column: "name", direction: "ascending" }, size: undefined } };
  const ui = await mount(t, screen(activity, saved));
  await ui.toggle("oil");
  const shown = () => ui.rows().map(row => [row.c0.replace(/[\u2068\u2069]/g, ""), row.c1]);
  assert.deepEqual(shown().map(row => row[0]), ["\u00d6l \u00b7 2 processes", "Studio \u00b7 \u2014", "Studio \u00b7 \u2014", "Zebra"]);
  assert.equal(shown()[0][1], "120.0%");

  // Swedish sorts \u00d6 after Z; a made-up translation stands for the words a row holds.
  const catalogs = join(folder, "rows-catalogs");
  await mkdir(catalogs);
  await writeFile(join(catalogs, "sv.json"), JSON.stringify({ language: "sv", isDeclared: true, messages: { [messageId("\u2014")]: "ok\u00e4nt" } }));
  assert.equal(setLanguage("sv", catalogs), "sv");
  t.after(() => setLanguage("en"));
  // The same readings, drawn again as the renderer does after a change.
  await ui.update(screen(activity, saved));
  assert.deepEqual(shown().map(row => row[0]).map(name => name.replace(/ \u00b7 2 .*/, "")),
    ["Zebra", "\u00d6l", "Studio \u00b7 ok\u00e4nt", "Studio \u00b7 ok\u00e4nt"]);
  assert.equal(shown()[1][1].replace(/\s/g, ""), "120,0%");
});
