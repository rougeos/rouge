// What Files says to the dock, over a stand-in dock on a socket of the test's own. The check of
// the other end is a stand-in too: Kit's is the native module's.
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { mkdtemp, rm } from "node:fs/promises";
import { createServer } from "node:net";
import { join } from "node:path";
import { after, test } from "node:test";
import { setTimeout as delay } from "node:timers/promises";
import { fileURLToPath, pathToFileURL } from "node:url";
import { tmpdir } from "node:os";
import { build } from "esbuild";

const app = fileURLToPath(new URL("..", import.meta.url));
// A socket's path is short.
const dir = await mkdtemp(join(tmpdir(), "files-dock-"));
after(() => rm(dir, { recursive: true, force: true }));
const bundle = join(dir, "report.mjs");
await build({
  stdin: { contents: `export { reportTrash } from "./src/trashReport.ts";`, resolveDir: app },
  outfile: bundle,
  platform: "node",
  format: "esm",
  bundle: true,
  external: ["react", "react/*", "bun:*", "@rouge-kit/react/platform"],
  banner: { js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
});
const { reportTrash } = await import(pathToFileURL(bundle).href);

async function until(check, within = 4000) {
  const end = performance.now() + within;
  while (!check()) {
    assert.ok(performance.now() < end, "timed out");
    await delay(5);
  }
}

// `answer`: what the call is answered with; "close": closed unanswered; null: nothing yet.
async function dock(t, { answer = () => ({ parameters: {} }), isReading = true } = {}) {
  const runtime = await mkdtemp(join(dir, "run-"));
  const before = process.env.XDG_RUNTIME_DIR;
  process.env.XDG_RUNTIME_DIR = runtime;
  const connections = [];
  const server = createServer(socket => {
    const connection = { socket, at: performance.now(), said: [], isClosed: false };
    connections.push(connection);
    let taken = Buffer.alloc(0);
    socket.on("error", () => {});
    socket.on("close", () => { connection.isClosed = true; });
    socket.on("data", data => {
      taken = Buffer.concat([taken, data]);
      for (let zero; (zero = taken.indexOf(0)) >= 0; taken = taken.subarray(zero + 1)) {
        connection.said.push(JSON.parse(taken.subarray(0, zero)));
        if (connection.said.length > 1) continue;
        const reply = answer(connections.length);
        if (reply === "close") return void socket.destroy();
        if (reply === null) continue;
        socket.write(JSON.stringify(reply) + "\0");
        if (!isReading) socket.pause();
      }
    });
  });
  const listen = () => new Promise(resolve => server.listen(join(runtime, "com.rougeos.Dock"), resolve));
  await listen();
  t.after(() => {
    process.env.XDG_RUNTIME_DIR = before;
    connections.forEach(connection => connection.socket.destroy());
    server.close();
  });
  return { connections };
}

// The state's source: tells what it has at once, as TrashStatus does.
function source(first = { state: "empty" }) {
  const followers = new Set();
  let state = first;
  return {
    followers,
    follow(follower) {
      followers.add(follower);
      if (state) follower(state);
      return () => followers.delete(follower);
    },
    say(next) {
      state = next;
      followers.forEach(follower => follower(next));
    },
  };
}

function report(t, trash, peer = () => true) {
  const stop = reportTrash(trash, peer);
  t.after(stop);
  return stop;
}

const call = { method: "com.rougeos.Dock.ReportTrash", parameters: {}, upgrade: true };

test("one call, then the state at once and at each change, and nothing while nothing changes", async t => {
  const { connections } = await dock(t);
  const trash = source();
  const stop = report(t, trash);
  await until(() => connections[0]?.said.length === 2);
  assert.deepEqual(connections[0].said, [call, { state: "empty" }]);
  trash.say({ state: "full", count: 3 });
  await until(() => connections[0].said.length === 3);
  assert.deepEqual(connections[0].said[2], { state: "full", count: 3 });
  await delay(1200);
  assert.equal(connections[0].said.length, 3);
  assert.equal(connections.length, 1);
  stop();
  await until(() => connections[0].isClosed && !trash.followers.size);
});

test("no state is sent before the dock has answered the call", async t => {
  const { connections } = await dock(t, { answer: () => null });
  const trash = source();
  report(t, trash);
  await until(() => connections[0]?.said.length === 1);
  trash.say({ state: "full", count: 2 });
  await delay(500);
  assert.deepEqual(connections[0].said, [call]);
  connections[0].socket.write(JSON.stringify({ parameters: {} }) + "\0");
  await until(() => connections[0].said.length === 2);
  assert.deepEqual(connections[0].said[1], { state: "full", count: 2 });
});

test("a state not read yet is not said", async t => {
  const { connections } = await dock(t);
  const trash = source(null);
  report(t, trash);
  await until(() => trash.followers.size);
  await delay(100);
  assert.deepEqual(connections[0].said, [call]);
  trash.say({ state: "unknown" });
  await until(() => connections[0].said.length === 2);
});

test("while a write waits only the newest state is kept", async t => {
  const { connections } = await dock(t, { isReading: false });
  const trash = source();
  report(t, trash);
  await until(() => trash.followers.size);
  // A dock that does not read: the socket fills, and a write waits.
  const states = 200_000;
  for (let i = 1; i <= states; i++) {
    trash.say({ state: "full", count: i });
    if (i % 100 === 0) await delay(0);
  }
  connections[0].socket.resume();
  await until(() => connections[0].said.at(-1)?.count === states, 20_000);
  assert.ok(connections[0].said.length < states / 2, `${connections[0].said.length} said of ${states}`);
});

for (const [name, options, peer] of [
  ["a refused call", { answer: () => ({ error: "com.rougeos.Dock.NotAllowed" }) }],
  ["a connection closed unanswered", { answer: () => "close" }],
  ["a peer that fails the check", {}, () => false],
]) {
  test(name + " is tried again after a pause that doubles, and no state is sent", async t => {
    const { connections } = await dock(t, options);
    const trash = source();
    report(t, trash, peer);
    await until(() => connections.length === 3, 6000);
    const [first, second, third] = connections;
    assert.ok(second.at - first.at >= 990 && second.at - first.at < 1800, String(second.at - first.at));
    assert.ok(third.at - second.at >= 1990 && third.at - second.at < 3000, String(third.at - second.at));
    assert.equal(trash.followers.size, 0);
    // A peer that fails the check is not written to at all.
    await until(() => third.isClosed);
    assert.deepEqual(connections.map(connection => connection.said), peer ? [[], [], []] : [[call], [call], [call]]);
  });
}

test("a dock that comes later is found after the pause", async t => {
  const runtime = await mkdtemp(join(dir, "late-"));
  const before = process.env.XDG_RUNTIME_DIR;
  process.env.XDG_RUNTIME_DIR = runtime;
  const connections = [];
  const server = createServer(socket => {
    connections.push(performance.now());
    socket.destroy();
  });
  t.after(() => {
    process.env.XDG_RUNTIME_DIR = before;
    server.close();
  });
  const start = performance.now();
  report(t, source());
  await delay(300);
  await new Promise(resolve => server.listen(join(runtime, "com.rougeos.Dock"), resolve));
  await until(() => connections.length === 1);
  assert.ok(connections[0] - start >= 990);
});

test("a connection lost is made again, and says the state", async t => {
  const { connections } = await dock(t);
  const trash = source();
  report(t, trash);
  await until(() => connections[0]?.said.length === 2);
  connections[0].socket.destroy();
  await until(() => !trash.followers.size);
  trash.say({ state: "full", count: 1 });
  await until(() => connections[1]?.said.length === 2);
  assert.deepEqual(connections[1].said, [call, { state: "full", count: 1 }]);
});

for (const error of ["org.varlink.service.MethodNotFound", "org.varlink.service.InterfaceNotFound"]) {
  test("an older dock is not asked again: " + error, async t => {
    const { connections } = await dock(t, { answer: () => ({ error }) });
    const trash = source();
    report(t, trash);
    await delay(2500);
    assert.equal(connections.length, 1);
    assert.equal(trash.followers.size, 0);
  });
}

test("after a connection that held, the pause is the first one again", async t => {
  // Two refusals make the next pause 4 s; the third is taken and held.
  const { connections } = await dock(t, { answer: which => (which < 3 ? "close" : { parameters: {} }) });
  const trash = source();
  report(t, trash);
  await until(() => connections[2]?.said.length === 2, 6000);
  await delay(10_200);
  const lost = performance.now();
  connections[2].socket.destroy();
  await until(() => connections.length === 4, 6000);
  assert.ok(connections[3].at - lost < 1800, String(connections[3].at - lost));
});

for (const [name, isThere] of [["a connection to the dock", true], ["the wait for a dock", false]]) {
  test(name + " does not keep the process from ending", async t => {
    const { connections } = isThere ? await dock(t) : { connections: [] };
    const runtime = isThere ? process.env.XDG_RUNTIME_DIR : await mkdtemp(join(dir, "empty-"));
    const child = spawn(process.execPath, ["--input-type=module", "-e", `
      const { reportTrash } = await import(${JSON.stringify(pathToFileURL(bundle).href)});
      reportTrash({ follow: tell => { tell({ state: "empty" }); return () => {}; } }, () => true);
      setTimeout(() => {}, 500);
    `], { env: { ...process.env, XDG_RUNTIME_DIR: runtime }, stdio: "inherit" });
    t.after(() => child.kill());
    const code = await Promise.race([new Promise(resolve => child.on("exit", resolve)), delay(5000, "running", { ref: false })]);
    assert.equal(code, 0);
    if (isThere) {
      await until(() => connections[0]?.isClosed);
      assert.deepEqual(connections[0].said, [call, { state: "empty" }]);
    }
  });
}
