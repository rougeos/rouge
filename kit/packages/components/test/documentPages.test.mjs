// The reading of a PDF's pages (src/useDocumentPages.ts): which page is read when, what is kept
// in memory, and that every page and the file are let go. A reader of the test's own stands in for
// the system's picture helper and answers when the test says so. The files are real ones, since the
// code looks whether they change.
import { test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { appendFileSync, closeSync, mkdirSync, mkdtempSync, openSync, rmSync, writeFileSync, statSync } from "node:fs";
import { stat } from "node:fs/promises";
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
      export { readDocumentPages, useDocumentPagesReadBy, PAGES_LIMIT } from "./src/useDocumentPages.ts";`,
    resolveDir: pkg,
    loader: "ts",
  },
  outfile: join(dir, "pages.mjs"),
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
const { readDocumentPages, useDocumentPagesReadBy, PAGES_LIMIT } = await import(pathToFileURL(join(dir, "pages.mjs")).href);

/** The largest a page is drawn at 100%, in points: what a reader gives as `largestPage`. */
const LARGEST_PAGE = { width: 520, height: 1040 };
const LETTER = { width: 612, height: 792, unit: "points" };
/** Long enough for the file to be looked at and the next page to be asked for: the code waits for
 *  file calls alone, and each turn here waits for some of its own, so a busy machine slows both. */
const settle = async () => {
  for (let turn = 0; turn < 6; turn++) {
    await Promise.all(Array.from({ length: 8 }, () => stat(dir)));
    await new Promise(done => setImmediate(done));
  }
};

let written = 0;

/** A document of `count` pages, read as a reader of pages reads one. `asked` has each request, in order. */
function document({ count = 12, scale = 2, shapes = {}, isMissing = false } = {}) {
  const path = join(dir, `file-${++written}.pdf`);
  writeFileSync(path, "content");
  const d = { path, zoom: 1, asked: [], held: new Set(), opened: 0, open: 0, states: [], most: 0, running: 0, together: 0, count };
  const bytes = () => [...d.held].reduce((sum, image) => sum + image.width * image.height * 4, 0);
  d.item = {
    id: `item-${written}`, name: "Report.pdf", kind: "application/pdf", thumbnail: undefined,
    open: async () => {
      if (isMissing) throw Object.assign(new Error("gone"), { code: "ENOENT" });
      const fd = openSync(path, "r");
      d.opened++;
      d.open++;
      return { fd, close: async () => { closeSync(fd); d.open--; } };
    },
  };
  d.read = request => new Promise(resolve => {
    d.together = Math.max(d.together, ++d.running);
    let isAnswered = false;
    const answer = result => { if (!isAnswered) d.running--; isAnswered = true; resolve(result); };
    const ask = {
      ...request,
      get isAnswered() { return isAnswered; },
      /** The page, fitted in the size asked for, or another answer. */
      gives: async (other) => {
        const shape = shapes[request.page] ?? LETTER;
        const fit = Math.min(request.size.width / shape.width, request.size.height / shape.height);
        const image = { width: Math.round(shape.width * fit), height: Math.round(shape.height * fit), page: request.page, release: () => { assert.ok(d.held.delete(image), "released once"); } };
        if (!other) {
          d.held.add(image);
          d.most = Math.max(d.most, bytes());
        }
        answer(other ?? { kind: "picture", image, format: "pdf", original: shape, page: request.page, pages: d.count });
        await settle();
      },
    };
    d.asked.push(ask);
    request.signal.addEventListener("abort", () => answer({ kind: "canceled" }), { once: true });
  });
  d.start = async () => {
    d.reading = readDocumentPages(d.item, d.read, () => scale, state => {
      for (const page of state.pages.values()) {
        assert.ok(page.kind !== "picture" || d.held.has(page.pixels), "nothing is told with a page that has gone");
      }
      for (const pixels of state.thumbnails.values()) {
        assert.ok(d.held.has(pixels), "nor with a thumbnail that has gone");
      }
      d.states.push(state);
    }, LARGEST_PAGE, () => d.zoom);
    await settle();
  };
  /** Answers each page asked for, until none is; the numbers, in order. */
  d.readAll = async () => {
    const from = d.asked.length - 1;
    let n = from;
    for (; n < d.asked.length; n++) if (!d.asked[n]?.isAnswered) await d.asked[n]?.gives();
    return d.asked.slice(from).map(ask => ask.page);
  };
  /** Answers what is asked for until `isThere`, however long the machine takes to ask: for a test of
   *  many steps, where one that is slower than `settle` would come. */
  d.readUntil = async isThere => {
    for (let n = 0; n < 400 && !isThere(); n++) {
      const ask = d.asked.at(-1);
      await (ask.isAnswered ? settle() : ask.gives());
    }
    assert.ok(isThere(), "read in time");
  };
  /** `strip`: the thumbnails in view, where they show. */
  d.look = async (first, last = first, strip = undefined) => { d.reading.look({ first, last }, strip); await settle(); };
  d.now = () => d.states.at(-1);
  d.numbers = () => [...d.now().pages.keys()].sort((a, b) => a - b);
  d.end = async () => {
    d.reading.end();
    await settle();
    assert.deepEqual({ held: d.held.size, open: d.open, running: d.running }, { held: 0, open: 0, running: 0 }, "all is let go");
  };
  return d;
}

test("the first page comes first, whatever is in view, then the pages in view and around them, one at a time", async () => {
  const d = document();
  await d.start();
  await d.look(1, 2);
  assert.deepEqual(d.asked.map(ask => ask.page), [1]);
  assert.equal(d.states.length, 0, "nothing to show yet");
  await d.asked[0].gives();
  assert.equal(d.now().count, 12);
  assert.deepEqual(d.now().shape, LETTER);
  assert.deepEqual(d.numbers(), [1]);
  assert.deepEqual(await d.readAll(), [2, 3, 4], "two ahead, and no more until the view moves");
  assert.equal(d.together, 1);
  assert.equal(d.opened, 1, "one open for every page");
  await d.end();
});

test("what is asked of the reader: a PDF alone, at the page's width, and no sharper than there is room for", async () => {
  const d = document();
  await d.start();
  const { size, fit, formats, isBackground } = d.asked[0];
  assert.deepEqual({ size, fit, formats, isBackground }, { size: { width: 1040, height: 2080 }, fit: "contain", formats: ["pdf"], isBackground: false });
  await d.end();
  const sharp = document({ scale: 8 });
  await sharp.start();
  const asked = sharp.asked[0].size;
  assert.ok(asked.width * asked.height * 4 * 3 <= PAGES_LIMIT);
  await sharp.end();
});

test("a page being read that is scrolled past is given up, and the one in view is next", async () => {
  const d = document({ count: 200 });
  await d.start();
  await d.asked[0].gives();
  assert.equal(d.asked[1].page, 2);
  await d.look(90);
  assert.equal(d.asked[1].signal.aborted, true);
  assert.equal(d.asked[2].page, 90);
  await d.look(91);
  assert.equal(d.asked[2].signal.aborted, false, "still beside the view");
  await d.asked[2].gives();
  assert.equal(d.asked[3].page, 91);
  await d.end();
});

test("the first page is not given up when the view moves before it is there", async () => {
  const d = document();
  await d.start();
  await d.look(9);
  assert.equal(d.asked[0].signal.aborted, false);
  await d.asked[0].gives();
  assert.equal(d.asked[1].page, 9);
  await d.end();
});

test("memory: through a long document and back, never over the limit, with long pages too, and what is in view is there", async () => {
  for (const [name, options] of [["letter", {}], ["long pages", { shapes: Object.fromEntries(Array.from({ length: 41 }, (_, n) => [n, { width: 300, height: 600, unit: "points" }])) }], ["a sharp display", { scale: 4 }]]) {
    const d = document({ count: 40, ...options });
    await d.start();
    await d.readAll();
    for (const page of [...Array.from({ length: 38 }, (_, n) => n + 1), 20, 3, 40, 1]) {
      await d.look(page, Math.min(40, page + 1));
      if (d.running) await d.readAll();
      assert.ok(d.now().pages.has(page), `${name}: page ${page}`);
      // Two pages in view, one before and two after: at this size there is room for them all, so the
      // ones let go are always farther.
      const near = name === "letter" ? [page - 1, page, page + 1, page + 2, page + 3].filter(each => each >= 1 && each <= 40) : [page];
      assert.deepEqual(near.filter(each => !d.now().pages.has(each)), [], `${name}: around page ${page}`);
      assert.equal(d.running, 0);
    }
    assert.ok(d.most <= PAGES_LIMIT, `${name}: ${d.most}`);
    assert.ok(d.most > PAGES_LIMIT / 2, `${name}: the room is used`);
    await d.end();
  }
});

test("a page that was kept is there at once when the view comes back to it", async () => {
  const d = document();
  await d.start();
  await d.readAll();
  await d.look(2);
  await d.readAll();
  const asked = d.asked.length;
  await d.look(1);
  assert.equal(d.asked.length, asked);
  assert.ok(d.now().pages.has(1));
  await d.end();
});

test("a page that fails says why, is not asked for again, and the others go on", async () => {
  const d = document();
  await d.start();
  await d.asked[0].gives();
  await d.asked[1].gives({ kind: "damaged" });
  assert.deepEqual(d.now().pages.get(2), { kind: "failure", failure: "corrupt" });
  assert.equal(d.now().failure, undefined);
  assert.equal(d.asked[2].page, 3);
  await d.asked[2].gives();
  await d.look(2);
  assert.ok(d.asked.slice(3).every(ask => ask.page !== 2));
  await d.end();
});

test("a first page that fails is the whole file's failure, and the file is closed", async () => {
  for (const [kind, why] of Object.entries({ locked: "locked", damaged: "corrupt", tooLarge: "tooLarge", unsupported: "unsupported", outOfTime: "unreadable", noRoom: "unreadable", failed: "unreadable" })) {
    const d = document();
    await d.start();
    await d.asked[0].gives({ kind });
    assert.equal(d.now().failure, why, kind);
    assert.equal(d.asked.length, 1);
    assert.equal(d.open, 0);
    await d.end();
  }
  const d = document({ isMissing: true });
  await d.start();
  assert.equal(d.now().failure, "notFound");
  await d.end();
});

test("no room in the app: the pages out of view go and the page is asked for once more, then it says so", async () => {
  const d = document();
  await d.start();
  await d.readAll();
  await d.look(5);
  assert.equal(d.asked.at(-1).page, 5);
  await d.asked.at(-1).gives({ kind: "noRoom" });
  assert.deepEqual(d.numbers(), []);
  assert.equal(d.asked.at(-1).page, 5);
  await d.asked.at(-1).gives({ kind: "noRoom" });
  assert.deepEqual(d.now().pages.get(5), { kind: "failure", failure: "unreadable" });
  await d.end();
});

test("the file changes: every page is read again, the ones in view first, and a second change in a row gives it up", async () => {
  const d = document();
  await d.start();
  await d.readAll();
  await d.look(6);
  appendFileSync(d.path, "more");
  d.count = 8;
  await d.asked.at(-1).gives();
  assert.deepEqual(d.numbers(), [], "nothing of the content before");
  assert.equal(d.now().failure, undefined);
  assert.equal(d.asked.at(-1).page, 6);
  await d.asked.at(-1).gives();
  assert.equal(d.now().count, 8);
  assert.deepEqual(d.numbers(), [6]);
  appendFileSync(d.path, "more");
  await d.asked.at(-1).gives();
  assert.equal(d.now().failure, undefined, "a page was read in between");
  appendFileSync(d.path, "more");
  await d.asked.at(-1).gives();
  assert.equal(d.now().failure, "unreadable");
  assert.equal(d.open, 0);
  await d.end();
});

test("the file changed and is shorter: the count is the new one, and the last page is read", async () => {
  const d = document();
  await d.start();
  await d.readAll();
  await d.look(10);
  appendFileSync(d.path, "more");
  await d.asked.at(-1).gives();
  await d.asked.at(-1).gives({ kind: "noSuchPage", pages: 4 });
  assert.equal(d.now().count, 4);
  await d.look(4);
  assert.equal(d.asked.at(-1).page, 4);
  await d.end();
});

test("ended while a page is read, while the file opens, or while nothing is asked: all is let go and nothing more is told", async () => {
  const during = document();
  await during.start();
  await during.asked[0].gives();
  const told = during.states.length;
  await during.end();
  assert.equal(during.asked[1].signal.aborted, true);
  assert.equal(during.states.length, told);

  const opening = document();
  const start = opening.start();
  opening.reading.end();
  await start;
  await opening.end();
  assert.equal(opening.asked.length, 0);

  const idle = document({ count: 1 });
  await idle.start();
  await idle.readAll();
  await idle.end();
});

test("a page that arrives as the showing ends is let go", async () => {
  const d = document();
  await d.start();
  const given = d.asked[0].gives();
  d.reading.end();
  await given;
  await d.end();
  assert.equal(d.states.length, 0);
});

test("the hook: a render opens nothing again, a moved view is told, and removing it closes the file", async () => {
  const d = document();
  let state;
  const Pages = ({ first, last }) => { state = useDocumentPagesReadBy(d.item, { first, last }, undefined, d.read, { largestPage: LARGEST_PAGE }); return null; };
  let r;
  // The effects run as an `act` ends, so what they start is waited for in one of its own.
  const render = async change => { await act(async () => change()); await act(settle); };
  await render(() => { r = create(h(Pages, { first: 1, last: 1 })); });
  await act(() => d.asked[0].gives());
  assert.equal(state.count, 12);
  await render(() => r.update(h(Pages, { first: 1, last: 1 })));
  assert.equal(d.opened, 1);
  await render(() => r.update(h(Pages, { first: 7, last: 8 })));
  assert.equal(d.asked.at(-1).page, 7);
  await render(() => r.unmount());
  assert.deepEqual({ held: d.held.size, open: d.open }, { held: 0, open: 0 });
});

/** Whether each request is for a thumbnail, by its size. */
const smallOnes = d => d.asked.filter(ask => ask.size.width === 144).map(ask => ask.page);

test("thumbnails: none until they show, then after the pages, those in view first, and all are let go", async () => {
  const d = document({ count: 30 });
  await d.start();
  await d.readAll();
  assert.deepEqual(smallOnes(d), []);
  await d.look(1, 1, { first: 1, last: 5 });
  assert.deepEqual(d.asked.at(-1).size, { width: 144, height: 192 });
  await d.readAll();
  assert.deepEqual(smallOnes(d), [1, 2, 3, 4, 5, 6, 7, 8, 9]);
  assert.deepEqual([...d.now().thumbnails.keys()], [1, 2, 3, 4, 5, 6, 7, 8, 9]);
  assert.equal(d.opened, 1, "the file is not opened again for them");
  await d.end();
});

test("a thumbnail being read gives way to a page that comes in view, and is read after it", async () => {
  const d = document({ count: 30 });
  await d.start();
  await d.readAll();
  await d.look(1, 1, { first: 1, last: 5 });
  const small = d.asked.at(-1);
  assert.equal(small.size.width, 144);
  await d.look(20, 20, { first: 1, last: 5 });
  assert.equal(small.signal.aborted, true);
  assert.deepEqual([d.asked.at(-1).page, d.asked.at(-1).size.width], [20, 1040]);
  await d.readAll();
  assert.equal(smallOnes(d).filter(page => page === small.page).length, 2);
  assert.ok(d.now().thumbnails.has(small.page));
  await d.end();
});

test("a thumbnail that fails is not asked for again, and its page is untouched", async () => {
  const d = document({ count: 3 });
  await d.start();
  await d.readAll();
  await d.look(1, 1, { first: 1, last: 3 });
  await d.asked.at(-1).gives({ kind: "failed" });
  await d.readAll();
  assert.deepEqual(smallOnes(d), [1, 2, 3]);
  assert.deepEqual([...d.now().thumbnails.keys()], [2, 3]);
  assert.equal(d.now().pages.get(1).kind, "picture");
  await d.end();
});

test("thumbnails far from those in view are let go, in a long document", async () => {
  const d = document({ count: 400 });
  await d.start();
  await d.readAll();
  for (let first = 1; first < 390; first += 9) {
    await d.look(first, first, { first, last: first + 8 });
    await d.readUntil(() => d.now().thumbnails.has(first + 8));
  }
  assert.ok(d.now().thumbnails.size <= 50, String(d.now().thumbnails.size));
  assert.ok(d.most <= PAGES_LIMIT * 1.2);
  await d.end();
});

test("zoomed, the pages in view are read again at the new sharpness, each keeping its picture until the new one is there", async () => {
  const d = document({ scale: 2 });
  await d.start();
  await d.look(2);
  await d.readAll();
  const before = d.now().pages.get(2).pixels;
  const asked = d.asked.length;
  d.zoom = 1.25;
  await d.look(2);
  assert.equal(d.asked.length, asked + 1);
  assert.equal(d.asked.at(-1).page, 2);
  assert.ok(d.asked.at(-1).size.width > before.width, "asked sharper");
  assert.equal(d.now().pages.get(2).pixels, before, "the old picture stands");
  assert.ok(d.held.has(before));
  await d.asked.at(-1).gives();
  assert.notEqual(d.now().pages.get(2).pixels, before);
  assert.ok(!d.held.has(before), "and is let go");
  await d.readAll();
  assert.ok(d.now().pages.get(1).pixels.width > before.width, "those near it after it");
  assert.ok(d.most <= PAGES_LIMIT, `${d.most}`);
  d.reading.end();
  await settle();
  assert.equal(d.held.size, 0);
});

test("far zoomed, a page takes a third of the limit at most, the limit holds, and no page is asked twice", async () => {
  const d = document({ scale: 2 });
  await d.start();
  await d.look(3, 4);
  await d.readAll();
  for (const zoom of [8, 4, 1]) {
    d.zoom = zoom;
    await d.look(3, 4);
    await d.readAll();
    for (const page of [3, 4]) {
      const { width, height } = d.now().pages.get(page).pixels;
      assert.ok(width * height * 4 * 3 <= PAGES_LIMIT, `${zoom}: page ${page}, ${width} x ${height}`);
    }
    assert.ok(d.most <= PAGES_LIMIT, `${zoom}: ${d.most}`);
  }
  const asked = d.asked.length;
  await d.look(3, 4);
  assert.equal(d.asked.length, asked);
  d.reading.end();
});

test("a read for a zoom that is no longer wanted is given up, and one that fails leaves the old picture", async () => {
  const d = document({ scale: 2 });
  await d.start();
  await d.readAll();
  const before = d.now().pages.get(1).pixels;
  d.zoom = 1.3;
  await d.look(1);
  const first = d.asked.at(-1);
  d.zoom = 1.1;
  await d.look(1);
  assert.ok(first.signal.aborted);
  await d.asked.at(-1).gives({ kind: "tooLarge" });
  assert.equal(d.now().pages.get(1).pixels, before);
  await d.readAll();
  assert.equal(d.now().pages.get(1).kind, "picture");
  d.reading.end();
});

/** The file's facts as a caller that opened it has them. */
const facts = d => statSync(d.path, { bigint: true });
/** Nothing of the document is left, and it is not read again. */
const isGone = async (d, asked) => {
  assert.equal(d.now().failure, "changed");
  assert.deepEqual(d.numbers(), []);
  assert.equal(d.now().thumbnails.size, 0);
  assert.deepEqual({ held: d.held.size, open: d.open }, { held: 0, open: 0 });
  await d.look(5, 6, { first: 1, last: 4 });
  assert.equal(d.asked.length, asked);
};

test("expected: a file changed before it is opened fails as changed, and nothing is read", async () => {
  const d = document();
  d.item.expected = facts(d);
  appendFileSync(d.path, "more");
  await d.start();
  assert.equal(d.opened, 1);
  await isGone(d, 0);
  await d.end();
});

test("expected: another file with the same content at the path fails as changed", async () => {
  const d = document();
  d.item.expected = { ...facts(d), ino: facts(d).ino + 1n };
  d.item.expected.size = facts(d).size;
  await d.start();
  await isGone(d, 0);
  await d.end();
});

test("expected: changed between two pages, the next read is not told, and every page is let go", async () => {
  const d = document();
  d.item.expected = facts(d);
  await d.start();
  await d.readAll();
  await d.look(6);
  const asked = d.asked.length;
  appendFileSync(d.path, "more");
  await d.asked.at(-1).gives();
  await isGone(d, asked);
  await d.end();
});

test("expected: changed while the first page is read, that page is never told", async () => {
  const d = document();
  d.item.expected = facts(d);
  await d.start();
  appendFileSync(d.path, "more");
  await d.asked[0].gives();
  assert.ok(d.states.every(state => state.pages.size === 0 && state.count === undefined));
  await isGone(d, 1);
  await d.end();
});

test("expected: changed during the read of a thumbnail, the document fails too", async () => {
  const d = document({ count: 1 });
  d.item.expected = facts(d);
  await d.start();
  await d.readAll();
  await d.look(1, 1, { first: 1, last: 1 });
  const asked = d.asked.length;
  assert.equal(d.asked.at(-1).size.width, 144, "a thumbnail");
  appendFileSync(d.path, "more");
  await d.asked.at(-1).gives();
  await isGone(d, asked);
  await d.end();
});

test("expected: a file that did not change is read as without it", async () => {
  const d = document({ count: 3 });
  d.item.expected = facts(d);
  await d.start();
  await d.readAll();
  assert.deepEqual(d.numbers(), [1, 2, 3]);
  assert.equal(d.now().failure, undefined);
  await d.end();
});

test("the hook above a window: nothing drawn, a view of page one reads it first and once, and gives the count and the shape", async () => {
  const d = document();
  let state;
  const Above = () => { state = useDocumentPagesReadBy(d.item, { first: 1, last: 1 }, undefined, d.read, { largestPage: LARGEST_PAGE }); return null; };
  let r;
  const render = async change => { await act(async () => change()); await act(settle); };
  await render(() => { r = create(h(Above)); });
  await act(() => d.asked[0].gives());
  assert.equal(state.count, 12);
  assert.deepEqual([state.shape.width, state.shape.height], [612, 792]);
  assert.deepEqual(d.asked.map(ask => ask.page).filter(page => page === 1), [1]);
  await render(() => r.unmount());
  assert.equal(d.open, 0);
});
