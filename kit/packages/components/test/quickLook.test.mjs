// The rules of a Quick Look panel that a wrong order can break (src/quickLook.tsx;
// kit/docs/proposals/quick-look.md, section 3): files are opened when the test says so, in the
// order it says, while the panel steps from item to item or is dismissed. A reader of the test's own
// stands in for the system's picture helper: a file's text is its picture. The sources are compiled
// with esbuild and the style compiler, as an app is built, and rendered with react-test-renderer.
import { test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { appendFileSync, closeSync, fstatSync, mkdirSync, mkdtempSync, openSync, readFileSync, readSync, rmSync, writeFileSync } from "node:fs";
import { open } from "node:fs/promises";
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
      export { usePictureReadBy, useQuickLookPicture } from "./src/useQuickLookPicture.ts";
      export { quickLookSizes } from "./src/quickLookSize.ts";
      export { usePagesReadBy, useQuickLookPages } from "./src/useQuickLookPages.ts";
      export { pagesInView, keptPlace } from "./src/pageLayout.ts";
      export { quickLookPagesSizes } from "./src/quickLookSize.ts";
      export { readWith } from "../pictures/src/readPicture.ts";
      export { fake, Fakes, native, useViewSize } from "@rouge-kit/react";
      export { CloseQuickLook, CommandPlaceContext, CommandRegistry, defineShortcuts, NextPage, PreviousPage } from "@rouge-kit/commands";`,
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

const KEYMAP = m.defineShortcuts([m.CloseQuickLook, m.PreviousPage, m.NextPage], { "file.closeQuickLook": "Escape", "go.previousPage": "PageUp", "go.nextPage": "PageDown" });
// Decoded pixels are only named by the panel: any object stands for them here.
const THUMBNAIL = { width: 1, height: 1 };
const ROOM = { width: 900, height: 600 };
const STAND_IN = fileURLToPath(new URL("../../pictures/test/standIn.mjs", import.meta.url));
let written = 0;

const textOf = (fd) => {
  const bytes = Buffer.alloc(fstatSync(fd).size);
  readSync(fd, bytes, 0, bytes.length, 0);
  return String(bytes);
};

/** A reader in the system's place: the picture of a file is its text. `asked` has each request,
 *  `held` counts the pictures not released. `during(n)` runs, and is waited for, while the nth
 *  request (from 0) is read; what it returns is the answer in place of the picture. */
function reader(during = () => {}) {
  const all = { asked: [], held: 0 };
  all.read = async (request) => {
    const n = all.asked.push(request) - 1;
    const text = textOf(request.file.fd);
    const other = await during(n);
    if (other) return other;
    all.held++;
    let isHeld = true;
    const image = { text, get isHeld() { return isHeld; }, release: () => { if (isHeld) all.held--; isHeld = false; } };
    return { kind: "picture", image, format: "png", original: { width: 6000, height: 3750, unit: "pixels" }, page: 1, pages: 1 };
  };
  return all;
}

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
        opens: (text, { isLong = false, isBroken = false, onUse = () => {}, path = join(dir, `file-${++written}`) } = {}) => act(async () => {
          writeFileSync(path, text);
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

/** The panel over a caller that records what it is told, and does not remove the panel. Files are
 *  read with `read`, or with the system's own reader for `null`. */
function shown(item, read = reader().read, { hasOpen = true, createNodeMock } = {}) {
  const said = [];
  let areThumbnailsShown = false;
  const registry = new m.CommandRegistry({ keymap: KEYMAP, onError: (e) => { throw new Error(e.message); } });
  // No host lays the panel out here: the room it has is given.
  const fakes = [m.fake(m.useViewSize, () => ROOM), ...(read ? [m.fake(m.useQuickLookPicture, (it) => m.usePictureReadBy(it, read)), m.fake(m.useQuickLookPages, (it, inView, small) => m.usePagesReadBy(it, inView, small, read))] : [])];
  const tree = (it) => h(m.CommandPlaceContext.Provider, { value: { registry, scope: registry.root } }, h(m.Fakes, { fakes }, it && h(m.QuickLook, {
    item: it, testID: "ql", onStep: (by) => said.push(by), onOpen: hasOpen ? () => said.push(`open ${it.id}`) : undefined, onClose: () => said.push("close"),
    areThumbnailsShown, onThumbnailsChange: (areShown) => { areThumbnailsShown = areShown; said.push(areShown ? "thumbnails" : "no thumbnails"); },
  })));
  let r;
  act(() => { r = create(tree(item), createNodeMock && { createNodeMock }); });
  // One element draws the thumbnail and then the picture: only the picture is named.
  const drawn = (id) => r.root.findAll((n) => typeof n.type === "string" && n.props.testID === `ql-${id}`)[0];
  const part = (id) => {
    if (id !== "picture" && id !== "thumbnail") return drawn(id);
    const n = drawn("picture");
    return n && (n.props["aria-label"] !== undefined) === (id === "picture") ? n : undefined;
  };
  const words = (id) => part(id).findAll((n) => n.children.some((c) => typeof c === "string")).at(-1).children.join("");
  return {
    said,
    part,
    /** How far down its own box is, of a page's place. */
    placeOf: (id) => { let n = part(id); while (n && !n.props.style?.abs) n = n.parent; return n?.props.style.abs[1]; },
    /** The names of the panel's controls, as a screen reader hears them. */
    controls: () => r.root.findAll((n) => typeof n.type === "string" && n.props.testID?.startsWith("ql-") && n.props.onPress).map((n) => n.props["aria-label"].message),
    key: (key, held = {}) => act(() => { registry.key({ key, shift: false, cmd: false, alt: false, ctrl: false, ...held }); }),
    /** Asserted on in place of the element itself, whose printing in a failure never ends. */
    has: (id) => part(id) !== undefined,
    show: (it) => act(() => r.update(tree(it))),
    press: (id) => act(() => part(id).props.onPress()),
    escape: () => act(() => { registry.key({ key: "Escape", shift: false, cmd: false, alt: false, ctrl: false }); }),
    /** Escape pressed twice before the panel is drawn again, heard as an overlay's and as the command's. */
    escapeInAHurry: () => act(() => {
      const panel = r.root.findAll((n) => typeof n.type === "string" && n.props.onDismiss)[0];
      panel.props.onDismiss();
      panel.props.onDismiss();
      registry.key({ key: "Escape", shift: false, cmd: false, alt: false, ctrl: false });
    }),
    /** The text that the picture drawn stands for, or undefined while none is. */
    picture: () => part("picture")?.props.image.source.pixels.text,
    name: () => words("name"),
    text: words,
    isEmpty: () => r.toJSON() === null,
    unmount: () => act(() => r.unmount()),
  };
}

test("without onOpen there is no Open button, none of the keys that open a file does anything, and the other controls stay", () => {
  const p = shown(files().item("a"), reader().read, { hasOpen: false });
  assert.ok(!p.has("open"));
  assert.deepEqual(p.controls(), ["Close Quick Look"]);
  p.key("Enter");
  p.key("o", { cmd: true });
  p.key("ArrowDown", { cmd: true });
  assert.deepEqual(p.said, []);
  p.unmount();
});

test("dismissed more than once before it is drawn again, it says so once", () => {
  const p = shown(files().item("a"));
  p.escapeInAHurry();
  assert.deepEqual(p.said, ["close"]);
  assert.ok(p.isEmpty());
  p.unmount();
});

test("the first frame has the name and the thumbnail; the picture takes its place in the frame that is given it", async () => {
  const f = files();
  const p = shown(f.item("a"));
  assert.equal(p.name(), "a.png");
  assert.equal(p.part("thumbnail").props.image.source.pixels, THUMBNAIL);
  assert.ok(!p.has("picture") && !p.has("size"));
  await f.asked[0].opens("A");
  assert.equal(p.picture(), "A");
  assert.ok(!p.has("thumbnail"), "no frame has both: a clear picture would show the thumbnail through it");
  assert.match(p.text("size"), /6,000 × 3,750/, "the file's size, not the size drawn");
  p.unmount();
});

test("what is asked of the reader: the largest a picture is drawn, pictures alone, and no background", async () => {
  const f = files();
  const r = reader();
  const p = shown(f.item("a"), r.read);
  await f.asked[0].opens("A");
  const { size, fit, formats, isBackground } = r.asked[0];
  assert.deepEqual({ size, fit, isBackground }, { size: { width: 520, height: 400 }, fit: "contain", isBackground: false });
  assert.ok(formats.includes("jpeg") && formats.includes("svg") && !formats.includes("pdf"));
  p.unmount();
});

test("the panel's own reader is the system's: where there is no helper there is no picture, and nothing else decodes the file", async (t) => {
  const f = files();
  // Without a helper the call says why, on Linux.
  t.mock.method(process.stderr, "write", () => true);
  const p = shown(f.item("a"), null);
  await f.asked[0].opens('<svg xmlns="http://www.w3.org/2000/svg" width="9" height="9"/>');
  assert.ok(p.has("failure"));
  assert.equal(p.picture(), undefined);
  assert.equal(f.held, 0);
  p.unmount();
});

test("rule 1: a late picture never replaces a newer item", async () => {
  const f = files();
  const p = shown(f.item("a"));
  p.show(f.item("b"));
  await f.asked[1].opens("B");
  await f.asked[0].opens("A");
  assert.deepEqual([p.name(), p.picture()], ["b.png", "B"]);
  assert.equal(f.held, 0);
  p.unmount();
});

test("a step keeps the whole last item until the next one's picture is there, then changes all of it at once", async () => {
  const f = files();
  const p = shown(f.item("a"));
  await f.asked[0].opens("A");
  const before = p.part("picture").props.image.source.pixels;
  p.show({ ...f.item("b"), thumbnail: undefined });
  assert.deepEqual([p.name(), p.picture(), p.has("size")], ["a.png", "A", true]);
  assert.ok(before.isHeld, "its pixels are not let go while it is on screen");
  await f.asked[1].opens("B");
  assert.deepEqual([p.name(), p.picture(), p.has("size")], ["b.png", "B", true]);
  assert.ok(!before.isHeld);
  p.unmount();
});

test("a step to a file that cannot be shown keeps the last item until that is known", async () => {
  const f = files();
  const p = shown(f.item("a"));
  await f.asked[0].opens("A");
  p.show(f.item("b"));
  assert.ok(!p.has("failure"));
  await f.asked[1].fails("EIO");
  assert.deepEqual([p.name(), p.has("failure"), p.has("picture"), p.has("size")], ["b.png", true, false, false]);
  p.show(f.item("c"));
  assert.ok(p.has("failure"), "a failure stands as a picture does");
  await f.asked[2].opens("C");
  assert.deepEqual([p.name(), p.picture(), p.has("failure")], ["c.png", "C", false]);
  p.unmount();
});

test("a choice that is passed over is never shown, and one that comes back to the item on screen reads nothing", async () => {
  const f = files();
  const a = f.item("a");
  const p = shown(a);
  await f.asked[0].opens("A");
  p.show(f.item("b"));
  p.show(f.item("c"));
  assert.ok(f.asked[1].signal.aborted);
  await f.asked[1].opens("B");
  assert.deepEqual([p.name(), p.picture()], ["a.png", "A"]);
  p.show(a);
  assert.ok(f.asked[2].signal.aborted);
  assert.equal(f.asked.length, 3);
  await f.asked[2].opens("C");
  assert.deepEqual([p.name(), p.picture()], ["a.png", "A"]);
  p.unmount();
});

test("a slow picture is waited for with a word beside the last one's name, which goes with the picture", async (t) => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const f = files();
  const p = shown(f.item("a"));
  await f.asked[0].opens("A");
  p.show(f.item("b"));
  act(() => t.mock.timers.tick(499));
  assert.ok(!p.has("loading"));
  act(() => t.mock.timers.tick(1));
  assert.ok(p.has("loading") && !p.has("size"));
  assert.deepEqual([p.name(), p.picture()], ["a.png", "A"]);
  await f.asked[1].opens("B");
  assert.ok(!p.has("loading") && p.has("size"));
  p.unmount();
});

test("the first item with no thumbnail: nothing at first, a small panel with a word if it is slow, then the picture", async (t) => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const f = files();
  const p = shown({ ...f.item("a"), thumbnail: undefined });
  assert.ok(!p.has("name") && !p.has("waiting"));
  act(() => t.mock.timers.tick(500));
  assert.ok(p.has("waiting") && !p.has("name"));
  await f.asked[0].opens("A");
  assert.ok(!p.has("waiting"));
  assert.deepEqual([p.name(), p.picture()], ["a.png", "A"]);
  p.unmount();
});

test("the sizes: the picture's shape in the largest area and in the room, never enlarged, with a narrowest panel", () => {
  const large = { width: 1200, height: 900 };
  const of = (look, shape, { room = large, isWhole = true } = {}) => {
    const { panel, picture } = m.quickLookSizes(look, room, shape, isWhole);
    return [panel.width, panel.height, picture.width, picture.height];
  };
  assert.deepEqual(of("flush", { width: 1600, height: 1000 }), [520, 363, 520, 325]);
  assert.deepEqual(of("inset", { width: 1600, height: 1000 }), [536, 371, 520, 325]);
  assert.deepEqual(of("flush", { width: 1000, height: 1500 }), [267, 438, 267, 400]);
  assert.deepEqual(of("flush", { width: 400, height: 3200 }), [260, 438, 50, 400], "very tall: shown whole");
  assert.deepEqual(of("flush", { width: 160, height: 120 }), [260, 158, 160, 120], "small: its own size");
  assert.deepEqual(of("flush", { width: 64, height: 40 }, { isWhole: false }), [520, 363, 520, 325], "a thumbnail gives the shape alone");
  assert.deepEqual(of("flush", { width: 1600, height: 1000 }, { room: { width: 300, height: 900 } }), [300, 226, 300, 188]);
  assert.deepEqual(of("flush", undefined), [360, 238, 360, 200], "no picture");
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

test("a file that opens once nothing shows it is closed without being read", async () => {
  const f = files();
  const p = shown(f.item("a"));
  p.show(undefined);
  let isRead = false;
  await f.asked[0].opens("A", { onUse: () => { isRead = true; } });
  assert.equal(f.held, 0);
  assert.equal(isRead, false);
  p.unmount();
});

/** An item whose file opens at once, outside any `act`, so that a panel removed meanwhile goes at
 *  once too. `onUse(n)` is told each time the descriptor is asked for, from 1; `isClosed` resolves
 *  once the file is closed. */
function plain(id, onUse = () => {}) {
  const path = join(dir, `plain-${id}`);
  writeFileSync(path, id);
  let closed;
  const isClosed = new Promise((done) => { closed = done; });
  const open = async () => {
    const fd = openSync(path, "r");
    let uses = 0;
    return { get fd() { onUse(++uses); return fd; }, close: async () => { closeSync(fd); closed(); } };
  };
  return { item: { id, name: `${id}.png`, kind: "image/png", thumbnail: THUMBNAIL, open }, isClosed };
}

test("the panel goes between the file's opening and its reading: no reading is asked for, and the file is closed", async () => {
  // Its first use is the look at the file's facts, before any reading.
  const f = plain("between", (n) => { if (n === 1) p.show(undefined); });
  let asked = 0;
  const p = shown(f.item, async () => { asked++; return { kind: "canceled" }; });
  await f.isClosed;
  assert.equal(asked, 0);
  p.unmount();
});

test("the panel goes while its file is read: the reading ends, and the file is closed", async () => {
  const f = plain("during");
  let hadEnded;
  // Reads until its signal fires, as a large picture's helper does.
  const p = shown(f.item, ({ signal }) => new Promise((done) => {
    hadEnded = signal.aborted;
    signal.addEventListener("abort", () => done({ kind: "canceled" }));
    p.show(undefined);
  }));
  await f.isClosed;
  assert.equal(hadEnded, false);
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

// The round's panel draws no buttons but the close control (T650, iteration 7).
test("rule 3: a press meant for one item never acts on the next", { skip: "the panel of the round (T650) has no such buttons" }, () => {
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
  p.show(f.item("b"));
  await f.asked[1].opens("B", { isBroken: true });
  assert.deepEqual([p.name(), p.has("failure")], ["b.png", true]);
  assert.equal(f.held, 0);
  p.show(f.item("c")); // never opens
  p.escape();
  assert.deepEqual(p.said, ["close"]);
  p.unmount();
});

test("a file with no picture says why, and a kind with no picture is not opened", async () => {
  for (const [kind, words] of Object.entries({
    unsupported: /no preview/, damaged: /damaged/, tooLarge: /too large/,
    locked: /can’t be read/, outOfTime: /can’t be read/, noRoom: /can’t be read/, failed: /can’t be read/,
  })) {
    const f = files();
    const p = shown(f.item("a"), reader(() => ({ kind })).read);
    await f.asked[0].opens("A");
    assert.match(p.text("failure"), words, kind);
    assert.ok(!p.has("thumbnail") && p.picture() === undefined, kind);
    p.unmount();
  }
  const f = files();
  const p = shown(f.item("film", { kind: "video/mp4" }));
  await act(async () => {});
  assert.ok(p.has("failure"));
  assert.equal(f.asked.length, 0);
  p.unmount();
});

test("a file that changes while it is decoded is decoded once more, from the same open file; the thumbnail stands meanwhile", async () => {
  const f = files();
  const path = join(dir, "changing");
  let p;
  const stood = [];
  const r = reader((n) => {
    stood.push(p.has("thumbnail") && !p.has("picture"));
    if (n === 0) writeFileSync(path, "after, and longer");
  });
  p = shown(f.item("a"), r.read);
  await f.asked[0].opens("before", { path });
  assert.equal(p.picture(), "after, and longer");
  assert.deepEqual(stood, [true, true]);
  assert.equal(r.asked.length, 2);
  assert.equal(r.asked[0].file, r.asked[1].file);
  assert.equal(f.asked.length, 1, "opened once");
  assert.equal(r.held, 1, "the first picture was let go");
  p.unmount();
  assert.equal(r.held, 0);
});

test("a change that keeps the file's length is seen too, and so is one behind a first answer of damaged", async () => {
  for (const first of [undefined, { kind: "damaged" }]) {
    const f = files();
    const path = join(dir, `same-length-${++written}`);
    const r = reader(async (n) => {
      if (n > 0) return undefined;
      // Longer than a file system's clock may stand still.
      await new Promise((done) => setTimeout(done, 20));
      writeFileSync(path, "BBB");
      return first;
    });
    const p = shown(f.item("a"), r.read);
    await f.asked[0].opens("AAA", { path });
    assert.equal(p.picture(), "BBB");
    p.unmount();
  }
});

test("a file that changes both times is given up, until the item has another id", async () => {
  const f = files();
  const path = join(dir, "always-changing");
  let isChanging = true;
  const r = reader(() => { if (isChanging) appendFileSync(path, "more"); });
  const p = shown(f.item("v1"), r.read);
  await f.asked[0].opens("start", { path });
  assert.equal(r.asked.length, 2, "no third time");
  assert.match(p.text("failure"), /can’t be read/);
  assert.ok(!p.has("thumbnail"));
  assert.deepEqual([r.held, f.held], [0, 0]);
  isChanging = false;
  p.show(f.item("v1"));
  assert.equal(f.asked.length, 1);
  p.show(f.item("v2"));
  await f.asked[1].opens("whole", { path });
  assert.equal(p.picture(), "whole");
  p.unmount();
});

test("a picture is released when its showing ends, stepped away from or dismissed; the thumbnail never", async () => {
  const f = files();
  const r = reader();
  let released = 0;
  const thumbnail = { width: 1, height: 1, release: () => { released++; } };
  const p = shown(f.item("a", { thumbnail }), r.read);
  await f.asked[0].opens("A");
  const drawn = p.part("picture").props.image.source.pixels;
  p.show(f.item("a", { thumbnail }));
  assert.ok(drawn.isHeld, "a render of the same item keeps it");
  p.show(f.item("b", { thumbnail }));
  assert.ok(drawn.isHeld, "it stands until the next one's is there");
  await f.asked[1].opens("B");
  assert.ok(!drawn.isHeld);
  assert.equal(r.held, 1);
  p.escape();
  assert.equal(r.held, 0);
  assert.equal(released, 0);
  p.unmount();
});

test("a picture that comes once its showing has ended is released and not shown", async () => {
  const f = files();
  let finish;
  const r = reader((n) => n === 0 ? new Promise((done) => { finish = done; }) : undefined);
  const p = shown(f.item("a"), r.read);
  await f.asked[0].opens("A", { isLong: true });
  await act(async () => { while (!finish) await new Promise(setImmediate); });
  p.show(f.item("b"));
  assert.equal(r.asked[0].signal.aborted, true);
  await act(async () => {
    finish();
    while (f.held) await new Promise(setImmediate);
  });
  assert.equal(p.picture(), undefined);
  assert.equal(r.held, 0);
  p.unmount();
});

test("twenty quick changes: never two helpers that both go on, and the last item is the one shown", async (t) => {
  // The call itself, with programs in the helper's place (packages/pictures/test/standIn.mjs).
  let held = 0;
  globalThis.__kitHost = {
    putPixels() {
      held++;
      let id = 1;
      return { get id() { return id; }, release() { held -= id; id = 0; } };
    },
  };
  t.after(() => { delete globalThis.__kitHost; });
  const note = join(dir, "starts");
  writeFileSync(note, "");
  const requests = [];
  const going = new Set();
  let most = 0;
  const read = async (request) => {
    requests.push(request);
    // Those told to go on: asked for, and their signal has not fired.
    going.add(request);
    most = Math.max(most, [...going].filter(({ signal }) => !signal.aborted).length);
    const result = await m.readWith({ command: [STAND_IN], isInFlatpak: false }, request);
    going.delete(request);
    return result;
  };
  const facts = { protocol: 1, kind: "png", original: { width: 60, height: 40, unit: "pixels" }, pages: 1, page: 1, width: 6, height: 4, color: "srgb" };
  let opened = 0;
  let closed = 0;
  const item = (i) => ({
    id: `n${i}`, name: `${i}.png`, kind: "image/png", thumbnail: THUMBNAIL,
    open: async () => {
      const path = join(dir, `step-${i}`);
      // All but the last take far longer than this test: a helper that is not ended is found.
      writeFileSync(path, JSON.stringify({ note, steps: [...(i < 19 ? [["wait", 60_000]] : []), ["line", { ...facts, original: { width: 100 + i, height: 40, unit: "pixels" } }], ["bytes", 96, i]] }));
      const file = await open(path, "r");
      opened++;
      return { fd: file.fd, close: async () => { closed++; await file.close(); } };
    },
  });
  const p = shown(item(0), read);
  const wait = (ms) => act(async () => { await new Promise((done) => setTimeout(done, ms)); });
  const started = () => readFileSync(note, "utf8").split("\n").filter(Boolean).map((line) => JSON.parse(line).pid);
  for (let i = 1; i < 20; i++) {
    const before = started().length;
    await wait(5);
    // Every third is left until a helper runs, however long this machine takes to start one.
    for (let n = 0; i % 3 === 0 && n < 2000 && started().length === before; n++) await wait(10);
    p.show(item(i));
  }
  for (let i = 0; i < 2000 && !p.has("picture"); i++) await wait(10);
  assert.match(p.text("size"), /119 × 40/);
  assert.equal(p.name(), "19.png");
  assert.equal(most, 1);
  assert.ok(requests.slice(0, -1).every(({ signal }) => signal.aborted));
  for (let i = 0; i < 400 && closed < opened; i++) await wait(10);
  assert.equal(closed, opened, "no file left open");
  const pids = started();
  assert.ok(pids.length > 1, "some had started before they were ended");
  const isRunning = (pid) => { try { return process.kill(pid, 0); } catch { return false; } };
  assert.deepEqual(pids.filter(isRunning), [], "none left");
  assert.equal(held, 1);
  p.unmount();
  assert.equal(held, 0);
});

test("none of the panel's controls takes the focus", () => {
  const p = shown(files().item("a"));
  for (const id of ["close"]) {
    assert.equal(p.part(id).props.focusable, false, id);
  }
  p.unmount();
});

const LETTER = { width: 612, height: 792, unit: "points" };

/** A reader of a PDF of 12 pages; `other(page)` answers in a page's place. */
const pagesReader = (other = () => {}) => async (request) => other(request.page) ?? ({
  kind: "picture", image: { width: 10, height: 10, page: request.page, release() {} }, format: "pdf", original: LETTER, page: request.page, pages: 12,
});
/** The file is looked at and the pages near the view are read, none of it in the test's hands. */
const read = () => act(async () => { for (let i = 0; i < 12; i++) await new Promise((done) => setTimeout(done, 2)); });

test("a PDF: the last item stays until its first page is there, then its pages and where one is", async () => {
  const f = files();
  const pdf = f.item("report", { name: "Report.pdf", kind: "application/pdf", thumbnail: undefined });
  const pictures = reader().read;
  const pages = pagesReader();
  const p = shown(f.item("a"), (request) => (request.formats.includes("pdf") ? pages : pictures)(request));
  await f.asked[0].opens("A");
  p.show(pdf);
  assert.deepEqual([p.name(), p.picture()], ["a.png", "A"]);
  await f.asked[1].opens("PDF", { isLong: true });
  await read();
  assert.equal(p.name(), "Report.pdf");
  assert.equal(p.part("page-1").props["aria-label"], "Report.pdf, page 1 of 12");
  assert.match(p.text("size"), /^Page 1 of 12$/);
  // `abs` is the core's name (crates/core/src/style.rs): one it does not know is ignored without a
  // word, and the pages then lie on one another.
  const tops = [1, 2, 3].map((n) => p.placeOf(`page-${n}`));
  const { tops: [, next] } = m.quickLookPagesSizes("flush", ROOM, LETTER, 12, false, new Map());
  assert.deepEqual(tops, [0, next, 2 * next]);
  // The view is moved to the third page.
  act(() => p.part("pages").props.onScroll({ x: 0, y: 2 * next }));
  await read();
  assert.match(p.text("size"), /^Page 3 of 12$/);
  assert.ok(p.has("page-3"));
  assert.ok(!p.has("page-12"), "far from the view, not mounted");
  // Another item, and back: at the start again, from a file opened again.
  p.show(f.item("b"));
  assert.equal(p.name(), "Report.pdf");
  await f.asked[2].opens("B");
  assert.deepEqual([p.name(), p.picture()], ["b.png", "B"]);
  await read();
  assert.equal(f.held, 0, "the PDF is closed");
  p.show(pdf);
  await f.asked[3].opens("PDF", { isLong: true });
  await read();
  assert.equal(p.name(), "Report.pdf");
  assert.match(p.text("size"), /^Page 1 of 12$/);
  assert.ok(p.has("page-1"));
  assert.equal(p.part("pages").props.initialScroll, "start");
  p.unmount();
});

test("a PDF's thumbnails: a button that says it to the caller, the page in view marked, and none for a file without pages", async () => {
  const f = files();
  const pages = pagesReader();
  const pdf = f.item("report", { name: "Report.pdf", kind: "application/pdf", thumbnail: undefined });
  const p = shown(pdf, (request) => pages(request));
  await f.asked[0].opens("PDF", { isLong: true });
  await read();
  assert.ok(!p.has("thumbnails"));
  assert.equal(p.part("thumbnails-button").props.focusable, false);
  act(() => p.part("thumbnails-button").props.onPress());
  assert.deepEqual(p.said, ["thumbnails"]);
  p.show(pdf);
  await read();
  assert.ok(p.has("thumbnails"));
  assert.equal(p.part("thumbnail-1").props["aria-selected"], true);
  const { tops: [, next] } = m.quickLookPagesSizes("flush", ROOM, LETTER, 12, true, new Map());
  act(() => p.part("pages").props.onScroll({ x: 0, y: 2 * next }));
  assert.deepEqual([1, 3].map((n) => p.part(`thumbnail-${n}`).props["aria-selected"]), [false, true]);
  p.show(f.item("locked", { kind: "application/pdf", thumbnail: undefined }));
  p.unmount();
  const picture = shown(f.item("a"));
  assert.ok(!picture.has("thumbnails-button"));
  picture.unmount();
});

test("a PDF that needs a password, and a page that is damaged", async () => {
  const f = files();
  const locked = shown(f.item("locked", { kind: "application/pdf", thumbnail: undefined }), pagesReader(() => ({ kind: "locked" })));
  await f.asked[0].opens("PDF");
  await read();
  assert.match(locked.text("failure"), /password/);
  assert.equal(f.held, 0);
  locked.unmount();
  // A file that is no good at all is called a PDF, and not a picture.
  for (const [kind, says] of [["damaged", /This PDF is damaged/], ["tooLarge", /This PDF is too large/]]) {
    const bad = shown(f.item(kind, { kind: "application/pdf", thumbnail: undefined }), pagesReader(() => ({ kind })));
    await f.asked.at(-1).opens("PDF");
    await read();
    assert.match(bad.text("failure"), says);
    bad.unmount();
  }
  const p = shown(f.item("torn", { kind: "application/pdf", thumbnail: undefined }), pagesReader((page) => page === 2 ? { kind: "damaged" } : undefined));
  await f.asked.at(-1).opens("PDF", { isLong: true });
  await read();
  assert.match(p.text("page-2"), /damaged/);
  assert.ok(!p.has("failure"), "the others are shown");
  p.unmount();
  await read();
  assert.equal(f.held, 0);
});

test("the pages: which are in view, and the panel's size", () => {
  // Pages of 104 points with a gap of 8 after each, in a view of 200.
  const even = count => Array.from({ length: count + 1 }, (_, n) => n * 112);
  const at = (y, count = 12, height = 200) => Object.values(m.pagesInView(y, height, even(count)));
  assert.deepEqual(at(0), [1, 2, 1]);
  assert.deepEqual(at(112), [2, 3, 2]);
  assert.deepEqual(at(130), [2, 3, 3], "the one most in view");
  assert.deepEqual(at(0, 3, 230), [1, 3, 1], "two whole ones: the first");
  assert.deepEqual(at(98, 3, 230), [1, 3, 3], "and at the end the last");
  assert.deepEqual(at(5000), [12, 12, 12], "past the end, as a scroll that springs back");
  assert.deepEqual(at(-40), [1, 2, 1]);
  // A wide page seen whole is named before a tall one after it, of which more points but less are seen.
  assert.equal(m.pagesInView(0, 900, [0, 398, 1099, 1800]).page, 1);
  const large = { width: 1200, height: 900 };
  const sizes = (look, room, count, hasThumbnails, shapes = new Map()) => m.quickLookPagesSizes(look, room, LETTER, count, hasThumbnails, shapes);
  const one = sizes("flush", large, 12, false);
  assert.deepEqual([one.width, one.tops[1], one.height, one.panel], [520, 681, 862, { width: 520, height: 900 }]);
  assert.deepEqual(sizes("flush", large, 12, true).panel, { width: 624, height: 900 });
  assert.deepEqual(sizes("inset", large, 12, true).panel, { width: 632, height: 900 });
  assert.deepEqual(sizes("inset", large, 1, false), { width: 520, tops: [0, 681], height: 673, panel: { width: 536, height: 719 } }, "one page: no taller than it");
  assert.deepEqual(sizes("flush", { width: 300, height: 328 }, 12, false).panel, { width: 300, height: 328 });
  // A wide page fills the width and is as high as its own shape, with the same gap after it.
  const wide = { width: 792, height: 612 };
  assert.deepEqual(sizes("flush", large, 3, false, new Map([[2, wide]])).tops, [0, 681, 681 + 410, 681 + 410 + 681]);
  assert.equal(sizes("flush", { width: 1200, height: 1400 }, 2, false, new Map([[2, wide]])).height, 673 + 8 + 402, "no room is left under short pages");
  // The view keeps its place in its page when a page above gets its own shape.
  assert.equal(m.keptPlace([0, 681, 1362, 2043], [0, 681, 1091, 1772], 1362 + 100), 1091 + 100);
});

test("a wide page among upright ones: its own height, and the next one 8 points under it", async () => {
  const f = files();
  const wide = { width: 792, height: 612, unit: "points" };
  const pages = pagesReader((page) => page === 2 ? { kind: "picture", image: { width: 10, height: 8, release() {} }, format: "pdf", original: wide, page, pages: 12 } : undefined);
  const item = f.item("report", { name: "Report.pdf", kind: "application/pdf", thumbnail: undefined });
  const p = shown(item, pages);
  await f.asked[0].opens("PDF", { isLong: true });
  await read();
  const { width, tops } = m.quickLookPagesSizes("flush", ROOM, LETTER, 12, false, new Map([[2, wide]]));
  assert.deepEqual([1, 2, 3].map((n) => p.placeOf(`page-${n}`)), tops.slice(0, 3));
  assert.deepEqual([p.part("page-2").props.style.w, p.part("page-2").props.style.h], [width, tops[2] - tops[1] - 8]);
  // Its thumbnail too: as wide as the others, and the next one the same way under it.
  act(() => p.part("thumbnails-button").props.onPress());
  p.show(item);
  await read();
  const places = [1, 2, 3].map((n) => p.placeOf(`thumbnail-${n}`));
  // 72 by 93 points and 72 by 56, each with its mark, number and gap (32).
  assert.deepEqual(places, [0, 93 + 32, 93 + 56 + 64]);
  p.unmount();
});


test("a page key counts from the place asked for, before any scroll is told", async (t) => {
  const scrolled = [];
  t.mock.method(m.native, "scrollTo", (_, x, y) => scrolled.push(y));
  t.mock.method(m.native, "show", () => {});
  const f = files();
  const pages = pagesReader();
  const item = f.item("report", { name: "Report.pdf", kind: "application/pdf", thumbnail: undefined });
  // Elements to scroll: any object stands for one here.
  const p = shown(item, pages, { createNodeMock: () => ({}) });
  await f.asked[0].opens("PDF", { isLong: true });
  await read();
  // The room less 16 points above and below it.
  const sizes = (hasThumbnails) => m.quickLookPagesSizes("flush", { width: ROOM.width, height: ROOM.height - 32 }, LETTER, 12, hasThumbnails, new Map());
  const asked = (...keys) => {
    scrolled.length = 0;
    keys.forEach((key) => p.key(key));
    return scrolled.slice();
  };
  const { tops, height } = sizes(false);
  assert.deepEqual(asked("PageDown", "PageDown"), [tops[1], tops[2]]);
  assert.deepEqual(asked("PageUp", "PageUp"), [tops[1], 0]);
  assert.deepEqual(asked("PageDown", "PageUp"), [tops[1], 0]);
  // At the last page nothing goes further.
  asked(...Array(11).fill("PageDown"));
  assert.deepEqual(asked("PageDown", "PageDown"), [tops[11], tops[11]]);
  assert.deepEqual(asked("PageUp"), [tops[10]]);
  // A page chosen in the thumbnails, and a page key at once.
  act(() => p.part("thumbnails-button").props.onPress());
  p.show(item);
  await read();
  const beside = sizes(true).tops;
  scrolled.length = 0;
  p.press("thumbnail-4");
  p.key("PageDown");
  assert.deepEqual(scrolled, [beside[3], beside[4]]);
  p.unmount();
});

test("a page key asks for no place past the column's end", async (t) => {
  const scrolled = [];
  t.mock.method(m.native, "scrollTo", (_, x, y) => scrolled.push(y));
  t.mock.method(m.native, "show", () => {});
  const f = files();
  // Wide pages, lower than the view: the column ends before the last one reaches its top.
  const wide = { width: 792, height: 612, unit: "points" };
  const pages = pagesReader((page) => ({ kind: "picture", image: { width: 10, height: 8, release() {} }, format: "pdf", original: wide, page, pages: 12 }));
  const p = shown(f.item("report", { name: "Report.pdf", kind: "application/pdf", thumbnail: undefined }), pages, { createNodeMock: () => ({}) });
  await f.asked[0].opens("PDF", { isLong: true });
  await read();
  const { tops, height } = m.quickLookPagesSizes("flush", { width: ROOM.width, height: ROOM.height - 32 }, wide, 12, false, new Map());
  const end = tops[12] - 8 - height;
  assert.ok(end < tops[11]);
  for (let i = 0; i < 12; i++) p.key("PageDown");
  assert.deepEqual(scrolled.slice(-2), [end, end]);
  scrolled.length = 0;
  p.key("PageUp");
  assert.deepEqual(scrolled, [tops[10]]);
  p.unmount();
});
