import assert from "node:assert/strict";
import { fstatSync } from "node:fs";
import { mkdir, mkdtemp, open, rename, rm, stat, writeFile } from "node:fs/promises";
import { basename, dirname, join } from "node:path";
import { after, test } from "node:test";
import { setTimeout as delay } from "node:timers/promises";
import { fileURLToPath, pathToFileURL } from "node:url";
import { build } from "esbuild";
import { styleCompilerEsbuild } from "@rouge-kit/style/plugins";
import { createElement } from "react";
import { act, create } from "react-test-renderer";
import { documentSource } from "../src/documentSource.ts";

// Control the reader and the host holding generated pixels. One case
// uses Kit’s default reader where it cannot start a decoder.
const app = fileURLToPath(new URL("..", import.meta.url));
const root = join(app, "../../build");
await mkdir(root, { recursive: true });
const dir = await mkdtemp(join(root, "preview-"));
after(() => rm(dir, { recursive: true, force: true }));
const bundle = join(dir, "document.mjs");
await build({
  stdin: {
    contents: `
      export { useDocument } from "./src/useDocument.ts";
      export { Preview } from "./src/preview.tsx";
      export { CommandWindow, PreviousPage, NextPage } from "@rouge-kit/commands";
      export { ZoomToFit, ActualSize, ZoomIn, ZoomOut } from "@rouge-kit/commands";
      export { PreviewToolbar } from "./src/previewToolbar.tsx";
      export { PageThumbnails } from "@rouge-kit/components";
      export { decodedImage, fake, Fakes, native, useDisplayScale } from "@rouge-kit/react";
      export { PICTURE_FORMATS } from "@rouge-kit/pictures";
    `,
    resolveDir: app,
  },
  outfile: bundle,
  platform: "node",
  format: "esm",
  bundle: true,
  jsx: "automatic",
  jsxImportSource: "@rouge-kit/react",
  plugins: [
    styleCompilerEsbuild({ css: join(app, "src/app.css"), root: join(app, "src") }),
    // Both the opening read and Kit's page reader call the same public
    // helper. Let each test control when that helper answers.
    {
      name: "generated-pictures",
      setup(bundle) {
        const pictures = JSON.stringify(fileURLToPath(import.meta.resolve("@rouge-kit/pictures")));
        bundle.onResolve({ filter: /^@rouge-kit\/pictures$/ }, ({ path }) => ({ path, namespace: "pictures" }));
        bundle.onLoad({ filter: /.*/, namespace: "pictures" }, () => ({
          contents: `
            export * from ${pictures};
            import { readPicture as real } from ${pictures};
            export const readPicture = request => (globalThis.__kitHost.read ?? real)(request);
          `,
          resolveDir: app,
        }));
      },
    },
  ],
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
});
globalThis.IS_REACT_ACT_ENVIRONMENT = true;
const pixels = [];
globalThis.__kitHost = {
  putPixels(width, height, rgba) {
    assert.equal(rgba.length, width * height * 4);
    const held = { id: pixels.length + 1, releases: 0, release() { this.id = 0; this.releases++; } };
    pixels.push(held);
    return held;
  },
};
const { useDocument, Preview, PreviewToolbar, PageThumbnails, decodedImage, fake, Fakes, native, useDisplayScale, PICTURE_FORMATS,
  CommandWindow, PreviousPage, NextPage, ZoomToFit, ActualSize, ZoomIn, ZoomOut } = await import(pathToFileURL(bundle).href);

async function until(ready) {
  for (let i = 0; i < 500; i++) {
    if (ready()) return;
    await act(async () => { await delay(2); });
  }
  assert.fail("The document request did not settle");
}

function picture(page, pages = 12, width = 1, height = 1) {
  const rgba = new Uint8Array(width * height * 4);
  rgba.set([page, 0, 0, 255]);
  const { image } = decodedImage({ width, height, rgba });
  const pdf = pages > 1;
  const original = pdf ? { width: 612.5, height: 792, unit: "points" } : { width: 864, height: 540, unit: "pixels" };
  return { kind: "picture", image, format: pdf ? "pdf" : "jpeg", original, page, pages };
}

async function fixture(t, useDefaultReader = false) {
  const files = [], calls = [], first = pixels.length;
  const name = join(dir, "sample");
  const second = join(dir, "other");
  await writeFile(name, "generated input");
  await writeFile(second, "other generated input");
  const sourceFor = path => async () => {
    const file = await open(path, "r");
    files.push(file);
    return file;
  };
  const source = sourceFor(name);
  const otherSource = sourceFor(second);
  const read = request => {
    const call = Promise.withResolvers();
    calls.push({ ...request, ...call });
    return call.promise;
  };
  function viewer() {
    let tree;
    const history = [];
    function Probe({ open, page, size, window }) {
      history.push(useDocument(open, page, size, useDefaultReader ? undefined : read, 0, window));
      return null;
    }
    const close = async () => {
      if (tree) await act(() => tree.unmount());
      tree = undefined;
    };
    t.after(close);
    return {
      history, close, get current() { return history.at(-1); },
      show: (page, open = source, size = { width: 420, height: 600 }, window) => act(() => {
        const element = createElement(Probe, { open, page, size, window });
        if (tree) tree.update(element);
        else tree = create(element);
      }),
    };
  }
  const view = viewer();
  t.after(async () => {
    for (const call of calls) call.resolve({ kind: "canceled" });
    await until(() => files.every(file => file.fd === -1));
    await view.close();
    for (const held of pixels.slice(first)) assert.equal(held.releases, 1);
  });
  return { files, calls, name, source, otherSource, viewer, view };
}

test("load one requested page, retaining its result and dimensions only until the selection changes", async t => {
  const { view, calls, files, source } = await fixture(t);
  await view.show(3);
  await until(() => calls.length === 1);
  const [call] = calls;
  assert.equal(call.file, files[0]);
  assert.equal(call.isBackground, false);
  assert.equal(call.fit, "contain");
  assert.equal(call.page, 3);
  assert.deepEqual(call.size, { width: 420, height: 600 });
  assert.equal(call.formats, PICTURE_FORMATS);
  const page = picture(3);
  call.resolve(page);
  await until(() => view.current === page);
  assert.equal(files[0].fd, -1);
  await view.show(3);
  assert.equal(view.current, page);
  assert.equal(pixels.at(-1).releases, 0);
  await view.show(3, source, { width: 840, height: 1200 });
  assert.deepEqual(view.current, { kind: "loading" });
  assert.equal(pixels.at(-1).releases, 1);
  await until(() => calls.length === 2);
  assert.deepEqual(calls[1].size, { width: 840, height: 1200 });
  calls[1].resolve({ kind: "noSuchPage", pages: 2 });
  await until(() => view.current.kind === "noSuchPage");
  assert.equal(view.current.pages, 2);
});

