// The paths a start opens from its command line (node/open-paths.mjs, T558): the bus's paths,
// nothing folded.
import { test } from "node:test";
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { VALUE_OPTIONS, checkAppFolder, openPaths, readArgs, splitStart } from "../node/open-paths.mjs";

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
  // After --files, a name that begins with -- is a path, as every argument there is.
  assert.deepEqual(openPaths([], "/w", ["ordinary", "--archive", "--"]), ["/w/ordinary", "/w/--archive", "/w/--"]);
  assert.throws(() => openPaths([], "/w", ["/ok", "/a/caf\uFFFD"]), /--files: the path holds U\+FFFD/);
});

test("a path that is not UTF-8 is its bytes, and one with a real U+FFFD text, where the start's bytes can be read (T663)", () => {
  const odd = Buffer.from([...Buffer.from("/a/caf"), 0xe9]);
  const real = Buffer.from("/a/caf\uFFFD");
  const from = (cwd, ...args) => () => ({ args: args.map((arg) => Buffer.from(arg)), cwd: Buffer.from(cwd) });
  const text = "/a/caf\uFFFD";
  assert.deepEqual(openPaths(["--open", text, "--open", "/b"], "/w", [], from("/w", "--open", odd, "--open", "/b")), [odd, "/b"]);
  assert.deepEqual(openPaths(["--open", text], "/w", [], from("/w", "--open", real)), [text]);
  // After --files, beside an --open; the others are not read again.
  assert.deepEqual(openPaths(["--open", "x"], "/w", ["y", text], from("/other", "--open", "x", "--files", "y", odd)), ["/w/x", "/w/y", odd]);
  // Relative, from a folder whose name is not UTF-8.
  const folder = Buffer.from([...Buffer.from("/w/a"), 0xff]);
  assert.deepEqual(openPaths(["--open", "Item"], "/w/a\uFFFD", [], from(folder, "--open", "Item")), [Buffer.concat([folder, Buffer.from("/Item")])]);
  assert.deepEqual(openPaths(["--open", "caf\uFFFD"], "/", [], from("/", "--open", odd.subarray(3))), [Buffer.concat([Buffer.from("/"), odd.subarray(3)])]);
  // Text alone never asks for the bytes.
  assert.deepEqual(openPaths(["--open", "/a"], "/w/a\uFFFD", [], () => assert.fail("asked")), ["/a"]);
});

test("the start's own bytes are read back from the system, on Linux", () => {
  const read = `import(${JSON.stringify(new URL("../node/open-paths.mjs", import.meta.url).href)}).then(({ startBytes }) => {
    const [args, cwd] = [process.argv.slice(1), startBytes(process.argv.slice(1))];
    console.log(JSON.stringify([cwd?.args.map(String), cwd?.cwd.toString(), startBytes(["other"])]), args.length);
  })`;
  const said = spawnSync(process.execPath, ["-e", read, "--", "start", "--open", "/a b", ""], { cwd: "/", encoding: "utf8" });
  assert.equal(said.stdout, process.platform === "linux" ? '[["start","--open","/a b",""],"/",null] 4\n' : "[null,null,null] 4\n", said.stderr);
});

test("where its bytes cannot be read, from a folder whose name holds U+FFFD, a relative path or --app folder is refused, an absolute one taken", () => {
  assert.throws(() => openPaths(["--open", "Item"], "/w/a\uFFFD"), /--open Item: the name of the folder this start was made in may not be text/);
  assert.throws(() => openPaths([], "/w/a\uFFFD", ["Item"]), /--files Item: the name of the folder this start was made in may not be text/);
  assert.deepEqual(openPaths(["--open", "/w/b/Item"], "/w/a\uFFFD", ["/c"]), ["/w/b/Item", "/c"]);
  assert.throws(() => checkAppFolder(["--app", "app"], "/w/a\uFFFD"), /--app app: the name of the folder this start was made in may not be text/);
  checkAppFolder(["--app", "/a"], "/w/a\uFFFD");
  checkAppFolder(["--size", "1x1"], "/w/a\uFFFD");
});

test("a value is never read as an option: one table for every reader", () => {
  // A folder named --open, given as the app's: no open.
  assert.deepEqual(openPaths(["--app", "--open"], "/w"), []);
  // A folder named --files: the start's own options do not end there.
  assert.deepEqual(splitStart(["--app", "--files", "/dir"]), { own: ["--app", "--files", "/dir"], files: [], backendArgs: [] });
  assert.deepEqual(openPaths(splitStart(["--app", "--files", "--open", "x"]).own, "/w"), ["/w/x"]);
  // A bundle named --new-instance is a bundle, and asks for no instance of its own.
  const { items } = readArgs(["--bundle", "--new-instance", "--windowless"]);
  assert.deepEqual(items, [{ name: "--bundle", value: "--new-instance", at: 0 }, { name: "--windowless", at: 2 }]);
  assert.equal(items.some((x) => x.name === "--new-instance"), false);
  // An --open whose value looks like an option is still its value, and refused as a path.
  assert.throws(() => openPaths(["--open", "--app", "x"], "/w"), /--open --app: a flag, not a path/);
  // A value option at the end has no value.
  assert.deepEqual(readArgs(["--size"]).items, [{ name: "--size", value: undefined, at: 0 }]);
});

test("--app's folder holding U+FFFD is refused, as a path is", () => {
  assert.throws(() => checkAppFolder(["--app", "/tmp/app\uFFFD"], "/w"), /--app: the folder's name holds U\+FFFD/);
  assert.throws(() => checkAppFolder(["--app", "app\uFFFD"], "/tmp"), /--app: the folder's name holds U\+FFFD/);
  checkAppFolder(["--app", "/tmp/app"], "/w");
});

test("every option cli.mjs reads a value of is in the table, and no flag it reads is", () => {
  const cli = readFileSync(new URL("../node/cli.mjs", import.meta.url), "utf8");
  const valued = new Set([...cli.matchAll(/opt\("(--[a-z-]+)"/g)].map((m) => m[1]));
  const flags = new Set([...cli.matchAll(/flag\("(--[a-z-]+)"\)/g)].map((m) => m[1]));
  assert.ok(valued.size > 5 && flags.size > 3);
  for (const k of valued) assert.ok(VALUE_OPTIONS.has(k), `${k} takes a value`);
  for (const k of flags) assert.ok(!VALUE_OPTIONS.has(k), `${k} is a flag`);
  // --open is read by openPaths, not opt.
  assert.ok(VALUE_OPTIONS.has("--open"));
});

test("after --uris an address stays as written and anything else is a path (T1315)", () => {
  const argv = ["--app", "/a", "--uris", "rouge-settings:apps.defaults?x=a%20b", "file:///t/%FF", "/b c", "d"];
  const { end, files, areUris } = readArgs(argv);
  assert.equal(areUris, true);
  assert.deepEqual(openPaths(argv.slice(0, end), "/w", files, () => undefined, areUris), ["rouge-settings:apps.defaults?x=a%20b", "file:///t/%FF", "/b c", "/w/d"]);
  assert.throws(() => openPaths([], "/w", ["file:///\uFFFD"], () => undefined, true), /--uris: the address holds bytes/);
  // Whatever it begins with, what follows is no flag.
  assert.deepEqual(openPaths([], "/w", ["--windowless", "--"], () => undefined, true), ["/w/--windowless", "/w/--"]);
  assert.deepEqual(readArgs(["--uris", "--new-instance"]).items, []);
  // After --files the same words are paths.
  assert.deepEqual(openPaths([], "/w", ["a:b"]), ["/w/a:b"]);
});
