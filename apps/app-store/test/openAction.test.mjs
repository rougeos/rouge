// Which action an app's page and its row in Library offer in which state (T3034, T2982).
import assert from "node:assert/strict";
import { test } from "node:test";
import { styleCompilerEsbuild } from "@rouge-kit/style/plugins";
import { createElement } from "react";
import { act, create } from "react-test-renderer";
import { bundleControllers } from "./bundleControllers.mjs";

const { controllers } = await bundleControllers("open-action", `
  export { Product } from "./src/product.tsx";
  export { LibraryTile } from "./src/libraryTile.tsx";
  export { useOpenApp } from "./src/useOpenApp.ts";
  export { Button } from "@rouge-kit/components";
  export { fake, Fakes } from "@rouge-kit/react";
`, [styleCompilerEsbuild()]);
const { Product, LibraryTile, useOpenApp, Button, fake, Fakes } = controllers;
globalThis.IS_REACT_ACT_ENVIRONMENT = true;

const app = { id: "org.example.Editor", name: "Editor", category: 3, summary: "" };

async function buttons(t, element, availability) {
  const opening = fake(useOpenApp, () => ({ availability, status: "idle", open: () => {} }));
  let screen;
  await act(() => { screen = create(createElement(Fakes, { fakes: [opening] }, element)); });
  t.after(() => act(() => screen.unmount()));
  return screen.root.findAllByType(Button)
    .map(button => String(button.props.children))
    .filter(label => ["Install", "Open", "Update", "Remove…", "Cancel"].includes(label));
}

const page = (extra) => createElement(Product, {
  app, isCompact: false, isSample: true, isGroupUpdate: false, screenshots: [],
  onChooseSource() {}, onPublisher() {}, onEnlarge() {}, onChange() {}, ...extra,
});

test("an app's page offers Open only for an installed app that has a window and is not being changed", async t => {
  const cases = [
    [{}, "open", ["Install"]],
    [{ state: "installed" }, "open", ["Open", "Remove…"]],
    [{ state: "ready" }, "open", ["Open", "Remove…"]],
    [{ state: "new" }, "open", ["Update", "Open", "Remove…"]],
    [{ state: "new", stage: "downloading" }, "open", ["Cancel"]],
    [{ stage: "installing" }, "open", []],
    [{ state: "installed" }, "noWindow", ["Remove…"]],
    [{ state: "installed" }, "unknown", ["Remove…"]],
    [{ state: "blocked" }, "open", []],
  ];
  for (const [props, availability, expected] of cases) {
    assert.deepEqual(await buttons(t, page(props), availability), expected, JSON.stringify([props, availability]));
  }
});

/** The page, drawn again as its app changes, and what was done by its buttons. */
async function visit(t, props) {
  const now = { at: 1000 };
  t.mock.method(Date, "now", () => now.at);
  const done = [];
  const opening = fake(useOpenApp, () => ({ availability: "open", status: "idle", open: () => done.push("open") }));
  const element = props => createElement(Fakes, { fakes: [opening] }, page({ onChange: action => done.push(action), ...props }));
  let screen;
  await act(() => { screen = create(element(props)); });
  t.after(() => act(() => screen.unmount()));
  const press = label => act(() => screen.root.findAllByType(Button)
    .find(button => String(button.props.children) === label).props.onPress());
  return { now, done, press, draw: props => act(() => screen.update(element(props))) };
}

test("a page opened on an installed app takes a press on Open and on Update at once", async t => {
  const s = await visit(t, { state: "new" });
  await s.press("Open");
  await s.press("Update");
  assert.deepEqual(s.done, ["open", "start"]);
});

for (const [label, before, after, action] of [
  ["Open", { stage: "downloading" }, { state: "installed" }, "open"],
  ["Open", { stage: "installing" }, { state: "installed" }, "open"],
  ["Update", { stage: "downloading" }, { state: "new" }, "start"],
  ["Install", { stage: "downloading" }, {}, "start"],
]) {
  test(`${label} that comes where a job's buttons were takes no press at once (${before.stage})`, async t => {
    const s = await visit(t, before);
    await s.draw(after);
    await s.press(label);
    assert.deepEqual(s.done, []);
    s.now.at += 1100;
    await s.press(label);
    assert.deepEqual(s.done, [action]);
  });
}

test("Update that comes where Remove stood alone takes no press at once", async t => {
  const none = fake(useOpenApp, () => ({ availability: "noWindow", status: "idle", open: () => {} }));
  const now = { at: 1000 };
  t.mock.method(Date, "now", () => now.at);
  const done = [];
  const element = props => createElement(Fakes, { fakes: [none] }, page({ onChange: action => done.push(action), ...props }));
  let screen;
  await act(() => { screen = create(element({ state: "installed" })); });
  t.after(() => act(() => screen.unmount()));
  await act(() => screen.update(element({ state: "new" })));
  const update = () => screen.root.findAllByType(Button).find(button => String(button.props.children) === "Update");
  await act(() => update().props.onPress());
  assert.deepEqual(done, []);
  now.at += 1100;
  await act(() => update().props.onPress());
  assert.deepEqual(done, ["start"]);
});

test("a row in Library offers Open only for an app with a window", async t => {
  const row = createElement(LibraryTile, { app, isBusy: false, onPress() {} });
  assert.deepEqual(await buttons(t, row, "open"), ["Open"]);
  assert.deepEqual(await buttons(t, row, "noWindow"), []);
  assert.deepEqual(await buttons(t, row, "unknown"), []);
});

test("Open on a row that a job has left takes no press at once; on a row with no job it does", async t => {
  const now = { at: 1000 };
  t.mock.method(Date, "now", () => now.at);
  let opened = 0;
  const opening = fake(useOpenApp, () => ({ availability: "open", status: "idle", open: () => opened++ }));
  const element = isBusy => createElement(Fakes, { fakes: [opening] },
    createElement(LibraryTile, { app, isBusy, onPress() {} }));
  let screen;
  await act(() => { screen = create(element(false)); });
  t.after(() => act(() => screen.unmount()));
  const press = () => act(() => screen.root.findByType(Button).props.onPress());
  await press();
  assert.equal(opened, 1);
  await act(() => screen.update(element(true)));
  assert.equal(screen.root.findAllByType(Button).length, 0);
  await act(() => screen.update(element(false)));
  await press();
  assert.equal(opened, 1);
  now.at += 1100;
  await press();
  assert.equal(opened, 2);
});
