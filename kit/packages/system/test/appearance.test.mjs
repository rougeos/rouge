// The appearance settings as an app gets them and changes them (src/sources.ts), with a stand-in
// helper (fakeHelper.mjs): what is not set is undefined, a write names one key, and undefined goes
// to the helper as null. What the helper does with the file is desktop/system/tests/appearance.py's.
import { after, test } from "node:test";
import assert from "node:assert/strict";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { setTimeout as sleep } from "node:timers/promises";

const here = dirname(fileURLToPath(import.meta.url));
const dir = mkdtempSync(join(tmpdir(), "kit-appearance-test-"));
after(() => rmSync(dir, { recursive: true, force: true }));
process.env.KIT_SYSTEM_HELPER = join(here, "fakeHelper.mjs");
process.env.FAKE_HELPER_PLAN = join(dir, "plan.json");
process.env.FAKE_HELPER_LOG = join(dir, "log.txt");
writeFileSync(process.env.FAKE_HELPER_LOG, "");
writeFileSync(process.env.FAKE_HELPER_PLAN, JSON.stringify({ appearance: {
  lines: [{ protocol: 1, family: "appearance" }, { source: "appearance.settings", state: "value", value: { colorScheme: "dark", accentColor: "#aa0000", contrast: "very" } }],
  then: "wait",
}, keyboard: {
  lines: [{ protocol: 1, family: "keyboard" }, { source: "keyboard.settings", state: "value", value: { shortcutKey: "alt" } }],
  then: "wait",
}, wallpaper: {
  lines: [{ protocol: 1, family: "wallpaper" }, { source: "wallpaper.settings", state: "value", value: { picture: "/home/ann/config/desktop/wallpapers/18a5", choice: "picture" } }],
  then: "wait",
}, reopen: {
  lines: [{ protocol: 1, family: "reopen" }, { source: "reopen.settings", state: "value", value: { isReopeningApps: "no" } }],
  then: "wait",
}, network: {
  lines: [{ protocol: 1, family: "network" },
    { source: "network.settings", state: "value", value: { isSignInCheckOn: false } },
    { source: "network.settings", state: "unknown" },
    { source: "network.settings", state: "value", value: {} }],
  then: "wait",
} }));

const { current, watch, write } = await import("../src/family.ts");
const { appearance, appReopening, keyboard, networkSettings, wallpaper } = await import("../src/sources.ts");

test("what is not set is undefined, and a write names one key, with null for the default", async (t) => {
  const stop = watch(appearance.settings, () => {});
  // Also when the test fails: a watch left behind keeps the stand-in, and the test's process, running.
  t.after(stop);
  const end = Date.now() + 60_000;
  while (current(appearance.settings).kind !== "value" && Date.now() < end) await sleep(10);
  assert.deepEqual(current(appearance.settings).value,
    { colorScheme: "dark", accentColor: "#aa0000", accentFollowsWallpaper: undefined, contrast: undefined, isMotionReduced: undefined, isColoringOtherApps: undefined });
  assert.deepEqual(await write(appearance.settings, { isMotionReduced: true }), { kind: "done" });
  assert.deepEqual(await write(appearance.settings, { colorScheme: undefined }), { kind: "done" });
  // The stand-in changes the keys that are written, and keeps the rest.
  while (current(appearance.settings).value.colorScheme !== undefined && Date.now() < end) await sleep(10);
  assert.deepEqual(Object.entries(current(appearance.settings).value).filter(([, set]) => set !== undefined),
    [["accentColor", "#aa0000"], ["isMotionReduced", true]]);
  const written = readFileSync(process.env.FAKE_HELPER_LOG, "utf8").split("\n").filter((line) => line.startsWith("appearance write "));
  assert.deepEqual(written, ['appearance write {"isMotionReduced":true}', 'appearance write {"colorScheme":null}']);
  stop();
  // The stand-in has ended before the folder it writes to is removed.
  while (!readFileSync(process.env.FAKE_HELPER_LOG, "utf8").includes("appearance ended\n") && Date.now() < end) await sleep(10);
});

