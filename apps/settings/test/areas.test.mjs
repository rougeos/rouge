// The areas of Settings, what each holds, and the window's places: which area and tab a saved page or
// a link lands on, in the window's old and new forms (T3218).
import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { join } from "node:path";
import { after, test } from "node:test";
import { fileURLToPath, pathToFileURL } from "node:url";
import { build } from "esbuild";
import { act, createElement } from "react";

const app = fileURLToPath(new URL("..", import.meta.url));
const root = join(app, "../../build");
await mkdir(root, { recursive: true });
const dir = await mkdtemp(join(root, "settings-areas-"));
after(() => rm(dir, { recursive: true, force: true }));
const bundle = join(dir, "areas.mjs");
await build({
  stdin: {
    contents: `export * from "./areas.ts";
      export { initialsOf } from "./useAccount.ts";
      export { openWindowState, useSettingsWindow } from "./useSettingsWindow.ts";
      export { LiveDb } from "@rouge-kit/live-query";
      export { BUILT_SETTINGS_PAGES } from "@rouge-kit/apps";
      export { runLaunch } from "../../../kit/packages/react/src/launch.ts";
      export { render } from "@rouge-kit/react";`,
    resolveDir: join(app, "src"),
  },
  outfile: bundle,
  platform: "node",
  format: "esm",
  bundle: true,
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
});

globalThis.__kitHost = {
  connect() {},
  apply() {},
  request() { return "null"; },
  dropBytes() {},
};
globalThis.IS_REACT_ACT_ENVIRONMENT = true;
const kit = await import(pathToFileURL(bundle).href);
const { AREA_GROUPS, PAGES, areaOf, destinations, shownPlace, tabOf, tabsOf, titleOfArea, initialsOf,
  openWindowState, useSettingsWindow, LiveDb, BUILT_SETTINGS_PAGES, runLaunch, render } = kit;

const all = AREA_GROUPS.flat();
const ON_LAPTOP = { hasBattery: true, hasBatteryHealth: true, hasDevMode: true, isAccountKnown: true };
const ids = (area, facts) => tabsOf(area, facts).map(tab => tab.id);
const byId = id => all.find(area => area.id === id);

let page;
async function mount(t, usePage) {
  function Read() {
    page = usePage();
    return null;
  }
  await act(async () => render(createElement(Read)));
  t.after(async () => act(async () => render(null)));
}

test("the areas are the approved ones that hold something that works, in the approved order and groups", () => {
  assert.deepEqual(AREA_GROUPS.map(group => group.map(area => String(area.title))), [
    ["Account"], ["Network", "Devices"], ["Appearance", "Sound", "Keyboard & Mouse"], ["Apps", "Privacy"], ["Battery"],
    ["Language & Time"],
  ]);
  // Every page of the window as it was has its area; none is left out and none is listed twice.
  assert.deepEqual([...PAGES].sort(), [
    "account", "appearance", "battery", "bluetooth", "environments", "general", "keyboard", "language", "password",
    "permissions", "sound", "time", "wallpaper", "wifi",
  ]);
  assert.deepEqual(Object.fromEntries(PAGES.map(name => [name, areaOf(name).id])), {
    account: "account", environments: "account", password: "account", wifi: "network", bluetooth: "devices",
    sound: "sound", keyboard: "input", general: "apps", permissions: "privacy", battery: "power",
    appearance: "appearance", wallpaper: "appearance", language: "language", time: "language",
  });
});

test("only an area of several parts has tabs, and only for parts that are there", () => {
  for (const area of all.filter(area => !["account", "appearance", "power", "language"].includes(area.id))) {
    assert.deepEqual(ids(area, ON_LAPTOP), [], area.id);
  }
  assert.deepEqual(ids(byId("appearance"), ON_LAPTOP), ["theme", "wallpaper"]);
  assert.deepEqual(ids(byId("account"), ON_LAPTOP), ["you", "environments"]);
  assert.deepEqual(ids(byId("account"), { ...ON_LAPTOP, hasDevMode: false }), []);
  assert.deepEqual(ids(byId("power"), ON_LAPTOP), ["usage", "health", "sleep"]);
  assert.deepEqual(ids(byId("language"), ON_LAPTOP), ["language", "time"]);
  assert.deepEqual(ids(byId("power"), { ...ON_LAPTOP, hasBatteryHealth: false }), ["usage", "sleep"]);
  const desktop = { ...ON_LAPTOP, hasBattery: false };
  assert.deepEqual(ids(byId("power"), desktop), []);
  assert.equal(String(titleOfArea(byId("power"), desktop)), "Power");
  assert.equal(String(titleOfArea(byId("power"), ON_LAPTOP)), "Battery");
});