test("the default Kit reader returns unsupported without a decoder", {
  skip: process.platform === "linux" ? "Linux can start the picture helper" : false,
}, async t => {
  const { view, calls, files } = await fixture(t, true);
  await view.show(1);
  await until(() => view.current.kind !== "loading");
  assert.deepEqual(view.current, { kind: "unsupported" });
  assert.equal(calls.length, 0);
  assert.equal(files.length, 1);
  assert.equal(files[0].fd, -1);
});

test("noRoom is distinct from a file error and a later page can still load", async t => {
  const { view, calls, files } = await fixture(t);
  await view.show(1);
  await until(() => calls.length === 1);
  const first = picture(1);
  calls[0].resolve(first);
  await until(() => view.current === first);
  await view.show(2);
  await until(() => calls.length === 2);
  assert.equal(pixels.at(-1).releases, 1);
  calls[1].resolve({ kind: "noRoom" });
  await until(() => view.current.kind !== "loading");
  assert.deepEqual(view.current, { kind: "noRoom", recovery: { pages: 12, isPDF: true } });
  assert.equal(files[1].fd, -1);
  await view.show(2);
  assert.equal(files.length, 2);
  await view.show(3);
  await until(() => calls.length === 3);
  assert.equal(calls[2].page, 3);
  const third = picture(3);
  calls[2].resolve(third);
  await until(() => view.current === third);
});

test("canceled pages cannot replace the current unsupported result", async t => {
  const { view, calls, files } = await fixture(t);
  await view.show(1);
  await until(() => calls.length === 1);
  await view.show(2);
  await until(() => calls.length === 2);
  assert.equal(calls[0].signal.aborted, true);
  assert.notEqual(files[0].fd, -1);
  calls[1].resolve({ kind: "unsupported" });
  await until(() => view.current.kind === "unsupported");
  calls[0].resolve(picture(1));
  await until(() => files[0].fd === -1 && pixels.at(-1).releases === 1);
  assert.deepEqual(view.current, { kind: "unsupported" });
  assert.equal(view.history.some(item => item.kind === "picture"), false);
});

test("a late success from the previous document never appears under the new name", async t => {
  const { view, calls, files, otherSource } = await fixture(t);
  await view.show(1);
  await until(() => calls.length === 1);
  await view.show(1, otherSource);
  await until(() => calls.length === 2);
  assert.equal(calls[0].signal.aborted, true);
  assert.notEqual(files[0].fd, -1);
  const image = picture(1, 1);
  calls[1].resolve(image);
  await until(() => view.current === image);
  const late = picture(1);
  calls[0].resolve(late);
  await until(() => pixels.at(-1).releases === 1);
  assert.equal(view.history.includes(late), false);
  assert.equal(view.current, image);
  assert.equal(pixels.at(-2).releases, 0);
});

test("returning to the same page starts a fresh request and drops the abandoned page", async t => {
  const { view, calls, otherSource, files } = await fixture(t);
  await view.show(1);
  await until(() => calls.length === 1);
  await view.show(1, otherSource);
  await until(() => calls.length === 2);
  await view.show(2);
  await view.show(1);
  assert.equal(files.length, 2);
  for (const call of calls) assert.equal(call.signal.aborted, true);
  const first = picture(1);
  calls[0].resolve(first);
  await until(() => calls.length === 3);
  assert.equal(calls[2].page, 1);
  assert.deepEqual(view.current, { kind: "loading" });
  calls[1].resolve({ kind: "damaged" });
  const current = picture(1, 4);
  calls[2].resolve(current);
  await until(() => view.current === current);
  assert.equal(view.history.includes(first), false);
  assert.equal(view.history.some(result => result.kind === "damaged"), false);
});

test("rapid page turns replace pending work for this window only", async t => {
  const { view, viewer, files, calls } = await fixture(t);
  const other = viewer();
  await view.show(1);
  await until(() => calls.length === 1);
  await other.show(2);
  await until(() => calls.length === 2);
  for (const page of [2, 3, 1, 4, 5]) await view.show(page);
  assert.equal(files.length, 2);
  assert.equal(calls[1].signal.aborted, false);
  calls[0].resolve({ kind: "canceled" });
  await until(() => calls.length === 3);
  assert.deepEqual(calls.map(call => call.page), [1, 2, 5]);
  const a = picture(5), b = picture(2);
  calls[2].resolve(a);
  calls[1].resolve(b);
  await until(() => view.current === a && other.current === b);
  await other.close();
});

test("a portrait PDF sizes the window before drawing and a wide page keeps that size", async t => {
  const { view, source, calls } = await fixture(t);
  const window = { fit: undefined };
  await view.show(1, source, undefined, window);
  await until(() => calls.length === 1);
  const original = { width: 600, height: 840, unit: "points" };
  const contentSize = { width: 520, height: 728, isProportional: true };
  await act(() => calls[0].onFacts({ format: "pdf", page: 1, pages: 2, original }));
  assert.deepEqual(view.current, { kind: "loading", contentSize });
  calls[0].resolve({ ...picture(1, 2), original });
  await until(() => view.current.kind === "picture");
  assert.deepEqual(view.current.contentSize, contentSize);
  await view.show(2, source, undefined, window);
  await until(() => calls.length === 2);
  assert.deepEqual(view.current, { kind: "loading", contentSize });
  assert.equal(calls[1].onFacts, undefined);
  const wide = { width: 840, height: 600, unit: "points" };
  calls[1].resolve({ ...picture(2, 2), original: wide });
  await until(() => view.current.page === 2);
  assert.deepEqual(view.current.original, wide);
  assert.deepEqual(view.current.contentSize, contentSize);
});

test("without early facts a landscape PDF opens at the first page's proportions", async t => {
  const { view, source, calls } = await fixture(t);
  await view.show(1, source, undefined, { fit: undefined });
  await until(() => calls.length === 1);
  const original = { width: 840, height: 600, unit: "points" };
  calls[0].resolve({ ...picture(1), original });
  await until(() => view.current.kind === "picture");
  assert.deepEqual(view.current.contentSize, { width: 728, height: 520, isProportional: true });
});

test("early window measurements leave the PDF opening read alive until handoff", async t => {
  const { view, calls, source } = await fixture(t);
  const initial = { width: 600, height: 840 };
  const original = { width: 600, height: 840, unit: "points" };
  await view.show(undefined, source, initial, { fit: undefined });
  await until(() => calls.length === 1);
  await act(() => calls[0].onFacts({ format: "pdf", page: 1, pages: 2, original }));
  await view.show(undefined, source, initial, { fit: { width: 1040, height: 1456 } });
  assert.equal(calls[0].signal.aborted, false);
  const page = { ...pdfPicture(1, 2), original };
  calls[0].resolve(page);
  await until(() => view.current.kind === "pdf");
  assert.deepEqual(view.current.contentSize, { width: 520, height: 728, isProportional: true });
  assert.equal(view.current.first, page.image);
  await act(() => view.current.onReady());
  assert.equal(view.current.first, undefined);
  assert.equal(pixels.at(-1).releases, 1);
  await view.show(undefined, source, initial, { fit: { width: 1440, height: 1880 } });
  assert.equal(calls.length, 1);
});

