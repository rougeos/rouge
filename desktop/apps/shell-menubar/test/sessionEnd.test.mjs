// An end from the menu's row to the computer going (src/sessionEnd.ts), with a stand-in for each
// thing it stands on. What the base's service and the compositor do with it is checked there.
import { test } from "node:test";
import assert from "node:assert/strict";
import { createSessionEnd } from "../src/sessionEnd.ts";

const turn = () => new Promise((resolve) => setImmediate(resolve));
const none = { apps: [], hasOthers: false };
const copying = { apps: [{ app: "com.example.Files", summaries: ["Copying"] }], hasOthers: false };

/** A store over stand-ins; `log` is what was asked of them, in order. */
function make(t, { answer, leave, work = none, canEnd = true, sleeps, isReopeningOn = true } = {}) {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const log = [];
  const on = {};
  let endConnection;
  const prepared = {
    kind: "ready",
    ended: new Promise((resolve) => (endConnection = resolve)),
    close: () => log.push("close"),
    leave: ({ onBegun }) => {
      log.push("leave");
      on.begun = onBegun;
      return leave ? Promise.resolve(leave) : new Promise((resolve) => (on.answer = resolve));
    },
  };
  const watch = (name) => (listener) => {
    on[name] = listener;
    return () => delete on[name];
  };
  const store = createSessionEnd({
    prepare: async (end) => {
      log.push(`prepare ${end}`);
      return answer ?? prepared;
    },
    watchWork: (listener) => {
      on.work = listener;
      // (null: not read yet.)
      listener("now" in on ? on.now : (work ?? undefined));
      return () => delete on.work;
    },
    order: (word, number) => {
      if (!canEnd) return false;
      log.push(number === undefined ? word : `${word} ${number}`);
      return true;
    },
    watchEnding: watch("ending"),
    watchRefused: watch("refused"),
    watchLocked: watch("locked"),
    watchLeave: watch("leave"),
    sayLeaves: (why, number) => log.push(`says ${why} ${number}`),
    sleep: async () => sleeps ?? ({ kind: "refused", apps: [{ app: "com.example.Player", summaries: [] }], hasOthers: false }),
    isReopeningOn: () => isReopeningOn,
    sayReopens: (isReopening) => log.push(`reopens ${isReopening}`),
    coverMs: { restart: 35_000, shutDown: 35_000, signOut: 45_000 },
  });
  return { store, log, on, drop: () => endConnection() };
}

const left = (...ids) => ({ canEnd: true, left: ids.map((id) => ({ id, isResponding: true })) });

test("with nothing under way the windows close and the call goes, with no question", async (t) => {
  const { store, log, on } = make(t);
  store.choose("restart");
  await turn();
  assert.deepEqual(log, ["prepare restart", "begins"]);
  assert.equal(store.state().question, undefined);
  on.ending(left());
  assert.deepEqual(log.slice(2), ["leave"]);
  on.begun();
  assert.equal(store.state().begun, "restart");
  t.mock.timers.tick(35_000);
  assert.equal(store.state().begun, undefined);
});

test("a window left is said after a second, and Anyway sends the call", async (t) => {
  const { store, log, on } = make(t);
  store.choose("signOut");
  await turn();
  on.ending(left("com.example.Draw"));
  assert.equal(store.state().waiting, undefined);
  t.mock.timers.tick(1000);
  assert.deepEqual(store.state().waiting, { end: "signOut", app: "com.example.Draw" });
  store.endAnyway();
  assert.equal(log.at(-1), "leave");
});

test("Cancel takes the order back and keeps nothing", async (t) => {
  const { store, log, on } = make(t);
  store.choose("restart");
  await turn();
  on.ending(left("com.example.Draw"));
  store.cancel();
  assert.deepEqual(log.slice(2), ["back", "close"]);
  assert.deepEqual(store.state(), {});
});

