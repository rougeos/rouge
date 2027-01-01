// Development environments themselves (T2871; src/environments.ts, src/environmentsList.ts), over the
// package's stand-in: the image's download in the list, a session that says "preparing", the wait for
// the image, Settings' changes and their refusals. Run with Node's type stripping.
import { test } from "node:test";
import assert from "node:assert/strict";
import { current, watch } from "../src/family.ts";
import { environmentsAt } from "../src/environments.ts";
import { startFakeEnvironments } from "../src/testing.ts";
import { testClock } from "../src/testClock.ts";

const ID = "0123456789ab";
const ONE = { id: ID, name: "Development", folders: ["/home/ada/files/Projects"] };
const SIZE = { rows: 24, columns: 80 };
const FAILURES = ["noNetwork", "diskFull", "notFound", "broken", "failed"];
const pause = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

async function until(isSo, what) {
  const giveUp = performance.now() + 5000;
  while (!isSo()) {
    assert.ok(performance.now() < giveUp, `not seen: ${what}`);
    await pause(10);
  }
}

/** `state.end`, while set, takes each call in the stand-in's place. */
async function started(t, environments = [ONE], more = {}) {
  const state = { end: undefined };
  const fake = await startFakeEnvironments({ environments, ...more }, (call, serve) => (state.end ? state.end(call, serve) : serve()));
  t.after(() => fake.stop());
  return { fake, state, service: fake.developmentEnvironmentsService };
}

async function only(service) {
  const read = await service.read();
  assert.equal(read.kind, "read");
  return read.environments[0];
}

/** Watches the list; the second is the end of the watch. */
function followed(t, list) {
  const end = watch(list, () => {});
  t.after(end);
  const setup = () => current(list).value?.environments[0]?.setup;
  return { setup, end, now: () => current(list) };
}

const listed = (fake) => fake.calls.filter((method) => method === "List").length;

test("the list says the setup of each state, and a failure's reason", async (t) => {
  const { fake, service } = await started(t);
  assert.deepEqual(await only(service), { ...ONE, color: "red", image: "registry.example/development:1", state: "stopped", isRestartNeeded: false, sessions: [], ended: [], setup: { kind: "ready" } });
  const states = [{ kind: "waiting" }, { kind: "fetching" }, { kind: "fetching", received: 5, total: 9 }, ...FAILURES.map((reason) => ({ kind: "failed", reason }))];
  for (const setup of states) {
    fake.setSetup(ID, setup);
    assert.deepEqual((await only(service)).setup, setup);
  }
});

test("an empty list says whether Developer Mode is on, and says nothing where it is not known (T3047)", async (t) => {
  const { fake, state, service } = await started(t, []);
  const EMPTY = { kind: "read", environments: [] };
  assert.deepEqual(await service.read(), EMPTY);
  state.end = (call) => call.answer({ environments: [], dev_mode: null });
  assert.deepEqual(await service.read(), EMPTY);
  state.end = undefined;
  // One that follows the list is told of the change, though no environment came or went.
  const { now } = followed(t, fake.developmentEnvironments.list);
  for (const isDeveloperModeOn of [true, false]) {
    fake.set({ isDeveloperModeOn });
    assert.deepEqual(await service.read(), { ...EMPTY, isDeveloperModeOn });
    await until(() => now().value?.isDeveloperModeOn === isDeveloperModeOn, `Developer Mode ${isDeveloperModeOn}`);
  }
  // No word that is neither.
  state.end = (call) => call.answer({ environments: [], dev_mode: "on" });
  assert.equal((await service.read()).kind, "notRead");
});

test("a service from before the download says no setup, and that reads as ready", async (t) => {
  const { state, service } = await started(t);
  state.end = (call) => call.answer({ environments: [{ id: ID, name: "work", folders: [], state: "stopped", apps: [], sessions: [], ended: [] }] });
  const read = await only(service);
  assert.deepEqual(read.setup, { kind: "ready" });
  assert.ok(!("isRestartNeeded" in read), "nor whether a restart is needed: that is left out, not said to be false");
});

test("a reason or a cause not known yet is read, and a state not known is not", async (t) => {
  const { state, service } = await started(t);
  const answer = (setup, ended = []) => (call) => call.answer({ environments: [{ ...ONE, state: "running", sessions: [], ended, setup }] });
  state.end = answer({ state: "failed", reason: "a_word_to_come" }, [{ id: "s", name: "shell", cause: "new_cause" }]);
  const one = await only(service);
  assert.deepEqual(one.setup, { kind: "failed", reason: "failed" });
  assert.deepEqual(one.ended, [{ id: "s", name: "shell", cause: "other" }]);
  state.end = answer({ state: "unpacking" });
  assert.deepEqual(await service.read(), { kind: "notRead", reason: "unreadable" });
});

