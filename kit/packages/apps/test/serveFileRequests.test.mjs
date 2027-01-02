// Other apps' dialogs, on a session bus of the test's own: this process is Files, its name claimed and served by
// the native module, and standIn.py is the desktop's portal service. Linux, with the native module built with the
// checks' hooks. Without one the checks are skipped with the reason; where CI is set they fail instead.
//
// What an app that quits answers needs one that runs in a session (packages/components/test/launches.py), and a
// disk that never answers needs a stand-in (crates/core/src/file_requests/choice.rs).
import { after, afterEach, before, test } from "node:test";
import assert from "node:assert/strict";
import { execFileSync, spawn } from "node:child_process";
import { closeSync, existsSync, mkdirSync, mkdtempSync, openSync, renameSync, rmSync, statSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { createInterface } from "node:readline";
import { fileURLToPath } from "node:url";
import { setFlagsFromString } from "node:v8";
import { runInNewContext } from "node:vm";
import { holdEntries } from "@rouge-kit/fs";
import { loadHost } from "@rouge-kit/react/platform";
import { serveFileRequests } from "../src/index.ts";
import { picked } from "./picked.mjs";

// In memory where there is such a place: that proves which file is which.
const root = mkdtempSync(join(existsSync("/dev/shm") ? "/dev/shm" : tmpdir(), "kit-dialogs-test-"));
const at = (...parts) => join(root, ...parts);
/** On the temporary folder's disk: a container's proves of no file which one it is. */
const elsewhere = mkdtempSync(join(tmpdir(), "kit-dialogs-test-"));
const ERROR = "com.rougeos.FileDialogs1.Error.";
const DENIED = "org.freedesktop.DBus.Error.AccessDenied";
const EVERYTHING = ["openFiles", "openSeveralFiles", "openFolders", "openSeveralFolders", "save", "saveSeveral", "filters", "access"];
/** What the person sees as Home: folders are given from it. */
const HOME = at("home/files");

mkdirSync(HOME, { recursive: true });
mkdirSync(at("installed/applications"), { recursive: true });
writeFileSync(at("installed/applications/org.example.Editor.desktop"), "[Desktop Entry]\nType=Application\nName=Example Editor\nExec=/bin/true\n");
Object.assign(process.env, { HOME: at("home"), XDG_DATA_HOME: at("data"), XDG_CONFIG_HOME: at("config"), XDG_DATA_DIRS: at("installed"), KIT_TEST_IMAGE_SHARE: at("image") });

function missing() {
  if (process.platform !== "linux") return "the dialogs of other apps are asked for on Linux's session bus";
  try {
    return loadHost().serveFileRequests ? undefined : "the native module is older than the operation";
  } catch (error) {
    return `no native module: ${error.message}`;
  }
}
const reason = missing();
const skip = process.env.CI && process.platform === "linux" ? false : (reason ?? false);
const options = { skip, timeout: 30_000 };

let bus;
let service;
let heard;
let last = 0;
const answers = new Map();
/** The next line of the stand-in that is about its name. */
let owned = () => {};

const owns = (is) => {
  const done = new Promise((resolve) => (owned = resolve));
  service.stdin.write(`${JSON.stringify({ owns: is })}\n`);
  return done;
};
/** The service calls Files. */
const ask = (member, args) => {
  const n = ++last;
  const answer = new Promise((resolve) => answers.set(n, resolve));
  service.stdin.write(`${JSON.stringify({ n, member, args })}\n`);
  return answer;
};
const choose = (id, kind = "open", with_ = "") => ask("Choose", `('${id}', '${kind}', @a{sv} {${with_}})`);
/** Text as the bus has bytes in GVariant's words, with the zero byte that ends it. */
const bytes = (text) => `<b'${text}'>`;

before(async () => {
  if (skip) return;
  const [address, pid] = execFileSync("dbus-daemon", ["--session", "--fork", "--print-address=1", "--print-pid=1", `--address=unix:path=${at("bus")}`], { encoding: "utf8" }).trim().split("\n");
  process.env.DBUS_SESSION_BUS_ADDRESS = address;
  bus = Number(pid);
  service = spawn("python3", [fileURLToPath(new URL("standIn.py", import.meta.url)), "service"], { stdio: ["pipe", "pipe", "inherit"] });
  heard = createInterface({ input: service.stdout });
  await new Promise((resolve) => heard.once("line", resolve));
  heard.on("line", (line) => {
    const said = JSON.parse(line);
    if ("owns" in said) return owned();
    answers.get(said.n)(said);
    answers.delete(said.n);
  });
  assert.equal(loadHost().claimInstance("com.rougeos.Files", [], true, true, false), "first");
});
after(() => {
  service?.kill("SIGKILL");
  if (bus) process.kill(bus, "SIGKILL");
  for (const path of [root, elsewhere]) rmSync(path, { recursive: true, force: true });
});

let stop;
/** Serves with `answer` as the app's dialog, and gives the requests as they come. */
const serve = (answer, { serves = EVERYTHING, active = () => [] } = {}) => {
  const waiting = [];
  const come = [];
  stop = serveFileRequests({
    serves,
    active,
    choose: (request, turn) => {
      (waiting.shift() ?? ((one) => come.push(one)))({ request, turn });
      return answer(request, turn);
    },
  });
  return { next: () => (come.length ? Promise.resolve(come.shift()) : new Promise((resolve) => waiting.push(resolve))), come };
};
afterEach(async () => {
  stop?.();
  stop = undefined;
  // What a test left goes with the service, and the next has it again.
  if (!skip) await owns(false);
});
const never = () => new Promise(() => {});
const ended = (signal) => signal.aborted || new Promise((resolve) => signal.addEventListener("abort", () => resolve(true)));
const canceled = async () => ({ kind: "canceled" });
/** This thread does nothing. The bus and the looks at a disk have their own. */
const standStill = (ms) => Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, ms);

