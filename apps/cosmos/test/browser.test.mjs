// Exercise the browser's command registry without opening a native window or running an engine.
import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { join } from "node:path";
import { test } from "node:test";
import { pathToFileURL } from "node:url";
import { styleCompilerEsbuild } from "@rouge-kit/style/plugins";
import { build } from "esbuild";
import { createElement } from "react";
import { act, create } from "react-test-renderer";

test("the standard Quit shortcut requests Quit with or without field focus and adds no menu", async (t) => {
  const scratch = join(import.meta.dirname, "../../../build");
  await mkdir(scratch, { recursive: true });
  const folder = await mkdtemp(join(scratch, "cosmos-"));
  t.after(() => rm(folder, { recursive: true, force: true }));
  const bundle = join(folder, "browser.mjs");
  await build({
    stdin: {
      contents: `
        export { Browser } from "./browser.tsx";
        export { useBrowser } from "./useBrowser.ts";
        export { CommandWindow } from "@rouge-kit/commands";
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
  const {
    Browser,
    useBrowser,
    CommandWindow,
    fake,
    Fakes,
    native,
    WindowActionsContext,
    fakeWebPage,
  } = await import(pathToFileURL(bundle).href);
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
  assert.deepEqual(menus, []);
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
