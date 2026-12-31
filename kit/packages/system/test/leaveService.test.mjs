// Sign out, restart and shut down (src/leaveService.ts) against a stand-in that answers everything
// the service's page lists (os/services/leave/README.md): each answer has its own end, "begun" alone
// covers the screen, and nothing is asked twice or written to a log.
import { test } from "node:test";
import assert from "node:assert/strict";
import { format } from "node:util";
import { leave, leaveService, prepareLeave, prepareMethod } from "../src/leaveService.ts";
import { startFakeService } from "../src/testing.ts";

/** Asks `name` of a stand-in that answers with `onCall`. */
async function ask(t, onCall, name = "restart") {
  const logged = [];
  for (const way of ["log", "info", "warn", "error", "debug"]) t.mock.method(console, way, (...what) => logged.push(format(...what)));
  const fake = await startFakeService(leaveService.restart.service, onCall);
  t.after(() => fake.stop());
  let begun = 0;
  const end = await leave(fake.at(leaveService[name]), { onBegun: () => begun++ });
  return { end, begun, calls: fake.calls, logged };
}

const begin = (call) => call.progress({ state: "begun" });

test("each call asks its own method, once, and takes several answers", async (t) => {
  for (const [name, method] of [["signOut", "SignOut"], ["restart", "Restart"], ["shutDown", "ShutDown"]]) {
    let seen;
    const got = await ask(t, (call) => { seen = call; call.fail("NotAllowed"); }, name);
    assert.deepEqual([got.calls, seen.isFollowed, seen.parameters, got.end], [[method], true, {}, { kind: "notAllowed" }]);
  }
});

const ERRORS = [
  ["Held", { lines: [{ who: "Firmware <b>", why: "Updating" }, { who: "1001", why: "" }] },
    { kind: "held", holders: [{ who: "Firmware <b>", why: "Updating" }, { who: "1001", why: "" }] }],
  ["AdministratorNeeded", { people: ["marie", "sam"], more: 3 }, { kind: "administratorNeeded", people: ["marie", "sam"], more: 3 }],
  ["NotAllowed", {}, { kind: "notAllowed" }],
  ["BadRequest", {}, { kind: "badRequest" }],
  ["Failed", { reason: "unknown" }, { kind: "failed", reason: "unknown" }],
  ["Failed", { reason: "refused" }, { kind: "failed", reason: "refused" }],
  ["Failed", { reason: "notYet" }, { kind: "failed", reason: "notYet" }],
  ["Failed", { reason: "aNewerOne" }, { kind: "failed", reason: "not-known" }],
  ["ANewerError", {}, { kind: "otherError" }],
  ["Held", { lines: "no list" }, { kind: "noAnswer", reason: "unreadable" }],
];

test("each error of the service's has its own end, the first reply being the last", async (t) => {
  for (const [name, parameters, expected] of ERRORS) {
    const got = await ask(t, (call) => call.fail(name, parameters));
    assert.deepEqual([got.end, got.begun, got.calls.length, got.logged], [expected, 0, 1, []], name);
  }
});

test("after begun, each last reason is heard, and begun was said once", async (t) => {
  for (const reason of ["signOutFailed", "stillSignedIn", "takenBack", "notYet"]) {
    const got = await ask(t, (call) => { begin(call); begin(call); call.fail("Failed", { reason }); });
    assert.deepEqual([got.end, got.begun], [{ kind: "failed", reason }, 1]);
  }
});

test("a state that is not known is waited through, and covers nothing", async (t) => {
  const waiting = await ask(t, (call) => { call.progress({ state: "asking" }); call.fail("Failed", { reason: "refused" }); });
  assert.deepEqual([waiting.end, waiting.begun], [{ kind: "failed", reason: "refused" }, 0]);
  const then = await ask(t, (call) => { call.progress({ state: "asking" }); begin(call); call.close(); });
  assert.deepEqual([then.end, then.begun], [{ kind: "closedAfterBegun" }, 1]);
});