let folders = 0;
/** A folder of a test's own, with these files. */
const folder = (...names) => folderIn(root, ...names);
const folderIn = (place, ...names) => {
  const path = join(place, `files-${++folders}`);
  mkdirSync(path);
  for (const name of names) writeFileSync(join(path, name), name);
  return path;
};
/** Another file takes the name. */
const replace = (path, name) => {
  writeFileSync(join(path, ".new"), "another");
  renameSync(join(path, ".new"), join(path, name));
};
/** The answer's table, and what its one folder and its items are. */
const chosen = ({ error, body, files }) => {
  assert.equal(error, undefined);
  assert.equal(body[0], "chosen");
  const { folders: handles, items, ...rest } = Object.fromEntries(body[1]);
  assert.deepEqual(handles, [0]);
  assert.equal(files.length, 1);
  return { folder: files[0], items: items.map(([of, name, there, device, inode]) => ({ of, name: Buffer.from(name).toString("latin1"), there, device, inode })), ...rest };
};

test("only the desktop's portal service may ask", options, async () => {
  const { come } = serve(canceled);
  const all = () => Promise.all([choose("a"), ask("Close", "('other',)"), ask("Alive", "()")]);
  assert.deepEqual((await all()).map(({ error }) => error), [DENIED, DENIED, DENIED]);
  await owns(true);
  assert.deepEqual((await all()).map(({ error, body }) => error ?? body), [["canceled", []], [], [[]]]);
  await owns(false);
  assert.equal((await choose("b")).error, DENIED);
  assert.equal(come.length, 1);
});

