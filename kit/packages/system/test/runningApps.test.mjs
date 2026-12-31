// The running apps (src/runningApps.ts), over a folder tree made as the kernel lays app.slice out:
// what each app uses, its units together, and what is not known, never 0. Then over real units, in
// a Linux session with a service manager: its own count of the processor time, and a unit that ends
// and starts again under its name. Run with Node's type stripping.
import { test } from "node:test";
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { closeSync, existsSync, mkdirSync, mkdtempSync, openSync, readdirSync, readlinkSync, readSync, realpathSync, renameSync, rmSync, truncateSync, writeFileSync, writeSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";
import { fileURLToPath } from "node:url";
import { apps, current, watch } from "../src/index.ts";
import { observeRunningApps } from "@rouge-kit/system/testing";
import { observeRunningApps as observeWithStarts } from "../src/runningApps.ts";

const PAUSE_MS = 50;
const top = realpathSync(mkdtempSync(join(tmpdir(), "kit-running-apps-test-")));
process.on("exit", () => rmSync(top, { recursive: true, force: true }));
let made = 0;

async function until(predicate, what, ms = 10_000) {
  const end = Date.now() + ms;
  while (!predicate()) {
    if (Date.now() > end) assert.fail(`timed out waiting for ${what}`);
    await sleep(5);
  }
}

/** A file written whole: the reader is another thread, and may look at any moment. One that is there
 *  is written in place, in one piece of one length, as its reader keeps it open. */
function put(path, text) {
  const bytes = Buffer.from(text.padEnd(200, "\n"));
  if (existsSync(path)) {
    const file = openSync(path, "r+");
    writeSync(file, bytes, 0, bytes.length, 0);
    closeSync(file);
  } else {
    const aside = join(top, `file-${++made}`);
    writeFileSync(aside, bytes);
    renameSync(aside, path);
  }
}

/** A unit's counts, as the kernel writes them. */
function use(folder, usage, anon) {
  put(join(folder, "cpu.stat"), `usage_usec ${usage}\nuser_usec 1\nsystem_usec 2\n`);
  put(join(folder, "memory.stat"), `anon ${anon}\nfile 900000\nkernel 20\nkernel_stack 7\nshmem 3\nanon_thp 5\n`);
}

/** An app.slice, with nothing in it. */
function slice() {
  const root = join(top, `slice-${++made}`);
  mkdirSync(root);
  return {
    root,
    start(name, usage, anon) {
      const aside = join(top, `unit-${++made}`);
      mkdirSync(aside);
      use(aside, usage, anon);
      renameSync(aside, join(root, name));
    },
    use: (name, usage, anon) => use(join(root, name), usage, anon),
    /** A unit's end. A control group's open files answer no more: here they are left empty. */
    end(name) {
      const aside = join(top, `unit-${++made}`);
      renameSync(join(root, name), aside);
      for (const file of readdirSync(aside)) truncateSync(join(aside, file));
    },
  };
}

/** Each value from `root`, until the test ends. */
function observing(t, root, pauseMs = PAUSE_MS) {
  const seen = [];
  const stop = observeRunningApps((value) => seen.push(value), () => seen.push("noService"), { folder: root, interval: pauseMs });
  t.after(stop);
  const next = async (what, is) => {
    await until(() => seen.length > 0 && is(seen.at(-1)), `${what}; last ${JSON.stringify(seen.at(-1))}`);
    return seen.at(-1);
  };
  return { seen, stop, next };
}

test("the testing reader requires its own folder and interval", () => {
  const read = (options) => observeRunningApps(assert.fail, assert.fail, options);
  assert.throws(() => read({ interval: PAUSE_MS }), TypeError);
  assert.throws(() => read({ folder: top }), TypeError);
});

/** How many of the test's files this process holds open, those of a unit that ended among them. */
const held = () => readdirSync("/proc/self/fd").filter((fd) => {
  try {
    return readlinkSync(`/proc/self/fd/${fd}`).startsWith(top);
  } catch {
    return false;
  }
}).length;

// The examples of the two Rust readers of a unit's name, the system helper's (units.rs) and the
// compositor's (awake.rs). The compositor alone wants a dot in an ASCII id, as what it grants goes by
// the id, and reads slices, as it asks where a client's process is: so "vlc" and "café" are apps here.
const NAMED = [
  ["app-com.rougeos.Files.service", "com.rougeos.Files"],
  ["app-org.example.Photos.service", "org.example.Photos"],
  ["app-org.example.Photos@7.service", "org.example.Photos"],
  ["app-org.example.App@autostart.service", "org.example.App"],
  ["app-org.example.App@.service", "org.example.App"],
  ["app-vlc@1.service", "vlc"],
  [String.raw`app-org.example.An\x2dApp@1.service`, "org.example.An-App"],
  [String.raw`app-org.example.An\x2DApp.service`, "org.example.An-App"],
  ["app-org.example.App-1234.scope", "org.example.App"],
  ["app-org.example.App-a1b2.scope", "org.example.App"],
  ["app-shell-org.example.App-1234.scope", "org.example.App"],
  ["app-shell-org.example.App.service", "org.example.App"],
  ["app-flatpak-org.example.Photos-12.scope", "org.example.Photos"],
  [String.raw`app-org.example.An\x2dApp-1234.scope`, "org.example.An-App"],
  [String.raw`app-my\x2dshell-org.example.App@7.service`, "org.example.App"],
  ["app-gnome-org.example.App-8123.scope", "org.example.App"],
  [String.raw`app-caf\xc3\xa9@1.service`, "café"],
];

const UNNAMED = [
  "dbus.service", "dbus.socket", "org.example.App.service", "run-u12.service", "vte-spawn-1.scope", "app.unrelated",
  "app-.service", "app-1234.scope", "app-org.example.App.scope", "app-org.example.App", "app-org.example.App.slice",
  String.raw`app-dbus\x2d:1.6\x2dorg.a11y.atspi.Registry.slice`,
  // An escape cut short or no number, bytes that are no text, characters no window's id has.
  String.raw`app-a\x2`, String.raw`app-a\xzz.service`, String.raw`app-a\b\x.service`, String.raw`app-a\xff@1.service`, String.raw`app-\xff.service`,
  String.raw`app-a\x0a@1.service`, String.raw`app-a\xe2\x80\xae.service`,
];

test("the app a unit belongs to, by its name", async (t) => {
  const s = slice();
  // Each unit's own memory, so that an app's sum says which units it has.
  const units = [...NAMED.map(([unit]) => unit), ...UNNAMED];
  units.forEach((unit, i) => s.start(unit, 1, 1000 * (i + 1)));
  const want = new Map();
  NAMED.forEach(([, id], i) => want.set(id, (want.get(id) ?? 0) + 1000 * (i + 1) + 23));
  const { next } = observing(t, s.root);
  const value = await next("a reading", () => true);
  assert.deepEqual(value.map((app) => [app.id, app.memory]), [...want].sort((a, b) => (a[0] < b[0] ? -1 : 1)));
});

test("an app of two units is their sum; one left, none, and the same id again", async (t) => {
  const s = slice();
  s.start("app-com.example.Film@one.service", 5_000_000, 1000);
  s.start("app-com.example.Film@two.service", 7_000_000, 500);
  s.start("app-com.example.Notes.service", 100, 10);
  s.start("app.unrelated", 1, 1);
  const { seen, next } = observing(t, s.root);
  await next("the first reading", () => true);
  assert.deepEqual(seen[0], [
    { id: "com.example.Film", cpu: undefined, memory: 1546 },
    { id: "com.example.Notes", cpu: undefined, memory: 33 },
  ], "nothing to count from yet, and by id");
  const idle = await next("a second reading", (v) => v[0].cpu !== undefined);
  assert.deepEqual(idle.map((app) => app.cpu), [0, 0], "0 is known, once there is something to count from");

  s.use("app-com.example.Film@one.service", 5_020_000, 1000);
  s.use("app-com.example.Film@two.service", 7_010_000, 500);
  const busy = await next("the time used", (v) => v[0].cpu > 0);
  assert.ok(busy[0].cpu < 30_000 / (PAUSE_MS * 1000) + 0.01, `never more than was used: ${busy[0].cpu}`);

  s.end("app-com.example.Film@two.service");
  const one = await next("one unit left", (v) => v[0].memory === 1023);
  assert.ok(one[0].cpu >= 0, "the unit that ended takes nothing from the one left");

  s.end("app-com.example.Film@one.service");
  await next("its end", (v) => v.length === 1 && v[0].id === "com.example.Notes");

  const from = seen.length;
  s.start("app-com.example.Film@one.service", 9_000_000, 1);
  await next("its second start", (v) => v.length === 2);
  assert.equal(seen.slice(from).find((v) => v.length === 2)[0].cpu, undefined, "nothing to count from in a new life");
});

test("a unit that waits is not counted, and no unit before the starts are told", async (t) => {
  const s = slice();
  const first = "app-com.example.Film@1.service", second = "app-com.example.Film@2.service", notes = "app-com.example.Notes@3.service";
  s.start(first, 1000, 10);
  s.start(second, 1000, 500);
  let tell;
  let isStopped = false;
  const seen = [], values = [];
  const stop = observeWithStarts((value) => { values.push(value); seen.push(value.map((app) => [app.id, app.memory])); }, () => seen.push("noService"), s.root, 20,
    (onStarts) => {
      tell = onStarts;
      return () => (isStopped = true);
    });
  t.after(stop);
  const next = (what, want) => until(() => JSON.stringify(seen.at(-1)) === JSON.stringify(want), `${what}; last ${JSON.stringify(seen.at(-1))}`);
  await sleep(150);
  assert.deepEqual(seen, [], "nothing until the starts are told");

  tell([{ unit: first }, { unit: second, isWaiting: true }]);
  await next("the one that runs", [["com.example.Film", 33]]);
  tell([{ unit: first }, { unit: second }]);
  await next("both, once it has started", [["com.example.Film", 556]]);
  tell([{ unit: first, isWaiting: true }, { unit: second, isWaiting: true }]);
  await next("no app at all", []);

  // One that the starts do not tell of is counted from its second reading.
  s.start(notes, 1, 1);
  await next("an untold unit", [["com.example.Notes", 24]]);
  const firstTold = values.flat().find((app) => app.id === "com.example.Notes");
  assert.notEqual(firstTold.cpu, undefined, "not at its first reading, which has nothing to count from");

  // Where nothing tells the starts, every unit counts.
  tell(undefined);
  await next("all of them", [["com.example.Film", 556], ["com.example.Notes", 24]]);
  stop();
  assert.ok(isStopped);
});

test("a unit that ends and starts again between two readings is counted from nothing", async (t) => {
  const s = slice();
  const name = "app-com.example.Notes.service";
  s.start(name, 1000, 10);
  const { seen, next } = observing(t, s.root, 300);
  await next("a reading to count from", (v) => v[0].cpu === 0);
  const from = seen.length;
  s.end(name);
  // More than the last life had counted: only the file tells the two apart.
  s.start(name, 900_000, 20);
  await next("the new life", (v) => v[0]?.memory === 43);
  assert.deepEqual(seen.slice(from).find((v) => v[0]?.memory === 43), [{ id: "com.example.Notes", cpu: undefined, memory: 43 }]);
});

test("what cannot be read is not known, and makes its app's sum so; the other figure stays", async (t) => {
  const s = slice();
  s.start("app-com.example.Film@one.service", 1000, 10);
  s.start("app-com.example.Film@two.service", 1000, 10);
  const { next } = observing(t, s.root);
  await next("both figures", (v) => v[0].cpu === 0 && v[0].memory === 66);
  const memory = join(s.root, "app-com.example.Film@two.service/memory.stat");
  truncateSync(memory);
  rmSync(memory);
  await next("memory not known", (v) => v[0].memory === undefined && v[0].cpu === 0);
  s.use("app-com.example.Film@two.service", 1000, 20);
  await next("memory again", (v) => v[0].memory === 76 && v[0].cpu === 0);
  put(memory, "anon 20\nfile 900000\nshmem 3\n");
  await next("one field that is not there", (v) => v[0].memory === undefined && v[0].cpu === 0);
  s.use("app-com.example.Film@two.service", 400, 20);
  await next("a count that went back", (v) => v[0].cpu === undefined && v[0].memory === 76);
  await next("counted from there", (v) => v[0].cpu === 0);
});

test("a unit whose memory the kernel has not counted yet: not known, not 0", async (t) => {
  const s = slice();
  const name = "app-com.example.Notes.service";
  s.start(name, 1000, 10);
  writeFileSync(join(s.root, name, "memory.stat"), "anon 0\nfile 0\nkernel 0\nshmem 0\n");
  const { seen, next } = observing(t, s.root);
  await next("a figure", (v) => v[0].cpu === 0);
  assert.deepEqual(seen.map((v) => v[0].memory), [undefined, undefined]);
  s.use(name, 1000, 10);
  await next("counted", (v) => v[0].memory === 33 && v[0].cpu === 0);
});

test("no app.slice is no service, said once, and its coming is seen", async (t) => {
  const s = slice();
  const away = `${s.root}-away`;
  s.start("app-com.example.Notes.service", 1, 1);
  renameSync(s.root, away);
  const { seen, next } = observing(t, s.root, 20);
  await next("no service", (v) => v === "noService");
  await sleep(100);
  assert.deepEqual(seen, ["noService"]);
  renameSync(away, s.root);
  await next("the apps", (v) => v.length === 1);
});

test("nothing is said when nothing changes, and nothing after the end", async (t) => {
  const s = slice();
  s.start("app-com.example.Notes.service", 1, 1);
  const { seen, stop, next } = observing(t, s.root, 20);
  assert.deepEqual(seen, [], "never at once");
  await next("a figure", (v) => v[0].cpu === 0);
  await sleep(100);
  assert.equal(seen.length, 2);
  stop();
  s.use("app-com.example.Notes.service", 1, 99);
  await sleep(100);
  assert.equal(seen.length, 2);
});

test("no file is held once it is over, nor for a unit that ended", { skip: process.platform !== "linux" && "the kernel's list of open files is Linux's" }, async (t) => {
  const s = slice();
  s.start("app-com.example.Film.service", 1, 1);
  s.start("app-com.example.Notes.service", 1, 1);
  const { stop, next } = observing(t, s.root, 20);
  await next("both", (v) => v.length === 2);
  await until(() => held() === 4, "the files of both, and none of an earlier test's");
  s.end("app-com.example.Film.service");
  await next("one", (v) => v.length === 1);
  assert.equal(held(), 2);
  stop();
  await until(() => held() === 0, "its files to be closed");
});

test("in an app's one bundled file, as the build makes it", async () => {
  const s = slice();
  s.start("app-com.example.Notes.service", 1, 1);
  const entry = join(top, "entry.ts");
  // Without it the build takes the nearest folder above that has one for the app, up to the root of the disk.
  writeFileSync(join(top, "package.json"), "{}");
  const source = fileURLToPath(new URL("../src/runningApps.ts", import.meta.url));
  writeFileSync(entry, `import { observeRunningApps } from ${JSON.stringify(source)};
    const stop = observeRunningApps((value) => { console.log(JSON.stringify(value)); stop(); clearTimeout(late); }, () => console.log("no service"), ${JSON.stringify(s.root)});
    const late = setTimeout(() => {}, 10_000);`);
  const { bundle } = await import("../../cli/node/build.mjs");
  const outfile = join(top, "bundle.mjs");
  await bundle({ entry, outfile });
  assert.deepEqual(JSON.parse(execFileSync(process.execPath, [outfile], { encoding: "utf8" })), [{ id: "com.example.Notes", memory: 24 }]);
});

/** Why there are no real units here, or false. */
function noSession() {
  if (process.platform !== "linux") return "no service manager on this system";
  try {
    execFileSync("systemctl", ["--user", "show-environment"], { stdio: "ignore" });
    return false;
  } catch {
    return "no service manager for this user";
  }
}

test("real units: the service manager's own count, and a restart under the same name", { skip: noSession() }, async (t) => {
  const id = `com.example.KitTest${process.pid}`;
  const unit = `app-${id}.service`;
  const run = (script) => execFileSync("systemd-run", ["--user", "--quiet", "--collect", "--slice=app.slice", `--unit=${unit}`, "-p", "RuntimeMaxSec=60", "sh", "-c", script]);
  const stopUnit = () => execFileSync("systemctl", ["--user", "stop", unit], { stdio: "ignore" });
  const counted = () => Number(execFileSync("systemctl", ["--user", "show", "-P", "CPUUsageNSec", unit], { encoding: "utf8" })) / 1e6;
  t.after(() => { try { stopUnit(); } catch {} });
  run("while :; do :; done");
  const seen = [];
  t.after(watch(apps.running, () => seen.push({ at: performance.now(), counted: counted(), state: current(apps.running) })));
  const mine = (state) => state.kind === "value" ? state.value.find((app) => app.id === id) : undefined;
  await until(() => seen.filter((s) => mine(s.state)?.cpu !== undefined).length >= 3, "three figures", 20_000);
  const figures = seen.filter((s) => mine(s.state) !== undefined);
  // The work read lies between what the service manager counted inside that time and around it: it is
  // asked after each reading, however late that comes on a busy machine.
  const total = figures.slice(1).reduce((sum, s, i) => sum + mine(s.state).cpu * (s.at - figures[i].at), 0);
  const [least, most] = [figures.at(-2).counted - figures[0].counted, figures.at(-1).counted];
  assert.ok(total > least * 0.9 && total < most * 1.1, `${total.toFixed(0)} ms read, ${least.toFixed(0)} to ${most.toFixed(0)} ms counted`);
  await until(() => mine(current(apps.running)).memory !== undefined, "its memory", 20_000);
  const { memory: bytes } = mine(current(apps.running));
  assert.ok(bytes > 10_000 && bytes < 10_000_000, `a shell holds something: ${bytes}`);

  const from = seen.length;
  const uid = process.getuid();
  const kept = openSync(`/sys/fs/cgroup/user.slice/user-${uid}.slice/user@${uid}.service/app.slice/${unit}/cpu.stat`);
  t.after(() => closeSync(kept));
  stopUnit();
  run("sleep 50");
  assert.throws(() => readSync(kept, Buffer.alloc(100), 0, 100, 0), { code: "ENODEV" }, "a file kept open ends with its unit, whatever has its name now");
  await until(() => seen.slice(from).some((s) => mine(s.state)?.cpu !== undefined), "the new life's first figure", 20_000);
  const life = seen.slice(from).map((s) => mine(s.state)).filter((app) => app !== undefined);
  assert.equal(life[0].cpu, undefined, "counted from nothing");
  assert.ok(life.find((app) => app.cpu !== undefined).cpu < 0.2, "and not from the last life");
  stopUnit();
  await until(() => mine(current(apps.running)) === undefined, "its end");
});