test("a download that waits for a connection that is not metered is told, and no other reason is", async (t) => {
  const { fake, state, service } = await started(t);
  fake.setSetup(ID, { kind: "waiting", isMetered: true });
  assert.deepEqual((await only(service)).setup, { kind: "waiting", isMetered: true });
  const answer = (setup) => (call) => call.answer({ environments: [{ ...ONE, state: "stopped", sessions: [], ended: [], setup }] });
  for (const setup of [{ state: "waiting" }, { state: "waiting", reason: "a_word_to_come" }]) {
    state.end = answer(setup);
    assert.deepEqual((await only(service)).setup, { kind: "waiting" });
  }
  state.end = answer({ state: "ready", reason: "metered" });
  assert.deepEqual((await only(service)).setup, { kind: "ready" });
});

test("a download without a network is told as one that goes on, and no other reason is", async (t) => {
  const { fake, state, service } = await started(t);
  const told = [];
  fake.setSetup(ID, { kind: "fetching", received: 5, total: 9, isWaitingForNetwork: true });
  const wait = service.waitForSetup(ID, { onSetup: (setup) => told.push(setup) });
  await until(() => told.length === 1, "no network");
  fake.setSetup(ID, { kind: "fetching", received: 5, total: 9 });
  await until(() => told.length === 2, "the network is back");
  fake.setSetup(ID, { kind: "ready" });
  assert.deepEqual(await wait, { kind: "ready" });
  assert.deepEqual(told, [
    { kind: "fetching", received: 5, total: 9, isWaitingForNetwork: true },
    { kind: "fetching", received: 5, total: 9 },
    { kind: "ready" },
  ]);
  const answer = (setup) => (call) => call.answer({ environments: [{ ...ONE, state: "stopped", sessions: [], ended: [], setup }] });
  for (const reason of [undefined, null, "a_word_to_come", "metered"]) {
    state.end = answer({ state: "fetching", received: 5, total: 9, reason });
    assert.deepEqual((await only(service)).setup, { kind: "fetching", received: 5, total: 9 });
  }
});

/** The look that waits, made now: about a second after the one before. */
async function nextLook(clock) {
  await until(() => clock.waiting().length > 0, "a look that waits");
  assert.deepEqual(clock.waiting(), [1000]);
  clock.advance(1000);
}

// As in the Terminal's sandbox too, which does not see the service's file.
for (const [where, isFileThere] of [["beside the file", true], ["without the file", false]]) {
  test(`while an image is fetched the followed list keeps its bytes, and stops asking after (${where})`, async (t) => {
    const { fake } = await started(t, [{ ...ONE, setup: { kind: "fetching", received: 1, total: 9 } }]);
    const clock = testClock();
    const at = environmentsAt({ file: isFileThere ? fake.file : "/nonexistent/requests", socket: { path: fake.path }, clock });
    const list = followed(t, at.developmentEnvironments.list);
    await until(() => list.setup()?.received === 1, "the first reading");
    // Neither replaces the file: only asking again shows it.
    for (const received of [2, 3]) {
      fake.setSetup(ID, { kind: "fetching", received, total: 9 });
      await nextLook(clock);
      await until(() => list.setup()?.received === received, "the next bytes");
    }
    if (isFileThere) fake.setSetup(ID, { kind: "ready" });
    else fake.setSetup(ID, { kind: "failed", reason: "broken" });
    // The end replaces the file, so it may be read for that before the look comes due.
    await until(() => {
      clock.advance(1000);
      return list.setup()?.kind !== "fetching";
    }, "the end");
    assert.deepEqual(clock.waiting(), [], "no look waits");
  });
}

test("the list asks only while somebody follows it", async (t) => {
  const { fake } = await started(t, [{ ...ONE, setup: { kind: "fetching" } }]);
  const clock = testClock();
  const list = followed(t, environmentsAt({ file: fake.file, socket: { path: fake.path }, clock }).developmentEnvironments.list);
  await nextLook(clock);
  await until(() => listed(fake) >= 2, "asked again");
  await until(() => clock.waiting().length > 0, "the next look");
  list.end();
  assert.deepEqual(clock.waiting(), [], "no look waits");
});

