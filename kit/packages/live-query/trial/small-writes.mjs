// Can a small edit of an ordinary, backed-up app database still be saved on a full disk (T2781)?
// A btrfs volume of its own, mounted as a person's folder is, with `apps` a subvolume that a
// snapshot takes, and the app's `reserved` inside it, which a snapshot leaves out. A note's body is
// rewritten in an app process of its own, through LiveDb, under several ways of keeping room.
//
//   node small-writes.mjs [--only WAY,...] [--size BYTES,...] [--at-start]      as root: loop devices
//   and mounts
//
// An edit adds its sentence at the note's end, so that SQLite writes only the last pages; with
// --at-start at its beginning, so that every page of the note is written again.
//
// Ways: plain (LiveDb.open as it is), short-log (the log written into the file at 64 pages), pages
// (what the windows' database does, in data/), pages-nocow (the same, the folder not copied on
// write), room-1 and room-4 (a file of 1 or 4 MiB in reserved/, removed when a write says full),
// room-1-long (the same with SQLite's own log length), room-1-data (the file in data/), room-1-late
// (the log's own length, made short when the room is removed), kit and kit-transaction (LiveDb's own
// spare room, with the app told where its folders are).
// One line of JSON a case, then tables. Nothing is judged: it measures.
import { execFileSync, spawn } from "node:child_process";
import { closeSync, existsSync, fsyncSync, mkdirSync, mkdtempSync, openSync, readdirSync, rmSync, statfsSync, writeFileSync, writeSync } from "node:fs";
import { randomBytes } from "node:crypto";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { createInterface } from "node:readline";
import { fileURLToPath, pathToFileURL } from "node:url";

const ID = "com.example.Notes";
const EDITS = 300;
const MIB = 1 << 20;

const WAYS = {
  plain: {},
  "short-log": { log: 64 },
  pages: { log: 64, pages: true },
  "pages-nocow": { log: 64, pages: true, isNocow: true },
  "room-1": { room: 1, log: 64 },
  "room-4": { room: 4, log: 64 },
  "room-1-long": { room: 1 },
  "room-1-data": { room: 1, log: 64, roomIn: "data" },
  "room-1-late": { room: 1, late: 64 },
  kit: { isKit: true },
  "kit-transaction": { isKit: true, isTransaction: true },
};

/** Words, so that the text compresses about as a person's does. */
function text(bytes, seed) {
  let n = seed * 7919 + 1;
  const words = [];
  for (let length = 0; length < bytes; ) {
    n = (n * 48271) % 2147483647;
    const word = (n % 46656).toString(36);
    words.push(word);
    length += word.length + 1;
  }
  return words.join(" ").slice(0, bytes);
}

// ---- The app ----

