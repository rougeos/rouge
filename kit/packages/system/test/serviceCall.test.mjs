// Calls to a service over its socket (src/serviceCall.ts), against the package's own fake one
// (src/testing.ts): every way a call can end, answers cut anywhere, and nothing delivered or sent
// again after the end. Run with Node's type stripping.
import { test } from "node:test";
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { once } from "node:events";
import { statSync } from "node:fs";
import { chmod, mkdtemp, rm } from "node:fs/promises";
import { createConnection } from "node:net";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { callService, followService } from "../src/serviceCall.ts";
import { startFakeService } from "../src/testing.ts";

const service = { interface: "org.example.Things", socket: { perPerson: "things/things" } };
const get = { service, method: "Get", read: (o) => { if (typeof o.n !== "number") throw new Error("no n"); return o.n; } };

async function fake(t, onCall) {
  const it = await startFakeService(service, onCall);
  t.after(() => it.stop());
  return it;
}
const message = (o) => JSON.stringify(o) + "\0";

test("one call, one answer; the call is the service's own form", async (t) => {
  let seen;
  const it = await fake(t, (call) => { seen = call; call.answer({ n: 4, more: "than before" }); });
  assert.deepEqual(await callService(it.at(get), { of: "é" }), { kind: "done", value: 4 });
  assert.deepEqual([seen.method, seen.parameters, seen.isFollowed], ["Get", { of: "é" }, false]);
  await seen.left;
});

test("an answer cut at any byte is read once, whole", async (t) => {
  const bytes = Buffer.from(message({ parameters: { n: 7, text: "é雪" } }));
  let cut = 0;
  const it = await fake(t, (call) => {
    call.write(bytes.subarray(0, cut));
    setImmediate(() => call.write(bytes.subarray(cut)));
  });
  for (cut = 1; cut < bytes.length; cut++) assert.deepEqual(await callService(it.at(get), {}), { kind: "done", value: 7 });
});

test("progress in order, then the end, whether they come apart or in one piece", async (t) => {
  let isTogether = false;
  const it = await fake(t, (call) => {
    assert.equal(call.isFollowed, true);
    if (isTogether) return call.write([1, 2].map((n) => message({ parameters: { n }, continues: true })).join("") + message({ parameters: { n: 3 } }) + message({ parameters: { n: 4 } }));
    call.progress({ n: 1 });
    setImmediate(() => { call.progress({ n: 2 }); call.answer({ n: 3 }); });
  });
  for (isTogether of [false, true]) {
    const seen = [];
    assert.deepEqual(await followService(it.at(get), {}, { onProgress: (n) => seen.push(n) }), { kind: "done", value: 3 });
    assert.deepEqual(seen, [1, 2]);
  }
});

test("the service's error, by its whole name and with its parameters, at once or after progress", async (t) => {
  const it = await fake(t, (call) => {
    if (call.isFollowed) call.progress({ n: 1 });
    call.fail("Offline", { why: "cable" });
  });
  const failed = { kind: "failed", error: "org.example.Things.Offline", parameters: { why: "cable" } };
  assert.deepEqual(await callService(it.at(get), {}), failed);
  assert.deepEqual(await followService(it.at(get), {}, { onProgress: () => {} }), failed);
});

