// What a full disk does to a database that two processes share (`LiveDb.open` with `isSmallShared`;
// T3106). On a small volume of its own, ext4 and then btrfs that compresses as the system's does, the
// app and the process of its page each hold it open with a live query, and the volume is filled to the
// last byte. Then once more under a btrfs quota (specs/31), where SQLite does not call the refusal "full".
//
//   node shared-full.mjs      as root: it makes loop devices and mounts
//
// Needs mkfs.ext4 and mkfs.btrfs. One line a case, "PASS name: seen" or "FAIL name: seen", and last
// "shared-full: n failed". KIT_JOURNAL measures another journal mode (DELETE is what the framework
// uses; TRUNCATE, PERSIST). KIT_SHARED_FAULT=wal shares it the ordinary way, with a write-ahead log,
// to see that caught.
import { execFileSync, spawn } from "node:child_process";
import { closeSync, fsyncSync, mkdirSync, mkdtempSync, openSync, readdirSync, readFileSync, rmSync, statSync, truncateSync, writeFileSync, writeSync } from "node:fs";
import { randomBytes } from "node:crypto";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { createInterface } from "node:readline";
import { fileURLToPath, pathToFileURL } from "node:url";

const JOURNAL = process.env.KIT_JOURNAL ?? "DELETE";
const FAULT = process.env.KIT_SHARED_FAULT ?? "";
const LARGE = 64 * 1024;

// ---- A process that holds the database: the app, or its page ----

async function holder(bundle) {
  const { LiveDb, isDiskFull } = await import(pathToFileURL(bundle).href);
  let db;
  let entry;
  const values = () => Object.fromEntries(db.current(entry).map((row) => [row.name, row.value.length > 20 ? `${row.value.length} letters` : row.value]));
  const said = (error) => ({ isFull: isDiskFull(error), error: `${error.errcode ?? error.errno}: ${error.message}` });
  const does = {
    async open({ path, isQuiet }) {
      const table = "CREATE TABLE IF NOT EXISTS setting (name TEXT PRIMARY KEY, value TEXT)";
      try {
        if (FAULT === "wal") {
          db = await LiveDb.open(path, { isShared: true });
          db.raw.exec(table);
        } else {
          const opened = await LiveDb.open(path, { isSmallShared: true, steps: [{ change: (schema) => schema.exec(table) }] });
          if (!(opened instanceof LiveDb)) return { reason: opened.reason };
          db = opened;
          db.raw.exec(`PRAGMA journal_mode = ${JOURNAL}`);
        }
        // A quiet one follows nothing: after its own write it has read nothing yet.
        if (!isQuiet) db.watchExternal(path);
        entry = db.entry("SELECT name, value FROM setting ORDER BY name", [], ["setting"]);
        if (!isQuiet) db.subscribe(entry, () => {});
        return { values: values() };
      } catch (error) {
        return said(error);
      }
    },
    set({ name, value, length }) {
      try {
        db.run("INSERT INTO setting VALUES (?, ?) ON CONFLICT (name) DO UPDATE SET value = excluded.value", [name, length ? randomBytes(length).toString("base64").slice(0, length) : value], ["setting"]);
        return { values: values() };
      } catch (error) {
        return { ...said(error), values: values() };
      }
    },
    /** What the live query holds once `name` is `value`, or after ten seconds. */
    async see({ name, value }) {
      const began = performance.now();
      while (values()[name] !== value && performance.now() - began < 10_000) await new Promise((resolve) => setTimeout(resolve, 2));
      return { values: values(), ms: Math.round(performance.now() - began) };
    },
    check: () => ({ integrity: db.get("PRAGMA integrity_check").integrity_check }),
  };
  for await (const line of createInterface({ input: process.stdin })) {
    const { step, ...args } = JSON.parse(line);
    process.stdout.write(`${JSON.stringify(await does[step](args))}\n`);
  }
  process.exit(0);
}

// ----

const run = (command, ...args) => execFileSync(command, args, { encoding: "utf8", stdio: ["pipe", "pipe", "pipe"] }).trim();

/** `system`: ext4, btrfs, or quota, a btrfs whose `data` is held to 8 MiB. */
function makeVolume(work, system) {
  const type = system === "ext4" ? "ext4" : "btrfs";
  const image = join(work, `${system}.img`);
  const at = join(work, system);
  mkdirSync(at);
  run("truncate", "-s", type === "btrfs" ? "256M" : "64M", image);
  run(`mkfs.${type}`, "-q", type === "btrfs" ? "-f" : "-F", image);
  run("mount", "-o", type === "btrfs" ? "loop,compress=zstd:1" : "loop", image, at);
  const data = join(at, "data");
  let files = join(at, "files");
  if (system === "quota") {
    run("btrfs", "quota", "enable", at);
    run("btrfs", "subvolume", "create", data);
    run("btrfs", "qgroup", "limit", "8M", data);
    files = join(data, "files");
  } else {
    mkdirSync(data);
  }
  mkdirSync(files);
  return { at, files, path: join(data, "settings.sqlite"), drop: () => run("umount", "-l", at) };
}

