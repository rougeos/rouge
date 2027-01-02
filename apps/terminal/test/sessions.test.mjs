// Exercise the public Kit client against the OS wire format, including bytes sent with the reply.
import assert from "node:assert/strict";
import { once } from "node:events";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { createServer } from "node:net";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { attachSession, connectTerminal, listEnvironments, newSession } from "../src/sessions.ts";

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
    { method: api + "Attach", parameters: { ...pair, ...size, sizes: true }, upgrade: true },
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
  const calls = await service(t, socket => socket.end(JSON.stringify(refused) + "\0"));
  assert.deepEqual(await attachSession(pair, window()), { kind: "failed", ...refused });
  assert.equal(calls.length, 1);
});

test("a lost Attach reply lists before reconnecting and opens only the confirmed pair", async t => {
  const calls = await service(t, (socket, n) => {
    if (n === 1) return socket.end('{"parameters":');
    if (n === 2) return socket.end(reply({ environments: [environment] }));
    socket.end(open(grid, ready, exit));
  });
  const hooks = window();
  const events = [];
  hooks.onRefresh = () => events.push("list");
  hooks.onAttach = () => events.push("attach");
  assert.deepEqual(await attachSession(pair, hooks), { kind: "ended", waitStatus: 768 });
  assert.deepEqual(events, ["list", "attach"]);
  assert.deepEqual(calls.map(call => call.method), [api + "Attach", api + "List", api + "Attach"]);
  assert.deepEqual(calls[2].parameters, { ...pair, ...size, sizes: true });
});

test("an unanswered Attach cannot follow a different shell with the same name", async t => {
  const other = { ...session, id: "abcdef123456" };
  const calls = await service(t, (socket, n) => {
    if (n === 1) return socket.end();
    socket.end(reply({ environments: [{ ...environment, sessions: [other] }] }));
  });
  const hooks = window();
  const seen = [];
  hooks.onRefresh = list => seen.push(list[0].sessions[0].id);
  hooks.onAttach = assert.fail;
  assert.deepEqual(await attachSession(pair, hooks), { kind: "unknown", reason: "closed" });
  assert.deepEqual(seen, [other.id]);
  assert.deepEqual(calls.map(call => call.method), [api + "Attach", api + "List"]);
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
  assert.deepEqual(calls[2], { method: api + "Attach", parameters: { ...pair, ...hooks.size(), sizes: true }, upgrade: true });
});

