// The rules of a Quick Look panel that a wrong order can break (src/quickLook.tsx;
// kit/docs/proposals/quick-look.md, section 3): files are opened when the test says so, in the
// order it says, while the panel steps from item to item or is dismissed. The sources are compiled
// with esbuild and the style compiler, as an app is built, and rendered with react-test-renderer:
// no native host, so a picture's drawing is the test's own call of the image's `onLoad`.
import { test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { closeSync, mkdirSync, mkdtempSync, openSync, rmSync, truncateSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { createElement as h } from "react";
import { act, create } from "react-test-renderer";
import { styleCompilerEsbuild } from "../../style/src/plugins.mjs";

globalThis.IS_REACT_ACT_ENVIRONMENT = true;

const pkg = fileURLToPath(new URL("..", import.meta.url));
mkdirSync(join(pkg, "node_modules"), { recursive: true });
const dir = mkdtempSync(join(pkg, "node_modules", ".test-"));
process.on("exit", () => rmSync(dir, { recursive: true, force: true }));
await build({
  stdin: {
    contents: `
      export { QuickLook } from "./src/quickLook.tsx";
      export { useQuickLookPicture } from "./src/useQuickLookPicture.ts";
      export { fake, Fakes } from "@rouge-kit/react";
      export { CloseQuickLook, CommandPlaceContext, CommandRegistry, defineShortcuts } from "@rouge-kit/commands";`,
    resolveDir: pkg,
    loader: "ts",
  },
  outfile: join(dir, "quickLook.mjs"),
  bundle: true,
  platform: "node",
  format: "esm",
  jsx: "automatic",
  jsxImportSource: "@rouge-kit/react",
  define: { "process.env.NODE_ENV": '"development"' },
  external: ["react", "react/*", "react-test-renderer", "bun:sqlite", "bun:jsc", "node:*"],
  banner: { js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
  plugins: [styleCompilerEsbuild()],
  logLevel: "error",
});
const m = await import(pathToFileURL(join(dir, "quickLook.mjs")).href);

const KEYMAP = m.defineShortcuts([m.CloseQuickLook], { "file.closeQuickLook": "Escape" });
// Decoded pixels are only named by the panel: any object stands for them here.
const THUMBNAIL = { width: 1, height: 1 };
let written = 0;

/** Files that open when the test says so: real ones, given as an `OpenFile` alone. `asked` has one
 *  entry for each `open`, in order; `held` counts the files that are open and not closed. */
function files() {
  const all = { asked: [], held: 0 };
  /** An item whose content is `id`, under `name`. */
  all.item = (id, { name = `${id}.png`, thumbnail = THUMBNAIL, kind = "image/png" } = {}) => ({
    id, name, kind, thumbnail,
    open: (signal) => new Promise((resolve, reject) => {
      all.asked.push({
        id,
        signal,
        fails: (code) => act(async () => { reject(Object.assign(new Error(code), { code })); }),
        /** Returns once the panel has closed the file, or with `isLong` at once: a file that
         *  takes long to read. `onUse` is told each time the descriptor is asked for. */
        opens: (text, { isLong = false, isBroken = false, onUse = () => {} } = {}) => act(async () => {
          const path = join(dir, `file-${++written}`);
          writeFileSync(path, text);
          if (isLong) truncateSync(path, 128 * 1024 * 1024);
          const fd = openSync(path, "r");
          all.held++;
          await new Promise((closed) => {
            resolve({
              get fd() { onUse(); return isBroken ? -1 : fd; },
              close: async () => { closeSync(fd); all.held--; setImmediate(closed); },
            });
            if (isLong) setImmediate(closed);
          });
        }),
      });
    }),
  });
  return all;
}

/** The panel over a caller that records what it is told, and does not remove the panel. With
 *  `pictureOf`, an item's picture is what that answers, in place of the reading of its file. */
function shown(item, pictureOf) {
  const said = [];
  const registry = new m.CommandRegistry({ keymap: KEYMAP, onError: (e) => { throw new Error(e.message); } });
  const fakes = pictureOf ? [m.fake(m.useQuickLookPicture, (it) => ({ picture: pictureOf(it), failure: undefined }))] : [];
  const tree = (it) => h(m.CommandPlaceContext.Provider, { value: { registry, scope: registry.root } }, h(m.Fakes, { fakes }, it && h(m.QuickLook, {
    item: it, testID: "ql", onStep: (by) => said.push(by), onOpen: () => said.push(`open ${it.id}`), onClose: () => said.push("close"),
  })));
  let r;
  act(() => { r = create(tree(item)); });
  const part = (id) => r.root.findAll((n) => typeof n.type === "string" && n.props.testID === `ql-${id}`)[0];
  return {
    said,
    part,
    /** Asserted on in place of the element itself, whose printing in a failure never ends. */
    has: (id) => part(id) !== undefined,
    show: (it) => act(() => r.update(tree(it))),
    press: (id) => act(() => part(id).props.onPress()),
    escape: () => act(() => { registry.key({ key: "Escape", shift: false, cmd: false, alt: false, ctrl: false }); }),
    /** The text of the picture's bytes, or undefined while none is drawn. */
    picture: () => part("picture") && new TextDecoder().decode(part("picture").props.image.source.bytes),
    name: () => part("name").children.join(""),
    text: (id) => part(id).findAll((n) => n.children.some((c) => typeof c === "string")).at(-1).children.join(""),
    isEmpty: () => r.toJSON() === null,
    unmount: () => act(() => r.unmount()),
  };
}

test("the first frame has the name and the thumbnail, and the picture takes the thumbnail's place once it is drawn", async () => {
  const f = files();
  const p = shown(f.item("a"));
  assert.equal(p.name(), "a.png");
  assert.ok(p.has("thumbnail"));
  await f.asked[0].opens("A");
  assert.equal(p.picture(), "A");
  assert.ok(p.has("thumbnail"), "still there while the picture is decoded");
  act(() => p.part("picture").props.onLoad({ width: 40, height: 30 }));
  assert.ok(!p.has("thumbnail"));
  assert.ok(p.has("size"));
  p.unmount();
});

test("decoded pixels take the thumbnail's place in the frame that is given them, with the size of the file's picture", () => {
  const f = files();
  const pixels = { width: 1040, height: 650 };
  let picture;
  const p = shown(f.item("a"), () => picture);
  assert.equal(p.part("thumbnail").props.image.source.pixels, THUMBNAIL);
  assert.ok(!p.has("picture") && !p.has("size"));
  picture = { pixels, originalSize: { width: 6000, height: 3750 } };
  p.show(f.item("a"));
  assert.equal(p.part("picture").props.image.source.pixels, pixels);
  assert.ok(!p.has("thumbnail"), "no frame has both: a clear picture would show the thumbnail through it");
  assert.match(p.text("size"), /6,000 × 3,750/);
  act(() => p.part("picture").props.onLoad({ width: 1040, height: 650 }));
  assert.match(p.text("size"), /6,000 × 3,750/, "not the size drawn");
  p.unmount();
});

test("rule 1: a late picture never replaces a newer item", async () => {
  const f = files();
  const p = shown(f.item("a"));
  p.show(f.item("b"));
  assert.equal(p.name(), "b.png");
  await f.asked[1].opens("B");
  await f.asked[0].opens("A");
  assert.equal(p.picture(), "B");
  assert.equal(f.held, 0);
  p.unmount();
});

test("rule 1: a picture on screen goes with its item, before the next one's is there", async () => {
  const f = files();
  const p = shown(f.item("a"));
  await f.asked[0].opens("A");
  act(() => p.part("picture").props.onLoad({ width: 40, height: 30 }));
  p.show(f.item("b", { thumbnail: undefined }));
  assert.equal(p.name(), "b.png");
  assert.equal(p.picture(), undefined);
  assert.ok(!p.has("size"));
  p.unmount();
});

test("rule 1: A, then B, then A again is a third showing; the first A's file, arriving last, goes nowhere", async () => {
  const f = files();
  const a = f.item("a");
  const p = shown(a);
  p.show(f.item("b"));
  p.show(a);
  assert.deepEqual(f.asked.map((x) => x.id), ["a", "b", "a"]);
  await f.asked[0].opens("first");
  assert.equal(p.picture(), undefined, "the first showing's file is not the third's, even before that comes");
  await f.asked[2].opens("third");
  await f.asked[1].opens("B");
  assert.equal(p.picture(), "third");
  assert.equal(f.held, 0);
  p.unmount();
});

test("rule 1: a file replaced under one name is another item, and a render with the same id reads nothing again", async () => {
  const f = files();
  const p = shown(f.item("v1", { name: "plan.png" }));
  p.show(f.item("v1", { name: "plan.png" }));
  assert.equal(f.asked.length, 1);
  p.show(f.item("v2", { name: "plan.png" }));
  assert.equal(f.asked.length, 2);
  await f.asked[1].opens("new");
  await f.asked[0].opens("old");
  assert.equal(p.picture(), "new");
  p.unmount();
});

test("rule 2: a late picture never reopens a dismissed panel, by Escape or by its button, kept or removed", async () => {
  for (const [how, dismiss] of [["escape", (p) => p.escape()], ["button", (p) => p.press("close")]]) {
    const f = files();
    const p = shown(f.item("a"));
    dismiss(p);
    assert.deepEqual(p.said, ["close"], how);
    assert.ok(p.isEmpty(), "nothing is drawn, though this caller has not removed it");
    await f.asked[0].opens("A");
    assert.ok(p.isEmpty());
    assert.equal(f.held, 0);
    p.escape();
    p.show(f.item("b"));
    assert.ok(p.isEmpty(), "nor for another item, until it is removed and rendered again");
    assert.deepEqual(p.said, ["close"], "told once");
    p.show(undefined);
    p.show(f.item("c"));
    assert.equal(p.name(), "c.png");
    p.unmount();
  }
});

test("a file that opens, or is being read, once nothing shows it is closed", async () => {
  const f = files();
  const p = shown(f.item("a"));
  p.show(f.item("b"));
  // Being read when the panel goes: the reading ends with the showing.
  await f.asked[1].opens("B", { isLong: true });
  assert.equal(f.held, 1);
  p.show(undefined);
  for (let i = 0; f.held && i < 200; i++) await new Promise((done) => setTimeout(done, 5));
  assert.equal(f.held, 0);
  let isRead = false;
  await f.asked[0].opens("A", { onUse: () => { isRead = true; } });
  assert.equal(f.held, 0);
  assert.equal(isRead, false, "closed without being read");
  p.unmount();
});

test("an open is told when its item is no longer shown, and a file that comes all the same is closed", async () => {
  const f = files();
  const p = shown(f.item("a"));
  p.show(f.item("a"));
  assert.equal(f.asked[0].signal.aborted, false, "a render of the same item is no end");
  p.show(f.item("b"));
  assert.equal(f.asked[0].signal.aborted, true, "stepped away from");
  assert.equal(f.asked[1].signal.aborted, false);
  p.escape();
  assert.equal(f.asked[1].signal.aborted, true, "dismissed");
  await f.asked[0].opens("A");
  await f.asked[1].opens("B");
  assert.equal(f.held, 0);
  p.show(f.item("c"));
  p.unmount();
});

test("an open that stops because of the signal shows nothing and logs nothing", async (t) => {
  const f = files();
  const p = shown(f.item("a"));
  const logged = ["error", "warn"].map((name) => t.mock.method(console, name, () => {}));
  const unhandled = [];
  const note = (reason) => unhandled.push(reason);
  process.on("unhandledRejection", note);
  p.show(f.item("b"));
  await f.asked[0].fails(f.asked[0].signal.reason.name);
  assert.ok(!p.has("failure"));
  assert.ok(p.has("thumbnail"), "the item shown now is untouched");
  p.escape();
  await f.asked[1].fails(f.asked[1].signal.reason.name);
  await new Promise((done) => setImmediate(done));
  process.off("unhandledRejection", note);
  assert.ok(p.isEmpty());
  assert.deepEqual(unhandled, []);
  assert.deepEqual(logged.flatMap((m) => m.mock.calls.map((c) => String(c.arguments[0]))), []);
  p.unmount();
});

test("rule 3: a press meant for one item never acts on the next", () => {
  const f = files();
  const p = shown(f.item("a"));
  const [open, next] = [p.part("open"), p.part("next")];
  p.press("open");
  p.press("next");
  p.press("previous");
  assert.deepEqual(p.said, ["open a", 1, -1]);
  p.show(f.item("b"));
  // The element the press was made on is gone, and with it the press (the renderer names it).
  assert.throws(() => open.props, /unmounted/);
  assert.throws(() => next.props, /unmounted/);
  p.unmount();
});

test("rule 6: reading that fails, or never ends, leaves the panel and its caller usable", async () => {
  const f = files();
  const p = shown(f.item("a"));
  await f.asked[0].fails("EIO");
  assert.ok(p.has("failure"));
  assert.equal(p.name(), "a.png");
  p.press("next");
  p.show(f.item("b"));
  assert.ok(!p.has("failure"), "a failure is its item's own");
  await f.asked[1].opens("B", { isBroken: true });
  assert.ok(p.has("failure"));
  assert.equal(f.held, 0);
  p.show(f.item("c")); // never opens
  p.press("next");
  p.escape();
  assert.deepEqual(p.said, [1, 1, "close"]);
  p.unmount();
});

test("a picture that cannot be drawn says so, and a kind with no picture is not opened", async () => {
  const f = files();
  const p = shown(f.item("a"));
  await f.asked[0].opens("A");
  act(() => p.part("picture").props.onLoadFailed({ kind: "corrupt", detail: "" }));
  assert.ok(p.has("failure"));
  assert.equal(p.picture(), undefined);
  p.show(f.item("film", { kind: "video/mp4" }));
  await act(async () => {});
  assert.ok(p.has("failure"));
  assert.equal(f.asked.length, 1);
  p.unmount();
});

test("none of the panel's controls takes the focus", () => {
  const p = shown(files().item("a"));
  for (const id of ["close", "previous", "next", "open"]) {
    assert.equal(p.part(id).props.focusable, false, id);
  }
  p.unmount();
});