async function app(bundle) {
  const { LiveDb, isDiskFull } = await import(pathToFileURL(bundle).href);
  let db, way, roomPath, note, revision, folder, atStart;
  const does = {
    async open({ name, size, data, reserved, isAtStart }) {
      atStart = isAtStart;
      way = WAYS[name];
      folder = data;
      const path = join(data, "notes.sqlite");
      const began = performance.now();
      db = await LiveDb.open(path);
      if (way.log) db.raw.exec(`PRAGMA wal_autocheckpoint = ${way.log}`);
      const isNew = !db.get("SELECT 1 AS n FROM sqlite_schema WHERE name = 'notes'");
      if (isNew) {
        db.transaction(() => {
          db.run("CREATE TABLE notes (id INTEGER PRIMARY KEY, body TEXT, revision INTEGER)", [], ["notes"]);
          for (let i = 1; i <= 200; i++) db.run("INSERT INTO notes VALUES (?, ?, 0)", [i, text(i === 1 ? size : 2000, i)], ["notes"]);
        });
        if (way.pages) {
          // As `setAside` of openState: zeros through the file and the log, given back as free pages.
          db.raw.exec("CREATE TABLE kit_room(b BLOB)");
          db.raw.run("INSERT INTO kit_room VALUES (zeroblob(?))", [512 * 1024]);
          db.raw.get("PRAGMA wal_checkpoint(FULL)");
          db.raw.exec("DROP TABLE kit_room");
        }
        db.raw.get("PRAGMA wal_checkpoint(FULL)");
      }
      roomPath = way.room ? join(way.roomIn === "data" ? data : reserved, "room") : undefined;
      if (roomPath && !existsSync(roomPath)) {
        try {
          const fd = openSync(roomPath, "wx");
          try {
            for (let i = 0; i < way.room * 16; i++) writeSync(fd, randomBytes(MIB / 16));
            fsyncSync(fd);
          } finally {
            closeSync(fd);
          }
        } catch (error) {
          rmSync(roomPath, { force: true });
          if (error.code !== "ENOSPC") throw error;
        }
      }
      note = text(size, 1);
      revision = db.get("SELECT revision AS r FROM notes WHERE id = 1").r;
      return { isNew, ms: performance.now() - began };
    },
    /** `count` edits of the first note, each a whole new body with a little more at its end. */
    edit({ count, isUnsynced }) {
      const said = { ok: 0, first: null, released: 0, errors: {}, ms: 0 };
      const began = performance.now();
      const update = () => db.run("UPDATE notes SET body = ?, revision = ? WHERE id = 1", [atStart ? `Sentence ${revision + 1}. ${note}` : `${note} Sentence ${revision + 1}.`, revision + 1], ["notes"]);
      const write = way.isTransaction ? () => db.transaction(update) : update;
      for (let i = 1; i <= count; i++) {
        try {
          try {
            write();
          } catch (error) {
            if (!isDiskFull(error) || !roomPath || !existsSync(roomPath)) throw error;
            rmSync(roomPath);
            said.released = i;
            // SQLite's long log until now, a short one from here on.
            if (way.late) db.raw.exec(`PRAGMA wal_autocheckpoint = ${way.late}`);
            write();
          }
          revision++;
          said.ok++;
          // A person types slower than the system writes back: each edit is on the disk, and the
          // space of what it replaced is free, before the next. Without this an edit only changes a
          // page still in memory, and needs no room at all. The folder is synced, not the database's
          // files: a close of one of those would take the database's lock away.
          if (!isUnsynced) run("sync", "-f", folder);
        } catch (error) {
          said.first ??= i;
          const kind = isDiskFull(error) ? "full" : `${error.code}:${error.errcode}:${error.message}`;
          said.errors[kind] = (said.errors[kind] ?? 0) + 1;
        }
      }
      said.ms = performance.now() - began;
      return said;
    },
    check: () => ({
      integrity: db.get("PRAGMA integrity_check").integrity_check,
      revision: db.get("SELECT revision AS r FROM notes WHERE id = 1").r,
      acknowledged: revision,
    }),
    close: () => (db.raw.close(), {}),
  };
  for await (const line of createInterface({ input: process.stdin })) {
    const { step, ...args } = JSON.parse(line);
    let answer;
    try {
      answer = await does[step](args);
    } catch (error) {
      answer = { threw: `${error.code}:${error.errcode}:${error.message}` };
    }
    process.stdout.write(`${JSON.stringify(answer)}\n`);
  }
}

// ---- The volume ----

const run = (command, ...args) => execFileSync(command, args, { encoding: "utf8", stdio: ["pipe", "pipe", "pipe"] }).trim();

function makeVolume(work, way) {
  const dir = mkdtempSync(join(work, "case-"));
  const image = join(dir, "volume.img");
  const at = join(dir, "mnt");
  mkdirSync(at);
  run("truncate", "-s", "512M", image);
  run("mkfs.btrfs", "-q", "-f", image);
  run("mount", "-o", "loop,compress=zstd:1,nodiscard", image, at);
  mkdirSync(join(at, "files"));
  mkdirSync(join(at, "history"));
  run("btrfs", "subvolume", "create", join(at, "apps"));
  const home = join(at, "apps", ID);
  const data = join(home, "data");
  const reserved = join(home, "reserved");
  mkdirSync(data, { recursive: true });
  run("btrfs", "subvolume", "create", reserved);
  run("chattr", "+C", reserved);
  if (way.isNocow) run("chattr", "+C", data);
  let snapshots = 0;
  return {
    at,
    data,
    reserved,
    snapshot: () => run("btrfs", "subvolume", "snapshot", "-r", join(at, "apps"), join(at, "history", `${++snapshots}`)),
    used() {
      run("sync", "-f", at);
      const s = statfsSync(at);
      return (s.blocks - s.bfree) * s.bsize;
    },
    drop() {
      run("umount", "-l", at);
      rmSync(dir, { recursive: true, force: true });
    },
  };
}

