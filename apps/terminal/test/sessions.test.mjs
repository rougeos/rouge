// Exercise the public Kit client against the OS wire format, including bytes sent with the reply.
import assert from "node:assert/strict";
import { once } from "node:events";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { createServer } from "node:net";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { attachSession, listEnvironments, newSession } from "../src/sessions.ts";

const api = "com.rougeos.Environments.";
const pair = { environment: "aabbccddeeff", session: "112233445566" };
const size = { rows: 24, columns: 80 };
const session = { id: pair.session, environment: pair.environment, name: "editor", folder: null, windows: 0 };
const environment = {
  id: pair.environment, name: "Work", state: "running", folders: ["/work"], sessions: [session], ended: [],
};
const grid = [5, 4, 0, 0, 0, 24, 0, 80, 0];
const ready = [6, 0, 0, 0, 0];
const exit = [4, 4, 0, 0, 0, 0, 3, 0, 0];
const reply = parameters => JSON.stringify({ parameters }) + "\0";
const open = (...frames) => Buffer.concat([Buffer.from(reply({})), Buffer.from(frames.flat())]);

async function service(t, respond) {
  const previous = process.env.XDG_RUNTIME_DIR;
  const dir = await mkdtemp(join(tmpdir(), "t-"));
  await mkdir(join(dir, "rouge-environments"));
  process.env.XDG_RUNTIME_DIR = dir;
  const calls = [];
  const sockets = new Set();
  const server = createServer(socket => {
    sockets.add(socket);
    socket.on("error", () => {});
    let bytes = Buffer.alloc(0);
    function read(chunk) {
      bytes = Buffer.concat([bytes, chunk]);
      const at = bytes.indexOf(0);
      if (at === -1) return;
      socket.off("data", read);
      const call = JSON.parse(bytes.subarray(0, at));
      calls.push(call);
      respond(socket, calls.length, call);
    }
    socket.on("data", read);
  });
  t.after(async () => {
    if (previous === undefined) delete process.env.XDG_RUNTIME_DIR;
    else process.env.XDG_RUNTIME_DIR = previous;
    for (const socket of sockets) socket.destroy();
    await new Promise(resolve => server.close(resolve));
    await rm(dir, { recursive: true, force: true });
  });
  server.listen(join(dir, "rouge-environments/sessions.sock"));
  await once(server, "listening");
  return calls;
}

function window() {
  return {
    signal: AbortSignal.timeout(3000),
    size: () => size,
    onRefresh() {},
    onAttach() {},
    onEvent() {},
  };
}

test("create once, suppress input during history, send input, resize and detach without ending", async t => {
  const received = [];
  const closed = Promise.withResolvers();
  const calls = await service(t, (socket, n) => {
    if (n === 1) return socket.end(reply({ session: pair.session }));
    socket.on("data", bytes => received.push(bytes));
    socket.on("end", closed.resolve);
    socket.write(open(grid, [1, 1, 0, 0, 0, 65], ready, [1, 1, 0, 0, 0, 66]));
  });
  const hooks = window();
  const created = await newSession(pair.environment, size, hooks.signal);
  assert.deepEqual(created, { kind: "done", value: pair });
  let writer;
  let suppressed;
  let sent;
  const events = [];
  hooks.onAttach = attachment => { writer = attachment; };
  hooks.onEvent = event => {
    events.push(event);
    if (event.kind === "size") suppressed = writer.input(Uint8Array.of(99));
    if (event.kind === "replayed") {
      sent = (async () => {
        assert.equal(await writer.input(Uint8Array.of(3, 0)), "written");
        assert.equal(await writer.resize(25, 81), "written");
        await writer.detach();
      })();
    }
  };
  assert.deepEqual(await attachSession(created.value, hooks), { kind: "detached" });
  await sent;
  await closed.promise;
  assert.equal(await suppressed, "full");
  assert.deepEqual(events.map(e => [e.kind, e.isReplay]), [
    ["size", true], ["output", true], ["replayed", undefined], ["output", false],
  ]);
  assert.deepEqual(calls, [
    { method: api + "NewSession", parameters: { environment: pair.environment, ...size } },
    { method: api + "Attach", parameters: { ...pair, ...size }, upgrade: true },
  ]);
  assert.deepEqual([...Buffer.concat(received)], [0, 2, 0, 0, 0, 3, 0, 2, 4, 0, 0, 0, 25, 0, 81, 0, 3, 0, 0, 0, 0]);
});

