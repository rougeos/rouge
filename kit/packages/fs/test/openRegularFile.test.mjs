// The open that takes only a regular file, through the package and the native module (the
// operation's own checks are Rust's: crates/core/src/fs/open.rs). Everything happens in a fresh
// folder under the system's temporary folder, removed at the end. Run with Node's type stripping.
import { after, test } from "node:test";
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { once } from "node:events";
import { closeSync, constants, fstatSync, mkdirSync, mkdtempSync, openSync, readFileSync, rmSync, statSync, symlinkSync, writeFileSync } from "node:fs";
import { open, rename } from "node:fs/promises";
import { createServer } from "node:net";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";
import { setFlagsFromString } from "node:v8";
import { runInNewContext } from "node:vm";
import { Worker } from "node:worker_threads";
import { addonPath } from "@rouge-kit/react/platform";
import { openRegularFile } from "../src/index.ts";
import { needsNative } from "./native.mjs";

const { reason, skip } = needsNative("openRegularFile");
const root = mkdtempSync(join(tmpdir(), "kit-fs-open-"));
after(() => rmSync(root, { recursive: true, force: true }));

/** A new folder, opened as the Files app opens one. */
async function folder(t) {
  const path = mkdtempSync(join(root, "d-"));
  const handle = await open(path, constants.O_DIRECTORY | constants.O_NOFOLLOW | constants.O_RDONLY);
  t.after(() => handle.close());
  return { path, handle, at: (name) => join(path, name), write: (name, text) => writeFileSync(join(path, name), text) };
}

/** Whether the descriptor is open on that file, and not closed or given to something else since. */
function isOpenOn(fd, path) {
  try {
    return fstatSync(fd).ino === statSync(path).ino;
  } catch (error) {
    assert.equal(error.code, "EBADF");
    return false;
  }
}

/** Opens, which must succeed, and gives what is in the file; closed again. */
async function read(directory, name) {
  const result = await openRegularFile(directory, name);
  assert.equal(result.kind, "opened");
  try {
    return readFileSync(result.file.fd, "utf8");
  } finally {
    await result.file.close();
  }
}

test("the native module has the operation", { skip }, () => assert.equal(reason, undefined));

test("a regular file, by a handle and by a descriptor", { skip }, async (t) => {
  const d = await folder(t);
  d.write("é.txt", "text");
  d.write("empty", "");
  assert.equal(await read(d.handle, "é.txt"), "text");
  assert.equal(await read(d.handle.fd, Buffer.from("é.txt")), "text");
  assert.equal(await read(d.handle, "empty"), "");
});

test("the facts are what fstat gives, before and after", { skip }, async (t) => {
  const d = await folder(t);
  d.write("a", "text");
  const { file, facts } = await openRegularFile(d.handle, "a");
  const now = () => {
    const { dev, ino, size, mtimeNs, ctimeNs } = fstatSync(file.fd, { bigint: true });
    return { dev, ino, size, mtimeNs, ctimeNs };
  };
  assert.deepEqual({ ...facts }, now());
  // The same from the name. A number from 2^63 up, which Node gives as negative, cannot be had on
  // an ordinary disk: its conversion is checked in Rust (crates/core/src/fs/open.rs).
  const named = statSync(d.at("a"), { bigint: true });
  assert.deepEqual([facts.dev, facts.ino], [named.dev, named.ino]);
  await sleep(20);
  d.write("a", "longer text");
  assert.notDeepEqual({ ...facts }, now());
  await file.close();
});

test("a child program reads the file as its standard input", { skip }, async (t) => {
  const d = await folder(t);
  d.write("a", "text");
  const { file } = await openRegularFile(d.handle, "a");
  assert.equal(execFileSync("cat", { stdio: [file.fd, "pipe", "inherit"], encoding: "utf8" }), "text");
  await file.close();
});

test("anything else is refused", { skip }, async (t) => {
  const d = await folder(t);
  d.write("file", "text");
  symlinkSync("file", d.at("link"));
  symlinkSync("nowhere", d.at("broken"));
  mkdirSync(d.at("folder"));
  execFileSync("mkfifo", [d.at("pipe")]);
  const server = createServer().listen(d.at("socket"));
  t.after(() => server.close());
  await once(server, "listening");
  for (const name of ["link", "broken", "folder", "pipe", "socket"]) {
    assert.deepEqual(await openRegularFile(d.handle, name), { kind: "notRegular" }, name);
  }
  const devices = openSync("/dev", "r");
  assert.deepEqual(await openRegularFile(devices, "null"), { kind: "notRegular" });
  closeSync(devices);
  assert.deepEqual(await openRegularFile(d.handle, "nothing"), { kind: "missing" });
  for (const bad of ["", ".", "..", "folder/a", "/etc/passwd", "a\0", new Uint8Array(0), "a\ud800"]) {
    assert.deepEqual(await openRegularFile(d.handle, bad), { kind: "invalidName" }, JSON.stringify(bad));
  }
  const closed = await open(d.path, "r");
  await closed.close();
  assert.deepEqual(await openRegularFile(closed, "file"), { kind: "failed", code: "EBADF" });
  await assert.rejects(openRegularFile(d.path, "file"), TypeError);
  await assert.rejects(openRegularFile(d.handle, 1), TypeError);
});