function fill(volume) {
  let n = 0;
  for (const size of [1 << 20, 1 << 16, 4096, 1]) {
    const noise = randomBytes(size);
    for (let isFull = false; !isFull; ) {
      let file;
      try {
        file = openSync(join(volume.at, "files", `fill-${size}-${n++}`), "w");
        for (let i = 0; i < 64; i++) writeSync(file, noise);
        fsyncSync(file);
      } catch (error) {
        if (error.code !== "ENOSPC") throw error;
        isFull = true;
      } finally {
        if (file !== undefined) closeSync(file);
      }
    }
  }
  run("sync", "-f", volume.at);
}

function keepFilling(volume) {
  const code = `const fs = require("fs"), noise = require("crypto").randomBytes(4096);
    for (let n = 0; ; n++) { if (n === 1) process.stdout.write("on"); try { fs.writeFileSync(process.argv[1] + "/other-" + n, noise); } catch { if (n === 0) process.stdout.write("on"); n--; } }`;
  const child = spawn(process.execPath, ["-e", code, join(volume.at, "files")], { stdio: ["ignore", "pipe", "ignore"] });
  const stop = () => new Promise((resolve) => child.once("exit", resolve).kill("SIGKILL"));
  // Not before it has written: an edit made while it is still starting would meet no one.
  return new Promise((resolve) => child.stdout.once("data", () => resolve(stop)));
}

function start(bundle, volume, name) {
  // Only the ways that are LiveDb's own are told of the app's folders: it keeps its room where it is.
  const env = { ...process.env };
  delete env.ROUGE_RESERVED_DIR;
  if (WAYS[name].isKit) Object.assign(env, { KIT_APP_ID: ID, XDG_DATA_HOME: volume.data, ROUGE_RESERVED_DIR: volume.reserved });
  const child = spawn(process.execPath, [fileURLToPath(import.meta.url), "--app", bundle], { stdio: ["pipe", "pipe", "pipe"], env });
  let errors = "";
  child.stderr.on("data", (data) => (errors += data));
  child.stdin.on("error", () => {});
  const answers = createInterface({ input: child.stdout })[Symbol.asyncIterator]();
  const ended = new Promise((resolve) => child.once("exit", (code, signal) => resolve(signal ?? `exit ${code}`)));
  return {
    async ask(step, args = {}) {
      child.stdin.write(`${JSON.stringify({ step, ...args })}\n`);
      let timer;
      const answer = await Promise.race([answers.next(), new Promise((resolve) => (timer = setTimeout(resolve, 60_000, { late: true })))]);
      clearTimeout(timer);
      if (answer.late) return { died: `hung in ${step}` };
      if (answer.done) return { died: `${await ended} at ${step}: ${errors.slice(0, 200)}` };
      return JSON.parse(answer.value);
    },
    async end() {
      if (child.exitCode === null && child.signalCode === null) child.kill("SIGKILL");
      await ended;
    },
  };
}

// ---- The cases ----

const CASES = {
  /** The disk is full; the edits go on. */
  full: {},
  /** A snapshot was just taken. */
  snapshot: { isSnapshot: true },
  /** A snapshot before every 30th edit: as history does while a person types on. */
  "snapshots-on": { isSnapshot: true, every: 30 },
  /** Another program takes whatever becomes free. */
  other: { isFilled: true },
  "other+snapshot": { isFilled: true, isSnapshot: true },
  /** The app ended cleanly, a snapshot was taken, and it starts again. */
  "new-start": { isSnapshot: true, isNewStart: true },
};

