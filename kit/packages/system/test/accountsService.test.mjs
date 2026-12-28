// The accounts service as Settings asks it (src/accountsService.ts), with a native part and fields that are
// not there: what the native part is given, and what the app has of each end. With real fields it is
// packages/components/test/password_call.py. Run with Node's type stripping.
import { beforeEach, test } from "node:test";
import assert from "node:assert/strict";
import { once } from "node:events";
import { fstatSync, openSync, readFileSync } from "node:fs";
import { mkdtemp, rm } from "node:fs/promises";
import { Socket, createServer } from "node:net";
import { constants, tmpdir } from "node:os";
import { join } from "node:path";
import { Password, leavePasswordField, setPasswordField, wirePassword } from "../../react/src/password.ts";
import { passwordCalls } from "../../react/src/passwordCall.ts";
import { accountsService, accountsServiceOver } from "../src/accountsService.ts";
import { callService, followService } from "../src/serviceCall.ts";
import { readInterface } from "./interfaceFile.mjs";

const { errno } = constants;

/** The fields that a call emptied, by their nodes. */
const emptied = [];
/** The fields that are there. */
const fields = new Set();
/** A field for `password`, as the reconciler has one. */
function field(id, password, clear = () => emptied.push(id)) {
  const it = { id, password, clear, focus: () => {}, isMounted: () => fields.has(it) };
  fields.add(it);
  setPasswordField(it);
}
function leave(...ids) {
  for (const it of [...fields].filter((it) => ids.includes(it.id))) {
    fields.delete(it);
    leavePasswordField(it);
  }
}
const password = new Password(), newPassword = new Password(), again = new Password(newPassword);
const change = { revision: 7, password, newPassword };
beforeEach(() => {
  leave(...[...fields].map((it) => it.id));
  field(2, password);
  field(3, newPassword);
  field(4, again);
  emptied.length = 0;
});

/** The calls that the native part was given; each has `answer`, or what it makes. */
function native(answer) {
  const calls = [];
  globalThis.__kitHost = {
    callWithPasswords: async (method, others, fields) => {
      calls.push([method, JSON.parse(others), fields]);
      return typeof answer === "function" ? answer() : answer;
    },
  };
  return calls;
}
const refused = (reason) => ({ kind: "refused", reason });
const notKnown = { kind: "notKnown" };
const turn = () => new Promise((r) => setImmediate(r));

test("each call by its name, with each password's own field, apart from the rest", async () => {
  const calls = native({ reason: "noPassword" });
  assert.deepEqual(await accountsService.setPassword(change), refused("noPassword"));
  assert.deepEqual(await accountsService.removeOwn({ revision: 7, password }), refused("noPassword"));
  assert.deepEqual(await accountsService.protect({ revision: 7, password }), refused("noPassword"));
  assert.deepEqual(await accountsService.unprotect({ revision: 7, password }), refused("noPassword"));
  const id = "c83e17d4-05b2-4f96-a1ce-7d42f6830b5c";
  assert.deepEqual(await accountsService.resetPassword({ password, id, revision: 3, newPassword }), refused("noPassword"));
  const own = { id: 2, key: wirePassword(password).key }, next = { id: 3, key: wirePassword(newPassword).key }, repeated = { id: 4, key: wirePassword(again).key };
  assert.deepEqual(calls, [
    ["com.rougeos.Accounts.SetPassword", { revision: 7 }, { password: [own], new_password: [next, repeated] }],
    ["com.rougeos.Accounts.RemoveOwn", { revision: 7 }, { password: [own] }],
    ["com.rougeos.Accounts.Protect", { revision: 7 }, { password: [own] }],
    ["com.rougeos.Accounts.Unprotect", { revision: 7 }, { password: [own] }],
    ["com.rougeos.Accounts.ResetPassword", { account: id, revision: 3 }, { password: [own], new_password: [next, repeated] }],
  ]);
  // The service's own file.
  const { name, methods } = readInterface(readFileSync(new URL("../../../../os/accounts/com.rougeos.Accounts.varlink", import.meta.url), "utf8"));
  for (const [method, others, passwords] of calls) {
    const short = method.slice(name.length + 1);
    // Ahead of the base's file, which may not have them yet: then their examples hold them.
    if (!methods[short] && ["Protect", "Unprotect", "ResetPassword"].includes(short)) continue;
    const { fields } = methods[short].parameters;
    assert.deepEqual(Object.keys(fields).sort(), [...Object.keys(others), ...Object.keys(passwords)].sort(), method);
    assert.deepEqual(Object.keys(fields).filter((name) => /^(.+_)?password$/.test(name)), Object.keys(passwords), method);
  }
});