test("a request waits for the app's code, which has it as it was asked", options, async () => {
  await owns(true);
  const open = choose("1", "open", [
    "'app': <'org.example.Editor'>", "'parent': <'wayland:abc'>", "'modal': <false>", "'title': <'Attach'>", "'accept': <'Add'>",
    `'folder': ${bytes("/home/caf\\303\\251")}`, "'picks': <'files'>", "'several': <true>",
    "'filters': <[('Images', [(uint32 1, 'image/*'), (uint32 0, '*.png')]), ('All', [(uint32 0, '*')])]>", "'filter': <uint32 1>",
    "'access': <'save'>",
  ].join(", "));
  const save = choose("2", "save", `'app': <'org.example.Missing'>, 'name': <'a.txt'>, 'file': ${bytes("/a/\\377")}, 'filter': <uint32 0>`);
  const several = choose("3", "saveSeveral", "'names': <[b'one', b'\\377']>");
  const { come, next } = serve(canceled);
  const requests = Object.fromEntries([await next(), await next(), await next()].map(({ request }) => [request.id, request]));
  const [Images, All] = [{ name: "Images", kinds: ["image/*"], patterns: ["*.png"] }, { name: "All", kinds: [], patterns: ["*"] }];
  const none = { app: { id: undefined, name: undefined }, parent: undefined, isModal: true, title: undefined, acceptLabel: undefined, folder: undefined };
  assert.deepEqual(requests, {
    1: {
      id: "1", kind: "open", app: { id: "org.example.Editor", name: "Example Editor" }, parent: { handle: "wayland:abc" }, isModal: false,
      title: "Attach", acceptLabel: "Add", folder: "/home/café", picks: "files", allowsSeveral: true, filters: [Images, All], filter: 1,
      access: "save",
    },
    // No app has that id, the path is no text, and it has no filter to begin with.
    2: {
      ...none, id: "2", kind: "save", app: { id: "org.example.Missing", name: undefined }, name: "a.txt",
      file: Uint8Array.of(0x2f, 0x61, 0x2f, 0xff), filters: [], filter: undefined,
    },
    3: { ...none, id: "3", kind: "saveSeveral", names: ["one", Uint8Array.of(0xff)] },
  });
  assert.deepEqual((await Promise.all([open, save, several])).map(({ body }) => body), Array(3).fill(["canceled", []]));
  assert.equal(come.length, 0);
});

test("the person's choice is sent with its folder, open", options, async () => {
  await owns(true);
  const path = folder("a b", "c", "d");
  let ownSignal;
  serve(async (request, { pinChoice, releaseChoice, signal }) => {
    // As an app may tidy up: a choice that is being sent is not let go by it.
    signal.addEventListener("abort", releaseChoice);
    ownSignal = signal;
    const result = await pinChoice(await picked(path, ["c", "a b"]));
    assert.equal(result.kind, "pinned");
    return { kind: "chosen", choice: result.choice, filter: 1 };
  });
  const answer = chosen(await choose("1", "open", "'several': <true>, 'filters': <[('A', [(uint32 0, '*')]), ('B', [])]>"));
  assert.equal(ownSignal.aborted, false);
  const own = statSync(path);
  assert.deepEqual(answer.folder, { to: path, leadsOnly: true, device: own.dev, inode: own.ino });
  assert.equal(answer.filter, 1);
  assert.deepEqual(answer.items, ["c", "a b"].map((name) => {
    const { dev, ino } = statSync(join(path, name));
    return { of: 0, name, there: 1, device: dev, inode: ino };
  }));
});

test("a filter that is not one of the request's is left out, and the choice stands", options, async () => {
  await owns(true);
  const path = folder("a");
  const said = [];
  for (const filter of [0, 1, -1, 0.5, NaN, 2 ** 32, "0", null]) {
    stop?.();
    serve(async (request, { pinChoice }) => ({ kind: "chosen", choice: (await pinChoice(await picked(path, ["a"]))).choice, filter }));
    said.push(chosen(await choose(`${said.length}`, "open", "'filters': <[('A', [(uint32 0, '*')])]>")).filter);
  }
  assert.deepEqual(said, [0, ...Array(7).fill(undefined)]);
});