test("the window limit does not cap detail or size the next page's read", async t => {
  const { view, source, calls } = await fixture(t);
  const original = { width: 600, height: 840, unit: "points" };
  const initial = { width: 600, height: 840 };
  const fit = { width: 1040, height: 1456 };
  await view.show(1, source, initial, { fit: undefined });
  await until(() => calls.length === 1);
  await act(() => calls[0].onFacts({ format: "pdf", page: 1, pages: 2, original }));
  await view.show(1, source, initial, { fit });
  assert.equal(calls[0].signal.aborted, true);
  calls[0].resolve({ kind: "canceled" });
  await until(() => calls.length === 2);
  assert.deepEqual(calls[1].size, fit);
  assert.equal(calls[1].onFacts, undefined);
  calls[1].resolve({ ...picture(1, 2, fit.width, fit.height), original });
  await until(() => view.current.kind === "picture");
  assert.deepEqual(view.current.contentSize, { width: 520, height: 728, isProportional: true });
  await view.show(2, source, initial, { fit });
  await until(() => calls.length === 3);
  assert.deepEqual(calls[2].size, initial);
  assert.equal(calls[2].signal.aborted, false);
});

test("a picture sizes the window from its own first bytes, before any answer of the reader", async t => {
  const { view, source, calls, name } = await fixture(t);
  // A PNG of 300 by 200, as far as its header.
  const header = Buffer.from("89504e470d0a1a0a0000000d494844520000012c000000c80802000000", "hex");
  await writeFile(name, header);
  await view.show(undefined, source, { width: 864, height: 540 }, { fit: undefined });
  await until(() => calls.length === 1);
  // The reader has neither told the facts nor answered: on a busy machine both come after the
  // window is shown (T3150).
  assert.deepEqual(view.current, { kind: "loading", contentSize: { width: 300, height: 200, isProportional: true } });
  assert.equal(calls[0].onFacts, undefined);
  calls[0].resolve({ ...picture(1, 1), original: { width: 300, height: 200, unit: "pixels" } });
  await until(() => view.current.kind === "picture");
  assert.deepEqual(view.current.contentSize, { width: 300, height: 200, isProportional: true });
});

test("canceled or mismatched facts cannot size a new document", async t => {
  const { view, source, otherSource, calls } = await fixture(t);
  const window = { fit: undefined };
  const facts = { format: "pdf", page: 1, pages: 2, original: { width: 410, height: 550, unit: "points" } };
  await view.show(1, source, undefined, window);
  await until(() => calls.length === 1);
  await act(() => calls[0].onFacts({ ...facts, page: 2 }));
  assert.equal(view.current.contentSize, undefined);
  await act(() => calls[0].onFacts(facts));
  assert.deepEqual(view.current.contentSize, { width: 410, height: 550, isProportional: true });
  await view.show(1, otherSource, undefined, window);
  assert.equal(calls[0].signal.aborted, true);
  assert.deepEqual(view.current, { kind: "loading" });
  calls[0].resolve(picture(1));
  await until(() => calls.length === 2);
  const image = picture(1, 1);
  calls[1].resolve(image);
  await until(() => view.current.kind === "picture");
  await act(() => calls[0].onFacts(facts));
  assert.deepEqual(view.current.contentSize, { width: 864, height: 540, isProportional: true });
});

test("a fitted resize waiting for its canceled read leaves room for another document", async t => {
  const { view, viewer, source, otherSource, calls, files } = await fixture(t);
  const other = viewer();
  const openOther = t.mock.fn(otherSource);
  const initial = { width: 216, height: 135 };
  const fit = { width: 648, height: 405 };
  await view.show(1, source, initial, { fit: undefined });
  await until(() => calls.length === 1);
  const [first] = calls;
  await act(() => first.onFacts({
    format: "jpeg", page: 1, pages: 1, original: { width: 864, height: 540, unit: "pixels" },
  }));
  await view.show(1, source, initial, { fit: { width: 432, height: 270 } });
  await view.show(1, source, initial, { fit });
  assert.equal(first.signal.aborted, true);
  try {
    await other.show(1, openOther, initial, { fit: undefined });
    assert.equal(openOther.mock.callCount(), 1, "the other document should open while the canceled read is held");
    await until(() => calls.length === 2);
    const second = picture(1, 1);
    calls[1].resolve(second);
    await until(() => other.current.image === second.image);
    assert.equal(files.length, 2);
    assert.notEqual(first.file.fd, -1);
    assert.equal(calls[1].file.fd, -1);
  } finally {
    await other.close();
  }
  assert.equal(pixels.at(-1).releases, 1);
  first.resolve(picture(1, 1));
  await until(() => calls.length === 3);
  assert.equal(first.file.fd, -1);
  assert.equal(pixels.at(-1).releases, 1);
  assert.deepEqual(calls[2].size, fit);
  const latest = picture(1, 1);
  calls[2].resolve(latest);
  await until(() => view.current.image === latest.image);
  assert.equal(files.length, 3);
});

test("closing during a read keeps the borrowed file until the helper settles", async t => {
  const { view, calls, files } = await fixture(t);
  await view.show(1);
  await until(() => calls.length === 1);
  await view.close();
  assert.equal(calls[0].signal.aborted, true);
  assert.notEqual(files[0].fd, -1);
  calls[0].resolve(picture(1));
  await until(() => pixels.at(-1).releases === 1);
  assert.equal(view.history.some(result => result.kind === "picture"), false);
});

test("an open that finishes after close never reaches the decoder", async t => {
  const { view, calls, source } = await fixture(t);
  const pending = Promise.withResolvers();
  await view.show(1, () => pending.promise);
  await view.close();
  const file = await source();
  pending.resolve(file);
  await until(() => file.fd === -1);
  assert.equal(calls.length, 0);
});

test("a mismatched page and a rejected reader never escape to the view", async t => {
  const { view, calls } = await fixture(t);
  await view.show(2);
  await until(() => calls.length === 1);
  calls[0].resolve(picture(1));
  await until(() => view.current.kind === "failed");
  await view.show(3);
  await until(() => calls.length === 2);
  calls[1].reject(new Error("private detail"));
  await until(() => view.current.kind === "failed");
  assert.deepEqual(view.current, { kind: "failed" });
});

