// What a folder of the dock holds, the newest first, and that a change is told (T774).
import assert from "node:assert/strict";
import { chmodSync, linkSync, lstatSync, mkdirSync, mkdtempSync, realpathSync, renameSync, rmdirSync, rmSync, symlinkSync, unlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test, { after } from "node:test";
import { setTimeout as sleep } from "node:timers/promises";
import { followFolder, MOST_ITEMS } from "../src/folderItems.ts";
import { readerTraced, threadsMade } from "./threadsMade.mjs";

const inHome = "Work/2026/Photos";

const roots = [];

function newRoot() {
  const root = mkdtempSync(join(realpathSync(tmpdir()), "kit-dock-folder-"));
  roots.push(root);
  return root;
}

after(async () => {
  await sleep(300); // The reader's last trace is written then.
  for (const root of roots) {
    rmSync(root, { recursive: true, force: true });
    rmSync(`${root}.trace`, { force: true });
  }
});

/** A folder of its own, followed: `told` is all that was told of it. */
async function followed(t, fill = () => {}, { below, root = newRoot() } = {}) {
  const path = below ? join(root, below) : join(root, "Downloads");
  mkdirSync(path, { recursive: true });
  await fill(path);
  const told = [];
  const folder = followFolder(path, reading => told.push(reading), below && root);
  t.after(() => folder.end());
  const until = async is => {
    for (const end = Date.now() + 5000; Date.now() < end; await sleep(20)) {
      if (told.length > 0 && is(told.at(-1))) {
        // A Mac's watch begins some time after it was asked for, and says nothing of what changed before.
        if (process.platform === "darwin") await sleep(300);
        return told.at(-1);
      }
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

test("a link is what it leads to, however it does", async t => {
  const { until } = await followed(t, async path => {
    mkdirSync(join(path, "Album"));
    writeFileSync(join(path, "file"), "");
    for (const [name, to] of [["2nd", "1st"], ["1st", "../Downloads/./Album//"], ["to file", "file"], ["through file", "file/.."], ["loop", "loop"], ["out", "/"], ["lost", "none/.."]]) {
      symlinkSync(to, join(path, name));
    }
  });
  const { items } = await until(({ kind }) => kind === "read");
  assert.deepEqual(items.filter(({ isFolder }) => isFolder).map(({ name }) => name).sort(), ["1st", "2nd", "Album", "out"]);
});

test("a link whose way has too many names is no folder", async t => {
  // Each goes in and out of a folder a hundred times and to the next: the way of the first has 30 times that.
  const { until } = await followed(t, path => {
    mkdirSync(join(path, "a"));
    for (let i = 1; i <= 30; i++) symlinkSync(`${"a/../".repeat(100)}${i === 30 ? "a" : i + 1}`, join(path, `${i}`));
  });
  const { items } = await until(({ kind }) => kind === "read");
  assert.deepEqual(items.filter(({ isFolder }) => isFolder).map(({ name }) => name).sort(), ["27", "28", "29", "30", "a"]);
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
    for (let i = 0; i < 500; i++) writeFileSync(join(path, `old ${i}`), "");
    await sleep(20);
    for (let i = 0; i < MOST_ITEMS - 1; i++) writeFileSync(join(path, `new ${i}`), "");
    await sleep(20);
    writeFileSync(join(path, "last"), "");
  });
  const { count, items } = await until(({ kind }) => kind === "read");
  assert.equal(count, 500 + MOST_ITEMS);
  assert.equal(items.length, MOST_ITEMS);
  assert.equal(items[0].name, "last");
  assert.deepEqual(items.slice(1).filter(({ name }) => !name.startsWith("new ")), []);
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

test("a folder that is moved away, by itself or with one over it, is missing until it is back", async t => {
  const { root, path, until } = await followed(t, path => writeFileSync(join(path, "one"), ""), { below: inHome });
  await until(holds("one"));
  for (const [there, away] of [[path, `${path}-old`], [join(root, "Work"), join(root, "Later")], [join(root, "Work", "2026"), join(root, "2026")]]) {
    renameSync(there, away);
    await until(({ kind }) => kind === "missing");
    renameSync(away, there);
    await until(holds("one"));
  }
  // It is still followed itself.
  writeFileSync(join(path, "two"), "");
  await until(({ count }) => count === 2);
  // All of it is made anew, from the top on.
  rmSync(join(root, "Work"), { recursive: true });
  await until(({ kind }) => kind === "missing");
  mkdirSync(join(root, "Work"));
  await sleep(700);
  mkdirSync(path, { recursive: true });
  writeFileSync(join(path, "three"), "");
  await until(holds("three"));
});

test("one that takes its place before it was first read is followed itself", async t => {
  const { path, until } = await followed(t, () => {}, { below: inHome });
  // At once: the watches are on the first one, and it was not read yet.
  renameSync(path, `${path}-old`);
  mkdirSync(path);
  await until(holds());
  await sleep(1500);
  writeFileSync(join(path, "one"), "");
  await until(holds("one"));
});

test("one that is made anew at once is followed, also when the disk gives it the number of the last", async t => {
  const { path, until } = await followed(t, () => {}, { below: inHome });
  await until(holds());
  await sleep(1200);
  const { ino } = lstatSync(path);
  rmdirSync(path);
  mkdirSync(path);
  t.diagnostic(lstatSync(path).ino === ino ? "the same number" : "another number: this disk does not show it");
  await sleep(1500);
  writeFileSync(join(path, "one"), "");
  await until(holds("one"));
});

test("a reader that ends by itself holds nothing up", async t => {
  await sleep(300); // The one of the test before is over then.
  const made = threadsMade(t);
  const { path, until } = await followed(t);
  await until(holds());
  assert.equal(made.length, 1);
  await made[0].terminate();
  await until(({ kind }) => kind === "unreadable");
  writeFileSync(join(path, "one"), "");
  await until(holds("one"));
});

test("a link in its place, or over it, is no folder", async t => {
  const { root, path, until } = await followed(t, () => {}, { below: inHome });
  await until(holds());
  for (const folder of [path, join(root, "Work")]) {
    renameSync(folder, join(root, "real"));
    symlinkSync(join(root, "real"), folder);
    await until(({ kind }) => kind === "missing");
    unlinkSync(folder);
    renameSync(join(root, "real"), folder);
    await until(holds());
  }
});

test("what is mounted from elsewhere is not looked at, nor watched", { skip: process.platform !== "linux" && "a Linux list" }, async t => {
  // (No disk of this computer is mounted at /dev/pts. What is there answers; a server that is gone would not.)
  const root = newRoot(), home = join(root, "home"), { did } = await readerTraced(t, root);
  const follow = (path, top) => new Promise(resolve => {
    const folder = followFolder(path, reading => {
      folder.end();
      resolve(reading);
    }, top);
  });
  assert.deepEqual(await follow("/dev/pts", "/dev"), { kind: "missing" });
  const { items } = await follow("/dev", "/dev");
  assert.deepEqual(items.filter(({ name }) => name === "pts").map(({ isFolder, changedMs }) => [isFolder, changedMs]), [[true, 0]], "in a folder it is one more, as far as is known");
  // The person's Home may lead there by a link, and the system lists where it leads.
  symlinkSync("/dev", home);
  assert.deepEqual(await follow(`${home}/pts`, home), { kind: "missing" });
  assert.deepEqual((await follow(home, home)).items.find(({ name }) => name === "pts")?.changedMs, 0);
  // A link there, by way of others.
  for (const [name, to] of [["far", "near/pts/0"], ["near", "again"], ["again", "/dev"]]) {
    symlinkSync(to, join(root, name));
  }
  assert.deepEqual((await follow(root, root)).items.map(({ name, isFolder }) => [name, isFolder]).sort(), [["again", true], ["far", true], ["home", true], ["near", true]]);
  assert.deepEqual(did().filter(([, path]) => /\/pts(\/|$)/.test(path)), []);
  assert.deepEqual(did().filter(([call]) => call === "statSync").map(([, path]) => path).filter(path => ![root, home, "/dev"].includes(path)), [], "no link is followed but the top");
});

test("a folder that may not be read says so", { skip: process.getuid() === 0 && "root reads everything" }, async t => {
  const { path, until } = await followed(t, () => {}, { below: inHome });
  await until(holds());
  writeFileSync(join(path, "one"), "");
  // Nothing at all, and the names without what they are.
  for (const mode of [0, 0o400]) {
    chmodSync(path, mode);
    try {
      await until(({ kind }) => kind === "unreadable");
    } finally {
      chmodSync(path, 0o700);
    }
    await until(holds("one"));
  }
});

test("many changes at once are read together, and are one event for each reading", async t => {
  const root = newRoot(), { count } = await readerTraced(t, root);
  const { path, told, until } = await followed(t, () => {}, { root });
  await until(holds());
  const before = told.length;
  for (let i = 0; i < 300; i++) {
    writeFileSync(join(path, `f${i}`), "");
    if (i % 30 === 0) await sleep(10);
  }
  await until(({ count }) => count === 300);
  assert.ok(told.length - before <= 4, `${told.length - before} readings`);
  const events = count("event", path), readings = count("opendirSync", path);
  assert.ok(events >= 1 && events <= readings, `${events} events, ${readings} readings`);
});

test("each folder is watched once for all, in the reader's thread and after a look at it", async t => {
  const own = t.mock.method(process.getBuiltinModule("node:fs"), "watch");
  const root = newRoot(), { did, watched } = await readerTraced(t, root);
  const work = join(root, "Work"), paths = [work, join(work, "one"), join(work, "two"), join(work, "two", "three")];
  mkdirSync(paths[3], { recursive: true });
  mkdirSync(paths[1]);
  let told = [];
  const folders = paths.map(path => followFolder(path, () => told.push(path), root));
  t.after(() => folders.forEach(folder => folder.end()));
  await sleep(1500);
  assert.deepEqual(paths.filter(path => !told.includes(path)), []);
  assert.deepEqual(watched(), Object.fromEntries([root, ...paths].map(path => [path, 1])));
  const calls = did();
  calls.forEach(([call, path], i) => assert.ok(call !== "watch" || (calls[i - 1][0].endsWith("statSync") && calls[i - 1][1] === path), `${path} was watched without a look at it`));

  // What changes on the way to one is no change in it.
  told = [];
  writeFileSync(join(root, "beside"), "");
  await sleep(1500);
  assert.deepEqual(told, []);
  writeFileSync(join(work, "beside"), "");
  await sleep(1500);
  assert.deepEqual(told, [work]);
  assert.deepEqual(watched(), Object.fromEntries([root, ...paths].map(path => [path, 1])));

  // One that is let go leaves what the others need.
  folders[3].end();
  folders[1].end();
  await sleep(300);
  assert.deepEqual(watched(), { [root]: 1, [work]: 1, [paths[1]]: 0, [paths[2]]: 1, [paths[3]]: 0 });
  assert.equal(own.mock.callCount(), 0, "none was in this thread");
});

test("while the reader stands still, no more than one list is on its way to it", async t => {
  const root = newRoot(), stop = join(root, "stop");
  const { made, count } = await readerTraced(t, root, { more: `while (existsSync(${JSON.stringify(stop)})) wait(20)` });
  const { path, until } = await followed(t, () => {}, { root });
  await until(holds());
  const { postMessage } = made[0];
  let lists = 0;
  made[0].postMessage = function (...given) {
    lists += 1;
    return postMessage.apply(this, given);
  };
  writeFileSync(stop, "");
  const seen = count("lstatSync", path);
  writeFileSync(join(path, "one"), "");
  for (const end = Date.now() + 5000; count("statSync", path) + count("lstatSync", path) === seen && Date.now() < end; ) await sleep(20);
  await sleep(700);
  for (let i = 0; i < 1000; i++) followFolder(join(root, `${i}`), () => assert.fail("it was let go")).end();
  const last = join(root, "last"), told = [];
  mkdirSync(last);
  const folder = followFolder(last, reading => told.push(reading));
  t.after(() => folder.end());
  await sleep(300);
  assert.ok(lists <= 1, `${lists} lists`);
  assert.deepEqual(told, []);
  unlinkSync(stop);
  await until(holds("one"));
  for (const end = Date.now() + 5000; told.length === 0 && Date.now() < end; ) await sleep(20);
  assert.equal(told.at(-1)?.kind, "read");
  assert.equal(lists, 2);
});

test("the top may be a link that is gone for a while", async t => {
  const root = newRoot(), real = join(root, "disk"), home = join(root, "home"), path = join(home, "Work", "Photos");
  const { watched } = await readerTraced(t, root, { bounds: { unwatchedMs: 1000 } });
  mkdirSync(join(real, "Work", "Photos"), { recursive: true });
  symlinkSync(real, home);
  const told = [], folder = followFolder(path, ({ kind }) => told.push(kind), home);
  t.after(() => folder.end());
  const until = async (is, what) => {
    for (const end = Date.now() + 5000; !is() && Date.now() < end; ) await sleep(20);
    assert.ok(is(), `${what}: ${told}`);
  };
  await until(() => told.at(-1) === "read", "at first");
  unlinkSync(home);
  mkdirSync(join(real, "Work", "one")); // The link itself is watched by nobody.
  await until(() => told.at(-1) === "missing", "while it is gone");
  await sleep(200);
  assert.deepEqual(Object.values(watched()), [0, 0, 0], "nothing on the way is watched that is not there");
  symlinkSync(real, home);
  await until(() => told.at(-1) === "read", "once it is back");
});

test("a folder that cannot be watched is looked at again after a while, and watched when that can be", async t => {
  const root = newRoot(), full = join(root, "full"), path = join(root, "Downloads");
  writeFileSync(full, "");
  const { count, watched } = await readerTraced(t, root, {
    bounds: { unwatchedMs: 1000 },
    more: `if (call === "watch" && path === ${JSON.stringify(path)} && existsSync(${JSON.stringify(full)})) throw Object.assign(new Error("no room"), { code: "ENOSPC" })`,
  });
  const { until } = await followed(t, () => {}, { root });
  await until(holds());
  writeFileSync(join(path, "one"), "");
  await until(holds("one"));
  assert.ok(count("watch", path) >= 2);
  unlinkSync(full);
  await sleep(1500);
  const tries = count("watch", path);
  writeFileSync(join(path, "two"), "");
  await until(({ count }) => count === 2);
  await sleep(1500);
  assert.ok(count("watch", path) - tries <= 1 && watched()[path] > 0, "it is watched, and looked at for its changes alone");
});

test("a folder that takes long to read is read less often, and its last change is told all the same", async t => {
  const root = newRoot(), { count } = await readerTraced(t, root, { more: `if (call === "opendirSync") wait(400)` });
  const { path, until } = await followed(t, () => {}, { root });
  await until(holds());
  const before = count("opendirSync", path), end = performance.now() + 5000;
  for (let i = 0; performance.now() < end; i += 1) {
    writeFileSync(join(path, `file ${i % 50}`), `${i}`);
    await sleep(20);
  }
  const readings = count("opendirSync", path) - before;
  assert.ok(readings >= 2 && readings <= 4, `${readings} readings of 400 ms in 5 s`);
  writeFileSync(join(path, "last"), "");
  await until(({ items }) => items?.some(({ name }) => name === "last"));
});
