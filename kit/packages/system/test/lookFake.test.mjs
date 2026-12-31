// The stand-in for the accent and the wallpaper (src/testing.ts): an accent that follows the
// wallpaper goes with it, and a choice by hand ends that. What the helper does is
// desktop/system/tests/accent.py's.
import { test } from "node:test";
import assert from "node:assert/strict";
import { setTimeout as sleep } from "node:timers/promises";

const { current, watch, write } = await import("../src/family.ts");
const { appearance, wallpaper } = await import("../src/sources.ts");
const { startFakeComputer } = await import("../src/testing.ts");

async function until(is) {
  const end = Date.now() + 60_000;
  while (!is() && Date.now() < end) await sleep(10);
  assert.ok(is());
}
const look = () => {
  const { accentColor, accentFollowsWallpaper } = current(appearance.settings).value;
  return [accentFollowsWallpaper, accentColor];
};

test("the accent follows the wallpaper until one is chosen by hand", async (t) => {
  const fake = await startFakeComputer({ pictureAccents: { "/p/Sunset.webp": "#db6639", "/p/Glacier.webp": "#368ad8" } });
  t.after(() => fake.stop());
  const stops = [watch(appearance.settings, () => {}), watch(wallpaper.settings, () => {})];
  t.after(() => stops.forEach((stop) => stop()));
  await until(() => current(appearance.settings).kind === "value" && current(wallpaper.settings).kind === "value");
  assert.deepEqual(current(wallpaper.settings).value, { picture: undefined, choice: undefined });
  assert.deepEqual(look(), [undefined, undefined]);
  assert.deepEqual(await write(wallpaper.settings, { picture: "/p/Sunset.webp" }), { kind: "done" });
  assert.deepEqual(await write(appearance.settings, { accentFollowsWallpaper: true }), { kind: "done" });
  await until(() => look()[1] === "#db6639");
  assert.deepEqual(await write(wallpaper.settings, { picture: "/p/Glacier.webp" }), { kind: "done" });
  await until(() => look()[1] === "#368ad8");
  assert.deepEqual(await write(appearance.settings, { accentColor: "#368ad8" }), { kind: "done" });
  await until(() => look()[0] === false);
  assert.deepEqual(await write(wallpaper.settings, { picture: "/p/Sunset.webp" }), { kind: "done" });
  await until(() => current(wallpaper.settings).value.picture === "/p/Sunset.webp");
  assert.deepEqual(look(), [false, "#368ad8"]);
  assert.deepEqual(await write(wallpaper.settings, { picture: undefined }), { kind: "done" });
  await until(() => current(wallpaper.settings).value.choice === "gradient");
  await fake.set({ result: "refused" });
  assert.equal((await write(appearance.settings, { accentFollowsWallpaper: true })).kind, "refused");
  assert.deepEqual(look(), [false, "#368ad8"]);
  assert.deepEqual(fake.writes().map((w) => w.question), ["wallpaper", "appearance", "wallpaper", "appearance", "wallpaper", "wallpaper", "appearance"]);
});
