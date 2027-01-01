// The links between apps and development environments (src/environments.ts, src/environmentsList.ts),
// over the package's stand-in: one value of who is linked to what, a refusal that is no empty list, how
// each change ends, and the followed list at changes made elsewhere. Run with Node's type stripping.
import { test } from "node:test";
import assert from "node:assert/strict";
import { current, watch } from "../src/family.ts";
import { environmentsAt } from "../src/environments.ts";
import { startFakeEnvironments } from "../src/testing.ts";

const WORK = { id: "0123456789ab", name: "work", color: "red" };
const HOME = { id: "ba9876543210", name: "home-server", color: "green" };
const EDITOR = "org.example.Editor";
const IDE = "org.example.Ide";
const START = { environments: [WORK, HOME], links: { [EDITOR]: [HOME.id, WORK.id], [IDE]: [] } };
const EMPTY = { folders: [], state: "stopped", isRestartNeeded: false, sessions: [], ended: [], image: "registry.example/development:1", setup: { kind: "ready" } };
const READ = {
  kind: "read",
  environments: [{ ...WORK, ...EMPTY }, { ...HOME, ...EMPTY }],
  apps: [{ id: EDITOR, environments: [HOME, WORK], isRefused: false }, { id: IDE, environments: [], isRefused: true }],
};
const pause = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

async function until(isSo, what) {
  const giveUp = performance.now() + 5000;
  while (!isSo()) {
    assert.ok(performance.now() < giveUp, `not seen: ${what}`);
    await pause(10);
  }
}

async function started(t, start = START) {
  const state = { end: undefined };
  const fake = await startFakeEnvironments(start, (call, serve) => (state.end ? state.end(call, serve) : serve()));
  t.after(() => fake.stop());
  return { fake, state };
}

function watched(t, fake) {
  const list = fake.links.list;
  t.after(watch(list, () => {}));
  return () => current(list);
}

test("one value: each app with its environments in the order linked, by name, and all there are", async (t) => {
  const { fake } = await started(t);
  assert.deepEqual(await fake.linksService.read(), READ);
});

test("a refusal is told with its reason, and is never an empty list", async (t) => {
  const { fake, state } = await started(t);
  for (const [said, reason] of [["not_in_dev_mode", "notInDevMode"], ["not_allowed", "notAllowed"], ["something_new", "other"]]) {
    state.end = (call) => call.fail("Refused", { reason: said });
    assert.deepEqual(await fake.linksService.read(), { kind: "refused", reason });
  }
  // Also where only the second of the two calls is refused.
  state.end = (call, serve) => (call.method === "List" ? call.fail("Refused", { reason: "not_in_dev_mode" }) : serve());
  assert.deepEqual(await fake.linksService.read(), { kind: "refused", reason: "notInDevMode" });
});

test("no service on this system is said apart", async () => {
  const none = environmentsAt({ file: "/nonexistent/requests", socket: { path: "/nonexistent/sessions.sock" } });
  assert.deepEqual(await none.linksService.read(), { kind: "noService" });
  assert.deepEqual(await none.linksService.link(EDITOR, WORK.id), { kind: "refused", reason: "noService" });
  const stop = watch(none.links.list, () => {});
  await until(() => current(none.links.list).kind === "noService", "noService");
  stop();
});

test("a link and its end: each refusal a case of its own", async (t) => {
  const { fake, state } = await started(t, { environments: [WORK, HOME] });
  assert.deepEqual(await fake.linksService.link(EDITOR, WORK.id), { kind: "done" });
  assert.deepEqual(await fake.linksService.link(EDITOR, HOME.id), { kind: "done" });
  assert.deepEqual((await fake.linksService.read()).apps, [{ id: EDITOR, environments: [WORK, HOME], isRefused: false }]);
  assert.deepEqual(await fake.linksService.unlink(EDITOR, WORK.id), { kind: "done" });
  assert.deepEqual((await fake.linksService.read()).apps, [{ id: EDITOR, environments: [HOME], isRefused: false }]);
  assert.deepEqual(await fake.linksService.unlink(EDITOR), { kind: "done" });
  assert.deepEqual((await fake.linksService.read()).apps, []);
  assert.deepEqual(await fake.linksService.link(EDITOR, "000000000000"), { kind: "refused", reason: "noEnvironment" });
  for (const [said, reason] of [["not_installed", "notInstalled"], ["not_in_dev_mode", "notInDevMode"], ["not_allowed", "notAllowed"], ["failed", "failed"], ["new", "other"]]) {
    state.end = (call) => call.fail("Refused", { reason: said });
    assert.deepEqual(await fake.linksService.link(EDITOR, WORK.id), { kind: "refused", reason });
    assert.deepEqual(await fake.linksService.unlink(EDITOR, WORK.id), { kind: "refused", reason });
  }
});

