// The running copies of each app (src/appCopies.ts) over control groups and processes laid out as the
// kernel does, and what the desktop keeps of each start (src/appStarts.ts). Run with Node's type
// stripping.
import { test } from "node:test";
import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, symlinkSync, utimesSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";
import { forget, observeCopies, readSeen } from "../src/appCopies.ts";
import { appStartsKeeper } from "../src/appStarts.ts";

const top = realpathSync(mkdtempSync(join(tmpdir(), "kit-app-copies-test-")));
process.on("exit", () => rmSync(top, { recursive: true, force: true }));
let made = 0;

const put = (path, text) => {
  mkdirSync(dirname(path), { recursive: true });
  writeFileSync(path, text);
};

/** A computer: its control groups, its processes, its data folders. */
function computer(t) {
  const root = join(top, `c${++made}`);
  const places = { slice: join(root, "app.slice"), proc: join(root, "proc"), intervalMs: 20, seenFile: join(root, "seen.json"), dataFolders: [join(root, "data"), join(root, "usr")] };
  mkdirSync(places.slice, { recursive: true });
  let runs = [];
  const watchers = new Set();
  const told = [];
  let stop;
  t.after(() => stop?.());
  return {
    root, places, told,
    /** A unit's control group, with what it holds and who is in it. */
    group(unit, { memory = 100, pids = [] } = {}) {
      put(join(places.slice, unit, "cpu.stat"), "usage_usec 1000\n");
      put(join(places.slice, unit, "memory.stat"), `anon ${memory}\nkernel 0\nshmem 0\n`);
      put(join(places.slice, unit, "cgroup.procs"), pids.map((pid) => `${pid}\n`).join(""));
    },
    process(pid, parent, group = "app.slice/x.scope") {
      put(join(places.proc, `${pid}`, "stat"), `${pid} (a) b) S ${parent} 1 1\n`);
      put(join(places.proc, `${pid}`, "cgroup"), `0::/user.slice/${group}\n`);
    },
    /** A process inside a Flatpak of `commit`, installed where `active` says. */
    sandbox(pid, id, commit) {
      const branch = join(root, "flatpak/app", id, "x86_64/stable");
      put(join(places.proc, `${pid}`, "root/.flatpak-info"), `[Application]\nname=${id}\n\n[Instance]\napp-path=${branch}/${commit}/files\napp-commit=${commit}\n`);
      return {
        installed(active) {
          mkdirSync(branch, { recursive: true });
          rmSync(join(branch, "active"), { force: true });
          if (active) symlinkSync(active, join(branch, "active"));
        },
      };
    },
    runs(next) {
      runs = next;
      for (const tell of watchers) tell(runs);
    },
    watch() {
      stop = observeCopies((tell) => {
        watchers.add(tell);
        tell(runs);
        return () => watchers.delete(tell);
      }, places, (value) => told.push(value.copies), () => told.push("noService"));
    },
    /** The copies once `isSo` of them. */
    async until(isSo, what) {
      const end = performance.now() + 5000;
      let last;
      for (;;) {
        last = told.at(-1);
        if (last !== undefined && isSo(last)) return last;
        assert.ok(performance.now() < end, `waited for ${what}: ${JSON.stringify(last)}`);
        await sleep(5);
      }
    },
  };
}

const run = (id, start, unit, more) => ({ id, start, unit, state: "running", since: 1000, ...more });
const SERVICE = "app-org.a.Maps@1.service", SECOND = "app-org.a.Maps@2.service", SCOPE = "app-flatpak-org.a.Maps-7.scope";

test("each launch is a copy of its own, with its own readings", async (t) => {
  const it = computer(t);
  it.group(SERVICE, { memory: 100, pids: [10] });
  it.group(SECOND, { memory: 30, pids: [11] });
  it.runs([run("org.a.Maps", "a", SERVICE), run("org.a.Maps", "b", SECOND, { since: 2000 })]);
  it.watch();
  const copies = await it.until((all) => all[0]?.cpu !== undefined, "a second reading");
  assert.deepEqual(copies.map((c) => [c.start, c.starts, c.startedAt, c.memory, c.cpu, c.isLaunchUnsure, c.name]), [
    ["a", ["a"], 1000, 100, 0, undefined, undefined], ["b", ["b"], 2000, 30, 0, undefined, undefined],
  ]);
});

