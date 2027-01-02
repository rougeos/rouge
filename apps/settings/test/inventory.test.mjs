// Nothing of the window before T3218 is missing (T3218): every page is drawn over made-up readings
// (sample.ts), at its new area and tab, and holds the elements it had. No native host.
import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { join } from "node:path";
import { after, test } from "node:test";
import { fileURLToPath, pathToFileURL } from "node:url";
import { styleCompilerEsbuild } from "@rouge-kit/style/plugins";
import { build } from "esbuild";
import { createElement } from "react";
import { act, create } from "react-test-renderer";

const app = fileURLToPath(new URL("..", import.meta.url));
const root = join(app, "../../build");
await mkdir(root, { recursive: true });
const dir = await mkdtemp(join(root, "settings-inventory-"));
after(() => rm(dir, { recursive: true, force: true }));
const bundle = join(dir, "settings.mjs");
await build({
  stdin: {
    contents: `export { Settings } from "./src/settings.tsx";
      export { useSettingsWindow } from "./src/useSettingsWindow.ts";
      export { useBatteryStatus } from "./src/useBatteryStatus.ts";
      export { SAMPLE } from "./test/sample.ts";
      export { Sidebar } from "@rouge-kit/components";
      export { fake, Fakes, native } from "@rouge-kit/react";`,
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
const {
  Settings, useSettingsWindow, useBatteryStatus, SAMPLE, Sidebar, fake, Fakes, native,
} = await import(pathToFileURL(bundle).href);
globalThis.IS_REACT_ACT_ENVIRONMENT = true;

const nothing = () => {};
const DESKTOP = fake(useBatteryStatus, () => ({ status: "noBattery" }));

const window = (place, fakes = []) => createElement(Fakes, {
  fakes: [...SAMPLE, fake(useSettingsWindow, () => ({
    place, size: undefined, sidebarWidth: 200, canGoBack: false, canGoForward: false, show: nothing, swap: nothing,
    back: nothing, forward: nothing, keep: nothing, keepSidebar: nothing,
  })), ...fakes],
}, createElement(Settings, {}));

async function drawn(t, place, fakes) {
  t.mock.method(native, "publishCommands", nothing);
  let tree;
  await act(async () => { tree = create(window(place, fakes)); });
  const ids = new Set(tree.root.findAll(node => typeof node.type === "string" && node.props.testID)
    .map(node => node.props.testID));
  const areas = tree.root.findByType(Sidebar).props.sections.map(section => section.items.map(item => item.id));
  const tabs = [...ids].filter(id => id.startsWith("settings-tabs-") && !/^settings-tabs-(blur|pill)$/.test(id))
    .map(id => id.slice("settings-tabs-".length));
  await act(async () => tree.unmount());
  return { ids, areas, tabs: tabs.length > 0 ? tabs : undefined };
}

// The elements each page had, by where it is now.
const PAGES = [
  { place: { page: "account" }, tabs: ["you", "environments"],
    ids: ["account-type", "development", "developer-mode", "password-open"] },
  { place: { page: "password" },
    ids: ["password", "password-current", "password-new", "password-repeat", "password-clear", "password-submit"] },
  { place: { page: "environments" }, tabs: ["you", "environments"], ids: ["environments-new"] },
  { place: { page: "wifi" }, ids: ["wifi", "wifi-switch", "wifi-connected", "wifi-leave", "wifi-nearby", "wifi-network-0",
    "wifi-join-0"] },
  { place: { page: "bluetooth" }, ids: ["bluetooth", "bluetooth-power-row", "bluetooth-power", "bluetooth-devices",
    "bluetooth-device-0", "bluetooth-action-0"] },
  { place: { page: "appearance" }, tabs: ["theme", "wallpaper"],
    ids: ["appearance", "appearance-mode", "appearance-accent", "appearance-match"] },
  { place: { page: "wallpaper" }, tabs: ["theme", "wallpaper"], ids: ["wallpaper", "wallpaper-preview", "wallpaper-gradient"] },
  { place: { page: "sound" }, ids: ["output", "sound-device", "sound-volume-row", "sound-volume", "sound-mute-row",
    "sound-mute"] },
  { place: { page: "keyboard" }, ids: ["keyboards", "keyboard-own", "keyboard-add-menu",
    "keyboard-switching", "keyboard-key", "keyboard-words", "keyboard-forget"] },
  { place: { page: "language" }, tabs: ["language", "time"], ids: ["language", "language-own", "language-more",
    "language-formats", "language-region", "keyboards", "keyboard-own"] },
  { place: { page: "time" }, tabs: ["language", "time"], ids: ["time", "time-date", "time-clock", "time-zone"] },
  { place: { page: "general" }, ids: ["reopen-row", "reopen"] },
  { place: { page: "permissions" }, ids: ["microphone", "identity"] },
  { place: { page: "battery" }, tabs: ["usage", "health", "sleep"], ids: ["battery-status", "battery-time"] },
  { place: { page: "battery", part: "health" }, tabs: ["usage", "health", "sleep"],
    ids: ["battery-health", "battery-cycles"] },
  { place: { page: "battery", part: "sleep" }, tabs: ["usage", "health", "sleep"],
    ids: ["sleep-battery", "sleep-plugged"] },
  { place: { page: "battery" }, fakes: [DESKTOP], ids: ["battery-status", "sleep-plugged"] },
];

test("every page holds what it had, at its new area and tab", async t => {
  for (const { place, fakes, ids, tabs } of PAGES) {
    const page = await drawn(t, place, fakes);
    const at = JSON.stringify(place);
    assert.deepEqual(ids.map(id => "settings-" + id).filter(id => !page.ids.has(id)), [], at);
    assert.deepEqual(page.tabs, tabs, at);
  }
});

test("the sidebar holds the areas that have a page, in the approved groups", async t => {
  const { areas } = await drawn(t, { page: "account" });
  assert.deepEqual(areas, [
    ["account"], ["network", "devices"], ["appearance", "sound", "input"], ["apps", "privacy"], ["power"], ["language"],
  ]);
});
