// A call whose connection becomes a stream (src/serviceStream.ts), against a stand-in service: bytes
// that come with the answer, floods both ways, a service that goes, a refusal, and a close while
// writing. Run with Node's type stripping.
import { test } from "node:test";
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { once } from "node:events";
import { statSync } from "node:fs";
import { mkdtemp, rm } from "node:fs/promises";
import { createServer } from "node:net";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { openServiceStream } from "../src/serviceStream.ts";

const service = { interface: "org.example.Things", socket: { path: "" } };
const attach = { service, method: "Attach", read: (o) => o };
const REPLY = JSON.stringify({ parameters: {} }) + "\0";
const KIB = 1024;
const pause = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

/** A service that reads one call and gives its connection to `onCall`, which answers. */
async function standIn(t, onCall) {
  const folder = await mkdtemp(join(tmpdir(), "kit-"));
  const path = join(folder, "s");
  const open = new Set();
  const server = createServer((socket) => {
    open.add(socket);
    socket.on("error", () => {});
    let taken = Buffer.alloc(0);
    const onData = (data) => {
      taken = Buffer.concat([taken, data]);
      const zero = taken.indexOf(0);
      if (zero < 0) return;
      socket.off("data", onData);
      socket.pause();
      onCall(socket, JSON.parse(taken.subarray(0, zero).toString("utf8")), taken.subarray(zero + 1));
    };
    socket.on("data", onData);
  });
  await new Promise((resolve) => server.listen(path, resolve));
  t.after(async () => {
    for (const socket of open) socket.destroy();
    await new Promise((resolve) => server.close(resolve));
    await rm(folder, { recursive: true, force: true });
  });
  return { ...attach, service: { ...service, socket: { path } } };
}

async function opened(method, options) {
  const result = await openServiceStream(method, {}, options);
  assert.equal(result.kind, "open", JSON.stringify(result));
  return result.stream;
}

/** Reads until `length` bytes have come, or the end. */
async function readBytes(stream, length = Infinity) {
  const pieces = [];
  let have = 0;
  while (have < length) {
    const read = await stream.read();
    if (read.kind !== "bytes") return { bytes: Buffer.concat(pieces), end: read.kind };
    assert.ok(read.bytes instanceof Uint8Array);
    pieces.push(read.bytes);
    have += read.bytes.length;
  }
  return { bytes: Buffer.concat(pieces) };
}

/** Bytes of which each says where it belongs: a piece lost, doubled or moved shows. */
function numbered(length, from = 0) {
  const bytes = Buffer.alloc(length);
  for (let i = 0; i < length; i++) bytes[i] = ((from + i) * 7 + ((from + i) >> 8)) & 0xff;
  return bytes;
}

test("the call asks for the upgrade; bytes that come with the answer are the stream's first", async (t) => {
  // Not text: zeros, and what no UTF-8 holds.
  const first = Buffer.from([0, 0xff, 0xfe, 10, 0, 0x80, 1]);
  let call;
  const method = await standIn(t, (socket, said) => {
    call = said;
    socket.end(Buffer.concat([Buffer.from(JSON.stringify({ parameters: { n: 4 } }) + "\0"), first]));
  });
  const result = await openServiceStream(method, { of: "é" });
  assert.equal(result.kind, "open");
  assert.deepEqual(result.value, { n: 4 });
  assert.deepEqual(call, { method: "org.example.Things.Attach", parameters: { of: "é" }, upgrade: true });
  assert.deepEqual(await readBytes(result.stream), { bytes: first, end: "ended" });
  assert.deepEqual(await result.stream.read(), { kind: "ended" });
});

test("an answer cut at any byte is read once, and no byte of the stream is lost with it", async (t) => {
  const tail = numbered(16);
  const all = Buffer.concat([Buffer.from(REPLY), tail]);
  let cut = 0;
  const method = await standIn(t, (socket) => {
    socket.write(all.subarray(0, cut));
    setImmediate(() => setImmediate(() => socket.end(all.subarray(cut))));
  });
  for (cut = 1; cut < all.length; cut++) assert.deepEqual(await readBytes(await opened(method)), { bytes: tail, end: "ended" }, `cut at ${cut}`);
});

test("an app that does not read holds the service back, and then gets every byte in order", async (t) => {
  const CHUNK = 64 * KIB;
  const ALL = 32 * KIB * KIB;
  let sent = 0;
  const method = await standIn(t, (socket) => {
    socket.write(REPLY);
    const more = () => {
      while (sent < ALL) {
        const chunk = numbered(CHUNK, sent);
        sent += CHUNK;
        if (!socket.write(chunk)) return void socket.once("drain", more);
      }
      socket.end();
    };
    more();
  });
  const stream = await opened(method);
  await pause(500);
  // What the service could give away: what is held here, and what two sockets and Node hold.
  assert.ok(sent <= 2 * KIB * KIB, `${sent} bytes left the service with nobody reading`);
  let ticks = 0;
  const timer = setInterval(() => ticks++, 1);
  let have = 0;
  for (;;) {
    const read = await stream.read();
    if (read.kind !== "bytes") {
      assert.equal(read.kind, "ended");
      break;
    }
    assert.ok(numbered(read.bytes.length, have).equals(read.bytes), `wrong bytes at ${have}`);
    have += read.bytes.length;
  }
  clearInterval(timer);
  assert.equal(have, ALL);
  assert.ok(ticks > 3, "no timer ran while the flood was read");
});