test("Wait takes the press at once, and closes when the work is done", async (t) => {
  const { store, log, on } = make(t, { work: copying });
  store.choose("shutDown");
  await turn();
  assert.equal(store.state().question.kind, "unfinished");
  assert.deepEqual(log, ["prepare shutDown"]);
  store.confirm();
  assert.equal(log.at(-1), "later");
  assert.deepEqual(store.state().waiting, { end: "shutDown", app: "com.example.Files" });
  on.work(none);
  assert.equal(log.at(-1), "begins");
});

test("work that finishes while the question is up leaves it, and Wait then goes on", async (t) => {
  const { store, log, on } = make(t, { work: copying });
  store.choose("restart");
  await turn();
  on.work(none);
  assert.equal(store.state().question.work.apps.length, 1);
  store.confirm();
  assert.equal(log.at(-1), "begins");
});

test("a refusal of Prepare says nothing has closed", async (t) => {
  const { store } = make(t, { answer: { kind: "failed", reason: "unknown" } });
  store.choose("restart");
  await turn();
  assert.deepEqual(store.state().question, { kind: "failed", end: "restart", hasClosed: false });
});

test("a refusal of the call, after closing, says the end was not done", async (t) => {
  const { store, log, on } = make(t, { leave: { kind: "failed", reason: "unknown" } });
  store.choose("restart");
  await turn();
  on.ending(left());
  await turn();
  assert.deepEqual(store.state().question, { kind: "failed", end: "restart", hasClosed: true });
  assert.ok(log.includes("back"));
});

test("a connection that ends while a window is waited for names it", async (t) => {
  const { store, on, drop } = make(t);
  store.choose("restart");
  await turn();
  on.ending(left("com.example.Draw"));
  t.mock.timers.tick(1000);
  drop();
  await turn();
  assert.deepEqual(store.state().question, { kind: "gaveUp", end: "restart", app: "com.example.Draw" });
});

test("a call with no answer is not sent again, and is given up after the wait", async (t) => {
  const { store, log, on } = make(t, { leave: { kind: "noAnswer", reason: "closed" } });
  store.choose("signOut");
  await turn();
  on.ending(left());
  await turn();
  assert.equal(store.state().question, undefined);
  t.mock.timers.tick(45_000);
  assert.equal(store.state().question.kind, "failed");
  assert.equal(log.filter((line) => line === "leave").length, 1);
});

test("a refused order says nothing has closed, and sends no call", async (t) => {
  const { store, log, on } = make(t);
  store.choose("restart");
  await turn();
  on.refused();
  assert.deepEqual(store.state().question, { kind: "failed", end: "restart", hasClosed: false });
  assert.ok(!log.includes("leave"));
});

test("where nothing takes the order the call goes as it is", async (t) => {
  const { store, log } = make(t, { canEnd: false });
  store.choose("restart");
  await turn();
  assert.deepEqual(log, ["prepare restart", "leave"]);
});

test("the lock ends what is under way", async (t) => {
  const { store, log, on } = make(t, { work: copying });
  store.choose("restart");
  await turn();
  on.locked(true);
  assert.deepEqual(store.state(), {});
  assert.equal(log.at(-1), "close");
});

test("a second choice while one is under way does nothing", async (t) => {
  const { store, log } = make(t, { work: copying });
  store.choose("restart");
  await turn();
  store.choose("signOut");
  await turn();
  assert.deepEqual(log, ["prepare restart"]);
});

test("a refused sleep names the app, and someone else signed in is named", async (t) => {
  const { store } = make(t, { answer: { kind: "administratorNeeded", people: ["marie"], more: 0 } });
  store.sleep();
  await turn();
  assert.deepEqual(store.state().question, { kind: "sleepRefused", apps: ["com.example.Player"] });
  store.choose("restart");
  await turn();
  assert.deepEqual(store.state().question, { kind: "signedIn", end: "restart", people: ["marie"], more: 0 });
});

