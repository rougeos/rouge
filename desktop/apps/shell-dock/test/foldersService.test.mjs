// The dock's service for its folders and its settings (T780, T2417, T3183): what it tells and takes, and that it holds to its
// bounds whatever a caller sends. Node alone: the dock's own thread is this test's own here.
import assert from "node:assert/strict";
import { chmodSync, lstatSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { createConnection, createServer } from "node:net";
import { tmpdir } from "node:os";
import { join, relative, resolve } from "node:path";
import { monitorEventLoopDelay, performance } from "node:perf_hooks";
import test from "node:test";
import { setTimeout as sleep } from "node:timers/promises";
import { BOUNDS, serveFolders } from "../src/foldersService.ts";
import { threadsMade } from "./threadsMade.mjs";
import { dockFolders, isInDock, keepInDock } from "../../../../kit/packages/system/src/dockFolders.ts";
import { dockSettings, setDockHiding, setDockSize } from "../../../../kit/packages/system/src/dockSettings.ts";

const until = async (is, what) => {
  for (const end = Date.now() + 5000; Date.now() < end; await sleep(10)) {
    const found = await is();
    if (found) return found;
  }
  assert.fail(`not within 5 s: ${what}`);
};
/** A socket's path has room for a hundred characters: from where this runs, it is short in any checkout. */
const newFolder = () => {
  const folder = mkdtempSync(join(tmpdir(), "kd-")), near = relative(process.cwd(), folder);
  return near.length < folder.length ? near : folder;
};
const isThere = path => {
  try {
    return lstatSync(path).isSocket();
  } catch {
    return false;
  }
};

// With no module to ask, nobody may say how the Trash is.
const NO_SETTINGS = { settings: () => ({ size: 48, isHiding: false, isFull: false }), onSet: async () => {}, peerModule: "/none", onTrash: () => {} };

/** A service of its own with a Home beside it. `asked` is what came to the dock's own thread, and `list.now` what
 *  is in the dock. */
async function served(t, { onKeep = (_, isKept) => (isKept ? "kept" : "letGo"), bounds = {}, prepare = () => {}, folders = [], peer = "/none", onTrash = () => {} } = {}) {
  const root = newFolder();
  const home = join(root, "files"), socket = join(root, "com.rougeos.Dock");
  mkdirSync(join(home, "Projects", "Rouge site"), { recursive: true });
  writeFileSync(join(home, "notes.txt"), "");
  symlinkSync(join(home, "Projects"), join(home, "link"));
  await prepare(socket);
  const asked = [], ended = [], list = { now: folders };
  const chosen = { now: { size: 48, isHiding: false, isFull: false } }, set = [];
  const service = serveFolders({
    socket, home,
    folders: () => list.now,
    settings: () => chosen.now,
    onSet: async change => {
      set.push({ ...change, at: performance.now() });
      chosen.now = { ...chosen.now, ...change };
    },
    peerModule: peer,
    onTrash,
    onKeep: (path, isKept) => {
      asked.push({ path: Buffer.from(path).toString(), isKept, at: performance.now() });
      return onKeep(path, isKept, list);
    },
    onEnded: why => ended.push(why),
  }, { ...BOUNDS, ...bounds });
  t.after(async () => {
    service.end();
    await sleep(50);
    rmSync(root, { recursive: true, force: true });
  });
  process.env.XDG_RUNTIME_DIR = root;
  await until(() => ended.length > 0 || (isThere(socket) && readdirSync(root).length === 2), "the socket");
  return { root, home, socket, service, asked, ended, list, chosen, set };
}

/** A connection as it is: what it sends is up to the test. */
function raw(socket) {
  const connection = createConnection(socket);
  const got = { text: "", isClosed: false };
  connection.on("data", data => (got.text += data));
  connection.on("error", () => {});
  connection.on("close", () => (got.isClosed = true));
  return { connection, got, send: text => connection.write(text), answers: () => got.text.split("\0").slice(0, -1).map(text => JSON.parse(text)) };
}
const call = (method, parameters = {}, more = {}) => `${JSON.stringify({ method: `com.rougeos.Dock.${method}`, parameters, ...more })}\0`;
const pathOf = path => Buffer.from(path).toString("base64");
const once = async (socket, text) => {
  const one = raw(socket);
  one.send(text);
  await until(() => one.got.isClosed, "the end of the connection");
  return one.answers();
};

test("the folders are told, and told again at each change", async t => {
  const name = Uint8Array.from([0x41, 0xff, 0x2f, 0x42]);
  const first = [{ word: "downloads" }, { path: "Projects/Été" }, { path: name }];
  const { service, list } = await served(t, { folders: first });
  const told = [];
  t.after(dockFolders.observe(folders => told.push(folders), () => told.push("no service"), () => told.push("unknown")));
  await until(() => told.length === 1, "the first list");
  assert.deepEqual(told[0], first);
  service.tell();
  list.now = [];
  service.tell();
  await until(() => told.length === 2, "the second list");
  assert.deepEqual(told[1], [], "the same list again is not told");

  const standard = { documents: "Papers", downloads: "Downloads", projects: undefined };
  assert.equal(isInDock([{ word: "downloads" }], standard, "Downloads"), true);
  assert.equal(isInDock([{ word: "downloads" }], undefined, "Downloads"), false);
  assert.equal(isInDock([{ path: name }], standard, Uint8Array.from(name)), true);
  assert.equal(isInDock([{ word: "projects" }, { word: "documents" }], standard, "Projects"), false);
});

test("a folder is kept and let go, one change at a time and each some time after the last", async t => {
  let isBusy = false;
  const { asked } = await served(t, {
    bounds: { apartMs: 120 },
    onKeep: async (_, isKept) => {
      assert.equal(isBusy, false, "two at once");
      isBusy = true;
      await sleep(20);
      isBusy = false;
      return isKept ? "kept" : "letGo";
    },
  });
  assert.deepEqual(await Promise.all([keepInDock("Projects", true), keepInDock("Projects/Rouge site", true), keepInDock("gone long ago", false)]), ["kept", "kept", "letGo"]);
  assert.deepEqual(asked.map(({ path, isKept }) => [path, isKept]), [["Projects", true], ["Projects/Rouge site", true], ["gone long ago", false]]);
  asked.slice(1).forEach(({ at }, i) => assert.ok(at - asked[i].at >= 120, `${at - asked[i].at} ms apart`));
});

test("whoever has the answer finds it so in the list, and each list is told once", async t => {
  const { socket, service } = await served(t, {
    folders: [{ word: "downloads" }],
    // As the desktop's store: it has the change as this ends, and nobody was told.
    onKeep: (path, isKept, list) => {
      list.now = isKept ? [...list.now, { path }] : [{ word: "downloads" }];
      return isKept ? "kept" : "letGo";
    },
  });
  const follower = raw(socket);
  follower.send(call("GetFolders", {}, { more: true }));
  await until(() => follower.answers().length === 1, "the first list");
  const lists = [[{ word: "downloads" }], [{ word: "downloads" }, { path: pathOf("Projects") }]];
  for (const isKept of [true, false]) {
    assert.equal(await keepInDock("Projects", isKept), isKept ? "kept" : "letGo");
    const [{ parameters }] = await once(socket, call("GetFolders"));
    assert.deepEqual(parameters.folders, lists[isKept ? 1 : 0]);
    // The desktop says it once more, as it draws.
    service.tell();
  }
  await sleep(100);
  assert.deepEqual(follower.answers().map(({ parameters }) => parameters.folders), [lists[0], lists[1], lists[0]]);
});

test("a change whose caller goes is dropped while it waits, and done once the dock has it", async t => {
  const { socket, asked } = await served(t, { bounds: { apartMs: 300 }, onKeep: () => sleep(200).then(() => "kept") });
  const [first, second] = [raw(socket), raw(socket)];
  first.send(call("KeepFolder", { path: pathOf("Projects"), isKept: true }));
  await until(() => asked.length === 1, "the first change");
  second.send(call("KeepFolder", { path: pathOf("Projects/Rouge site"), isKept: true }));
  await sleep(50);
  first.connection.destroy();
  second.connection.destroy();
  assert.equal(await keepInDock("Projects", true), "kept", "the next has its turn");
  assert.deepEqual(asked.map(({ path }) => path), ["Projects", "Projects"]);
});

test("a list with a path that is none is not read", async t => {
  const root = newFolder(), socket = join(root, "com.rougeos.Dock");
  process.env.XDG_RUNTIME_DIR = root;
  let path = "";
  const server = createServer(from => from.on("error", () => {}).on("data", () => from.write(`${JSON.stringify({ parameters: { folders: [{ path }] }, continues: true })}\0`)));
  await new Promise(resolve => server.listen(socket, resolve));
  t.after(() => {
    server.close();
    rmSync(root, { recursive: true, force: true });
  });
  const first = given => new Promise(resolve => {
    path = given;
    const stop = dockFolders.observe(folders => done(folders), () => done("no service"), () => done("unknown"));
    const done = what => {
      setImmediate(() => stop());
      resolve(what);
    };
  });
  assert.deepEqual(await first(pathOf("Projects")), [{ path: "Projects" }]);
  for (const given of ["", "===", pathOf("a\0b"), "not!base64", "YQ"]) {
    assert.equal(await first(given), "unknown", JSON.stringify(given));
  }
});

test("what is no folder of Home's own is refused, and never reaches the dock", async t => {
  const { socket, home, asked } = await served(t);
  assert.equal(await keepInDock("Projects/none", true), "notThere");
  assert.equal(await keepInDock("notes.txt", true), "notThere", "a file");
  assert.equal(await keepInDock("notes.txt/x", true), "notThere", "under a file");
  assert.equal(await keepInDock("link", true), "notThere", "a link");
  assert.equal(await keepInDock("link/Rouge site", true), "notThere", "through a link");
  for (const path of ["", "/", "/etc", "Projects/", "Projects//Rouge site", "..", "../files/Projects", "Projects/../Projects", ".", "Projects\0"]) {
    assert.equal(await keepInDock(path, true), "notAllowed", JSON.stringify(path));
    assert.equal(await keepInDock(path, false), "notAllowed", JSON.stringify(path));
  }
  assert.equal(await keepInDock("a".repeat(2901), true), "notAllowed", "one byte too long for the dock");
  assert.equal(await keepInDock("a".repeat(5000), true), "notAllowed", "too long for a call");
  assert.equal(await keepInDock(Array(64).fill("a").join("/"), true), "notThere", "as deep as a folder may be");
  assert.equal(await keepInDock(Array(65).fill("a").join("/"), true), "notAllowed", "deeper");
  mkdirSync(join(home, "shut", "in"), { recursive: true });
  chmodSync(join(home, "shut"), 0);
  const shut = await keepInDock("shut/in", true);
  chmodSync(join(home, "shut"), 0o700);
  if (process.getuid() !== 0) assert.equal(shut, "notAllowed", "in a folder that may not be read");

  const refused = async (method, parameters) => (await once(socket, call(method, parameters)))[0].error;
  assert.equal(await refused("KeepFolder", { path: "Projects!", isKept: true }), "org.varlink.service.InvalidParameter", "not base64");
  assert.equal(await refused("KeepFolder", { path: ["Projects"], isKept: true }), "org.varlink.service.InvalidParameter");
  assert.equal(await refused("KeepFolder", { path: pathOf("Projects") }), "org.varlink.service.InvalidParameter");
  assert.equal(await refused("KeepFolder", { path: pathOf("Projects"), isKept: 1 }), "org.varlink.service.InvalidParameter");
  assert.equal(await refused("Quit", {}), "org.varlink.service.MethodNotFound");
  assert.deepEqual(asked, []);
});

test("what is refused by a look takes its time too", async t => {
  await served(t, { bounds: { apartMs: 200 } });
  const began = performance.now();
  for (let i = 0; i < 4; i++) assert.equal(await keepInDock("Projects/none", true), "notThere");
  assert.ok(performance.now() - began >= 600, `four in ${performance.now() - began} ms`);
});

test("what is mounted inside Home is refused without a look at it", { skip: process.platform !== "linux" && "a Linux list" }, async t => {
  const asked = [];
  const root = newFolder();
  const socket = join(root, "com.rougeos.Dock");
  // (Every Linux has something mounted there, and a plain folder beside it.)
  const service = serveFolders({ ...NO_SETTINGS, socket, home: "/dev", folders: () => [], onKeep: path => (asked.push(Buffer.from(path).toString()), "kept"), onEnded: assert.fail });
  t.after(() => {
    service.end();
    rmSync(root, { recursive: true, force: true });
  });
  process.env.XDG_RUNTIME_DIR = root;
  await until(() => isThere(socket), "the socket");
  assert.equal(await keepInDock("shm", true), "notAllowed");
  assert.equal(await keepInDock("shm/none", true), "notAllowed", "under it");
  const plain = readdirSync("/dev", { withFileTypes: true }).find(entry => entry.isDirectory() && !["shm", "pts", "mqueue", "hugepages"].includes(entry.name));
  if (plain) assert.equal(await keepInDock(plain.name, true), "kept");
  assert.deepEqual(asked, plain ? [plain.name] : []);
});

test("a change that fails says so, and the next is taken", async t => {
  const said = t.mock.method(console, "error", () => {});
  let turn = 0;
  await served(t, {
    bounds: { apartMs: 0 },
    onKeep: () => {
      if (++turn === 1) throw new Error("the row path:Projects is not written");
      return "full";
    },
  });
  assert.equal(await keepInDock("Projects", true), "unknown");
  assert.equal(await keepInDock("Projects", true), "full");
  assert.equal(said.mock.callCount(), 1);
  assert.doesNotMatch(said.mock.calls[0].arguments.map(String).join(" "), /Projects/, "no path is in the log");
});

test("where the dock has no list the service is over, and nobody waits", async t => {
  let isBroken = false;
  const { ended, list } = await served(t, {
    onKeep: () => {
      isBroken = true;
      return "kept";
    },
  });
  Object.defineProperty(list, "now", { get: () => {
    if (isBroken) throw new TypeError("path:Projects");
    return [];
  } });
  assert.equal(await Promise.race([keepInDock("Projects", true), sleep(3000).then(() => "nothing")]), "unknown");
  assert.deepEqual(ended, ["it has no list (TypeError)"]);
});

test("a call that is too long is dropped while it is read, and one that is not whole in time", async t => {
  const { socket, asked } = await served(t, { bounds: { wholeMs: 300 } });
  const long = raw(socket);
  long.send("x".repeat(4096));
  await sleep(100);
  assert.equal(long.got.isClosed, false, "as long as a call may be");
  long.send("x");
  const began = performance.now();
  await until(() => long.got.isClosed, "the end of the long one");
  assert.ok(performance.now() - began < 150, "it is not kept until its time is over");

  const silent = raw(socket), slow = raw(socket);
  const drip = setInterval(() => slow.connection.writable && slow.send(" "), 50);
  t.after(() => clearInterval(drip));
  await sleep(150);
  assert.deepEqual([silent.got.isClosed, slow.got.isClosed], [false, false]);
  await sleep(400);
  assert.deepEqual([silent.got.isClosed, slow.got.isClosed], [true, true], "a byte now and then buys no time");

  for (const text of ["\0", "{\0", "null\0", "[]\0", "7\0", "{\"method\":7}\0", "\xff\0"]) {
    assert.deepEqual(await once(socket, Buffer.from(text, "latin1")), [], JSON.stringify(text));
  }
  assert.deepEqual(await once(socket, call("GetFolders") + call("GetFolders")), [], "two calls on one connection");
  assert.equal(await keepInDock("Projects", true), "kept", "it goes on");
  assert.equal(asked.length, 1);
});

test("so many connections at once, and one that is over gives its place back", async t => {
  const { socket } = await served(t, { bounds: { connections: 4, wholeMs: 400 } });
  const followers = [0, 1, 2, 3].map(() => raw(socket));
  followers.forEach(({ send }) => send(call("GetFolders", {}, { more: true })));
  await until(() => followers.every(({ answers }) => answers().length === 1), "their first lists");
  const fifth = raw(socket);
  fifth.send(call("GetFolders", {}, { more: true }));
  await until(() => fifth.got.isClosed, "the fifth's end");
  assert.deepEqual(fifth.answers(), [], "it is not answered");
  assert.equal(followers.some(({ got }) => got.isClosed), false, "those that follow stay, though they say nothing");
  followers[0].connection.destroy();
  await sleep(50);
  assert.equal(await keepInDock("Projects", true), "kept");

  // One that has its answer and keeps its own end open.
  const lazy = createConnection({ path: socket, allowHalfOpen: true });
  lazy.on("error", () => {});
  lazy.pause();
  lazy.write(call("GetFolders"));
  await sleep(600);
  assert.equal(await keepInDock("Projects", true), "kept", "its place is free");
  lazy.destroy();
});

test("the socket is the person's alone, takes the place of an old one, and answers nobody after the dock", async t => {
  const left = async socket => {
    // As a program leaves it that was ended: nobody listens there any more.
    const old = createServer();
    await new Promise(resolve => old.listen(`${socket}.old`, resolve));
    const { renameSync } = await import("node:fs");
    renameSync(`${socket}.old`, socket);
    old.close();
    await sleep(20);
    assert.ok(isThere(socket), "one was left there");
  };
  const { socket, service, root } = await served(t, { prepare: left });
  await until(async () => (await keepInDock("Projects", true)) === "kept", "the new one's answer");
  assert.equal(lstatSync(socket).mode & 0o777, 0o600);
  const ended = [];
  const second = serveFolders({ ...NO_SETTINGS, socket, home: root, folders: () => [], onKeep: () => "full", onEnded: why => ended.push(why) });
  await until(() => readdirSync(root).length === 2 && isThere(socket), "the second in its place");
  await sleep(100);
  service.end();
  await sleep(200);
  assert.equal(await keepInDock("files", true), "full", "the second is there as the first ends");
  second.end();
  await until(async () => (await keepInDock("files", true)) === "noDock", "the end of the second");
  // None is taken away: another may put its own there in that moment.
  assert.deepEqual([isThere(socket), readdirSync(root).length], [true, 2]);
  assert.deepEqual(ended, []);
});

test("several that start at once are not in each other's way", async t => {
  const { socket, root } = await served(t), ended = [];
  const more = Array.from({ length: 6 }, () => serveFolders({ ...NO_SETTINGS, socket, home: root, folders: () => [], onKeep: () => "full", onEnded: why => ended.push(why) }));
  await until(async () => (await keepInDock("files", true)) === "full", "one of them");
  await sleep(300);
  assert.deepEqual(ended, []);
  assert.equal(await keepInDock("files", true), "full");
  more.forEach(service => service.end());
  await until(() => readdirSync(root).length === 2, "their other names to be gone");
});

test("one that ends as it starts leaves no name but the socket's", async t => {
  const root = newFolder(), socket = join(root, "com.rougeos.Dock"), made = threadsMade(t);
  t.after(() => rmSync(root, { recursive: true, force: true }));
  for (let i = 0; i < 5; i++) {
    const service = serveFolders({ ...NO_SETTINGS, socket, home: root, folders: () => [], onKeep: assert.fail, onEnded: assert.fail });
    const isOver = new Promise(resolve => made[i].on("exit", resolve));
    service.end();
    await isOver;
    assert.deepEqual(readdirSync(root).filter(name => name !== "com.rougeos.Dock"), []);
  }
});

test("where no socket can be made it says why", async t => {
  const said = [];
  const root = newFolder();
  t.after(() => rmSync(root, { recursive: true, force: true }));
  serveFolders({ ...NO_SETTINGS, socket: join(root, "none", "com.rougeos.Dock"), home: root, folders: () => [], onKeep: assert.fail, onEnded: why => said.push(why) });
  await until(() => said.length > 0, "why");
  await sleep(50);
  assert.equal(said.length, 1);
  assert.match(said[0], /^E[A-Z]+$/);
});

test("a thread that ends by itself is told, once", async t => {
  const made = threadsMade(t);
  const { ended } = await served(t);
  await made[0].terminate();
  await until(() => ended.length > 0, "why");
  await sleep(50);
  assert.equal(ended.length, 1);
});

test("a connection that is over leaves nothing behind", async t => {
  // With this much time for an answer to be taken, whatever waits for its end is still there at the last call.
  const { socket, ended } = await served(t, { bounds: { wholeMs: 60_000 } });
  for (let i = 0; i < 3000; i++) {
    await Promise.all(Array.from({ length: 12 }, () => new Promise(resolve => {
      const connection = createConnection(socket, () => connection.write(call("GetFolders")));
      connection.on("error", () => {}).on("data", () => {}).on("close", resolve);
    })));
  }
  assert.deepEqual(ended, []);
});

test("a flood does not hold the dock's own thread", async t => {
  const { socket, asked } = await served(t);
  const { Worker } = await import("node:worker_threads");
  // From threads of their own, so that what they cost is not measured here.
  const flood = kind => new Worker(`
    const { createConnection } = require("node:net"), { workerData: { socket, text, count } } = require("node:worker_threads");
    let sent = 0;
    const one = () => { const c = createConnection(socket); c.on("error", () => {}); c.on("connect", () => { sent++; c.write(text); }); c.on("close", () => setImmediate(one)); };
    for (let i = 0; i < count; i++) one();
    setInterval(() => require("node:worker_threads").parentPort.postMessage(sent), 100);`, { eval: true, workerData: { socket, ...kind } });
  const floods = [
    { text: call("KeepFolder", { path: pathOf("Projects"), isKept: true }), count: 6 },
    { text: "x".repeat(60_000), count: 6 },
    { text: "{\0", count: 6 },
  ].map(flood);
  const sent = floods.map(() => 0);
  floods.forEach((worker, i) => worker.on("message", n => (sent[i] = n)));
  t.after(() => Promise.all(floods.map(worker => worker.terminate())));
  await sleep(300);
  const delay = monitorEventLoopDelay({ resolution: 2 });
  delay.enable();
  const before = asked.length, since = performance.eventLoopUtilization();
  await sleep(2000);
  delay.disable();
  const busy = performance.eventLoopUtilization(since).utilization;
  const changes = asked.length - before, p99 = delay.percentile(99) / 1e6;
  t.diagnostic(`${sent.join(", ")} connections, ${changes} changes in 2 s; this thread was busy ${(busy * 100).toFixed(1)} % of the time and waited ${p99.toFixed(1)} ms at p99, ${(delay.max / 1e6).toFixed(1)} at most`);
  assert.ok(sent[0] > 0 && sent[1] > 500 && sent[2] > 500, `each floods: ${sent}`);
  assert.ok(busy < 0.2, `busy ${busy}`);
  assert.ok(changes >= 1 && changes <= 9, `${changes} changes in 2 s`);
});

test("the settings are told as they are and at each change, and set by another program", async t => {
  const { service, chosen, set } = await served(t);
  const told = [];
  t.after(dockSettings.observe(value => told.push(value), () => told.push("no service"), () => told.push("unknown")));
  await until(() => told.length === 1, "the first");
  assert.deepEqual(told, [{ size: 48, isHiding: false, isFull: false }]);
  assert.equal(await setDockSize(56), "set");
  assert.equal(await setDockHiding(true), "set");
  await until(() => told.at(-1)?.isHiding === true, "both");
  assert.deepEqual(told.at(-1), { size: 56, isHiding: true, isFull: false });
  // What the dock itself changes: it draws the icons smaller than chosen.
  chosen.now = { ...chosen.now, isFull: true };
  service.tell();
  await until(() => told.at(-1).isFull, "that it is full");
  assert.deepEqual(set.map(({ at, ...change }) => change), [{ size: 56 }, { isHiding: true }]);
});

test("the steps of a slider go one at a time, apart, and the last one is what stays", async t => {
  const { set, chosen } = await served(t);
  const answers = [];
  for (let size = 32; size <= 72; size++) {
    answers.push(setDockSize(size));
    await sleep(2);
  }
  assert.deepEqual([...new Set(await Promise.all(answers))], ["set"]);
  assert.equal(chosen.now.size, 72);
  assert.ok(set.length > 1 && set.length < 41, `${set.length} writes`);
  set.slice(1).forEach((change, i) => assert.ok(change.at - set[i].at >= 25, `${change.at - set[i].at} ms apart`));
});

test("a size outside the range or no whole number is refused; ours is held to the range before it is sent", async t => {
  const { socket, set, chosen } = await served(t);
  for (const parameters of [{ size: 31 }, { size: 73 }, { size: 48.5 }, { size: "48" }, { size: null }, { isHiding: "yes" }]) {
    const [answer] = await once(socket, call("SetSettings", parameters));
    assert.equal(answer.error, "org.varlink.service.InvalidParameter", JSON.stringify(parameters));
  }
  assert.deepEqual(set, []);
  assert.equal(await setDockSize(500), "set");
  assert.equal(chosen.now.size, 72);
  assert.equal(await setDockSize(1.2), "set");
  assert.equal(chosen.now.size, 32);
});

test("with no dock there is nothing to set", async () => {
  process.env.XDG_RUNTIME_DIR = newFolder();
  assert.equal(await setDockSize(40), "noDock");
});

/** A module that stands in for the native one: a connection is Files's while the file `allowed` is there. What it
 *  was asked is a line each in `asked`. */
function standInPeer(t) {
  const folder = newFolder(), module = join(folder, "peer.cjs"), allowed = join(folder, "allowed"), asked = join(folder, "asked");
  writeFileSync(module, `const fs = require("node:fs");
module.exports = { isSocketPeer: (fd, app) => (fs.appendFileSync(${JSON.stringify(resolve(asked))}, fd + " " + app + "\\n"), fs.existsSync(${JSON.stringify(resolve(allowed))})) };
`);
  t.after(() => rmSync(folder, { recursive: true, force: true }));
  const allow = is => (is ? writeFileSync(allowed, "") : rmSync(allowed, { force: true }));
  allow(true);
  return { module: resolve(module), allow, asked: () => readFileSync(asked, "utf8").trim().split("\n") };
}

const REPORT = call("ReportTrash", {}, { upgrade: true });
const said = report => `${typeof report === "string" ? report : JSON.stringify(report)}\0`;

/** A connection that has been taken to say how the Trash is. */
async function reporter(socket) {
  const one = raw(socket);
  one.send(REPORT);
  await until(() => one.answers().length === 1, "the answer");
  assert.deepEqual(one.answers(), [{ parameters: {} }]);
  return one;
}

async function trashServed(t, bounds = {}) {
  const peer = standInPeer(t), heard = [];
  const served_ = await served(t, { peer: peer.module, onTrash: report => heard.push(report), bounds: { reportApartMs: 5, ...bounds } });
  return { ...served_, peer, heard };
}

test("what Files says of the Trash is heard, and that it says nothing more", async t => {
  const { socket, peer, heard } = await trashServed(t);
  const files = await reporter(socket);
  assert.match(peer.asked()[0], /^\d+ com\.rougeos\.Files$/);
  const each = [
    [{ state: "full", count: 3 }, { state: "full", count: 3 }],
    [{ state: "full", count: 1000, names: ["x"] }, { state: "full", count: 1000 }],
    [{ state: "empty" }, { state: "empty" }],
    [{ state: "unavailable" }, { state: "unavailable" }],
    [{ state: "emptied" }, { state: "unknown" }],
  ];
  for (const [sent, as] of each) {
    const before = heard.length;
    files.send(said(sent));
    await until(() => heard.length > before, JSON.stringify(sent));
    assert.deepEqual(heard.at(-1), as);
  }
  files.connection.destroy();
  await until(() => heard.at(-1) === undefined, "that it is gone");
  assert.equal(heard.length, each.length + 1);
});

test("a report sent with the call, before the answer, ends the connection and is not heard", async t => {
  const { socket, heard } = await trashServed(t);
  const early = raw(socket);
  early.send(REPORT + said({ state: "full", count: 3 }));
  await until(() => early.got.isClosed, "the end of the connection");
  await sleep(50);
  assert.deepEqual([early.got.text, heard], ["", []]);
});

test("Files's connection is kept however long it says nothing; one that has asked nothing is not", async t => {
  const { socket, heard } = await trashServed(t, { wholeMs: 100 });
  const silent = raw(socket), files = await reporter(socket);
  await until(() => silent.got.isClosed, "the end of one that asks nothing");
  await sleep(400);
  assert.equal(files.got.isClosed, false);
  files.send(said({ state: "empty" }));
  await until(() => heard.length === 1, "what it says then");
});

test("who is not Files is closed with no answer, and nothing it says is heard", async t => {
  const { socket, peer, heard } = await trashServed(t);
  peer.allow(false);
  const other = raw(socket);
  other.send(REPORT);
  other.send(said({ state: "full", count: 3 }));
  await until(() => other.got.isClosed, "the end of the connection");
  await sleep(100);
  assert.deepEqual([other.got.text, heard], ["", []]);
});

test("a message that is none, or too long, ends the connection and is not heard", async t => {
  const { socket, heard } = await trashServed(t);
  const none = ["", "x", "null", "[]", "{}", '{"state":1}', '{"state":"full"}', '{"state":"full","count":0}', '{"state":"full","count":1001}', '{"state":"full","count":1.5}', '{"state":"full","count":"3"}',
    JSON.stringify({ state: "empty", more: "x".repeat(240) })];
  for (const message of none) {
    const files = await reporter(socket);
    files.send(said(message));
    await until(() => files.got.isClosed, `the end after ${message}`);
  }
  // One with no end to it.
  const files = await reporter(socket);
  files.send("x".repeat(300));
  await until(() => files.got.isClosed, "the end of one with no zero byte");
  await sleep(50);
  assert.deepEqual(heard, []);
});

test("a flood ends the connection, and before that the dock hears the last at a pace", async t => {
  const { socket, heard } = await trashServed(t, { reportApartMs: 150 });
  const files = await reporter(socket);
  const began = performance.now();
  for (let count = 1; count <= 20; count++) {
    files.send(said({ state: "full", count }));
  }
  await until(() => heard.at(-1)?.count === 20, "the last of them");
  assert.ok(heard.length <= 1 + Math.ceil((performance.now() - began) / 150), `${heard.length} heard`);
  assert.equal(files.got.isClosed, false, "twenty in a second are taken");
  files.send(said({ state: "empty" }));
  await until(() => files.got.isClosed, "the end at one more");
  await until(() => heard.at(-1) === undefined, "that it is gone");
});

test("a newer one of Files's takes the older's place", async t => {
  const { socket, heard } = await trashServed(t);
  const older = await reporter(socket);
  older.send(said({ state: "empty" }));
  await until(() => heard.length === 1, "the first");
  const newer = await reporter(socket);
  await until(() => older.got.isClosed, "the end of the older");
  newer.send(said({ state: "full", count: 1 }));
  await until(() => heard.length === 2, "the second");
  await sleep(50);
  assert.deepEqual(heard, [{ state: "empty" }, { state: "full", count: 1 }]);
});

test("Files has its place when every other is taken, and no one else has", async t => {
  const { socket, peer, heard } = await trashServed(t);
  const files = await reporter(socket);
  peer.allow(false);
  // Sixteen that keep their places: Files's connection is not one of them.
  const others = Array.from({ length: BOUNDS.connections }, () => raw(socket));
  others.forEach(one => one.send(call("GetFolders", {}, { more: true })));
  await until(() => others.every(one => one.answers().length === 1), "sixteen followers");
  const more = raw(socket);
  await until(() => more.got.isClosed, "no place for one more");
  peer.allow(true);
  const again = await reporter(socket);
  await until(() => files.got.isClosed, "the end of the older");
  again.send(said({ state: "empty" }));
  await until(() => heard.length > 0, "what it says");
  others.forEach(one => one.connection.destroy());
});