test("an in-place edit during a decode discards the picture", async t => {
  const { view, calls, name } = await fixture(t);
  await view.show(1);
  await until(() => calls.length === 1);
  await writeFile(name, "different generated input");
  calls[0].resolve(picture(1));
  await until(() => view.current.kind === "failed");
});

test("a file error carries no prior page or raw error detail", async t => {
  const { view, calls } = await fixture(t);
  await view.show(1);
  await until(() => calls.length === 1);
  calls[0].resolve(picture(1));
  await until(() => view.current.kind === "picture");
  for (const kind of ["locked", "damaged", "unsupported", "tooLarge", "outOfTime", "failed", "canceled"]) {
    const i = calls.length;
    await view.show(i + 1);
    assert.deepEqual(view.current, { kind: "loading" });
    await until(() => calls.length > i);
    calls[i].resolve({ kind });
    await until(() => view.current.kind === kind);
    assert.deepEqual(view.current, { kind });
  }
  await view.show(1, async () => { throw Object.assign(new Error("missing file"), { code: "ENOENT" }); });
  await until(() => view.current.kind === "missing");
  await view.show(1, async () => { throw new Error("private detail"); });
  await until(() => view.current.kind === "failed");
  assert.deepEqual(view.current, { kind: "failed" });
});

// Keep Kit's byte conversion and file ownership. Only the native host is
// replaced. It accepts exactly the named generated fixtures.
async function generatedFiles(t, paths, hold) {
  const allowed = new Map();
  for (const path of paths) {
    const { ino } = await stat(dirname(path), { bigint: true });
    allowed.set(ino, path);
  }
  const calls = [];
  const host = globalThis.__kitHost;
  host.openRegularFile = async (directory, bytes) => {
    const path = allowed.get(fstatSync(directory, { bigint: true }).ino);
    assert.ok(path);
    assert.deepEqual(Buffer.from(bytes), Buffer.from(basename(path)));
    const file = await open(path, "r");
    const facts = await file.stat({ bigint: true });
    const close = t.mock.fn(() => file.close());
    const call = { file, close, path };
    calls.push(call);
    await hold?.(calls.length);
    return { get fd() { return file.fd; }, facts, close };
  };
  t.after(() => {
    delete host.openRegularFile;
    for (const { file, close } of calls) {
      assert.equal(close.mock.callCount(), 1);
      assert.equal(file.fd, -1);
    }
  });
  return calls;
}

test("a file is shown when its facts read its inode number otherwise than Node does", async t => {
  const { view, calls } = await fixture(t);
  const path = join(dir, "high-inode.png");
  await writeFile(path, "generated fixture");
  await view.show(1, async () => {
    const file = await open(path, "r");
    const facts = await file.stat({ bigint: true });
    return { get fd() { return file.fd; }, close: () => file.close(), facts: { ...facts, ino: facts.ino + (1n << 64n) } };
  });
  await until(() => calls.length === 1);
  calls[0].resolve(picture(1));
  await until(() => view.current.kind === "picture");
});

test("two documents keep their own page identity through a same-name replacement and close", async t => {
  const { view, viewer, calls } = await fixture(t);
  const second = viewer();
  const name = "Été #1 %25.pdf";
  const paths = ["one", "two"].map(id => join(dir, "doc", id, name));
  for (const path of paths) {
    await mkdir(dirname(path), { recursive: true });
    await writeFile(path, "generated fixture");
  }
  const files = await generatedFiles(t, paths);
  const [left, right] = paths.map(documentSource);
  await view.show(1, left);
  await second.show(1, right);
  await until(() => calls.length === 2);
  assert.deepEqual(files.map(f => f.path).sort(), paths);
  for (const call of calls) call.resolve(picture(1));
  await until(() => view.current.kind === "picture" && second.current.kind === "picture");
  await view.show(2, left);
  await until(() => calls.length === 3);
  calls[2].resolve(picture(2));
  await until(() => view.current.page === 2);
  const fresh = join(dir, "replacement");
  await writeFile(fresh, "generated fixture");
  await rename(fresh, paths[0]);
  await view.show(3, left);
  await until(() => view.current.kind === "failed");
  assert.equal(calls.length, 3);
  assert.equal(second.current.page, 1);
  await second.show(2, right);
  await until(() => calls.length === 4);
  await second.close();
  assert.equal(calls[3].signal.aborted, true);
  assert.ok(calls[3].file.fd >= 0);
  calls[3].resolve(picture(2));
  await until(() => files.length === 5 && files.every(f => f.file.fd === -1));
  assert.equal(second.history.some(result => result.page === 2), false);
  assert.equal(pixels.at(-1).releases, 1);
});

test("two early opens agree on one version and a cancelled open cannot choose it", async t => {
  const folder = await mkdtemp(join(dir, "overlap-"));
  const path = join(folder, "Image.jpg");
  await writeFile(path, "original");
  const held = new Map();
  const files = await generatedFiles(t, [path], n => held.get(n)?.promise);
  const live = new AbortController().signal;
  for (const cancel of [true, false]) {
    const source = documentSource(path);
    const start = files.length;
    const gate = Promise.withResolvers();
    held.set(start + 1, gate);
    const abandoned = new AbortController();
    const first = source(abandoned.signal);
    await until(() => files.length === start + 1);
    const next = join(folder, "replacement");
    await writeFile(next, "new file");
    await rename(next, path);
    if (cancel) {
      abandoned.abort();
      gate.resolve();
      await assert.rejects(first, { name: "AbortError" });
    }
    const shown = await source(live);
    if (!cancel) {
      gate.resolve();
      await assert.rejects(first, /Changed document/);
    }
    assert.equal(files[start].file.fd, -1);
    await shown.close();
    const again = await source(live);
    assert.equal(again.facts.ino, shown.facts.ino);
    await again.close();
  }
  assert.equal(files.length, 6);
});

test("an unavailable document, an invalid path and cancellation never fall back to another name", async () => {
  const live = new AbortController().signal;
  const path = join(dir, "literal %2F #.pdf");
  const calls = [];
  const host = globalThis.__kitHost;
  host.openRegularFile = async (_, bytes) => {
    calls.push(Buffer.from(bytes).toString());
    return { kind: "missing" };
  };
  try {
    for (const invalid of [Uint8Array.of(47, 0, 255), Buffer.from("relative"), dir + "/../x", dir + "/./x", dir + "//x", "relative.pdf", dir + "/", dir + "/.", path + "\0", path + "\ud800"]) {
      await assert.rejects(documentSource(invalid)(live));
    }
    await assert.rejects(documentSource(path)(AbortSignal.abort()), { name: "AbortError" });
    assert.deepEqual(calls, []);
    await assert.rejects(documentSource(path)(live));
    assert.deepEqual(calls, ["literal %2F #.pdf"]);
  } finally {
    delete host.openRegularFile;
  }
});

