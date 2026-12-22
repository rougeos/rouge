// The paths a start opens from its command line (node/open-paths.mjs, T558): the bus's paths,
// nothing folded.
import { test } from "node:test";
import assert from "node:assert/strict";
import { openPaths } from "../node/open-paths.mjs";

test("an absolute path is taken as written, a relative one put after the start's folder", () => {
  assert.deepEqual(openPaths(["--open", "/a/link/../x", "--open", "/a/b/"], "/home/p"), ["/a/link/../x", "/a/b/"]);
  assert.deepEqual(openPaths(["--open", "folder/../folder/./x"], "/home/p"), ["/home/p/folder/../folder/./x"]);
  assert.deepEqual(openPaths(["--open", "x"], "/"), ["/x"]);
  assert.deepEqual(openPaths(["--open", "./--odd"], "/w"), ["/w/./--odd"]);
  assert.deepEqual(openPaths(["--windowless", "--size", "10x10"], "/w"), []);
  // Once each, in order, a name with spaces and letters beyond ASCII kept.
  assert.deepEqual(openPaths(["--open", "a b", "--size", "1x1", "--open", "/été"], "/w"), ["/w/a b", "/été"]);
});

test("an --open that names no path is refused, each with its own line", () => {
  assert.throws(() => openPaths(["--open"], "/w"), /--open needs a path after it/);
  assert.throws(() => openPaths(["--open", ""], "/w"), /an empty path names nothing/);
  assert.throws(() => openPaths(["--open", "--windowless"], "/w"), /a flag, not a path; for a name that begins with --, write \.\/--windowless/);
  assert.throws(() => openPaths(["--open", "/a/caf\uFFFD"], "/w"), /U\+FFFD.*open it from Files, or by its file: URI/);
});