test("a reading lost during a download is made again", async (t) => {
  const { fake, state } = await started(t, [{ ...ONE, setup: { kind: "fetching" } }]);
  const list = followed(t, fake.developmentEnvironments.list);
  await until(() => list.setup()?.kind === "fetching", "the first reading");
  state.end = (call) => call.answer({ environments: "no list" });
  await until(() => list.now().kind === "unknown", "lost");
  state.end = undefined;
  await until(() => list.setup()?.kind === "fetching", "read again");
});

test("a reading lost during a download is tried after 1, 2 and 4 s, and after 1 s again once one is read", async (t) => {
  const { fake, state } = await started(t, [{ ...ONE, setup: { kind: "fetching" } }]);
  const clock = testClock();
  const at = environmentsAt({ file: "/nonexistent/requests", socket: { path: fake.path }, clock });
  // A service without `Watch`, so that nothing but the clock has the list read.
  const noWatch = (end) => (call, serve) => (call.method === "Watch" ? call.fail("MethodNotFound") : end(call, serve));
  const served = noWatch((call, serve) => serve());
  const unreadably = noWatch((call) => call.answer({ environments: "no list" }));
  state.end = served;
  const list = followed(t, at.developmentEnvironments.list);
  /** The pause before the next look is `ms`; it is taken. */
  const next = async (ms) => {
    await until(() => clock.waiting().length > 0, "a look that waits");
    assert.deepEqual(clock.waiting(), [ms]);
    clock.advance(ms);
  };
  await until(() => list.setup()?.kind === "fetching", "the first reading");
  state.end = unreadably;
  await next(1000);
  await next(1000);
  await next(2000);
  await until(() => clock.waiting()[0] === 4000, "the third");
  state.end = served;
  await next(4000);
  await until(() => list.setup()?.kind === "fetching", "read again");
  state.end = unreadably;
  await next(1000);
  await next(1000);
});

test("the links' list has the setup and keeps its bytes too", async (t) => {
  const { fake } = await started(t, [{ ...ONE, setup: { kind: "fetching", received: 1 } }]);
  const list = followed(t, fake.links.list);
  await until(() => list.setup()?.received === 1, "the first reading");
  fake.setSetup(ID, { kind: "fetching", received: 2 });
  await until(() => list.setup()?.received === 2, "the next bytes");
});

test("a session where the image is missing is preparing, and after the wait it starts", async (t) => {
  const { fake, service } = await started(t, [{ ...ONE, setup: { kind: "waiting" } }]);
  const list = followed(t, fake.developmentEnvironments.list);
  await until(() => list.setup()?.kind === "waiting", "the first reading");
  assert.deepEqual(await service.newSession(ID, SIZE), { kind: "preparing" });
  // The list shows the download when the call ends.
  assert.deepEqual(list.setup(), { kind: "fetching", received: 0, total: 400_000_000 });
  const told = [];
  const wait = service.waitForSetup(ID, { onSetup: (setup) => told.push(setup) });
  await until(() => told.length === 1, "the first word");
  fake.setSetup(ID, { kind: "fetching", received: 7, total: 9 });
  await until(() => told.length === 2, "progress");
  fake.setSetup(ID, { kind: "ready" });
  assert.deepEqual(await wait, { kind: "ready" });
  assert.deepEqual(told.map((setup) => setup.received ?? setup.kind), [0, 7, "ready"]);
  const start = await service.newSession(ID, SIZE, { name: "editor" });
  assert.equal(start.kind, "started");
  const one = await only(service);
  assert.equal(one.state, "running");
  assert.deepEqual(one.sessions, [{ id: start.session, name: "editor", windows: 0, folder: ONE.folders[0] }]);
});

test("each failure of a download ends the wait, and asking again downloads again", async (t) => {
  const { fake, service } = await started(t, [{ ...ONE, setup: { kind: "waiting" } }]);
  for (const reason of FAILURES) {
    assert.deepEqual(await service.newSession(ID, SIZE), { kind: "preparing" });
    assert.equal((await only(service)).setup.kind, "fetching");
    fake.setSetup(ID, { kind: "failed", reason });
    assert.deepEqual(await service.waitForSetup(ID), { kind: "failed", reason });
  }
  assert.deepEqual(await service.newSession(ID, SIZE), { kind: "preparing" });
  fake.setSetup(ID, { kind: "ready" });
  assert.equal((await service.newSession(ID, SIZE)).kind, "started");
});