test("a file that took another's place is said, and never sent unseen", options, async () => {
  await owns(true);
  const path = folder("a", "b", "gone");
  const seen = [];
  serve(async (request, { pinChoice }) => {
    const before = await picked(path, ["a", "b", "gone"]);
    assert.ok(before.items.every(({ identity }) => identity.kind === "identified"));
    replace(path, "b");
    rmSync(join(path, "gone"));
    seen.push(await pinChoice(before), await pinChoice(await picked(path, ["a", "gone"])));
    // Looked at again, it is the person's to take.
    const { choice } = await pinChoice(await picked(path, ["a", "b"]));
    return { kind: "chosen", choice };
  });
  const { items, ...rest } = chosen(await choose("1", "open", "'several': <true>"));
  assert.deepEqual(seen, [{ kind: "changed", items: [1, 2] }, { kind: "changed", items: [1] }]);
  assert.deepEqual(items.map(({ name, inode }) => [name, inode]), ["a", "b"].map((name) => [name, statSync(join(path, name)).ino]));
  assert.ok(!("filter" in rest));
});

test("what the dialog holds must be what is chosen", options, async () => {
  await owns(true);
  const path = folder("a", "b");
  const seen = [];
  serve(async (request, { pinChoice }) => {
    const fd = openSync(path, "r");
    const hold = await holdEntries(fd, ["a", "b"]).finally(() => closeSync(fd));
    const [a, b] = hold.entries.map(({ item }) => item);
    const shown = await picked(path, ["a", "b"]);
    const held = (folderHeld, ...items) => ({ ...shown, folderHeld, items: shown.items.map((item, i) => ({ ...item, held: items[i] })) });
    const directory = hold.directory.item;
    // As they are, without one of them, each as the other, and a file as the folder.
    for (const one of [held(directory, a, b), held(directory, undefined, b), held(directory, b, a), held(a, a, b)]) {
      const { kind, items } = await pinChoice(one);
      seen.push(items ? [kind, items] : kind);
    }
    await hold.release();
    seen.push((await pinChoice(held(directory, a, b))).kind);
    return { kind: "chosen", choice: (await pinChoice(shown)).choice };
  });
  chosen(await choose("1", "open", "'several': <true>"));
  assert.deepEqual(seen, ["pinned", "pinned", ["changed", [0, 1]], "folderUnavailable", "folderUnavailable"]);
});

for (const [disk, place] of [["in memory", root], ["on the temporary folder's disk", elsewhere]]) {
  test(`a new name is saved while it is free, ${disk}`, options, async () => {
    await owns(true);
    const path = folderIn(place, "gone");
    const seen = [];
    serve(async (request, { pinChoice }) => {
      const [before, shown] = [await picked(path, ["new"]), await picked(path, ["gone"])];
      writeFileSync(join(path, "new"), "");
      rmSync(join(path, "gone"));
      // What was there and is gone is not a new one.
      seen.push(await pinChoice(before), await pinChoice(shown));
      rmSync(join(path, "new"));
      return { kind: "chosen", choice: (await pinChoice(before)).choice };
    });
    assert.deepEqual(chosen(await choose("1", "save")).items, [{ of: 0, name: "new", there: 0, device: 0, inode: 0 }]);
    assert.deepEqual(seen, Array(2).fill({ kind: "changed", items: [0] }));
  });
}

test("several names are saved, those that are there too", options, async () => {
  await owns(true);
  const path = folder("there");
  serve(async ({ names }, { pinChoice }) => ({ kind: "chosen", choice: (await pinChoice(await picked(path, names))).choice }));
  const { items } = chosen(await choose("1", "saveSeveral", "'names': <[b'\\377', b'there']>"));
  assert.deepEqual(items.map(({ name, there }) => [name, there]), [["\xff", 0], ["there", 1]]);
});

