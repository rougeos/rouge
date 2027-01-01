// Does `LiveDb.openState` keep taking writes on a full disk (T2063)? On a small btrfs volume of its
// own, with the app's folder `reserved` made as the system makes it (a subvolume, no copy on write,
// so no checksums), an app in a process of its own writes window state while the volume is full.
//
//   node full-volume.mjs [--bundle live.mjs]      as root: it makes loop devices and mounts
//
// Needs mkfs.btrfs, chattr and, for the power cut, dmsetup. The app needs the native module
// (KIT_ADDON) and the live queries in one file: built here with esbuild, or given with --bundle, for
// a system that has no esbuild (`--write-bundle live.mjs` writes it).
//
// One line a case, "PASS name: seen" or "FAIL name: seen", and last "full-volume: n failed".
// KIT_STATE_FAULT puts one of the rules' faults back, to see it caught: no-keep (the log is not
// kept), no-room (none is set aside), no-cap (the database may grow past its file), shared-index (the
// ordinary way of opening), cow (the folder is copied on write), no-restart (a write begins without a
// look at how long the log is).
import { execFileSync, spawn } from "node:child_process";
import { closeSync, existsSync, fsyncSync, mkdirSync, mkdtempSync, openSync, readdirSync, readFileSync, rmSync, statSync, writeFileSync, writeSync } from "node:fs";
import { randomBytes } from "node:crypto";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { createInterface } from "node:readline";
import { fileURLToPath, pathToFileURL } from "node:url";
import { isMainThread, parentPort, Worker, workerData } from "node:worker_threads";

const ID = "com.example.StateTrial";
const WRITES = 200;
const MANY = 1000;
/** Rounds of the cases with several connections at once. A hundred were run to show the repair
 *  (T2063); the unit suite's checks of the log's length are what guards it on every run. */
const ROUNDS = 10;
/** A step of the app's that takes longer than this has hung. */
const STEP_MS = 60_000;
const FAULT = process.env.KIT_STATE_FAULT ?? "";

const state = (n) => JSON.stringify({ n, path: "x".repeat(60 + ((n * 37) % 300)), width: n % 900 });

// ---- The app ----