test("a part that is not there gives way to the area's first tab", () => {
  const noHealth = { ...ON_LAPTOP, hasBatteryHealth: false };
  assert.deepEqual(shownPlace({ page: "battery", part: "health" }, noHealth), { page: "battery" });
  assert.deepEqual(shownPlace({ page: "battery", part: "health" }, ON_LAPTOP), { page: "battery", part: "health" });
  assert.deepEqual(shownPlace({ page: "battery", part: "sleep" }, { ...ON_LAPTOP, hasBattery: false }), { page: "battery" });
  assert.deepEqual(shownPlace({ page: "environments" }, { ...ON_LAPTOP, hasDevMode: false }), { page: "account" });
  assert.deepEqual(shownPlace({ page: "password" }, noHealth), { page: "password" });
  assert.equal(tabOf({ page: "battery" }), "usage");
  assert.equal(tabOf({ page: "environments" }), "environments");
  assert.equal(tabOf({ page: "password" }), undefined);
});

test("search finds what it found, and leads to the new places", () => {
  const first = (word, facts = ON_LAPTOP) => destinations(facts, "battery")
    .find(one => one.words.some(text => String(text).toLowerCase().includes(word)))?.place;
  // Each word the old sidebar's rows were found by.
  for (const [word, place] of [
    ["general", { page: "general" }], ["open apps again", { page: "general" }], ["power", { page: "battery" }],
    ["charge", { page: "battery" }], ["sleep", { page: "battery", part: "sleep" }], ["health", { page: "battery", part: "health" }],
    ["mute", { page: "sound" }], ["wireless", { page: "wifi" }], ["paired", { page: "bluetooth" }],
    ["input methods", { page: "keyboard" }], ["developer mode", { page: "account" }], ["account", { page: "account" }],
    ["sign in", { page: "password" }], ["change password", { page: "password" }], ["terminal", { page: "environments" }],
    ["microphone", { page: "permissions" }], ["app permissions", { page: "permissions" }],
    ["appearance", { page: "appearance" }], ["theme", { page: "appearance" }], ["dark mode", { page: "appearance" }],
    ["accent", { page: "appearance" }], ["wallpaper", { page: "appearance" }], ["background", { page: "wallpaper" }],
    ["region", { page: "language" }], ["formats", { page: "language" }], ["other languages", { page: "language" }],
    ["time zone", { page: "time" }], ["clock", { page: "time" }],
  ]) {
    const got = first(word);
    assert.deepEqual({ page: got.page, part: got.part }, { part: undefined, ...place }, word);
  }
  assert.equal(first("terminal", { ...ON_LAPTOP, hasDevMode: false }), undefined);
  // With no health figure, or no battery, its word leads to the page that there is.
  assert.deepEqual(first("health", { ...ON_LAPTOP, hasBatteryHealth: false }), { page: "battery", part: undefined });
  assert.deepEqual(first("sleep", { ...ON_LAPTOP, hasBattery: false }), { page: "battery", part: undefined });
  // The account is not listed before its type is known; its password is.
  assert.deepEqual(first("account", { ...ON_LAPTOP, isAccountKnown: false }), { page: "password" });
});

test("initials are the first and last words' first letters", () => {
  for (const [name, initials] of [["Ada Lovelace", "AL"], ["ada", "A"], ["  Jean  de  la Fontaine ", "JF"], ["émile zola", "ÉZ"], ["  ", undefined]]) {
    assert.equal(initialsOf(name), initials, name);
  }
});

// The window as today's Settings (before the areas) wrote and read it.
const OLD_SAVE = `INSERT INTO windows (id, area, width, height) VALUES (1, ?, ?, ?)
  ON CONFLICT(id) DO UPDATE SET area = excluded.area, width = excluded.width, height = excluded.height`;