// A service in a process of its own, which refuses a caller as ours do: it reads nothing of the call,
// says `said` (or nothing) and closes. With `takes`, it reads the whole call first and says nothing.
async function earlyService(t, said, takes = false) {
  const folder = await mkdtemp(join(tmpdir(), "kit-"));
  const path = join(folder, "s");
  const code = `
    const net = require("node:net");
    net.createServer((s) => {
      s.on("error", () => {});
      s.on("close", () => require("node:fs").appendFileSync(process.argv[1] + ".closed", "x"));
      if (${takes}) return s.on("data", (d) => { if (d.includes(0)) s.destroy(); });
      s.pause();
      s.end(${JSON.stringify(said)}, () => s.destroy());
    }).listen(process.argv[1], () => console.log("up"));`;
  const child = spawn(process.execPath, ["-e", code, path], { stdio: ["ignore", "pipe", "inherit"] });
  t.after(async () => {
    child.kill();
    await rm(folder, { recursive: true, force: true });
  });
  await once(child.stdout, "data");
  let calls = 0;
  const method = { ...get, service: { ...service, socket: { path } } };
  /** One call. With `isLate`, this process is held until the service has closed, so that the write of
   *  the call fails; without, either may be first. */
  const ask = (isLate, parameters = {}, options = {}) => {
    calls++;
    const result = callService({ ...method, ...options }, parameters);
    const giveUp = performance.now() + 5000;
    while (isLate && (statSync(`${path}.closed`, { throwIfNoEntry: false })?.size ?? 0) < calls) {
      assert.ok(performance.now() < giveUp, "the service did not close");
    }
    return result;
  };
  return ask;
}

const REFUSAL = message({ error: "org.example.Things.NotAllowed", parameters: {} });
const REFUSED = { kind: "failed", error: "org.example.Things.NotAllowed", parameters: {} };
const UNTAKEN = { kind: "notSent", reason: "noConnection" };

test("a service that refuses before it reads is heard, 400 times", async (t) => {
  const ask = await earlyService(t, REFUSAL);
  const ends = new Map();
  for (let i = 0; i < 400; i++) {
    const end = JSON.stringify(await ask(i % 2 === 0, i % 4 === 0 ? { long: "x".repeat(4000) } : {}));
    ends.set(end, (ends.get(end) ?? 0) + 1);
  }
  assert.deepEqual([...ends], [[JSON.stringify(REFUSED), 400]]);
});

test("closed before the call was taken, with no whole answer, is not sent", async (t) => {
  for (const said of ["", REFUSAL.slice(0, 20), "no answer\0", "x".repeat(2000)]) {
    const ask = await earlyService(t, said);
    for (let i = 0; i < 20; i++) assert.deepEqual(await ask(true, {}, { maxBytes: 1000 }), UNTAKEN, said.slice(0, 20));
  }
});

test("a call that was taken whole, and closed with no answer, is unknown", async (t) => {
  const ask = await earlyService(t, "", true);
  for (let i = 0; i < 20; i++) assert.deepEqual(await ask(false), { kind: "unknown", reason: "closed" });
});

test("where the socket cannot be read after the failed write, it is not sent, and nothing is thrown", async (t) => {
  const ask = await earlyService(t, REFUSAL);
  t.mock.method(process.getBuiltinModule("node:fs"), "readSync", () => {
    throw new Error("not to be read");
  });
  for (let i = 0; i < 20; i++) assert.deepEqual(await ask(true), UNTAKEN);
});

test("closed with no end is unknown, and is not asked again", async (t) => {
  let how;
  const it = await fake(t, (call) => how(call));
  for (how of [(c) => c.close(), (c) => { c.write('{"parameters":{"n":'); c.close(); }, (c) => { c.progress({ n: 1 }); c.close(); }]) {
    assert.deepEqual(await followService(it.at(get), {}, { onProgress: () => {} }), { kind: "unknown", reason: "closed" });
  }
  assert.equal(it.calls.length, 3);
});