test("an answer that was lost is not known, and nothing is sent again", async (t) => {
  const { fake, state } = await started(t);
  for (const end of [(call) => call.close(), (call) => call.fail("NotKnown")]) {
    const before = fake.calls.length;
    state.end = end;
    assert.deepEqual(await fake.linksService.link(EDITOR, WORK.id), { kind: "notKnown" });
    await pause(1500);
    assert.deepEqual(fake.calls.slice(before), ["Link"]);
  }
});

test("the list follows a change made elsewhere, a renamed environment included", async (t) => {
  const { fake } = await started(t);
  const now = watched(t, fake);
  await until(() => now().kind === "value", "a value");
  assert.deepEqual(now().value, READ);
  fake.set({ environments: [{ ...WORK, name: "office" }, HOME], links: { [EDITOR]: [WORK.id] } });
  await until(() => now().value?.apps.length === 1, "the change");
  assert.deepEqual(now().value.apps, [{ id: EDITOR, environments: [{ ...WORK, name: "office" }], isRefused: false }]);
});

test("a change of one's own is in the list when it ends", async (t) => {
  const { fake } = await started(t);
  const now = watched(t, fake);
  await until(() => now().kind === "value", "a value");
  await fake.linksService.unlink(EDITOR);
  assert.deepEqual(now().value.apps.map(({ id }) => id), [IDE]);
});

test("a list that is refused says so, and refresh reads it again", async (t) => {
  const { fake, state } = await started(t);
  state.end = (call) => call.fail("Refused", { reason: "not_in_dev_mode" });
  const now = watched(t, fake);
  await until(() => now().kind === "value", "a value");
  assert.deepEqual(now().value, { kind: "refused", reason: "notInDevMode" });
  state.end = undefined;
  assert.deepEqual(await fake.links.refresh(), { isCurrent: true });
  assert.deepEqual(now().value, READ);
});

test("a reading that fails leaves the list unknown, not as it was", async (t) => {
  const { fake, state } = await started(t);
  const now = watched(t, fake);
  await until(() => now().kind === "value", "a value");
  state.end = (call) => call.answer({ links: "no list" });
  await fake.links.refresh();
  assert.deepEqual(now(), { kind: "unknown" });
});

test("the desktop's requests: told at a change, with the environments, and none when the file only says to look", async (t) => {
  const { fake } = await started(t, { environments: [WORK] });
  const told = [];
  t.after(fake.environments.watchRequests((requests) => told.push(requests)));
  await until(() => told.length > 0, "the first");
  assert.deepEqual(told.at(-1), { apps: [], environments: [WORK] });
  fake.set({ requests: [EDITOR] });
  await until(() => told.at(-1).apps.length === 1, "the request");
  assert.deepEqual(await fake.environments.link(EDITOR, WORK.id), { kind: "done" });
  await until(() => told.at(-1).apps.length === 0, "the request gone");
  assert.deepEqual(fake.calls.filter((method) => method === "Answer"), ["Answer"]);
});

test("a watch that ends during a reading settles that reading's refresh", async (t) => {
  const { fake, state } = await started(t);
  const list = fake.links.list;
  const stop = watch(list, () => {});
  await until(() => current(list).kind === "value", "a value");
  // Held open: the call is never answered.
  state.end = () => {};
  const calls = fake.calls.length;
  let isOver = false;
  void fake.links.refresh().then(() => { isOver = true; });
  await until(() => fake.calls.length > calls, "the reading");
  stop();
  await pause(500);
  assert.equal(isOver, true);
});

test("an answer of the desktop's refused with a word not known is not linked, never a yes", async (t) => {
  const { fake, state } = await started(t);
  for (const [word, kind] of [["a_word_to_come", "notLinked"], ["failed", "failed"], ["not_installed", "never"], ["no_environment", "noEnvironment"]]) {
    state.end = (call) => call.fail("Refused", { reason: word });
    assert.deepEqual(await fake.environments.link(EDITOR, WORK.id), { kind, reason: word });
  }
});