// Keep Preview's controls, source and controller. Replace only the native
// open above and the call that would start the confined helper.
async function displayed(t) {
  const path = join(await mkdtemp(join(dir, "display-")), "Été #1 %25");
  await writeFile(path, "generated");
  const other = join(await mkdtemp(join(dir, "display-")), basename(path));
  await writeFile(other, "other generated document");
  const calls = [];
  function read(request) {
    const call = Promise.withResolvers();
    calls.push({ ...request, ...call });
    return call.promise;
  }
  const first = pixels.length;
  globalThis.__kitHost.read = read;
  let density = 1;
  const fakes = [fake(useDisplayScale, () => density)];
  let tree;
  // Let ZoomView itself process repeated commands. Hold native motion
  // until settle delivers the final scale, just as after a pinch or pan.
  const zooms = [], moves = [];
  let host;
  const scroll = () => tree.root.find(node => typeof node.type === "string" && node.props.zoomable).props;
  t.mock.method(native, "zoom", node => node);
  t.mock.method(native, "zoomTo", (node, zoom) => {
    node.sent++;
    zooms.push(zoom);
  });
  t.mock.method(native, "zoomMove", (node, to, isAnimated) => {
    assert.equal(node, host);
    moves.push({ to, isAnimated });
  });
  const createNodeMock = node => {
    if (!node.props.zoomable) return null;
    const { zoom } = node.props.zoomable;
    host = { zoom, scale: typeof zoom === "number" ? zoom : 1, fit: 1, fitWidth: 1, sent: 0, commands: 0 };
    return host;
  };
  t.after(async () => {
    await act(() => tree?.unmount());
    delete globalThis.__kitHost.read;
    for (const call of calls) call.resolve({ kind: "canceled" });
    await until(() => files.every(({ file }) => file.fd === -1));
    for (const held of pixels.slice(first)) assert.equal(held.releases, 1);
  });
  const files = await generatedFiles(t, [path, other]);
  return {
    calls,
    path, other,
    show(displayScale, width, height, selected = path) {
      density = displayScale;
      return act(() => {
        const element = createElement(Fakes, { fakes }, createElement(Preview, {
          path: selected, contentSize: { width, height }, displayScale, testID: "preview",
        }));
        if (tree) tree.update(element);
        else tree = create(element, { createNodeMock });
      });
    },
    zooms, moves,
    viewport: () => scroll().zoomable,
    host: () => host,
    sidebar: () => tree.root.findAllByType(PageThumbnails)[0]?.props,
    move: (y, height) => act(() => scroll().onZoomMoved([0, y, 612, height])),
    settle: (zoom, scale = zoom, center = [0, 0], visible = [0, 0, 1, 1]) => act(() => {
      if (zoom === "fit") host.fit = scale;
      if (zoom === "fit-width") host.fitWidth = scale;
      Object.assign(host, { zoom, scale, commands: host.sent });
      scroll().onZoomSettled({ zoom, scale, center, visible });
    }),
    registry: () => tree.root.findByType(CommandWindow).props.registry,
    key: (key, modified = true) => act(() => {
      const { registry } = tree.root.findByType(CommandWindow).props;
      assert.equal(registry.key({ key, cmd: modified, ctrl: modified && registry.platform === "other", alt: false, shift: key === "+" }), true);
    }),
    toolbar: () => tree.root.findAllByType(PreviewToolbar)[0]?.props,
    command: command => act(() => { assert.equal(tree.root.findByType(CommandWindow).props.registry.invoke(command), true); }),
    enabled: command => tree.root.findByType(CommandWindow).props.registry.stateOf(command).isEnabled,
    image: page => tree.root.findAllByType("image").find(node => page === undefined
      ? node.props.testID?.startsWith("preview-page-") : node.props.testID === `preview-page-${page}`)?.props,
    pageText: page => tree.root.find(node => typeof node.type === "string" && node.props.testID === `preview-page-${page}`)
      .findAll(node => node.children.some(child => typeof child === "string")).at(-1)?.children.join(""),
    has: testID => tree.root.findAllByProps({ testID }).length > 0,
    failed: () => tree.root.findAllByProps({ role: "alert" }).length > 0,
  };
}

test("an image pixel takes one point at 100% regardless of density or decoded size", async t => {
  const view = await displayed(t);
  for (const density of [1, 2]) {
    await view.show(density, 864, 540);
    await until(() => view.calls.length === density);
    const request = view.calls.at(-1);
    assert.deepEqual(request.size, { width: 864 * density, height: 540 * density });
    assert.equal(view.image(), undefined);
    const result = picture(1, 1);
    request.resolve(result);
    await until(() => view.image());
    assert.equal(view.image().image.source.pixels, result.image);
    assert.equal(view.toolbar().scale, 1);
    assert.deepEqual(view.viewport().size, [864, 540]);
    assert.equal(view.viewport().zoom, 1);
  }
});

test("a mutable byte selection stays distinct from literal replacement text on every open", async () => {
  const prefix = Buffer.from(dir + "/");
  const raw = Buffer.concat([prefix, Uint8Array.of(255)]);
  const exact = documentSource(raw);
  const replacement = documentSource(dir + "/�");
  raw.fill(0);
  const names = [];
  globalThis.__kitHost.openRegularFile = async (directory, name) => {
    assert.ok(fstatSync(directory).isDirectory());
    names.push(Buffer.from(name));
    return { kind: "missing" };
  };
  try {
    assert.equal(exact.displayName, undefined);
    assert.equal(replacement.displayName, "�");
    for (const open of [exact, replacement, exact]) {
      await assert.rejects(open(new AbortController().signal), /Unavailable document/);
    }
    assert.deepEqual(names, [Buffer.of(255), Buffer.from("�"), Buffer.of(255)]);
  } finally {
    delete globalThis.__kitHost.openRegularFile;
  }
});

test("center a small image at actual size, fit an oversized image and request its proper zoom density", async t => {
  const view = await displayed(t);
  await view.show(1.5, 484, 268);
  await until(() => view.calls.length === 1);
  const small = picture(1, 1);
  small.original = { width: 320, height: 200, unit: "pixels" };
  view.calls[0].resolve(small);
  await until(() => view.image());
  assert.equal(view.toolbar().scale, 1);
  assert.deepEqual(view.viewport().size, [320, 200]);
  assert.equal(view.viewport().starts, "center");

  await view.show(1.5, 240, 150);
  await until(() => view.calls.length === 2);
  const resized = picture(1, 1, 320, 200);
  resized.original = small.original;
  view.calls[1].resolve(resized);
  await until(() => view.image());
  assert.equal(view.toolbar().scale, undefined);
  await view.settle("fit", 0.75);
  await view.command(ZoomIn);
  assert.deepEqual(view.zooms, [1]);
  await view.settle(1);
  // The current display box already covers every original raster pixel.
  assert.equal(view.calls.length, 2);
  assert.equal(view.toolbar().scale, 1);
});

