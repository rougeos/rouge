// Other apps' dialogs, on a session bus of the test's own: this process is Files, its name claimed and served by
// the native module, and standIn.py is the desktop's portal service. Linux, with the native module built with the
// checks' hooks. Without one the checks are skipped with the reason; where CI is set they fail instead.
//
// What an app that quits answers needs one that runs in a session (packages/components/test/launches.py), and a
// disk that never answers needs a stand-in (crates/core/src/file_requests/choice.rs).
import { after, afterEach, before, test } from "node:test";
import assert from "node:assert/strict";
import { execFileSync, spawn } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, renameSync, rmSync, statSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { createInterface } from "node:readline";
import { fileURLToPath } from "node:url";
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
const EVERYTHING = ["openFiles", "openSeveralFiles", "openFolders", "openSeveralFolders", "save", "saveSeveral", "filters"];

mkdirSync(at("home"));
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
  const path = folder("a", "b");
  symlinkSync("a", join(path, "link"));
  mkdirSync(join(path, "inner"));
  const seen = [];
  serve(async (request, { pinChoice }) => {
    if (request.picks === "folders") {
      const inner = await picked(path, ["inner"]);
      const own = { name: "", identity: inner.folderIdentity };
      return { kind: "chosen", choice: (await pinChoice({ ...inner, items: [...inner.items, own] })).choice };
    }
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
  let released;
  assert.equal((await open("4", async ({ pinChoice, releaseChoice }) => {
    const looking = pinChoice(await picked(path, ["a"]));
    releaseChoice();
    return (released = await looking).choice;
  })).error, `${ERROR}Failed`);
  assert.deepEqual(released, { kind: "superseded" });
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
    for (const names of [[], ["a", "b"]]) results.push(await pinChoice(await picked(path, names)).catch((error) => error.name));
    results.push(await pinChoice({ ...(await picked(path, ["a"])), items: [{ name: "a/b", identity: { kind: "invalidName" } }] }).catch((error) => error.name));
    return { kind: "canceled" };
  });
  assert.deepEqual((await Promise.all([choose("1"), choose("2")])).map(({ error }) => error), [`${ERROR}Failed`, `${ERROR}Failed`]);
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
    choose("5", "open", "'choices': <'a'>"),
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

test("the app says which requests it has", options, async () => {
  await owns(true);
  let isBroken = false;
  serve(never, {
    active: () => {
      if (isBroken) {
        isBroken = false;
        throw new Error("as the test asks");
      }
      return [{ id: "1", isWaitingForPerson: true }, { id: "2", isWaitingForPerson: false }];
    },
  });
  assert.deepEqual((await ask("Alive", "()")).body, [[["1", true], ["2", false]]]);
  isBroken = true;
  let isAnswered = false;
  void ask("Alive", "()").then(() => (isAnswered = true));
  // No answer, as from an app that hangs. The next question goes the same way behind it, so an answer to the first
  // would be here before this one.
  assert.equal((await ask("Alive", "()")).body[0].length, 2);
  assert.equal(isAnswered, false);
});

test("one part of the app serves at a time", options, async () => {
  await owns(true);
  const { next } = serve(never);
  assert.throws(() => serveFileRequests({ serves: [], choose: never, active: () => [] }), /already/);
  const first = choose("1");
  const { turn } = await next();
  stop();
  const second = choose("2");
  const later = serve(canceled);
  assert.equal((await later.next()).request.id, "2");
  assert.deepEqual((await second).body, ["canceled", []]);
  // The first still hears of the end of its own.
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
    const child = spawn(command, [fileURLToPath(new URL(args[0], import.meta.url)), ...args.slice(1)], { env, stdio: ["pipe", "pipe", "inherit"] });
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
    const asked = (n, title) => tell({ n, member: "Choose", args: `('${n}', 'open', @a{sv} {'several': <true>, 'folder': ${bytes(path)}, 'title': <'${title}'>})` });
    assert.deepEqual(chosen(await asked(1, '["b c", "a"]')).items.map(({ name }) => name), ["b c", "a"]);
    assert.deepEqual((await asked(2, "cancel")).body, ["canceled", []]);
  } finally {
    files.child.kill("SIGKILL");
    portal.child.kill("SIGKILL");
    process.kill(Number(pid), "SIGKILL");
  }
});
