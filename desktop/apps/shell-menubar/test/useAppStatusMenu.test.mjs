// The menu of an app's icon, as the controller opens and closes it (src/useAppStatusMenu.ts, T2301): one opening at a
// time, that ends whatever ends the menu; a press in the opening that its rows are of; and a Quit that always ends
// the app. The system's helper, the compositor's word and the start of an app are stand-ins.
import { test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import * as React from "react";
import { act, create as render } from "react-test-renderer";

globalThis.IS_REACT_ACT_ENVIRONMENT = true;

const app = fileURLToPath(new URL("..", import.meta.url));
const kit = join(app, "..", "..", "..", "kit");
// Inside the components' package (gitignored by node_modules), so `react` resolves.
mkdirSync(join(kit, "packages/components/node_modules"), { recursive: true });
const dir = mkdtempSync(join(kit, "packages/components/node_modules", ".test-"));
process.on("exit", () => rmSync(dir, { recursive: true, force: true }));

const CHAT = "org.example.Chat";
const STAND_INS = {
  "@rouge-kit/system": `
    export const apps = {};
    export const useSystemValue = () => ({ kind: "value", value: { runs: [{ id: "${CHAT}", start: "a" }, { id: "org.example.Other", start: "b" }] } });
    export const forceQuit = async (start) => (globalThis.bar.asked.push("end " + start), { kind: globalThis.bar.ends });
    export const openStatusMenu = (icon, onRead) => {
      const n = globalThis.bar.openings.push(onRead);
      globalThis.bar.asked.push("open " + n + " of " + icon);
      return {
        press: async (row, token) => (globalThis.bar.asked.push("press " + row + " in " + n + " with " + (await token)), { kind: "done" }),
        close: () => void globalThis.bar.asked.push("close " + n),
      };
    };`,
  "@rouge-kit/apps": `export const startApp = async () => ({ kind: "started" });`,
  "@rouge-kit/shell-feed": `export const watchApps = (listener) => (globalThis.bar.tell = listener, { now: { apps: [] }, stop: () => {} });`,
  "@rouge-kit/react": `
    export const controller = (hook) => hook;
    export const log = () => {};
    export const launchEnvironment = async ({ canOpenNothing }) => ({ XDG_ACTIVATION_TOKEN: canOpenNothing ? "one that waits for nothing" : "one" });`,
};
await build({
  entryPoints: [join(app, "src/useAppStatusMenu.ts")],
  outfile: join(dir, "useAppStatusMenu.mjs"),
  bundle: true,
  platform: "node",
  format: "esm",
  external: ["react", "react/*"],
  plugins: [{
    name: "stand-ins",
    setup: (on) => {
      on.onResolve({ filter: /^@rouge-kit\/(system|apps|shell-feed|react)$/ }, (it) => ({ path: it.path, namespace: "stand-in" }));
      on.onLoad({ filter: /.*/, namespace: "stand-in" }, (it) => ({ contents: STAND_INS[it.path], loader: "js" }));
    },
  }],
  logLevel: "error",
});
const { useAppStatusMenu } = await import(pathToFileURL(join(dir, "useAppStatusMenu.mjs")).href);

const ROWS = { state: "ready", rows: [{ id: 5, title: "Mute" }] };

async function start() {
  const bar = { asked: [], openings: [], ends: "done", tell: undefined };
  globalThis.bar = bar;
  let now;
  const Probe = ({ icon }) => {
    now = useAppStatusMenu(CHAT, icon);
    return null;
  };
  let drawn;
  await act(async () => void (drawn = render(React.createElement(Probe, { icon: 1 }))));
  const does = (what) => act(async () => what());
  return {
    bar, does, now: () => now,
    becomes: (icon) => does(() => drawn.update(React.createElement(Probe, { icon }))),
    goes: () => does(() => drawn.unmount()),
    /** What was asked since it was looked at last. */
    asked: () => bar.asked.splice(0),
  };
}

test("an opening ends with the menu, with its item, for another icon and as another begins", async () => {
  const it = await start();
  await it.does(() => it.now().onMenuOpenChange(true));
  await it.does(() => it.now().onMenuOpenChange(false));
  assert.deepEqual(it.asked(), ["open 1 of 1", "close 1"]);
  await it.does(() => it.now().onMenuOpenChange(true));
  await it.does(() => it.now().onMenuOpenChange(true));
  assert.deepEqual(it.asked(), ["open 2 of 1", "close 2", "open 3 of 1"]);
  await it.becomes(2);
  assert.deepEqual(it.asked(), ["close 3"]);
  await it.does(() => it.now().onMenuOpenChange(true));
  await it.goes();
  assert.deepEqual(it.asked(), ["open 4 of 2", "close 4"]);
});

test("a press goes to the opening that its row was drawn in", async () => {
  const it = await start();
  await it.does(() => it.now().onMenuOpenChange(true));
  await it.does(() => it.bar.openings[0](ROWS));
  const { press } = it.now();
  await it.does(() => it.now().onMenuOpenChange(false));
  await it.does(() => it.now().onMenuOpenChange(true));
  await it.does(() => it.bar.openings[1](ROWS));
  it.asked();
  await it.does(() => press(5));
  await it.does(() => it.now().press(5));
  assert.deepEqual(it.asked(), ["press 5 in 1 with one that waits for nothing", "press 5 in 2 with one that waits for nothing"]);
});

test("Quit ends the app also when a window of it came since the menu opened, and the menu's words stay", async () => {
  const it = await start();
  await it.does(() => it.now().onMenuOpenChange(true));
  await it.does(() => it.bar.tell({ apps: [{ id: CHAT, windows: 1 }] }));
  assert.equal(it.now().hasWindow, false);
  it.asked();
  await it.does(() => it.now().quit());
  assert.deepEqual(it.asked(), ["end a"]);
  await it.does(() => it.now().onMenuOpenChange(false));
  assert.equal(it.now().hasWindow, true);
});

test("that it could not quit is said until a menu that said so has closed", async () => {
  const it = await start();
  it.bar.ends = "refused";
  await it.does(() => it.now().onMenuOpenChange(true));
  await it.does(() => (it.now().quit(), it.now().onMenuOpenChange(false)));
  assert.equal(it.now().hasQuitFailed, true);
  await it.does(() => it.now().onMenuOpenChange(true));
  assert.equal(it.now().hasQuitFailed, true);
  await it.does(() => it.now().onMenuOpenChange(false));
  assert.equal(it.now().hasQuitFailed, false);
});