async function openApp(bundle) {
  const { LiveDb, isDiskFull } = await import(pathToFileURL(bundle).href);
  let db;
  let log;
  /** The log's length: it never shrinks, and on a full disk was not to grow past the room. */
  const logLength = () => statSync(log).size;
  const kind = (error) => (isDiskFull(error) ? "full" : /locked/.test(error.message) ? "locked" : `${error.code}:${error.errcode}:${error.message}`);
  const write = (count, isWatched) => {
    let stop;
    if (isWatched) stop = db.subscribe(db.entry("SELECT * FROM win ORDER BY id", [], ["win"]), () => {});
    const said = { ok: 0, errors: {}, longestMs: 0 };
    for (let i = 1; i <= count; i++) {
      const began = performance.now();
      try {
        db.run("UPDATE win SET n = ?, state = ? WHERE id = ?", [i, state(i), i % 20], ["win"]);
        said.ok++;
      } catch (error) {
        said.errors[kind(error)] = (said.errors[kind(error)] ?? 0) + 1;
        said.logAtFirstError ??= logLength();
      }
      said.longestMs = Math.max(said.longestMs, Math.round(performance.now() - began));
    }
    stop?.();
    said.log = logLength();
    return said;
  };
  return {
    async open() {
      const opened = await LiveDb.openState("windows.sqlite");
      if (opened.reason) return { reason: opened.reason };
      db = opened.db;
      log = `${opened.path}-wal`;
      if (opened.isNew) {
        db.transaction(() => {
          db.run("CREATE TABLE win (id INTEGER PRIMARY KEY, n INTEGER, state TEXT)", [], ["win"]);
          for (let i = 0; i < 20; i++) db.run("INSERT INTO win VALUES (?, 0, ?)", [i, state(i)], ["win"]);
        });
      }
      return { isNew: opened.isNew };
    },
    write: ({ count, isWatched }) => write(count, isWatched),
    /** New rows until one is refused. */
    insert() {
      let added = 0;
      for (let i = 100; i < 100_000; i++) {
        try {
          db.run("INSERT INTO win VALUES (?, ?, ?)", [i, i, state(i)], ["win"]);
          added++;
        } catch (error) {
          return { added, refused: kind(error), rows: db.get("SELECT count(*) AS n FROM win").n };
        }
      }
      return { added, refused: "never", rows: 0 };
    },
    /** Rows changed without a byte more in any. */
    rewrite({ count }) {
      const said = { ok: 0, errors: {} };
      for (let i = 1; i <= count; i++) {
        try {
          db.run("UPDATE win SET state = replace(state, ?, ?) WHERE id = ?", i % 40 < 20 ? ["x", "y", i % 20] : ["y", "x", i % 20], ["win"]);
          said.ok++;
        } catch (error) {
          said.errors[kind(error)] = (said.errors[kind(error)] ?? 0) + 1;
        }
      }
      return said;
    },
    /** Every row changed in one transaction, with the log part used: more pages than it has room for. */
    bulk() {
      db.raw.exec("PRAGMA wal_checkpoint(RESTART)");
      write(50);
      const before = logLength();
      try {
        db.transaction(() => db.run("UPDATE win SET n = -1", [], ["win"]));
        return { refused: "never" };
      } catch (error) {
        return { refused: kind(error), changed: db.get("SELECT count(*) AS n FROM win WHERE n = -1").n, grew: logLength() - before };
      }
    },
    /** Where the database and its log stand: a checkpoint that cannot finish keeps the log from starting over. */
    look() {
      let checkpoint;
      try {
        checkpoint = db.get("PRAGMA wal_checkpoint(PASSIVE)");
      } catch (error) {
        checkpoint = kind(error);
      }
      return { pages: db.get("PRAGMA page_count").page_count, free: db.get("PRAGMA freelist_count").freelist_count, checkpoint };
    },
    check: () => ({ integrity: db.get("PRAGMA integrity_check").integrity_check, rows: db.get("SELECT count(*) AS n FROM win").n, last: db.get("SELECT max(n) AS n FROM win").n }),
    /** Writes while another connection, on a thread of its own, keeps reading, and holds each reading
     *  a moment, as a long query does: the log cannot be started over under it. */
    async beside({ count }) {
      const stop = new Int32Array(new SharedArrayBuffer(4));
      const thread = new Worker(new URL(import.meta.url), { workerData: { bundle, stop }, env: process.env });
      const ended = new Promise((resolve, reject) => thread.once("exit", resolve).once("error", reject));
      await new Promise((resolve) => thread.once("message", resolve));
      const said = write(count);
      Atomics.store(stop, 0, 1);
      Atomics.notify(stop, 0);
      await ended;
      return said;
    },
    readUntil(stop) {
      const pause = (ms) => Atomics.wait(stop, 0, 0, ms);
      while (!Atomics.load(stop, 0)) {
        db.raw.exec("BEGIN");
        db.raw.get("SELECT count(*) FROM win");
        pause(20);
        db.raw.exec("COMMIT");
        pause(2);
      }
      db.raw.close();
    },
    /** More connections, each on a thread of its own, all writing as this one does. */
    async together({ count, writers }) {
      const threads = Array.from({ length: writers - 1 }, () => new Worker(new URL(import.meta.url), { workerData: { bundle, count }, env: process.env }));
      const next = (worker) => new Promise((resolve, reject) => worker.once("message", resolve).once("error", reject));
      await Promise.all(threads.map(next));
      const theirs = threads.map(next);
      for (const worker of threads) worker.postMessage("go");
      const mine = write(count);
      return { said: [mine, ...(await Promise.all(theirs))] };
    },
    close: () => (db.raw.close(), {}),
  };
}

