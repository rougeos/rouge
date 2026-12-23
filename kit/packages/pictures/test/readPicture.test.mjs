// `readPicture` against a program of the test's own in the helper's place (standIn.mjs), started as
// the helper is: what it is asked, what is believed of its answer, and how it is ended. The native
// module is a stand-in too, which counts the pictures held. What the real helper does with real
// files is checked where it is, on the base's image.
import { after, test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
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
const { PICTURE_FORMATS, decodedImage, helperInFlatpak, readPicture, readPixels, readPixelsWith, readWith } = await import(pathToFileURL(join(dir, "pictures.mjs")).href);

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
  "a byte too few": ["before its last pixel", [line(), ["bytes", 95]]],
  "a byte too many": ["more than it said", [line(), ["bytes", 97]]],
  "output that never ends": ["more than it said", [line(), ["endless"]]],
  "good pixels and a status of 1": ["with status 1", [line(), PIXELS, ["exit", 1]]],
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
    assert.match(said, /had not ended after 1\.5 s/);
    assert.ok(ms >= 1490, `not before its time (${ms} ms)`);
    await until(() => !isRunning(runs()[0].pid));
    assert.equal(held.count, 0);
  });
}

test("a canceled call does not wait for good either, for a process that keeps the output open", async (t) => {
  const { file, runs } = await script(t, ["leave"], ["wait", 60_000]);
  const showing = new AbortController();
  const answer = readWith(STAND_IN, ask(file, { signal: showing.signal }), 2000);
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
  assert.match(said, /could not be started \(ENOENT\)/);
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
  ["the portal refuses", { wrong: ["refuse"] }, /portal did not start it: .*not activatable/],
  ["the helper is not there", { path: join(dir, "missing") }, /portal did not start it: .*no such program/],
  ["the platform has no flatpak-spawn", { spawn: join(dir, "missing") }, /could not be started \(ENOENT\)/],
]) {
  test(`in a Flatpak where ${when}: unsupported, said once in the log, and nothing is decoded`, async (t) => {
    const { file, runs } = await script(t, line(), PIXELS);
    const { result, said } = await logged(t, async () => {
      const kinds = [];
      for (const more of [{}, {}, { onFacts: () => assert.fail("nothing is known of the file") }]) {
        kinds.push((await readWith(inFlatpak(how), ask(file, more))).kind);
      }
      return kinds;
    });
    assert.deepEqual(result, ["unsupported", "unsupported", "unsupported"]);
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
    answers.push(readWith(helper, ask(slow.file, { signal: showing.signal })));
    await sleep(5);
    showing.abort();
    showing = new AbortController();
  }
  const shown = await readWith(helper, ask(last.file, { signal: showing.signal }));
  assert.equal(shown.kind, "picture");
  assert.ok((await Promise.all(answers)).every(({ kind }) => kind === "canceled"));
  const starts = readFileSync(note, "utf8").trim().split("\n").length;
  assert.equal(starts, 3, "two of the twenty, and the last");
  shown.image.release();
});

test("in a Flatpak: canceled, and answered once the portal has ended the helper", async (t) => {
  const { file, runs } = await scriptOf(t, { facts: [WAIT], steps: [line(), ["bytes", 50], WAIT] });
  const showing = new AbortController();
  const answer = readWith(inFlatpak(), ask(file, { signal: showing.signal, onFacts: () => {} }));
  await until(() => runs().length === 2);
  showing.abort();
  assert.deepEqual(await answer, { kind: "canceled" });
  // The output closes as the helper ends; its parent may not have looked yet.
  await until(() => runs().every(({ pid }) => !isRunning(pid)));
  assert.equal(held.count, 0);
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
