// The menu of an app's icon, as the controller opens and closes it (src/useAppStatusMenu.ts, T2301): one opening at a
// time, that ends whatever ends the menu; a press in the opening that its rows are of; and the row that ends the app,
// which no app can keep from a person. The system's helper, the compositor and the start of an app are stand-ins.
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
    export const current = () => ({ kind: "value", value: { runs: globalThis.bar.runs } });
    export const watch = (source, listener) => (globalThis.bar.heard.runs = listener, () => {});
    export const askToEnd = async (start) => (globalThis.bar.asked.push("ask " + start), { kind: globalThis.bar.heeds });
    export const useSystemValue = () => ({ kind: "value", value: { runs: [{ id: "${CHAT}", start: globalThis.bar.start }, { id: "org.example.Other", start: "b" }] } });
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
  "@rouge-kit/shell-feed": `
    export const watchApps = (listener) => (globalThis.bar.tell.add(listener), { now: globalThis.bar.told, stop: () => globalThis.bar.tell.delete(listener) });
    export const watchQuit = (listener) => (globalThis.bar.quits.add(listener), () => globalThis.bar.quits.delete(listener));
    export const askApps = (id) => void globalThis.bar.pings.push(id);
    export const quitApps = (by, ids) => void globalThis.bar.asked.push("quit " + ids + " by " + by);`,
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

let runs = 0;
let now = 0;
performance.now = () => now;