test("why a call did not go out, and that it is not tried again", async () => {
  const ends = [
    [{ reason: "notSame" }, "notSame"],
    [{ reason: "tooLong" }, "notSent"],
    [{ reason: "noConnection", errno: errno.ENOENT }, "noService"],
    [{ reason: "noConnection", errno: errno.ECONNREFUSED }, "noService"],
    [{ reason: "noConnection", errno: errno.EACCES }, "notAllowed"],
    // Its queue is full: what the fields hold a moment later is not what was confirmed.
    [{ reason: "noConnection", errno: errno.EAGAIN }, "busy"],
    [{ reason: "noConnection", errno: errno.EMFILE }, "notSent"],
    [{ reason: "noConnection", errno: 0 }, "notSent"],
  ];
  const asked = [];
  for (const [answer, reason] of ends) {
    asked.push(native(answer));
    assert.deepEqual(await accountsService.setPassword(change), refused(reason));
  }
  await new Promise((r) => setTimeout(r, 120));
  assert.deepEqual(asked.map((calls) => calls.length), ends.map(() => 1));
  assert.deepEqual(emptied, []);
});

/** A service that reads a call, which the native part has not sent here, and then does `then` with the
 *  connection. `ends`: how often a caller closed. The connections are made as the native part's are: open
 *  descriptors that nothing here reads. */
async function service(t, then) {
  const folder = await mkdtemp(join(tmpdir(), "kit-"));
  const it = { ends: 0 };
  const server = createServer((s) => {
    s.on("error", () => {});
    s.on("close", () => it.ends++);
    s.resume();
    it.caller = s;
    then?.(s);
  }).listen(join(folder, "s"));
  await once(server, "listening");
  t.after(async () => { server.close(); await rm(folder, { recursive: true, force: true }); });
  it.connect = async () => {
    const s = new Socket().pause();
    s.connect(join(folder, "s"));
    await once(s, "connect");
    // Its descriptor is the call's from here on, so this one may not close it.
    lent.push(s.unref());
    return { connection: s._handle.fd };
  };
  return it;
}
const lent = [];
const until = async (isTrue) => {
  for (let n = 0; n < 2000 && !isTrue(); n++) await new Promise((r) => setTimeout(r, 1));
  assert.ok(isTrue(), String(isTrue));
};
const says = (answer) => (s) => s.write(`${typeof answer === "string" ? answer : JSON.stringify(answer)}\0`);

test("only an answer that says so is an end, by the service's own words", async (t) => {
  const failed = (error, parameters) => ({ error, parameters });
  const NAME = "com.rougeos.Accounts";
  const ends = [
    [{ parameters: { revision: 8 } }, { kind: "done", revision: 8 }],
    [failed(`${NAME}.Refused`, { reason: "value", field: "new_password" }), { ...refused("value"), field: "newPassword" }],
    // Words that every object of ours has.
    [failed(`${NAME}.Refused`, { reason: "constructor", field: "toString" }), { ...refused("other"), field: "toString" }],
    ...["constructor", "toString", "__proto__", "", `${NAME}.NotKnown`, "org.varlink.service.InvalidParameter"].map((error) => [failed(error, {}), notKnown]),
    // No answer of a service's.
    ...[{ error: 7, parameters: { revision: 8 } }, { error: null, parameters: { revision: 8 } }, { parameters: [] }, { parameters: 8 }, { continues: 1, parameters: { revision: 8 } }, [], "8", "{"].map((answer) => [answer, notKnown]),
  ];
  for (const [answer, end] of ends) {
    const it = await service(t, says(answer));
    native(it.connect);
    assert.deepEqual(await accountsService.setPassword(change), end, JSON.stringify(answer));
    await until(() => it.ends === 1);
  }
  // What has nothing to read in its answer is no more easily done.
  for (const [answer, end] of [[{}, { kind: "done" }], [{ error: 7, parameters: [] }, notKnown], [{ parameters: [] }, notKnown]]) {
    native((await service(t, says(answer))).connect);
    assert.deepEqual(await accountsService.removeOwn({ revision: 7, password }), end, JSON.stringify(answer));
  }
});

