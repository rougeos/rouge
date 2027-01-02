// A folder copy with real folders, Kit's native module and, for the queue's part, a real database
// (T3072). Linux only. FILES_TEST_ROOT names the volume to work on (onVolumes.sh runs these on
// btrfs and on ext4), FILES_SMALL_ROOT one that a copy fills.
import assert from "node:assert/strict";
import { execFileSync, spawnSync, spawn } from "node:child_process";
import { readdirSync, statfsSync } from "node:fs";
import {
  chmod, link, lstat, mkdir, mkdtemp, open, readdir, readFile, readlink, rename, rm, stat, symlink, utimes, writeFile,
} from "node:fs/promises";
import { createServer } from "node:net";
import { join } from "node:path";
import { after, test as check } from "node:test";
import { setTimeout as delay } from "node:timers/promises";
import { fileURLToPath, pathToFileURL } from "node:url";
import { addonPath } from "@rouge-kit/react/addon";
import { build } from "esbuild";
import * as fs from "@rouge-kit/fs";
import { nameKey } from "../src/byteNames.ts";
import { folderCopier, MAX_DEPTH } from "../src/folderCopy.ts";
import { FolderCache } from "../src/folderCache.ts";
import { numberedName } from "../src/transferQueue.ts";
import { TransferRequests } from "../src/transferRequests.ts";

// Run again as the process that gets killed: it registers no test.
const isChild = process.argv[2] === "child";
const test = isChild ? () => {} : check;

const self = fileURLToPath(import.meta.url);
const app = fileURLToPath(new URL("..", import.meta.url));
const root = process.env.FILES_TEST_ROOT ?? join(app, "../../build");
let skip = process.platform === "linux" ? false : "Linux behaviour";
if (!skip && !process.env.CI) {
  try {
    addonPath();
  } catch {
    skip = "needs the Kit native module";
  }
}

await mkdir(root, { recursive: true });
const dir = await mkdtemp(join(root, "files-folders-"));
after(async () => {
  // Some tests leave folders that may not be written.
  if (!skip) execFileSync("chmod", ["-R", "u+rwx", dir]);
  await rm(dir, { recursive: true, force: true });
});
const bundle = join(dir, "state.mjs");
await build({
  stdin: {
    contents: `export { LiveDb } from "@rouge-kit/live-query";
      export { FilesWindows } from "./src/windowState.ts";
      export { transferReadings } from "./src/useTransfers.ts";`,
    resolveDir: app,
  },
  outfile: bundle, platform: "node", format: "esm", bundle: true,
  external: ["react", "react/*", "bun:*", "@rouge-kit/react/platform"],
});
const { LiveDb, FilesWindows, transferReadings } = await import(pathToFileURL(bundle).href);

const kit = {
  copyAttributes: fs.copyAttributes, copyWithoutReplacing: fs.copyWithoutReplacing, createFolder: fs.createFolder,
  identifyEntries: fs.identifyEntries, openFolder: fs.openFolder,
};
const names = async folder => (await readdir(folder)).sort();
const descriptors = () => readdirSync("/proc/self/fd").length;
const reasons = result => result.folder.missing.map(item => `${item.path}:${item.reason}`).sort();
const isBtrfs = () => statfsSync(dir).type === 0x9123683e;

/** From/<name> is the folder to copy, To the folder to put it in. */
async function setup(t, base = dir) {
  const home = await mkdtemp(join(base, "home-"));
  const from = join(home, "From");
  const to = join(home, "To");
  await mkdir(from);
  await mkdir(to);
  t.after(async () => {
    execFileSync("chmod", ["-R", "u+rwx", home]);
    await rm(home, { recursive: true, force: true });
  });
  return { home, from, to };
}

async function tree(base, files) {
  for (const [path, content] of Object.entries(files)) {
    await mkdir(join(base, path, ".."), { recursive: true });
    if (content === null) await mkdir(join(base, path), { recursive: true });
    else await writeFile(join(base, path), content);
  }
}

/** One call of the engine, with what the producer gives it. */
async function copy(from, name, to, { as = name, ops = kit, copier = folderCopier(ops), signal, onProgress } = {}) {
  const source = await open(from, "r");
  const destination = await open(to, "r");
  try {
    const { entries: [item] } = await fs.identifyEntries(source, [name]);
    return await copier(source, name, destination, as, {
      item: item.identity, signal: signal ?? new AbortController().signal, onProgress,
    });
  } finally {
    await source.close();
    await destination.close();
  }
}

/** Kit's own operations, with something done right before each. */
function hooked(hooks) {
  return Object.fromEntries(Object.entries(kit).map(([key, operation]) => [key, async (...args) => {
    await hooks[key]?.(...args);
    return operation(...args);
  }]));
}

const entryName = value => Buffer.from(value.name).toString();

test("a folder has no ending for Keep Both to keep", () => {
  assert.equal(numberedName("Photos.2024", 2, true), "Photos.2024 2");
  assert.equal(numberedName("Photos.2024", 2), "Photos 2.2024");
  assert.equal(numberedName("note.txt", 2), "note 2.txt");
});