test("a connection that closes without a word, before begun and after it", async (t) => {
  const before = await ask(t, (call) => call.close());
  assert.deepEqual([before.end, before.begun, before.calls.length], [{ kind: "noAnswer", reason: "closed" }, 0, 1]);
  const after = await ask(t, (call) => { begin(call); call.close(); });
  assert.deepEqual([after.end, after.begun], [{ kind: "closedAfterBegun" }, 1]);
});

test("begun as a last answer counts as begun; another last answer says nothing", async (t) => {
  const got = await ask(t, (call) => call.answer({ state: "begun" }));
  assert.deepEqual([got.end, got.begun], [{ kind: "closedAfterBegun" }, 1]);
  const other = await ask(t, (call) => call.answer({ state: "asking" }));
  assert.deepEqual([other.end, other.begun], [{ kind: "noAnswer", reason: "unreadable" }, 0]);
});

test("no service: nothing was sent", async () => {
  const at = { ...leaveService.restart, service: { ...leaveService.restart.service, socket: { path: "/nonexistent/socket" } } };
  assert.deepEqual(await leave(at, { onBegun: () => assert.fail("begun") }), { kind: "notSent", reason: "noService" });
});

/** Prepares `what` against a stand-in that answers each call of the connection with `onCall`. */
async function prepared(t, onCall, what = "restart") {
  const fake = await startFakeService(leaveService.restart.service, onCall);
  t.after(() => fake.stop());
  const at = { prepare: fake.at(prepareMethod), leave: { signOut: fake.at(leaveService.signOut), restart: fake.at(leaveService.restart), shutDown: fake.at(leaveService.shutDown) } };
  return { got: await prepareLeave(what, {}, at), calls: fake.calls, fake };
}

test("ready keeps the connection, and the call that was prepared goes out on it", async (t) => {
  const seen = [];
  const { got, calls } = await prepared(t, (call) => {
    seen.push([call.method, call.parameters]);
    if (call.method === "Prepare") call.answer({ state: "ready" });
    else { begin(call); call.fail("Failed", { reason: "takenBack" }); }
  }, "shutDown");
  assert.equal(got.kind, "ready");
  let begun = 0;
  const end = await got.leave({ onBegun: () => begun++ });
  assert.deepEqual([seen, calls, end, begun], [[["Prepare", { what: "shutDown" }], ["ShutDown", {}]], ["Prepare", "ShutDown"], { kind: "failed", reason: "takenBack" }, 1]);
});

test("a refusal at Prepare is its end, and nothing follows", async (t) => {
  const { got, calls } = await prepared(t, (call) => call.fail("AdministratorNeeded", { people: ["marie"], more: 0 }));
  assert.deepEqual([got, calls], [{ kind: "administratorNeeded", people: ["marie"], more: 0 }, ["Prepare"]]);
});

test("a connection the service ends before the call: nothing is sent", async (t) => {
  let first;
  const { got, calls } = await prepared(t, (call) => { first = call; call.answer({ state: "ready" }); });
  first.close();
  await got.ended;
  assert.deepEqual([await got.leave({ onBegun: () => assert.fail("begun") }), calls], [{ kind: "notSent", reason: "noConnection" }, ["Prepare"]]);
});

test("a connection that ends with no reply to the call: not known, and not sent again", async (t) => {
  const { got, calls } = await prepared(t, (call) => (call.method === "Prepare" ? call.answer({ state: "ready" }) : call.close()));
  assert.deepEqual([await got.leave({ onBegun: () => assert.fail("begun") }), calls], [{ kind: "noAnswer", reason: "closed" }, ["Prepare", "Restart"]]);
});

test("no reply to Prepare is not known", async (t) => {
  const { got, calls } = await prepared(t, (call) => call.close());
  assert.deepEqual([got, calls], [{ kind: "noAnswer", reason: "closed" }, ["Prepare"]]);
});