test("done empties the fields that the call took, and none that came since", async (t) => {
  const it = await service(t);
  native(it.connect);
  const end = accountsService.setPassword(change);
  await until(() => it.caller);
  // The page has closed and opened again, and something is typed.
  leave(2, 3, 4);
  field(5, password);
  field(6, newPassword);
  field(7, again);
  says({ parameters: { revision: 8 } })(it.caller);
  assert.deepEqual(await end, { kind: "done", revision: 8 });
  assert.deepEqual(emptied, [2, 3, 4]);
  // Given by the one that repeats, both are taken.
  emptied.length = 0;
  native((await service(t, says({}))).connect);
  await accountsService.removeOwn({ revision: 7, password: again });
  assert.deepEqual(emptied.sort(), [6, 7]);
  // One that has no field sends nothing.
  leave(6);
  const calls = native({});
  assert.deepEqual(await accountsService.setPassword(change), refused("noPassword"));
  assert.deepEqual(calls, []);
});

test("a call is done though its fields cannot be emptied", async (t) => {
  const said = t.mock.method(console, "error", () => {});
  native((await service(t, says({}))).connect);
  leave(2);
  field(5, password, () => { throw new Error("gone"); });
  assert.deepEqual(await accountsService.removeOwn({ revision: 7, password }), { kind: "done" });
  assert.equal(said.mock.callCount(), 1);
});

test("a connection that is none is closed, and its call is not known", async () => {
  const file = openSync(new URL(import.meta.url), "r");
  native({ connection: file });
  assert.deepEqual(await accountsService.setPassword(change), notKnown);
  await until(() => { try { fstatSync(file); return false; } catch (error) { return error.code === "EBADF"; } });
});

test("stopped: before it went out it is not sent; after, it is not known, and its connection is closed", async (t) => {
  const stopped = AbortSignal.abort();
  const calls = native({});
  assert.deepEqual(await accountsService.setPassword(change, { signal: stopped }), refused("notSent"));
  assert.deepEqual(calls, []);
  // The connection comes when nobody waits for it any more, or it was there.
  for (const isLate of [true, false]) {
    const it = await service(t);
    let go;
    native(async () => { const answer = await it.connect(); if (isLate) await new Promise((r) => { go = r; }); return answer; });
    const stop = new AbortController();
    const end = accountsService.setPassword(change, { signal: stop.signal });
    await until(() => it.caller && (!isLate || go));
    await turn();
    stop.abort();
    assert.deepEqual(await end, notKnown);
    if (isLate) {
      assert.equal(it.ends, 0);
      go();
    }
    await until(() => it.ends === 1);
    // Given up while it was going out, its fields are emptied all the same: it went out.
    assert.deepEqual(emptied.splice(0), isLate ? [2, 3, 4] : []);
  }
});

test("a mistake in the app's code is a rejection, in the native part's words", async () => {
  native(() => { throw new Error("this call takes no password"); });
  const method = { service: { interface: "a.B", socket: { path: "/nowhere" } }, method: "C", passwords: passwordCalls, read: (o) => o };
  await assert.rejects(callService(method, { password }), /takes no password/);
  await assert.rejects(followService(method, { password }, { onProgress: () => {} }), /ask with callService/);
});

test("an administrator's calls: the own password, and a new account's, apart from the rest", async () => {
  const calls = native({ reason: "noPassword" });
  const id = "c83e17d4-05b2-4f96-a1ce-7d42f6830b5c";
  await accountsService.remove({ password, id, revision: 3, isSignedIn: true });
  await accountsService.setAdministrator({ password, id, revision: 3, isAdministrator: true });
  await accountsService.add({ password, signInName: "cat", displayName: "Cat", firstPassword: newPassword, isAdministrator: false });
  const own = [{ id: 2, key: wirePassword(password).key }];
  const first = [{ id: 3, key: wirePassword(newPassword).key }, { id: 4, key: wirePassword(again).key }];
  assert.deepEqual(calls, [
    ["com.rougeos.Accounts.Remove", { account: id, revision: 3, signed_in: true }, { password: own }],
    ["com.rougeos.Accounts.SetAdministrator", { account: id, revision: 3, administrator: true }, { password: own }],
    ["com.rougeos.Accounts.Add", { name: "cat", display_name: "Cat", administrator: false }, { password: own, first_password: first }],
  ]);
});