test("what no app can be given, and a folder that is another one, are said", options, async () => {
  await owns(true);
  const path = folderIn(HOME, "a", "b");
  symlinkSync("a", join(path, "link"));
  mkdirSync(join(path, "inner"));
  const seen = [];
  serve(async (request, { pinChoice }) => {
    if (request.picks === "folders") return { kind: "chosen", choice: (await pinChoice(await picked(path, ["inner", ""]))).choice };
    seen.push(await pinChoice(await picked(path, ["a", "link", "inner"])));
    const before = await picked(path, ["a"]);
    renameSync(path, `${path}-moved`);
    seen.push(await pinChoice(before));
    renameSync(folder("a"), path);
    seen.push(await pinChoice(before));
    return { kind: "canceled" };
  });
  const { items } = chosen(await choose("1", "open", "'picks': <'folders'>, 'several': <true>"));
  assert.deepEqual(items.map(({ name, inode }) => [name, inode]), [["inner", statSync(join(path, "inner")).ino], ["", statSync(path).ino]]);
  await choose("2", "open", "'several': <true>");
  assert.deepEqual(seen, [{ kind: "notAllowed", items: [1, 2] }, { kind: "folderUnavailable" }, { kind: "folderUnavailable" }]);
});

test("a folder that no app is given is said while the dialog is open", options, async () => {
  await owns(true);
  for (const path of [join(HOME, ".hidden"), join(HOME, "Photos"), at("home/config")]) mkdirSync(path, { recursive: true });
  const seen = [];
  serve(async (request, { pinChoice }) => {
    for (const [path, names] of [[HOME, [""]], [HOME, ["Photos", ".hidden"]], [at("home"), ["files", "config"]], ["/", ["usr"]]]) {
      seen.push(await pinChoice(await picked(path, names)));
    }
    // The person goes on to one that can be.
    return { kind: "chosen", choice: (await pinChoice(await picked(HOME, ["Photos"]))).choice };
  });
  const { items } = chosen(await choose("1", "open", "'picks': <'folders'>, 'several': <true>"));
  assert.deepEqual(seen, [[0], [1], [0, 1], [0]].map((items) => ({ kind: "notAllowed", items })));
  assert.deepEqual(items.map(({ name }) => name), ["Photos"]);
});

test("the app may do what the person left the choice at, and no more than the request's own where none is drawn", options, async () => {
  await owns(true);
  const path = folder("a");
  const before = EVERYTHING.filter((word) => word !== "access");
  const said = [];
  for (const [serves, begins, answer] of [
    [EVERYTHING, "save", { access: "save" }], [EVERYTHING, "save", { access: "read" }], [EVERYTHING, "read", { access: "save" }],
    // It draws the choice, and does not say what became of it.
    [EVERYTHING, "save", {}], [EVERYTHING, "save", { access: "all" }], [EVERYTHING, "save", { access: true }],
    // There was none.
    [EVERYTHING, undefined, { access: "save" }], [EVERYTHING, "all", { access: "save" }],
    [before, "save", {}], [before, "read", {}], [before, "read", { access: "save" }], [before, undefined, {}],
  ]) {
    stop?.();
    let given;
    serve(async (request, { pinChoice }) => {
      given = request.access;
      return { kind: "chosen", choice: (await pinChoice(await picked(path, ["a"]))).choice, ...answer };
    }, { serves });
    const { access } = chosen(await choose(`${said.length}`, "open", begins && `'access': <'${begins}'>`));
    said.push([given, access]);
  }
  assert.deepEqual(said, [
    ["save", "save"], ["save", "read"], ["read", "save"],
    ["save", "read"], ["save", "read"], ["save", "read"],
    [undefined, undefined], [undefined, undefined],
    [undefined, "save"], [undefined, "read"], [undefined, "read"], [undefined, undefined],
  ]);
});

test("a key that is not known here is passed over", options, async () => {
  await owns(true);
  const { next } = serve(canceled);
  assert.deepEqual((await choose("1", "open", "'choices': <'a'>, 'name': <'b'>, 'title': <'Attach'>")).body, ["canceled", []]);
  const { request } = await next();
  assert.deepEqual([request.title, "choices" in request, "name" in request], ["Attach", false, false]);
});