/** Fills the volume to the last byte that a program gets. */
function fill(volume) {
  let n = 0;
  for (const size of [1 << 20, 1 << 16, 4096, 1]) {
    const noise = randomBytes(size);
    for (let isFull = false; !isFull; ) {
      let file;
      try {
        file = openSync(join(volume.files, `fill-${n++}`), "w");
        for (let i = 0; i < 64; i++) writeSync(file, noise);
        fsyncSync(file);
      } catch (error) {
        // Node has no name for a quota's refusal (EDQUOT, -122).
        if (error.code !== "ENOSPC" && error.code !== "EDQUOT" && error.errno !== -122) throw error;
        isFull = true;
      } finally {
        if (file !== undefined) closeSync(file);
      }
    }
  }
  run("sync", "-f", volume.at);
}

function empty(volume) {
  for (const name of readdirSync(volume.files)) rmSync(join(volume.files, name));
  run("sync", "-f", volume.at);
}

function start(bundle) {
  const child = spawn(process.execPath, ["--no-warnings", fileURLToPath(import.meta.url), "--hold", bundle], { stdio: ["pipe", "pipe", "pipe"] });
  let errors = "";
  child.stderr.on("data", (data) => (errors += data));
  child.stdin.on("error", () => {});
  const answers = createInterface({ input: child.stdout })[Symbol.asyncIterator]();
  const ended = new Promise((resolve) => child.once("exit", (code, signal) => resolve(signal ?? `exit ${code}`)));
  return {
    async ask(step, args = {}) {
      child.stdin.write(`${JSON.stringify({ step, ...args })}\n`);
      let timer;
      const answer = await Promise.race([answers.next(), new Promise((resolve) => (timer = setTimeout(resolve, 60_000)))]);
      clearTimeout(timer);
      if (!answer) return { died: `hung in ${step}` };
      if (answer.done) return { died: `${await ended} at ${step}: ${errors.split("\n").filter((line) => /Error|error/.test(line)).join(" ").slice(0, 200)}` };
      return JSON.parse(answer.value);
    },
    isAlive: () => child.exitCode === null && child.signalCode === null,
    /** The database's files that the process has mapped into its memory. */
    mapped: () => [...new Set(readFileSync(`/proc/${child.pid}/maps`, "utf8").split("\n").filter((line) => line.includes(".sqlite")).map((line) => line.split("/").at(-1)))],
    end: () => child.kill("SIGKILL"),
  };
}

/** Whether a write was refused for want of room. Under a quota SQLite says "cannot open" or "I/O
 *  error": there any refusal counts, with the old value checked beside it. */
const isRefused = (said, system) => (system === "quota" ? said.error !== undefined : said.isFull === true);

let failed = 0;
function say(name, isRight, seen) {
  if (!isRight) failed++;
  console.log(`${isRight ? "PASS" : "FAIL"} shared-full.${name}: ${JSON.stringify(seen)}`);
}

