// The paths a start opens from its command line (node/open-paths.mjs, T558): the bus's paths,
// nothing folded.
import { test } from "node:test";
import assert from "node:assert/strict";
import { absoluteStart, openPaths, splitStart } from "../node/open-paths.mjs";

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

test("--files: every argument after it is a path, none included, after the --open ones", () => {
  // As a launcher replaces a desktop entry's %F: none, one, two.
  assert.deepEqual(splitStart(["--app", "/a", "--files"]), { own: ["--app", "/a"], files: [], backendArgs: [] });
  assert.deepEqual(splitStart(["--app", "/a", "--files", "/x"]), { own: ["--app", "/a"], files: ["/x"], backendArgs: [] });
  assert.deepEqual(splitStart(["--files", "/x", "/y z"]), { own: [], files: ["/x", "/y z"], backendArgs: [] });
  // A `--` after it is a path's; one before it ends the start's flags, as without it.
  assert.deepEqual(splitStart(["--files", "--"]), { own: [], files: ["--"], backendArgs: [] });
  assert.deepEqual(splitStart(["--size", "1x1", "--", "--files", "x"]), { own: ["--size", "1x1"], files: [], backendArgs: ["--files", "x"] });
  assert.deepEqual(openPaths(["--open", "/a"], "/w", ["b", "/c/"]), ["/a", "/w/b", "/c/"]);
  assert.deepEqual(openPaths([], "/w", []), []);
  assert.throws(() => openPaths([], "/w", [""]), /--files "": an empty path names nothing/);
  assert.throws(() => openPaths([], "/w", ["--"]), /--files --: a flag, not a path/);
  assert.throws(() => openPaths([], "/w", ["/ok", "/a/caf\uFFFD"]), /--files: the path holds U\+FFFD/);
});

test("a start's places made absolute once, for its start again: --open, --files, --app; the rest kept", () => {
  assert.deepEqual(absoluteStart(["--app", "../files", "--open", "x/../y", "--size", "1x1", "--", "--open", "z"], "/home/p"),
                   ["--app", "/home/p/../files", "--open", "/home/p/x/../y", "--size", "1x1", "--", "--open", "z"]);
  assert.deepEqual(absoluteStart(["--app", "/a", "--files", "b", "/c"], "/w"), ["--app", "/a", "--files", "/w/b", "/c"]);
  assert.deepEqual(absoluteStart(["--files"], "/w"), ["--files"]);
  assert.deepEqual(absoluteStart(["--windowless", "--from-bus"], "/w"), ["--windowless", "--from-bus"]);
});

test("from a folder whose name holds U+FFFD, a relative path or --app folder is refused, an absolute one taken", () => {
  assert.throws(() => openPaths(["--open", "Item"], "/w/a\uFFFD"), /--open Item: the name of the folder this start was made in may not be text/);
  assert.throws(() => openPaths([], "/w/a\uFFFD", ["Item"]), /--files Item: the name of the folder this start was made in may not be text/);
  assert.deepEqual(openPaths(["--open", "/w/b/Item"], "/w/a\uFFFD", ["/c"]), ["/w/b/Item", "/c"]);
  assert.throws(() => absoluteStart(["--app", "app"], "/w/a\uFFFD"), /--app app: the name of the folder this start was made in may not be text/);
  assert.deepEqual(absoluteStart(["--app", "/a"], "/w/a\uFFFD"), ["--app", "/a"]);
});