for (const answer of ["", JSON.stringify({ error: api + "NotKnown", parameters: {} }) + "\0", reply({ session: 5 })]) {
  test("uncertain NewSession lists once without opening or creating again: " + (answer.slice(0, -1) || "EOF"), async t => {
    const calls = await service(t, (socket, n) => socket.end(n === 1 ? answer : reply({ environments: [environment] })));
    const result = await newSession(pair.environment, size, window().signal);
    assert.equal(result.kind, "uncertain");
    assert.equal(result.refreshed.value[0].sessions[0].id, pair.session);
    assert.deepEqual(calls.map(c => c.method), [api + "NewSession", api + "List"]);
  });
}

test("refusal preserves the OS reason", async t => {
  const refused = { error: api + "Refused", parameters: { reason: "no_environment" } };
  await service(t, socket => socket.end(JSON.stringify(refused) + "\0"));
  assert.deepEqual(await attachSession(pair, window()), { kind: "failed", ...refused });
});

test("a broken replay lists again, resets and reattaches the same pair at the latest size", async t => {
  const calls = await service(t, (socket, n) => {
    if (n === 1) return socket.end(open(grid, ready.slice(0, 2)));
    if (n === 2) return socket.end(reply({ environments: [environment] }));
    socket.end(open(grid, ready, exit));
  });
  const hooks = window();
  const history = [];
  const writers = [];
  hooks.onAttach = writer => writers.push(writer);
  hooks.onEvent = event => history.push(event.kind);
  hooks.onRefresh = () => { hooks.size = () => ({ rows: 30, columns: 90 }); };
  assert.deepEqual(await attachSession(pair, hooks), { kind: "ended", waitStatus: 768 });
  assert.deepEqual(history, ["size", "disconnected", "size", "replayed"]);
  assert.equal(writers.length, 2);
  assert.equal(await writers[0].input(Uint8Array.of(1)), "over");
  assert.deepEqual(calls[2], { method: api + "Attach", parameters: { ...pair, ...hooks.size() }, upgrade: true });
});

const ended = { id: pair.session, name: session.name, cause: "network_restarted" };
for (const [environments, expected] of [
  [[], { kind: "missingEnvironment" }],
  [[{ ...environment, sessions: [] }, { ...environment, id: "other", sessions: [{ ...session, environment: "other" }] }], { kind: "disconnected" }],
  [[{ ...environment, sessions: [], ended: [ended] }], { kind: "recorded", ended }],
]) {
  test("partial status followed by " + expected.kind, async t => {
    const calls = await service(t, (socket, n) => socket.end(n === 1 ? open(grid, ready, exit.slice(0, -1)) : reply({ environments })));
    assert.deepEqual(await attachSession(pair, window()), expected);
    assert.equal(calls.length, 2);
  });
}

test("the list rejects a session in another environment", async t => {
  await service(t, socket => socket.end(reply({ environments: [{ ...environment, id: "other" }] })));
  assert.deepEqual(await listEnvironments(), { kind: "unknown", reason: "unreadable" });
});

test("a second drop still refreshes but does not start a retry loop", async t => {
  const calls = await service(t, (socket, n) => {
    assert.ok(n <= 4);
    socket.end(n % 2 ? open(grid, ready) : reply({ environments: [environment] }));
  });
  assert.deepEqual(await attachSession(pair, window()), { kind: "disconnected" });
  assert.deepEqual(calls.map(c => c.method), ["Attach", "List", "Attach", "List"].map(name => api + name));
});