async function app(bundle) {
  const does = await openApp(bundle);
  const lines = createInterface({ input: process.stdin });
  for await (const line of lines) {
    const { step, ...args } = JSON.parse(line);
    // The ways an app ends that it does itself: the database is not closed by either.
    if (step === "exit") process.exit(0);
    if (step === "end") break;
    process.stdout.write(`${JSON.stringify(await does[step](args))}\n`);
  }
  process.stdin.destroy();
}

async function secondThread() {
  const does = await openApp(workerData.bundle);
  await does.open();
  parentPort.postMessage("ready");
  if (workerData.stop) return does.readUntil(workerData.stop);
  await new Promise((resolve) => parentPort.once("message", resolve));
  parentPort.postMessage(does.write({ count: workerData.count }));
}

// ---- The volume ----

const run = (command, ...args) => execFileSync(command, args, { encoding: "utf8", stdio: ["pipe", "pipe", "pipe"] }).trim();

function makeVolume(work) {
  const image = join(work, "volume.img");
  const at = join(work, "mnt");
  mkdirSync(at);
  run("truncate", "-s", "512M", image);
  run("mkfs.btrfs", "-q", "-f", image);
  const loop = run("losetup", "--find", "--show", image);
  // Through the device mapper where there is one, so that the power can be cut.
  const name = `kit-state-${process.pid}`;
  const sectors = run("blockdev", "--getsz", loop);
  const linear = `0 ${sectors} linear ${loop} 0`;
  let device = loop;
  let mapped;
  try {
    run("dmsetup", "--noudevsync", "create", name, "--table", linear);
    run("dmsetup", "--noudevsync", "mknodes", name);
    mapped = { name, linear, sectors };
    device = `/dev/mapper/${name}`;
  } catch (error) {
    console.log(`no device mapper, so no power cut: ${error.message.split("\n")[0]}`);
  }
  const mount = () => run("mount", "-o", "compress=zstd:1,nodiscard", device, at);
  mount();
  const home = join(at, "apps", ID);
  mkdirSync(join(home, "data"), { recursive: true });
  mkdirSync(join(at, "files"));
  const reserved = join(home, "reserved");
  run("btrfs", "subvolume", "create", reserved);
  if (FAULT !== "cow") run("chattr", "+C", reserved);
  console.log(`volume: ${run("uname", "-r")}; reserved: ${run("lsattr", "-d", reserved)}`);
  return {
    at,
    reserved,
    mount,
    mapped,
    drop() {
      try {
        run("umount", "-l", at);
        if (mapped) run("dmsetup", "--noudevsync", "remove", "--retry", mapped.name);
        run("losetup", "-d", loop);
      } catch (error) {
        console.log(`not cleared away: ${error.message}`);
      }
    },
  };
}