test("all of a folder arrives, with its empty folders, links, names, permissions and dates", { skip }, async t => {
  const s = await setup(t);
  const source = join(s.from, "Trip");
  await tree(source, { "a.txt": "first", "deep/er/b": "second", "empty/inner": null, "locked/c": "third", "run": "#!" });
  await writeFile(Buffer.concat([Buffer.from(source + "/"), Buffer.from([0xff, 0x41])]), "bytes");
  const long = "n".repeat(255);
  await writeFile(join(source, long), "long");
  await mkdir(join(source, "d".repeat(255)));
  await symlink("a.txt", join(source, "inside"));
  await symlink("/etc", join(source, "outside"));
  await symlink("nowhere", join(source, "broken"));
  await symlink("deep", join(source, "folderLink"));
  await symlink(Buffer.from([0xfe]), join(source, "rawTarget"));
  await link(join(source, "a.txt"), join(source, "hard"));
  await chmod(join(source, "run"), 0o750);
  await chmod(join(source, "a.txt"), 0o400);
  await chmod(join(source, "locked"), 0o500);
  const old = new Date("2001-02-03T04:05:06.500Z");
  for (const path of ["a.txt", "deep/er", "deep", "empty/inner", "empty", "locked", "."]) {
    await utimes(join(source, path), old, old);
  }
  execFileSync("touch", ["-h", "-d", "@981173106", join(source, "inside")]);

  const descriptorsBefore = descriptors();
  const result = await copy(s.from, "Trip", s.to);
  assert.equal(descriptors(), descriptorsBefore);
  assert.equal(result.kind, "copied", JSON.stringify(result));
  assert.equal(result.isFolderUnverified, undefined);
  assert.equal(result.isShared, isBtrfs());
  assert.equal(result.completedBytes, isBtrfs() ? 0 : "firstsecondthird#!byteslongfirst".length);
  assert.equal(result.folder.failures, 0);
  assert.equal(result.folder.copied, result.folder.total);
  assert.ok(result.folder.item);

  const copied = join(s.to, "Trip");
  assert.equal(execFileSync("diff", ["-r", "--no-dereference", source, copied]).toString(), "");
  assert.deepEqual((await readdir(copied, { encoding: "buffer" })).map(String).sort(),
    (await readdir(source, { encoding: "buffer" })).map(String).sort());
  assert.deepEqual(await readlink(join(copied, "rawTarget"), { encoding: "buffer" }), Buffer.from([0xfe]));
  assert.equal(await readlink(join(copied, "outside")), "/etc");
  assert.ok((await lstat(join(copied, "folderLink"))).isSymbolicLink());
  assert.notEqual((await stat(join(copied, "hard"))).ino, (await stat(join(copied, "a.txt"))).ino);
  assert.equal((await stat(join(copied, "run"))).mode & 0o7777, 0o750);
  assert.equal((await stat(join(copied, "a.txt"))).mode & 0o7777, 0o400);
  assert.equal((await stat(join(copied, "locked"))).mode & 0o7777, 0o500);
  for (const path of ["a.txt", "deep/er", "deep", "empty/inner", "empty", "locked", "."]) {
    assert.equal((await stat(join(copied, path))).mtimeMs, old.getTime(), path);
  }
  assert.equal((await lstat(join(copied, "inside"))).mtimeMs, 981173106_000);
});

test("a taken name is never replaced or merged into, whatever has it", { skip }, async t => {
  const s = await setup(t);
  await tree(s.from, { "Folder/a": "new", "Other/a": "new", "Third/a": "new" });
  await tree(s.to, { "Folder/mine": "kept", "Other": "a file" });
  await symlink("/nowhere", join(s.to, "Third"));
  for (const name of ["Folder", "Other", "Third"]) {
    assert.deepEqual(await copy(s.from, name, s.to), { kind: "exists", isFolder: true });
  }
  assert.deepEqual(await names(join(s.to, "Folder")), ["mine"]);
  assert.equal(await readFile(join(s.to, "Other"), "utf8"), "a file");
  assert.equal(await readlink(join(s.to, "Third")), "/nowhere");

  // One that takes the name while the copy counts.
  await tree(s.from, { "Late/a": "new" });
  const late = await copy(s.from, "Late", s.to, {
    ops: hooked({ createFolder: () => tree(s.to, { "Late/theirs": "x" }) }),
  });
  assert.equal(late.kind, "exists");
  assert.deepEqual(await names(join(s.to, "Late")), ["theirs"]);

  // Beside the original, under the next name.
  assert.equal((await copy(s.from, "Folder", s.from, { as: "Folder 2" })).kind, "copied");
  assert.equal(await readFile(join(s.from, "Folder 2", "a"), "utf8"), "new");
});

test("another folder than the one chosen is not copied", { skip }, async t => {
  const s = await setup(t);
  await tree(s.from, { "A/a": "a" });
  const source = await open(s.from, "r");
  const destination = await open(s.to, "r");
  t.after(() => Promise.all([source.close(), destination.close()]));
  const { entries: [item] } = await fs.identifyEntries(source, ["A"]);
  await rename(join(s.from, "A"), join(s.from, "B"));
  const signal = new AbortController().signal;
  const run = () => folderCopier()(source, "A", destination, "A", { item: item.identity, signal });
  assert.equal((await run()).kind, "missing");
  await mkdir(join(s.from, "A"));
  assert.equal((await run()).kind, "otherItem");
  await rm(join(s.from, "A"), { recursive: true });
  await symlink("B", join(s.from, "A"));
  assert.equal((await run()).kind, "otherItem");
  assert.deepEqual(await names(s.to), []);
});

test("a folder does not go into itself", { skip }, async t => {
  const s = await setup(t);
  await tree(s.from, { "A/b/c/d": "d" });
  for (const inside of ["A", "A/b", "A/b/c"]) {
    assert.deepEqual(await copy(s.from, "A", join(s.from, inside), { as: "new" }), { kind: "intoItself" });
  }
  assert.deepEqual(await names(join(s.from, "A/b/c")), ["d"]);
});

// T1175, T1182: every folder made is remembered, closed ones too.
for (const moved of ["the whole output", "a finished part"]) {
  test(`${moved} moved into an unread part of the source stops the copy`, { skip }, async t => {
    const s = await setup(t);
    await tree(s.from, { "A/early/f": "f", "A/later/g": "g" });
    let done = false;
    const result = await copy(s.from, "A", s.to, {
      ops: hooked({
        // The first look at "later": "early" is copied and closed.
        openFolder: async (_, name) => {
          if (done || Buffer.from(name).toString() !== "later") return;
          if (!await stat(join(s.to, "A/early/f")).catch(() => undefined)) return;
          done = true;
          const output = moved === "the whole output" ? "A" : "A/early";
          await rename(join(s.to, output), join(s.from, "A/later/injected"));
        },
      }),
    });
    assert.ok(done);
    assert.equal(result.kind, "intoItself", JSON.stringify(result));
    assert.ok(result.folder);
    // Nothing was read back out of what was made.
    assert.equal(execFileSync("find", [join(s.from, "A"), "-name", "injected"]).toString().trim().split("\n").length, 1);
  });
}

// T3072. What others do at the destination after an item arrived is no failure of the copy.
test("a finished part moved away by someone else is no failure", { skip }, async t => {
  const s = await setup(t);
  await tree(s.from, { "A/a/f": "f", "A/b/g": "g", "A/c/h": "h" });
  let done = false;
  const result = await copy(s.from, "A", s.to, {
    ops: hooked({
      copyWithoutReplacing: async (from) => {
        if (entryName(from) !== "h") return;
        done = true;
        await rename(join(s.to, "A/b"), join(s.from, "A/a/b"));
      },
    }),
  });
  assert.ok(done);
  assert.equal(result.kind, "copied", JSON.stringify(result));
});

