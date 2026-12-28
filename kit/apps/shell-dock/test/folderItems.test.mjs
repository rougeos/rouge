// What a folder of the dock holds, the newest first, and that a change is told (T774).
import assert from "node:assert/strict";
import { chmodSync, linkSync, mkdirSync, mkdtempSync, renameSync, rmSync, symlinkSync, unlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test from "node:test";
import { setTimeout as sleep } from "node:timers/promises";
import { followFolder, MOST_ITEMS } from "../src/folderItems.ts";
import { threadsMade } from "./threadsMade.mjs";

/** A folder of its own, followed: `last()` is what was told last. */
async function followed(t, fill = () => {}) {
  const root = mkdtempSync(join(tmpdir(), "kit-dock-folder-"));
  const path = join(root, "Downloads");
  mkdirSync(path);
  await fill(path);
  const told = [];
  const folder = followFolder(path, reading => told.push(reading));
  t.after(() => {
    folder.end();
    rmSync(root, { recursive: true, force: true });
  });
  const until = async is => {
    for (const end = Date.now() + 5000; Date.now() < end; await sleep(20)) {
      if (told.length > 0 && is(told.at(-1))) return told.at(-1);
    }
    assert.fail(`not told within 5 s; the last was ${JSON.stringify(told.at(-1))?.slice(0, 400)}`);
  };
  return { root, path, told, until };
}

const names = reading => reading.items.map(({ name }) => name);
const holds = (...wanted) => reading => reading.kind === "read" && JSON.stringify(names(reading)) === JSON.stringify(wanted);

test("the newest first, with folders and links among them, and nothing that is hidden", async t => {
  const { until } = await followed(t, async path => {
    writeFileSync(join(path, "old.txt"), "");
    await sleep(15);
    mkdirSync(join(path, "Album"));
    await sleep(15);
    symlinkSync(join(path, "Album"), join(path, "link"));
    await sleep(15);
    symlinkSync("nowhere", join(path, "lost"));
    writeFileSync(join(path, ".hidden"), "");
  });
  const { count, items } = await until(holds("lost", "link", "Album", "old.txt"));
  assert.equal(count, 4);
  assert.deepEqual(items.map(({ isFolder }) => isFolder), [false, true, true, false]);
});

test("a file that comes, is renamed and goes is told, and keeps its id through the rename", async t => {
  const { path, until } = await followed(t);
  await until(holds());
  writeFileSync(join(path, "a.part"), "x");
  const [before] = (await until(holds("a.part"))).items;
  renameSync(join(path, "a.part"), join(path, "a"));
  const [after] = (await until(holds("a"))).items;
  assert.equal(after.id, before.id);
  unlinkSync(join(path, "a"));
  await until(holds());
});

test("two names of one file are two items", async t => {
  const { until } = await followed(t, path => {
    writeFileSync(join(path, "one"), "");
    linkSync(join(path, "one"), join(path, "two"));
  });
  const { items } = await until(reading => reading.count === 2);
  assert.equal(new Set(items.map(({ id }) => id)).size, 2);
});

test("more than a card holds: the newest of them, and the count of all", async t => {
  const { until } = await followed(t, async path => {
    for (let i = 0; i < MOST_ITEMS + 5; i++) writeFileSync(join(path, `f${i}`), "");
    await sleep(20);
    writeFileSync(join(path, "last"), "");
  });
  const { count, items } = await until(({ kind }) => kind === "read");
  assert.equal(count, MOST_ITEMS + 6);
  assert.equal(items.length, MOST_ITEMS);
  assert.equal(items[0].name, "last");
});

test("a name with a line break is itself", async t => {
  const { until } = await followed(t, path => writeFileSync(join(path, "a\nb"), ""));
  await until(holds("a\nb"));
});

test("a name that is no text is its bytes", { skip: process.platform !== "linux" && "this disk takes no such name" }, async t => {
  const name = Buffer.from([0x61, 0xff, 0x62]);
  const { until } = await followed(t, path => writeFileSync(Buffer.concat([Buffer.from(`${path}/`), name]), ""));
  const { items } = await until(({ kind }) => kind === "read");
  assert.deepEqual(Buffer.from(items[0].name), name);
});

test("a folder that goes is missing, and another one in its place is followed", async t => {
  const { path, until } = await followed(t);
  await until(holds());
  renameSync(path, `${path}-old`);
  mkdirSync(path);
  writeFileSync(join(path, "new"), "");
  await until(holds("new"));
  writeFileSync(join(path, "newer"), "");
  await until(({ count }) => count === 2);
  rmSync(path, { recursive: true });
  await until(({ kind }) => kind === "missing");
});

test("a folder that may not be read says so", { skip: process.getuid() === 0 && "root reads everything" }, async t => {
  const { path, until } = await followed(t);
  await until(holds());
  chmodSync(path, 0);
  try {
    await until(({ kind }) => kind === "unreadable");
  } finally {
    chmodSync(path, 0o700);
  }
});

test("many changes at once are read together", async t => {
  const { path, told, until } = await followed(t);
  await until(holds());
  const before = told.length;
  for (let i = 0; i < 300; i++) {
    writeFileSync(join(path, `f${i}`), "");
    if (i % 30 === 0) await sleep(10);
  }
  await until(({ count }) => count === 300);
  assert.ok(told.length - before <= 4, `${told.length - before} readings`);
});

test("a folder is watched only after the reader has looked at it", async t => {
  const fs = process.getBuiltinModule("node:fs"), did = [];
  const { watch } = fs;
  t.mock.method(fs, "watch", (...given) => {
    did.push("watched");
    return watch(...given);
  });
  const root = mkdtempSync(join(tmpdir(), "kit-dock-folder-"));
  const folder = followFolder(root, () => did.push("told"));
  t.after(() => {
    folder.end();
    rmSync(root, { recursive: true, force: true });
  });
  assert.deepEqual(did, [], "nothing on the caller's own thread");
  await sleep(1500);
  assert.deepEqual(did.slice(0, 3), ["watched", "told", "told"]);
});

test("a folder that takes long to read is read less often, and its last change is told all the same", async t => {
  await sleep(5500); // The reader of the tests before is over then.
  const made = threadsMade(t);
  const { path, until } = await followed(t);
  await until(holds());
  const { postMessage } = made[0];
  let readings = 0;
  made[0].postMessage = function (...given) {
    readings += 1;
    setTimeout(() => postMessage.apply(this, given), 400);
  };
  const end = performance.now() + 5000;
  for (let i = 0; performance.now() < end; i += 1) {
    writeFileSync(join(path, `file ${i % 50}`), `${i}`);
    await sleep(20);
  }
  assert.ok(readings >= 2 && readings <= 4, `${readings} readings of 400 ms in 5 s`);
  writeFileSync(join(path, "last"), "");
  await until(({ items }) => items?.some(({ name }) => name === "last"));
});
