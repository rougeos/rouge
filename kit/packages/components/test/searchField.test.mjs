// A search field's Find command, and what an open dialog does to it (T3055). The field is stood in
// for by what is asked of it; the apps' windows run it with the real one.
import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { join } from "node:path";
import { after, test } from "node:test";
import { fileURLToPath, pathToFileURL } from "node:url";
import { build } from "esbuild";
import { styleCompilerEsbuild } from "@rouge-kit/style/plugins";
import { createElement } from "react";
import { act, create } from "react-test-renderer";

const root = fileURLToPath(new URL("../../../../build/", import.meta.url));
await mkdir(root, { recursive: true });
const dir = await mkdtemp(join(root, "search-field-"));
after(() => rm(dir, { recursive: true, force: true }));
const bundle = join(dir, "searchField.mjs");
await build({
  stdin: {
    contents: `
      export { SearchField } from "./searchField.tsx";
      export { Dialog } from "./dialog.tsx";
      export { command, CommandWindow, CommandRegistry, defineShortcuts } from "@rouge-kit/commands";
      export { native } from "@rouge-kit/react";
    `,
    resolveDir: fileURLToPath(new URL("../src/", import.meta.url)),
  },
  outfile: bundle,
  platform: "node",
  format: "esm",
  bundle: true,
  jsx: "automatic",
  jsxImportSource: "@rouge-kit/react",
  plugins: [styleCompilerEsbuild()],
  external: ["react", "react/*", "bun:*"],
  banner: { js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
});
const { SearchField, Dialog, command, CommandWindow, CommandRegistry, defineShortcuts, native } = await import(pathToFileURL(bundle).href);
globalThis.IS_REACT_ACT_ENVIRONMENT = true;

const Find = command("edit.find", { title: "Find" });
const KEYMAP = defineShortcuts([Find], { "edit.find": "Mod+F" });

async function open(t) {
  const asked = [];
  t.mock.method(native, "publishCommands", () => {});
  t.mock.method(native, "focus", node => asked.push(["focus", node.testID]));
  t.mock.method(native, "edit", (node, edit) => asked.push([edit, node.testID]));
  t.mock.method(native, "focusFirst", async () => true);
  t.mock.method(native, "focusPlace", async () => undefined);
  const registry = new CommandRegistry({ keymap: KEYMAP });
  const window = (props = {}, isAsking = false) => createElement(CommandWindow, { registry, isActive: false },
    createElement(SearchField, { testID: "search", findCommand: Find, ...props }),
    isAsking ? createElement(Dialog, { title: "Sure?", onConfirm: () => {} }) : undefined);
  let screen;
  await act(() => {
    screen = create(window(), { createNodeMock: element => ({ testID: element.props.testID }) });
  });
  t.after(() => act(() => screen.unmount()));
  const find = async () => {
    let took;
    await act(() => { took = registry.key({ key: "f", shift: false, cmd: true, ctrl: registry.platform !== "mac", alt: false, repeat: false }); });
    return took;
  };
  const show = (props, isAsking) => act(() => screen.update(window(props, isAsking)));
  return { asked, find, show };
}

test("Find gives the field the keyboard and selects what is in it", async t => {
  const { asked, find } = await open(t);
  assert.equal(await find(), true);
  assert.deepEqual(asked, [["focus", "search"], ["selectAll", "search"]]);
});

test("Find is off for a field that is disabled, or that says so", async t => {
  const { asked, find, show } = await open(t);
  for (const props of [{ isDisabled: true }, { isFindDisabled: true }]) {
    await show(props);
    assert.equal(await find(), false);
  }
  assert.deepEqual(asked, []);
});

test("an open dialog takes the window's commands, and gives them back", async t => {
  const { asked, find, show } = await open(t);
  await show({}, true);
  assert.equal(await find(), false);
  assert.deepEqual(asked, []);
  await show({}, false);
  assert.equal(await find(), true);
});