test("a folder swapped for a link under the walk is not read through it", { skip }, async t => {
  const s = await setup(t);
  await tree(s.home, { "secret/key": "no" });
  await tree(s.from, { "A/sub/f": "f", "A/z": "z" });
  await symlink("../../secret", join(s.from, "probe"));
  let done = false;
  const result = await copy(s.from, "A", s.to, {
    ops: hooked({
      openFolder: async (parent, name) => {
        if (done || Buffer.from(name).toString() !== "sub" || !await stat(join(s.to, "A")).catch(() => undefined)) return;
        done = true;
        await rename(join(s.from, "A/sub"), join(s.home, "aside"));
        await rename(join(s.from, "probe"), join(s.from, "A/sub"));
      },
    }),
  });
  assert.ok(done);
  assert.equal(result.kind, "failed");
  assert.equal(result.folder.failures, 1);
  assert.equal(result.folder.missing[0].path, "sub");
  assert.deepEqual(await names(join(s.to, "A")), ["z"]);
});

test("a folder renamed and replaced while it is read is still the one that is read", { skip }, async t => {
  const s = await setup(t);
  await tree(s.from, { "A/sub/f": "mine", "A/sub/g": "mine too" });
  let done = false;
  const result = await copy(s.from, "A", s.to, {
    ops: hooked({
      copyWithoutReplacing: async () => {
        if (done) return;
        done = true;
        await rename(join(s.from, "A/sub"), join(s.home, "aside"));
        await tree(s.from, { "A/sub/f": "theirs", "A/sub/g": "theirs" });
      },
    }),
  });
  assert.equal(result.kind, "copied", JSON.stringify(result));
  assert.equal(await readFile(join(s.to, "A/sub/f"), "utf8"), "mine");
  assert.equal(await readFile(join(s.to, "A/sub/g"), "utf8"), "mine too");
});

test("a destination folder moved away takes the writes with it, and nothing goes to the one in its place", { skip }, async t => {
  const s = await setup(t);
  await tree(s.from, { "A/sub/f": "f", "A/sub/g": "g" });
  let done = false;
  const result = await copy(s.from, "A", s.to, {
    ops: hooked({
      copyWithoutReplacing: async () => {
        if (done) return;
        done = true;
        await rename(join(s.to, "A/sub"), join(s.home, "aside"));
        await mkdir(join(s.to, "A/sub"));
      },
    }),
  });
  // No failure of the copy's, and not called plainly copied either.
  assert.equal(result.kind, "copied", JSON.stringify(result));
  assert.equal(result.isFolderUnverified, true);
  assert.deepEqual(await names(join(s.to, "A/sub")), []);
  assert.deepEqual(await names(join(s.home, "aside")), ["f", "g"]);
});

test("a copy whose name was given away is not called verified", { skip }, async t => {
  const s = await setup(t);
  await tree(s.from, { "A/f": "f" });
  const result = await copy(s.from, "A", s.to, {
    ops: hooked({ copyWithoutReplacing: () => rename(join(s.to, "A"), join(s.to, "B")) }),
  });
  assert.equal(result.kind, "copied", JSON.stringify(result));
  assert.equal(result.isFolderUnverified, true);
});

test("what cannot be read is said, and the rest goes on", { skip }, async t => {
  const s = await setup(t);
  await tree(s.from, { "A/1": "1", "A/2": "2", "A/3": "3", "A/closed/4": "4", "A/z/5": "5" });
  await chmod(join(s.from, "A/2"), 0o000);
  await chmod(join(s.from, "A/closed"), 0o000);
  const result = await copy(s.from, "A", s.to);
  assert.equal(result.kind, "failed", JSON.stringify(result));
  assert.deepEqual(reasons(result), ["2:EACCES", "closed:EACCES"]);
  assert.equal(result.folder.copied, 3);
  // The closed folder could not be counted.
  assert.equal(result.folder.total, undefined);
  assert.deepEqual(await names(join(s.to, "A")), ["1", "3", "z"]);
});

test("counted and gone is missing; added after its folder was read is not", { skip }, async t => {
  const s = await setup(t);
  await tree(s.from, { "A/a/f": "f", "A/b/gone": "x", "A/b/moved": "m", "A/b/stays": "s" });
  const result = await copy(s.from, "A", s.to, {
    ops: hooked({
      copyWithoutReplacing: async from => {
        if (entryName(from) !== "f") return;
        // "a" is read, "b" is not yet.
        await rm(join(s.from, "A/b/gone"));
        await rename(join(s.from, "A/b/moved"), join(s.from, "A/a/moved"));
      },
    }),
  });
  assert.equal(result.kind, "failed", JSON.stringify(result));
  assert.deepEqual(reasons(result), ["b/gone:missing", "b/moved:missing"]);
  assert.equal(result.folder.copied, 2);
  assert.equal(result.folder.total, 4);

  await tree(s.from, { "B/a/f": "f", "B/b/g": "g" });
  const added = await copy(s.from, "B", s.to, {
    ops: hooked({
      copyWithoutReplacing: async from => {
        if (entryName(from) === "g") await writeFile(join(s.from, "B/a/new"), "new");
      },
    }),
  });
  assert.equal(added.kind, "copied", JSON.stringify(added));
});

test("a file that changes or goes while it is its turn is missing", { skip }, async t => {
  const s = await setup(t);
  await tree(s.from, { "A/gone": "x", "A/replaced": "y", "A/stays": "s" });
  const result = await copy(s.from, "A", s.to, {
    ops: hooked({
      copyWithoutReplacing: async from => {
        const name = entryName(from);
        if (name === "gone") await rm(join(s.from, "A/gone"));
        if (name === "replaced") {
          await writeFile(join(s.from, "new"), "other");
          await rename(join(s.from, "new"), join(s.from, "A/replaced"));
        }
      },
    }),
  });
  assert.deepEqual(reasons(result), ["gone:missing", "replaced:changed"]);
  assert.deepEqual(await names(join(s.to, "A")), ["stays"]);
});

test("what others delete, save over or add at the destination is theirs", { skip }, async t => {
  const s = await setup(t);
  await tree(s.from, { "A/a/f": "f", "A/a/g": "g", "A/b/h": "h" });
  const result = await copy(s.from, "A", s.to, {
    ops: hooked({
      copyWithoutReplacing: async from => {
        if (entryName(from) !== "h") return;
        await rm(join(s.to, "A/a/f"));
        await writeFile(join(s.home, "other"), "other");
        await rename(join(s.home, "other"), join(s.to, "A/a/g"));
      },
    }),
  });
  assert.equal(result.kind, "copied", JSON.stringify(result));
  assert.equal(result.folder.failures, 0);
  assert.equal(await readFile(join(s.to, "A/a/g"), "utf8"), "other");

  await tree(s.from, { "B/f": "f" });
  const beside = await copy(s.from, "B", s.to, {
    ops: hooked({ copyWithoutReplacing: () => writeFile(join(s.to, "B/theirs"), "t") }),
  });
  assert.equal(beside.kind, "copied", JSON.stringify(beside));
});