test("an end and a start are told with no reading between", async (t) => {
  const it = computer(t);
  it.places.intervalMs = 60_000;
  it.group(SERVICE, { pids: [10] });
  it.runs([run("org.a.Maps", "a", SERVICE)]);
  it.watch();
  await it.until((all) => all.length === 1, "the first reading");
  it.runs([run("org.a.Maps", "a", SERVICE), run("org.a.Maps", "b", SECOND)]);
  assert.deepEqual(it.told.at(-1).map((c) => [c.start, c.memory]), [["a", undefined], ["b", undefined]]);
  it.runs([]);
  assert.deepEqual(it.told.at(-1), []);
});

test("a reading is of the start that the unit has now, or is not known", async (t) => {
  const it = computer(t);
  it.group(SERVICE, { memory: 100, pids: [10] });
  it.runs([run("org.a.Maps", "a", SERVICE)]);
  it.watch();
  await it.until((all) => all[0]?.memory === 100, "the reading");
  it.runs([run("org.a.Maps", "new", SERVICE)]);
  // The group still holds what the last start held, as a reading begun before the start was told would.
  await it.until((all) => all[0]?.start === "new", "the new start");
  assert.equal(it.told.find((all) => all[0]?.start === "new")[0].memory, undefined);
  it.group(SERVICE, { memory: 40, pids: [12] });
  await it.until((all) => all[0]?.memory === 40, "its own");
});

test("a sandbox's two units are one copy only where the processes prove it", async (t) => {
  const it = computer(t);
  // The launcher's process moved to the scope; the sandbox is its child.
  it.group(SERVICE, { memory: 0, pids: [] });
  it.group(SCOPE, { memory: 200, pids: [10, 20] });
  it.process(10, 1);
  it.process(20, 10);
  it.runs([run("org.a.Maps", "a", SERVICE, { pid: 10 }), run("org.a.Maps", "s", SCOPE, { since: 1100 })]);
  it.watch();
  const one = await it.until((all) => all.length === 1 && all[0].memory === 200, "one copy");
  assert.deepEqual([one[0].start, one[0].starts, one[0].startedAt, one[0].isLaunchUnsure], ["a", ["a", "s"], 1000, undefined]);

  // The same names and times, and no process between them, in a launch never seen whole.
  it.runs([run("org.a.Maps", "b", SERVICE, { pid: 99 }), run("org.a.Maps", "t", SCOPE, { since: 1100 })]);
  const two = await it.until((all) => all.length === 2 && all.every((c) => c.isLaunchUnsure), "two, unsure");
  assert.deepEqual(two.map((c) => c.starts).sort(), [["b"], ["t"]]);
});

test("a new sandbox's scope is not a row of its own while it is not read", async (t) => {
  const it = computer(t);
  it.group(SERVICE, { pids: [10] });
  it.process(10, 1);
  it.runs([run("org.a.Maps", "a", SERVICE, { pid: 10 })]);
  it.watch();
  await it.until((all) => all.length === 1, "the launch");
  const from = it.told.length;
  it.group(SCOPE, { pids: [10] });
  it.runs([run("org.a.Maps", "a", SERVICE, { pid: 10 }), run("org.a.Maps", "s", SCOPE)]);
  await it.until((all) => all[0].starts.length === 2, "one copy of two units");
  assert.deepEqual(it.told.slice(from).filter((all) => all.length !== 1 || all[0].isLaunchUnsure), []);
});

test("a launch that still waits is no copy, beside another of its app too, until it has started", async (t) => {
  const it = computer(t);
  it.group(SERVICE, { memory: 100, pids: [10] });
  it.group(SECOND, { memory: 30, pids: [11] });
  const running = run("org.a.Maps", "a", SERVICE), waiting = run("org.a.Maps", "b", SECOND, { pid: 11, state: "starting", isWaiting: true });
  it.runs([waiting]);
  it.watch();
  await it.until((all) => all.length === 0, "none");
  it.runs([running, waiting]);
  const one = await it.until((all) => all[0]?.cpu !== undefined, "the other copy");
  assert.deepEqual(one.map((c) => c.start), ["a"]);
  assert.deepEqual(it.told.filter((all) => all.some((c) => c.start === "b")), [], "never told");

  // It moved into its sandbox's scope, and waits no more.
  it.group(SERVICE, { memory: 100, pids: [10] });
  it.group(SECOND, { memory: 0, pids: [] });
  it.group(SCOPE, { memory: 200, pids: [11] });
  it.process(11, 1);
  it.runs([running, run("org.a.Maps", "b", SECOND, { pid: 11 }), run("org.a.Maps", "s", SCOPE)]);
  const two = await it.until((all) => all.length === 2 && all[1].memory === 200, "both");
  assert.deepEqual(two.map((c) => c.starts), [["a"], ["b", "s"]]);
});