test("the key for shortcuts: a word not understood is not set, and undefined goes as null", async (t) => {
  const stop = watch(keyboard.settings, () => {});
  t.after(stop);
  const end = Date.now() + 60_000;
  while (current(keyboard.settings).kind !== "value" && Date.now() < end) await sleep(10);
  assert.deepEqual(current(keyboard.settings).value, { shortcutKey: undefined, methods: [], isForgettingWords: false });
  assert.deepEqual(await write(keyboard.settings, { shortcutKey: "control" }), { kind: "done" });
  assert.deepEqual(await write(keyboard.settings, { shortcutKey: undefined }), { kind: "done" });
  assert.deepEqual(await write(keyboard.settings, { methods: [{ typing: "korean" }] }), { kind: "done" });
  while (current(keyboard.settings).value.methods.length === 0 && Date.now() < end) await sleep(10);
  assert.deepEqual(current(keyboard.settings).value, { shortcutKey: undefined, methods: [{ typing: "korean" }], isForgettingWords: false });
  const written = readFileSync(process.env.FAKE_HELPER_LOG, "utf8").split("\n").filter((line) => line.startsWith("keyboard write "));
  assert.deepEqual(written, ['keyboard write {"shortcutKey":"control"}', 'keyboard write {"shortcutKey":null}', 'keyboard write {"methods":[{"typing":"korean"}]}']);
  stop();
  while (!readFileSync(process.env.FAKE_HELPER_LOG, "utf8").includes("keyboard ended\n") && Date.now() < end) await sleep(10);
});

test("opening apps again: a value not understood is not set, and undefined goes as null", async (t) => {
  const stop = watch(appReopening.settings, () => {});
  t.after(stop);
  const end = Date.now() + 60_000;
  while (current(appReopening.settings).kind !== "value" && Date.now() < end) await sleep(10);
  assert.deepEqual(current(appReopening.settings).value, { isReopeningApps: undefined });
  assert.deepEqual(await write(appReopening.settings, { isReopeningApps: false }), { kind: "done" });
  while (current(appReopening.settings).value.isReopeningApps !== false && Date.now() < end) await sleep(10);
  assert.deepEqual(current(appReopening.settings).value, { isReopeningApps: false });
  assert.deepEqual(await write(appReopening.settings, { isReopeningApps: undefined }), { kind: "done" });
  const written = readFileSync(process.env.FAKE_HELPER_LOG, "utf8").split("\n").filter((line) => line.startsWith("reopen write "));
  assert.deepEqual(written, ['reopen write {"isReopeningApps":false}', 'reopen write {"isReopeningApps":null}']);
  stop();
  while (!readFileSync(process.env.FAKE_HELPER_LOG, "utf8").includes("reopen ended\n") && Date.now() < end) await sleep(10);
});

test("the wallpaper: a path goes as text or as its bytes, and undefined as null", async (t) => {
  const stop = watch(wallpaper.settings, () => {});
  t.after(stop);
  const end = Date.now() + 60_000;
  while (current(wallpaper.settings).kind !== "value" && Date.now() < end) await sleep(10);
  assert.deepEqual(current(wallpaper.settings).value, { picture: "/home/ann/config/desktop/wallpapers/18a5", choice: "picture" });
  assert.deepEqual(await write(wallpaper.settings, { picture: "/media/a stick/beach.jpg" }), { kind: "done" });
  assert.deepEqual(await write(wallpaper.settings, { picture: Uint8Array.of(47, 255) }), { kind: "done" });
  assert.deepEqual(await write(wallpaper.settings, { picture: undefined }), { kind: "done" });
  while (current(wallpaper.settings).value.picture !== undefined && Date.now() < end) await sleep(10);
  assert.deepEqual(current(wallpaper.settings).value, { picture: undefined, choice: undefined });
  const written = readFileSync(process.env.FAKE_HELPER_LOG, "utf8").split("\n").filter((line) => line.startsWith("wallpaper write "));
  assert.deepEqual(written, ['wallpaper write {"picture":"/media/a stick/beach.jpg"}', 'wallpaper write {"picture":[47,255]}', 'wallpaper write {"picture":null}']);
  stop();
  while (!readFileSync(process.env.FAKE_HELPER_LOG, "utf8").includes("wallpaper ended\n") && Date.now() < end) await sleep(10);
});

test("the sign-in choice: not known drops the last value, and no choice reads as on", async (t) => {
  const seen = [];
  const stop = watch(networkSettings, () => seen.push(current(networkSettings)));
  t.after(stop);
  const end = Date.now() + 60_000;
  while (seen.length < 3 && Date.now() < end) await sleep(10);
  assert.deepEqual(seen, [
    { kind: "value", value: { isSignInCheckOn: false } },
    { kind: "unknown" },
    { kind: "value", value: { isSignInCheckOn: true } },
  ]);
  assert.deepEqual(await write(networkSettings, { isSignInCheckOn: false }), { kind: "done" });
  const written = readFileSync(process.env.FAKE_HELPER_LOG, "utf8").split("\n").filter((line) => line.startsWith("network write "));
  assert.deepEqual(written, ['network write {"isSignInCheckOn":false}']);
  stop();
  while (!readFileSync(process.env.FAKE_HELPER_LOG, "utf8").includes("network ended\n") && Date.now() < end) await sleep(10);
});