test("sockets and pipes are not copied, and are counted", { skip }, async t => {
  const s = await setup(t);
  await tree(s.from, { "A/f": "f" });
  execFileSync("mkfifo", [join(s.from, "A/pipe")]);
  // A socket's path has about 100 bytes at most, so it is named from its folder.
  const server = createServer();
  const cwd = process.cwd();
  process.chdir(join(s.from, "A"));
  await new Promise(done => server.listen("socket", done));
  process.chdir(cwd);
  t.after(() => server.close());
  const result = await copy(s.from, "A", s.to);
  assert.equal(result.kind, "failed", JSON.stringify(result));
  assert.equal(result.folder.special, 2);
  assert.equal(result.folder.failures, 2);
  assert.equal(result.folder.copied, 1);
  assert.equal(result.folder.total, 3);
  assert.deepEqual(reasons(result), ["pipe:special", "socket:special"]);
  assert.deepEqual(await names(join(s.to, "A")), ["f"]);
});

test("Stop keeps the originals and the finished copies, and leaves no part of a file", { skip }, async t => {
  const s = await setup(t);
  const files = Object.fromEntries(Array.from({ length: 10 }, (_, i) => [`A/${i}`, "x".repeat(1000)]));
  await tree(s.from, files);
  const stop = new AbortController();
  const result = await copy(s.from, "A", s.to, {
    signal: stop.signal,
    ops: hooked({ copyWithoutReplacing: from => { if (entryName(from) === "3") stop.abort(); } }),
  });
  assert.equal(result.kind, "canceled");
  assert.equal(result.folder.copied, 3);
  assert.equal(result.folder.total, 10);
  assert.deepEqual(await names(join(s.to, "A")), ["0", "1", "2"]);
  assert.equal((await names(join(s.from, "A"))).length, 10);

  const early = new AbortController();
  early.abort();
  assert.deepEqual(await copy(s.from, "A", s.to, { as: "B", signal: early.signal }), { kind: "canceled" });
  assert.deepEqual(await names(s.to), ["A"]);
});

// T3189. A copy that shares data writes nothing, so its bytes say nothing of how far it is. The
// answers of Kit's copy stand in for a disk that shares (`shared` says which files), whatever this one
// can do. Each file takes longer than the reports are apart, so that every step is told.
async function reports(t, sizes, shared, { stopAt } = {}) {
  const s = await setup(t);
  await tree(s.from, Object.fromEntries(sizes.map((size, i) => [`A/${i}`, "x".repeat(size)])));
  const stop = new AbortController();
  const ops = {
    ...kit,
    async copyWithoutReplacing(from, to, options) {
      const name = Number(entryName(from));
      if (name === stopAt) stop.abort();
      await delay(110);
      // Without this disk's own count of bytes: a copy that shares has none (Kit's copy says nothing then).
      const result = await kit.copyWithoutReplacing(from, to, { ...options, onProgress: undefined });
      if (result.kind !== "copied") return result;
      return shared(name)
        ? { ...result, isShared: true, completedBytes: 0 }
        : { ...result, isShared: false, completedBytes: sizes[name] };
    },
  };
  const told = [];
  const result = await copy(s.from, "A", s.to, { ops, signal: stop.signal, onProgress: at => told.push(at) });
  // What the bar shows at each report, as the queue reads it.
  const bar = told.filter(at => at.phase === "copying")
    .map(at => at.byItems ? at.byItems.fraction : at.completedBytes / at.totalBytes);
  bar.forEach((value, i) => assert.ok(value >= (bar[i - 1] ?? 0) && value <= 1, `the bar went from ${bar[i - 1]} to ${value}`));
  return { result, told, bar };
}

const TEN = Array(10).fill(1000);
const near = (bar, expected) => assert.deepEqual(bar.map(value => value.toFixed(3)), expected.map(value => value.toFixed(3)));
const steps = (from, to, of) => Array.from({ length: to - from + 1 }, (_, i) => (from + i) / of);

test("a folder that shares all its data goes by items", { skip }, async t => {
  const { result, told, bar } = await reports(t, TEN, () => true);
  assert.equal(result.kind, "copied");
  assert.equal(result.isShared, true);
  near(bar, steps(0, 10, 10));
  assert.equal(told.at(-1).byItems.fraction, 1);
  assert.deepEqual(told.at(-1).items, { copied: 10, total: 10 });
});

test("a folder whose data is all written goes by bytes", { skip }, async t => {
  const { result, told, bar } = await reports(t, TEN, () => false);
  assert.equal(result.isShared, false);
  assert.ok(told.every(at => !at.byItems));
  assert.ok(told.filter(at => at.phase === "copying").every(at => at.totalBytes === 10_000));
  near(bar, steps(0, 10, 10));
});

test("written first and shared after, the bar goes on from where it was, by items", { skip }, async t => {
  const { result, told, bar } = await reports(t, [9000, ...Array(10).fill(100)], name => name > 0);
  assert.equal(result.isShared, false);
  // Nine of ten of the bytes are there; what is left of the bar is the ten files that follow.
  near(bar, [0, 0.9, ...steps(1, 10, 10).map(step => 0.9 + 0.1 * step)]);
  assert.ok(bar.at(-2) < 1);
  assert.deepEqual(told.filter(at => at.byItems)[0].items, { copied: 2, total: 11 });
});

test("sharing that stops halfway leaves the copy by items", { skip }, async t => {
  const { result, told, bar } = await reports(t, TEN, name => name < 5);
  assert.equal(result.isShared, false);
  near(bar, steps(0, 10, 10));
  assert.ok(told.filter(at => at.items.copied > 0 && at.phase === "copying").every(at => at.byItems));
});

test("Stop halfway through a shared folder leaves the bar where it was", { skip }, async t => {
  const { result, bar } = await reports(t, TEN, () => true, { stopAt: 5 });
  assert.equal(result.kind, "canceled");
  assert.equal(result.folder.copied, 5);
  assert.equal(result.folder.total, 10);
  near(bar, steps(0, 5, 10));
});

const small = process.env.FILES_SMALL_ROOT;
test("a full disk ends the copy with what is there, and says so", { skip: skip || (!small && "no small volume") }, async t => {
  const s = await setup(t);
  const there = await mkdtemp(join(small, "to-"));
  t.after(() => rm(there, { recursive: true, force: true }));
  await tree(s.from, { "A/1": "first" });
  for (const name of ["2", "3"]) {
    execFileSync("dd", ["if=/dev/urandom", `of=${join(s.from, "A", name)}`, "bs=1M", "count=200", "status=none"]);
  }
  const result = await copy(s.from, "A", there);
  assert.equal(result.kind, "noSpace", JSON.stringify(result));
  assert.equal(result.folder.total, 3);
  assert.ok(result.folder.copied < 3);
  const left = await names(join(there, "A"));
  assert.equal(left.length, result.folder.copied);
  for (const name of left) {
    assert.equal((await stat(join(there, "A", name))).size, (await stat(join(s.from, "A", name))).size);
  }
});