test("the wait ends at a stopped download, a removed environment, a refusal, no service and an abort", async (t) => {
  const { fake, state, service } = await started(t, [{ ...ONE, setup: { kind: "fetching" } }]);
  let wait = service.waitForSetup(ID);
  await service.stop(ID);
  assert.deepEqual(await wait, { kind: "waiting" });
  await service.remove(ID);
  assert.deepEqual(await service.waitForSetup(ID), { kind: "noEnvironment" });
  state.end = (call) => call.fail("Refused", { reason: "not_in_dev_mode" });
  assert.deepEqual(await service.waitForSetup(ID), { kind: "unavailable", reason: "notInDevMode" });
  const none = environmentsAt({ file: "/nonexistent/requests", socket: { path: "/nonexistent/sessions.sock" } });
  assert.deepEqual(await none.developmentEnvironmentsService.waitForSetup(ID), { kind: "unavailable", reason: "noService" });
  // Held open: no answer ever comes.
  state.end = () => {};
  const stop = new AbortController();
  wait = service.waitForSetup(ID, { signal: stop.signal });
  const calls = fake.calls.length;
  await until(() => fake.calls.length > calls, "the reading");
  stop.abort();
  assert.deepEqual(await wait, { kind: "aborted" });
});

test("a reading that fails does not end the wait", async (t) => {
  const { fake, state, service } = await started(t, [{ ...ONE, setup: { kind: "fetching" } }]);
  state.end = (call) => call.close();
  const wait = service.waitForSetup(ID);
  await until(() => listed(fake) === 1, "the lost reading");
  state.end = undefined;
  fake.setSetup(ID, { kind: "ready" });
  assert.deepEqual(await wait, { kind: "ready" });
});

/** A clock on which each wait is over at once, so that no test waits. `onPause` hears the time after it. */
function movedClock(onPause = () => {}) {
  let now = 0;
  return {
    now: () => now,
    after: (ms, run) => {
      now += ms;
      onPause(now);
      // A wait that never ends is not left to run for ever.
      assert.ok(now < 600_000, "the wait does not end");
      queueMicrotask(run);
      return () => {};
    },
  };
}

function waiting(fake, clock) {
  return environmentsAt({ file: fake.file, socket: { path: fake.path }, clock }).developmentEnvironmentsService;
}

const unreadable = (call) => call.answer({ environments: "no list" });

test("readings that are never understood end the wait after about 15 seconds", async (t) => {
  const { fake, state } = await started(t);
  const clock = movedClock();
  state.end = unreadable;
  assert.deepEqual(await waiting(fake, clock).waitForSetup(ID), { kind: "unavailable", reason: "unreadable" });
  assert.ok(clock.now() >= 14_000 && clock.now() <= 17_000, `${clock.now()} ms`);
});

test("some readings that are not understood, and then ready: one that is read starts the count anew", async (t) => {
  const { fake, state } = await started(t, [{ ...ONE, setup: { kind: "fetching" } }]);
  // Ten lost, one read, ten lost, then ready: more than 15 seconds of losses, never 15 in a row.
  const clock = movedClock((now) => {
    const second = now / 1000;
    if (second === 11) fake.setSetup(ID, { kind: "fetching", received: 1 });
    if (second === 22) fake.setSetup(ID, { kind: "ready" });
    state.end = second === 11 || second >= 22 ? undefined : unreadable;
  });
  state.end = unreadable;
  assert.deepEqual(await waiting(fake, clock).waitForSetup(ID), { kind: "ready" });
  assert.equal(clock.now(), 22_000);
});

test("a download of unknown size that does not move is waited for as long as it takes", async (t) => {
  const { fake } = await started(t, [{ ...ONE, setup: { kind: "fetching" } }]);
  const clock = movedClock((now) => {
    if (now === 120_000) fake.setSetup(ID, { kind: "ready" });
  });
  assert.deepEqual(await waiting(fake, clock).waitForSetup(ID), { kind: "ready" });
  assert.equal(clock.now(), 120_000);
});

test("an environment that goes during the wait ends it", async (t) => {
  const { fake } = await started(t, [{ ...ONE, setup: { kind: "fetching" } }]);
  const clock = movedClock((now) => {
    if (now === 3000) fake.set({ environments: [] });
  });
  assert.deepEqual(await waiting(fake, clock).waitForSetup(ID), { kind: "noEnvironment" });
});