/** A run of the app of its own for each, with `windows` on the screen. */
async function start(windows = 0) {
  const bar = { asked: [], pings: [], openings: [], ends: "done", heeds: "done", tell: new Set(), quits: new Set(), heard: {}, start: `a${++runs}`, told: { apps: [{ id: CHAT, windows, answers: true }] } };
  bar.runs = [{ id: CHAT, start: bar.start }];
  globalThis.bar = bar;
  let controller;
  const Probe = ({ icon }) => {
    controller = useAppStatusMenu(CHAT, "Chat", icon);
    return null;
  };
  let drawn;
  await act(async () => void (drawn = render(React.createElement(Probe, { icon: 1 }))));
  const does = (what) => act(async () => what());
  const it = {
    bar, does, now: () => controller,
    becomes: (icon) => does(() => drawn.update(React.createElement(Probe, { icon }))),
    goes: () => does(() => drawn.unmount()),
    /** What was asked since it was looked at last. */
    asked: () => bar.asked.splice(0),
    tells: (windows, answers = true, more = {}) => does(() => (bar.told = { apps: [{ id: CHAT, windows, answers, ...more }] }, bar.tell.forEach((hear) => hear(bar.told)))),
    /** What the compositor says of an order of the bar's. */
    says: (word, appId = CHAT, by = "bar") => does(() => bar.quits.forEach((hear) => hear({ by, word, appId }))),
    /** Opens the menu, over whatever is open; with `read`, the app's menu comes at once. */
    async open(read = { state: "none", rows: [] }) {
      await does(() => controller.onMenuOpenChange(true));
      await does(() => bar.openings.at(-1)(read));
      return controller.quitRow;
    },
    close: () => does(() => controller.onMenuOpenChange(false)),
    /** So much later, the menu opened and closed again: the row that it had. */
    async later(ms, read) {
      now += ms;
      const row = await it.open(read);
      await it.close();
      return row;
    },
    /** A press on the app's own row in the menu that is open. */
    presses: async (row) => {
      await does(() => controller.press(row));
      await it.close();
    },
  };
  return it;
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

const own = (title, more) => ({ state: "ready", rows: [{ id: 5, title, isSeparator: false, isDisabled: false, isMenu: false, ...more }] });

test("Quit asks an app with a window to close it, and ends one with none", async () => {
  const it = await start(1);
  assert.equal(await it.open(), "quit");
  it.asked();
  await it.does(() => it.now().quit());
  assert.deepEqual(it.asked(), [`quit ${CHAT} by bar`]);
  await it.close();
  const windowless = await start(0);
  await windowless.open();
  windowless.asked();
  await windowless.does(() => windowless.now().quit());
  assert.deepEqual(windowless.asked(), [`end ${windowless.bar.start}`]);
});

test("a window that came since the menu opened is asked, and Force Quit ends one with a window", async () => {
  const it = await start(0);
  await it.open();
  await it.tells(1);
  it.asked();
  await it.does(() => it.now().quit());
  assert.deepEqual(it.asked(), [`quit ${CHAT} by bar`]);
  await it.does(() => it.now().forceQuit());
  assert.deepEqual(it.asked(), [`end ${it.bar.start}`]);
});

test("an app with a Quit of its own has none of ours, in each of our languages, and only for an exact one", async () => {
  const it = await start();
  for (const title of ["Quit", "exit", "Quit Chat", "Beenden", "Chat beenden", "Salir", "Quitter Chat", "Esci", "종료", "Sair", "退出 Chat"]) {
    assert.equal(await it.later(0, own(title)), "none", title);
  }
  for (const title of ["Quit All", "Quit Other", "Don’t Quit", "Exit Full Screen", "Close", "Log Out", "Quit…"]) {
    assert.equal(await it.later(0, own(title)), "quit", title);
  }
  for (const more of [{ isDisabled: true }, { isMenu: true }, { mark: "checkmark" }]) {
    assert.equal(await it.later(0, own("Quit", more)), "quit", JSON.stringify(more));
  }
});

test("the row is decided as the menu is first drawn, and what comes later changes nothing", async (t) => {
  const it = await start();
  t.mock.timers.enable({ apis: ["setTimeout"] });
  await it.does(() => it.now().onMenuOpenChange(true));
  assert.equal(it.now().isReady, false);
  await it.does(() => t.mock.timers.tick(100));
  assert.deepEqual([it.now().isReady, it.now().quitRow], [true, "quit"]);
  await it.does(() => it.bar.openings[0](own("Quit")));
  assert.equal(it.now().quitRow, "quit");
  await it.tells(0, false);
  await it.does(() => it.bar.openings[0]({ state: "silent", rows: [] }));
  assert.equal(it.now().quitRow, "quit");
});

test("an app that does not answer has Force Quit: it hangs, or its menu is silent, now or the last time", async (t) => {
  const it = await start(1);
  await it.open();
  assert.deepEqual(it.bar.pings, [CHAT]);
  await it.close();
  await it.tells(1, false);
  assert.equal(await it.later(0), "quitByForce");
  await it.tells(1);
  assert.equal(await it.later(0), "quit");
  assert.equal(await it.later(0, { state: "silent", rows: [] }), "quitByForce");
  t.mock.timers.enable({ apis: ["setTimeout"] });
  await it.does(() => it.now().onMenuOpenChange(true));
  await it.does(() => t.mock.timers.tick(100));
  assert.equal(it.now().quitRow, "quitByForce");
  await it.close();
  assert.equal(await it.later(0), "quit");
});

/** An app with a window whose Quit of ours was chosen. */
async function quitting(t) {
  const it = await start(1);
  await it.open();
  t.mock.timers.enable({ apis: ["setTimeout"] });
  await it.does(() => it.now().quit());
  await it.close();
  it.asked();
  it.after = (ms) => it.does(() => t.mock.timers.tick(ms));
  return it;
}

test("an app that goes on in its icon once its windows have closed is asked to end, five seconds later", async (t) => {
  const it = await quitting(t);
  await it.after(60_000);
  assert.deepEqual(it.asked(), []);
  await it.tells(0);
  await it.after(4999);
  assert.deepEqual(it.asked(), []);
  await it.after(1);
  assert.deepEqual(it.asked(), [`ask ${it.bar.start}`]);
  assert.deepEqual([it.bar.tell.size, it.bar.quits.size], [1, 0]);
});

test("its question is no window closed; said yes to, it is asked to end", async (t) => {
  const it = await quitting(t);
  await it.tells(2);
  await it.after(60_000);
  await it.tells(1);
  await it.tells(0);
  await it.after(5000);
  assert.deepEqual(it.asked(), [`ask ${it.bar.start}`]);
});

test("said no to, it is left, also when its window is closed later", async (t) => {
  for (const word of ["kept", "refused"]) {
    const it = await quitting(t);
    await it.says("kept", "org.example.Other");
    await it.says("kept", CHAT, "dock");
    assert.equal(it.bar.quits.size, 1);
    await it.says(word);
    await it.tells(0);
    await it.after(60_000);
    assert.deepEqual(it.asked(), [], word);
    assert.equal(await it.later(60_000), "quit");
    t.mock.timers.reset();
  }
});

test("one with a window that waits to be shown, or that comes back, or is opened again, is not ended", async (t) => {
  const waits = await quitting(t);
  await waits.tells(0, true, { waitingSince: 1 });
  await waits.after(60_000);
  assert.deepEqual(waits.asked(), []);
  t.mock.timers.reset();
  const back = await quitting(t);
  await back.tells(0);
  await back.after(1000);
  await back.tells(1);
  await back.tells(0);
  await back.after(60_000);
  assert.deepEqual(back.asked(), []);
  t.mock.timers.reset();
  const opened = await quitting(t);
  await opened.does(() => opened.now().open());
  await opened.tells(0);
  await opened.after(60_000);
  assert.deepEqual(opened.asked(), []);
});

test("an app that ended is followed no more", async (t) => {
  const it = await quitting(t);
  await it.tells(0);
  it.bar.runs = [];
  await it.does(() => it.bar.heard.runs());
  assert.equal(it.bar.quits.size, 0);
  await it.after(60_000);
  assert.deepEqual([it.asked(), it.bar.quits.size], [[], 0]);
});

test("one that will not end has Force Quit, until it is opened again", async (t) => {
  const it = await quitting(t);
  it.bar.heeds = "refused";
  await it.tells(0);
  await it.after(5000);
  assert.equal(await it.open(), "quitByForce");
  await it.does(() => it.now().open());
  await it.close();
  assert.equal(await it.open(), "quit");
});

test("a window that stays after our Quit, of an app that answers, is no reason for Force Quit", async () => {
  const it = await start(1);
  await it.open();
  await it.does(() => it.now().quit());
  await it.close();
  await it.says("kept");
  assert.equal(await it.later(60_000), "quit");
  await it.tells(2);
  assert.equal(await it.later(60_000), "quit");
  await it.tells(1, false);
  assert.equal(await it.later(0), "quitByForce");
});

test("a Quit of the app's own that does nothing ends in our Quit, however its item comes and goes", async () => {
  const it = await start();
  await it.open(own("Quit"));
  await it.presses(5);
  assert.equal(await it.later(4999, own("Quit")), "none");
  await it.becomes(2);
  assert.equal(await it.later(1, own("Quit")), "quit");
  await it.goes();
  const again = await start();
  // (A new run of the app, of which no Quit was chosen.)
  assert.equal(await again.later(0, own("Quit")), "none");
});

test("another row of the app's is no Quit", async () => {
  const it = await start();
  await it.open(own("Mute"));
  await it.presses(5);
  assert.equal(await it.later(60_000, own("Mute")), "quit");
});

test("that it could not quit is said, with Force Quit, until a menu that said so has closed", async () => {
  const it = await start();
  it.bar.ends = "refused";
  await it.open();
  await it.does(() => it.now().quit());
  await it.close();
  assert.equal(it.now().hasQuitFailed, true);
  assert.equal(await it.open(), "quitByForce");
  assert.equal(it.now().hasQuitFailed, true);
  await it.close();
  assert.equal(it.now().hasQuitFailed, false);
});

test("a failure that comes while a menu is open changes nothing in it, and is said by the next", async () => {
  const it = await start();
  it.bar.ends = "refused";
  await it.open();
  const { forceQuit } = it.now();
  await it.does(forceQuit);
  assert.deepEqual([it.now().quitRow, it.now().hasQuitFailed], ["quit", false]);
  await it.close();
  assert.equal(it.now().hasQuitFailed, true);
});