test("the View menu and shortcuts step from the pending target without reading during motion", async t => {
  const view = await displayed(t);
  await view.show(1, 432, 270);
  await until(() => view.calls.length === 1);
  const first = picture(1, 1, 432, 270);
  view.calls[0].resolve(first);
  await until(() => view.image());
  await view.settle("fit", 0.5);
  const [menu] = view.registry().resolveMenuBar();
  assert.equal(String(menu.title), "View");
  assert.deepEqual(menu.items.map(item => item.id), [ZoomIn.id, ZoomOut.id, undefined, ActualSize.id, ZoomToFit.id]);
  await view.key("+");
  await view.key("=");
  await view.key("0");
  await view.key("-");
  await view.key("9");
  assert.deepEqual(view.zooms, [0.67, 0.75, 1, 0.75, "fit"]);
  await view.settle("fit", 0.5);
  await view.settle(Math.fround(0.33));
  await view.key("-");
  assert.equal(view.zooms.at(-1), 0.25);
  await view.settle(0.1);
  assert.equal(view.enabled(ZoomOut), false);
  await view.key("+");
  assert.equal(view.enabled(ZoomOut), true);
  await view.settle(0.1);
  assert.equal(view.enabled(ZoomOut), false);
  assert.equal(view.calls.length, 1);
  assert.equal(view.image().image.source.pixels, first.image);
});

test("a settled enlargement reads once, a pan does not, and shrinking retires a superseded read", async t => {
  const view = await displayed(t);
  await view.show(1, 432, 270);
  await until(() => view.calls.length === 1);
  const first = picture(1, 1, 432, 270);
  const held = pixels.at(-1);
  view.calls[0].resolve(first);
  await until(() => view.image());
  await view.settle("fit", 0.5);
  await view.settle(1);
  await until(() => view.calls.length === 2);
  assert.deepEqual(view.calls[1].size, { width: 864, height: 540 });
  await view.settle(1, 1, [600, 350]);
  await view.settle(0.75);
  assert.equal(view.calls[1].signal.aborted, false);
  await view.settle("fit", 0.5);
  assert.equal(view.calls[1].signal.aborted, true);
  view.calls[1].resolve({ kind: "noRoom" });
  await until(() => view.calls[1].file.fd === -1);
  assert.equal(view.calls.length, 2);
  assert.equal(view.image().image.source.pixels, first.image);
  assert.equal(held.releases, 0);

  await view.settle(1);
  await until(() => view.calls.length === 3);
  const sharp = picture(1, 1, 864, 540);
  view.calls[2].resolve(sharp);
  await until(() => view.image()?.image.source.pixels === sharp.image);
  assert.equal(held.releases, 1);
  await view.settle(2);
  await view.settle(2, 2, [400, 220]);
  await view.settle(3);
  assert.equal(view.enabled(ZoomIn), false);
  assert.equal(view.calls.length, 3);
});

function pdfPicture(page, pages = 3) {
  return { ...picture(page, pages), format: "pdf", original: { width: 612.5, height: 792, unit: "points" } };
}

async function pdf(t, count = 3) {
  const view = await displayed(t);
  await view.show(1, 700, 560);
  await until(() => view.calls.length === 1);
  const first = pdfPicture(1, count);
  const held = pixels.at(-1);
  view.calls[0].resolve(first);
  await until(() => view.calls.length === 2);
  assert.deepEqual(view.calls[1].formats, ["pdf"]);
  assert.equal(view.calls[1].page, 1);
  assert.equal(view.calls[0].file.fd, -1);
  assert.equal(view.image(1).image.source.pixels, first.image);
  assert.equal(held.releases, 0);
  const page = pdfPicture(1, count);
  view.calls[1].resolve(page);
  await until(() => view.image(1)?.image.source.pixels === page.image);
  assert.equal(held.releases, 1);
  return view;
}

test("a single PDF page fills the width without navigation, including after a change of display", async t => {
  const view = await pdf(t, 1);
  const first = view.image(1).image.source.pixels;
  assert.equal(view.has("preview-toolbar-sidebar"), false);
  assert.equal(view.enabled(PreviousPage), false);
  assert.equal(view.enabled(NextPage), false);
  assert.deepEqual(view.viewport().size, [612.5, 792]);
  await view.settle("fit-width", 1);
  await view.show(2, 700, 560);
  await until(() => view.calls.length === 3);
  assert.equal(view.image(1).image.source.pixels, first);
  assert.equal(view.viewport().zoom, "fit-width");
  assert.deepEqual(view.calls[2].size, { width: 1225, height: 1584 });
  const sharp = pdfPicture(1, 1);
  view.calls[2].resolve(sharp);
  await until(() => view.image(1)?.image.source.pixels === sharp.image);
  await view.command(ZoomIn);
  assert.deepEqual(view.zooms, [1.25]);
  assert.equal(view.calls.length, 3);
  await view.settle(1.25);
  await until(() => view.calls.length === 4);
  assert.deepEqual(view.calls[3].size, { width: 1531, height: 1980 });
  assert.equal(view.image(1).image.source.pixels, sharp.image);
  await view.command(ZoomToFit);
  assert.equal(view.zooms.at(-1), "fit-width");
  await view.settle("fit-width", 1);
  assert.equal(view.calls[3].signal.aborted, true);
  view.calls[3].resolve({ kind: "canceled" });
  assert.equal(view.image(1).image.source.pixels, sharp.image);
});