test("a second close leaves a reused descriptor alone", { skip }, async (t) => {
  const d = await folder(t);
  d.write("a", "text");
  const { file } = await openRegularFile(d.handle, "a");
  const { fd } = file;
  assert.ok(isOpenOn(fd, d.at("a")));
  // The second while the first is still under way.
  const closing = [file.close(), file.close()];
  assert.equal(file.fd, -1);
  await Promise.all(closing);
  assert.equal(file.fd, -1);
  assert.ok(!isOpenOn(fd, d.at("a")));
  // A new file gets the lowest free number: opened until that one is given again.
  const others = [];
  while (!others.includes(fd) && others.length < 200) {
    others.push(openSync(d.at("a"), "r"));
  }
  assert.ok(others.includes(fd), "the number was not given again: nothing is checked");
  await Promise.all([file.close(), file.close()]);
  assert.ok(isOpenOn(fd, d.at("a")));
  others.forEach(closeSync);
});

// The swap is two renames, and the opens go on one after the other meanwhile: some come before it,
// some between the two, some after.
test("an entry that changes meanwhile gives the right file or a refusal", { skip, timeout: 60_000 }, async (t) => {
  const d = await folder(t);
  d.write("entry", "right");
  d.write("secret", "wrong");
  symlinkSync("secret", d.at("link"));
  mkdirSync(d.at("folder"));
  execFileSync("mkfifo", [d.at("pipe")]);
  const seen = { opened: 0, notRegular: 0, missing: 0 };
  for (let round = 0; round < 600; round++) {
    const other = ["link", "folder", "pipe"][round % 3];
    const swap = async () => {
      await rename(d.at("entry"), d.at("file"));
      await rename(d.at(other), d.at("entry"));
    };
    const openAll = async () => {
      for (let i = 0; i < 5; i++) {
        const result = await openRegularFile(d.handle, "entry");
        assert.ok(result.kind in seen, JSON.stringify(result.kind));
        seen[result.kind]++;
        if (result.kind === "opened") {
          assert.equal(readFileSync(result.file.fd, "utf8"), "right");
          await result.file.close();
        }
      }
    };
    const first = round % 2 ? swap() : undefined;
    await Promise.all([openAll(), first ?? swap()]);
    await rename(d.at("entry"), d.at(other));
    await rename(d.at("file"), d.at("entry"));
  }
  t.diagnostic(`600 rounds: ${JSON.stringify(seen)}`);
  // Otherwise the two never met and little was checked.
  assert.ok(seen.opened > 100 && seen.notRegular > 100, JSON.stringify(seen));
});

test("a file dropped without close is closed when it is collected, and said once", { skip }, async (t) => {
  const d = await folder(t);
  d.write("a", "text");
  const said = [];
  const listen = (warning) => said.push(warning.message);
  process.on("warning", listen);
  t.after(() => process.off("warning", listen));
  // In functions of their own, so that nothing here holds the objects.
  const dropped = await (async () => (await openRegularFile(d.handle, "a")).file.fd)();
  await (async () => (await openRegularFile(d.handle, "a")).file.close())();
  setFlagsFromString("--expose-gc");
  const collect = runInNewContext("gc");
  for (let i = 0; i < 200 && (isOpenOn(dropped, d.at("a")) || said.length === 0); i++) {
    collect();
    await sleep(10);
  }
  assert.ok(!isOpenOn(dropped, d.at("a")));
  assert.deepEqual(said.map((message) => message.startsWith("openRegularFile: ")), [true]);
});

// An app's JavaScript runs in a worker, where Node warns about a descriptor it did not open.
test("in a worker: no warning from a close, and nothing left open when it ends", { skip }, async (t) => {
  const d = await folder(t);
  d.write("a", "text");
  const code = `
    const { parentPort, workerData } = require("node:worker_threads");
    const host = require(workerData.module);
    const said = [];
    process.on("warning", (warning) => said.push(warning.message));
    (async () => {
      const name = Buffer.from("a");
      const file = await host.openRegularFile(workerData.directory, name);
      await file.close();
      globalThis.kept = await host.openRegularFile(workerData.directory, name);
      await new Promise((resolve) => setTimeout(resolve, 50));
      parentPort.postMessage({ said, fd: globalThis.kept.fd });
    })();`;
  const worker = new Worker(code, { eval: true, workerData: { module: addonPath(), directory: d.handle.fd } });
  const ended = once(worker, "exit");
  const [{ said, fd }] = await once(worker, "message");
  await ended;
  assert.deepEqual(said, []);
  assert.ok(!isOpenOn(fd, d.at("a")));
});