test("a choice stands until another is begun, and goes with no other request", options, async () => {
  await owns(true);
  const path = folder("a", "b");
  const open = async (id, answer) => {
    stop?.();
    serve(async (request, turn) => ({ kind: "chosen", choice: await answer(turn) }));
    return choose(id);
  };
  let first;
  const one = await open("1", async ({ pinChoice }) => {
    const [a, b] = [await picked(path, ["a"]), await picked(path, ["b"])];
    const [overtaken, held] = await Promise.all([pinChoice(a), pinChoice(b)]);
    assert.deepEqual(overtaken, { kind: "superseded" });
    return (first = held.choice);
  });
  assert.deepEqual(chosen(one).items.map(({ name }) => name), ["b"]);
  const pinned = async ({ pinChoice }) => (await pinChoice(await picked(path, ["a"]))).choice;
  assert.equal((await open("2", async (turn) => (await pinned(turn), first))).error, `${ERROR}Failed`);
  assert.equal((await open("3", async (turn) => {
    const choice = await pinned(turn);
    turn.releaseChoice();
    return choice;
  })).error, `${ERROR}Failed`);
  // Let go as it is looked at, and as its result is on its way here.
  for (const [id, meanwhile] of [["4", 0], ["5", 1000]]) {
    let released;
    assert.equal((await open(id, async ({ pinChoice, releaseChoice }) => {
      const looking = pinChoice(await picked(path, ["a"]));
      standStill(meanwhile);
      releaseChoice();
      return (released = await looking).choice;
    })).error, `${ERROR}Failed`);
    assert.deepEqual(released, { kind: "superseded" });
  }
});

test("a request that ended before the app's code came to it never reaches it", options, async () => {
  await owns(true);
  const { come } = serve(canceled);
  const said = [choose("1"), ask("Close", "('1',)"), choose("2")];
  standStill(1000);
  const [closed, , last] = await Promise.all(said);
  assert.deepEqual([closed.error, last.body], [`${ERROR}Failed`, ["canceled", []]]);
  assert.deepEqual(come.map(({ request }) => request.id), ["2"]);
});

test("a request that is refused gives its app's name to no other", options, async () => {
  await owns(true);
  const asked = choose("1");
  assert.equal((await choose("1", "open", "'app': <'org.example.Editor'>")).error, `${ERROR}Failed`);
  // Long enough for a name to be found.
  await new Promise((resolve) => setTimeout(resolve, 300));
  const { next } = serve(canceled);
  assert.equal((await next()).request.app.name, undefined);
  assert.deepEqual((await asked).body, ["canceled", []]);
});

test("a dialog that answers late has no say in the next request with its id", options, async () => {
  await owns(true);
  const path = folder("a");
  const settle = [];
  const { next } = serve(() => new Promise((resolve) => settle.push(resolve)));
  const first = choose("1");
  const { turn: late } = await next();
  await ask("Close", "('1',)");
  await first;
  await ended(late.signal);
  const second = choose("1");
  const { turn } = await next();
  const { choice } = await turn.pinChoice(await picked(path, ["a"]));
  assert.deepEqual(await late.pinChoice(await picked(path, ["a"])), { kind: "superseded" });
  late.releaseChoice();
  settle[0]({ kind: "canceled" });
  await new Promise(setImmediate);
  settle[1]({ kind: "chosen", choice });
  assert.deepEqual(chosen(await second).items.map(({ name }) => name), ["a"]);
});

test("nothing is kept of a closed dialog that never answers", options, async () => {
  await owns(true);
  const { next } = serve(never);
  const closed = async () => {
    const answer = choose("1");
    const { turn } = await next();
    await ask("Close", "('1',)");
    await answer;
    await ended(turn.signal);
    return new WeakRef(turn.signal);
  };
  const signal = await closed();
  setFlagsFromString("--expose-gc");
  const collect = runInNewContext("gc");
  for (let left = 50; left > 0 && signal.deref(); left--) {
    await new Promise(setImmediate);
    collect();
  }
  assert.equal(signal.deref(), undefined);
});

