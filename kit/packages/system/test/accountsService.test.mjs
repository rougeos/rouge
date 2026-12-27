// The accounts service as Settings asks it (src/accountsService.ts), up to the connection: what the native
// part is given, and what the app has of a call that did not go out. The answers, over a real socket and
// with real fields, are packages/components/test/password_call.py. Run with Node's type stripping.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { constants } from "node:os";
import { Password } from "../../react/src/password.ts";
import { passwordCalls } from "../../react/src/passwordCall.ts";
import { accountsService } from "../src/accountsService.ts";
import { callService } from "../src/serviceCall.ts";
import { readInterface } from "./interfaceFile.mjs";

const { errno } = constants;
const password = new Password(), newPassword = new Password();

/** The calls that the native part was given, each with the next of `answers`, the last one for good. */
function native(...answers) {
  const calls = [];
  globalThis.__kitHost = {
    callWithPasswords: async (method, others, keys) => {
      calls.push([method, JSON.parse(others), Object.keys(keys)]);
      return answers.length > 1 ? answers.shift() : answers[0];
    },
  };
  return calls;
}
const refused = (reason) => ({ kind: "refused", reason });

test("each call by its name, with the passwords apart from the rest", async () => {
  const calls = native({ reason: "noPassword" });
  assert.deepEqual(await accountsService.setPassword({ revision: 7, password, newPassword }), refused("noPassword"));
  assert.deepEqual(await accountsService.removeOwn({ revision: 7, password }), refused("noPassword"));
  assert.deepEqual(calls, [
    ["com.rougeos.Accounts.SetPassword", { revision: 7 }, ["password", "new_password"]],
    ["com.rougeos.Accounts.RemoveOwn", { revision: 7 }, ["password"]],
  ]);
  // The service's own file.
  const { name, methods } = readInterface(readFileSync(new URL("../../../../os/accounts/com.rougeos.Accounts.varlink", import.meta.url), "utf8"));
  for (const [method, others, passwords] of calls) {
    const { fields } = methods[method.slice(name.length + 1)].parameters;
    assert.deepEqual(Object.keys(fields).sort(), [...Object.keys(others), ...passwords].sort(), method);
    assert.deepEqual(Object.keys(fields).filter((field) => /^(.+_)?password$/.test(field)), passwords, method);
  }
});

test("why a call did not go out", async () => {
  const ends = [
    [{ reason: "notSame" }, "notSame"],
    [{ reason: "tooLong" }, "notSent"],
    [{ reason: "noConnection", errno: errno.ENOENT }, "noService"],
    [{ reason: "noConnection", errno: errno.ECONNREFUSED }, "noService"],
    [{ reason: "noConnection", errno: errno.EACCES }, "notAllowed"],
  ];
  for (const [answer, reason] of ends) {
    const calls = native(answer);
    assert.deepEqual(await accountsService.setPassword({ revision: 7, password, newPassword }), refused(reason));
    assert.equal(calls.length, 1, reason);
  }
});

test("no connection for another reason, or one closed without an answer, is not known", async () => {
  for (const code of [errno.EMFILE, errno.ECONNRESET, 0]) {
    native({ reason: "noConnection", errno: code });
    assert.deepEqual(await accountsService.removeOwn({ revision: 7, password }), { kind: "notKnown" });
  }
});

test("a service whose queue is full is asked again for a second", async () => {
  const full = { reason: "noConnection", errno: errno.EAGAIN };
  let calls = native(full, full, { reason: "notSame" });
  assert.deepEqual(await accountsService.setPassword({ revision: 7, password, newPassword }), refused("notSame"));
  assert.equal(calls.length, 3);
  calls = native(full);
  const began = performance.now();
  assert.deepEqual(await accountsService.setPassword({ revision: 7, password, newPassword }), refused("busy"));
  assert.ok(performance.now() - began >= 1000 && calls.length > 5, `${performance.now() - began} ms, ${calls.length} calls`);
});

test("one that is stopped before it went out is not sent, and one that may have is not known", async () => {
  const full = { reason: "noConnection", errno: errno.EAGAIN };
  const calls = native(full);
  const stop = new AbortController();
  const end = accountsService.setPassword({ revision: 7, password, newPassword }, { signal: stop.signal });
  while (calls.length < 2) await new Promise((r) => setImmediate(r));
  await new Promise((r) => setImmediate(r));
  stop.abort();
  assert.deepEqual(await end, refused("notSent"));
  const asked = calls.length;
  await new Promise((r) => setTimeout(r, 120));
  assert.equal(calls.length, asked);
  assert.deepEqual(await accountsService.setPassword({ revision: 7, password, newPassword }, { signal: stop.signal }), refused("notSent"));
  globalThis.__kitHost.callWithPasswords = () => new Promise(() => {});
  const other = new AbortController();
  const unknown = accountsService.setPassword({ revision: 7, password, newPassword }, { signal: other.signal });
  await new Promise((r) => setImmediate(r));
  other.abort();
  assert.deepEqual(await unknown, { kind: "notKnown" });
});

test("a mistake in the app's code is a rejection, in the native part's words", async () => {
  globalThis.__kitHost = { callWithPasswords: async () => { throw new Error("this call takes no password"); } };
  const method = { service: { interface: "a.B", socket: { path: "/nowhere" } }, method: "C", passwords: passwordCalls, read: (o) => o };
  await assert.rejects(callService(method, { password }), /takes no password/);
});
