// What the transfer queue does today with real files (T3072). Run by hand on Linux with the Kit
// native module: node test/transferDisk.probe.mjs. It prints what happened and judges nothing.
import { spawn } from "node:child_process";
import { mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, statSync, symlinkSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { fileURLToPath, pathToFileURL } from "node:url";
import { build } from "esbuild";
import { FolderCache } from "../src/folderCache.ts";
import { folderRows } from "../src/folderRows.ts";
import { TransferRequests } from "../src/transferRequests.ts";

const self = fileURLToPath(import.meta.url);
const app = fileURLToPath(new URL("..", import.meta.url));
const root = join(app, "../../build/transfer-probe");
mkdirSync(root, { recursive: true });
const bundle = join(root, "state.mjs");
await build({
  stdin: { contents: `export { LiveDb } from "@rouge-kit/live-query"; export { FilesWindows } from "./src/windowState.ts";`, resolveDir: app },
  outfile: bundle, platform: "node", format: "esm", bundle: true,
  external: ["react", "react/*", "bun:*", "@rouge-kit/react/platform"],
});
const { LiveDb, FilesWindows } = await import(pathToFileURL(bundle).href);

async function session(home, dbPath) {
  const db = await LiveDb.open(dbPath);
  new FilesWindows(db);
  const requests = new TransferRequests(db);
  const cache = new FolderCache(home, undefined, undefined, undefined,
    { setUnfinishedWork: () => true, quit: () => {} }, requests);
  return { db, requests, cache, queue: cache.transfers };
}

function home(base = root) {
  const dir = mkdtempSync(join(base, "home-"));
  mkdirSync(join(dir, "From"));
  mkdirSync(join(dir, "To"));
  return dir;
}

async function copy(s, names, from = "From", to = "To") {
  await Promise.all([s.cache.preload(from), s.cache.preload(to)]);
  const listing = s.cache.get(from);
  const byName = folderRows(listing, "ascending", "").byName;
  return s.cache.startCopies({ path: from, listing, entries: names.map(name => byName.get(name)) },
    { path: to, listing: s.cache.get(to) }, new AbortController().signal);
}

async function settle(queue) {
  for (let i = 0; i < 3000; i++) {
    const { transfers } = queue.snapshot();
    if (transfers.every(row => row.result)) return transfers;
    await delay(10);
  }
  return queue.snapshot().transfers;
}

const tree = dir => readdirSync(dir, { recursive: true }).sort().map(name => {
  const info = statSync(join(dir, name));
  return info.isDirectory() ? name + "/" : `${name}:${info.size}`;
});

async function run(title, prepare, names, { to = "To", base, after } = {}) {
  const dir = home(base);
  prepare(join(dir, "From"), join(dir, "To"), dir);
  const s = await session(dir, join(root, `db-${title.replaceAll(" ", "-")}.sqlite`));
  try {
    const admitted = await copy(s, names, "From", to);
    await after?.(s.queue);
    const rows = await settle(s.queue);
    console.log(JSON.stringify({ case: title, admitted: admitted.kind === "queued" ? "queued " + admitted.ids.length : admitted,
      results: rows.map(row => ({ name: row.name, result: row.result, phase: row.phase, proposal: row.conflict?.proposal?.label })),
      destination: tree(join(dir, "To")), saved: s.requests.read().map(saved => saved.state) }));
  } catch (error) {
    console.log(JSON.stringify({ case: title, threw: String(error) }));
  } finally {
    s.cache.close();
    s.db.raw.close();
    rmSync(dir, { recursive: true, force: true });
  }
}

const big = (path, mb) => writeFileSync(path, Buffer.alloc(mb * 1024 * 1024, 7));

if (process.argv[2] === "child") {
  const s = await session(process.argv[3], process.argv[4]);
  await copy(s, ["big"]);
  s.queue.subscribe(() => {
    const row = s.queue.snapshot().transfers[0];
    if (row?.completedBytes > 0 && !row.result) process.stdout.write("midway " + row.completedBytes + "\n");
  });
  await delay(60000);
} else {
  await run("one file", from => writeFileSync(join(from, "note"), "text"), ["note"]);
  await run("a folder", from => { mkdirSync(join(from, "Album")); writeFileSync(join(from, "Album/a"), "a"); }, ["Album"]);
  await run("several files", from => ["a", "b", "c"].forEach(name => writeFileSync(join(from, name), name)), ["a", "b", "c"]);
  await run("files and a folder", from => { writeFileSync(join(from, "a"), "a"); mkdirSync(join(from, "Album")); }, ["a", "Album"]);
  await run("a link", from => symlinkSync("/nowhere", join(from, "link")), ["link"]);
  await run("a taken name", (from, to) => { writeFileSync(join(from, "note"), "new text"); writeFileSync(join(to, "note"), "old"); }, ["note"]);
  await run("into the same folder", from => writeFileSync(join(from, "note"), "text"), ["note"], { to: "From" });
  await run("cancel midway", from => big(join(from, "big"), 900), ["big"], { async after(queue) {
    for (let i = 0; i < 3000; i++) {
      const row = queue.snapshot().transfers[0];
      if (row.completedBytes > 0 || row.result) { queue.cancel(row); return; }
      await delay(2);
    }
  } });
  // A container's /dev/shm is a small file system of its own: a full disk without rights to mount one.
  const free = await import("node:fs").then(fs => fs.statfsSync("/dev/shm"));
  const mb = Math.floor(free.bavail * free.bsize / 1024 / 1024);
  console.log("shm free MB", mb);
  if (mb < 2000) await run("full disk", from => big(join(from, "big"), Math.ceil(mb * 0.6)), ["big"], { base: "/dev/shm" });

  const dir = home();
  big(join(dir, "From/big"), 900);
  const db = join(root, "db-killed.sqlite");
  const child = spawn(process.execPath, [self, "child", dir, db], { stdio: ["ignore", "pipe", "inherit"] });
  const said = await new Promise(resolve => {
    child.stdout.once("data", data => resolve(String(data).split("\n")[0]));
    child.once("exit", () => resolve("ended early"));
  });
  child.kill("SIGKILL");
  await new Promise(resolve => child.exitCode === null && child.signalCode === null ? child.once("exit", resolve) : resolve());
  const s = await session(dir, db);
  console.log(JSON.stringify({ case: "Files killed midway", said, destination: tree(join(dir, "To")),
    source: tree(join(dir, "From")), saved: s.requests.read().map(({ state, isCurrentSession, progress }) => ({ state, isCurrentSession, progress })),
    replayed: s.queue.snapshot().transfers.length }));
  s.cache.close();
  s.db.raw.close();
  rmSync(dir, { recursive: true, force: true });
}
