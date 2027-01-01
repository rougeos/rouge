// The environments' word of changes (src/environmentsChanges.ts) where there is no `requests` file, as
// in a sandbox: the lists follow by `Watch`, over the package's stand-in, on a clock that the test
// moves. No test waits for a time: each waits for what it is about to be seen.
import { test } from "node:test";
import assert from "node:assert/strict";
import { mkdtempSync, rmSync, symlinkSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { current, watch } from "../src/family.ts";
import { environmentsAt } from "../src/environments.ts";
import { startFakeEnvironments } from "../src/testing.ts";
import { testClock } from "../src/testClock.ts";

const ID = "0123456789ab";
const EDITOR = "org.example.Editor";
const START = { environments: [{ id: ID, name: "work", color: "red" }], links: { [EDITOR]: [ID] } };

async function until(isSo, what) {
  const giveUp = performance.now() + 30_000;
  while (!isSo()) {
    assert.ok(performance.now() < giveUp, `not seen: ${what}`);
    await new Promise((resolve) => setTimeout(resolve, 5));
  }
}

/** A stand-in, and the package over it as a sandbox sees it: the socket, and no file. `watching` are
 *  the `Watch` calls that came. */
async function sandboxed(t, start = START, file = "/nonexistent/requests") {
  const watching = [];
  const fake = await startFakeEnvironments(start, (call, serve) => {
    if (call.method === "Watch") watching.push(call);
    serve();
  });
  const stops = new Set();
  // The followers leave before the stand-in does.
  t.after(async () => {
    for (const stop of stops) stop();
    await fake.stop();
  });
  const clock = testClock();
  const at = environmentsAt({ file: file ?? fake.file, socket: { path: fake.path }, clock });
  const follow = (source) => {
    const stop = watch(source, () => {});
    stops.add(stop);
    return {
      name: () => current(source).value?.environments[0]?.name,
      color: () => current(source).value?.environments[0]?.color,
      kind: () => current(source).kind,
      stop: () => {
        stops.delete(stop);
        stop();
      },
    };
  };
  const calls = (method) => fake.calls.filter((one) => one === method).length;
  return { fake, clock, watching, follow, calls, at };
}

test("a rename and a color are seen without a press, in both lists, over one connection and no timer", async (t) => {
  const { fake, clock, follow, calls, at } = await sandboxed(t);
  const list = follow(at.developmentEnvironments.list);
  const links = follow(at.links.list);
  await until(() => list.name() === "work" && links.name() === "work", "the first reading");
  await fake.developmentEnvironmentsService.rename(ID, "play");
  await until(() => list.name() === "play" && links.name() === "play", "the new name");
  fake.set({ environments: [{ id: ID, name: "play", color: "green" }] });
  await until(() => list.color() === "green", "the new color");
  assert.equal(calls("Watch"), 1);
  assert.deepEqual(clock.waiting(), [], "at rest nothing waits");
});

test("of two quick changes the last is shown", async (t) => {
  const { fake, follow, at } = await sandboxed(t);
  const list = follow(at.developmentEnvironments.list);
  await until(() => list.name() === "work", "the first reading");
  fake.set({ environments: [{ id: ID, name: "one" }] });
  fake.set({ environments: [{ id: ID, name: "two" }] });
  await until(() => list.name() === "two", "the last name");
});

test("a connection that ends is opened again after a growing pause, and its first answer means a reading", async (t) => {
  const { fake, clock, watching, follow, calls, at } = await sandboxed(t);
  const list = follow(at.developmentEnvironments.list);
  await until(() => list.name() === "work" && watching.length === 1, "the first reading");
  t.mock.method(process.stderr, "write", () => true);
  watching[0].close();
  await until(() => clock.waiting().length > 0, "a try that waits");
  assert.deepEqual(clock.waiting(), [1000]);
  // Changed while nothing listens.
  fake.set({ environments: [{ id: ID, name: "while-away" }] });
  clock.advance(1000);
  await until(() => list.name() === "while-away", "read at the first answer");
  assert.equal(calls("Watch"), 2);
  watching[1].close();
  await until(() => clock.waiting().length > 0, "a try that waits");
  assert.deepEqual(clock.waiting(), [2000]);
});

test("a service from before `Watch`: the list is read as before, no fault, and it is not asked again", async (t) => {
  const { clock, watching, follow, calls, at } = await sandboxed(t, { ...START, isOlder: true });
  const said = [];
  t.mock.method(process.stderr, "write", (line) => said.push(line) && true);
  const list = follow(at.developmentEnvironments.list);
  await until(() => list.name() === "work" && watching.length === 1, "the first reading");
  // The app has its answer once it has closed the call.
  await watching[0].left;
  assert.deepEqual(clock.waiting(), [], "no try waits");
  await at.developmentEnvironments.refresh();
  await at.developmentEnvironments.refresh();
  clock.advance(3_600_000);
  assert.deepEqual([list.kind(), calls("Watch"), clock.waiting(), said], ["value", 1, [], []]);
});

test("the connection closes as the last follower leaves, and not before", async (t) => {
  const { watching, follow, calls, at } = await sandboxed(t);
  const list = follow(at.developmentEnvironments.list);
  const links = follow(at.links.list);
  // A list has joined the connection once it has read.
  await until(() => watching.length === 1 && list.name() === "work" && links.name() === "work", "both joined");
  let isGone = false;
  void watching[0].left.then(() => (isGone = true));
  list.stop();
  // A call that is answered after the leaving: the stand-in has turned since.
  await at.linksService.read();
  assert.equal(isGone, false);
  links.stop();
  await until(() => isGone, "the connection closed");
  assert.equal(calls("Watch"), 1);
});

test("where the file is there, it is followed and nothing else is asked", async (t) => {
  const { fake, follow, calls, at } = await sandboxed(t, START, null);
  const list = follow(at.developmentEnvironments.list);
  await until(() => list.name() === "work", "the first reading");
  fake.set({ environments: [{ id: ID, name: "play" }] });
  await until(() => list.name() === "play", "the new name");
  assert.equal(calls("Watch"), 0);
});

test("no service at the first try is not tried on a timer, and is asked once a reading shows one", async (t) => {
  const clock = testClock();
  const folder = mkdtempSync(join(tmpdir(), "kit-env-"));
  t.after(() => rmSync(folder, { recursive: true, force: true }));
  const path = join(folder, "sessions.sock");
  const at = environmentsAt({ file: "/nonexistent/requests", socket: { path }, clock });
  let fake;
  const stop = watch(at.developmentEnvironments.list, () => {});
  t.after(async () => {
    stop();
    await fake?.stop();
  });
  const kind = () => current(at.developmentEnvironments.list).kind;
  await until(() => kind() === "noService", "no service");
  assert.deepEqual(clock.waiting(), []);
  fake = await startFakeEnvironments(START);
  symlinkSync(fake.path, path);
  await at.developmentEnvironments.refresh();
  await until(() => fake.calls.includes("Watch"), "asked");
  fake.set({ environments: [{ id: ID, name: "play" }] });
  await until(() => current(at.developmentEnvironments.list).value?.environments[0]?.name === "play", "the new name");
});

test("the list says whether Developer Mode is on, and a change of it is seen (T3047)", async (t) => {
  const { fake, follow, at } = await sandboxed(t);
  const list = follow(at.developmentEnvironments.list);
  const value = () => current(at.developmentEnvironments.list).value;
  await until(() => list.name() === "work", "the first reading");
  assert.ok(!("isDeveloperModeOn" in value()), "not told: left out, which is not off");
  for (const isDeveloperModeOn of [true, false]) {
    fake.set({ isDeveloperModeOn });
    await until(() => value().isDeveloperModeOn === isDeveloperModeOn, `Developer Mode ${isDeveloperModeOn}`);
  }
});