test("a close, and a service that goes, end a request at once", options, async () => {
  await owns(true);
  const path = folder("a");
  const { next } = serve(never);
  const closed = choose("1");
  const { turn } = await next();
  assert.equal(turn.signal.aborted, false);
  await ask("Close", "('1',)");
  assert.equal((await closed).error, `${ERROR}Failed`);
  assert.equal(await ended(turn.signal), true);
  assert.deepEqual(await turn.pinChoice(await picked(path, ["a"])), { kind: "superseded" });
  turn.releaseChoice();
  const left = choose("2");
  const { turn: other } = await next();
  await owns(false);
  assert.equal((await left).error, `${ERROR}Failed`);
  assert.equal(await ended(other.signal), true);
});

test("a dialog that fails, or that picks too many, sends nothing", options, async () => {
  await owns(true);
  const path = folder("a", "b");
  const results = [];
  serve(async ({ id }, { pinChoice }) => {
    if (id === "1") throw new Error("as the test asks");
    if (id === "2") return undefined;
    if (id === "5") return { kind: "chosen" };
    for (const names of [[], ["a", "b"]]) results.push(await pinChoice(await picked(path, names)).catch((error) => error.name));
    results.push(await pinChoice({ ...(await picked(path, ["a"])), items: [{ name: "a/b", identity: { kind: "invalidName" } }] }).catch((error) => error.name));
    return { kind: "canceled" };
  });
  assert.deepEqual((await Promise.all(["1", "2", "5"].map((id) => choose(id)))).map(({ error }) => error), Array(3).fill(`${ERROR}Failed`));
  assert.deepEqual((await choose("3")).body, ["canceled", []]);
  assert.deepEqual((await choose("4", "saveSeveral", "'names': <[b'a', b'b', b'c']>")).body, ["canceled", []]);
  assert.deepEqual(results, ["RangeError", "RangeError", "TypeError", ...Array(3).fill("RangeError")]);
});

test("what the app does not show, or is not a request, never reaches its code", options, async () => {
  await owns(true);
  const { come } = serve(canceled, { serves: ["openFiles", "save"] });
  const errors = await Promise.all([
    choose("1", "open", "'picks': <'folders'>"),
    choose("2", "open", "'filters': <[('A', [(uint32 0, '*')])]>"),
    choose("3", "saveSeveral", "'names': <[b'a']>"),
    choose("4", "print"),
    choose("5", "open", "'picks': <'devices'>"),
    choose("6", "open", "'several': <'yes'>"),
    choose("7", "open", `'title': <'${"a".repeat(512 * 1024)}'>`),
    ask("Choose", "('8', 'open')"),
  ]);
  const short = (name) => name?.split(".").at(-1);
  assert.deepEqual(errors.map(({ error }) => short(error)), [...Array(5).fill("NotSupported"), "Failed", "Failed", "InvalidArgs"]);
  assert.equal(come.length, 0);
  // Several files are more than this app takes: it is asked for one.
  stop();
  const { next } = serve(canceled, { serves: ["openFiles"] });
  await choose("9", "open", "'several': <true>");
  assert.equal((await next()).request.allowsSeveral, false);
});

test("the app says which requests it has, also when its code cannot", options, async () => {
  await owns(true);
  const path = folder("a");
  let active;
  const { next } = serve(never, { active: () => active() });
  const said = async () => (await ask("Alive", "()")).body[0];
  const say = (...are) => (active = () => are.map((isWaitingForPerson, at) => ({ id: `${at + 1}`, isWaitingForPerson })));
  void choose("1");
  void choose("2");
  await next();
  const { request, turn } = await next();
  assert.equal(request.id, "2");
  say(true, false);
  assert.deepEqual(await said(), [["1", 1], ["2", 0]]);
  for (const broken of [() => { throw new Error("as the test asks"); }, () => undefined, () => [{ id: 1 }]]) {
    active = broken;
    assert.deepEqual(await said(), [["1", 1], ["2", 0]]);
  }
  // Both dialogs are over: the person had the first, and confirmed something in the second.
  await turn.pinChoice(await picked(path, ["a"]));
  say(false, false);
  assert.deepEqual(await said(), [["1", 2], ["2", 2]]);
  say(false, true);
  assert.deepEqual(await said(), [["1", 2], ["2", 1]]);
  // One that it has lost.
  say(true);
  assert.deepEqual(await said(), [["1", 1]]);
});