test("aborting a window during replay silences the rest of the same read and stops recovery", async t => {
  const calls = await service(t, socket => socket.write(open(grid, ready, exit)));
  const controller = new AbortController();
  const hooks = window();
  hooks.signal = controller.signal;
  const events = [];
  hooks.onEvent = event => {
    events.push(event.kind);
    controller.abort();
  };
  assert.deepEqual(await attachSession(pair, hooks), { kind: "detached" });
  assert.deepEqual(events, ["size"]);
  assert.equal(calls.length, 1);
});

test("detach from onAttach sends a frame without waiting for history", async t => {
  const detached = Promise.withResolvers();
  await service(t, socket => {
    socket.on("data", bytes => detached.resolve([...bytes]));
    socket.on("end", () => detached.resolve([]));
    socket.write(open());
  });
  const hooks = window();
  hooks.onAttach = writer => writer.detach();
  assert.deepEqual(await attachSession(pair, hooks), { kind: "detached" });
  assert.deepEqual(await detached.promise, [3, 0, 0, 0, 0]);
});

const history = [1, 1, 0, 0, 0, 65];

test("another read cannot enable input or deliver live output while history is pending", async t => {
  const server = Promise.withResolvers();
  await service(t, socket => {
    socket.write(open(grid, history));
    server.resolve(socket);
  });
  const started = Promise.withResolvers();
  const rendered = Promise.withResolvers();
  const events = [];
  const hooks = window();
  let writer;
  hooks.onAttach = attachment => { writer = attachment; };
  hooks.onEvent = event => {
    events.push(event.kind);
    if (event.kind === "output" && event.isReplay) {
      started.resolve();
      return rendered.promise;
    }
  };
  const finished = attachSession(pair, hooks);
  await started.promise;
  const socket = await server.promise;
  socket.end(Buffer.from([...ready, ...history, ...exit]));
  await once(socket, "finish");
  await new Promise(resolve => setImmediate(resolve));
  assert.deepEqual(events, ["size", "output"]);
  assert.equal(await writer.input(Uint8Array.of(3)), "full");
  rendered.resolve();
  assert.deepEqual(await finished, { kind: "ended", waitStatus: 768 });
  assert.deepEqual(events, ["size", "output", "replayed", "output"]);
});

for (const action of ["abort", "detach", "reject"]) {
  test(action + " while the control is full releases the attachment and skips remaining frames", async t => {
    const closed = Promise.withResolvers();
    const calls = await service(t, socket => {
      socket.on("close", closed.resolve);
      socket.on("data", () => {});
      socket.write(open(grid, history, ready, history, exit));
    });
    const controller = new AbortController();
    const hooks = window();
    hooks.signal = controller.signal;
    const started = Promise.withResolvers();
    const rendered = Promise.withResolvers();
    const events = [];
    let writer;
    hooks.onAttach = attachment => { writer = attachment; };
    hooks.onEvent = event => {
      events.push(event.kind);
      if (event.kind === "output") {
        started.resolve();
        return rendered.promise;
      }
    };
    const finished = attachSession(pair, hooks);
    await started.promise;
    if (action === "reject") {
      rendered.reject(new Error("control closed"));
      await assert.rejects(finished, /control closed/);
    } else {
      if (action === "abort") controller.abort();
      else await writer.detach();
      assert.deepEqual(await finished, { kind: "detached" });
      rendered.reject(new Error("late rejection"));
    }
    await closed.promise;
    assert.equal(await writer.input(Uint8Array.of(3)), "over");
    assert.deepEqual(events, ["size", "output"]);
    assert.equal(calls.length, 1);
  });
}

test("detach cancels a pending disconnect notification before any reconnect", async t => {
  const calls = await service(t, socket => socket.end(open(grid)));
  const hooks = window();
  let writer;
  hooks.onAttach = attachment => { writer = attachment; };
  const started = Promise.withResolvers();
  const handling = Promise.withResolvers();
  hooks.onEvent = event => {
    if (event.kind !== "disconnected") return;
    started.resolve();
    return handling.promise;
  };
  const finished = attachSession(pair, hooks);
  await started.promise;
  await writer.detach();
  assert.deepEqual(await finished, { kind: "detached" });
  assert.equal(calls.length, 1);
});
