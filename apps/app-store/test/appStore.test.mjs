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
  t.mock.method(native, "publishCommands", () => {});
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

// T3037: what the page says of a source with no list, with apps beside it and with none.
const REASONS = [
  ["fetching", "More apps are still loading."],
  ["offline", "You’re offline. Connect to a network to get all apps."],
  ["failed", "Software couldn’t get every list of apps. Try again in a few minutes."],
  ["metered", "This network is metered. Connect to another network to get all apps."],
  [undefined, "Some app sources are unavailable."],
];

async function said(t, reason, apps) {
  const live = {
    store: { canManage: true, reload() {}, inventory: { imageApps: "known", sources: [] } },
    actions: { catalogs: { isStale: false } }, updates: {},
    total: apps.length, isReading: false, hasMissing: true, missingReason: reason,
    selectionFor: () => undefined, stateOf: () => undefined,
  };
  const market = fake(useMarket, () => ({ apps, state: {}, jobs: [], recent: [], live }));
  let screen;
  // No window behind a test's renderer to publish the commands to.
  t.mock.method(native, "publishCommands", () => {});
  await act(() => {
    screen = create(createElement(Fakes, { fakes: [market] }, createElement(AppStore, { testID: "software" })));
  });
  t.after(() => act(() => screen.unmount()));
  const words = [];
  (function walk(node) {
    if (typeof node === "string") return words.push(node);
    if (Array.isArray(node)) return node.forEach(walk);
    for (const name of ["aria-label", "aria-description"]) if (node?.props[name]) words.push(String(node.props[name]));
    node?.children?.forEach(walk);
  })(screen.toJSON());
  return { words, has: word => words.includes(word) };
}

for (const [reason, sentence] of REASONS) {
  test(`T3037 with apps shown, the line for ${reason ?? "no reason"}`, async t => {
    const page = await said(t, reason, [{ id: "org.example.Editor", name: "Editor", category: 3, summary: "" }]);
    assert.ok(page.has(sentence), page.words.join(" | "));
  });

  test(`T3037 with no apps, the screen for ${reason ?? "no reason"}`, async t => {
    const page = await said(t, reason, []);
    const isFetching = reason === "fetching";
    assert.equal(page.has("Loading the Catalog"), isFetching, page.words.join(" | "));
    assert.equal(page.has("Catalog Unavailable"), !isFetching);
    assert.equal(page.has("Try Again"), !isFetching);
    assert.ok(page.has(isFetching ? "Getting the list of apps for the first time. This may take a moment."
      : reason ? sentence : "Software couldn’t read every source. Try again to check the catalog."));
  });
}