test("what is not an answer is unreadable", async (t) => {
  let bytes;
  const it = await fake(t, (call) => call.write(bytes));
  const unreadable = { kind: "unknown", reason: "unreadable" };
  for (bytes of ["{\0", "[]\0", "4\0", message({ parameters: {} }), message({ parameters: { n: "4" } }), message({ parameters: { n: 4 }, continues: true })]) {
    assert.deepEqual(await callService(it.at(get), {}), unreadable, bytes);
  }
  // Its own fields are of other kinds than an answer's, though the method would read what it has.
  const any = { ...it.at(get), read: () => "read" };
  const parameters = { n: 4 };
  for (const wrong of [{ error: 7, parameters }, { error: null, parameters }, { error: { a: 1 } }, { parameters: [] }, { parameters: "n" }, { error: "a.B", parameters: 7 }, { continues: 0, parameters }]) {
    bytes = message(wrong);
    assert.deepEqual(await callService(any, {}), unreadable, bytes);
    assert.deepEqual(await followService(any, {}, { onProgress: assert.fail }), unreadable, bytes);
  }
  for (const right of [{}, { parameters: null }, { parameters, continues: false }]) {
    bytes = message(right);
    assert.deepEqual(await callService(any, {}), { kind: "done", value: "read" }, bytes);
  }
});

test("an answer over the bound is not kept, ended or not; one at it is read", async (t) => {
  const at = message({ parameters: { n: 1 } });
  let bytes;
  const it = await fake(t, (call) => call.write(bytes));
  const small = { ...it.at(get), maxBytes: at.length - 1 };
  bytes = at;
  assert.deepEqual(await callService(small, {}), { kind: "done", value: 1 });
  for (bytes of [message({ parameters: { n: 10 } }), "x".repeat(200_000)]) {
    assert.deepEqual(await callService(small, {}), { kind: "unknown", reason: "tooLarge" });
  }
});

test("the time limit is the whole wait for one answer, and the silence between two when followed", async (t) => {
  const it = await fake(t, async (call) => {
    if (!call.isFollowed) return;
    for (let n = 1; n <= 6; n++) {
      call.progress({ n });
      await new Promise((resolve) => setTimeout(resolve, 100));
    }
  });
  const quick = { ...it.at(get), timeoutMs: 400 };
  assert.deepEqual(await callService(quick, {}), { kind: "unknown", reason: "timeout" });
  const seen = [];
  assert.deepEqual(await followService(quick, {}, { onProgress: (n) => seen.push(n) }), { kind: "unknown", reason: "timeout" });
  assert.deepEqual(seen, [1, 2, 3, 4, 5, 6]);
});

test("stopped: the connection ends, and nothing that comes after is delivered", async (t) => {
  let left;
  const it = await fake(t, (call) => {
    left = call.left;
    call.write([1, 2, 3].map((n) => message({ parameters: { n }, continues: true })).join("") + message({ parameters: { n: 4 } }));
  });
  const stop = new AbortController();
  const seen = [];
  const result = await followService(it.at(get), {}, { signal: stop.signal, onProgress: (n) => { seen.push(n); stop.abort(); } });
  assert.deepEqual([result, seen], [{ kind: "unknown", reason: "stopped" }, [1]]);
  await left;
  assert.deepEqual(await callService(it.at(get), {}, { signal: stop.signal }), { kind: "notSent", reason: "stopped" });
  assert.equal(it.calls.length, 1);
});

test("what onProgress throws rejects the call, and ends the connection", async (t) => {
  let left;
  const it = await fake(t, (call) => { left = call.left; call.progress({ n: 1 }); });
  await assert.rejects(followService(it.at(get), {}, { onProgress: () => { throw new Error("mine"); } }), /mine/);
  await left;
});

test("nothing is sent: no file, no folder, no runtime folder, a call too long", async (t) => {
  const folder = await mkdtemp(join(tmpdir(), "kit-"));
  t.after(() => rm(folder, { recursive: true, force: true }));
  const at = (path) => ({ ...get, service: { ...service, socket: { path } } });
  const none = { kind: "notSent", reason: "noService" };
  assert.deepEqual(await callService(at(join(folder, "none")), {}), none);
  assert.deepEqual(await callService(at(join(folder, "none", "none")), {}), none);
  const before = process.env.XDG_RUNTIME_DIR;
  t.after(() => { if (before === undefined) delete process.env.XDG_RUNTIME_DIR; else process.env.XDG_RUNTIME_DIR = before; });
  delete process.env.XDG_RUNTIME_DIR;
  assert.deepEqual(await callService(get, {}), none);

  const it = await fake(t, (call) => call.answer({ n: call.parameters.text.length }));
  process.env.XDG_RUNTIME_DIR = it.folder;
  const room = 4096 - JSON.stringify({ method: "org.example.Things.Get", parameters: { text: "" } }).length;
  assert.deepEqual(await callService(get, { text: "x".repeat(room) }), { kind: "done", value: room });
  assert.deepEqual(await callService(get, { text: "x".repeat(room + 1) }), { kind: "notSent", reason: "tooLong" });
  assert.equal(it.calls.length, 1);
});

