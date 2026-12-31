// `readPicture` against a program of the test's own in the helper's place (standIn.mjs), started as
// the helper is: what it is asked, what is believed of its answer, and how it is ended. The native
// module is a stand-in too, which counts the pictures held. What the real helper does with real
// files is checked where it is, on the base's image.
import { after, test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import childProcess, { spawnSync } from "node:child_process";
import { getEventListeners } from "node:events";
import fs, { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { open } from "node:fs/promises";
import { syncBuiltinESMExports } from "node:module";
import { join } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";
import { fileURLToPath, pathToFileURL } from "node:url";
import { Worker } from "node:worker_threads";

const pkg = fileURLToPath(new URL("..", import.meta.url));
mkdirSync(join(pkg, "node_modules"), { recursive: true });
const dir = mkdtempSync(join(pkg, "node_modules", ".test-"));
after(() => rmSync(dir, { recursive: true, force: true }));
await build({
  stdin: { contents: `export * from "./src/index.ts"; export { decodedImage } from "@rouge-kit/react"; export { readPixelsWith, readWith } from "./src/readPicture.ts"; export { helperInFlatpak } from "./src/helper.ts";`, resolveDir: pkg, loader: "ts" },
  outfile: join(dir, "pictures.mjs"),
  bundle: true,
  platform: "node",
  format: "esm",
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
  logLevel: "error",
});

const held = { count: 0, made: 0, isFull: false };
globalThis.__kitHost = {
  putPixels(width, height, rgba) {
    if (held.isFull) return "tooLarge";
    if (width * height * 4 !== rgba.length) return "corrupt";
    held.count++;
    held.made++;
    let id = held.count;
    held.last = rgba;
    return { get id() { return id; }, release() { if (id) held.count--; id = 0; } };
  },
};
const BUNDLE = pathToFileURL(join(dir, "pictures.mjs")).href;
const { PICTURE_FORMATS, decodedImage, helperInFlatpak, readPicture, readPixels, readPixelsWith, readWith } = await import(BUNDLE);

const STAND_IN_PATH = join(pkg, "test", "standIn.mjs");
const STAND_IN = { command: [STAND_IN_PATH], isInFlatpak: false };
const NAME = "a-private-name";
let written = 0;

/** A file that tells the stand-in what to do; `runs` is what it noted of each start. */
const script = (t, ...steps) => scriptOf(t, { steps });

/** The same, with what a helper started for the facts alone does. */
async function scriptOf(t, what) {
  const [path, note] = [join(dir, `${NAME}-${++written}`), join(dir, `note-${written}`)];
  writeFileSync(note, "");
  writeFileSync(path, JSON.stringify({ note, ...what }));
  const file = await open(path, "r");
  t.after(() => file.close());
  return { file, runs: () => readFileSync(note, "utf8").split("\n").filter(Boolean).map((line) => JSON.parse(line)) };
}

const FACTS = { protocol: 1, kind: "jpeg", original: { width: 60, height: 40, unit: "pixels" }, pages: 1, page: 1, width: 6, height: 4, color: "srgb" };
const line = (more = {}) => ["line", { ...FACTS, ...more }];
const PIXELS = ["bytes", 6 * 4 * 4, 7];

const ask = (file, more = {}) => ({
  file, size: { width: 6, height: 5 }, fit: "contain", formats: ["jpeg", "pdf"], isBackground: false, signal: new AbortController().signal, ...more,
});

/** `readWith` of a copy of the package that has said nothing yet: in a Flatpak each reason is said once. */
const fresh = async (name) => (await import(`${BUNDLE}?${name}`)).readWith;

/** What is written on standard error while `run` lasts. */
async function logged(t, run) {
  const lines = [];
  const real = fs.writeSync;
  const mock = t.mock.method(fs, "writeSync", (fd, text, ...rest) => (fd === 2 ? lines.push(text) : real(fd, text, ...rest)));
  syncBuiltinESMExports();
  try {
    return { result: await run(), said: lines.join("") };
  } finally {
    mock.mock.restore();
    syncBuiltinESMExports();
  }
}

const isRunning = (pid) => {
  try {
    return process.kill(pid, 0);
  } catch {
    return false;
  }
};

async function until(isTrue) {
  for (let i = 0; i < 400; i++) {
    if (isTrue()) return;
    await sleep(10);
  }
  assert.fail("waited 4 s for nothing");
}

test("a picture: its pixels, its format, the file's own size and its pages; the file stays open", async (t) => {
  const { file } = await script(t, line({ kind: "pdf", original: { width: 595.3, height: 841.9, unit: "points" }, pages: 12, page: 3 }), PIXELS);
  const { image, ...facts } = await readWith(STAND_IN, ask(file, { page: 3 }));
  assert.deepEqual(facts, { kind: "picture", format: "pdf", original: { width: 595.3, height: 841.9, unit: "points" }, pages: 12, page: 3 });
  assert.deepEqual([image.width, image.height], [6, 4]);
  assert.ok(held.last.length === 96 && held.last.every((byte) => byte === 7));
  assert.ok((await file.stat()).isFile(), "still open");
  image.release();
  assert.equal(held.count, 0);
});

test("a picture that comes in many pieces, and its line in two", async (t) => {
  const text = `${JSON.stringify({ ...FACTS, width: 1000, height: 700 })}\n`;
  const { file } = await script(t, ["text", text.slice(0, 20)], ["wait", 30], ["text", text.slice(20)], ["bytes", 1_000_000, 1], ["wait", 30], ["bytes", 1_800_000, 2]);
  const result = await readWith(STAND_IN, ask(file, { size: { width: 1000, height: 1000 } }));
  assert.equal(result.kind, "picture");
  assert.deepEqual([held.last[0], held.last[999_999], held.last[1_000_000], held.last.at(-1)], [1, 1, 2, 2]);
  result.image.release();
});

test("what the helper is asked: whole pixels, the page, always the formats, the priority of a thumbnail", async (t) => {
  const { file, runs } = await script(t, ["line", { protocol: 1, error: "unsupported" }], ["exit", 1]);
  await readWith(STAND_IN, ask(file, { size: { width: 100 * 1.1, height: 32.5 } }));
  await readWith(STAND_IN, ask(file, { fit: "cover", size: { width: 0.2, height: 64 }, isBackground: true, formats: ["png"], page: 2 }));
  await readWith(STAND_IN, ask(file, { size: { width: 20000, height: 10 }, formats: PICTURE_FORMATS }));
  assert.deepEqual(runs().map((run) => run.args.join(" ")), [
    "--fit 110x33 --page 1 --kinds jpeg,pdf",
    "--fill 1x64 --page 2 --kinds png --background",
    "--fit 8192x10 --page 1 --kinds jpeg,png,webp,avif,gif,jxl,tiff,bmp,svg,pdf",
  ]);
});

test("each word of the helper's; what says nothing of the file is failed", async (t) => {
  const words = {
    unsupported: "unsupported", damaged: "damaged", locked: "locked", tooLarge: "tooLarge", outOfTime: "outOfTime",
    failed: "failed", cannotConfine: "failed", badRequest: "failed", somethingNew: "failed",
  };
  const said = await logged(t, async () => {
    for (const [word, kind] of Object.entries(words)) {
      const { file } = await script(t, ["line", { protocol: 1, error: word, detail: "x" }], ["exit", 1]);
      assert.deepEqual(await readWith(STAND_IN, ask(file)), { kind }, word);
    }
    const { file } = await script(t, ["line", { protocol: 1, error: "noSuchPage", pages: 12 }], ["exit", 1]);
    assert.deepEqual(await readWith(STAND_IN, ask(file, { page: 40 })), { kind: "noSuchPage", pages: 12 });
  });
  assert.match(said.said, /cannotConfine/);
  assert.ok(!said.said.includes(NAME), "the file is not named");
  assert.equal(said.said.trim().split("\n").length, 4, "only what failed is logged");
});

// What is sent, and a part of the reason that is logged for refusing it.
const BROKEN = {
  "no answer": ["ended with no answer", []],
  "no JSON": ["no JSON", [["text", "hello\n"], ["bytes", 96]]],
  "JSON that is no object": ["protocol 1", [["text", "null\n"]]],
  "a line with no end": ["too long", [["bytes", 5000, 65]]],
  "a line too long": ["too long", [line({ more: "x".repeat(1100) }), PIXELS]],
  "another protocol": ["protocol 1", [line({ protocol: 2 }), PIXELS]],
  "a format not asked for": ["format", [line({ kind: "png" }), PIXELS]],
  "larger than asked": ["its size", [line({ width: 7 }), ["bytes", 112]]],
  "a size of zero": ["its size", [line({ width: 0 })]],
  "a size that is no whole number": ["its size", [line({ width: 1.5 }), ["bytes", 24]]],
  "a size that is text": ["its size", [line({ width: "6" }), PIXELS]],
  "other colors": ["sRGB", [line({ color: "p3" }), PIXELS]],
  "another page": ["its page", [line({ page: 2, pages: 2 }), PIXELS]],
  "no size of the file's own": ["own size", [line({ original: undefined }), PIXELS]],
  "a picture of parts of a pixel": ["own size", [line({ original: { width: 60.5, height: 40, unit: "pixels" } }), PIXELS]],
  "a picture over the helper's own limit": ["own size", [line({ original: { width: 40_000, height: 40, unit: "pixels" } }), PIXELS]],
  "a picture of too many pixels": ["own size", [line({ original: { width: 20_000, height: 20_000, unit: "pixels" } }), PIXELS]],
  "a page as large as no page is": ["own size", [line({ kind: "pdf", original: { width: 1e300, height: 40, unit: "points" } }), PIXELS]],
  "a picture of two pages": ["its page", [line({ pages: 2 }), PIXELS]],
  "a byte too few": ["before its last pixel", [line(), ["bytes", 95]]],
  "a byte too many": ["more than it said", [line(), ["bytes", 97]]],
  "output that never ends": ["more than it said", [line(), ["endless"]]],
  "good pixels and a status of 1": ["its status", [line(), PIXELS, ["exit", 1]]],
  "an error with something after it": ["more than it said", [["line", { protocol: 1, error: "damaged" }], ["bytes", 1]]],
  "a page count that is none": ["how many pages", [["line", { protocol: 1, error: "noSuchPage", pages: -1 }], ["exit", 1]]],
};
for (const [what, [why, steps]] of Object.entries(BROKEN)) {
  test(`not believed: ${what}`, async (t) => {
    const { file, runs } = await script(t, ...steps);
    const { result, said } = await logged(t, () => readWith(STAND_IN, ask(file)));
    assert.deepEqual(result, { kind: "failed" });
    assert.match(said, /^\[pictures\] no picture from the picture helper: .+\n$/);
    assert.ok(said.includes(why), said);
    assert.ok(!said.includes(NAME));
    assert.equal(held.count, 0, "no picture is left held");
    assert.ok(!isRunning(runs()[0].pid), "and nothing runs");
  });
}

test("cover: the size exactly", async (t) => {
  const { file } = await script(t, line(), PIXELS);
  const { result } = await logged(t, () => readWith(STAND_IN, ask(file, { fit: "cover" })));
  assert.deepEqual(result, { kind: "failed" }, "6 by 4 is not 6 by 5");
  const made = await readWith(STAND_IN, ask(file, { fit: "cover", size: { width: 6, height: 4 } }));
  assert.equal(made.kind, "picture");
  made.image.release();
});

const { width: _width, height: _height, color: _color, ...ALONE } = FACTS;
const TOLD = { format: "jpeg", original: FACTS.original, page: 1, pages: 1 };
const WAIT = ["wait", 60_000];

/** A call with `onFacts`: what is told, in turn with the answer's kind. */
function askFacts(file, more = {}, ms) {
  const order = [];
  const answer = readWith(STAND_IN, ask(file, { onFacts: (facts) => order.push(facts), ...more }), ms)
    .then((result) => (order.push(result.kind), result.image?.release(), result));
  return { order, answer };
}

test("the facts are told while the picture is still being decoded, and once", async (t) => {
  const { file, runs } = await scriptOf(t, { facts: [["line", ALONE]], steps: [["wait", 1500], line(), PIXELS] });
  const { order, answer } = askFacts(file, { isBackground: true });
  await until(() => order.length > 0);
  assert.deepEqual(order, [TOLD]);
  await answer;
  assert.deepEqual(order, [TOLD, "picture"]);
  assert.deepEqual(runs().map((run) => run.args.join(" ")).sort(), [
    "--facts --page 1 --kinds jpeg,pdf --background",
    "--fit 6x5 --page 1 --kinds jpeg,pdf --background",
  ]);
  assert.ok(runs().every(({ pid }) => !isRunning(pid)));
});

for (const [when, facts] of Object.entries({
  "come later than the picture": [WAIT, ["line", ALONE]],
  "could not be read": [["line", { protocol: 1, error: "cannotConfine" }], ["exit", 1]],
  "are not believed": [["line", { ...ALONE, original: { width: -3, height: 40, unit: "pixels" } }]],
  "are followed by something": [["line", ALONE], ["bytes", 1]],
})) {
  test(`facts that ${when}: told from the picture, before the answer, with nothing in the log`, async (t) => {
    const { file, runs } = await scriptOf(t, { facts, steps: [["wait", 300], line(), PIXELS] });
    const { order, answer } = askFacts(file);
    const { said } = await logged(t, () => answer);
    assert.deepEqual(order, [TOLD, "picture"]);
    assert.equal(said, "");
    assert.ok(runs().every(({ pid }) => !isRunning(pid)));
  });
}

test("no picture: its word is the answer, whether the facts were told or not", async (t) => {
  const error = (word) => [["line", { protocol: 1, error: word }], ["exit", 1]];
  const known = await scriptOf(t, { facts: [["line", ALONE]], steps: [["wait", 1000], ...error("damaged")] });
  const first = askFacts(known.file);
  await first.answer;
  assert.deepEqual(first.order, [TOLD, "damaged"]);
  const unknown = await scriptOf(t, { facts: error("unsupported"), steps: error("unsupported") });
  const second = askFacts(unknown.file);
  await second.answer;
  assert.deepEqual(second.order, ["unsupported"]);
});

test("the facts in the picture's place: failed", async (t) => {
  const { file } = await scriptOf(t, { facts: [["line", ALONE]], steps: [["line", ALONE]] });
  const { said } = await logged(t, () => askFacts(file).answer.then((result) => assert.deepEqual(result, { kind: "failed" })));
  assert.match(said, /it sent no pixels/);
});

test("canceled before the facts: nothing is told, and both have gone", async (t) => {
  const { file, runs } = await scriptOf(t, { facts: [["wait", 400], ["line", ALONE]], steps: [WAIT] });
  const showing = new AbortController();
  const { order, answer } = askFacts(file, { signal: showing.signal });
  await until(() => runs().length === 2);
  showing.abort();
  await answer;
  assert.ok(runs().every(({ pid }) => !isRunning(pid)));
  await sleep(500);
  assert.deepEqual(order, ["canceled"]);
});

test("canceled from inside onFacts, as a window that is closed then does", async (t) => {
  const { file, runs } = await scriptOf(t, { facts: [["line", ALONE]], steps: [WAIT] });
  const showing = new AbortController();
  const result = await readWith(STAND_IN, ask(file, { signal: showing.signal, onFacts: () => showing.abort() }));
  assert.deepEqual(result, { kind: "canceled" });
  assert.ok(runs().every(({ pid }) => !isRunning(pid)));
});

test("canceled from inside onFacts when the picture had answered first: no picture is made", async (t) => {
  const { file } = await scriptOf(t, { facts: [["exit", 1]], steps: [["wait", 300], line(), PIXELS] });
  for (const read of [readWith, readPixelsWith]) {
    const [showing, made] = [new AbortController(), held.made];
    const told = [];
    const onFacts = (facts) => { told.push(facts); showing.abort(); };
    assert.deepEqual(await read(STAND_IN, ask(file, { signal: showing.signal, onFacts })), { kind: "canceled" });
    assert.deepEqual(told, [TOLD]);
    assert.equal(held.made, made, "nothing reached the native module");
  }
});

test("a mistake in onFacts rejects the call, once both have gone", async (t) => {
  const { file, runs } = await scriptOf(t, { facts: [["line", ALONE]], steps: [WAIT] });
  await assert.rejects(readWith(STAND_IN, ask(file, { onFacts: () => { throw new Error("the caller's"); } })), /the caller's/);
  assert.ok(runs().every(({ pid }) => !isRunning(pid)));
  assert.equal(held.count, 0);
});

test("a document that is replaced tells nothing to the next one", async (t) => {
  const old = await scriptOf(t, { facts: [["wait", 300], ["line", ALONE]], steps: [WAIT] });
  const next = await scriptOf(t, { facts: [["line", { ...ALONE, original: { width: 900, height: 30, unit: "pixels" } }]], steps: [["wait", 600], line({ original: { width: 900, height: 30, unit: "pixels" } }), PIXELS] });
  const sizes = [];
  const onFacts = (facts) => sizes.push(facts.original.width);
  const showing = new AbortController();
  const replaced = askFacts(old.file, { signal: showing.signal, onFacts });
  await until(() => old.runs().length === 2);
  showing.abort();
  await Promise.all([replaced.answer, askFacts(next.file, { onFacts }).answer]);
  assert.deepEqual(sizes, [900]);
});

test("one decoding for a picture to show and pixels to keep, whose buffer goes to a worker", async (t) => {
  const { file, runs } = await script(t, line({ kind: "pdf", original: { width: 60, height: 40, unit: "points" }, pages: 3 }), PIXELS);
  const { pixels, ...facts } = await readPixelsWith(STAND_IN, ask(file));
  assert.deepEqual(facts, { kind: "pixels", format: "pdf", original: { width: 60, height: 40, unit: "points" }, page: 1, pages: 3 });
  assert.equal(held.count, 0, "no picture is made of them here");
  const made = decodedImage(pixels);
  assert.deepEqual([made.kind, made.image.width, made.image.height, held.count], ["decoded", 6, 4, 1]);
  // The buffer is these pixels' alone, so all of it can go.
  assert.deepEqual([pixels.width, pixels.height, pixels.rgba.byteOffset, pixels.rgba.buffer.byteLength], [6, 4, 0, 96]);
  const kept = await new Promise((done, fail) => {
    const worker = new Worker("require('node:worker_threads').parentPort.once('message', (m) => { require('node:worker_threads').parentPort.postMessage([m.rgba.length, m.rgba.every((b) => b === 7)]); })", { eval: true });
    worker.once("message", (seen) => worker.terminate().then(() => done(seen)));
    worker.once("error", fail);
    worker.postMessage(pixels, [pixels.rgba.buffer]);
  });
  assert.deepEqual(kept, [96, true]);
  assert.equal(pixels.rgba.length, 0, "given away, not copied");
  assert.equal(runs().length, 1, "one decoding");
  made.image.release();
  assert.equal(held.count, 0);
});

test("two answers share no bytes", async (t) => {
  const { file } = await script(t, line(), PIXELS);
  const [a, b] = await Promise.all([readPixelsWith(STAND_IN, ask(file)), readPixelsWith(STAND_IN, ask(file))]);
  a.pixels.rgba.fill(0);
  assert.ok(b.pixels.rgba.every((byte) => byte === 7));
});

test("the pixels are refused, canceled and missing as the picture is", async (t) => {
  const short = await script(t, line(), ["bytes", 95]);
  const { result, said } = await logged(t, () => readPixelsWith(STAND_IN, ask(short.file)));
  assert.deepEqual(result, { kind: "failed" });
  assert.match(said, /before its last pixel/);
  const damaged = await script(t, ["line", { protocol: 1, error: "damaged" }], ["exit", 1]);
  assert.deepEqual(await readPixelsWith(STAND_IN, ask(damaged.file)), { kind: "damaged" });
  const slow = await script(t, line(), ["bytes", 50], ["wait", 60_000]);
  const showing = new AbortController();
  const answer = readPixelsWith(STAND_IN, ask(slow.file, { signal: showing.signal }));
  await until(() => slow.runs().length === 1);
  showing.abort();
  assert.deepEqual(await answer, { kind: "canceled" });
  assert.ok(!isRunning(slow.runs()[0].pid));
  assert.deepEqual(await readPixelsWith(undefined, ask(slow.file)), { kind: "unsupported" });
  if (process.platform !== "linux") assert.deepEqual(await readPixels(ask(slow.file)), { kind: "unsupported" });
  await assert.rejects(readPixelsWith(undefined, ask(slow.file, { page: 0 })), /^RangeError: pictures: /);
});

test("an app that is full still gets the pixels, and is told so by decodedImage", async (t) => {
  const { file } = await script(t, line(), PIXELS);
  held.isFull = true;
  t.after(() => { held.isFull = false; });
  const { kind, pixels } = await readPixelsWith(STAND_IN, ask(file));
  assert.deepEqual([kind, pixels.rgba.length, decodedImage(pixels)], ["pixels", 96, { kind: "tooLarge" }]);
});

test("an app that holds too many pictures is told so, and not that the file is at fault", async (t) => {
  const { file } = await script(t, line(), PIXELS);
  held.isFull = true;
  t.after(() => { held.isFull = false; });
  assert.deepEqual(await readWith(STAND_IN, ask(file)), { kind: "noRoom" });
});

test("canceled before the start: nothing is started", async (t) => {
  const { file, runs } = await script(t, line(), PIXELS);
  assert.deepEqual(await readWith(STAND_IN, ask(file, { signal: AbortSignal.abort() })), { kind: "canceled" });
  assert.deepEqual(await readWith(STAND_IN, ask(file, { signal: AbortSignal.abort(), onFacts: () => assert.fail() })), { kind: "canceled" });
  assert.equal(runs().length, 0);
});

for (const [when, steps] of Object.entries({
  "before its line": [["wait", 60_000]],
  "in its line": [["text", '{"protocol":1,'], ["wait", 60_000]],
  "in its pixels": [line(), ["bytes", 50], ["wait", 60_000]],
  "after its pixels, before its end": [line(), PIXELS, ["wait", 60_000]],
})) {
  test(`canceled ${when}: answered once the helper has gone`, async (t) => {
    const { file, runs } = await script(t, ...steps);
    const showing = new AbortController();
    const answer = readWith(STAND_IN, ask(file, { signal: showing.signal }));
    await until(() => runs().length === 1);
    await sleep(50);
    assert.ok(isRunning(runs()[0].pid));
    showing.abort();
    assert.deepEqual(await answer, { kind: "canceled" });
    assert.ok(!isRunning(runs()[0].pid));
    assert.equal(held.count, 0);
  });
}

for (const [when, steps] of Object.entries({
  "never answers": [["wait", 60_000]],
  "stops in its pixels": [line(), ["bytes", 50], ["wait", 60_000]],
  "sends all and never ends": [line(), PIXELS, ["wait", 60_000]],
})) {
  test(`a helper that ${when} is given up: failed, and it is ended`, async (t) => {
    const { file, runs } = await script(t, ...steps);
    const from = performance.now();
    const { result, said } = await logged(t, () => readWith(STAND_IN, ask(file), 1500));
    const ms = performance.now() - from;
    assert.deepEqual(result, { kind: "failed" });
    assert.match(said, /it had not ended in time/);
    assert.ok(ms >= 1490, `not before its time (${ms} ms)`);
    await until(() => !isRunning(runs()[0].pid));
    assert.equal(held.count, 0);
  });
}

// A read's time in ms where a test cancels once the helpers run: on a machine with 60 programs waiting
// for its processors, four of them took longer than 1.5 s to start.
const LONG_ENOUGH = 4000;

test("a canceled call does not wait for good either, for a process that keeps the output open", async (t) => {
  const { file, runs } = await script(t, ["leave"], ["wait", 60_000]);
  const showing = new AbortController();
  const answer = readWith(STAND_IN, ask(file, { signal: showing.signal }), LONG_ENOUGH);
  await until(() => runs().length === 2);
  t.after(() => process.kill(runs()[1].pid, "SIGKILL"));
  showing.abort();
  assert.deepEqual(await answer, { kind: "canceled" });
  assert.ok(!isRunning(runs()[0].pid));
});

test("an answer in time leaves no timer: the process can end", async (t) => {
  const { file } = await script(t, line(), PIXELS);
  const timers = () => process.getActiveResourcesInfo().filter((name) => name === "Timeout").length;
  const before = timers();
  const { image } = await readWith(STAND_IN, ask(file));
  assert.equal(timers(), before);
  image.release();
});

test("twenty quick changes: each is ended by the next, and the last is shown", async (t) => {
  const slow = await script(t, ["wait", 60_000]);
  const last = await script(t, line(), PIXELS);
  let showing = new AbortController();
  const answers = [];
  for (let i = 0; i < 20; i++) {
    answers.push(readWith(STAND_IN, ask(slow.file, { signal: showing.signal })));
    await sleep(5);
    showing.abort();
    showing = new AbortController();
  }
  const shown = await readWith(STAND_IN, ask(last.file, { signal: showing.signal }));
  assert.equal(shown.kind, "picture");
  assert.ok((await Promise.all(answers)).every((answer) => answer.kind === "canceled"));
  assert.ok(slow.runs().every(({ pid }) => !isRunning(pid)));
  shown.image.release();
  assert.equal(held.count, 0);
});

test("one open file: twice in turn, twice at once, and after it was read to its end", async (t) => {
  const { file, runs } = await script(t, line(), PIXELS);
  const kinds = [(await readWith(STAND_IN, ask(file))).kind, (await readWith(STAND_IN, ask(file))).kind];
  kinds.push(...(await Promise.all([readWith(STAND_IN, ask(file)), readWith(STAND_IN, ask(file))])).map(({ kind }) => kind));
  await file.readFile();
  kinds.push((await readWith(STAND_IN, ask(file))).kind);
  assert.deepEqual(kinds, Array(5).fill("picture"));
  assert.equal(runs().length, 5);
  held.count = 0;
});

test("no helper on the system: failed, and the log says why", async (t) => {
  const { file } = await script(t);
  const { result, said } = await logged(t, () => readWith({ ...STAND_IN, command: [join(dir, "missing")] }, ask(file)));
  assert.deepEqual(result, { kind: "failed" });
  assert.match(said, /could not be started: "ENOENT"/);
});

//
// In a Flatpak: the same helper, started by Flatpak's portal, with a stand-in for that too.
//

/** The helper as an app in a Flatpak starts it; `wrong` is what goes wrong in the portal's place. */
function inFlatpak({ wrong = [], path = STAND_IN_PATH, spawn = join(pkg, "test", "standInSpawn.mjs") } = {}) {
  const { command: [program, ...rest], ...helper } = helperInFlatpak(path);
  assert.equal(program, "/usr/bin/flatpak-spawn");
  return { ...helper, command: [spawn, ...wrong, ...rest] };
}

test("in a Flatpak: a sandbox and no network are asked for, and the answer is the helper's own", async (t) => {
  // The stand-in for the portal starts nothing without those options.
  const { file, runs } = await scriptOf(t, { facts: [["line", ALONE]], steps: [["wait", 1500], line(), PIXELS] });
  const order = [];
  const result = await readWith(inFlatpak(), ask(file, { onFacts: (facts) => order.push(facts) }));
  assert.deepEqual([result.kind, order, held.last.every((byte) => byte === 7)], ["picture", [TOLD], true]);
  assert.deepEqual(runs().map((run) => run.args.join(" ")).sort(), [
    "--in-flatpak --facts --page 1 --kinds jpeg,pdf",
    "--in-flatpak --fit 6x5 --page 1 --kinds jpeg,pdf",
  ]);
  result.image.release();
});

test("in a Flatpak: the helper's words are the answer, and no sandbox is failed", async (t) => {
  for (const [word, kind] of [["damaged", "damaged"], ["unsupported", "unsupported"], ["cannotConfine", "failed"]]) {
    const { file } = await script(t, ["line", { protocol: 1, error: word }], ["exit", 1]);
    const { result } = await logged(t, () => readWith(inFlatpak(), ask(file)));
    assert.deepEqual(result, { kind }, word);
  }
});

for (const [when, how, why] of [
  ["the portal refuses", { wrong: ["refuse"] }, /it ended with no answer: "flatpak-spawn: Portal call failed: The name is not activatable"\n$/],
  ["flatpak-spawn cannot be started", { spawn: join(dir, "missing") }, /it could not be started: "ENOENT"\n$/],
]) {
  test(`in a Flatpak where ${when}: failed, said once in the log, and nothing is decoded`, async (t) => {
    const { file, runs } = await script(t, line(), PIXELS);
    const readWith = await fresh(when);
    const { result, said } = await logged(t, async () => {
      const kinds = [];
      for (const more of [{}, {}, { onFacts: () => assert.fail("nothing is known of the file") }]) {
        kinds.push((await readWith(inFlatpak(how), ask(file, more))).kind);
      }
      return kinds;
    });
    assert.deepEqual(result, ["failed", "failed", "failed"]);
    assert.match(said, why);
    assert.equal(said.trim().split("\n").length, 1);
    assert.equal(runs().length, 0);
  });
}

test("in a Flatpak, twenty quick changes where a sandbox starts slowly: they do not pile up", async (t) => {
  const slow = await script(t, WAIT);
  const last = await script(t, line(), PIXELS);
  const note = join(dir, "sandboxes");
  writeFileSync(note, "");
  const helper = inFlatpak({ wrong: [`slow=${note}`] });
  const answers = [];
  let showing = new AbortController();
  for (let i = 0; i < 20; i++) {
    answers.push(readWith(helper, ask(slow.file, { signal: showing.signal, ...(i % 2 ? { onFacts: () => {} } : {}) })));
    await sleep(5);
    showing.abort();
    showing = new AbortController();
  }
  const shown = await readWith(helper, ask(last.file, { signal: showing.signal }));
  assert.equal(shown.kind, "picture");
  assert.ok((await Promise.all(answers)).every(({ kind }) => kind === "canceled"));
  let [now, most] = [0, 0];
  for (const what of readFileSync(note, "utf8").trim().split("\n")) {
    now += what === "start" ? 1 : -1;
    most = Math.max(most, now);
  }
  assert.ok(most > 1 && most <= 4, `${most} helpers at once`);
  shown.image.release();
});

test("in a Flatpak: four helpers at once, the others in line; each place that is freed lets one in, in order", async (t) => {
  const holding = [await scriptOf(t, { facts: [WAIT], steps: [WAIT] }), await script(t, WAIT), await script(t, WAIT)];
  const waiting = [await script(t, WAIT), await script(t, WAIT), await script(t, WAIT)];
  const signals = [...holding, ...waiting].map(() => new AbortController());
  const answers = [...holding, ...waiting].map(({ file }, i) =>
    readWith(inFlatpak(), ask(file, { signal: signals[i].signal, ...(i === 0 ? { onFacts: () => {} } : {}) })));
  const started = () => waiting.map(({ runs }) => runs().length);
  const settled = () => sleep(300).then(started);
  // The first has two.
  await until(() => holding.flatMap(({ runs }) => runs()).length === 4);
  assert.deepEqual(await settled(), [0, 0, 0]);
  signals[1].abort();
  await until(() => started()[0] === 1);
  assert.deepEqual(await settled(), [1, 0, 0], "one place, one start");
  signals[0].abort();
  await until(() => started()[2] === 1);
  assert.deepEqual(await settled(), [1, 1, 1], "both of the first one's");
  for (const signal of signals) signal.abort();
  assert.deepEqual((await Promise.all(answers)).map(({ kind }) => kind), Array(6).fill("canceled"));
});

test("in a Flatpak: one that is canceled in line is answered at once, and does not hold up the next", async (t) => {
  const holding = await Promise.all([1, 2, 3].map(() => script(t, WAIT)));
  const [two, one] = [await scriptOf(t, { facts: [WAIT], steps: [WAIT] }), await script(t, line(), PIXELS)];
  const [holds, showing] = [new AbortController(), new AbortController()];
  const answers = holding.map(({ file }) => readPixelsWith(inFlatpak(), ask(file, { signal: holds.signal })));
  await until(() => holding.every(({ runs }) => runs().length === 1));
  const needsTwo = readPixelsWith(inFlatpak(), ask(two.file, { signal: showing.signal, onFacts: () => {} }));
  const needsOne = readPixelsWith(inFlatpak(), ask(one.file));
  await sleep(200);
  assert.equal(one.runs().length, 0, "behind the one that needs two places");
  showing.abort();
  assert.equal((await needsTwo).kind, "canceled");
  const next = await Promise.race([needsOne, sleep(4000, { kind: "still in line" })]);
  assert.equal(next.kind, "pixels", "the one place was free all along");
  assert.equal(two.runs().length, 0);
  holds.abort();
  await Promise.all(answers);
});

for (const [when, steps] of Object.entries({
  "as it starts": undefined,
  "before its line": [WAIT],
  "in its pixels": [line(), ["bytes", 50], WAIT],
})) {
  test(`in a Flatpak: canceled ${when}, and answered once the helper has gone`, async (t) => {
    const { file, runs } = await scriptOf(t, { facts: [WAIT], steps: steps ?? [WAIT] });
    const showing = new AbortController();
    const answer = readWith(inFlatpak(), ask(file, { signal: showing.signal, onFacts: () => {} }));
    if (steps) {
      await until(() => runs().length === 2);
      await sleep(50);
      assert.ok(runs().every(({ pid }) => isRunning(pid)));
    } else {
      await sleep(20);
    }
    showing.abort();
    const { kind } = await answer;
    // At this moment, not a while later.
    assert.deepEqual([kind, runs().filter(({ pid }) => isRunning(pid)).length], ["canceled", 0]);
    assert.equal(held.count, 0);
  });
}

test("in a Flatpak: a helper that goes on with its output closed is sent the signal before it is given up", async (t) => {
  // It writes nothing: a write after the cancel would fail, and end it before the signal.
  const { file, runs } = await script(t, WAIT);
  const showing = new AbortController();
  const from = performance.now();
  const answer = readWith(inFlatpak({ wrong: ["deaf"] }), ask(file, { signal: showing.signal }), LONG_ENOUGH);
  await until(() => runs().length === 1);
  showing.abort();
  const { kind } = await answer;
  const ms = performance.now() - from;
  assert.deepEqual([kind, isRunning(runs()[0].pid)], ["canceled", false]);
  assert.ok(ms >= LONG_ENOUGH * 0.89, `${ms} ms`);
  const { result, said } = await logged(t, async () => (await fresh("deaf"))(inFlatpak({ wrong: ["deaf"] }), ask(file), 1000));
  assert.deepEqual(result, { kind: "failed" });
  assert.match(said, /it had not ended in time/);
});

test("in a Flatpak: a helper that nothing ends is given up, and its place is given back", async (t) => {
  const { file, runs } = await script(t, WAIT);
  t.after(() => runs().forEach(({ pid }) => process.kill(pid, "SIGKILL")));
  const showing = new AbortController();
  const answers = Array.from({ length: 6 }, () => readWith(inFlatpak({ wrong: ["stubborn"] }), ask(file, { signal: showing.signal }), LONG_ENOUGH));
  await until(() => runs().length === 4);
  showing.abort();
  assert.deepEqual((await Promise.all(answers)).map(({ kind }) => kind), Array(6).fill("canceled"));
  assert.ok(runs().every(({ pid }) => isRunning(pid)), "as the call says: it can outlive the answer");
  const next = await script(t, line(), PIXELS);
  assert.equal((await readPixelsWith(inFlatpak(), ask(next.file))).kind, "pixels");
});

test("one signal for many reads: none leaves a listener on it, whatever its end", async (t) => {
  const { signal } = new AbortController();
  const listeners = () => getEventListeners(signal, "abort").length;
  const good = await scriptOf(t, { facts: [["line", ALONE]], steps: [line(), PIXELS] });
  const bad = await script(t, ["exit", 1]);
  await logged(t, async () => {
    for (const helper of [STAND_IN, inFlatpak()]) {
      for (let i = 0; i < 50; i += 5) {
        const more = { signal, onFacts: () => {} };
        const reading = [
          readPixelsWith(helper, ask(good.file, { signal })), readPixelsWith(helper, ask(good.file, more)), readPixelsWith(helper, ask(bad.file, { signal })),
          readPixelsWith({ ...helper, command: [join(dir, "missing")] }, ask(good.file, { signal })),
          assert.rejects(readPixelsWith(helper, ask(good.file, { signal, onFacts: () => { throw new Error("the caller's"); } })), /the caller's/),
        ];
        await Promise.all(reading);
        assert.equal(listeners(), 0, `after ${i + 5} reads`);
      }
      const added = t.mock.method(signal, "addEventListener");
      await readPixelsWith(helper, ask(good.file, { signal }));
      assert.equal(added.mock.callCount(), 1, "and one is enough while there is room");
      added.mock.restore();
    }
  });
});

const ERROR = (word, more) => ["line", { protocol: 1, error: word, ...more }];
for (const [what, why, asked, steps] of [
  ["pixels and status 1", "its status", {}, [line(), PIXELS, ["exit", 1]]],
  ["pixels and status 9", "its status", {}, [line(), PIXELS, ["exit", 9]]],
  ["an error word and status 0", "its status", {}, [ERROR("damaged")]],
  ["an error word and status 2", "its status", {}, [ERROR("unsupported"), ["exit", 2]]],
  ["the facts alone for a picture", "it sent no pixels", {}, [["line", ALONE]]],
  ["no such page, of a page that is there", "how many pages", { page: 3 }, [ERROR("noSuchPage", { pages: 3 }), ["exit", 1]]],
  ["no answer and status 1", "no answer", {}, [["exit", 1]]],
]) {
  test(`not believed, here and in a Flatpak: ${what}`, async (t) => {
    const { file } = await script(t, ...steps);
    for (const helper of [STAND_IN, inFlatpak()]) {
      const readWith = await fresh(`${what} ${helper.isInFlatpak}`);
      const { result, said } = await logged(t, () => readWith(helper, ask(file, asked)));
      assert.deepEqual(result, { kind: "failed" });
      assert.ok(said.includes(why), said);
    }
  });
}

for (const [what, facts] of Object.entries({
  "with status 1": [["line", ALONE], ["exit", 1]],
  "with pixels": [line(), PIXELS],
  "with a picture's line alone": [line()],
})) {
  test(`facts that come ${what}: not told`, async (t) => {
    const { file } = await scriptOf(t, { facts, steps: [["wait", 300], ERROR("damaged"), ["exit", 1]] });
    const { order, answer } = askFacts(file);
    await answer;
    assert.deepEqual(order, ["damaged"]);
  });
}

test("every pixel, from an output that then fails: not believed", async (t) => {
  const { file } = await script(t, line(), PIXELS);
  const real = childProcess.spawn;
  const mock = t.mock.method(childProcess, "spawn", (...args) => {
    const child = real(...args);
    let length = 0;
    child.stdout.on("data", (piece) => {
      length += piece.length;
      if (length === JSON.stringify(FACTS).length + 1 + 96) child.stdout.destroy(new Error("cut"));
    });
    return child;
  });
  syncBuiltinESMExports();
  try {
    const { result, said } = await logged(t, () => readPixelsWith(STAND_IN, ask(file)));
    assert.deepEqual([result.kind, mock.mock.callCount()], ["failed", 1]);
    assert.match(said, /its output failed/);
  } finally {
    mock.mock.restore();
    syncBuiltinESMExports();
  }
});

test("the facts alone from the picture's own run: not told, since that run failed", async (t) => {
  const { file } = await scriptOf(t, { facts: [ERROR("damaged"), ["exit", 1]], steps: [["wait", 300], ["line", ALONE]] });
  const { order, answer } = askFacts(file);
  await logged(t, () => answer);
  assert.deepEqual(order, ["failed"]);
});

test("facts with room for a picture that nobody asked for: refused before the room is made", async (t) => {
  const large = { width: 5000, height: 5000 };
  const { file } = await scriptOf(t, { facts: [line(large), WAIT], steps: [WAIT] });
  const showing = new AbortController();
  const before = process.memoryUsage().arrayBuffers;
  const answer = readPixelsWith(STAND_IN, ask(file, { size: large, signal: showing.signal, onFacts: () => assert.fail() }));
  let most = 0;
  for (let i = 0; i < 50; i++) {
    await sleep(10);
    most = Math.max(most, process.memoryUsage().arrayBuffers - before);
  }
  showing.abort();
  await answer;
  assert.ok(most < 10_000_000, `${most} bytes`);
});

test("what the helper writes to its errors is in no answer, and in no log in production", async (t) => {
  const secret = "a-word-of-the-file";
  const files = [];
  for (const steps of [
    [["error", `${secret}\nmore\n`], ["exit", 1]], [["error", secret], line(), PIXELS],
    [["error", secret], ERROR("failed", { detail: `${secret}\u001b[1m` }), ["exit", 1]], [["error", secret.repeat(20_000)], ["exit", 1]],
  ]) {
    const [path, note] = [join(dir, `errors-${files.length}`), join(dir, "errors-note")];
    writeFileSync(path, JSON.stringify({ note, steps }));
    files.push(path);
  }
  // A process of its own, whose whole output is read: the helper must not write there by itself either.
  const program = `
    import { open } from "node:fs/promises";
    const { readPixelsWith } = await import(${JSON.stringify(BUNDLE)});
    for (const helper of ${JSON.stringify([STAND_IN, inFlatpak()])}) for (const path of ${JSON.stringify(files)}) {
      const file = await open(path, "r");
      const { pixels, ...answer } = await readPixelsWith(helper, { file, size: { width: 6, height: 5 }, fit: "contain", formats: ["jpeg"], isBackground: false, signal: new AbortController().signal });
      await file.close();
      console.log(JSON.stringify(answer));
    }`;
  const run = (NODE_ENV) => {
    const { stdout, stderr } = spawnSync(process.execPath, ["--input-type=module", "-e", program], { env: { ...process.env, NODE_ENV }, encoding: "utf8" });
    assert.deepEqual(stdout.trim().split("\n").map((one) => JSON.parse(one).kind), Array(2).fill(["failed", "pixels", "failed", "failed"]).flat(), stderr);
    assert.ok(!stdout.includes(secret));
    return stderr.trim().split("\n");
  };
  const inProduction = run("production");
  assert.ok(inProduction.every((one) => /^\[pictures\] no picture from the picture helper: it (ended with no answer|answered failed)$/.test(one)), inProduction.join("\n"));
  // A developer sees the first line, once for each sentence, with nothing a terminal would act on.
  const seen = run("development").filter((one) => one.includes(secret));
  assert.deepEqual(seen.map((one) => one.replace(/^.*helper: /, "")), [`it ended with no answer: "${secret}"`, `it answered failed: "${secret}?[1m"`]);
});

test("no open files are left: failed, never an error of ours", async (t) => {
  // In a process of its own, with 40 of them at most: from none to twelve left when it asks.
  const path = join(dir, "none-left");
  writeFileSync(path, JSON.stringify({ note: join(dir, "none-left-note"), facts: [["line", ALONE]], steps: [line(), PIXELS] }));
  const program = `
    import { closeSync, openSync } from "node:fs";
    import { open } from "node:fs/promises";
    const { readPixelsWith } = await import(${JSON.stringify(BUNDLE)});
    const file = await open(${JSON.stringify(path)}, "r");
    const kinds = new Set();
    for (const helper of ${JSON.stringify([STAND_IN, inFlatpak()])}) for (const onFacts of [undefined, () => {}]) for (let left = 0; left <= 12; left++) {
      const taken = [];
      try { for (;;) taken.push(openSync("/dev/null", "r")); } catch {}
      for (const fd of taken.splice(0, left)) closeSync(fd);
      const reading = readPixelsWith(helper, { file, size: { width: 6, height: 5 }, fit: "contain", formats: ["jpeg"], isBackground: false, signal: new AbortController().signal, onFacts });
      const { kind } = await reading;
      taken.forEach((fd) => closeSync(fd));
      kinds.add(kind);
    }
    console.log([...kinds].sort().join());`;
  const { stdout, stderr } = spawnSync("/bin/sh", ["-c", 'ulimit -n 40; exec "$0" "$@"', process.execPath, "--input-type=module", "-e", program], { env: { ...process.env, NODE_ENV: "development" }, encoding: "utf8" });
  assert.equal(stdout.trim(), "failed,pixels", stderr);
  assert.match(stderr, /it could not be started: "EMFILE"/);
  assert.match(stderr, /could not be opened again: "EMFILE"/);
});

test("the helper's open file is its own: it moves nothing of the caller's, and cannot write", { skip: process.platform !== "linux" && "Linux alone opens it anew" }, async (t) => {
  const { file, runs } = await script(t, ["use the file"], line(), PIXELS);
  const writable = await open(file.path ?? `/proc/self/fd/${file.fd}`, "r+");
  t.after(() => writable.close());
  for (const one of [file, writable]) {
    assert.equal((await readPixelsWith(STAND_IN, ask(one))).kind, "pixels");
    const { buffer, bytesRead } = await one.read(Buffer.alloc(1), 0, 1, null);
    assert.deepEqual([bytesRead, buffer.toString()], [1, "{"], "still at its start");
  }
  assert.deepEqual(runs().filter((run) => "access" in run), Array(2).fill({ isWritten: false, access: 0 }));
});

test("where there is no decoder: unsupported", async (t) => {
  const { file } = await script(t);
  assert.deepEqual(await readWith(undefined, ask(file)), { kind: "unsupported" });
  if (process.platform !== "linux") assert.deepEqual(await readPicture(ask(file)), { kind: "unsupported" });
});

test("a caller's mistake rejects, and starts nothing", async (t) => {
  const { file, runs } = await script(t, line(), PIXELS);
  const wrong = {
    "a page of 0": { page: 0 }, "a page of 1.5": { page: 1.5 }, "no format": { formats: [] },
    "a side of 0": { size: { width: 0, height: 5 } }, "a side that is no number": { size: { width: NaN, height: 5 } },
    "a cover too large": { fit: "cover", size: { width: 8193, height: 1 } }, "a cover over 128 MiB": { fit: "cover", size: { width: 8000, height: 8000 } },
    "a closed file": { file: { fd: -1, close: async () => {} } },
  };
  for (const [what, more] of Object.entries(wrong)) {
    await assert.rejects(readWith(STAND_IN, ask(file, more)), /^(TypeError|RangeError): pictures: /, what);
  }
  assert.equal(runs().length, 0);
});