/** Fills the volume to the last byte that a program gets, in the person's folder. */
function fill(volume) {
  let n = 0;
  for (const size of [1 << 20, 1 << 16, 4096, 1]) {
    const noise = randomBytes(size);
    for (let isFull = false; !isFull; ) {
      let file;
      try {
        file = openSync(join(volume.at, "files", `fill-${n++}`), "w");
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

function empty(volume) {
  for (const name of readdirSync(join(volume.at, "files"))) rmSync(join(volume.at, "files", name));
  run("sync", "-f", volume.at);
}

/** A program that takes whatever becomes free, until it is stopped. */
function keepFilling(volume) {
  const code = `const fs = require("fs"), noise = require("crypto").randomBytes(4096);
    for (let n = 0; ; n++) { try { fs.writeFileSync(process.argv[1] + "/other-" + n, noise); } catch { n--; } }`;
  const child = spawn(process.execPath, ["-e", code, join(volume.at, "files")], { stdio: "ignore" });
  return () => new Promise((resolve) => child.once("exit", resolve).kill("SIGKILL"));
}

// ---- The cases ----

/** The app in a process of its own. `ask` answers with what a step said, or how the app died of it. */
function start(volume, bundle) {
  const child = spawn(process.execPath, [fileURLToPath(import.meta.url), "--app", bundle], {
    stdio: ["pipe", "pipe", "pipe"],
    env: { ...process.env, KIT_APP_ID: ID, XDG_DATA_HOME: join(volume.at, "apps", ID, "data"), ROUGE_RESERVED_DIR: volume.reserved },
  });
  let errors = "";
  child.stderr.on("data", (data) => (errors += data));
  child.stdin.on("error", () => {});
  const answers = createInterface({ input: child.stdout })[Symbol.asyncIterator]();
  const ended = new Promise((resolve) => child.once("exit", (code, signal) => resolve(signal ?? `exit ${code}`)));
  const within = (promise, what) => {
    let timer;
    const late = new Promise((resolve) => (timer = setTimeout(resolve, STEP_MS, { died: `hung in ${what}` })));
    return Promise.race([promise, late]).finally(() => clearTimeout(timer));
  };
  return {
    async ask(step, args = {}) {
      child.stdin.write(`${JSON.stringify({ step, ...args })}\n`);
      const answer = await within(answers.next(), step);
      if (answer.died) return answer;
      if (answer.done) return { died: `${await ended} at ${step}: ${errors.slice(0, 300)}` };
      return JSON.parse(answer.value);
    },
    /** Ends the app the way `how` names; answers how it ended. */
    async finish(how) {
      if (how === "close") await this.ask("close");
      if (how === "SIGTERM" || how === "SIGKILL") child.kill(how);
      else if (child.exitCode === null && child.signalCode === null) child.stdin.write(`${JSON.stringify({ step: how === "exit" ? "exit" : "end" })}\n`);
      const said = await within(ended, how);
      if (said.died) child.kill("SIGKILL");
      return said.died ?? said;
    },
  };
}

let failed = 0;
function say(name, isRight, seen) {
  if (!isRight) failed++;
  console.log(`${isRight ? "PASS" : "FAIL"} full-volume.${name}: ${JSON.stringify(seen)}`);
}
const all = (said, count) => said.ok === count;
const files = (volume) => readdirSync(volume.reserved).map((name) => `${name} ${readFileSync(join(volume.reserved, name)).length}`);

/** A volume, and an app that has made its database while there was room. */
async function begun(work, bundle) {
  const volume = makeVolume(mkdtempSync(join(work, "case-")));
  const running = start(volume, bundle);
  const opened = await running.ask("open");
  return { volume, running, opened };
}

async function endings(work, bundle) {
  // The coordinator's proof: 1,000 writes, a clean end, a start, 1,000 more, a kill, a start.
  for (const [how, isWatched] of [["close", false], ["end", true], ["exit", false], ["SIGTERM", true], ["SIGKILL", false]]) {
    const count = how === "close" || how === "end" ? MANY : WRITES;
    const { volume, running, opened } = await begun(work, bundle);
    try {
      fill(volume);
      const first = await running.ask("write", { count, isWatched });
      say(`${how}.running`, opened.isNew === true && all(first, count), { opened, first });
      const ended = await running.finish(how);
      // Read by no one in the app: the app is gone.
      const left = existsSync(volume.reserved) ? files(volume) : [];
      fill(volume);
      const next = start(volume, bundle);
      const again = await next.ask("open");
      const second = again.isNew === false ? await next.ask("write", { count, isWatched }) : {};
      say(`${how}.new-start`, all(second, count), { ended, left, again, second });
      await next.finish("SIGKILL");
      const last = start(volume, bundle);
      const third = await last.ask("open");
      const check = third.isNew === false ? await last.ask("check") : {};
      say(`${how}.after-a-kill`, check.integrity === "ok" && check.rows === 20, { third, check });
      await last.finish("SIGKILL");
    } finally {
      await running.finish("SIGKILL");
      volume.drop();
    }
  }
}

async function others(work, bundle) {
  {
    const { volume, running } = await begun(work, bundle);
    fill(volume);
    const stop = keepFilling(volume);
    try {
      const said = await running.ask("write", { count: WRITES, isWatched: true });
      say("filled-by-another.running", all(said, WRITES), said);
      await running.finish("close");
      const next = start(volume, bundle);
      const again = await next.ask("open");
      const second = again.isNew === false ? await next.ask("write", { count: WRITES }) : {};
      say("filled-by-another.new-start", all(second, WRITES), { again, second });
      await next.finish("SIGKILL");
    } finally {
      await stop();
      await running.finish("SIGKILL");
      volume.drop();
    }
  }
  {
    const { volume, running } = await begun(work, bundle);
    try {
      fill(volume);
      const added = await running.ask("insert");
      console.log(`when the rows are refused: ${JSON.stringify({ ...(await running.ask("look")), files: files(volume) })}`);
      // A row made longer now needs a page there may be none for; one that keeps its length does not.
      const longer = await running.ask("write", { count: WRITES });
      const after = await running.ask("rewrite", { count: WRITES });
      const check = await running.ask("check");
      say("new-rows.then-full", added.refused === "full" && added.added > 500 && added.rows === added.added + 20, added);
      say("new-rows.old-rows-still-written", all(after, WRITES) && check.integrity === "ok" && check.rows === added.rows, { longer, after, check });
      // A transaction over the log's room fails whole, and the next small write is made.
      const bulk = await running.ask("bulk");
      const next = await running.ask("rewrite", { count: WRITES });
      const sound = await running.ask("check");
      say("new-rows.too-large-a-transaction", bulk.refused === "full" && bulk.changed === 0 && all(next, WRITES) && sound.integrity === "ok" && sound.rows === added.rows, { bulk, next, sound });
    } finally {
      await running.finish("SIGKILL");
      volume.drop();
    }
  }
  // Two, and three: an app with two windows and a helper.
  for (const [name, writers] of [["two-connections", 2], ["three-connections", 3]]) {
    const { volume, running } = await begun(work, bundle);
    try {
      fill(volume);
      // Each waits for the others' writes to end. All write without a pause here, more than an app does, so
      // that one can now and then wait out its second and be told "locked". Never "full": the room is there.
      const isRight = (said) => said?.ok >= WRITES - 5 && Object.keys(said.errors).every((kind) => kind === "locked");
      const seen = { rounds: ROUNDS, red: 0, longestLog: 0, longestMs: 0 };
      for (let round = 0; round < ROUNDS; round++) {
        const { said, died } = await running.ask("together", { count: WRITES, writers });
        if (died) seen.died = died;
        for (const one of said ?? []) {
          seen.longestLog = Math.max(seen.longestLog, one.log);
          seen.longestMs = Math.max(seen.longestMs, one.longestMs);
        }
        if (!said?.every(isRight)) {
          seen.red++;
          seen.firstRed ??= { round: round + 1, said };
        }
        if (died) break;
      }
      const check = await running.ask("check");
      say(name, seen.red === 0 && !seen.died && check.integrity === "ok", { ...seen, check });
    } finally {
      await running.finish("SIGKILL");
      volume.drop();
    }
  }
  {
    const { volume, running } = await begun(work, bundle);
    try {
      fill(volume);
      // Where the two threads meet differs from one time to the next.
      let said;
      let round = 0;
      do said = await running.ask("beside", { count: WRITES });
      while (++round < ROUNDS && all(said, WRITES));
      const check = await running.ask("check");
      say("read-alongside", all(said, WRITES) && check.integrity === "ok", { rounds: round, said, check });
    } finally {
      await running.finish("SIGKILL");
      volume.drop();
    }
  }
  for (const [what, damage] of [
    ["no-database", (path) => writeFileSync(path, "x".repeat(8192), { flag: "r+" })],
    ["broken-pages", (path) => writeFileSync(path, Buffer.concat([readFileSync(path).subarray(0, 4096), Buffer.alloc(readFileSync(path).length - 4096, 0x5a)]), { flag: "r+" })],
  ]) {
    // A damaged one on a full volume: emptied where it lies, or told "noRoom"; with room again it opens.
    const { volume, running } = await begun(work, bundle);
    try {
      await running.finish("close");
      const path = join(volume.reserved, "windows.sqlite");
      rmSync(`${path}-wal`);
      damage(path);
      fill(volume);
      const before = readFileSync(path);
      const next = start(volume, bundle);
      const said = await next.ask("open");
      // Told "noRoom", the file is as it was.
      say(`damaged-full.${what}.told`, said.isNew === true || (said.reason === "noRoom" && readFileSync(path).equals(before)), { said, left: files(volume) });
      await next.finish("end");
      empty(volume);
      const last = start(volume, bundle);
      const again = await last.ask("open");
      // One that was emptied on the full volume was given the app's table at once.
      say(`damaged-full.${what}.with-room`, again.isNew === (said.isNew !== true), again);
      await last.finish("SIGKILL");
    } finally {
      await running.finish("SIGKILL");
      volume.drop();
    }
  }
  {
    // The very first start, on a volume that is full already.
    const volume = makeVolume(mkdtempSync(join(work, "case-")));
    try {
      fill(volume);
      const first = start(volume, bundle);
      const said = await first.ask("open");
      say("first-start-full.told", said.reason === "noRoom", { said, left: files(volume) });
      await first.finish("end");
      empty(volume);
      const next = start(volume, bundle);
      const again = await next.ask("open");
      say("first-start-full.next-start", again.isNew === true, again);
      await next.finish("SIGKILL");
    } finally {
      volume.drop();
    }
  }
}

/** A folder where no file can be made: a small ext4 volume with every inode taken. */
async function noFiles(work, bundle) {
  const at = mkdtempSync(join(work, "case-"));
  const image = join(at, "small.img");
  const mount = join(at, "mnt");
  mkdirSync(mount);
  run("truncate", "-s", "16M", image);
  run("mkfs.ext4", "-q", "-F", "-N", "64", image);
  run("mount", "-o", "loop", image, mount);
  try {
    for (const [name, isMade] of [["new", false], ["damaged", true]]) {
      const home = join(mount, name, "apps", ID);
      const volume = { at: join(mount, name), reserved: join(home, "reserved") };
      mkdirSync(volume.reserved, { recursive: true });
      if (isMade) writeFileSync(join(volume.reserved, "windows.sqlite"), "x".repeat(8192));
      const taken = [];
      try {
        for (;;) {
          const file = join(mount, `taken-${taken.length}`);
          closeSync(openSync(file, "w"));
          taken.push(file);
        }
      } catch (error) {
        if (error.code !== "ENOSPC") throw error;
      }
      const first = start(volume, bundle);
      const said = await first.ask("open");
      say(`no-files.${name}.told`, said.reason === "noRoom", { said, left: files(volume) });
      await first.finish("end");
      for (const file of taken) rmSync(file);
      const next = start(volume, bundle);
      const again = await next.ask("open");
      say(`no-files.${name}.with-room`, again.isNew === true, again);
      await next.finish("SIGKILL");
    }
  } finally {
    run("umount", "-l", mount);
  }
}

async function powerCut(work, bundle) {
  const { volume, running } = await begun(work, bundle);
  try {
    if (!volume.mapped) {
      console.log("UNJUDGED full-volume.power-cut: no device mapper");
      return;
    }
    const { name, linear, sectors } = volume.mapped;
    const swap = (table) => {
      run("dmsetup", "--noudevsync", "suspend", "--noflush", "--nolockfs", name);
      run("dmsetup", "--noudevsync", "load", name, "--table", table);
      run("dmsetup", "--noudevsync", "resume", "--noflush", name);
    };
    fill(volume);
    const acknowledged = await running.ask("write", { count: WRITES });
    swap(`0 ${sectors} error`);
    await running.finish("SIGKILL");
    run("umount", volume.at);
    swap(linear);
    volume.mount();
    const next = start(volume, bundle);
    const again = await next.ask("open");
    const check = again.isNew === false ? await next.ask("check") : {};
    say("power-cut", check.integrity === "ok" && check.rows === 20, { acknowledged, again, check, lost: acknowledged.ok - check.last });
    await next.finish("SIGKILL");
  } finally {
    await running.finish("SIGKILL");
    volume.drop();
  }
}

// ---- The bundle, with a fault if one is asked for ----

const FAULTS = {
  "no-keep": ["platform.ts", "if (options?.keepsLog) keepLog(mod, raw);", ""],
  "no-room": ["index.ts", "db.exec(`PRAGMA wal_autocheckpoint = ${LOG_PAGES}`);", "db.exec(`PRAGMA wal_autocheckpoint = ${LOG_PAGES}`); return;"],
  "no-cap": ["index.ts", "        keepWithin(raw, path);\n", ""],
  "shared-index": ["platform.ts", "isFile && !options?.isShared ? forOneProcess(path) : path", "path"],
  cow: undefined,
  "no-restart": ["index.ts", "db.beginWithinRoom = beginWithinRoom(raw, asker);", ""],
};

async function build(outfile) {
  const { build } = await import("esbuild");
  const fault = FAULTS[FAULT];
  if (FAULT && !(FAULT in FAULTS)) throw new Error(`no such fault: ${FAULT}`);
  let isPutBack = !fault;
  await build({
    stdin: { contents: 'export * from "./src/index.ts";', resolveDir: fileURLToPath(new URL("..", import.meta.url)), loader: "ts" },
    outfile,
    bundle: true,
    platform: "node",
    format: "esm",
    external: ["react", "react/*", "bun:sqlite", "bun:jsc", "node:*"],
    banner: { js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
    logLevel: "error",
    plugins: fault
      ? [{ name: "fault", setup: (b) => b.onLoad({ filter: new RegExp(`${fault[0].replace(".", "\\.")}$`) }, ({ path }) => {
          const source = readFileSync(path, "utf8");
          isPutBack ||= source.includes(fault[1]);
          return { contents: source.replace(fault[1], fault[2]), loader: "ts" };
        }) }]
      : [],
  });
  if (!isPutBack) throw new Error(`the fault ${FAULT} found nothing to change`);
}

// ----

const argument = (name) => (process.argv.includes(name) ? process.argv[process.argv.indexOf(name) + 1] : undefined);

if (!isMainThread) {
  await secondThread();
} else if (argument("--app")) {
  await app(argument("--app"));
} else if (argument("--write-bundle")) {
  await build(argument("--write-bundle"));
} else {
  const began = Date.now();
  const work = mkdtempSync(join(tmpdir(), "kit-state-trial-"));
  let bundle = argument("--bundle");
  try {
    if (!bundle) {
      // In the workspace's own, so that `react` is found, and no folder is left that was root's.
      const at = fileURLToPath(new URL("../../../../node_modules", import.meta.url));
      bundle = join(mkdtempSync(join(at, ".trial-")), "live.mjs");
      await build(bundle);
    }
    console.log(`node ${process.version}, SQLite ${process.versions.sqlite}${FAULT ? `, fault: ${FAULT}` : ""}`);
    await endings(work, bundle);
    await others(work, bundle);
    await noFiles(work, bundle);
    await powerCut(work, bundle);
  } finally {
    rmSync(work, { recursive: true, force: true });
    if (!argument("--bundle") && bundle) rmSync(dirname(bundle), { recursive: true, force: true });
  }
  console.log(`full-volume: ${Math.round((Date.now() - began) / 1000)} s, ${failed} failed`);
  process.exitCode = failed ? 1 : 0;
}