const OLD_READ = "SELECT area, width, height FROM windows WHERE id = 1";
const OLD_PAGES = ["general", "battery", "sound", "wifi", "bluetooth", "keyboard", "account", "password", "environments", "permissions"];
const OLD_TABLE = "CREATE TABLE windows (id INTEGER PRIMARY KEY, area TEXT NOT NULL, width REAL, height REAL); PRAGMA user_version = 1";

async function oldDatabase(t) {
  const db = await LiveDb.open(":memory:");
  t.after(() => db.raw.close());
  db.raw.exec(OLD_TABLE);
  t.mock.method(LiveDb, "openState", async () => ({ db }));
  return db;
}

test("a window saved by the old Settings opens on the same page", async t => {
  const db = await oldDatabase(t);
  for (const area of OLD_PAGES) {
    db.run(OLD_SAVE, [area, 900, 600], []);
    const saved = await openWindowState();
    assert.deepEqual({ ...saved.place }, { page: area, part: undefined }, area);
    assert.deepEqual(saved.size, { width: 900, height: 600 });
  }
  assert.equal(db.get("PRAGMA user_version").user_version, 1);
});

test("the old Settings reads what the new one wrote, and its save keeps the tab and the sidebar", async t => {
  const db = await oldDatabase(t);
  const saved = await openWindowState();
  await mount(t, () => useSettingsWindow(saved, () => {}));
  await act(async () => page.show({ page: "battery", part: "health" }));
  await act(async () => page.keepSidebar(240));
  assert.ok(OLD_PAGES.includes(db.get(OLD_READ).area));
  db.run(OLD_SAVE, ["battery", 800, 500], []);
  const again = await openWindowState();
  assert.deepEqual({ ...again.place }, { page: "battery", part: "health" });
  assert.equal(again.sidebar, 240);
  assert.deepEqual(again.size, { width: 800, height: 500 });
});

test("the tab is kept over a restart, and a step in has the page that holds it behind it", async t => {
  await oldDatabase(t);
  const saved = await openWindowState();
  await mount(t, () => useSettingsWindow(saved, () => {}));
  await act(async () => page.show({ page: "battery" }));
  await act(async () => page.swap({ page: "battery", part: "sleep" }));
  assert.deepEqual({ ...(await openWindowState()).place }, { page: "battery", part: "sleep" });
  await act(async () => page.show({ page: "password" }));
  const restarted = await openWindowState();
  await mount(t, () => useSettingsWindow(restarted, () => {}));
  assert.equal(page.canGoBack, true);
  await act(async () => page.back());
  assert.deepEqual({ ...page.place }, { page: "account" });
});

test("Back and Forward go through the pages, and a tab is no step to come back from", async t => {
  await mount(t, () => useSettingsWindow(undefined, () => {}));
  assert.equal(page.canGoBack, false);
  // With no saved place, the account.
  assert.equal(page.place.page, "account");
  await act(async () => page.show({ page: "battery" }));
  await act(async () => page.show({ page: "account" }));
  await act(async () => page.swap({ page: "environments" }));
  await act(async () => page.show({ page: "environments", environment: "tools" }));
  await act(async () => page.back());
  assert.deepEqual({ ...page.place }, { page: "environments" });
  await act(async () => page.back());
  assert.equal(page.place.page, "battery");
  await act(async () => page.forward());
  assert.equal(page.place.page, "environments");
});

test("every link lands on the area and tab that hold its page", async t => {
  await mount(t, () => useSettingsWindow(undefined, () => {}));
  const landing = async uri => {
    await act(async () => { runLaunch({ kind: "link", uri }); });
    return [areaOf(page.place.page).id, tabOf(page.place)];
  };
  const want = { battery: ["power", "usage"], sound: ["sound", "only"], wifi: ["network", "only"],
    bluetooth: ["devices", "only"], keyboard: ["input", "only"], account: ["account", "you"],
    environments: ["account", "environments"] };
  for (const name of BUILT_SETTINGS_PAGES) {
    assert.deepEqual(await landing(`rouge-settings:${name}`), want[name], name);
  }
  assert.deepEqual(await landing("rouge-settings:apps?app=com.example.Notes&row=text-size"), ["privacy", "only"]);
  // A link to another page of Settings moves nothing: Default Apps has no page yet.
  await act(async () => page.show({ page: "sound" }));
  for (const uri of ["rouge-settings:apps.defaults?kind=application/pdf", "rouge-settings:storage"]) {
    assert.deepEqual(await landing(uri), ["sound", "only"], uri);
  }
});
