// Exercise the browser's command registry without opening a native window or running an engine.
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
const folder = await mkdtemp(join(scratch, "cosmos-"));
after(() => rm(folder, { recursive: true, force: true }));
const bundle = join(folder, "browser.mjs");
await build({
  stdin: {
    contents: `
      export { Browser } from "./browser.tsx";
      export { useBrowser } from "./useBrowser.ts";
      export { CommandRegistry, CommandWindow } from "@rouge-kit/commands";
      export { fake, Fakes, native, WindowActionsContext } from "@rouge-kit/react";
      export { fakeWebPage } from "@rouge-kit/web";`,
    resolveDir: join(import.meta.dirname, "../src"),
  },
  outfile: bundle,
  platform: "node",
  format: "esm",
  jsx: "automatic",
  jsxImportSource: "@rouge-kit/react",
  bundle: true,
  external: ["react", "react/*", "bun:*"],
  banner: {
    js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);",
  },
  plugins: [styleCompilerEsbuild()],
});
const bundled = await import(pathToFileURL(bundle).href);

test("Cosmos's menus and keys, and Quit with or without field focus", async (t) => {
  const {
    Browser,
    useBrowser,
    CommandWindow,
    fake,
    Fakes,
    native,
    WindowActionsContext,
    fakeWebPage,
  } = bundled;
  globalThis.IS_REACT_ACT_ENVIRONMENT = true;
  t.mock.method(native, "publishCommands", () => {});
  const page = fakeWebPage();
  const fakes = [
    fake(useBrowser, () => ({ page, state: page.state, idleAddress: "", isInitiallyBlank: true })),
  ];
  const quit = t.mock.fn();
  const actions = { quit, close: assert.fail, isQuitByClose: false };
  const browser = createElement(Fakes, { fakes }, createElement(Browser, { testID: "cosmos" }));
  let tree;
  await act(() => {
    tree = create(createElement(WindowActionsContext, { value: actions }, browser));
  });
  t.after(async () => {
    await act(() => tree.unmount());
  });

  const { registry } = tree.root.findByType(CommandWindow).props;
  const { commands, menus } = registry.snapshot();
  assert.deepEqual(menus.map((m) => [m.title, m.items.map((i) => `${i.title} ${i.shortcut}`)]), [
    ["Cosmos", ["Quit Mod+Q"]],
    ["File", ["Open Location… Mod+L", "Close Window Mod+W"]],
    ["View", ["Reload Page Mod+R", "Stop Mod+."]],
    ["History", ["Back Mod+[", "Forward Mod+]"]],
  ]);
  assert.deepEqual(commands.find((c) => c.id === "app.quit")?.shortcuts, ["Mod+Q"]);
  const q = { key: "q", cmd: false, ctrl: false, alt: false, shift: false };
  const shortcut = { ...q, cmd: true, ctrl: registry.platform === "other" };
  assert.equal(registry.key(q), false);
  assert.equal(registry.key({ ...shortcut, shift: true }), false);
  assert.equal(quit.mock.callCount(), 0);
  assert.equal(registry.key(shortcut), true);
  assert.equal(quit.mock.callCount(), 1);
  await act(() => registry.setField({ can: ["paste"], edit: assert.fail }));
  assert.equal(registry.key(shortcut), true);
  assert.equal(quit.mock.callCount(), 2);

  // A canvas entry has no window actions and must leave its host's shortcut alone.
  await act(() => tree.update(createElement(WindowActionsContext, { value: undefined }, browser)));
  assert.equal(registry.key(shortcut), false);
  assert.equal(quit.mock.callCount(), 2);
});

// Each key under both choices of shortcut key (Command, and Control: `other`), and from the address
// field. A page that has the keyboard takes all of these but Quit's until Kit lets them out of the web
// view (kit/docs/web-view.md): nothing here, nor in window.py, says they reach the window from a page.
for (const platform of ["mac", "other"]) {
  test(`${platform}: the window's keys run what can run`, async (t) => {
    const { Browser, useBrowser, CommandWindow, CommandRegistry, fake, Fakes, native, WindowActionsContext, fakeWebPage } = bundled;
    t.mock.getter(CommandRegistry.prototype, "platform", () => platform);
    t.mock.method(native, "publishCommands", () => {});
    const ran = [];
    t.mock.method(native, "focus", () => ran.push("focus"));
    t.mock.method(native, "edit", (_node, edit) => ran.push(edit));
    const page = fakeWebPage();
    let state = { ...page.state, canGoBack: false, canGoForward: false, isLoading: false };
    const fakes = [fake(useBrowser, () => ({
      page, state, idleAddress: "", isInitiallyBlank: true,
      back: () => ran.push("back"), forward: () => ran.push("forward"),
      reload: () => ran.push("reload"), stop: () => ran.push("stop"),
    }))];
    const actions = { quit: () => ran.push("quit"), close: () => ran.push("close"), isQuitByClose: false };
    const draw = () => createElement(WindowActionsContext, { value: actions },
      createElement(Fakes, { fakes }, createElement(Browser, { testID: "cosmos" })));
    let tree;
    await act(() => {
      tree = create(draw(), { createNodeMock: (element) => element.type === "input" ? {} : null });
    });
    t.after(() => act(() => tree.unmount()));
    const { registry } = tree.root.findByType(CommandWindow).props;
    // The window's own actions, in place of the ones of a window behind a test's renderer.
    await act(() => registry.setWindowActions(actions));
    const press = async (key) => {
      let took;
      ran.length = 0;
      await act(() => { took = registry.key({ key, cmd: true, ctrl: platform === "other", alt: false, shift: false, repeat: false }); });
      return took ? ran.join() : undefined;
    };
    for (const isInField of [false, true]) {
      await act(() => registry.setField(isInField ? { can: ["paste"], edit: assert.fail } : undefined));
      assert.equal(await press("l"), "focus,selectAll");
      assert.equal(await press("w"), "close");
      assert.equal(await press("r"), "reload");
      for (const key of ["[", "]", "."]) assert.equal(await press(key), undefined, key);
    }
    state = { ...state, canGoBack: true, canGoForward: true, isLoading: true };
    await act(() => tree.update(draw()));
    assert.equal(await press("["), "back");
    assert.equal(await press("]"), "forward");
    assert.equal(await press("."), "stop");
    assert.equal(await press("r"), undefined, "nothing to reload while it loads");
  });
}
