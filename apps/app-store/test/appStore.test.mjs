import assert from "node:assert/strict";
import { test } from "node:test";
import { styleCompilerEsbuild } from "@rouge-kit/style/plugins";
import { createElement } from "react";
import { act, create } from "react-test-renderer";
import { bundleControllers } from "./bundleControllers.mjs";

const { controllers } = await bundleControllers("navigation", `
  export { AppStore } from "./src/appStore.tsx";
  export { AppTile } from "./src/appTile.tsx";
  export { Product } from "./src/product.tsx";
  export { useMarket } from "./src/useMarket.ts";
  export { IconButton, Sidebar } from "@rouge-kit/components";
  export { fake, Fakes, native } from "@rouge-kit/react";
`, [styleCompilerEsbuild()]);
const { AppStore, AppTile, Product, useMarket, IconButton, Sidebar, fake, Fakes, native } = controllers;
globalThis.IS_REACT_ACT_ENVIRONMENT = true;

test("pressing the selected Library returns to its list once and Back revisits the app", async t => {
  const app = { id: "org.example.Editor", name: "Editor", category: 3, summary: "" };
  const market = fake(useMarket, () => ({
    apps: [app], state: { [app.id]: "installed" }, jobs: [], recent: [],
  }));
  // The window publishes its menus to the host, which is not here.
  t.mock.method(native, "publishCommands", () => {});
  let screen;
  await act(() => {
    screen = create(createElement(Fakes, { fakes: [market] }, createElement(AppStore, {
      testID: "software", defaultSection: "library",
    })));
  });
  t.after(() => act(() => screen.unmount()));
  const sidebar = () => screen.root.find(n => typeof n.type === "string" && n.props.role === "tree");
  const press = key => act(() => sidebar().props.onKeyDown({ key }));
  const back = () => act(() => screen.root.find(n => n.type === IconButton && String(n.props.label) === "Back").props.onPress());

  await act(() => screen.root.findByType(AppTile).props.onPress());
  assert.equal(screen.root.findByType(Sidebar).props.selected, "library");
  await act(() => sidebar().props.onFocus({ isFromKeyboard: true }));
  await press("ArrowRight");
  for (const key of ["Enter", " "]) {
    assert.equal(screen.root.findByType(Product).props.app.id, app.id);
    await press(key);
    assert.equal(screen.root.findByType(Sidebar).props.selected, "library");
    assert.equal(screen.root.findByType(AppTile).props.app.id, app.id);
    await press(key);
    await back();
    assert.equal(screen.root.findByType(Product).props.app.id, app.id);
  }
  await back();
  assert.equal(screen.root.findByType(AppTile).props.app.id, app.id);
});