test("a launch once seen whole stays one copy of one id as it ends", async (t) => {
  const it = computer(t);
  it.group(SERVICE, { pids: [] });
  it.group(SCOPE, { pids: [10, 20] });
  it.process(10, 1);
  it.process(20, 10);
  const scope = run("org.a.Maps", "s", SCOPE, { since: 1100 });
  it.runs([run("org.a.Maps", "a", SERVICE, { pid: 10 }), scope]);
  it.watch();
  await it.until((all) => all.length === 1 && all[0].starts.length === 2, "one copy");
  const from = it.told.length;
  // The manager says no main process any more, and then the unit is gone.
  it.runs([run("org.a.Maps", "a", SERVICE), scope]);
  it.runs([scope]);
  assert.deepEqual(it.told.slice(from).map((all) => all.map((c) => [c.start, c.starts, c.startedAt, c.isLaunchUnsure])), [
    [["a", ["a", "s"], 1000, undefined]], [["a", ["s"], 1000, undefined]],
  ]);
});

test("what the portal started cannot be told, and two launches from a terminal can", async (t) => {
  const it = computer(t);
  const other = "app-flatpak-org.a.Maps-8.scope";
  it.group(SCOPE, { pids: [20] });
  it.group(other, { pids: [30] });
  it.process(20, 1);
  it.process(30, 31);
  it.process(31, 1, "app.slice/flatpak-portal.service");
  it.runs([run("org.a.Maps", "s", SCOPE)]);
  it.watch();
  await it.until((all) => all[0]?.memory !== undefined && all[0].isLaunchUnsure === undefined, "one from a terminal");
  it.runs([run("org.a.Maps", "s", SCOPE), run("org.a.Maps", "p", other)]);
  await it.until((all) => all.length === 2 && all.every((c) => c.isLaunchUnsure && c.memory !== undefined), "unsure");
});

test("whether a copy runs what is installed now", async (t) => {
  const it = computer(t);
  it.group(SCOPE, { pids: [20] });
  it.process(20, 1);
  const flatpak = it.sandbox(20, "org.a.Maps", "0a1");
  flatpak.installed("0a1");
  it.runs([run("org.a.Maps", "s", SCOPE)]);
  it.watch();
  await it.until((all) => all[0]?.isInstalled === true, "installed");
  flatpak.installed("0b2");
  await it.until((all) => all[0]?.isInstalled === false, "another version");
  flatpak.installed(undefined);
  await it.until((all) => all[0]?.isInstalled === false, "gone");
});

test("the desktop keeps the name a start had when it saw it, and no other", async (t) => {
  const it = computer(t);
  const entry = join(it.root, "data/applications/org.a.Maps.desktop");
  put(entry, "one");
  utimesSync(entry, 100, 100);
  put(join(it.root, "usr/applications/org.a.Files.desktop"), "");
  const keeper = appStartsKeeper(it.places);
  const early = run("org.a.Maps", "early", SERVICE), seen = run("org.a.Maps", "seen", SECOND);
  keeper.runs([early]);
  keeper.runs([early, seen]);
  keeper.names(new Map([["org.a.Maps", "Maps"]]));
  keeper.names(new Map([["org.a.Maps", "Karten"]]));
  keeper.runs([early, seen]);
  assert.deepEqual([...readSeen(it.places.seenFile)].map(([start, one]) => [start, one.name]), [["seen", "Maps"]]);

  it.group(SECOND, { pids: [10] });
  it.runs([seen]);
  it.watch();
  await it.until((all) => all[0]?.name === "Maps" && all[0].isInstalled === true, "named, installed");
  utimesSync(entry, 200, 200);
  await it.until((all) => all[0]?.isInstalled === false, "installed again");

  // The desktop starts again: what it had seen stays, and what has ended goes.
  const again = appStartsKeeper(it.places);
  again.runs([seen]);
  assert.equal(readSeen(it.places.seenFile).get("seen")?.name, "Maps");
  again.runs([]);
  assert.equal(readFileSync(it.places.seenFile, "utf8"), "{}");
});

test("nothing is kept of units and starts that have ended", () => {
  const lives = new Map([["a.service", {}], ["b.service", {}]]);
  const joined = new Map([["scope-a", {}], ["scope-b", {}]]);
  forget([{ id: "a", start: "scope-a", unit: "a.service" }], lives, joined);
  assert.deepEqual([[...lives.keys()], [...joined.keys()]], [["a.service"], ["scope-a"]]);
});