test("two copies never read what the other is making", { skip }, async t => {
  const s = await setup(t);
  await tree(s.from, { "A/f": "f" });
  let inner;
  const ops = hooked({
    copyWithoutReplacing: async () => {
      // While "A" is copied into To, To/A is asked for.
      if (!inner) inner = await copy(s.to, "A", s.home, { as: "again", copier });
    },
  });
  const copier = folderCopier(ops);
  assert.equal((await copy(s.from, "A", s.to, { copier })).kind, "copied");
  assert.deepEqual(inner, { kind: "failed", side: "from", code: "EBUSY" });
});

test("an empty folder that goes while the copy runs is no loss", { skip }, async t => {
  const s = await setup(t);
  await tree(s.from, { "A/a/f": "f", "A/empty": null });
  const result = await copy(s.from, "A", s.to, {
    ops: hooked({ copyWithoutReplacing: () => rm(join(s.from, "A/empty"), { recursive: true, force: true }) }),
  });
  assert.equal(result.kind, "copied", JSON.stringify(result));
});

test("a folder that a later paste is making in the source is not part of it", { skip }, async t => {
  const s = await setup(t);
  await tree(s.home, { "From/A/a/f": "f", "Other/o": "o", "To2": null });
  let later, started, release;
  const held = new Promise(done => { release = done; });
  const making = new Promise(done => { started = done; });
  const copier = folderCopier(hooked({
    copyWithoutReplacing: async from => {
      if (entryName(from) === "o") { started(); await held; }
      // "A" has started: "Other" is pasted into it now, before it is read there.
      if (entryName(from) === "f" && !later) {
        later = copy(s.home, "Other", join(s.from, "A"), { copier });
        await making;
      }
    },
  }));
  await mkdir(join(s.from, "A/z"));
  await writeFile(join(s.from, "A/z/last"), "l");
  const result = await copy(s.from, "A", join(s.home, "To2"), { copier });
  release();
  assert.equal(result.kind, "copied", JSON.stringify(result));
  assert.deepEqual(await names(join(s.home, "To2/A")), ["a", "z"]);
  assert.equal((await later).kind, "copied");
});

async function deep(folder, levels) {
  let path = folder;
  for (let i = 0; i < levels; i++) {
    path = join(path, "d");
    await mkdir(path);
  }
  await writeFile(join(path, "bottom"), "bottom");
  return path;
}

function watchDescriptors(ops = {}) {
  let most = 0;
  const look = () => { most = Math.max(most, descriptors()); };
  return { ops: hooked({ openFolder: look, createFolder: look, copyWithoutReplacing: look, ...ops }), most: () => most };
}

test("a tree of 150 levels is copied, two at once, with a bounded number of open folders", { skip }, async t => {
  const s = await setup(t);
  await mkdir(join(s.from, "A"));
  await mkdir(join(s.from, "B"));
  await deep(join(s.from, "A"), 150);
  await deep(join(s.from, "B"), 150);
  const watch = watchDescriptors();
  const copier = folderCopier(watch.ops);
  const before = descriptors();
  const results = await Promise.all(["A", "B"].map(name => copy(s.from, name, s.to, { copier })));
  assert.deepEqual(results.map(result => result.kind), ["copied", "copied"]);
  assert.equal(descriptors(), before);
  execFileSync("diff", ["-r", join(s.from, "A"), join(s.to, "A")]);
  const limit = (await readFile("/proc/self/limits", "utf8")).match(/Max open files +(\d+) +(\d+)/);
  t.diagnostic(`open files allowed to this process: ${limit[1]}, hard ${limit[2]}`);
  t.diagnostic(`two copies of 150 levels: ${watch.most() - before} descriptors at most above the ${before} before`);
  assert.ok(watch.most() - before < 2 * (2 * MAX_DEPTH + 16));
});

test("what is deeper than the cap is said to be missing", { skip }, async t => {
  const s = await setup(t);
  await mkdir(join(s.from, "A"));
  await deep(join(s.from, "A"), 300);
  const watch = watchDescriptors();
  const before = descriptors();
  const result = await copy(s.from, "A", s.to, { ops: watch.ops });
  assert.equal(result.kind, "failed", JSON.stringify(result).slice(0, 200));
  assert.equal(result.folder.failures, 1);
  assert.equal(result.folder.missing[0].reason, "tooDeep");
  assert.equal(result.folder.missing[0].path.split("/").length, MAX_DEPTH);
  assert.equal(result.folder.total, undefined);
  t.diagnostic(`300 levels: ${watch.most() - before} descriptors at most`);
  assert.equal(descriptors(), before);
});

test("20,000 files: progress, memory, descriptors, time and the window's thread", { skip, timeout: 600_000 }, async t => {
  const s = await setup(t);
  await mkdir(join(s.from, "A"));
  // One folder of 10,000 and a hundred of 100.
  await Promise.all(Array.from({ length: 101 }, async (_, folder) => {
    const path = folder ? join(s.from, "A", `f${folder}`) : join(s.from, "A", "flat");
    await mkdir(path);
    for (let i = 0; i < (folder ? 100 : 10_000); i++) await writeFile(join(path, `file ${i}`), "x".repeat(100));
  }));
  execFileSync("sync");
  const before = process.memoryUsage();
  let peakRss = before.rss;
  let peakHeap = before.heapUsed;
  let longest = 0;
  let last = performance.now();
  const beat = setInterval(() => {
    const now = performance.now();
    longest = Math.max(longest, now - last - 5);
    last = now;
    const use = process.memoryUsage();
    peakRss = Math.max(peakRss, use.rss);
    peakHeap = Math.max(peakHeap, use.heapUsed);
  }, 5);
  const seen = [];
  const phases = new Map();
  let most = 0;
  const descriptorsBefore = descriptors();
  const start = performance.now();
  const result = await copy(s.from, "A", s.to, {
    onProgress: progress => {
      most = Math.max(most, descriptors());
      if (!phases.has(progress.phase)) phases.set(progress.phase, performance.now() - start);
      seen.push(progress);
    },
  });
  const took = performance.now() - start;
  clearInterval(beat);
  assert.equal(result.kind, "copied", JSON.stringify(result).slice(0, 400));
  assert.equal(result.folder.copied, 20_000);
  assert.equal(result.folder.total, 20_000);
  let bytes = 0;
  let items = 0;
  for (const progress of seen) {
    assert.ok(progress.completedBytes >= bytes);
    bytes = progress.completedBytes;
    if (progress.totalBytes !== undefined) assert.ok(progress.completedBytes <= progress.totalBytes);
    if (progress.items.total !== undefined) assert.ok(progress.items.copied <= progress.items.total);
    if (progress.phase === "discovering") assert.equal(progress.totalBytes, undefined);
    assert.ok(progress.items.copied >= items);
    items = progress.items.copied;
  }
  assert.deepEqual([...phases.keys()], ["discovering", "copying", "finalizing"]);
  const ms = value => `${(value / 1000).toFixed(2)} s`;
  const mb = value => `${(value / 1048576).toFixed(0)} MB`;
  t.diagnostic(`20,000 files: ${ms(took)} in all; counting ${ms(phases.get("copying"))}, copying ${
    ms(phases.get("finalizing") - phases.get("copying"))}, verifying ${ms(took - phases.get("finalizing"))}`);
  t.diagnostic(`memory above the start: heap ${mb(peakHeap - before.heapUsed)}, resident ${mb(peakRss - before.rss)}; `
    + `longest stall of the thread ${longest.toFixed(0)} ms; descriptors ${most - descriptorsBefore} above ${descriptorsBefore}; `
    + `${seen.length} progress reports`);
  assert.ok(longest < 500);
});