const ended = { id: pair.session, name: session.name, cause: "network_restarted" };
for (const [environments, expected] of [
  [[], { kind: "missingEnvironment" }],
  [[{ ...environment, state: "stopped" }], { kind: "disconnected" }],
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

const notKnown = { error: api + "NotKnown", parameters: {} };
for (const [stage, answer, expected] of [
  ["before the reply", "", { kind: "unknown", reason: "closed" }],
  ["after NotKnown", JSON.stringify(notKnown) + "\0", { kind: "failed", ...notKnown }],
  ["during the stream", open(grid, ready), { kind: "disconnected" }],
]) {
  test("a second loss " + stage + " still refreshes but does not start a retry loop", async t => {
    const calls = await service(t, (socket, n) => {
      assert.ok(n <= 4);
      socket.end(n % 2 ? answer : reply({ environments: [environment] }));
    });
    assert.deepEqual(await attachSession(pair, window()), expected);
    assert.deepEqual(calls.map(c => c.method), ["Attach", "List", "Attach", "List"].map(name => api + name));
  });
}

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

test("the control replays the original sizes in order without sending input or a resize", async t => {
  const received = [];
  const closed = Promise.withResolvers();
  const calls = await service(t, socket => {
    socket.on("data", bytes => received.push(bytes));
    socket.on("end", closed.resolve);
    socket.end(open(
      [5, 4, 0, 0, 0, 30, 0, 110, 0], history,
      [5, 4, 0, 0, 0, 22, 0, 87, 0], [1, 1, 0, 0, 0, 66],
      grid, ready, exit,
    ));
  });
  const events = [];
  const terminal = {
    reset() { events.push("reset"); },
    setSize({ columns, rows }) { events.push([columns, rows]); },
    async write(bytes) {
      assert.equal(await view.onInput(Uint8Array.of(99)), "over");
      assert.equal(await view.onResize({ columns: 50, rows: 10 }), "over");
      events.push([...bytes]);
    },
    goLive() { events.push("live"); },
  };
  const pane = { columns: 97, rows: 29 };
  const view = connectTerminal(pair, terminal, pane, window().signal, assert.fail);
  assert.deepEqual(await view.finished, { kind: "ended", waitStatus: 768 });
  assert.deepEqual(calls[0].parameters, { ...pair, ...pane, sizes: true });
  assert.deepEqual(events, ["reset", [110, 30], [65], [87, 22], [66], [80, 24], "live"]);
  await closed.promise;
  assert.deepEqual(received, []);
});

test("the view waits for history, keeps grid dimensions in both directions and detaches without ending the shell", async t => {
  const received = [];
  const closed = Promise.withResolvers();
  await service(t, socket => {
    socket.on("data", bytes => received.push(bytes));
    socket.on("end", closed.resolve);
    socket.write(open(grid, history, ready, [1, 1, 0, 0, 0, 66]));
  });
  const started = Promise.withResolvers();
  const rendered = Promise.withResolvers();
  const live = Promise.withResolvers();
  const events = [];
  const terminal = {
    reset() { events.push("reset"); },
    setSize({ columns, rows }) { events.push([columns, rows]); },
    async write(bytes) {
      events.push([...bytes]);
      if (bytes[0] === 65) {
        started.resolve();
        await rendered.promise;
      } else {
        live.resolve();
      }
    },
    goLive() { events.push("live"); },
  };
  const view = connectTerminal(pair, terminal, size, window().signal, assert.fail);
  await started.promise;
  assert.deepEqual(events, ["reset", [80, 24], [65]]);
  assert.equal(await view.onInput(Uint8Array.of(99)), "over");
  assert.equal(await view.onResize({ columns: 100, rows: 30 }), "over");
  rendered.resolve();
  await live.promise;
  assert.deepEqual(events, ["reset", [80, 24], [65], "live", [66]]);
  const sent = view.onInput(Uint8Array.of(3, 0));
  assert.equal(await view.onResize({ columns: 96, rows: 33 }), "full");
  assert.equal(await sent, "written");
  assert.equal(await view.onResize({ columns: 96, rows: 33 }), "written");
  await view.detach();
  assert.deepEqual(await view.finished, { kind: "detached" });
  assert.equal(await view.onInput(Uint8Array.of(99)), "over");
  await closed.promise;
  assert.deepEqual([...Buffer.concat(received)], [0, 2, 0, 0, 0, 3, 0, 2, 4, 0, 0, 0, 33, 0, 96, 0, 3, 0, 0, 0, 0]);
});

test("recovery measures the view again and drops input during the gap", async t => {
  const first = Promise.withResolvers();
  const calls = await service(t, (socket, n) => {
    if (n === 1) {
      first.resolve(socket);
      socket.on("data", () => {});
      socket.write(open(grid, ready));
    } else if (n === 2) {
      socket.end(reply({ environments: [environment] }));
    } else {
      socket.end(open(grid, history, ready, exit));
    }
  });
  const events = [];
  const live = Promise.withResolvers();
  const terminal = {
    async measured() { return { columns: 109, rows: 27 }; },
    reset() { events.push("reset"); },
    setSize({ columns, rows }) { events.push([columns, rows]); },
    async write(bytes) { events.push([...bytes]); },
    goLive() { events.push("live"); live.resolve(); },
  };
  let stale;
  const view = connectTerminal(pair, terminal, size, window().signal, environments => {
    events.push(environments[0].id);
    stale = view.onInput(Uint8Array.of(99));
  });
  await live.promise;
  assert.equal(await view.onResize({ columns: 117, rows: 29 }), "written");
  (await first.promise).end(Buffer.from([5, 4, 0, 0, 0, 42, 0, 90, 0]));
  assert.deepEqual(await view.finished, { kind: "ended", waitStatus: 768 });
  assert.equal(await stale, "over");
  assert.equal(await view.onResize({ columns: 95, rows: 33 }), "over");
  assert.deepEqual(calls[2].parameters, { ...pair, rows: 27, columns: 109, sizes: true });
  assert.deepEqual(events, ["reset", [80, 24], "live", [90, 42], pair.environment, "reset", [80, 24], [65], "live"]);
});

for (const [stage, answer] of [["a lost reply", ""], ["a broken stream", open(grid, ready)]]) {
  test("detaching during the list after " + stage + " cancels recovery", async t => {
    const listing = Promise.withResolvers();
    const calls = await service(t, (socket, n) => {
      if (n === 1) socket.end(answer);
      else listing.resolve();
    });
    const terminal = { reset() {}, setSize() {}, goLive() {}, write: assert.fail };
    const view = connectTerminal(pair, terminal, size, window().signal, assert.fail);
    await Promise.race([listing.promise, view.finished]);
    await view.detach();
    assert.deepEqual(await view.finished, { kind: "detached" });
    assert.deepEqual(calls.map(call => call.method), [api + "Attach", api + "List"]);
  });
}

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

test("a Developer Mode refusal never retries creation or offers a fallback", async t => {
  const refused = { error: api + "Refused", parameters: { reason: "not_in_dev_mode" } };
  const calls = await service(t, socket => socket.end(JSON.stringify(refused) + "\0"));
  assert.deepEqual(await newSession(pair.environment, size, window().signal), { kind: "failed", ...refused });
  assert.deepEqual(calls.map(call => call.method), [api + "NewSession"]);
});

test("the list says which environment still needs its download", async t => {
  const environments = ["waiting", "fetching", "failed", "ready", undefined].map((state, i) => ({
    ...environment, id: `env${i}`, sessions: [], setup: state && { state },
  }));
  await service(t, socket => socket.end(reply({ environments })));
  const listed = await listEnvironments();
  assert.deepEqual(listed.value.map(row => !!row.needsDownload), [true, true, true, false, false]);
});

const quiet = { id: "5f0c2a9d81be", environment: pair.environment };

test("the list names the sessions that did not answer, where the service says (T3246)", async t => {
  const environments = [undefined, null, [], [quiet]].map(unanswered => ({ ...environment, sessions: [], unanswered }));
  await service(t, socket => socket.end(reply({ environments })));
  const listed = await listEnvironments();
  assert.deepEqual(listed.value.map(row => row.unanswered), [undefined, undefined, undefined, [quiet.id]]);
});

for (const unanswered of [quiet.id, [quiet.id], [{ environment: pair.environment }], [{ ...quiet, environment: "000000000000" }]]) {
  test("a malformed unanswered is a reply that cannot be read: " + JSON.stringify(unanswered), async t => {
    await service(t, socket => socket.end(reply({ environments: [{ ...environment, sessions: [], unanswered }] })));
    assert.deepEqual(await listEnvironments(), { kind: "unknown", reason: "unreadable" });
  });
}
