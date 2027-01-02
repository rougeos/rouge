// Copy and Paste of files as far as the system's clipboard (T3072): what Files puts there, when it
// reads it, when Paste is offered and what it says when it cannot go on. The clipboard is a stand-in.
import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { join } from "node:path";
import { after, test } from "node:test";
import { fileURLToPath, pathToFileURL } from "node:url";
import { build } from "esbuild";
import { createElement as h } from "react";
import { act, create } from "react-test-renderer";

const app = fileURLToPath(new URL("..", import.meta.url));
const root = join(app, "../../build");
await mkdir(root, { recursive: true });
const dir = await mkdtemp(join(root, "files-clipboard-"));
after(() => rm(dir, { recursive: true, force: true }));
const bundle = join(dir, "clipboard.mjs");
await build({
  stdin: {
    contents: `export { useFileClipboard } from "./src/useFileClipboard.ts";
      export { useSystemClipboard } from "./src/useSystemClipboard.ts";
      export { ClipboardError, Fakes, fake } from "@rouge-kit/react";`,
    resolveDir: app,
  },
  outfile: bundle, platform: "node", format: "esm", bundle: true,
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
});
const { useFileClipboard, useSystemClipboard, ClipboardError, Fakes, fake } = await import(pathToFileURL(bundle).href);
globalThis.IS_REACT_ACT_ENVIRONMENT = true;

const HOME = "/home/someone/files";
const LISTING = { entries: [], error: undefined };
const row = (name, kind = "file") => [name, { name, kind }];

async function fixture(t, { path = "Notes", files = [], takes, isDisabled = false, answer } = {}) {
  const board = { files, copies: [], reads: 0, isTaken: true, refusal: undefined };
  const pasted = [];
  const writer = {
    home: HOME,
    paste: async (names, target) => {
      pasted.push([names, target]);
      return answer ?? { kind: "queued", ids: [] };
    },
    ...(takes !== undefined && { takesFiles: async () => takes }),
  };
  const useStandIn = () => ({
    hasFiles: board.files.length > 0,
    copy: async copied => {
      if (board.refusal) throw board.refusal;
      board.copies.push(copied);
      if (board.isTaken) board.files = copied;
      return board.isTaken;
    },
    read: async () => {
      board.reads++;
      if (board.refusal) throw board.refusal;
      return { files: board.files, text: undefined };
    },
  });
  const byName = new Map([row("a.txt"), row("Folder", "directory"), row("link", "link"), row("\u0000ff")]);
  let seen;
  const Probe = () => {
    seen = useFileClipboard(path, LISTING, byName, writer, isDisabled, [], () => {});
    return null;
  };
  const fakes = [fake(useSystemClipboard, useStandIn)];
  let view;
  await act(async () => { view = create(h(Fakes, { fakes }, h(Probe))); });
  t.after(() => act(async () => view.unmount()));
  return { board, pasted, get clipboard() { return seen; } };
}

test("Copy puts the whole paths of what is selected on the clipboard", async t => {
  const s = await fixture(t);
  await act(() => s.clipboard.copy(["a.txt", "Folder"]));
  assert.deepEqual(s.board.copies, [[`${HOME}/Notes/a.txt`, `${HOME}/Notes/Folder`]]);
  assert.equal(s.clipboard.problem, undefined);
});

test("a copy the clipboard does not take is said, and so is one of too many names", async t => {
  const s = await fixture(t);
  s.board.isTaken = false;
  await act(() => s.clipboard.copy(["a.txt"]));
  assert.deepEqual(s.clipboard.problem, { kind: "notCopied" });
  await act(async () => s.clipboard.clearProblem());
  s.board.refusal = new Error("more than 1 MiB of names");
  await act(() => s.clipboard.copy(["a.txt"]));
  assert.deepEqual(s.clipboard.problem, { kind: "tooMany" });
});

test("an item whose name or folder is not text, and a link, are not offered for Copy", async t => {
  const s = await fixture(t);
  assert.equal(s.clipboard.canCopy(["a.txt"]), true);
  for (const keys of [["\u0000ff"], ["link"], ["a.txt", "\u0000ff"], []]) {
    assert.equal(s.clipboard.canCopy(keys), false, JSON.stringify(keys));
  }
  const inside = await fixture(t, { path: "\u0000ff" });
  assert.equal(inside.clipboard.canCopy(["a.txt"]), false);
});

test("Paste reads the clipboard while the press is still being handled", async t => {
  const s = await fixture(t, { files: [`${HOME}/a.txt`, `${HOME}/Folder/b`] });
  let done;
  await act(async () => {
    done = s.clipboard.paste();
    assert.equal(s.board.reads, 1);
    await done;
  });
  assert.deepEqual(s.pasted, [[["a.txt", "Folder/b"], "Notes"]]);
});

test("Paste is offered for files, in a folder that takes them", async t => {
  const files = [`${HOME}/a.txt`];
  assert.equal((await fixture(t, { files })).clipboard.canPaste, true);
  assert.equal((await fixture(t, { files, takes: true })).clipboard.canPaste, true);
  assert.equal((await fixture(t, { files, takes: false })).clipboard.canPaste, false);
  assert.equal((await fixture(t, { files, isDisabled: true })).clipboard.canPaste, false);
  // A text or a picture is no file.
  assert.equal((await fixture(t)).clipboard.canPaste, false);
});

for (const file of ["/etc/hostname", "/home/someone/trash/files/a", HOME, "/home/someone"]) {
  test(`${file} beside a file of ours pastes nothing`, async t => {
    const s = await fixture(t, { files: [`${HOME}/a.txt`, file] });
    await act(() => s.clipboard.paste());
    assert.deepEqual(s.clipboard.problem, { kind: "outside" });
    assert.deepEqual(s.pasted, []);
  });
}

for (const reason of ["tooLarge", "unreadableName", "noAnswer"]) {
  test(`a clipboard refused as ${reason} is said, and nothing is pasted`, async t => {
    const s = await fixture(t, { files: [`${HOME}/a.txt`] });
    s.board.refusal = new ClipboardError(reason);
    await act(() => s.clipboard.paste());
    assert.deepEqual(s.clipboard.problem, { kind: reason });
    assert.deepEqual(s.pasted, []);
  });
}

test("what the folder answers to a paste is kept to be said", async t => {
  const s = await fixture(t, { files: [`${HOME}/a.txt`], answer: { kind: "staleListing" } });
  await act(() => s.clipboard.paste());
  assert.deepEqual(s.clipboard.problem, { kind: "staleListing" });
});