test("at the locked screen it goes with no question, and nothing is said when all goes well (T2219)", async (t) => {
  const { store, log, on } = make(t);
  on.locked(true);
  on.leave("restart", 4);
  await turn();
  assert.deepEqual(log, ["prepare restart", "begins 4"]);
  // The word that the screen is locked, again, takes nothing back.
  on.locked(true);
  on.ending(left("com.example.Draw"));
  t.mock.timers.tick(4999);
  on.ending(left());
  assert.deepEqual(log.slice(2), ["leave"]);
  assert.deepEqual(store.state(), {});
});

test("at the locked screen a window that stays has something to ask: the order is taken back, and that is said (T2219)", async (t) => {
  const { store, log, on } = make(t);
  on.leave("shutDown", 4);
  await turn();
  on.ending(left("com.example.Draw", "com.example.Write"));
  t.mock.timers.tick(3000);
  on.ending(left("com.example.Draw"));
  assert.equal(store.state().waiting, undefined);
  t.mock.timers.tick(2000);
  assert.deepEqual(log.slice(2), ["back 4", "close", "says work 4"]);
  assert.deepEqual(store.state(), {});
});

test("at the locked screen what would be a question is one word, and no window is closed (T2219)", async (t) => {
  const word = async (t, order, how) => {
    const { store, log, on } = make(t, how);
    on.leave(order, 4);
    await turn();
    assert.deepEqual(store.state(), {});
    assert.ok(!log.some((l) => l.startsWith("begins")));
    t.mock.timers.reset();
    return log.filter((l) => l.startsWith("says"));
  };
  assert.deepEqual(await word(t, "restart", { work: copying }), ["says work 4"]);
  assert.deepEqual(await word(t, "restart", { answer: { kind: "administratorNeeded", people: ["Ann"], more: 2 } }), ["says people 4"]);
  assert.deepEqual(await word(t, "restart", { answer: { kind: "held", holders: [{ who: "Updates", why: "Installing" }] } }), ["says failed 4"]);
  assert.deepEqual(await word(t, "sleep", {}), ["says failed 4"]);
  assert.deepEqual(await word(t, "sleep", { sleeps: { kind: "done" } }), []);
});

test("the person comes in: it is taken back, and one that was sent asks on the desktop again (T2219)", async (t) => {
  const { store, log, on } = make(t);
  on.leave("restart", 4);
  await turn();
  on.leave("back", 4);
  assert.deepEqual(log.slice(2), ["back", "close"]);
  on.leave("restart", 5);
  await turn();
  on.ending(left());
  on.leave("back", 5);
  on.answer({ kind: "failed", reason: "unknown" });
  await turn();
  assert.equal(store.state().question.kind, "failed");
  assert.ok(!log.some((l) => l.startsWith("says")));
});

test("whatever ends it at the locked screen says one word, once (T2219)", async (t) => {
  const says = (log) => log.filter((l) => l.startsWith("says"));
  const at = async (how, then) => {
    const made = make(t, how);
    made.on.leave("restart", 4);
    await turn();
    await then(made);
    await turn();
    t.mock.timers.tick(60_000);
    assert.deepEqual(made.store.state(), {});
    t.mock.timers.reset();
    return says(made.log);
  };
  // The service ends the connection before a window was asked, and while one is.
  assert.deepEqual(await at({ work: null }, ({ drop }) => drop()), ["says failed 4"]);
  assert.deepEqual(await at({}, ({ on, drop }) => (on.ending(left("com.example.Draw")), drop())), ["says failed 4"]);
  // It begins, and the computer stays on.
  assert.deepEqual(await at({}, ({ on }) => (on.ending(left()), on.begun())), ["says failed 4"]);
  // The call has no answer, or a bad one, and the order is refused.
  assert.deepEqual(await at({ leave: { kind: "noAnswer" } }, ({ on }) => on.ending(left())), ["says failed 4"]);
  assert.deepEqual(await at({ leave: { kind: "failed", reason: "unknown" } }, ({ on }) => on.ending(left())), ["says failed 4"]);
  assert.deepEqual(await at({}, ({ on }) => on.refused()), ["says failed 4"]);
});