async function session(home, database) {
  const db = await LiveDb.open(database);
  new FilesWindows(db);
  const requests = new TransferRequests(db);
  const cache = new FolderCache(home, undefined, undefined, undefined,
    { setUnfinishedWork: () => true, quit: () => {} }, requests);
  return { db, requests, cache, queue: cache.transfers };
}

async function queued(t) {
  const s = await setup(t);
  const database = join(dir, `${t.name.replace(/\W+/g, "-")}.sqlite`);
  const q = await session(s.home, database);
  t.after(() => {
    q.cache.close();
    q.db.raw.close();
  });
  return { ...s, ...q, database };
}

// D549. Show in Files leads to the folder the record names, and to no other under its name.
async function findsOnlyThatFolder(s, item) {
  const show = identity => s.cache.shownItem("To", "A", identity);
  const found = await show(item);
  assert.equal(Buffer.from(found.was.item.identity).toString("hex"), item);
  // A record from before the identity was saved.
  assert.equal(await show(undefined), undefined);
  await rename(join(s.to, "A"), join(s.to, "Renamed"));
  assert.equal(await show(item), undefined);
  await mkdir(join(s.to, "A"));
  assert.equal(await show(item), undefined);
  await rm(join(s.to, "A"), { recursive: true });
  await rm(join(s.to, "Renamed"), { recursive: true });
  assert.equal(await show(item), undefined);
}

/** What Paste will do once it takes folders. */
async function enqueue(s, name, targetName = name) {
  const from = await open(s.from, "r");
  const to = await open(s.to, "r");
  try {
    const { directory: sourceParent, entries: [item] } = await fs.identifyEntries(from, [name]);
    const { directory: destinationParent } = await fs.identifyEntries(to, []);
    return s.queue.enqueue({ operation: "copy", source: "From", destination: "To", name, targetName, isFolder: true }, {
      sourceParent: sourceParent.identity, item: item.identity, destinationParent: destinationParent.identity,
    });
  } finally {
    await from.close();
    await to.close();
  }
}

async function settle(queue) {
  for (let i = 0; i < 6000; i++) {
    const { transfers } = queue.snapshot();
    if (transfers.every(row => row.result)) return transfers;
    await delay(10);
  }
  assert.fail("Timed out waiting for the transfers");
}

test("a folder is one job of the queue, saved with what it did", { skip }, async t => {
  const s = await queued(t);
  await tree(s.from, { "Photos.2024/a": "a", "Photos.2024/b/c": "c" });
  await enqueue(s, "Photos.2024");
  let [row] = await settle(s.queue);
  assert.equal(row.result.kind, "copied", JSON.stringify(row.result));
  assert.equal(row.result.folder.copied, 2);
  assert.equal(s.requests.read()[0].result.folder.total, 2);

  await enqueue(s, "Photos.2024");
  [, row] = await settle(s.queue);
  assert.equal(row.result.kind, "exists");
  s.queue.suggest(row.conflict);
  row = s.queue.snapshot().transfers[1];
  assert.equal(row.conflict.proposal.key, "Photos.2024 2");
  s.queue.keepBoth(row.conflict);
  [, row] = await settle(s.queue);
  assert.equal(row.result.kind, "copied", JSON.stringify(row.result));
  assert.deepEqual(await names(s.to), ["Photos.2024", "Photos.2024 2"]);
});

test("a folder that did not all arrive is not offered again", { skip }, async t => {
  const s = await queued(t);
  await tree(s.from, { "A/1": "one", "A/2": "two" });
  await chmod(join(s.from, "A/2"), 0o000);
  await enqueue(s, "A");
  const [row] = await settle(s.queue);
  assert.equal(row.result.kind, "failed", JSON.stringify(row.result));
  assert.equal(row.result.folder.missing[0].path, "2");
  assert.equal(row.completedBytes, isBtrfs() ? 0 : 3);
  s.queue.retry(row);
  assert.equal(s.queue.snapshot().transfers[0], row);
});

test("Stop through the queue keeps the count", { skip }, async t => {
  const s = await queued(t);
  await tree(s.from, Object.fromEntries(Array.from({ length: 3000 }, (_, i) => [`A/${i}`, "x"])));
  await enqueue(s, "A");
  const seen = await new Promise(done => {
    const off = s.queue.subscribe(() => {
      const [row] = s.queue.snapshot().transfers;
      if (row?.items?.copied > 0 && !row.result) {
        off();
        done(row);
      }
    });
  });
  assert.equal(seen.phase, "copying");
  assert.equal(seen.items.total, 3000);
  assert.deepEqual(s.requests.read()[0].progress.items.total, 3000);
  s.queue.cancel(seen);
  const [row] = await settle(s.queue);
  assert.equal(row.result.kind, "canceled");
  const arrived = (await readdir(join(s.to, "A"))).length;
  assert.equal(row.result.folder.copied, arrived);
  assert.ok(arrived > 0 && arrived < 3000);
  await findsOnlyThatFolder(s, row.result.folder.item);
});

test("a copy stopped before its folder was made has none to show", { skip }, async t => {
  const s = await queued(t);
  await tree(s.from, { "A/1": "one" });
  await enqueue(s, "A");
  s.queue.cancel(s.queue.snapshot().transfers[0]);
  const [row] = await settle(s.queue);
  assert.deepEqual(row.result, { kind: "canceled" });
  assert.equal(s.requests.read()[0].progress, undefined);
});

