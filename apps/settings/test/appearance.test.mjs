// Appearance's two tabs (T3219) over the framework's stand-in for the computer's look: what is
// drawn, what is written, and what comes from elsewhere. No system and no window.
import assert from "node:assert/strict";
import { copyFile, mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { after, test } from "node:test";
import { setTimeout as sleep } from "node:timers/promises";
import { fileURLToPath, pathToFileURL } from "node:url";
import { styleCompilerEsbuild } from "@rouge-kit/style/plugins";
import { startFakeComputer } from "@rouge-kit/system/testing";
import { build } from "esbuild";
import { createElement } from "react";
import { act, create } from "react-test-renderer";

const app = fileURLToPath(new URL("..", import.meta.url));
const root = join(app, "../../build");
await mkdir(root, { recursive: true });
const dir = await mkdtemp(join(root, "settings-appearance-"));
after(() => rm(dir, { recursive: true, force: true }));
const bundle = join(dir, "pages.mjs");
await build({
  stdin: {
    contents: `export { AppearancePage } from "./appearancePage.tsx";
      export { WallpaperPage } from "./wallpaperPage.tsx";
      export { Backdrop } from "./backdrop.tsx";
      export { Section, SectionRow, Switch } from "@rouge-kit/components";
      export { fake, Fakes, useIsMotionReduced } from "@rouge-kit/react";
      export { appearance, wallpaper } from "@rouge-kit/system";`,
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
  AppearancePage, WallpaperPage, Backdrop, Section, SectionRow, Switch, fake, Fakes, useIsMotionReduced, appearance, wallpaper,
} = await import(pathToFileURL(bundle).href);
globalThis.IS_REACT_ACT_ENVIRONMENT = true;

const pictures = join(dir, "pictures");
await mkdir(pictures);
for (const name of ["Sunset", "Fog"]) {
  await writeFile(join(pictures, `${name}.webp`), `made-up ${name}`);
}
const shipped = name => join(pictures, `${name}.webp`);

const theme = () => createElement(AppearancePage, { appearanceSettings: appearance.settings, wallpaperSettings: wallpaper.settings });
const chooser = (folder = pictures) => createElement(WallpaperPage, { wallpaperSettings: wallpaper.settings, folder });

let tree;
async function until(condition, what = String(condition)) {
  const end = performance.now() + 5000;
  while (!condition()) {
    assert.ok(performance.now() < end, what);
    await act(async () => sleep(5));
  }
}

async function mount(t, element, start) {
  const computer = await startFakeComputer(start);
  t.after(async () => {
    await act(() => tree?.unmount());
    tree = undefined;
    await computer.stop();
  });
  await act(async () => { tree = create(element, { createNodeMock: () => ({}) }); });
  return computer;
}

const host = id => tree.root.findAll(node => typeof node.type === "string" && node.props.testID === id)[0];
const press = id => act(async () => host(id).props.onPress());
const isOn = id => host(id)?.props["aria-pressed"] === true;
const chosen = prefix => tree.root
  .findAll(node => typeof node.type === "string" && node.props.testID?.startsWith(prefix) && node.props["aria-pressed"] === true)
  .map(node => node.props.testID.slice(prefix.length));
const names = prefix => tree.root
  .findAll(node => typeof node.type === "string" && node.props.testID?.startsWith(prefix) && node.props["aria-pressed"] !== undefined)
  .map(node => [node.props.testID.slice(prefix.length), String(node.props["aria-label"])]);
const note = () => tree.root.findByType(Section).props.note?.toString();
const status = () => tree.root.findByType(SectionRow).props;

const MODE = "settings-appearance-mode-";
const ACCENT = "settings-appearance-accent-";
const PICTURE = "settings-wallpaper-";

test("the theme's choices are automatic, light and dark, and a press writes that one", async t => {
  const computer = await mount(t, theme(), {});
  await until(() => host(MODE + "auto"));
  assert.deepEqual(names(MODE), [["auto", "Automatic"], ["light", "Light"], ["dark", "Dark"]]);
  assert.deepEqual(chosen(MODE), ["auto"]);
  assert.deepEqual(chosen(ACCENT), ["yellow"]);
  assert.equal(names(ACCENT).length, 9);
  await press(MODE + "dark");
  await until(() => isOn(MODE + "dark"));
  await press(MODE + "dark");
  await press(MODE + "auto");
  await until(() => isOn(MODE + "auto"));
  await press(ACCENT + "teal");
  await until(() => isOn(ACCENT + "teal"));
  assert.deepEqual(computer.writes().map(one => one.value), [{ colorScheme: "dark" }, { colorScheme: null }, { accentColor: "#12a594" }]);
});

test("a change made elsewhere shows at once", async t => {
  const computer = await mount(t, theme(), {});
  await until(() => host(MODE + "auto"));
  await act(async () => computer.set({ appearance: { colorScheme: "light", accentColor: "#0090ff", accentFollowsWallpaper: true } }));
  await until(() => isOn(MODE + "light"));
  assert.deepEqual(chosen(ACCENT), ["blue"]);
  assert.equal(tree.root.findByType(Switch).props.isChecked, true);
  assert.deepEqual(computer.writes(), []);
});

test("an accent that follows the wallpaper: the switch, a color that is none of ours, and a pick", async t => {
  const computer = await mount(t, theme(), {
    wallpaper: { choice: "picture", picture: "/pictures/own.jpg" }, pictureAccents: { "/pictures/own.jpg": "#747981" },
  });
  await until(() => host(MODE + "auto"));
  await act(async () => tree.root.findByType(Switch).props.onChange(true));
  await until(() => tree.root.findByType(Switch).props.isChecked);
  await until(() => chosen(ACCENT).length === 0);
  await press(ACCENT + "red");
  await until(() => isOn(ACCENT + "red"));
  assert.equal(tree.root.findByType(Switch).props.isChecked, false);
  // The ringed color pressed while following is a pick too, and ends the following.
  await act(async () => computer.set({ appearance: { accentColor: "#e5484d", accentFollowsWallpaper: true } }));
  await until(() => tree.root.findByType(Switch).props.isChecked);
  await press(ACCENT + "red");
  await until(() => !tree.root.findByType(Switch).props.isChecked);
});

for (const [result, words] of [
  ["refused", "The change could not be saved."],
  ["unavailable", "The change could not be saved."],
  ["unknown", "The change could not be confirmed."],
]) {
  test(`a ${result} write leaves the control where it was and one line says so`, async t => {
    await mount(t, theme(), { appearance: { colorScheme: "light" }, result });
    await until(() => host(MODE + "light"));
    assert.equal(note(), undefined);
    await press(MODE + "dark");
    await until(() => note() !== undefined);
    assert.equal(note(), words);
    assert.deepEqual(chosen(MODE), ["light"]);
  });
}

test("with no reading, nothing is drawn as chosen or off", async t => {
  await mount(t, theme(), {});
  // The first frame is before the helper has said anything.
  assert.equal(host(MODE + "auto"), undefined);
  assert.equal(String(status().label), "Appearance settings unknown");
  assert.equal(tree.root.findAllByType(Switch).length, 0);
  await until(() => host(MODE + "auto"));
});

test("with no service, each tab says so and offers nothing", async t => {
  const before = process.env.KIT_SYSTEM_HELPER;
  const computer = await startFakeComputer();
  // A helper that says there is no service.
  const helper = join(dir, "none.mjs");
  await writeFile(helper, `#!/usr/bin/env node
    const family = process.argv[2];
    process.stdout.write(JSON.stringify({ family, protocol: 1 }) + "\\n");
    process.stdout.write(JSON.stringify({ source: family + ".settings", state: "noService" }) + "\\n");
    process.stdin.resume();
    process.stdin.on("end", () => process.exit(0));`, { mode: 0o755 });
  process.env.KIT_SYSTEM_HELPER = helper;
  t.after(async () => {
    await act(() => tree?.unmount());
    tree = undefined;
    await computer.stop();
    assert.equal(process.env.KIT_SYSTEM_HELPER, before);
  });
  await act(async () => { tree = create(theme()); });
  await until(() => String(status().label) === "Appearance settings unavailable");
  assert.equal(host(MODE + "auto"), undefined);
  await act(() => tree.unmount());
  await act(async () => { tree = create(chooser()); });
  await until(() => String(status().label) === "Wallpaper settings unavailable");
  assert.equal(host(PICTURE + "gradient"), undefined);
});

test("the wallpaper offers the pictures that are there and the gradient, and a press sets one", async t => {
  const computer = await mount(t, chooser(), {});
  await until(() => host(PICTURE + "Fog"));
  assert.deepEqual(names(PICTURE), [["Sunset", "Sunset"], ["Fog", "Fog"], ["gradient", "Gradient"]]);
  assert.deepEqual(chosen(PICTURE), ["gradient"]);
  await press(PICTURE + "Fog");
  await until(() => isOn(PICTURE + "Fog"));
  await press(PICTURE + "Fog");
  await press(PICTURE + "gradient");
  await until(() => isOn(PICTURE + "gradient"));
  assert.deepEqual(computer.writes().map(one => one.value), [{ picture: shipped("Fog") }, { picture: null }]);
});

test("the desktop's own copy of a shipped picture is known by what is in it; another picture is none of them", async t => {
  const copy = join(dir, "18a5b0c2d3e4f501");
  await copyFile(shipped("Fog"), copy);
  const computer = await mount(t, chooser(), { wallpaper: { choice: "picture", picture: copy } });
  await until(() => isOn(PICTURE + "Fog"));
  const own = join(dir, "own");
  await writeFile(own, "made-up own");
  await act(async () => computer.set({ wallpaper: { choice: "picture", picture: own } }));
  await until(() => chosen(PICTURE).length === 0);
  assert.equal(String(host("settings-wallpaper-preview").props["aria-label"]), "Your desktop’s picture");
  await act(async () => computer.set({ wallpaper: { choice: "gradient" } }));
  await until(() => isOn(PICTURE + "gradient"));
});

test("without the system's pictures there is only the gradient", async t => {
  await mount(t, chooser(join(dir, "none-here")), {});
  await until(() => host(PICTURE + "gradient"));
  assert.deepEqual(names(PICTURE), [["gradient", "Gradient"]]);
});

for (const [result, words] of [["refused", "The change could not be saved."], ["unknown", "The change could not be confirmed."]]) {
  test(`a ${result} wallpaper stays, and one line says so`, async t => {
    await mount(t, chooser(), { result });
    await until(() => host(PICTURE + "Fog"));
    await press(PICTURE + "Fog");
    await until(() => tree.root.findAllByType(Section)[0].props.note !== undefined);
    assert.equal(String(tree.root.findAllByType(Section)[0].props.note), words);
    assert.deepEqual(chosen(PICTURE), ["gradient"]);
  });
}

for (const [isReduced, layers] of [[false, 2], [true, 1]]) {
  test(`a new wallpaper ${isReduced ? "is there at once with Reduce Motion" : "fades in over the old one"}`, async t => {
    const page = createElement(Fakes, { fakes: [fake(useIsMotionReduced, () => isReduced)] }, chooser());
    const computer = await mount(t, page, {});
    await until(() => host(PICTURE + "Fog"));
    // The preview's layers: every backdrop but the row's three.
    const count = () => tree.root.findAllByType(Backdrop).length - 3;
    assert.equal(count(), 1);
    await act(async () => computer.set({ wallpaper: { choice: "picture", picture: shipped("Fog") } }));
    await until(() => isOn(PICTURE + "Fog"));
    await act(async () => sleep(20));
    assert.equal(count(), layers);
    await until(() => count() === 1);
  });
}