test("a new session's refusals, and a lost reply, which is not known and not sent again", async (t) => {
  const { fake, state, service } = await started(t);
  for (const [said, reason] of [
    ["no_environment", "noEnvironment"], ["not_in_dev_mode", "notInDevMode"], ["not_allowed", "notAllowed"], ["failed", "failed"],
    ["busy", "busy"], ["not_started", "notStarted"], ["restart_needed", "restartNeeded"], ["a_word_to_come", "other"],
  ]) {
    state.end = (call) => call.fail("Refused", { reason: said });
    assert.deepEqual(await service.newSession(ID, SIZE), { kind: "refused", reason });
  }
  for (const end of [(call) => call.close(), (call) => call.fail("NotKnown")]) {
    const before = fake.calls.length;
    state.end = (call, serve) => (call.method === "NewSession" ? end(call) : serve());
    assert.deepEqual(await service.newSession(ID, SIZE), { kind: "notKnown" });
    await pause(500);
    assert.deepEqual(fake.calls.slice(before).filter((method) => method === "NewSession"), ["NewSession"]);
  }
  const none = environmentsAt({ file: "/nonexistent/requests", socket: { path: "/nonexistent/sessions.sock" } });
  assert.deepEqual(await none.developmentEnvironmentsService.newSession(ID, SIZE), { kind: "refused", reason: "noService" });
});

test("an environment is made, renamed, given folders, fetched, stopped and removed", async (t) => {
  const { fake, service } = await started(t, []);
  const list = followed(t, fake.developmentEnvironments.list);
  await until(() => list.now().kind === "value", "a value");
  const now = () => list.now().value.environments;
  const made = await service.create("Web", ["/home/ada/files/Web"]);
  assert.equal(made.kind, "done");
  const id = made.environment;
  assert.deepEqual(now().map(({ name, setup }) => [name, setup.kind]), [["Web", "waiting"]]);
  assert.deepEqual(await service.rename(id, "Site"), { kind: "done" });
  assert.equal(now()[0].name, "Site");
  assert.deepEqual(await service.fetch(id), { kind: "done" });
  assert.equal(now()[0].setup.kind, "fetching");
  fake.setSetup(id, { kind: "ready" });
  assert.deepEqual(await service.setFolders(id, ["/home/ada/files/A"]), { kind: "done", isRestartNeeded: false });
  await service.newSession(id, SIZE);
  assert.deepEqual(await service.setFolders(id, ["/home/ada/files/B"]), { kind: "done", isRestartNeeded: true });
  assert.deepEqual([now()[0].folders, now()[0].isRestartNeeded], [["/home/ada/files/B"], true]);
  assert.deepEqual(await service.stop(id), { kind: "done" });
  assert.deepEqual([now()[0].state, now()[0].sessions, now()[0].isRestartNeeded], ["stopped", [], false]);
  assert.deepEqual(await service.remove(id), { kind: "done" });
  assert.deepEqual(now(), []);
});

test("each change's refusals are typed, and a refused folder is named", async (t) => {
  const { state, service } = await started(t, [ONE], { refusedFolders: ["/etc"] });
  const folder = { kind: "refused", reason: "folder", folder: "/etc" };
  assert.deepEqual(await service.create("Web", ["/home/ada/files/Web", "/etc"]), folder);
  assert.deepEqual(await service.setFolders(ID, ["/etc"]), folder);
  assert.deepEqual(await service.setFolders(ID, []), { kind: "refused", reason: "folder" });
  assert.deepEqual(await service.create("", ["/a"]), { kind: "refused", reason: "name" });
  assert.deepEqual(await service.rename(ID, "a\nb"), { kind: "refused", reason: "name" });
  const changes = {
    Create: () => service.create("Web", ["/a"]),
    Rename: () => service.rename(ID, "Web"),
    SetFolders: () => service.setFolders(ID, ["/a"]),
    Stop: () => service.stop(ID),
    Remove: () => service.remove(ID),
    Fetch: () => service.fetch(ID),
  };
  for (const [method, change] of Object.entries(changes)) {
    for (const [said, reason] of [["no_environment", "noEnvironment"], ["not_in_dev_mode", "notInDevMode"], ["not_allowed", "notAllowed"], ["failed", "failed"], ["a_word_to_come", "other"]]) {
      state.end = (call, serve) => (call.method === method ? call.fail("Refused", { reason: said }) : serve());
      assert.deepEqual(await change(), { kind: "refused", reason }, method);
    }
    for (const end of [(call) => call.close(), (call) => call.fail("NotKnown")]) {
      state.end = (call, serve) => (call.method === method ? end(call) : serve());
      assert.deepEqual(await change(), { kind: "notKnown" }, method);
    }
    state.end = undefined;
  }
});