if (isChild) {
  const s = await session(process.argv[3], process.argv[4]);
  await enqueue({ ...s, from: join(process.argv[3], "From"), to: join(process.argv[3], "To") }, "A");
  s.queue.subscribe(() => {
    const row = s.queue.snapshot().transfers[0];
    if (row?.items?.copied > 0 && !row.result) process.stdout.write("midway\n");
    if (row?.result) process.stdout.write("done\n");
  });
  await delay(60_000);
} else {
  test("Files killed in the middle of a folder replays nothing", { skip }, async t => {
    const s = await setup(t);
    const database = join(dir, "killed.sqlite");
    await tree(s.from, Object.fromEntries(Array.from({ length: 3000 }, (_, i) => [`A/${i}`, "x"])));
    const child = spawn(process.execPath, [self, "child", s.home, database], { stdio: ["ignore", "pipe", "inherit"] });
    const said = await new Promise(done => child.stdout.once("data", data => done(String(data))));
    child.kill("SIGKILL");
    await new Promise(done => child.once("exit", done));
    assert.ok(said.startsWith("midway"), said);
    const left = (await readdir(join(s.to, "A"))).length;
    assert.ok(left > 0 && left < 3000);
    const next = await session(s.home, database);
    t.after(() => {
      next.cache.close();
      next.db.raw.close();
    });
    await delay(500);
    assert.equal((await readdir(join(s.to, "A"))).length, left);
    assert.deepEqual(next.queue.snapshot().transfers, []);
    assert.equal(next.requests.read()[0].state, "claimed");

    // T3072. It is said: as a stopped folder, with the count last saved, until dismissed.
    const readings = transferReadings(next.queue);
    const stop = readings.subscribe({}, () => {});
    t.after(stop);
    const [record, ...others] = readings.get().evidence;
    assert.deepEqual(others, []);
    assert.equal(record.isCutFolder, true);
    assert.equal(record.result.kind, "canceled");
    assert.ok(record.result.folder.copied <= left, JSON.stringify(record.result));
    await findsOnlyThatFolder({ to: s.to, cache: next.cache }, record.result.folder.item);
    next.queue.forget(record.request);
    assert.deepEqual(next.requests.read(), []);
  });
}

// T3079. Permissions, attributes and access lists arrive, on the files and on the folders.
const mode = async path => (await stat(path)).mode & 0o7777;

test("permissions arrive as they are", { skip }, async t => {
  const s = await setup(t);
  const source = join(s.from, "Shared");
  await tree(source, { "inner/a": "a" });
  for (const [path, bits] of [["", 0o755], ["inner", 0o750], ["inner/a", 0o644]]) await chmod(join(source, path), bits);
  const result = await copy(s.from, "Shared", s.to);
  assert.equal(result.kind, "copied", JSON.stringify(result));
  assert.equal(result.notKept, undefined);
  const copied = join(s.to, "Shared");
  assert.deepEqual([await mode(copied), await mode(join(copied, "inner")), await mode(join(copied, "inner/a"))], [0o755, 0o750, 0o644]);
});

const hasAttr = spawnSync("setfattr", ["--version"]).status === 0;
const withoutAttr = skip || (!hasAttr && "setfattr is not there");
const attribute = path => execFileSync("getfattr", ["--only-values", "-n", "user.origin", path]).toString();

test("attributes arrive on files and folders", { skip: withoutAttr }, async t => {
  const s = await setup(t);
  await tree(join(s.from, "Tagged"), { "inner/a": "a" });
  const paths = ["Tagged", "Tagged/inner", "Tagged/inner/a"];
  for (const path of paths) execFileSync("setfattr", ["-n", "user.origin", "-v", path, join(s.from, path)]);
  const result = await copy(s.from, "Tagged", s.to);
  assert.equal(result.kind, "copied", JSON.stringify(result));
  assert.equal(result.notKept, undefined);
  for (const path of paths) assert.equal(attribute(join(s.to, path)), path);
});

// ext4 holds about 4 kB of attributes for each item, btrfs 16 kB for each one.
const { FILES_WIDE_ROOT: wide, FILES_NARROW_ROOT: narrow } = process.env;

for (const kind of ["a file", "a folder"]) {
  test(`what a volume cannot hold of ${kind} is said, and the rest arrives`, { skip: skip || (!(wide && narrow) && "needs two volumes") }, async t => {
    const s = await setup(t, await mkdtemp(join(wide, "files-wide-")));
    const there = await mkdtemp(join(narrow, "files-narrow-"));
    t.after(() => rm(there, { recursive: true, force: true }));
    await tree(join(s.from, "Big"), { "a": "a" });
    execFileSync("setfattr", ["-n", "user.origin", "-v", "x".repeat(8000), join(s.from, kind === "a file" ? "Big/a" : "Big")]);
    const result = await copy(s.from, "Big", there);
    assert.equal(result.kind, "copied", JSON.stringify(result));
    assert.deepEqual(result.notKept, ["attributes"]);
    assert.equal(await readFile(join(there, "Big/a"), "utf8"), "a");
  });
}

// What a stop leaves behind must be something the person can open and delete.
test("a read-only folder is made so only once the whole copy is there", { skip }, async t => {
  const s = await setup(t);
  const source = join(s.from, "Kept");
  await tree(source, Object.fromEntries([["a/locked/x", "x"], ...Array.from({ length: 2000 }, (_, i) => [`z/${i}`, "y"])]));
  await chmod(join(source, "a/locked"), 0o555);
  await chmod(join(source, "a"), 0o500);
  await chmod(source, 0o555);
  const controller = new AbortController();
  const stopped = await copy(s.from, "Kept", s.to, {
    signal: controller.signal,
    onProgress: progress => {
      if (progress.items.copied > 10) controller.abort();
    },
  });
  assert.equal(stopped.kind, "canceled", JSON.stringify(stopped));
  for (const path of ["Kept", "Kept/a", "Kept/a/locked"]) assert.equal(await mode(join(s.to, path)) & 0o700, 0o700, path);
  await rm(join(s.to, "Kept"), { recursive: true });

  const result = await copy(s.from, "Kept", s.to);
  assert.equal(result.kind, "copied", JSON.stringify(result));
  assert.equal(result.folder.copied, 2001);
  assert.equal(result.isFolderUnverified, undefined);
  assert.deepEqual([await mode(join(s.to, "Kept")), await mode(join(s.to, "Kept/a")), await mode(join(s.to, "Kept/a/locked"))],
    [0o555, 0o500, 0o555]);
});

// The reader's probes (T3072).
const BOTH = ["accessList", "attributes"];