/** A native part that has read the answer of a call that makes a key: it holds key 17. */
function keyed(connect, answer = '{"parameters":{"recovery_key":17}}') {
  const native = { forgotten: [], cancelled: [], isDrawn: false, asked: [] };
  globalThis.__kitHost = {
    callWithPasswords: async (method, others, fields, wait) => {
      native.asked.push(wait);
      return { ...(await connect()), answer };
    },
    cancelPasswordCall: (wait) => native.cancelled.push(wait),
    recoveryKeyDrawn: (key) => key === 17 && native.isDrawn,
    forgetRecoveryKey: (key) => native.forgotten.push(key),
  };
  return native;
}
const offered = () => accountsServiceOver({ path: "/nowhere" }, passwordCalls, async () => {});
const ADD = { password, signInName: "cat", displayName: "Cat", firstPassword: newPassword, isAdministrator: false };

test("a key's offer keeps the connection that the native part made, and confirms on it", async (t) => {
  const said = [];
  const it = await service(t, (s) => s.on("data", (data) => {
    // The native part sends the first call and reads its answer; here only the second comes over the socket.
    said.push(String(data));
    says({ parameters: { account: "x", revision: 1 } })(s);
  }));
  const host = keyed(it.connect);
  const offer = await offered().add(ADD);
  assert.deepEqual(offer.recoveryKey.wire(), { recovery_key: 17 });
  assert.deepEqual(emptied, [2, 3, 4], "the fields are emptied as the key comes");
  assert.equal(it.ends, 0);
  assert.deepEqual(await offer.confirm(), { kind: "refused", reason: "notShown" });
  assert.deepEqual([said, host.forgotten], [[], []]);
  host.isDrawn = true;
  assert.deepEqual(await offer.confirm(), { kind: "done", id: "x" });
  assert.deepEqual(said, ['{"method":"com.rougeos.Accounts.Confirm","parameters":{}}\0']);
  assert.deepEqual(host.forgotten, [17]);
  await until(() => it.ends === 1);
});

test("an answer that the native part did not take is not known", async (t) => {
  for (const [answer, end] of [["", notKnown], ['{"error":"com.rougeos.Accounts.Refused","parameters":{"reason":"wrong","seconds":0}}', { ...refused("wrong"), seconds: 0 }]]) {
    keyed((await service(t)).connect, answer);
    assert.deepEqual(await offered().add(ADD), end);
  }
});

test("a wait that is given up ends the native part's, and wipes a key that still came", async (t) => {
  const it = await service(t);
  let go;
  const gate = new Promise((resolve) => { go = resolve; });
  const host = keyed(async () => { const answer = await it.connect(); await gate; return answer; });
  const stop = new AbortController();
  const end = offered().add(ADD, { signal: stop.signal });
  await until(() => host.asked.length === 1);
  stop.abort();
  assert.deepEqual(await end, notKnown);
  assert.deepEqual(host.cancelled, host.asked);
  go();
  await until(() => host.forgotten.length === 1);
  assert.deepEqual(host.forgotten, [17]);
});

test("the fields are emptied as a call is done, not after the list is read again", async (t) => {
  native((await service(t, says({ parameters: { revision: 8 } }))).connect);
  let read;
  const calls = accountsServiceOver({ path: "/nowhere" }, passwordCalls, () => new Promise((resolve) => { read = resolve; }));
  let isOver = false;
  const end = calls.setPassword(change).then((it) => { isOver = true; return it; });
  await until(() => read);
  assert.deepEqual(emptied, [2, 3, 4]);
  await turn();
  assert.equal(isOver, false);
  read();
  assert.deepEqual(await end, { kind: "done", revision: 8 });
});
