// The folder of the canvas's sockets (node/socket-folder.mjs, T1943): the one asked when the
// longest name fits, else a short one in the main checkout's build/, else an error. In bytes.
import { test } from "node:test";
import assert from "node:assert/strict";
import { existsSync, mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { inspectFault, LIMIT, removeSocketFolder, socketFolder, WORK_SOCKET } from "../node/socket-folder.mjs";

const NAMES = [WORK_SOCKET, "inspect.sock", "inspect.sock.renderer", "agent-0123456789.inspect.renderer"];
const LONG = "a-folder-with-a-long-name/".repeat(5);

/** A main checkout of a path short enough, in the system's folder for test files. */
function checkout(t) {
  const root = mkdtempSync(join(tmpdir(), "s-"));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  return root;
}

test("a folder whose longest name fits is kept, and is not removed", (t) => {
  const root = checkout(t);
  assert.equal(socketFolder(root, "inspect.sock", { root }), root);
  removeSocketFolder(root);
  assert.ok(existsSync(root));
});

test("the limit is the last length that fits", (t) => {
  const root = checkout(t);
  const fits = "/" + "a".repeat(LIMIT - "//x".length);
  assert.equal(socketFolder(fits, "x", { root }), fits);
  assert.notEqual(socketFolder(fits + "a", "x", { root }), fits + "a");
});

test("a long folder gives a short one in the checkout's build/, where every name fits", (t) => {
  const root = checkout(t);
  // A limit of the test's own: the system's folder for test files is itself long on a Mac.
  const limit = Buffer.byteLength(root) + 60;
  const folder = join(root, LONG);
  for (const name of NAMES) {
    const short = socketFolder(folder, name, { root, limit });
    assert.ok(short.startsWith(join(root, "build", "s") + "/"), short);
    assert.ok(existsSync(short));
    assert.ok(Buffer.byteLength(join(short, name)) <= limit, join(short, name));
    assert.notEqual(socketFolder(folder, name, { root, limit }), short);
    removeSocketFolder(short);
    assert.ok(!existsSync(short));
  }
});

test("letters of several bytes are counted in bytes", (t) => {
  const root = checkout(t);
  const folder = "/" + "é".repeat(60);
  assert.ok(join(folder, "inspect.sock").length <= LIMIT);
  assert.notEqual(socketFolder(folder, "inspect.sock", { root }), folder);
});

test("when nothing fits, the error names the path and its length", (t) => {
  const root = join(checkout(t), LONG);
  mkdirSync(root, { recursive: true });
  assert.throws(() => socketFolder(join(root, "work"), "inspect.sock", { root }), (e) => {
    const [, path, bytes] = /socket (\S+) would have a path of (\d+) bytes/.exec(e.message);
    return path.startsWith(join(root, "build", "s")) && path.endsWith("/inspect.sock") && Number(bytes) === Buffer.byteLength(path);
  });
  assert.ok(!existsSync(join(root, "build")));
});

test("the app's line about its inspect socket is found, another socket's is not", () => {
  const output = "one\nkit: inspect socket /w/inspect.sock: Permission denied (os error 13)\ntwo\n";
  assert.equal(inspectFault(output, "/w/inspect.sock"), "the canvas could not open its inspect socket /w/inspect.sock (15 bytes): Permission denied (os error 13)");
  assert.equal(inspectFault(output, "/other/inspect.sock"), undefined);
});