async function cases(work, bundle, system) {
  const volume = makeVolume(work, system);
  const app = start(bundle);
  const page = start(bundle);
  const others = [app, page];
  const name = (what) => `${system}.${what}`;
  try {
    await app.ask("open", { path: volume.path });
    await page.ask("open", { path: volume.path });
    const times = [];
    for (let i = 1; i <= 10; i++) {
      await new Promise((resolve) => setTimeout(resolve, 300));
      await page.ask("set", { name: "size", value: `${i}` });
      times.push((await app.ask("see", { name: "size", value: `${i}` })).ms);
    }
    const followed = await page.ask("set", { name: "note", value: "old" });
    const seen = await app.ask("see", { name: "note", value: "old" });
    say(name("follows"), !followed.error && seen.values?.note === "old", { msAfterTheWriteAnswered: times });
    const mapped = [...app.mapped(), ...page.mapped()];
    say(name("nothing-mapped"), mapped.length === 0, mapped);

    // Given back a few blocks at a time below, so that the disk is almost full and not quite.
    const slack = join(volume.files, "slack");
    writeFileSync(slack, randomBytes(512 * 1024));
    fill(volume);
    // Too long for the pages the file has: refused. Each of the two tries.
    for (const [who, one, other] of [["page", page, app], ["app", app, page]]) {
      const large = await one.ask("set", { name: "note", length: LARGE });
      const theirs = await other.ask("see", { name: "note", value: "old" });
      say(name(`full.${who}-refused`), isRefused(large, system) && large.values.note === "old" && theirs.values?.note === "old" && others.every((each) => each.isAlive()), { large, theirs });
    }
    // One that takes no new page may go through on ext4; either way both read the same, and both live.
    const small = await page.ask("set", { name: "size", value: "11" });
    const expected = small.error ? "10" : "11";
    const theirs = await app.ask("see", { name: "size", value: expected });
    say(name("full.small"), (!small.error || isRefused(small, system)) && theirs.values?.size === expected && others.every((each) => each.isAlive()), { small, theirs });

    const late = start(bundle);
    const opened = await late.ask("open", { path: volume.path });
    say(name("full.new-start"), opened.values?.note === "old", opened);
    late.end();
    const first = start(bundle);
    const none = await first.ask("open", { path: join(volume.path, "..", "first.sqlite") });
    say(name("full.first-start"), (none.reason === "noRoom" || none.values !== undefined) && first.isAlive(), none);
    first.end();

    // Almost full: a write may go into the last blocks. Whatever each is told, both go on reading the
    // same, and neither ends.
    const tally = { writes: 0, saved: 0, refused: 0, other: [] };
    let last = expected;
    // Not under a quota, where a file cannot even be made shorter.
    for (let blocks = 1; system !== "quota" && statSync(slack).size >= blocks * 4096 && others.every((each) => each.isAlive()); blocks = (blocks % 6) + 1) {
      truncateSync(slack, statSync(slack).size - blocks * 4096);
      run("sync", "-f", volume.at);
      const [one, two] = tally.writes % 2 ? [app, page] : [page, app];
      const value = `${100 + tally.writes++}`;
      const said = await one.ask("set", { name: "size", value });
      if (said.died) tally.other.push(said.died);
      else if (!said.error) [tally.saved, last] = [tally.saved + 1, value];
      else if (said.isFull) tally.refused++;
      else tally.other.push(said.error);
      const theirs = await two.ask("see", { name: "size", value: last });
      if (theirs.died) tally.other.push(theirs.died);
      else if (theirs.values.size !== last) tally.other.push(`${theirs.values.size} where ${last} was saved`);
      if (tally.other.length > 0) break;
    }
    if (system !== "quota") say(name("almost-full"), tally.other.length === 0 && others.every((each) => each.isAlive()), tally);

    empty(volume);
    const again = await page.ask("set", { name: "note", length: LARGE });
    const after = await app.ask("see", { name: "note", value: `${LARGE} letters` });
    const check = await app.ask("check");
    say(name("room-again"), !again.error && after.values?.note === `${LARGE} letters` && check.integrity === "ok", { error: again.error, after, check });
  } finally {
    app.end();
    page.end();
    volume.drop();
  }
}

/** The one that wrote last writes again once the disk is full (T1694's case): what it would write to
 *  beside the database, before it finds there is no room, is what could end it. */
async function afterItsOwnWrite(work, bundle, system) {
  const volume = makeVolume(work, system);
  const app = start(bundle);
  try {
    await app.ask("open", { path: volume.path, isQuiet: true });
    await app.ask("set", { name: "size", value: "1" });
    await app.ask("set", { name: "size", value: "2" });
    fill(volume);
    const said = await app.ask("set", { name: "size", value: "3" });
    const again = await app.ask("set", { name: "size", value: "4" });
    say(`${system}.full.after-its-own-write`, isRefused(said, system) && isRefused(again, system) && app.isAlive(), { said, again });
  } finally {
    app.end();
    volume.drop();
  }
}

async function main() {
  const work = mkdtempSync(join(tmpdir(), "kit-shared-full-"));
  // In the workspace's own, so that `react` is found, and no folder is left that was root's.
  const into = mkdtempSync(join(fileURLToPath(new URL("../../../../node_modules", import.meta.url)), ".trial-"));
  const bundle = join(into, "live.mjs");
  try {
    const { build } = await import("esbuild");
    await build({
      stdin: { contents: 'export * from "./src/index.ts";', resolveDir: fileURLToPath(new URL("..", import.meta.url)), loader: "ts" },
      outfile: bundle,
      bundle: true,
      platform: "node",
      format: "esm",
      external: ["react", "react/*", "bun:sqlite", "bun:jsc", "node:*"],
      banner: { js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
      logLevel: "error",
    });
    console.log(`node ${process.version}, SQLite ${process.versions.sqlite}, ${run("uname", "-rm")}, journal ${JOURNAL}${FAULT ? `, fault: ${FAULT}` : ""}`);
    for (const system of ["ext4", "btrfs", "quota"]) {
      mkdirSync(join(work, "own"), { recursive: true });
      await afterItsOwnWrite(join(work, "own"), bundle, system);
      await cases(work, bundle, system);
    }
  } finally {
    rmSync(work, { recursive: true, force: true });
    rmSync(into, { recursive: true, force: true });
  }
  console.log(`shared-full: ${failed} failed`);
  process.exitCode = failed ? 1 : 0;
}

if (process.argv.includes("--hold")) await holder(process.argv.at(-1));
else await main();