test("one from the locked screen while another end stands is said to have failed, and the other goes on (T2219)", async (t) => {
  const { store, log, on } = make(t);
  store.choose("signOut");
  await turn();
  on.ending(left());
  on.leave("restart", 4);
  assert.deepEqual(log, ["prepare signOut", "begins", "leave", "says failed 4"]);
});

test("a word that it is taken back is for the order of that number, and a sleep that was says nothing (T2219)", async (t) => {
  const { log, on } = make(t);
  on.leave("restart", 5);
  await turn();
  on.leave("back", 4);
  assert.deepEqual(log, ["prepare restart", "begins 5"]);
  on.leave("back", 5);
  log.length = 0;
  on.leave("sleep", 6);
  on.leave("back", 6);
  await turn();
  assert.deepEqual(log, []);
});

/** The lines that say the box's answer, and the orders, in the order they were said. */
const said = (log) => log.filter((line) => line.startsWith("reopens") || line.startsWith("begins"));

test("the box in the question is ticked: that is said as the windows are asked to close, before the order (T1806)", async (t) => {
  for (const [press, isUnticked] of [["endAnyway", false], ["endAnyway", true], ["confirm", false], ["confirm", true]]) {
    const { store, log, on } = make(t, { work: copying });
    store.choose("signOut");
    await turn();
    if (isUnticked) store.setReopening(false);
    assert.equal(store.state().isUnticked, isUnticked ? true : undefined);
    store[press]();
    // Waited for: nothing is said until the windows are asked.
    if (press === "confirm") {
      assert.deepEqual(said(log), []);
      t.mock.timers.tick(10 * 60_000);
      on.work(none);
    }
    await turn();
    assert.deepEqual(said(log), [`reopens ${!isUnticked}`, "begins"], `${press} ${isUnticked}`);
    t.mock.timers.reset();
  }
});

test("a box unticked and ticked again is ticked (T1806)", async (t) => {
  const { store, log } = make(t, { work: copying });
  store.choose("restart");
  await turn();
  store.setReopening(false);
  store.setReopening(true);
  assert.equal(store.state().isUnticked, undefined);
  store.endAnyway();
  await turn();
  assert.deepEqual(said(log), ["reopens true", "begins"]);
});

test("with no question, and with the setting off, nothing is said of opening again (T1806)", async (t) => {
  for (const how of [{}, { work: copying, isReopeningOn: false }]) {
    const { store, log } = make(t, how);
    store.choose("restart");
    await turn();
    if (how.work) store.endAnyway();
    await turn();
    assert.deepEqual(said(log), ["begins"]);
    t.mock.timers.reset();
  }
});

test("each end that is chosen has the box ticked and asks again; the same end tried once more keeps the answer (T1806)", async (t) => {
  const { store, log, on } = make(t, { work: copying });
  store.choose("restart");
  await turn();
  store.setReopening(false);
  store.cancel();
  store.choose("restart");
  await turn();
  assert.equal(store.state().isUnticked, undefined);
  store.setReopening(false);
  store.endAnyway();
  on.refused();
  assert.equal(store.state().question.kind, "failed");
  log.length = 0;
  store.confirm();
  await turn();
  // The work is still under way: asked again, with the box as it was left.
  assert.equal(store.state().isUnticked, true);
  store.endAnyway();
  await turn();
  assert.deepEqual(said(log), ["reopens false", "begins"]);
  // The next end starts from the start: with nothing to ask about, nothing is said of the answer before.
  store.cancel();
  log.length = 0;
  on.now = none;
  store.choose("shutDown");
  await turn();
  assert.deepEqual(said(log), ["begins"]);
});