async function one(work, bundle, name, size, kase) {
  const { isSnapshot, every, isFilled, isNewStart } = CASES[kase];
  const volume = makeVolume(work, WAYS[name]);
  const args = { name, size, data: volume.data, reserved: volume.reserved, isAtStart };
  let running = start(bundle, volume, name);
  let stop;
  try {
    const opened = await running.ask("open", args);
    // A while of editing with room, so that the log is as long as it gets.
    const before = await running.ask("edit", { count: 100 });
    if (isNewStart) await running.ask("close");
    fill(volume);
    if (isSnapshot) volume.snapshot();
    if (isFilled) stop = await keepFilling(volume);
    let again;
    if (isNewStart) {
      await running.end();
      running = start(bundle, volume, name);
      again = await running.ask("open", args);
    }
    let said;
    if (every) {
      said = { ok: 0, first: null, released: 0, errors: {}, snapshots: 1 };
      for (let done = 0; done < EDITS; done += every) {
        if (done) {
          try {
            volume.snapshot();
            said.snapshots++;
          } catch (error) {
            said.noSnapshot = error.message.split("\n")[0];
          }
        }
        const part = await running.ask("edit", { count: every });
        if (part.died || part.threw) {
          said.died = part.died ?? part.threw;
          break;
        }
        if (part.first !== null) said.first ??= done + part.first;
        if (part.released) said.released = done + part.released;
        said.ok += part.ok;
        for (const [kind, n] of Object.entries(part.errors)) said.errors[kind] = (said.errors[kind] ?? 0) + n;
      }
    } else said = await running.ask("edit", { count: EDITS });
    const check = await running.ask("check");
    // What a new process finds: was anything that was acknowledged lost?
    await stop?.();
    stop = undefined;
    await running.end();
    run("sync", "-f", volume.at);
    for (const f of readdirSync(join(volume.at, "files"))) rmSync(join(volume.at, "files", f));
    running = start(bundle, volume, name);
    const after = await running.ask("open", args);
    const found = after.isNew === false ? await running.ask("check") : after;
    const result = { way: name, size, case: kase, opened: opened.isNew, before: before.ok, again, said, check, afterKill: found };
    console.log(JSON.stringify(result));
    return result;
  } finally {
    await stop?.();
    await running.end();
    volume.drop();
  }
}

/** What an edit needs of the disk, and what the room costs, measured with room to spare. */
async function costs(work, bundle, size) {
  for (const name of ["plain", "short-log", "room-1", "room-1-data"]) {
    const volume = makeVolume(work, WAYS[name]);
    const args = { name, size, data: volume.data, reserved: volume.reserved };
    const running = start(bundle, volume, name);
    try {
      const empty = volume.used();
      await running.ask("open", args);
      const opened = volume.used();
      await running.ask("edit", { count: 100 });
      volume.snapshot();
      const steps = [volume.used()];
      for (const count of [1, 9, 90, 200]) {
        await running.ask("edit", { count });
        steps.push(volume.used());
      }
      const kib = (n) => Math.round(n / 1024);
      console.log(`cost ${name} note ${size}: opened takes ${kib(opened - empty)} KiB; after a snapshot, edits 1, 10, 100, 300 have taken ${steps.slice(1).map((u) => kib(u - steps[0])).join(", ")} KiB more`);
    } finally {
      await running.end();
      volume.drop();
    }
  }
}

/** What a write costs with room to spare, the log long or short: the app's thread stands still. */
async function writeTimes(work, bundle, size) {
  for (const name of ["plain", "short-log"]) {
    const volume = makeVolume(work, WAYS[name]);
    const running = start(bundle, volume, name);
    try {
      await running.ask("open", { name, size, data: volume.data, reserved: volume.reserved });
      const took = [];
      for (let i = 0; i < 500; i++) took.push((await running.ask("edit", { count: 1, isUnsynced: true })).ms);
      took.sort((a, b) => a - b);
      const mean = took.reduce((a, b) => a + b, 0) / took.length;
      console.log(`write ${name} note ${size}: mean ${mean.toFixed(3)} ms, median ${took[250].toFixed(3)}, 99th ${took[495].toFixed(3)}, worst ${took[499].toFixed(1)} (500 edits)`);
    } finally {
      await running.end();
      volume.drop();
    }
  }
}