test("one column scrolls across mixed pages, follows a resize and moves from keys or a thumbnail at the same zoom", async t => {
  const view = await pdf(t);
  const host = view.host();
  assert.equal(view.viewport().starts, "top");
  assert.equal(view.viewport().inset, 0);
  assert.equal(view.viewport().zoom, "fit-width");
  assert.deepEqual(view.viewport().parts, [0, 800, 1600, 2400]);
  assert.equal(view.has("preview-toolbar-next"), false);
  assert.equal(view.has("preview-toolbar-previous"), false);
  assert.equal(view.has("preview-toolbar-sidebar"), true);
  assert.equal(view.sidebar(), undefined);
  await until(() => view.calls.length === 3);
  assert.equal(view.calls[2].page, 2);
  assert.equal(view.calls[2].file, view.calls[1].file);
  const wide = { ...pdfPicture(2), original: { width: 840, height: 600, unit: "points" } };
  view.calls[2].resolve(wide);
  await until(() => view.calls.length === 4);
  assert.deepEqual(view.viewport().parts, [0, 800, 1246, 2046]);
  assert.deepEqual(view.viewport().size, [612.5, 2038]);
  view.calls[3].resolve(pdfPicture(3));
  await view.move(620, 500);
  assert.equal(view.toolbar().page, 2);
  assert.equal(view.image(2).image.source.pixels, wide.image);
  await view.settle("fit-width", 1, [306, 870], [0, 620, 612, 500]);
  assert.equal(view.toolbar().scale, undefined);
  await view.show(1, 660, 530);
  assert.equal(view.host(), host);
  assert.equal(view.toolbar().page, 2);
  await act(() => view.toolbar().onToggleSidebar());
  assert.equal(view.sidebar().page, 2);
  assert.equal(view.sidebar().isFocusable, true);
  await act(() => view.sidebar().onLook({ first: 1, last: 3 }));
  await until(() => view.calls.length === 5);
  assert.deepEqual(view.calls[4].size, { width: 72, height: 96 });
  const thumbnail = pdfPicture(1);
  view.calls[4].resolve(thumbnail);
  await until(() => view.sidebar().thumbnails.get(1)?.pixels === thumbnail.image);
  await view.command(ActualSize);
  await view.settle(1, 1, [306, 870], [0, 620, 612, 500]);
  await act(() => view.sidebar().onChoose(3));
  assert.equal(view.toolbar().page, 3);
  assert.equal(view.enabled(NextPage), false);
  await view.key("PageUp", false);
  await view.key("PageUp", false);
  assert.equal(view.enabled(PreviousPage), false);
  await view.key("PageDown", false);
  assert.deepEqual(view.moves.map(move => move.to), [{ y: 1246 }, { y: 800 }, { y: 0 }, { y: 800 }]);
  assert.ok(view.moves.every(move => move.isAnimated));
  await view.settle(1, 1, [306, 1050], [0, 800, 612, 500]);
  assert.equal(view.toolbar().scale, 1);
  assert.equal(view.sidebar().page, 2);
  await view.move(1400, 500);
  assert.equal(view.sidebar().page, 3);
  assert.equal(view.toolbar().page, 3);
  await act(() => view.toolbar().onToggleSidebar());
  assert.equal(view.sidebar(), undefined);
  assert.equal(view.host(), host);
  assert.equal(view.viewport().zoom, 1);
});

test("page keys start at the top of the viewport and repeat from the pending destination", async t => {
  const view = await pdf(t);
  await view.move(200, 300);
  assert.equal(view.toolbar().page, 1);
  await view.key("PageUp", false);
  assert.deepEqual(view.moves.at(-1).to, { y: 0 });
  assert.equal(view.enabled(PreviousPage), false);

  await view.settle(2, 2, [300, 1150], [0, 1000, 600, 300]);
  assert.equal(view.toolbar().page, 2);
  await view.key("PageUp", false);
  await view.move(900, 300);
  await view.key("PageUp", false);
  assert.deepEqual(view.moves.slice(-2).map(move => move.to), [{ y: 800 }, { y: 0 }]);

  // Page two fills more of the view, but the top is still on page one.
  await view.settle(2, 2, [300, 950], [0, 700, 600, 500]);
  assert.equal(view.toolbar().page, 2);
  await act(() => {
    assert.equal(view.registry().invoke(NextPage), true);
    assert.equal(view.registry().invoke(NextPage), true);
  });
  assert.deepEqual(view.moves.slice(-2).map(move => move.to), [{ y: 800 }, { y: 1600 }]);
  assert.equal(view.enabled(NextPage), false);
  assert.equal(view.viewport().zoom, 2);
});

test("leaving a pending page behind cancels its read and mounts only the new neighborhood", async t => {
  const view = await pdf(t, 500);
  await until(() => view.calls.length === 3);
  assert.equal(view.calls[2].page, 2);
  await view.move(800 * 340, 600);
  assert.equal(view.toolbar().page, 341);
  assert.equal(view.image(), undefined);
  assert.equal(view.has("preview-page-1"), false);
  assert.equal(view.has("preview-page-341"), true);
  assert.equal(view.calls[2].signal.aborted, true);
  view.calls[2].resolve({ kind: "canceled" });
  await until(() => view.calls.length === 4);
  assert.equal(view.calls[3].page, 341);
  view.calls[3].resolve(pdfPicture(341, 500));
  await until(() => view.image(341));
  assert.equal(view.image(1), undefined);
  await view.move(0, 600);
  assert.equal(view.toolbar().page, 1);
  assert.equal(view.image(341), undefined);
  assert.ok(view.image(1));
});

test("a late successful decode cannot cover a more recent failure", async t => {
  const view = await displayed(t);
  await view.show(1, 864, 540);
  await until(() => view.calls.length === 1);
  await view.show(2, 864, 540);
  await until(() => view.calls.length === 2);
  assert.equal(view.calls[0].signal.aborted, true);
  view.calls[1].resolve({ kind: "damaged" });
  await until(() => view.failed());
  view.calls[0].resolve(picture(1, 1));
  await until(() => view.calls[0].file.fd === -1);
  assert.equal(view.failed(), true);
  assert.equal(view.image(), undefined);
});

test("a slow sheet shows loading, then a damaged page keeps its place and navigation", async t => {
  const view = await pdf(t);
  await view.command(NextPage);
  t.mock.timers.enable({ apis: ["setTimeout"] });
  await view.settle("fit-width", 1, [300, 1080], [0, 800, 600, 560]);
  await until(() => view.calls.length === 3);
  assert.equal(view.pageText(2), undefined);
  await act(() => t.mock.timers.tick(500));
  assert.equal(view.pageText(2), "Loading…");
  t.mock.timers.reset();
  view.calls[2].resolve({ kind: "damaged" });
  await until(() => view.pageText(2) === "This page is damaged.");
  assert.equal(view.failed(), false);
  assert.equal(view.image(2), undefined);
  assert.ok(view.image(1));
  assert.equal(view.enabled(PreviousPage), true);
  assert.equal(view.enabled(NextPage), true);
  assert.equal(view.toolbar().page, 2);
  assert.equal(view.toolbar().count, 3);
  await view.command(PreviousPage);
  assert.deepEqual(view.moves.at(-1).to, { y: 0 });
  assert.equal(view.enabled(PreviousPage), false);
});

