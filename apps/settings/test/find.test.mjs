// Command-F in the whole window (T3055): the keyboard goes to the search field with its words
// selected, and not while a dialog is open. The services are faked; no native host.
import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { messageId } from "../../../kit/packages/intl/src/transform.mjs";
import { after, test } from "node:test";
import { fileURLToPath, pathToFileURL } from "node:url";
import { styleCompilerEsbuild } from "@rouge-kit/style/plugins";
import { build } from "esbuild";
import { createElement } from "react";
import { act, create } from "react-test-renderer";

const app = fileURLToPath(new URL("..", import.meta.url));
const root = join(app, "../../build");
await mkdir(root, { recursive: true });
const dir = await mkdtemp(join(root, "settings-find-"));
after(() => rm(dir, { recursive: true, force: true }));
const bundle = join(dir, "settings.mjs");
await build({
  stdin: {
    contents: `export { Settings } from "./settings.tsx";
      export { useAccount } from "./useAccount.ts";
      export { useBatteryStatus } from "./useBatteryStatus.ts";
      export { useChangePassword } from "./useChangePassword.ts";
      export { useDeveloperMode } from "./useDeveloperMode.ts";
      export { useReopening } from "./useReopening.ts";
      export { useSettingsWindow } from "./useSettingsWindow.ts";
      export { useSleepTimes } from "./useSleepTimes.ts";
      export { CommandWindow } from "@rouge-kit/commands";
      export { Dialog, Sidebar } from "@rouge-kit/components";
      export { fake, Fakes, native } from "@rouge-kit/react";
      export { setLanguage } from "@rouge-kit/intl";`,
    resolveDir: join(app, "src"),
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
const {
  Settings, useAccount, useBatteryStatus, useChangePassword, useDeveloperMode, useReopening, useSettingsWindow, useSleepTimes,
  CommandWindow, Dialog, Sidebar, fake, Fakes, native, setLanguage,
} = await import(pathToFileURL(bundle).href);
globalThis.IS_REACT_ACT_ENVIRONMENT = true;

const nothing = () => {};
const screen = (page, isConfirming) => createElement(Fakes, {
  fakes: [
    fake(useSettingsWindow, () => ({
      place: { page }, size: undefined, sidebarWidth: 200, canGoBack: false, canGoForward: false, show: nothing, swap: nothing,
      back: nothing, forward: nothing, keep: nothing, keepSidebar: nothing,
    })),
    fake(useAccount, () => ({ isAdministrator: true, hasDevMode: false, isChecking: false, onRetry: nothing })),
    fake(useBatteryStatus, () => ({ status: "noBattery" })),
    fake(useSleepTimes, () => ({ state: { kind: "unknown" } })),
    fake(useReopening, () => ({ isOn: true, isUnavailable: false })),
    fake(useDeveloperMode, () => ({
      isOn: true, isConfirming, isPending: false, canChange: true, seconds: 0, onChange: nothing, onCancel: nothing,
      onSubmit: nothing, onRefresh: nothing,
    })),
    fake(useChangePassword, () => ({ status: "unknown" })),
  ],
}, createElement(Settings, {}));

test("Find gives the search field the keyboard with its words selected, and is off behind a dialog", async t => {
  const asked = [];
  // Whether the field's words are selected is what typing goes by.
  let isSelected = false;
  t.mock.method(native, "publishCommands", nothing);
  t.mock.method(native, "focus", node => asked.push(["focus", node.testID]));
  t.mock.method(native, "edit", (node, edit) => { isSelected = edit === "selectAll"; asked.push([edit, node.testID]); });
  t.mock.method(native, "focusFirst", async () => true);
  let tree;
  t.after(async () => { await act(() => tree?.unmount()); });
  await act(() => {
    tree = create(screen("general", false), {
      createNodeMock: element => element.type === "input" ? { testID: element.props.testID } : null,
    });
  });
  const { registry } = tree.root.findByType(CommandWindow).props;
  const key = async () => {
    let took;
    await act(() => { took = registry.key({ key: "f", shift: false, cmd: true, ctrl: registry.platform !== "mac", alt: false, repeat: false }); });
    return took;
  };
  const search = () => tree.root.find(node => node.type === "input" && node.props.testID === "settings-search").props;
  const type = text => act(() => {
    search().onChangeText(isSelected ? text : search().value + text);
    isSelected = false;
  });

  assert.deepEqual(registry.resolveMenuBar().map(menu => String(menu.title)), ["Settings", "File", "Edit"]);
  assert.equal(registry.resolveMenuBar()[2].items.find(item => item.id === "edit.find").shortcut, "Mod+F");
  await type("sound");
  // From the sidebar or the page, and from the search field itself.
  for (const [isInField, words] of [[false, "wifi"], [true, "sleep"]]) {
    await act(() => registry.setField(isInField ? { can: ["selectAll"], edit: nothing } : undefined));
    asked.length = 0;
    assert.equal(await key(), true);
    assert.deepEqual(asked, [["focus", "settings-search"], ["selectAll", "settings-search"]]);
    await type(words);
    assert.equal(search().value, words);
  }

  await act(() => tree.update(screen("account", true)));
  assert.equal(tree.root.findAllByType(Dialog).length, 1);
  asked.length = 0;
  assert.equal(await key(), false);
  assert.deepEqual(asked, []);
  await act(() => tree.update(screen("account", false)));
  assert.equal(await key(), true);
});

test("search finds an area's name whose accents are apart by typing it, and the other way round", async t => {
  // Settings has no translations of its own yet: a made-up one gives two names accents.
  const catalogs = join(dir, "catalogs");
  await mkdir(catalogs);
  await writeFile(join(catalogs, "fr.json"), JSON.stringify({ language: "fr", isDeclared: true, messages: {
    [messageId("Sound")]: "R\u00e9glages".normalize("NFD"),
    [messageId("Keyboard")]: "\u00c9cran",
  } }));
  assert.equal(setLanguage("fr", catalogs), "fr");
  t.after(() => setLanguage("en"));
  t.mock.method(native, "publishCommands", nothing);
  let tree;
  t.after(async () => { await act(() => tree?.unmount()); });
  await act(() => { tree = create(screen("general", false)); });
  const found = async words => {
    await act(() => tree.root.find(node => node.type === "input" && node.props.testID === "settings-search").props.onChangeText(words));
    // The sidebar's rows are the core's: what it is given says which are shown.
    return tree.root.findByType(Sidebar).props.sections.flatMap(section => section.items.map(item => item.id));
  };
  assert.deepEqual(await found("R\u00e9glages"), ["sound"]);
  assert.deepEqual(await found("\u00e9cran".normalize("NFD")), ["input"]);
});