test("one part of the app serves at a time", options, async () => {
  await owns(true);
  const { next } = serve(never, { active: () => [{ id: "1", isWaitingForPerson: true }] });
  assert.throws(() => serveFileRequests({ serves: [], choose: never, active: () => [] }), /already/);
  const first = choose("1");
  const { turn } = await next();
  stop();
  const second = choose("2");
  const later = serve(canceled);
  assert.equal((await later.next()).request.id, "2");
  assert.deepEqual((await second).body, ["canceled", []]);
  // The first is still asked about its own, and hears of its end.
  assert.deepEqual((await ask("Alive", "()")).body, [[["1", 1]]]);
  await ask("Close", "('1',)");
  assert.equal((await first).error, `${ERROR}Failed`);
  assert.equal(await ended(turn.signal), true);
  stop();
  assert.throws(() => serveFileRequests({ serves: ["print"], choose: never, active: () => [] }), /print/);
});

test("the Files that the portal service is checked with does as the title says", options, async () => {
  // This process has the name: another bus.
  const [address, pid] = execFileSync("dbus-daemon", ["--session", "--fork", "--print-address=1", "--print-pid=1", `--address=unix:path=${at("bus-2")}`], { encoding: "utf8" }).trim().split("\n");
  const env = { ...process.env, DBUS_SESSION_BUS_ADDRESS: address };
  const program = (command, ...args) => {
    const child = spawn(command, [fileURLToPath(new URL(args[0], import.meta.url)), ...args.slice(1)], { env, stdio: ["pipe", "pipe", "pipe"] });
    child.log = "";
    child.stderr.setEncoding("utf8").on("data", (text) => (child.log += text));
    const lines = createInterface({ input: child.stdout })[Symbol.asyncIterator]();
    return { child, line: async () => (await lines.next()).value };
  };
  const [files, portal] = [program(process.execPath, "files.mjs"), program("python3", "standIn.py", "service")];
  try {
    assert.deepEqual([await files.line(), await portal.line()], ["ready", "ready"]);
    const tell = async (line) => {
      portal.child.stdin.write(`${JSON.stringify(line)}\n`);
      return JSON.parse(await portal.line());
    };
    await tell({ owns: true });
    const path = folder("a", "b c");
    const asked = (n, title, more = "") => tell({ n, member: "Choose", args: `('${n}', 'open', @a{sv} {'several': <true>, 'folder': ${bytes(path)}, 'title': <'${title}'>${more}})` });
    const first = chosen(await asked(1, '["b c", "a"]'));
    assert.deepEqual([first.items.map(({ name }) => name), first.access], [["b c", "a"], undefined]);
    assert.deepEqual((await asked(2, "cancel")).body, ["canceled", []]);
    assert.equal(chosen(await asked(3, '["a"]', ", 'access': <'save'>")).access, "save");
    assert.equal(chosen(await asked(4, '{"names": ["a"], "access": "read"}', ", 'access': <'save'>")).access, "read");
    // Each key that is not known is told once, with its name and not its value.
    for (const n of [5, 6]) await asked(n, "cancel", ", 'later': <'secret'>, 'access': <'other'>");
    // On a pipe of its own: it can come after the answer.
    await new Promise((resolve) => setTimeout(resolve, 300));
    const lines = files.child.log.split("\n").filter((line) => line.includes("passed over"));
    assert.deepEqual(lines.map((line) => /the key (\w+),/.exec(line)?.[1]).sort(), ["access", "later"], files.child.log);
    assert.ok(!files.child.log.includes("secret"));
  } finally {
    files.child.kill("SIGKILL");
    portal.child.kill("SIGKILL");
    process.kill(Number(pid), "SIGKILL");
  }
});
