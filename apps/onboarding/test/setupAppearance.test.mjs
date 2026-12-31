import assert from "node:assert/strict";
import { copyFile, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { setTimeout as sleep } from "node:timers/promises";
import { act, createElement } from "react";
import { startFakeComputer } from "@rouge-kit/system/testing";
import { ids, render, send, useSetupAppearance, Window } from "./setupHost.mjs";

const sunset = "/pictures/Sunset.webp";
const glacier = "/pictures/Glacier.webp";
const pictureAccents = { [sunset]: "#db6639", [glacier]: "#368ad8" };

async function until(test) {
  const end = performance.now() + 4000;
  while (!test()) {
    assert.ok(performance.now() < end, "appearance reading timed out");
    await act(async () => sleep(5));
  }
}

async function open(t, initial = {}, directory = "/pictures") {
  const fake = await startFakeComputer({ pictureAccents, ...initial });
  const page = {
    ...fake,
    async reopen() {
      await act(async () => render(null));
      await act(async () => render(createElement(Read)));
      await until(() => page.view.isAvailable);
    },
    async press(action, early) {
      page.action = action;
      await act(async () => send({ t: "press", id: ids.get("choice"), early }));
      await until(() => !page.view.isSaving);
      return page.result;
    },
  };
  function Read() {
    page.view = useSetupAppearance(directory);
    return createElement(Window, { title: "Test", onClose() {} },
      createElement("view", { testID: "choice", onPress: () => {
        page.result = page.action(page.view);
      } }));
  }
  t.after(async () => {
    await act(async () => render(null));
    await fake.stop();
  });
  await page.reopen();
  return page;
}

const finish = view => view.confirm(new AbortController().signal);

test("mount and early presses save nothing, Finish saves just the missing defaults once", async t => {
  const page = await open(t);
  assert.equal(page.view.theme, "automatic");
  assert.equal(page.view.wallpaper, "Sunset");
  assert.equal(page.view.isMatching, true);
  assert.equal(await page.press(finish, "repeat"), false);
  assert.deepEqual(page.writes(), []);
  let again;
  assert.equal(await page.press(view => {
    const first = finish(view);
    again = finish(view);
    view.onTheme("dark");
    return first;
  }), true);
  assert.equal(await again, false);
  assert.deepEqual(page.writes(), [
    { question: "wallpaper", value: { picture: sunset } },
    { question: "appearance", value: { accentFollowsWallpaper: true } },
  ]);
  assert.equal(page.view.accent, pictureAccents[sunset]);
  await page.reopen();
  assert.equal(await page.press(finish), true);
  assert.equal(page.writes().length, 2);
});

test("changing wallpaper updates a matched color and preserves a manual one across restart", async t => {
  const page = await open(t);
  const old = page.view;
  await page.press(view => view.onTheme("light"));
  await page.press(() => old.onTheme("dark"));
  assert.equal(page.writes().length, 1);
  await page.press(view => view.onAccent(undefined));
  await page.press(view => view.onWallpaper("Glacier"));
  await until(() => page.view.accent === pictureAccents[glacier]);
  await page.press(view => view.onAccent(pictureAccents[glacier]));
  assert.equal(page.view.isMatching, false);
  for (const name of ["Spectrum", "Fog", "Night", "Sunset"]) {
    await page.press(view => view.onWallpaper(name));
    assert.equal(page.view.wallpaper, name);
  }
  await page.reopen();
  assert.equal(page.view.theme, "light");
  assert.equal(page.view.isMatching, false);
  assert.equal(page.view.accent, pictureAccents[glacier]);
  await page.press(view => view.onTheme("automatic"));
  await page.reopen();
  assert.equal(page.view.theme, "automatic");
  assert.equal(await page.press(finish), true);
  assert.equal(page.writes().length, 9);
});

test("a desktop copy, legacy manual accent and explicit gradient survive Finish", async t => {
  const picture = "/desktop/wallpapers/0123456789abcdef";
  const page = await open(t, {
    appearance: { colorScheme: "dark", accentColor: pictureAccents[sunset] },
    wallpaper: { choice: "picture", picture },
  });
  await until(() => page.view.wallpaper === "current");
  assert.equal(page.view.picture, picture);
  assert.equal(page.view.theme, "dark");
  assert.equal(page.view.isMatching, false);
  assert.equal(await page.press(finish), true);
  await act(async () => page.set({ wallpaper: { choice: "gradient" }, appearance: { accentFollowsWallpaper: false } }));
  await until(() => page.view.wallpaper === "gradient" && !page.view.accent);
  assert.equal(page.view.picture, undefined);
  assert.equal(page.view.isMatching, false);
  assert.equal(await page.press(finish), true);
  assert.deepEqual(page.writes(), []);
});

test("a renamed copy of a built-in picture restores its tile, but size or accent alone cannot select it", async t => {
  const directory = join(import.meta.dirname, "../wallpapers");
  const saved = await mkdtemp(join(tmpdir(), "setup-picture-"));
  t.after(() => rm(saved, { recursive: true, force: true }));
  const picture = join(saved, "0123456789abcdef");
  const source = join(directory, "Glacier.webp");
  await copyFile(source, picture);
  const page = await open(t, {
    appearance: { accentColor: pictureAccents[sunset] },
    wallpaper: { choice: "picture", picture },
  }, directory);
  await until(() => page.view.wallpaper === "Glacier");
  assert.equal(page.view.picture, picture);
  assert.equal(page.view.accent, pictureAccents[sunset]);
  await page.reopen();
  await until(() => page.view.wallpaper === "Glacier");
  const other = join(saved, "fedcba9876543210");
  const bytes = await readFile(source);
  bytes[bytes.length - 1] ^= 1;
  await writeFile(other, bytes);
  await page.set({ wallpaper: { choice: "picture", picture: other } });
  await until(() => page.view.picture === other && page.view.wallpaper === "current");
  assert.equal(await page.press(finish), true);
  assert.deepEqual(page.writes(), []);
});

test("a refused explicit choice blocks Finish until reselected, even after another edit", async t => {
  const page = await open(t, { result: "refused" });
  await page.press(view => view.onTheme("dark"));
  assert.equal(page.view.failure, "refused");
  await page.set({ result: "done" });
  await page.press(view => view.onWallpaper("Night"));
  assert.equal(page.view.failedChoice, "theme");
  assert.equal(page.view.failure, "refused");
  assert.equal(await page.press(finish), false);
  assert.equal(page.writes().length, 2);
  await page.press(view => view.onTheme("dark"));
  assert.equal(page.view.canConfirm, true);
  await page.reopen();
  assert.equal(page.view.theme, "dark");
  assert.equal(page.view.wallpaper, "Night");
  assert.equal(await page.press(finish), true);
  assert.equal(page.writes().length, 4);
});

test("interrupt after the first save, then require a fresh press for a lost reply", async t => {
  const page = await open(t);
  assert.equal(await page.press(view => {
    const call = new AbortController();
    const result = view.confirm(call.signal);
    call.abort();
    return result;
  }), false);
  assert.equal(page.writes().length, 1);
  await page.reopen();
  await page.set({ result: "unknown" });
  assert.equal(await page.press(finish), false);
  assert.equal(page.view.failure, "unknown");
  await page.set({ result: "done" });
  assert.equal(await page.press(finish), true);
  assert.deepEqual(page.writes().map(edit => edit.question), ["wallpaper", "appearance", "appearance"]);
});

test("an unavailable picture service stops Finish before Match Wallpaper", async t => {
  const page = await open(t, { result: "unavailable" });
  assert.equal(await page.press(finish), false);
  assert.equal(page.view.failure, "unavailable");
  assert.deepEqual(page.writes(), [{ question: "wallpaper", value: { picture: sunset } }]);
  await page.set({ result: "done" });
  await page.reopen();
  assert.equal(page.writes().length, 1);
  assert.equal(await page.press(finish), true);
  assert.equal(page.writes().length, 3);
});
