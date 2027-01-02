// The clipboard's files and text (T3076; src/clipboard.ts, src/copyText.ts): a read is for the handler of a
// press, a key or a command, also one from the system's menu bar; its refusals say their reason; a copy of
// files answers as a copy of text does; and what is offered is watched only while someone asks. Against a
// fake native host, as cut-text.test.mjs.
import { test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { isDeepStrictEqual } from "node:util";
import { createElement as h } from "react";

mkdirSync(fileURLToPath(new URL("../node_modules", import.meta.url)), { recursive: true });
const dir = mkdtempSync(fileURLToPath(new URL("../node_modules/.test-", import.meta.url)));
await build({
  entryPoints: [fileURLToPath(new URL("../src/index.ts", import.meta.url))],
  outfile: join(dir, "react.mjs"),
  bundle: true,
  platform: "node",
  format: "esm",
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
  logLevel: "error",
});
process.on("exit", () => rmSync(dir, { recursive: true, force: true }));

let send;
let isLate = false;
const asked = [];
globalThis.__kitHost = {
  connect(listener) { send = (e) => listener(JSON.stringify(e)); },
  apply() {},
  request(json) {
    const r = JSON.parse(json);
    if (!["copy", "readClipboard", "watchClipboard"].includes(r.op)) return "null";
    if (r.op === "readClipboard" && isLate) throw new Error("readClipboard: notPressed");
    if (r.op === "copy" && r.files?.length === 0) throw new Error("copy: `files` is empty");
    asked.push(r);
    return "true";
  },
  dropBytes() {},
};
const { render, native, addMenuItemListener, addKeyListener, ClipboardError, useClipboard } = await import(pathToFileURL(join(dir, "react.mjs")).href);

const after = (ms) => new Promise((done) => setTimeout(done, ms));
/** Waits for what `read` gives to be `wanted`, and fails with the difference after 5 s. A fixed wait is too short
 *  on a busy machine. */
const settles = async (read, wanted) => {
  const end = performance.now() + 5000;
  while (!isDeepStrictEqual(read(), wanted) && performance.now() < end) await after(5);
  assert.deepEqual(read(), wanted);
};
let kinds;
const Kinds = () => {
  kinds = useClipboard();
  return h("view");
};
render(h("view"));
await after(20);

/** What `ask` gives when it is run by the handler of a chosen item of the system's menu bar. */
function fromTheMenuBar(ask) {
  let given;
  const stop = addMenuItemListener(() => { given = ask(); });
  send({ t: "menuitem", number: 1 });
  stop();
  return given;
}

const reason = (why) => (e) => e instanceof ClipboardError && e.reason === why;

test("a read is taken in the handler of a command of the menu bar and of a key, and nowhere else", async () => {
  asked.length = 0;
  const read = fromTheMenuBar(() => native.readClipboard());
  send({ t: "clipboardread", req: asked[0].req, files: ["/a"], text: "a" });
  assert.deepEqual(await read, { files: ["/a"], text: "a" });
  let byKey;
  const stop = addKeyListener(() => { byKey = native.readClipboard(); return true; });
  send({ t: "key", key: "v", cmd: true });
  stop();
  send({ t: "clipboardread", req: asked[1].req, files: [] });
  assert.deepEqual(await byKey, { files: [], text: undefined });
  await assert.rejects(native.readClipboard(), reason("notPressed"));
  const later = fromTheMenuBar(() => after(5).then(() => native.readClipboard()));
  await assert.rejects(later, reason("notPressed"));
  assert.equal(asked.length, 2, "a read that no press asks for is not sent");
});

test("a refusal says its reason", async () => {
  asked.length = 0;
  for (const why of ["tooLarge", "unreadableName", "noAnswer"]) {
    const read = fromTheMenuBar(() => native.readClipboard());
    send({ t: "clipboardread", req: asked.at(-1).req, files: [], error: why });
    await assert.rejects(read, reason(why));
  }
  isLate = true;
  await assert.rejects(fromTheMenuBar(() => native.readClipboard()), reason("notPressed"));
  isLate = false;
});

test("a copy of files answers as a copy of text, and rejects a mistake of the caller", async () => {
  asked.length = 0;
  const taken = native.copy({ files: ["/a"] });
  assert.deepEqual(asked[0], { op: "copy", req: asked[0].req, files: ["/a"] });
  send({ t: "copied", req: asked[0].req, taken: true });
  assert.equal(await taken, true);
  const refused = native.copy({ files: ["/a"], text: "a" });
  send({ t: "copied", req: asked[1].req, taken: false });
  assert.equal(await refused, false);
  await assert.rejects(native.copy({ files: [] }), /empty/);
});

test("the kinds are watched while someone asks", async () => {
  asked.length = 0;
  render(h(Kinds));
  await settles(() => asked, [{ op: "watchClipboard", on: true }]);
  await settles(() => kinds, { hasFiles: false, hasText: false });
  send({ t: "clipboard", hasFiles: true, hasText: false });
  await settles(() => kinds, { hasFiles: true, hasText: false });
  render(h("view"));
  await settles(() => asked.at(-1), { op: "watchClipboard", on: false });
});

test("what was heard before the last listener left is not said to the next", async () => {
  asked.length = 0;
  render(h(Kinds));
  await settles(() => asked.at(-1), { op: "watchClipboard", on: true });
  send({ t: "clipboard", hasFiles: true, hasText: true });
  await settles(() => kinds, { hasFiles: true, hasText: true });
  render(h("view"));
  await settles(() => asked.at(-1), { op: "watchClipboard", on: false });
  // An answer to the question asked before it left.
  send({ t: "clipboard", hasFiles: true, hasText: false });
  kinds = undefined;
  render(h(Kinds));
  await settles(() => asked.at(-1), { op: "watchClipboard", on: true });
  await settles(() => kinds, { hasFiles: false, hasText: false });
  render(h("view"));
  await settles(() => asked.at(-1), { op: "watchClipboard", on: false });
});
