// A password field and its handle (D248): what goes to the native part, and what the app reads. The
// reconciler runs against a fake native host that keeps what it is sent: no window, no native module.
import { test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { createElement as h, useEffect, useState } from "react";

mkdirSync(fileURLToPath(new URL("../node_modules", import.meta.url)), { recursive: true });
const dir = mkdtempSync(fileURLToPath(new URL("../node_modules/.test-", import.meta.url)));
await build({
  stdin: {
    contents: 'export { render } from "./reconciler.ts"; export { Password, usePassword } from "./password.ts"; export { passwordCalls } from "./passwordCall.ts";',
    resolveDir: fileURLToPath(new URL("../src", import.meta.url)),
  },
  outfile: join(dir, "password.mjs"),
  bundle: true,
  platform: "node",
  format: "esm",
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
  logLevel: "error",
});
process.on("exit", () => rmSync(dir, { recursive: true, force: true }));

const ops = [];
let event;
globalThis.__kitHost = {
  connect(listener) { event = (e) => listener(JSON.stringify(e)); },
  apply(json) { ops.push(...JSON.parse(json).ops); },
  request() { return "null"; },
  dropBytes() {},
  async callWithPasswords(...call) { ops.push(["call", ...call]); return { reason: "noPassword" }; },
};
const { render, Password, usePassword, passwordCalls } = await import(pathToFileURL(join(dir, "password.mjs")).href);

/** After the timers and the commits that are due now. */
const settled = async () => {
  await new Promise((r) => setTimeout(r, 0));
  await new Promise((r) => setImmediate(r));
};
/** After as many turns as `isTrue` takes, to a limit: when React commits, and tells of what is gone, is its
 *  own affair. */
const until = async (isTrue) => {
  for (let turn = 0; turn < 500 && !isTrue(); turn++) await settled();
  assert.ok(isTrue(), String(isTrue));
};
const sent = async () => { await settled(); return ops.splice(0); };

const app = { rendered: 0, expired: 0, submitted: [], errors: [] };
await new Promise((ready) => {
  const App = () => {
    app.next = usePassword();
    app.again = usePassword({ repeats: app.next, onExpire: () => app.expired++ });
    app.other = usePassword();
    [app.place, app.setPlace] = useState(1);
    [app.isOther, app.setIsOther] = useState(false);
    [app.isTwice, app.setIsTwice] = useState(false);
    app.rendered++;
    useEffect(ready, []);
    const again = { ref: (n) => { if (n) app.againId = n.id; }, password: app.again, onSubmit: (text) => app.submitted.push(text) };
    return h("view", {},
      h("input", { ref: (n) => { if (n) app.nextId = n.id; }, password: app.isOther ? app.other : app.next, value: "never sent" }),
      app.place > 0 ? h("input", { key: app.place, ...again }) : null,
      app.isTwice ? h("view", {}, h("input", { ref: (n) => { if (n) app.twiceId = n.id; }, password: app.again })) : null);
  };
  render(h(App));
});
const first = await sent();
/** An input's own password, as the native part was told. */
const keyOf = (id) => first.find((o) => o[0] === "c" && o[1] === id)[3].password.key;
// After `render`, which has the console's lines go through the framework's log.
console.error = (...said) => app.errors.push(said.join(" "));

test("a field is told which password it asks for, and never a text", () => {
  const made = Object.fromEntries(first.filter((o) => o[0] === "c" && o[2] === "input").map((o) => [o[1], o[3]]));
  const { key } = made[app.nextId].password;
  assert.deepEqual(made[app.againId].password, { key: key + 1, repeats: key });
  assert.ok(made[app.nextId].secure && made[app.againId].secure);
  assert.ok(!JSON.stringify(first).includes("never sent"));
});

test("the handle says what the native part tells, and a message it is in has no more", async () => {
  assert.deepEqual([app.again.isEmpty, app.again.isSame], [true, false]);
  event({ t: "password", id: app.againId, empty: false, same: true });
  assert.deepEqual([app.again.isEmpty, app.again.isSame, app.next.isEmpty], [false, true, true]);
  await until(() => app.rendered > 1);
  assert.equal(JSON.stringify(app.again), '{"isEmpty":false,"isSame":true}');
  event({ t: "submit", id: app.againId, v: "", seq: 0 });
  assert.deepEqual(app.submitted, [""]);
});

test("clear and focus are the field's", async () => {
  await sent();
  app.again.clear();
  app.again.focus();
  assert.deepEqual(await sent(), [["cp", app.againId], ["f", app.againId]]);
});

test("a call names each password's field, after what was done to it in the same turn", async () => {
  await sent();
  app.other.clear();
  app.next.clear();
  const answer = passwordCalls.send("a.B.C", { revision: 7, name: undefined, new_password: app.next });
  app.again.clear();
  assert.equal((await answer).reason, "noPassword");
  const name = { id: app.nextId, key: keyOf(app.nextId) };
  assert.deepEqual(await sent(), [["cp", app.nextId], ["cp", app.againId], ["call", "a.B.C", '{"revision":7}', { new_password: name }]]);
});

test("a password that is given as a text goes on as one, for the native part to refuse", async () => {
  await passwordCalls.send("a.B.C", { password: "typed", new_password: app.again });
  assert.deepEqual((await sent()).map((o) => o.slice(0, 3)), [["call", "a.B.C", '{"password":"typed"}']]);
});

test("a native module that is older says so, and nothing is sent", async () => {
  const { callWithPasswords } = globalThis.__kitHost;
  globalThis.__kitHost.callWithPasswords = undefined;
  await assert.rejects(passwordCalls.send("a.B.C", { password: app.next }), /older/);
  globalThis.__kitHost.callWithPasswords = callWithPasswords;
  assert.deepEqual(await sent(), []);
});

test("once a call is done the fields it took are emptied, and those that have to hold the same", async () => {
  for (const password of [app.next, app.again]) {
    const { clear } = await passwordCalls.send("a.B.C", { revision: 7, password, name: null });
    await sent();
    clear();
    assert.deepEqual((await sent()).sort(), [["cp", app.nextId], ["cp", app.againId]].sort());
  }
});

test("a password repeats one that repeats none", () => {
  assert.throws(() => new Password(app.again), /repeats another/);
});

test("a field that nobody touched for its time says so once", () => {
  event({ t: "password", id: app.againId, empty: true, same: false, expired: true });
  assert.deepEqual([app.expired, app.again.isEmpty], [1, true]);
});

test("another field for the same password starts empty, and the one before says nothing for it", async () => {
  const before = app.againId;
  event({ t: "password", id: before, empty: false, same: false });
  app.setPlace(2);
  await until(() => app.againId !== before);
  assert.equal(app.again.isEmpty, true);
  event({ t: "password", id: app.againId, empty: false, same: false });
  event({ t: "password", id: before, empty: true, same: false });
  assert.equal(app.again.isEmpty, false);
});

test("an input keeps its first password, so nothing on its way is told to another", async () => {
  await sent();
  app.setIsOther(true);
  await until(() => ops.some((o) => o[0] === "u" && o[1] === app.nextId));
  event({ t: "password", id: app.nextId, empty: false, same: false });
  assert.deepEqual([app.next.isEmpty, app.other.isEmpty], [false, true]);
});

test("two fields at once with one password are said to be a mistake, and moving it is none", async () => {
  // It moved to another field above, in one commit.
  assert.deepEqual(app.errors, []);
  await sent();
  app.setIsTwice(true);
  await until(() => app.errors.length > 0);
  // The one before is emptied, and does not count again below, when the newer one leaves.
  assert.deepEqual((await sent()).filter((o) => o[0] === "cp"), [["cp", app.againId]]);
  assert.match(app.errors.join(), /^Two fields have the same password/);
  event({ t: "password", id: app.twiceId, empty: false, same: false });
  event({ t: "password", id: app.againId, empty: true, same: false });
  assert.equal(app.again.isEmpty, false);
  app.setIsTwice(false);
  await until(() => app.again.isEmpty);
  event({ t: "password", id: app.againId, empty: false, same: false });
  assert.equal(app.again.isEmpty, true);
  await sent();
  assert.equal((await passwordCalls.send("a.B.C", { password: app.again })).reason, "noPassword");
  assert.deepEqual(await sent(), []);
  app.setPlace(3);
  await until(() => ops.some((o) => o[0] === "c" && o[2] === "input" && o[1] === app.againId));
  event({ t: "password", id: app.againId, empty: false, same: false });
  assert.equal(app.errors.length, 1);
});

test("without its field it is empty, and its calls do nothing", async () => {
  assert.equal(app.again.isEmpty, false);
  app.setPlace(0);
  await until(() => app.again.isEmpty);
  await sent();
  app.again.clear();
  assert.equal((await passwordCalls.send("a.B.C", { password: app.next, new_password: app.again })).reason, "noPassword");
  assert.deepEqual(await sent(), []);
});
