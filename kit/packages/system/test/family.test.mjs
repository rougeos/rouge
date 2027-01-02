// The helper's processes as the package runs them (src/family.ts), with a stand-in helper
// (fakeHelper.mjs): the first line's protocol, values and their identity, a helper that ends (its
// values unknown, then started again), a helper of another protocol (refused, not started again),
// the last watch's end (the helper's input closed, nothing started again), and a helper that ends
// after a newer one has started, which says nothing. Run with Node's type stripping.
import { after, afterEach, test } from "node:test";
import assert from "node:assert/strict";
import { existsSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { setTimeout as sleep } from "node:timers/promises";

const dir = mkdtempSync(join(tmpdir(), "kit-system-test-"));
const planFile = join(dir, "plan.json");
const logFile = join(dir, "log.txt");
writeFileSync(logFile, "");
process.env.KIT_SYSTEM_HELPER = join(dirname(fileURLToPath(import.meta.url)), "fakeHelper.mjs");
process.env.FAKE_HELPER_PLAN = planFile;
process.env.FAKE_HELPER_LOG = logFile;

const value = (family, state, v) => ({ source: `${family}.thing`, state, ...(v === undefined ? {} : { value: v }) });
const first = (family, protocol = 1) => ({ protocol, family });
writeFileSync(planFile, JSON.stringify({
  steady: { lines: [first("steady"), value("steady", "value", { n: 1 }), value("other", "value", { n: 9 })], then: "wait" },
  gone: { lines: [first("gone"), value("gone", "noService")], then: "wait" },
  crash: { lines: [first("crash"), value("crash", "value", { n: 2 })], then: "exit" },
  pages: { lines: [first("pages"), value("pages", "value", { n: 1 }), { source: "pages.second", state: "value", value: { n: 1 } },
    { source: "pages.second", state: "value", value: { n: 2 } }, { source: "pages.third", state: "noService" }], then: "wait" },
  soon: { lines: [first("soon"), value("soon", "value", { n: 1 })], then: "wait" },
  old: { lines: [first("old", 0), value("old", "value", { n: 3 })], then: "wait" },
  junk: { lines: ["not json", first("junk"), value("junk", "value", { n: 4 })], then: "wait" },
  writable: { lines: [first("writable"), value("writable", "value", { n: 5 })], then: "wait" },
  refusing: { lines: [first("refusing"), value("refusing", "value", { n: 6 })], then: "wait",
    answer: { result: "refused", detail: "Object '29' not found" } },
  silent: { lines: [first("silent"), value("silent", "value", { n: 7 })], then: "wait",
    answer: { result: "unknown", detail: "the session manager's tool did not answer in 2 s" } },
  garbled: { lines: [first("garbled"), value("garbled", "value", { n: 7 })], then: "wait", answer: { result: "perhaps" } },
  demand: { lines: [first("demand"), value("demand", "value", { n: 8 }), { source: "demand.extra", state: "value", value: { n: 80 } }], then: "wait",
    unwatchedLines: [{ source: "demand.extra", state: "value", value: { n: 81 } }, value("demand", "value", { n: 9 })] },
  player: { lines: [first("player"), { source: "player.current", state: "value",
    value: { isPresent: true, player: 1, state: "playing", length: 200, position: { seconds: 30, rate: 1 } } }], then: "wait" },
  units: { lines: [first("units"), { source: "apps.runs", state: "value", value: { runs: [], ends: [] } }], then: "wait" },
  session: { lines: [first("session"), { source: "session.unfinishedWork", state: "value",
    value: { apps: [{ app: "org.example.One", summaries: ["Copying", 3] }, { app: 4 }, null], hasOthers: true } }], then: "wait" },
  apps: { lines: [first("apps"), { source: "apps.names", state: "value", value: { apps: [["org.example.One", "One", 1]], iconFolders: [] } }], then: "wait" },
}));

const { watch: watchSource, apps, askToEnd, current, forceQuit, write, player, loginSession, suspendComputer } = await import("../src/index.ts");
// Every watch ends with its test, a failed one too, so that no test runs beside another's helper.
const stops = new Set();
const watch = (...of) => {
  const stop = watchSource(...of);
  stops.add(stop);
  return stop;
};
afterEach(() => {
  for (const stop of stops) stop();
  stops.clear();
});
const source = (family) => ({ family, name: `${family}.thing`, read: (json) => ({ n: json?.n }), write: (v) => v });
const starts = (family) => readFileSync(logFile, "utf8").split("\n").filter((l) => l === `${family} started`).length;
const ends = (family) => readFileSync(logFile, "utf8").split("\n").filter((l) => l === `${family} ended`).length;
const ended = (family) => ends(family) > 0;
/** Changes what the next helper of `family` does; those already started keep what they read. */
const plan = (family, does) => writeFileSync(planFile, JSON.stringify({ ...JSON.parse(readFileSync(planFile, "utf8")), [family]: does }));

// A test that fails may leave a helper running, whose open input would keep this process for ever:
// the failure is to be read, not waited on.
after(() => void setTimeout(() => process.exit(), 1000).unref());

// The real wait, for the tests that mock the timers.
const realSleep = sleep;
const childProcess = process.getBuiltinModule("node:child_process");

/** For a test that shows that no helper is started again: the timers are mocked, so that every pause
 *  there could be is over at once. `heard` waits until the first `count` helpers' ends have been heard
 *  here, and gives the number started; `pass` moves an hour on. */
function startedHelpers(t) {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const spawn = t.mock.method(childProcess, "spawn");
  const count = () => spawn.mock.callCount();
  return {
    count,
    heard: (ends) => until(() => spawn.mock.calls.slice(0, ends).every(({ result }) => result.exitCode !== null), "the ends to be heard"),
    pass: () => t.mock.timers.tick(3_600_000),
  };
}

/** The limit is for what never comes: starting a process alone can take seconds on a busy machine. */
async function until(predicate, what, ms = 60_000) {
  const end = Date.now() + ms;
  while (!predicate()) {
    if (Date.now() > end) assert.fail(`timed out waiting for ${what}`);
    await realSleep(10);
  }
}

test("a start of an app is ended with nothing else watching, and the helper goes after its answer", async () => {
  assert.deepEqual(await forceQuit("a1"), { kind: "done" });
  assert.match(readFileSync(logFile, "utf8"), /^units write {"end":"a1"}$/m);
  await until(() => ended("units"), "the helper's end");
  assert.deepEqual([starts("units"), ends("units")], [1, 1]);
  plan("units", { lines: [first("units")], then: "wait", answer: { result: "refused", detail: "it does not end" } });
  assert.deepEqual(await forceQuit("a1"), { kind: "refused", detail: "it does not end" });
  await askToEnd("a1");
  assert.match(readFileSync(logFile, "utf8"), /^units write {"end":"a1","gently":true}$/m);
});

test("work under way is served while it is watched, and sleep is one write", async () => {
  assert.deepEqual(await suspendComputer(), { kind: "done" });
  assert.match(readFileSync(logFile, "utf8"), /^session write true$/m);
  await until(() => ends("session") === 1, "the helper's end");
  assert.doesNotMatch(readFileSync(logFile, "utf8"), /^session watch .*unfinishedWork/m, "sleep alone has nothing read");
  watch(loginSession.unfinishedWork, () => {});
  await until(() => current(loginSession.unfinishedWork).kind === "value", "the work");
  assert.deepEqual(current(loginSession.unfinishedWork).value, { apps: [{ app: "org.example.One", summaries: ["Copying"] }], hasOthers: true });
  // The stand-in's value comes with its start, before it reads what it is asked to watch.
  await until(() => /^session watch \["session.unfinishedWork"\]$/m.test(readFileSync(logFile, "utf8")), "the watch in the helper's log");
  assert.deepEqual(await suspendComputer(), { kind: "done" });
});

test("a refused sleep says what holds it", async () => {
  plan("session", { lines: [first("session"), { source: "session.sleep", state: "value", value: { apps: [{ app: "org.example.One", summaries: [] }], hasOthers: false } }],
    then: "wait", answer: { result: "refused", detail: "it is held" } });
  // Its value comes with the helper's start here, and the real one's before its answer.
  assert.deepEqual(await suspendComputer(), { kind: "refused", apps: [{ app: "org.example.One", summaries: [] }], hasOthers: false });
});

test("a value, the same object until it changes; the last watch's end closes the helper", async (t) => {
  const helpers = startedHelpers(t);
  const s = source("steady");
  assert.deepEqual(current(s), { kind: "unknown" });
  let changes = 0;
  const stop = watch(s, () => changes++);
  await until(() => current(s).kind === "value", "a value");
  assert.deepEqual(current(s), { kind: "value", value: { n: 1 } });
  assert.equal(current(s), current(s));
  assert.equal(changes, 1, "a line for another source is not this one's change");
  stop();
  assert.deepEqual(current(s), { kind: "unknown" });
  await until(() => ended("steady"), "the helper to end");
  assert.match(readFileSync(logFile, "utf8"), /^steady pools 2$/m, "started with two memory pools (T522)");
  assert.equal(process.env.MALLOC_ARENA_MAX, undefined, "and the app itself is not changed");
  await helpers.heard(1);
  helpers.pass();
  assert.equal(helpers.count(), 1, "not started again after the last watch");
});

test("no service is its own state, not unknown", async () => {
  const s = source("gone");
  const stop = watch(s, () => {});
  await until(() => current(s).kind !== "unknown", "a state");
  assert.deepEqual(current(s), { kind: "noService" });
  stop();
});

test("a source of the app's own says no service, and has a value again after it", () => {
  let say;
  const s = { family: "own", name: "own.thing", observe: (onValue, onNoService) => { say = { onValue, onNoService }; return () => {}; } };
  const seen = [];
  const stop = watch(s, () => seen.push(current(s)));
  assert.deepEqual(current(s), { kind: "unknown" });
  say.onNoService();
  say.onValue(1);
  say.onNoService();
  assert.deepEqual(seen, [{ kind: "noService" }, { kind: "value", value: 1 }, { kind: "noService" }]);
  stop();
  assert.deepEqual(current(s), { kind: "unknown" });
});

for (const order of [["names", "running"], ["running", "names"]]) {
  // On a system with no session to read, what runs is no service: read all the same.
  test(`the apps' ${order[0]}, then the apps' ${order[1]}: both have their value`, async () => {
    const [stopFirst] = order.map((source) => watch(apps[source], () => {}));
    const isKnown = (source) => current(apps[source]).kind !== "unknown";
    await until(() => isKnown("names") && isKnown("running"), "both");
    assert.equal(current(apps.names).value.names.get("org.example.One"), "One");
    stopFirst();
    assert.deepEqual(order.map(isKnown), [false, true], "the end of one is not the other's");
  });
}

test("a helper that ends: its values unknown, then it starts again after a pause", async () => {
  const s = source("crash");
  const seen = [];
  const stop = watch(s, () => seen.push(current(s).kind));
  await until(() => starts("crash") >= 2, "a second start");
  await until(() => seen.filter((k) => k === "value").length >= 2, "the value again");
  assert.deepEqual(seen.slice(0, 3), ["value", "unknown", "value"]);
  stop();
});

test("a watch that comes as the last one ends: one new helper, and the old one's end is not its", async (t) => {
  const helpers = startedHelpers(t);
  const s = source("soon");
  const stop = watch(s, () => {});
  await until(() => current(s).kind === "value", "a value");
  stop();
  const seen = [];
  const stopAgain = watch(s, () => seen.push(current(s).kind));
  await until(() => ended("soon") && current(s).kind === "value", "the old helper's end and the new one's value");
  await helpers.heard(1);
  // Past the pause after which a helper that ended by itself is started again.
  helpers.pass();
  assert.equal(helpers.count(), 2);
  assert.equal(starts("soon"), 2);
  assert.deepEqual(seen, ["value"]);
  stopAgain();
});

test("a helper of another protocol is refused and not started again", async (t) => {
  const helpers = startedHelpers(t);
  const s = source("old");
  const stop = watch(s, () => {});
  await until(() => ended("old"), "the refused helper to be ended");
  await helpers.heard(1);
  helpers.pass();
  assert.deepEqual(current(s), { kind: "unknown" });
  assert.equal(helpers.count(), 1);
  stop();
});

test("a first line that is not the protocol's is refused too", async () => {
  const s = source("junk");
  const stop = watch(s, () => {});
  await until(() => ended("junk"), "the refused helper to be ended");
  assert.deepEqual(current(s), { kind: "unknown" });
  stop();
});

test("a write: its answer, then the value read back", async () => {
  const s = source("writable");
  const stop = watch(s, () => {});
  await until(() => current(s).kind === "value", "a value");
  assert.deepEqual(await write(s, { n: 7 }), { kind: "done" });
  await until(() => current(s).kind === "value" && current(s).value.n === 7, "the value read back");
  assert.match(readFileSync(logFile, "utf8"), /writable write \{"n":7\}/);
  stop();
  assert.deepEqual(await write(s, { n: 8 }), { kind: "unavailable" }, "no helper: unavailable at once");
});

test("a refusal, in the service's words, and the value unchanged", async () => {
  const s = source("refusing");
  const stop = watch(s, () => {});
  await until(() => current(s).kind === "value", "a value");
  assert.deepEqual(await write(s, { n: 9 }), { kind: "refused", detail: "Object '29' not found" });
  assert.deepEqual(current(s), { kind: "value", value: { n: 6 } });
  stop();
});

test("a tool that did not answer: not known, with the helper's words", async () => {
  const s = source("silent");
  const stop = watch(s, () => {});
  await until(() => current(s).kind === "value", "a value");
  assert.deepEqual(await write(s, { n: 1 }), { kind: "unknown", detail: "the session manager's tool did not answer in 2 s" });
  stop();
});

test("an answer that cannot be read is not known, never unsent", async () => {
  const s = source("garbled");
  const stop = watch(s, () => {});
  await until(() => current(s).kind === "value", "a value");
  assert.deepEqual(await write(s, { n: 1 }), { kind: "unknown" });
  stop();
});

test("where the helper is looked for: the variable, beside the native module, desktop/system's build", async () => {
  const { helperCandidates } = await import("../src/family.ts");
  const kit = join(dirname(fileURLToPath(import.meta.url)), "../../..");
  const build = join(kit, "../desktop/system/target/release/kit-system");
  assert.deepEqual(helperCandidates({ KIT_SYSTEM_HELPER: "/a/kit-system", KIT_ADDON: "/b/addon/kit_node_host.node" }),
    ["/a/kit-system", "/b/addon/kit-system", build]);
  assert.deepEqual(helperCandidates({}), [build]);
  // The last is the helper's own workspace's build: its manifest is two folders up.
  assert.ok(existsSync(join(build, "../../../Cargo.toml")) && readFileSync(join(build, "../../../Cargo.toml"), "utf8").includes("helper"));
});

test("writes in flight when the helper ends are not known: it may have handed them on", async () => {
  const s = source("crash");
  const stop = watch(s, () => {});
  const answer = write(s, { n: 1 });
  assert.deepEqual(await answer, { kind: "unknown" });
  stop();
});

test("a helper that could not be started was handed nothing: unavailable", async (t) => {
  const before = process.env.KIT_SYSTEM_HELPER;
  // A file that is there and is no program.
  process.env.KIT_SYSTEM_HELPER = planFile;
  t.after(() => void (process.env.KIT_SYSTEM_HELPER = before));
  const s = source("noprogram");
  const stop = watch(s, () => {});
  assert.deepEqual(await write(s, { n: 1 }), { kind: "unavailable" });
  stop();
});

test("a position's time is stamped once, as its line comes, and kept for a watch that comes later", async () => {
  const before = performance.now();
  const stop = watch(player.current, () => {});
  await until(() => current(player.current).kind === "value", "the player");
  const arrived = performance.now();
  const first = current(player.current);
  const at = first.value.position.at;
  assert.ok(before <= at && at <= arrived, `stamped between the watch (${before}) and the value seen (${arrived}): ${at}`);
  await sleep(50);
  const stopLater = watch(player.current, () => {});
  assert.equal(current(player.current), first, "the same value for a later watch");
  assert.equal(current(player.current).value.position.at, at, "its own time, not the later watch's");
  stopLater();
  stop();
});

test("a source first watched after its helper has spoken has what was said last, until the helper is gone", async () => {
  // Stamped as the line comes, whenever it is read.
  const later = (name) => ({ family: "pages", name: `pages.${name}`, read: (json, at) => ({ n: json?.n, at }) });
  const [second, third] = [later("second"), later("third")];
  const stop = watch(source("pages"), () => {});
  await until(() => current(source("pages")).kind === "value", "the first value");
  await sleep(100);
  assert.deepEqual(current(second), { kind: "unknown" }, "nobody reads it yet");
  const before = performance.now();
  const stopSecond = watch(second, () => {});
  watch(third, () => {})();
  const read = current(second);
  assert.equal(read.value?.n, 2, "the last that was said");
  assert.ok(read.value.at < before, "with the time that it came at");
  assert.deepEqual(current(third), { kind: "noService" });
  watch(second, () => {});
  assert.equal(current(second), read, "the same object for a watch after it");
  assert.equal(starts("pages"), 1);

  // The next helper has said nothing of it yet.
  plan("pages", { lines: [first("pages"), value("pages", "value", { n: 5 })], then: "wait" });
  stops.forEach((each) => each());
  stop();
  stopSecond();
  watch(source("pages"), () => {});
  await until(() => current(source("pages")).value?.n === 5, "the next helper");
  watch(second, () => {});
  watch(later("fourth"), () => {});
  assert.deepEqual([current(second), current(later("fourth"))], [{ kind: "unknown" }, { kind: "unknown" }]);
});

test("what a helper said of a source that nobody read is not told once it has ended", async () => {
  plan("crash", { lines: [first("crash"), value("crash", "value", { n: 2 }), { source: "crash.second", state: "value", value: { n: 3 } }], then: "exit" });
  let saw = false;
  watch(source("crash"), () => { saw ||= current(source("crash")).kind === "value"; });
  await until(() => saw && current(source("crash")).kind === "unknown", "the helper's end");
  const second = { family: "crash", name: "crash.second", read: (json) => ({ n: json?.n }) };
  watch(second, () => {});
  assert.deepEqual(current(second), { kind: "unknown" });
});

test("a source served on demand: the helper is told when it is watched, and when it no longer is", async () => {
  const told = () => readFileSync(logFile, "utf8").split("\n").filter((l) => l.startsWith("demand watch ")).map((l) => JSON.parse(l.slice("demand watch ".length)));
  const plain = source("demand");
  const extra = { ...plain, name: "demand.extra", isOnDemand: true };
  const stopPlain = watch(plain, () => {});
  await until(() => current(plain).kind === "value", "the plain source");
  assert.deepEqual(told(), [], "nothing is said for a plain source");
  const stopFirst = watch(extra, () => {});
  const stopSecond = watch(extra, () => {});
  await until(() => told().length > 0, "the helper to be told");
  stopFirst();
  stopFirst();
  await sleep(100);
  assert.deepEqual(told(), [["demand.extra"]], "once, however many watch it, and until the last has gone");
  stopSecond();
  assert.deepEqual(current(extra), { kind: "unknown" }, "not kept from when it was served");
  assert.deepEqual(current(plain), { kind: "value", value: { n: 8 } });
  await until(() => told().length === 2, "the helper to be told again");
  assert.deepEqual(told()[1], []);
  // The helper had a line of it on its way as it heard that, and then one of the plain source.
  await until(() => current(plain).value?.n === 9, "what it says after that");
  assert.deepEqual(current(extra), { kind: "unknown" }, "nor what comes once nobody watches it");
  stopPlain();
  await until(() => ended("demand"), "the helper to end");
  // Watched from the start: told as soon as the helper is started.
  const stop = watch(extra, () => {});
  await until(() => told().length === 3 && current(extra).kind === "value", "the second helper");
  assert.deepEqual(told()[2], ["demand.extra"]);
  stop();
});

// An app that leaves a page and comes back at once (T793): the first helper was told to end, and is
// still running when the second has given its value. Here the first ends only when the test says.
test("a helper that ends late says nothing: its lines and its end are not its family's any more", async (t) => {
  const helpers = startedHelpers(t);
  const s = source("late");
  const mayEnd = join(dir, "late-may-end");
  const mayAnswer = join(dir, "late-may-answer");
  plan("late", { lines: [first("late"), value("late", "value", { n: 1 })], then: "wait", endWhen: mayEnd,
    // A value of its own, and an answer to every write there may be.
    lateLines: [value("late", "value", { n: 1 }), ...Array.from({ length: 100 }, (_, i) => ({ source: "late.thing", write: i + 1, result: "refused", detail: "late" }))] });
  const stopFirst = watch(s, () => {});
  await until(() => current(s).kind === "value", "the first helper's value");
  stopFirst();
  plan("late", { lines: [first("late"), value("late", "value", { n: 2 })], then: "wait", answerWhen: mayAnswer });
  const seen = [];
  const stop = watch(s, () => seen.push(current(s)));
  await until(() => current(s).kind === "value", "the second helper's value");
  assert.equal(ends("late"), 0, "the first is still running");
  const held = current(s);
  const answer = write(s, { n: 3 });
  writeFileSync(mayEnd, "");
  await until(() => ends("late") === 1, "the first helper to end");
  await helpers.heard(helpers.count() - 1);
  // Past the pause after which a helper that ended is started again.
  helpers.pass();
  assert.equal(current(s), held, "the value the second gave, the same object");
  assert.deepEqual(seen, [{ kind: "value", value: { n: 2 } }]);
  assert.equal(starts("late"), 2, "no third helper");
  writeFileSync(mayAnswer, "");
  assert.deepEqual(await answer, { kind: "done" }, "the write is the second's to answer");
  await until(() => current(s).value?.n === 3, "the value read back");
  stop();
  await until(() => ends("late") === 2, "the second helper to end");
});

test("left and come back to ten times quickly: one helper at the end, none after the last watch", async (t) => {
  const helpers = startedHelpers(t);
  const s = source("quick");
  plan("quick", { lines: [first("quick"), value("quick", "value", { n: 1 })], then: "wait" });
  for (let i = 0; i < 10; i++) {
    watch(s, () => {})();
    // The first have ended before the next starts; the last are still running when the one that
    // stays does.
    if (i < 5) await until(() => ends("quick") === i + 1, "its end");
  }
  const seen = [];
  const stop = watch(s, () => seen.push(current(s).kind));
  await until(() => starts("quick") === 11 && ends("quick") === 10, "the ten to have ended");
  await until(() => current(s).kind === "value", "the value");
  await helpers.heard(10);
  helpers.pass();
  assert.equal(helpers.count(), 11);
  assert.equal(starts("quick") - ends("quick"), 1, "one helper");
  assert.deepEqual(seen, ["value"]);
  stop();
  await until(() => starts("quick") === ends("quick"), "the last helper to end");
  await helpers.heard(11);
  helpers.pass();
  assert.equal(helpers.count(), 11);
  assert.equal(starts("quick"), 11);
  assert.equal(ends("quick"), 11);
});

test("a watcher that leaves and comes back as it hears that the helper ended: one helper started, not two", async (t) => {
  const helpers = startedHelpers(t);
  const s = source("again");
  plan("again", { lines: [first("again"), value("again", "value", { n: 1 })], then: "exit" });
  let stop = () => {};
  const comeBack = () => {
    if (current(s).kind !== "unknown") return;
    stop();
    plan("again", { lines: [first("again"), value("again", "value", { n: 2 })], then: "wait" });
    stop = watch(s, () => {});
  };
  stop = watch(s, comeBack);
  await until(() => current(s).value?.n === 2, "the second helper's value");
  await helpers.heard(1);
  helpers.pass();
  assert.equal(helpers.count(), 2);
  assert.equal(starts("again"), 2);
  stop();
  await until(() => ends("again") === 1, "the second helper to end");
});
