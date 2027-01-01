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

test("a row in Library offers Open only for an app with a window", async t => {
  const row = createElement(LibraryTile, { app, onPress() {} });
  assert.deepEqual(await buttons(t, row, "open"), ["Open"]);
  assert.deepEqual(await buttons(t, row, "noWindow"), []);
  assert.deepEqual(await buttons(t, row, "unknown"), []);
});