/** What opening costs, in a new process each time: with the room to make, and with it there. */
async function times(work, bundle) {
  for (const name of ["plain", "room-1", "room-4"]) {
    const volume = makeVolume(work, WAYS[name]);
    const args = { name, size: 2000, data: volume.data, reserved: volume.reserved };
    const open = async () => {
      const running = start(bundle, volume, name);
      const { ms } = await running.ask("open", args);
      await running.ask("close");
      await running.end();
      return ms;
    };
    try {
      await open();
      const made = [];
      const there = [];
      for (let i = 0; i < 20; i++) {
        there.push(await open());
        rmSync(join(volume.reserved, "room"), { force: true });
        run("sync", "-f", volume.at);
        made.push(await open());
      }
      const median = (l) => l.sort((a, b) => a - b)[l.length >> 1].toFixed(1);
      console.log(`time ${name}: open with nothing to make ${median(there)} ms, with the room to make ${median(made)} ms (medians of 20)`);
    } finally {
      volume.drop();
    }
  }
}

async function build(outfile) {
  const { build } = await import("esbuild");
  await build({
    stdin: { contents: 'export * from "./src/index.ts";', resolveDir: fileURLToPath(new URL("..", import.meta.url)), loader: "ts" },
    outfile,
    bundle: true,
    platform: "node",
    format: "esm",
    external: ["react", "react/*", "bun:sqlite", "bun:jsc", "node:*"],
    banner: { js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
    logLevel: "error",
  });
}

const argument = (name) => (process.argv.includes(name) ? process.argv[process.argv.indexOf(name) + 1] : undefined);
const isAtStart = process.argv.includes("--at-start");

if (argument("--app")) {
  await app(argument("--app"));
} else {
  const began = Date.now();
  const work = mkdtempSync(join(tmpdir(), "kit-small-writes-"));
  const at = fileURLToPath(new URL("../../../../node_modules", import.meta.url));
  const bundle = join(mkdtempSync(join(at, ".trial-")), "live.mjs");
  const ways = argument("--only")?.split(",") ?? Object.keys(WAYS);
  const sizes = argument("--size")?.split(",").map(Number) ?? [2000, 20_000, 200_000];
  try {
    await build(bundle);
    console.log(`node ${process.version}, SQLite ${process.versions.sqlite}, kernel ${run("uname", "-r")}, ${run("uname", "-m")}`);
    const results = [];
    for (const size of sizes) {
      for (const name of ways) {
        for (const kase of Object.keys(CASES)) results.push(await one(work, bundle, name, size, kase));
      }
    }
    for (const size of sizes) {
      console.log(`\nnote of ${size} bytes: edits saved of ${EDITS} (first one refused)`);
      console.log(["way".padEnd(12), ...Object.keys(CASES).map((c) => c.padStart(16))].join(""));
      for (const name of ways) {
        const cells = Object.keys(CASES).map((kase) => {
          const r = results.find((x) => x.way === name && x.size === size && x.case === kase);
          const s = r.said;
          const lost = r.afterKill?.revision !== undefined && r.afterKill.revision < r.check?.acknowledged ? " LOST" : "";
          const bad = s.died || s.threw || (r.afterKill?.integrity && r.afterKill.integrity !== "ok") ? " BAD" : "";
          return `${s.ok}${s.first ? ` (${s.first})` : ""}${lost}${bad}`.padStart(16);
        });
        console.log([name.padEnd(12), ...cells].join(""));
      }
    }
    console.log("");
    for (const size of sizes) await costs(work, bundle, size);
    await times(work, bundle);
    for (const size of sizes) await writeTimes(work, bundle, size);
  } finally {
    rmSync(work, { recursive: true, force: true });
    rmSync(dirname(bundle), { recursive: true, force: true });
  }
  console.log(`small-writes: ${Math.round((Date.now() - began) / 1000)} s`);
}
