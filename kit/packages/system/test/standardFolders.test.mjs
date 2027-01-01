// The person's Documents, Downloads and Projects (src/standardFolders.ts), over accounts made for
// the test: what each line of user-dirs.dirs gives, what is none, and each change followed while
// watched.
// Made for Linux, whose names that are not UTF-8 and count of watches it asks for; macOS's watches
// are stood in for at the end. Run with Node's type stripping.
import { test } from "node:test";
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { chmodSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, realpathSync, renameSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";
import { current, folders, watch } from "../src/index.ts";
import { readUserDirs } from "../src/standardFolders.ts";

const NONE = { documents: undefined, downloads: undefined, projects: undefined };
const top = realpathSync(mkdtempSync(join(tmpdir(), "kit-folders-test-")));
process.on("exit", () => rmSync(top, { recursive: true, force: true }));
let made = 0;

const lines = (documents, downloads, projects) => [
  "# written by the account service",
  documents === undefined ? "" : `XDG_DOCUMENTS_DIR="${documents}"`,
  downloads === undefined ? "" : `XDG_DOWNLOAD_DIR="${downloads}"`,
  projects === undefined ? "" : `XDG_PROJECTS_DIR="${projects}"`,
  'XDG_PICTURES_DIR="$HOME/files"', "",
].join("\n");

/** An account as spec 04 lays it out, this process's own from now on. */
function account({ file, make = [] } = {}) {
  const root = join(top, `account-${++made}`);
  const settings = join(root, "config/xdg/config");
  mkdirSync(settings, { recursive: true });
  mkdirSync(join(root, "files"));
  for (const folder of make) mkdirSync(join(root, "files", folder), { recursive: true });
  if (file !== undefined) writeFileSync(join(settings, "user-dirs.dirs"), file);
  process.env.HOME = root;
  process.env.XDG_CONFIG_HOME = settings;
  return { root, home: join(root, "files"), file: join(settings, "user-dirs.dirs"), settings };
}

/** Every value given while watched, from the first read. */
async function watching(t) {
  const seen = [];
  assert.deepEqual(current(folders.standard), { kind: "unknown" }, "nothing is known before the first read");
  const stop = watch(folders.standard, () => seen.push(current(folders.standard).value));
  t.after(stop);
  assert.deepEqual(current(folders.standard), { kind: "unknown" }, "and the watch does not wait for it");
  await until(() => seen.length > 0, "the first value");
  return { seen, stop };
}

async function until(predicate, what, ms = 5000) {
  const end = Date.now() + ms;
  while (!predicate()) {
    if (Date.now() > end) assert.fail(`timed out waiting for ${what}`);
    await sleep(10);
  }
}

/** Waits for the last value to be these folders, the others none. */
const becomes = (seen, value, what) => until(() => {
  try {
    assert.deepEqual(seen.at(-1), { ...NONE, ...value });
    return true;
  } catch {
    return false;
  }
}, `${what}; last ${JSON.stringify(seen.at(-1))}`);

/** The directories this process watches, as the kernel lists them. */
const watched = () => readdirSync("/proc/self/fdinfo").flatMap((fd) => {
  try {
    return readFileSync(`/proc/self/fdinfo/${fd}`, "utf8").split("\n").filter((l) => l.startsWith("inotify wd:"));
  } catch {
    return []; // The listing's own descriptor, closed by now.
  }
}).length;

/** Counts the source's reads and its looks at a name, from its next watch on. Its own work, not the
 *  process's wakeups: each write beside a folder on the way (the temporary folder, for these
 *  accounts) wakes the process, whoever makes it, and is passed over. */
function counting(t) {
  const files = process.getBuiltinModule("node:fs/promises");
  const { open, lstat } = files;
  t.after(() => Object.assign(files, { open, lstat }));
  const count = { reads: 0, looks: 0 };
  files.open = (...given) => (count.reads++, open(...given));
  files.lstat = (...given) => (count.looks++, lstat(...given));
  return count;
}

/** The process's timers set now. */
const timers = () => process.getActiveResourcesInfo().filter((kind) => kind === "Timeout").length;

/** The one value an account gives: these folders, the others none. */
async function gives(t, setup, value) {
  const it = account(setup);
  setup.before?.(it);
  const { seen, stop } = await watching(t);
  assert.deepEqual(seen, [{ ...NONE, ...value }]);
  stop();
}

test("a new account's three folders", (t) =>
  gives(t, { file: lines("$HOME/files/Documents", "$HOME/files/Downloads", "$HOME/files/Projects"), make: ["Documents", "Downloads", "Projects"] },
    { documents: "Documents", downloads: "Downloads", projects: "Projects" }));

test("no file: none, and a folder of that name is not guessed", (t) => gives(t, { make: ["Documents", "Downloads", "Projects"] }, NONE));

test("an account whose file has no line for Projects: none, though the folder is there", (t) =>
  gives(t, { file: lines("$HOME/files/Documents", "$HOME/files/Downloads"), make: ["Documents", "Downloads", "Projects"] },
    { documents: "Documents", downloads: "Downloads" }));

test("Projects follows the same rules: a link to the real folder; Files, outside Files, missing or a file is none", async (t) => {
  const before = ({ home }) => {
    symlinkSync("Work/Code", join(home, "Projects"));
    symlinkSync("/usr", join(home, "Out"));
    writeFileSync(join(home, "note"), "");
  };
  for (const [place, projects] of [["$HOME/files/Projects", "Work/Code"], ["$HOME/files", undefined], ["$HOME/files/Out", undefined],
    ["$HOME/config", undefined], ["$HOME/files/Gone", undefined], ["$HOME/files/note", undefined]]) {
    await gives(t, { file: lines("$HOME/files/Work", undefined, place), make: ["Work/Code"], before }, { documents: "Work", projects });
  }
});

test("no settings folder at all: none", (t) =>
  gives(t, { before: ({ root }) => rmSync(join(root, "config"), { recursive: true }) }, NONE));

test("a redirected folder, a nested one, beside an ordinary Downloads", (t) =>
  gives(t, { file: lines("$HOME/files/Papers", "$HOME/files/Work/Incoming/"), make: ["Papers", "Work/Incoming", "Downloads"] },
    { documents: "Papers", downloads: "Work/Incoming" }));

test("an absolute path, spaces, letters beyond ASCII, both to one folder", (t) => {
  const it = account({ make: ["Été à Paris"] });
  writeFileSync(it.file, lines(`${it.home}/Été à Paris`, "$HOME/files/Été à Paris"));
  return watching(t).then(({ seen }) => assert.deepEqual(seen, [{ ...NONE, documents: "Été à Paris", downloads: "Été à Paris" }]));
});

test("Files itself, however it is written, is none", async (t) => {
  for (const home of ["$HOME/files", "$HOME/files/", "$HOME/files/.", "$HOME/files/Work/.."]) {
    await gives(t, { file: lines(home, "$HOME/files/Downloads"), make: ["Work", "Downloads"] }, { documents: undefined, downloads: "Downloads" });
  }
});

test("outside Files is none: above it, beside it, a name that only starts like it, another place", async (t) => {
  for (const place of ["$HOME", "$HOME/", "$HOME/config", "$HOME/files/../config", "$HOME/files2", "/", "/usr"]) {
    await gives(t, { file: lines(place, undefined), before: ({ root }) => mkdirSync(join(root, "user2")) }, NONE);
  }
});

test("missing, or a file and not a folder: none", (t) =>
  gives(t, { file: lines("$HOME/files/Gone", "$HOME/files/note"), before: ({ home }) => writeFileSync(join(home, "note"), "") }, NONE));

test("a link inside Files gives the real folder, a chain of links too", (t) =>
  gives(t, { file: lines("$HOME/files/Documents", "$HOME/files/Downloads/New"), make: ["Work/Incoming/New"], before: ({ home }) => {
    symlinkSync("Work", join(home, "Documents"));
    symlinkSync(join(home, "Second"), join(home, "Downloads"));
    symlinkSync("Work/../Work/Incoming", join(home, "Second"));
  } }, { documents: "Work", downloads: "Work/Incoming/New" }));

test("a link leading outside Files, to Files, or round in a loop: none", async (t) => {
  for (const [a, b] of [["/usr", "../config"], [".", "Downloads"]]) {
    await gives(t, { file: lines("$HOME/files/Documents", "$HOME/files/Downloads"), before: ({ home }) => {
      symlinkSync(a, join(home, "Documents"));
      symlinkSync(b, join(home, "Downloads"));
    } }, NONE);
  }
});

test("an account whose own path has a link: the same answer", async (t) => {
  const it = account({ file: lines("$HOME/files/Documents", undefined), make: ["Documents", "Downloads"] });
  symlinkSync(it.root, `${it.root}-link`);
  process.env.HOME = `${it.root}-link`;
  writeFileSync(it.file, lines("$HOME/files/Documents", `${it.root}/files/Downloads`));
  const { seen } = await watching(t);
  assert.deepEqual(seen, [{ ...NONE, documents: "Documents", downloads: "Downloads" }]);
});

test("a name that is not UTF-8 comes as its bytes, a replacement character as text", { skip: process.platform === "darwin" && "macOS refuses such a name" }, async (t) => {
  const it = account({ make: ["\uFFFD"] });
  const name = Buffer.from([0x54, 0xe9, 0x6c, 0xe9]); // "Télé" in Latin-1
  mkdirSync(Buffer.concat([Buffer.from(`${it.home}/`), name]));
  writeFileSync(it.file, Buffer.concat([Buffer.from('XDG_DOWNLOAD_DIR="$HOME/files/'), name, Buffer.from('"\nXDG_DOCUMENTS_DIR="$HOME/files/\uFFFD"\n')]));
  const { seen } = await watching(t);
  assert.deepEqual(seen, [{ ...NONE, documents: "\uFFFD", downloads: Uint8Array.from(name) }]);
});

test("the file's lines: the last that is a path, comments and what is not a path passed over", () => {
  const read = (text) => Object.fromEntries(readUserDirs(text, "/home/a"));
  assert.deepEqual(read('  XDG_DOCUMENTS_DIR = "$HOME/A"\r\n#XDG_DOCUMENTS_DIR="$HOME/B"\nXDG_DOWNLOAD_DIR="/x"'),
    { XDG_DOCUMENTS_DIR: "/home/a/A", XDG_DOWNLOAD_DIR: "/x" });
  assert.deepEqual(read('XDG_DOCUMENTS_DIR="$HOME/A"\nXDG_DOCUMENTS_DIR="$HOME/B"\nXDG_DOCUMENTS_DIR="C"'), { XDG_DOCUMENTS_DIR: "/home/a/B" });
  assert.deepEqual(read('XDG_DOCUMENTS_DIR="$HOME/a\\"b\\\\c\\$d"'), { XDG_DOCUMENTS_DIR: '/home/a/a"b\\c$d' });
  for (const none of ['XDG_DOCUMENTS_DIR=$HOME/A', 'XDG_DOCUMENTS_DIR="$HOMER/A"', 'XDG_DOCUMENTS_DIR="\\$HOME/A"', 'XDG_DOCUMENTS_DIR="$HOME/A',
    'XDG_DOCUMENTS_DIR=""', 'XDG_DOCUMENTS_DIR="$HOME/A\0B"', `XDG_DOCUMENTS_DIR="/${"a".repeat(5000)}"`, "\0\xff", ""]) {
    assert.deepEqual(read(none), {}, none.slice(0, 60));
  }
});

test("what is put in the file's place cannot hold the reader: a pipe, a folder, no right to read, 5 MB", async (t) => {
  const line = lines("$HOME/files/Documents", undefined);
  for (const [put, value] of [
    [({ file }) => execFileSync("mkfifo", [file]), NONE],
    [({ file }) => mkdirSync(file), NONE],
    [({ file }) => { writeFileSync(file, line); if (process.getuid() !== 0) chmodSync(file, 0); else rmSync(file); }, NONE],
    [({ file }) => writeFileSync(file, line + "#".repeat(5e6)), { documents: "Documents", downloads: undefined }],
    [({ file }) => writeFileSync(file, "#".repeat(5e6) + `\n${line}`), NONE],
  ]) {
    await gives(t, { make: ["Documents"], before: put }, value);
  }
});

test("changes are followed: the file, the folder, one above it, a link; and the same object while nothing changes", async (t) => {
  const it = account({ make: ["Work/Incoming"] });
  rmSync(join(it.root, "config"), { recursive: true });
  const { seen } = await watching(t);
  assert.deepEqual(seen, [NONE]);

  // The settings folder made, then the file, as when an older account is given one.
  mkdirSync(it.settings, { recursive: true });
  writeFileSync(it.file, lines("$HOME/files/Documents", "$HOME/files/Work/Incoming"));
  await becomes(seen, { documents: undefined, downloads: "Work/Incoming" }, "the file made");
  mkdirSync(join(it.home, "Documents"));
  await becomes(seen, { documents: "Documents", downloads: "Work/Incoming" }, "a missing folder made");

  renameSync(join(it.home, "Work"), join(it.home, "Old"));
  await becomes(seen, { documents: "Documents", downloads: undefined }, "the folder above renamed");
  mkdirSync(join(it.home, "Work/Incoming"), { recursive: true });
  await becomes(seen, { documents: "Documents", downloads: "Work/Incoming" }, "another of its name in its place");
  rmSync(join(it.home, "Work/Incoming"), { recursive: true });
  await becomes(seen, { documents: "Documents", downloads: undefined }, "that one removed, in the new folder above");

  // The file replaced by a rename, as editors do, then written in place.
  writeFileSync(`${it.file}.new`, lines("$HOME/files/Documents", "$HOME/files/In"));
  symlinkSync("Old/Incoming", join(it.home, "In"));
  renameSync(`${it.file}.new`, it.file);
  await becomes(seen, { documents: "Documents", downloads: "Old/Incoming" }, "the file replaced, to a link");
  rmSync(join(it.home, "In"));
  symlinkSync("Documents", join(it.home, "In"));
  await becomes(seen, { documents: "Documents", downloads: "Documents" }, "the link turned elsewhere");
  writeFileSync(it.file, lines(undefined, "$HOME/files/Old"));
  await becomes(seen, { documents: undefined, downloads: "Old" }, "the file written in place");
  writeFileSync(it.file, lines(undefined, "$HOME/files/Old", "$HOME/files/Projects"));
  mkdirSync(join(it.home, "Projects"));
  await becomes(seen, { downloads: "Old", projects: "Projects" }, "a line for Projects, and its folder made");

  // Changes that are not these folders': no value given, the object the same.
  const held = current(folders.standard);
  const count = seen.length;
  mkdirSync(join(it.home, "Other"));
  writeFileSync(join(it.settings, "other.conf"), "");
  writeFileSync(join(it.home, "Old/file"), "");
  writeFileSync(it.file, lines(undefined, "$HOME/files/Old/.", "$HOME/files/Projects/."));
  await sleep(400);
  assert.equal(seen.length, count);
  assert.equal(current(folders.standard), held);
});

test("a burst of changes is read at most ten times a second, its last one included; nothing runs at rest", async (t) => {
  const it = account({ file: lines("$HOME/files/A", undefined), make: ["A", "B"] });
  const before = timers();
  const count = counting(t);
  const { seen } = await watching(t);
  assert.equal(count.reads, 1, "the first read");
  const from = performance.now();
  for (let i = 0; performance.now() - from < 1000; i++) {
    writeFileSync(`${it.file}.new`, lines(i % 2 ? "$HOME/files/A" : "$HOME/files/B", undefined));
    renameSync(`${it.file}.new`, it.file);
    await sleep(3);
  }
  writeFileSync(it.file, lines("$HOME/files/B", "$HOME/files/A"));
  await becomes(seen, { documents: "B", downloads: "A" }, "the last change");
  const reads = count.reads - 1;
  t.diagnostic(`${reads} reads and ${seen.length - 1} values in a second of changes`);
  assert.ok(reads >= 2 && reads <= 12, `${reads} reads in a second of changes`);
  // At rest: no read, no look and no timer, while another program writes beside a folder on the way.
  await sleep(300);
  const { reads: r, looks: l } = count;
  for (let i = 0; i < 20; i++) {
    writeFileSync(join(top, "other"), `${i}`);
    await sleep(50);
  }
  assert.deepEqual(count, { reads: r, looks: l });
  assert.equal(timers(), before, "no timer of the source's");
});

test("the last watch's end closes every watch, and what is read again starts unknown", { skip: process.platform !== "linux" && "the kernel's own count of watches is Linux's" }, async (t) => {
  const it = account({ file: lines("$HOME/files/A", undefined), make: ["A", "B"] });
  const { seen, stop } = await watching(t);
  assert.ok(watched() >= 5, `${watched()} directories watched, those on the way to the file and to Files among them`);
  const other = watch(folders.standard, () => {});
  stop();
  assert.equal(current(folders.standard).kind, "value", "one watch is left");
  other();
  assert.deepEqual(current(folders.standard), { kind: "unknown" });
  writeFileSync(it.file, lines("$HOME/files/B", undefined));
  await sleep(300);
  assert.equal(seen.length, 1);
  assert.equal(watched(), 0);
  // Ended before the first read is over: no value comes.
  const late = [];
  watch(folders.standard, () => late.push(1))();
  await sleep(300);
  assert.deepEqual(late, []);
  assert.equal(watched(), 0);
});

// macOS's watches, stood in for, so that these run on Linux too and lose a change each time and not
// by luck: a watch here tells only what a case tells it, as the system's tells nothing of a change it
// still held when a watch was made or ended.

/** This process is `platform`, and each watch a stand-in. `begins` runs as each watch is made, and
 *  may throw as fs.watch does. */
function standIn(t, platform, { begins = () => {} } = {}) {
  const fs = process.getBuiltinModule("node:fs");
  const real = { watch: fs.watch, platform: Object.getOwnPropertyDescriptor(process, "platform") };
  t.after(() => {
    fs.watch = real.watch;
    Object.defineProperty(process, "platform", real.platform);
  });
  Object.defineProperty(process, "platform", { ...real.platform, value: platform });
  const count = counting(t);
  const made = [];
  const log = [];
  // Over counting()'s, which puts the real one back.
  const files = process.getBuiltinModule("node:fs/promises");
  const { open } = files;
  files.open = (...given) => (log.push("read"), open(...given));
  fs.watch = (path, options, listener) => {
    const directory = path.toString();
    begins(directory);
    const watcher = {
      directory,
      isOpen: true,
      on: (name, handler) => name === "error" && (watcher.fail = handler),
      tell: (name) => listener("rename", name),
      close: () => {
        if (watcher.isOpen) log.push(`end ${directory}`);
        watcher.isOpen = false;
      },
    };
    made.push(watcher);
    return watcher;
  };
  const of = (directory) => made.filter((w) => w.directory === directory);
  return { count, made, log, of, open: () => made.filter((w) => w.isOpen) };
}

/** Longer than the source's two pauses together. */
const rest = () => sleep(600);

test("macOS: a change to what was read, made while a later folder's watch begins, is followed", async (t) => {
  const it = account({ file: lines("$HOME/files/A", undefined), make: ["A", "B"] });
  let isChanged = false;
  standIn(t, "darwin", { begins: (directory) => {
    // Files's is the last watch of a read: the file has been read by now.
    if (directory !== it.home || isChanged) return;
    isChanged = true;
    writeFileSync(it.file, lines("$HOME/files/B", undefined));
  } });
  const { seen } = await watching(t);
  await becomes(seen, { documents: "B" }, "the change nobody told of");
});

test("macOS: a change right after the first value is followed; one more read, no watch made or ended by it, then none", async (t) => {
  const it = account({ file: lines("$HOME/files/A", undefined), make: ["A"] });
  const stand = standIn(t, "darwin");
  const { seen } = await watching(t);
  const watches = stand.made.length;
  rmSync(join(it.home, "A"), { recursive: true });
  await becomes(seen, {}, "the folder removed, told by nobody");
  await rest();
  assert.equal(stand.count.reads, 2);
  assert.equal(stand.made.length, watches, "the watches are kept");
  assert.equal(stand.open().length, watches);
  assert.equal(timers(), 0);
});

test("macOS: a change told during the pause asks for no read of its own", async (t) => {
  const it = account({ file: lines("$HOME/files/A", undefined), make: ["A"] });
  const stand = standIn(t, "darwin");
  await watching(t);
  stand.of(it.home)[0].tell("A");
  await rest();
  assert.equal(stand.count.reads, 2);
});

test("macOS: a watch ended for a folder no longer on the way is followed by one more read, after it", async (t) => {
  const it = account({ file: lines("$HOME/files/Work/In", undefined), make: ["Work/In", "B"] });
  const stand = standIn(t, "darwin");
  const { seen } = await watching(t);
  await rest();
  stand.log.length = 0;
  const reads = stand.count.reads;
  writeFileSync(it.file, lines("$HOME/files/B", undefined));
  stand.of(it.settings)[0].tell("user-dirs.dirs");
  await becomes(seen, { documents: "B" }, "the file written");
  await rest();
  assert.equal(stand.count.reads, reads + 2);
  assert.deepEqual(stand.log, ["read", `end ${join(it.home, "Work")}`, "read"]);
});

test("macOS: a folder that may not be watched counts as no watch made: two reads and no more", async (t) => {
  const it = account({ file: lines("$HOME/files/A", undefined), make: ["A"] });
  let tries = 0;
  const stand = standIn(t, "darwin", { begins: (directory) => {
    if (directory !== it.home) return;
    tries++;
    throw Object.assign(new Error("not permitted"), { code: "EACCES" });
  } });
  await watching(t);
  await rest();
  assert.equal(stand.count.reads, 2);
  assert.equal(tries, 2, "tried again by the second read, which made nothing");
});

test("macOS: a watch that failed is made again by the next read, once", async (t) => {
  const it = account({ file: lines("$HOME/files/A", undefined), make: ["A"] });
  const stand = standIn(t, "darwin");
  await watching(t);
  await rest();
  const reads = stand.count.reads;
  stand.of(it.home)[0].fail(new Error("the watch failed"));
  await rest();
  assert.equal(stand.count.reads, reads, "a failure asks for no read");
  stand.of(it.settings)[0].tell("user-dirs.dirs");
  await rest();
  assert.equal(stand.count.reads, reads + 2);
  assert.equal(stand.of(it.home).length, 2);
});

test("macOS: a file on the way is not watched, and the folder put in its place is", async (t) => {
  const it = account({ file: lines("$HOME/files/note/In", undefined), make: [] });
  writeFileSync(join(it.home, "note"), "");
  const stand = standIn(t, "darwin");
  const { seen } = await watching(t);
  await rest();
  assert.deepEqual(stand.of(join(it.home, "note")), []);
  rmSync(join(it.home, "note"));
  mkdirSync(join(it.home, "note/In"), { recursive: true });
  stand.of(it.home)[0].tell("note");
  await becomes(seen, { documents: "note/In" }, "the folder in the file's place");
  assert.equal(stand.of(join(it.home, "note")).length, 1);
});

test("Linux: one read, watched anew at each change, and no read that nothing asked for", async (t) => {
  const it = account({ file: lines("$HOME/files/A", undefined), make: ["A"] });
  const stand = standIn(t, "linux");
  await watching(t);
  await rest();
  assert.equal(stand.count.reads, 1);
  const watches = stand.made.length;
  stand.of(it.home)[0].tell("A");
  await rest();
  assert.equal(stand.count.reads, 2);
  assert.equal(stand.made.length, 2 * watches);
  assert.equal(stand.open().length, watches);
});