test("a service that does not read: writes are refused whole, and memory does not grow", async (t) => {
  const CHUNK = 64 * KIB;
  let server;
  const method = await standIn(t, (socket) => {
    server = socket;
    socket.write(REPLY);
  });
  const stream = await opened(method);
  const writes = [];
  for (let i = 0; i < 200; i++) writes.push(stream.write(numbered(CHUNK, i * CHUNK)));
  const said = [];
  writes.forEach((write, i) => write.then((word) => { said[i] = word; }));
  await pause(200);
  const full = said.filter((word) => word === "full").length;
  // 1 MiB waits, and the sockets hold a little more; all the rest is refused at once.
  assert.ok(full >= 200 - 32, `only ${full} of 200 writes of 64 KiB were refused`);
  const taken = 200 - full;
  let have = 0;
  const all = new Promise((resolve) => server.on("data", (data) => {
    assert.ok(numbered(data.length, have).equals(data), `wrong bytes at ${have}`);
    have += data.length;
    if (have >= taken * CHUNK) resolve();
  }));
  server.resume();
  await all;
  assert.deepEqual((await Promise.all(writes)).slice(0, taken), Array(taken).fill("written"));
  await pause(50);
  assert.equal(have, taken * CHUNK, "bytes of a refused write came");
  assert.equal(await stream.write(Buffer.from("again")), "written");
});

test("a writer that waits for each write goes at the service's pace", async (t) => {
  const method = await standIn(t, (socket) => socket.write(REPLY));
  const stream = await opened(method);
  let written = 0;
  void (async () => {
    while (await stream.write(Buffer.alloc(64 * KIB)) === "written") written++;
  })();
  await pause(300);
  assert.ok(written < 32, `${written} writes of 64 KiB ended with nobody reading`);
  stream.close();
});

test("a flood both ways with a slow reader arrives whole", async (t) => {
  const method = await standIn(t, (socket) => {
    socket.write(REPLY);
    socket.pipe(socket);
  });
  const stream = await opened(method);
  const CHUNK = 64 * KIB;
  const COUNT = 128;
  const writing = (async () => {
    for (let i = 0; i < COUNT; i++) assert.equal(await stream.write(numbered(CHUNK, i * CHUNK)), "written");
  })();
  let have = 0;
  for (let reads = 0; have < COUNT * CHUNK; reads++) {
    if (reads % 16 === 0) await pause(5);
    const read = await stream.read();
    assert.equal(read.kind, "bytes");
    assert.ok(numbered(read.bytes.length, have).equals(read.bytes), `wrong bytes at ${have}`);
    have += read.bytes.length;
  }
  await writing;
  stream.close();
});

test("two streams at once: one that nobody reads holds up only itself", async (t) => {
  const method = await standIn(t, (socket, call) => {
    socket.write(REPLY);
    if (call.parameters.which === "flood") {
      const more = () => { while (socket.write(Buffer.alloc(64 * KIB, 1))); };
      socket.on("drain", more);
      more();
    } else socket.pipe(socket);
  });
  const [flooded, echo] = await Promise.all(["flood", "echo"].map(async (which) => (await openServiceStream(method, { which })).stream));
  await pause(100);
  for (let i = 0; i < 50; i++) {
    const bytes = numbered(1000, i);
    assert.equal(await echo.write(bytes), "written");
    assert.deepEqual(await readBytes(echo, bytes.length), { bytes });
  }
  const { bytes } = await readBytes(flooded, 1);
  assert.equal(bytes[0], 1);
  flooded.close();
  echo.close();
});

// A service in a process of its own. It answers, and then does what `then` says.
async function childService(t, then) {
  const folder = await mkdtemp(join(tmpdir(), "kit-"));
  const path = join(folder, "s");
  const code = `
    const net = require("node:net");
    const fs = require("node:fs");
    net.createServer((s) => {
      s.on("error", () => {});
      s.on("close", () => fs.appendFileSync(process.argv[1] + ".closed", "x"));
      s.once("data", () => { ${then} });
    }).listen(process.argv[1], () => console.log("up"));`;
  const child = spawn(process.execPath, ["-e", code, path], { stdio: ["ignore", "pipe", "inherit"] });
  t.after(async () => {
    child.kill("SIGKILL");
    await rm(folder, { recursive: true, force: true });
  });
  await once(child.stdout, "data");
  return {
    method: { ...attach, service: { ...service, socket: { path } } },
    child,
    /** Holds this process, so that it reads nothing, until the service has closed. */
    waitUntilClosed: () => {
      const giveUp = performance.now() + 5000;
      while (!statSync(`${path}.closed`, { throwIfNoEntry: false })) assert.ok(performance.now() < giveUp, "the service did not close");
    },
  };
}