test("a socket that its mode closes", { skip: process.getuid() === 0 && "root opens any" }, async (t) => {
  const it = await fake(t, (call) => call.answer({ n: 1 }));
  await chmod(join(it.folder, service.socket.perPerson), 0o000);
  assert.deepEqual(await callService(it.at(get), {}), { kind: "notSent", reason: "notAllowed" });
});

// It listens, then takes nobody from its queue until a byte comes on its input; then it
// answers each call with how many it has read.
const FULL = `
  let n = 0;
  const server = require("node:net").createServer((s) => s.on("error", () => {}).on("data", () => {
    s.end(JSON.stringify({ parameters: { n: ++n } }) + "\\0");
  }));
  server.listen({ path: process.argv[1], backlog: 1 }, () => {
    require("node:fs").writeSync(1, "listening\\n");
    require("node:fs").readSync(0, Buffer.alloc(1));
  });
`;

test("a full queue: tried again until there is room, and busy when there is none", { skip: process.platform !== "linux" && "only Linux says that a queue is full" }, async (t) => {
  const folder = await mkdtemp(join(tmpdir(), "full-"));
  const path = join(folder, "s");
  const child = spawn(process.execPath, ["-e", FULL, path], { stdio: ["pipe", "pipe", "inherit"] });
  const waiting = [];
  t.after(async () => {
    for (const s of waiting) s.destroy();
    child.kill();
    await rm(folder, { recursive: true });
  });
  await once(child.stdout, "data");

  /** One more in the queue, or the code it is refused with. */
  const enter = () => new Promise((done) => {
    const s = createConnection(path, () => { waiting.push(s); done("in"); });
    s.on("error", (e) => done(e.code));
  });
  let last;
  while ((last = await enter()) === "in") assert.ok(waiting.length < 100, "the queue fills");
  assert.equal(last, "EAGAIN");

  const full = { ...get, service: { ...service, socket: { path } } };
  assert.deepEqual(await callService(full, {}), { kind: "notSent", reason: "busy" });

  const call = callService(full, {});
  assert.equal(await enter(), "EAGAIN", "still full after the call's first try");
  child.stdin.write("1");
  assert.deepEqual(await call, { kind: "done", value: 1 }, "it is read, and the call that was busy never went out");
});

test("a wait of Infinity is no limit, and not a timer that fires at once", async (t) => {
  const it = await fake(t, (call) => setTimeout(() => call.answer({ n: 4 }), 100));
  assert.deepEqual(await callService({ ...it.at(get), timeoutMs: Infinity }, {}), { kind: "done", value: 4 });
});

test("a service that has to be held by a certain program is sent nothing by anyone else", async (t) => {
  let calls = 0;
  const it = await fake(t, (call) => { calls++; call.answer({ n: 1 }); });
  let isRight = false;
  const seen = [];
  const at = it.at(get);
  const checked = { ...at, service: { ...at.service, peer: (socket) => (seen.push(typeof socket.write), isRight) } };
  assert.deepEqual(await callService(checked, {}), { kind: "notSent", reason: "notAllowed" });
  assert.equal(calls, 0);
  isRight = true;
  assert.deepEqual(await callService(checked, {}), { kind: "done", value: 1 });
  assert.deepEqual([calls, seen], [1, ["function", "function"]]);
});