test("Stop while permissions are set at the end ends it, and says that they are not all there", { skip }, async t => {
  const s = await setup(t);
  await tree(join(s.from, "A"), { "one/a": "a", "two/a": "a" });
  for (const path of ["one", "two"]) await chmod(join(s.from, "A", path), 0o500);
  const controller = new AbortController();
  const result = await copy(s.from, "A", s.to, {
    signal: controller.signal,
    onProgress: ({ phase }) => {
      if (phase === "finalizing") controller.abort();
    },
  });
  assert.equal(result.kind, "copied", JSON.stringify(result));
  assert.deepEqual(result.notKept.toSorted(), BOTH);
  assert.deepEqual([await mode(join(s.to, "A/one")), await mode(join(s.to, "A/two"))], [0o700, 0o700]);
});

test("an incomplete copy gives whole folders their permissions, and leaves the others to be completed", { skip }, async t => {
  const s = await setup(t);
  await tree(join(s.from, "A"), { "whole/a": "a", "lacking/a": "a" });
  const server = createServer();
  await new Promise(done => server.listen(join(s.from, "A/lacking/s"), done));
  t.after(() => server.close());
  for (const path of ["whole", "lacking", ""]) await chmod(join(s.from, "A", path), 0o500);
  const result = await copy(s.from, "A", s.to);
  assert.equal(result.kind, "failed", JSON.stringify(result));
  assert.equal(result.folder.isNotKept, true);
  assert.deepEqual([await mode(join(s.to, "A")), await mode(join(s.to, "A/lacking")), await mode(join(s.to, "A/whole"))],
    [0o700, 0o700, 0o500]);
});

test("a folder of the copy that was moved during it is said not to have kept everything", { skip }, async t => {
  const s = await setup(t);
  const source = join(s.from, "A");
  await tree(source, { "ro/inside": "i", "zz": "z" });
  await chmod(join(source, "ro"), 0o500);
  let isMoved = false;
  const result = await copy(s.from, "A", s.to, {
    ops: {
      ...kit,
      copyWithoutReplacing: async (from, to, options) => {
        if (!isMoved && String(Buffer.from(from.name)) === "zz") {
          isMoved = true;
          await rename(join(s.to, "A/ro"), join(s.to, "A/ro moved"));
        }
        return kit.copyWithoutReplacing(from, to, options);
      },
    },
  });
  assert.equal(result.kind, "copied", JSON.stringify(result));
  assert.equal(result.isFolderUnverified, true);
  assert.deepEqual(result.notKept?.toSorted(), BOTH);
});

test("a fault while permissions are set is said not to have kept everything", { skip }, async t => {
  const s = await setup(t);
  await tree(join(s.from, "A"), { "ro/inside": "i" });
  await chmod(join(s.from, "A/ro"), 0o500);
  let isLast = false;
  const result = await copy(s.from, "A", s.to, {
    ops: {
      ...kit,
      copyAttributes: async (from, to) => {
        if (isLast) throw Object.assign(new Error("injected"), { code: "EIO" });
        return kit.copyAttributes(from, to);
      },
    },
    onProgress: ({ phase }) => { isLast ||= phase === "finalizing"; },
  });
  assert.equal(result.kind, "failed", JSON.stringify(result));
  assert.equal(result.folder.isNotKept, true);
});

for (const [said, change] of [
  ["renamed", source => rename(join(source, "ro"), join(source, "ro renamed"))],
  ["removed", async source => {
    await chmod(join(source, "ro"), 0o700);
    await rm(join(source, "ro"), { recursive: true });
  }],
]) {
  test(`a read-only folder of the original ${said} during the copy is said not to have kept everything`, { skip }, async t => {
    const s = await setup(t);
    const source = join(s.from, "A");
    await tree(source, { "ro/inside": "i", "zz": "z" });
    await chmod(join(source, "ro"), 0o500);
    let isChanged = false;
    const result = await copy(s.from, "A", s.to, {
      ops: {
        ...kit,
        copyWithoutReplacing: async (from, to, options) => {
          if (!isChanged && String(Buffer.from(from.name)) === "zz") {
            isChanged = true;
            await change(source);
          }
          return kit.copyWithoutReplacing(from, to, options);
        },
      },
    });
    assert.equal(result.kind, "copied", JSON.stringify(result));
    assert.equal(result.isFolderUnverified, undefined);
    assert.deepEqual(result.notKept.toSorted(), BOTH);
    assert.equal(await mode(join(s.to, "A/ro")), 0o700);
  });
}

const hasSetfacl = spawnSync("setfacl", ["--version"]).status === 0;
const withoutAcl = skip || (!hasSetfacl && "setfacl is not there");
const lists = path => execFileSync("getfacl", ["-cpn", path]).toString();

test("access lists arrive on files and folders", { skip: withoutAcl }, async t => {
  const s = await setup(t);
  const source = join(s.from, "Named");
  await tree(source, { "allowed/a": "a", "refused/a": "a" });
  const paths = ["", "allowed", "allowed/a", "refused", "refused/a"];
  for (const [path, entry] of [["", "u:65534:rwx"], ["allowed", "u:65534:rwx"], ["allowed/a", "u:65534:rw"],
    ["refused", "u:65534:---"], ["refused/a", "u:65534:---"]]) {
    execFileSync("setfacl", ["-m", entry, join(source, path)]);
  }
  execFileSync("setfacl", ["-d", "-m", "u:65534:rx", source]);
  const result = await copy(s.from, "Named", s.to);
  assert.equal(result.kind, "copied", JSON.stringify(result));
  assert.equal(result.notKept, undefined);
  for (const path of paths) assert.equal(lists(join(s.to, "Named", path)), lists(join(source, path)), path);
});

test("a default list of the destination is left as it is", { skip: withoutAcl }, async t => {
  const s = await setup(t);
  await tree(join(s.from, "Plain"), { "inner/a": "a" });
  execFileSync("setfacl", ["-d", "-m", "u:65534:rx", s.to]);
  const defaults = path => execFileSync("getfacl", ["-cdpn", path]).toString();
  const result = await copy(s.from, "Plain", s.to);
  assert.equal(result.kind, "copied", JSON.stringify(result));
  assert.equal(defaults(join(s.to, "Plain")), defaults(s.to));
  assert.equal(defaults(join(s.to, "Plain", "inner")), defaults(s.to));
});

test("what the destination could not hold is said once for the whole folder", { skip }, async t => {
  const s = await setup(t);
  await tree(join(s.from, "Kept"), { "inner/a": "a" });
  const ops = { ...kit, copyAttributes: async () => ({ kind: "copied", notKept: ["attributes"] }) };
  const result = await copy(s.from, "Kept", s.to, { ops });
  assert.equal(result.kind, "copied", JSON.stringify(result));
  assert.deepEqual(result.notKept, ["attributes"]);
});