test("a service that dies with all read: what it sent comes, then the end", async (t) => {
  const { method, child } = await childService(t, `s.write(${JSON.stringify(REPLY)} + "half a fra"); s.resume();`);
  const stream = await opened(method);
  assert.deepEqual(await readBytes(stream, 10), { bytes: Buffer.from("half a fra") });
  const next = stream.read();
  child.kill("SIGKILL");
  assert.deepEqual(await next, { kind: "ended" });
  assert.equal(await stream.write(Buffer.from("x")), "over");
});

test("a service that dies with the app's bytes unread: the stream is lost", { skip: process.platform !== "linux" && "only Linux says so" }, async (t) => {
  const { method, child } = await childService(t, `s.pause(); s.write(${JSON.stringify(REPLY)});`);
  const stream = await opened(method);
  // More than Node reads ahead of a service that has stopped reading: some stays in the socket.
  assert.equal(await stream.write(Buffer.alloc(192 * KIB)), "written");
  const next = stream.read();
  child.kill("SIGKILL");
  assert.deepEqual(await next, { kind: "lost" });
});

test("a service that has closed fails the write, and what it last said is still read", async (t) => {
  const last = numbered(4000);
  const { method, waitUntilClosed } = await childService(t, `
    s.write(${JSON.stringify(REPLY)});
    setTimeout(() => s.end(Buffer.from("${last.toString("base64")}", "base64"), () => s.destroy()), 100);`);
  const stream = await opened(method);
  waitUntilClosed();
  assert.equal(await stream.write(Buffer.from("typed")), "over");
  assert.deepEqual(await readBytes(stream), { bytes: last, end: "ended" });
});

test("a refusal that comes before the call is read is the answer", async (t) => {
  const refusal = JSON.stringify({ error: "org.example.Things.Refused", parameters: { reason: "not_allowed" } }) + "\0";
  const folder = await mkdtemp(join(tmpdir(), "kit-"));
  const path = join(folder, "s");
  const code = `
    const net = require("node:net");
    net.createServer((s) => {
      s.on("error", () => {});
      s.on("close", () => require("node:fs").appendFileSync(process.argv[1] + ".closed", "x"));
      s.pause();
      s.end(${JSON.stringify(refusal)}, () => s.destroy());
    }).listen(process.argv[1], () => console.log("up"));`;
  const child = spawn(process.execPath, ["-e", code, path], { stdio: ["ignore", "pipe", "inherit"] });
  t.after(async () => {
    child.kill();
    await rm(folder, { recursive: true, force: true });
  });
  await once(child.stdout, "data");
  const method = { ...attach, service: { ...service, socket: { path } } };
  for (let i = 0; i < 40; i++) {
    const result = openServiceStream(method, {});
    // Half of them with the service gone before the call is written.
    const giveUp = performance.now() + 5000;
    while (i % 2 === 0 && (statSync(`${path}.closed`, { throwIfNoEntry: false })?.size ?? 0) <= i) assert.ok(performance.now() < giveUp);
    assert.deepEqual(await result, { kind: "failed", error: "org.example.Things.Refused", parameters: { reason: "not_allowed" } });
  }
});

test("closed while writing: every write and read ends, and the service sees it", async (t) => {
  let left;
  const method = await standIn(t, (socket) => {
    socket.write(REPLY);
    left = once(socket, "close");
    // It takes nothing until the app has closed.
    setTimeout(() => socket.resume(), 200);
  });
  const stream = await opened(method);
  const read = stream.read();
  assert.throws(() => stream.read(), /one read at a time/);
  const writes = Array.from({ length: 16 }, () => stream.write(Buffer.alloc(64 * KIB)));
  stream.close();
  stream.close();
  assert.deepEqual(await read, { kind: "closed" });
  for (const said of await Promise.all(writes)) assert.ok(said === "over" || said === "written", said);
  assert.ok((await Promise.all(writes)).includes("over"));
  assert.equal(await stream.write(Buffer.from("x")), "over");
  assert.deepEqual(await stream.read(), { kind: "closed" });
  await left;
});

test("aborting the signal closes the stream, and drops what was not read", async (t) => {
  let left;
  const method = await standIn(t, (socket) => {
    socket.write(REPLY + "unread");
    left = once(socket, "close");
    socket.resume();
  });
  const own = new AbortController();
  const stream = await opened(method, { signal: own.signal });
  own.abort();
  assert.deepEqual(await stream.read(), { kind: "closed" });
  await left;
});

test("an answer that is not the last of its call opens nothing, and no service is not a stream", async (t) => {
  const method = await standIn(t, (socket) => socket.write(JSON.stringify({ parameters: {}, continues: true }) + "\0"));
  assert.deepEqual(await openServiceStream(method, {}), { kind: "unknown", reason: "unreadable" });
  const gone = { ...method, service: { ...service, socket: { path: join(tmpdir(), "kit-no-such-socket") } } };
  assert.deepEqual(await openServiceStream(gone, {}), { kind: "notSent", reason: "noService" });
});
