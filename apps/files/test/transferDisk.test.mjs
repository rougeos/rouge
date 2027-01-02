// Paste with real files, a real database and Kit's native module (T3072). Linux only. FILES_TEST_ROOT
// names the volume to work on (onVolumes.sh runs these on btrfs and on ext4), FILES_SMALL_ROOT one
// that a copy fills.
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { statfsSync } from "node:fs";
import { chmod, mkdir, mkdtemp, open, readdir, readFile, rename, rm, symlink, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { after, test } from "node:test";
import { setTimeout as delay } from "node:timers/promises";
import { fileURLToPath, pathToFileURL } from "node:url";
import { identifyEntries } from "@rouge-kit/fs";
import { addonPath } from "@rouge-kit/react/addon";
import { build } from "esbuild";
import { FolderCache } from "../src/folderCache.ts";
import { TransferRequests } from "../src/transferRequests.ts";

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

// The same SQLite and migrations as the app. LiveDb uses TS parameter properties.
await mkdir(root, { recursive: true });
const dir = await mkdtemp(join(root, "files-paste-"));
after(() => rm(dir, { recursive: true, force: true }));
const bundle = join(dir, "state.mjs");
await build({
  stdin: {
    contents: `export { LiveDb } from "@rouge-kit/live-query";
      export { FilesWindows } from "./src/windowState.ts";`,
    resolveDir: app,
  },
  outfile: bundle, platform: "node", format: "esm", bundle: true,
  external: ["react", "react/*", "bun:*", "@rouge-kit/react/platform"],
});
const { LiveDb, FilesWindows } = await import(pathToFileURL(bundle).href);

async function session(home, database) {
  const app = { work: undefined };
  const db = await LiveDb.open(database);
  new FilesWindows(db);
  const requests = new TransferRequests(db);
  const cache = new FolderCache(home, undefined, undefined, undefined,
    { setUnfinishedWork: work => { app.work = work; return true; }, quit: () => {} }, requests);
  return { db, requests, cache, queue: cache.transfers, app };
}

/** As a transfer's record holds it. */
async function identityOf(folder, name) {
  const handle = await open(folder, "r");
  try {
    const { entries: [item] } = await identifyEntries(handle, [name]);
    return Buffer.from(item.identity).toString("hex");
  } finally {
    await handle.close();
  }
}

async function paste(s, files, to = "To") {
  return s.cache.paste(files, to);
}

async function settle(queue) {
  for (let i = 0; i < 3000; i++) {
    const { transfers } = queue.snapshot();
    if (transfers.every(row => row.result)) return transfers;
    await delay(10);
  }
  assert.fail("Timed out waiting for the transfers");
}

async function setup(t, base = dir) {
  const home = await mkdtemp(join(base, "home-"));
  const from = join(home, "From");
  const to = join(home, "To");
  await mkdir(from);
  await mkdir(to);
  const database = join(dir, `${t.name.replace(/\W+/g, "-")}.sqlite`);
  const s = await session(home, database);
  t.after(async () => {
    s.cache.close();
    s.db.raw.close();
    await chmod(to, 0o755).catch(() => {});
    await rm(home, { recursive: true, force: true });
  });
  return { ...s, home, from, to, database };
}

const names = async folder => (await readdir(folder)).sort();
const kinds = rows => rows.map(row => row.result.kind);

if (process.argv[2] === "child") {
  const s = await session(process.argv[3], process.argv[4]);
  await paste(s, ["From/big"]);
  s.queue.subscribe(() => {
    const row = s.queue.snapshot().transfers[0];
    if (row?.completedBytes > 0 && !row.result) process.stdout.write("midway\n");
    if (row?.result) process.stdout.write(row.result.isShared ? "shared\n" : "done\n");
  });
  await delay(60_000);
} else {
  test("several files arrive whole and the originals stay", { skip }, async t => {
    const s = await setup(t);
    await writeFile(join(s.from, "a"), "first");
    await writeFile(join(s.from, "b"), "second");
    assert.equal((await paste(s, ["From/a", "From/b"])).kind, "queued");
    assert.deepEqual(kinds(await settle(s.queue)), ["copied", "copied"]);
    assert.equal(await readFile(join(s.to, "a"), "utf8"), "first");
    assert.equal(await readFile(join(s.to, "b"), "utf8"), "second");
    assert.deepEqual(await names(s.from), ["a", "b"]);
  });

  test("a taken name waits for an answer while the others go on, and nothing is replaced", { skip }, async t => {
    const s = await setup(t);
    await writeFile(join(s.from, "note"), "new");
    await writeFile(join(s.from, "other"), "other");
    await writeFile(join(s.to, "note"), "existing");
    await paste(s, ["From/note", "From/other"]);
    assert.deepEqual(kinds(await settle(s.queue)), ["exists", "copied"]);
    assert.equal(await readFile(join(s.to, "note"), "utf8"), "existing");
    assert.equal(await readFile(join(s.to, "other"), "utf8"), "other");
  });

  test("a paste beside the original takes the next name", { skip }, async t => {
    const s = await setup(t);
    await writeFile(join(s.from, "note.txt"), "text");
    await writeFile(join(s.from, "note 2.txt"), "mine");
    for (let i = 0; i < 2; i++) {
      await paste(s, ["From/note.txt"], "From");
      await settle(s.queue);
    }
    assert.deepEqual(await names(s.from), ["note 2.txt", "note 3.txt", "note 4.txt", "note.txt"]);
    assert.equal(await readFile(join(s.from, "note 2.txt"), "utf8"), "mine");
    assert.equal(await readFile(join(s.from, "note 4.txt"), "utf8"), "text");
  });

  test("what is at the path when it is pasted is what is copied", { skip }, async t => {
    const s = await setup(t);
    await writeFile(join(s.from, "note"), "as copied");
    await writeFile(join(s.from, "newer"), "as pasted");
    await rename(join(s.from, "newer"), join(s.from, "note"));
    await paste(s, ["From/note"]);
    await settle(s.queue);
    assert.equal(await readFile(join(s.to, "note"), "utf8"), "as pasted");
  });

  for (const [what, file, kind] of [
    ["a file that is gone", "From/gone", "staleListing"],
    ["a link", "From/link", "unsupported"],
    ["a path out of Files", "../outside", "unsupported"],
  ]) {
    test(`${what} starts nothing, not even for the good file beside it`, { skip }, async t => {
      const s = await setup(t);
      await writeFile(join(s.from, "good"), "text");
      await mkdir(join(s.from, "folder"));
      await symlink("good", join(s.from, "link"));
      assert.equal((await paste(s, ["From/good", file])).kind, kind);
      assert.deepEqual(await names(s.to), []);
      assert.equal(s.queue.snapshot().transfers.length, 0);
    });
  }

  // Root is not stopped by a mode.
  const asPerson = { skip: skip || (!process.geteuid?.() && "run as root") };

  test("a file that may not be read starts nothing, not even for the good file beside it", asPerson, async t => {
    const s = await setup(t);
    await writeFile(join(s.from, "good"), "text");
    await writeFile(join(s.from, "closed"), "text", { mode: 0 });
    assert.deepEqual(await paste(s, ["From/good", "From/closed"]), { kind: "failed", code: "EACCES" });
    assert.deepEqual(await names(s.to), []);
  });

  test("a folder says whether anything can be put into it", asPerson, async t => {
    const s = await setup(t);
    assert.equal(await s.cache.takesFiles("To"), true);
    await chmod(s.to, 0o555);
    assert.equal(await s.cache.takesFiles("To"), false);
    assert.equal(await s.cache.takesFiles("Gone"), false);
  });

  async function tree(folder, files) {
    await mkdir(join(folder, "inner"), { recursive: true });
    for (let i = 0; i < files; i++) await writeFile(join(folder, i % 2 ? "inner" : "", `file ${i}`), `text ${i}`);
  }

  test("files and a folder arrive together", { skip }, async t => {
    const s = await setup(t);
    await tree(join(s.from, "Photos.2024"), 4);
    await writeFile(join(s.from, "note"), "text");
    assert.equal((await paste(s, ["From/Photos.2024", "From/note"])).kind, "queued");
    assert.deepEqual(kinds(await settle(s.queue)), ["copied", "copied"]);
    assert.equal(await readFile(join(s.to, "Photos.2024", "inner", "file 3"), "utf8"), "text 3");
    assert.equal(await readFile(join(s.to, "note"), "utf8"), "text");
  });

  test("a folder pasted beside itself keeps its whole name before the number", { skip }, async t => {
    const s = await setup(t);
    await tree(join(s.from, "Photos.2024"), 2);
    await paste(s, ["From/Photos.2024"], "From");
    assert.deepEqual(kinds(await settle(s.queue)), ["copied"]);
    assert.deepEqual(await names(s.from), ["Photos.2024", "Photos.2024 2"]);
  });

  for (const [where, to] of [["onto itself", "From/folder"], ["into its own child", "From/folder/inner"]]) {
    test(`a folder pasted ${where} copies nothing`, { skip }, async t => {
      const s = await setup(t);
      await tree(join(s.from, "folder"), 2);
      assert.equal((await paste(s, ["From/folder"], to)).kind, "queued");
      assert.deepEqual(kinds(await settle(s.queue)), ["intoItself"]);
      assert.deepEqual((await readdir(s.from, { recursive: true })).sort(),
        ["folder", "folder/inner", "folder/inner/file 1", "folder/file 0"].sort());
    });
  }

  test("two pastes at once take two names", { skip }, async t => {
    const s = await setup(t);
    await tree(join(s.from, "folder"), 40);
    await writeFile(join(s.from, "note"), "text");
    const answers = await Promise.all([1, 2].map(() => paste(s, ["From/folder", "From/note"], "From")));
    assert.deepEqual(answers.map(answer => answer.kind), ["queued", "queued"]);
    assert.deepEqual(kinds(await settle(s.queue)), ["copied", "copied", "copied", "copied"]);
    assert.deepEqual(await names(s.from), ["folder", "folder 2", "folder 3", "note", "note 2", "note 3"]);
  });

  test("Quit during a folder copy asks, and Stop keeps what arrived and says so", { skip }, async t => {
    const s = await setup(t);
    await tree(join(s.from, "folder"), 3000);
    await paste(s, ["From/folder"]);
    for (let i = 0; !s.queue.snapshot().transfers[0].items?.copied; i++) {
      assert.ok(i < 30_000 && !s.queue.snapshot().transfers[0].result, "never seen at work");
      await delay(1);
    }
    s.app.work.onQuitRequest();
    const { quit } = s.queue.snapshot();
    assert.equal(quit?.phase, "question");
    s.queue.answerQuit(quit, "stop");
    const [row] = await settle(s.queue);
    assert.equal(row.result.kind, "canceled");
    assert.ok(row.result.folder.copied > 0 && row.result.folder.copied < 3000);
    assert.ok((await names(s.to)).includes("folder"));
  });

  const isRoot = process.getuid?.() === 0;
  test("a folder that cannot be written to is said before any row", { skip: skip || (isRoot && "root writes anywhere") }, async t => {
    const s = await setup(t);
    await writeFile(join(s.from, "note"), "text");
    await chmod(s.to, 0o555);
    assert.deepEqual(await paste(s, ["From/note"]), { kind: "failed", code: "EACCES" });
    assert.equal(s.queue.snapshot().transfers.length, 0);
  });

  const BIG = Buffer.alloc(300 * 1024 * 1024, 7);
  test("a copy stopped midway leaves nothing, and one that shares its data is whole", { skip }, async t => {
    const s = await setup(t);
    await writeFile(join(s.from, "big"), BIG);
    await paste(s, ["From/big"]);
    for (let i = 0; i < 30_000; i++) {
      const row = s.queue.snapshot().transfers[0];
      if (row.completedBytes > 0 || row.result) {
        s.queue.cancel(row);
        break;
      }
      await delay(1);
    }
    const [row] = await settle(s.queue);
    if (row.result.kind === "copied") {
      // btrfs makes the copy at once: there is no middle to stop in.
      assert.deepEqual(await readFile(join(s.to, "big")), BIG);
    } else {
      assert.equal(row.result.kind, "canceled");
      assert.deepEqual(await names(s.to), []);
    }
  });

  test("Files killed midway leaves no part of a file, and the next run copies nothing", { skip }, async t => {
    const s = await setup(t);
    await writeFile(join(s.from, "big"), BIG);
    const child = spawn(process.execPath, [self, "child", s.home, `${s.database}.child`],
      { stdio: ["ignore", "pipe", "inherit"], env: { ...process.env, NODE_TEST_CONTEXT: "" } });
    const ended = new Promise(resolve => child.once("exit", resolve));
    const said = await new Promise(resolve => {
      child.stdout.once("data", data => resolve(String(data).split("\n")[0]));
      child.once("exit", () => resolve("ended early"));
    });
    child.kill("SIGKILL");
    await ended;
    const next = await session(s.home, `${s.database}.child`);
    t.after(() => {
      next.cache.close();
      next.db.raw.close();
    });
    assert.equal(next.queue.snapshot().transfers.length, 0);
    assert.equal(next.requests.read().length, 1);
    if (said === "midway") {
      assert.deepEqual(await names(s.to), []);
    } else {
      assert.equal(said, "shared");
      assert.deepEqual(await readFile(join(s.to, "big")), BIG);
    }
  });

  const small = process.env.FILES_SMALL_ROOT;
  test("a copy that does not fit leaves nothing", { skip: skip || (!small && "needs a small volume") }, async t => {
    const s = await setup(t, small);
    const { bavail, bsize } = statfsSync(small);
    await writeFile(join(s.from, "big"), Buffer.alloc(Math.floor(bavail * bsize * 0.6), 7));
    await paste(s, ["From/big"]);
    const [row] = await settle(s.queue);
    if (row.result.kind === "copied") {
      // A copy that shares its data needs no room of its own.
      assert.equal(row.result.isShared, true);
    } else {
      assert.equal(row.result.kind, "noSpace");
      assert.deepEqual(await names(s.to), []);
    }
  });
}

test("a folder stopped before anything was made is still known for a folder", { skip }, async t => {
  const s = await setup(t);
  await mkdir(join(s.from, "Trip"));
  await writeFile(join(s.from, "Trip/a"), "a");
  await paste(s, ["From/Trip"]);
  s.queue.cancel(s.queue.snapshot().transfers[0]);
  const [row] = await settle(s.queue);
  assert.equal(row.isFolder, true);
});

test("a name at the length limit is shortened for its copy beside it", { skip }, async t => {
  const s = await setup(t);
  // 254 bytes, with two-byte characters where the cut falls.
  const long = "n".repeat(240) + "é".repeat(5) + ".jpg";
  await writeFile(join(s.from, long), "photo");
  await paste(s, [`From/${long}`], "From");
  const [row] = await settle(s.queue);
  assert.equal(row.result.kind, "copied", JSON.stringify(row.result));
  const [copied] = (await names(s.from)).filter(name => name !== long);
  assert.ok(Buffer.byteLength(copied) <= 255 && copied.endsWith(" 2.jpg") && !copied.includes("\ufffd"), copied);
});

test("Show in Files is told which item is there now", { skip }, async t => {
  const s = await setup(t);
  await mkdir(join(s.to, "Trip"));
  const identity = await identityOf(s.to, "Trip");
  const item = await s.cache.shownItem("To", "Trip", identity);
  assert.equal(String(item.folder), "To");
  assert.equal(String(item.name), "Trip");
  assert.equal(item.was.item.identity.length > 0, true);
  assert.equal(await s.cache.shownItem("To", "gone", identity), undefined);
});