test("Zoom to Fit can retry a failed zoom once per invocation even at the same size", async t => {
  const view = await displayed(t);
  await view.show(1, 432, 270);
  await until(() => view.calls.length === 1);
  view.calls[0].resolve(picture(1, 1));
  await until(() => view.image());
  await view.command(ActualSize);
  assert.deepEqual(view.zooms, [1]);
  await view.settle(1);
  await until(() => view.calls.length === 2);
  assert.deepEqual(view.calls[1].size, { width: 864, height: 540 });
  for (const [index, kind] of [[1, "tooLarge"], [2, "noRoom"]]) {
    view.calls[index].resolve({ kind });
    await until(() => view.failed());
    assert.equal(view.image(), undefined);
    assert.equal(view.enabled(ZoomToFit), true);
    for (const command of [ZoomIn, ZoomOut, ActualSize]) assert.equal(view.enabled(command), false);
    await view.show(1, 432, 270);
    assert.equal(view.calls.length, index + 1);
    await view.command(ZoomToFit);
    await until(() => view.calls.length === index + 2);
    assert.deepEqual(view.calls[index + 1].size, { width: 432, height: 270 });
  }
  view.calls[3].resolve(picture(1, 1));
  await until(() => view.image());
  assert.equal(view.calls.length, 4);
  assert.equal(view.toolbar().scale, undefined);
});

test("a new document starts at page one without old recovery controls, zoom or pixels", async t => {
  const view = await pdf(t);
  await view.command(ActualSize);
  await view.settle(1);
  await view.command(NextPage);
  await until(() => view.calls.length === 3);
  assert.equal(view.enabled(PreviousPage), true);
  await view.show(1, 700, 560, view.other);
  assert.equal(view.calls[2].signal.aborted, true);
  assert.equal(view.toolbar(), undefined);
  assert.equal(view.image(), undefined);
  await until(() => view.calls.length === 4);
  assert.equal(view.calls[3].page, 1);
  assert.deepEqual(view.calls[3].size, { width: 700, height: 560 });
  view.calls[3].resolve({ kind: "failed" });
  await until(() => view.failed());
  view.calls[2].resolve(pdfPicture(2));
  await until(() => view.calls[2].file.fd === -1);
  assert.equal(view.toolbar(), undefined);
  assert.equal(view.image(), undefined);
  assert.equal(view.enabled(PreviousPage), false);
});

test("changed file facts during a failed page read discard prior navigation", async t => {
  const view = await pdf(t);
  await view.command(NextPage);
  await until(() => view.calls.length === 3);
  await writeFile(view.path, "changed generated document");
  view.calls[2].resolve({ kind: "noRoom" });
  await until(() => view.failed());
  assert.equal(view.toolbar(), undefined);
  assert.equal(view.image(), undefined);
  assert.equal(view.enabled(PreviousPage), false);
});

test("a change during the shared reader’s first read removes the opening picture", async t => {
  const view = await displayed(t);
  await view.show(1, 700, 560);
  await until(() => view.calls.length === 1);
  view.calls[0].resolve(pdfPicture(1));
  await until(() => view.calls.length === 2);
  assert.ok(view.image(1));
  await writeFile(view.path, "changed generated document");
  view.calls[1].resolve(pdfPicture(1));
  await until(() => view.failed());
  assert.equal(view.toolbar(), undefined);
  assert.equal(view.image(), undefined);
  assert.equal(view.calls.length, 2);
});

test("a replacement during thumbnail reading ends the whole showing", async t => {
  const view = await pdf(t, 2);
  await until(() => view.calls.length === 3);
  view.calls[2].resolve(pdfPicture(2, 2));
  await until(() => view.image(2));
  await act(() => view.toolbar().onToggleSidebar());
  await act(() => view.sidebar().onLook({ first: 1, last: 2 }));
  await until(() => view.calls.length === 4);
  assert.deepEqual(view.calls[3].size, { width: 72, height: 96 });
  const replacement = join(dirname(view.path), "replacement");
  await writeFile(replacement, "different generated document");
  await rename(replacement, view.path);
  view.calls[3].resolve(pdfPicture(1, 2));
  await until(() => view.failed() && !view.toolbar());
  assert.equal(view.calls.length, 4);
  assert.equal(view.image(), undefined);
  assert.equal(view.sidebar(), undefined);
  assert.equal(view.enabled(PreviousPage), false);
  assert.equal(view.enabled(ZoomToFit), false);
});

test("another PDF and reopening a changed path each start a fresh showing in the same Preview", async t => {
  const view = await pdf(t);
  await until(() => view.calls.length === 3);
  await view.command(NextPage);
  await view.command(ZoomIn);
  await act(() => view.toolbar().onToggleSidebar());
  const first = view.host();
  const prior = view.image(1).image.source.pixels;
  await view.show(1, 700, 560, view.other);
  assert.equal(view.image(), undefined);
  assert.equal(view.calls[2].signal.aborted, true);
  await until(() => view.calls.length === 4);
  view.calls[3].resolve(pdfPicture(1, 2));
  await until(() => view.calls.length === 5);
  assert.notEqual(view.host(), first);
  assert.equal(view.sidebar(), undefined);
  assert.equal(view.toolbar().page, 1);
  assert.equal(view.toolbar().count, 2);
  assert.equal(view.viewport().zoom, "fit-width");
  const other = pdfPicture(1, 2);
  view.calls[4].resolve(other);
  await until(() => view.image(1)?.image.source.pixels === other.image);
  await until(() => view.calls.length === 6);
  view.calls[2].resolve(pdfPicture(2));
  await until(() => view.calls[2].file.fd === -1);
  assert.equal(view.image(1).image.source.pixels, other.image);
  assert.equal(view.image(2), undefined);
  await writeFile(view.path, "new version");
  await view.show(1, 700, 560, view.path);
  assert.equal(view.image(), undefined);
  view.calls[5].resolve({ kind: "canceled" });
  await until(() => view.calls.length === 7);
  const reopened = pdfPicture(1, 1);
  view.calls[6].resolve(reopened);
  await until(() => view.calls.length === 8);
  assert.equal(view.image(1).image.source.pixels, reopened.image);
  assert.notEqual(view.image(1).image.source.pixels, prior);
  assert.equal(view.toolbar().count, 1);
  const fresh = pdfPicture(1, 1);
  view.calls[7].resolve(fresh);
  await until(() => view.image(1)?.image.source.pixels === fresh.image);
  assert.equal(view.failed(), false);
});

test("retrying an image zoom cannot reopen a replacement at the original path", async t => {
  const view = await displayed(t);
  await view.show(1, 432, 270);
  await until(() => view.calls.length === 1);
  view.calls[0].resolve(picture(1, 1));
  await until(() => view.image());
  await view.command(ActualSize);
  await view.settle(1);
  await until(() => view.calls.length === 2);
  view.calls[1].resolve({ kind: "failed" });
  await until(() => view.failed());
  assert.equal(view.enabled(ZoomToFit), true);
  const replacement = join(dirname(view.path), "another");
  await writeFile(replacement, "replacement");
  await rename(replacement, view.path);
  await view.command(ZoomToFit);
  await until(() => view.failed() && !view.toolbar());
  assert.equal(view.calls.length, 2);
  assert.equal(view.image(), undefined);
  assert.equal(view.enabled(ZoomToFit), false);
});
