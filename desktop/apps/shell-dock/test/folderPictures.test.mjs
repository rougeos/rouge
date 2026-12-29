// The small pictures of a folder's files: which are read, in what order, and what is let go (T774).
import assert from "node:assert/strict";
import test from "node:test";
import { setImmediate as settled } from "node:timers/promises";
import { fileKind, isArriving, pictureFormat } from "../src/fileKind.ts";
import { folderPictures } from "../src/folderPictures.ts";

/** Pictures that are given by hand: `give(id)`, `give(id, false)` for a file with none. */
function byHand() {
  const asked = [], released = [];
  let changes = 0;
  const pictures = folderPictures(
    ({ id, version }, signal) => new Promise(resolve => asked.push({ id, version, signal, resolve })),
    () => changes++,
  );
  const give = async (id, has = true) => {
    const one = asked.findLast(ask => ask.id === id);
    one.resolve(has ? { of: `${id}@${one.version}`, release: () => released.push(`${id}@${one.version}`) } : undefined);
    await settled();
  };
  const want = (...files) => pictures.want(new Set(files.map(([id]) => id)), files.filter(([, version]) => version).map(([id, version]) => ({ id, version })));
  return { pictures, asked, released, give, want, changes: () => changes, ids: () => asked.map(({ id }) => id) };
}

test("two at a time, the first of the card first", async () => {
  const { ids, give, want, pictures } = byHand();
  want(["a", "1"], ["b", "1"], ["c", "1"], ["d", "1"]);
  assert.deepEqual(ids(), ["a", "b"]);
  await give("b");
  assert.deepEqual(ids(), ["a", "b", "c"]);
  assert.equal(pictures.of("b").of, "b@1");
  assert.equal(pictures.of("a"), undefined);
});

test("a file that changes keeps its picture until there is a new one", async () => {
  const { give, want, pictures, released } = byHand();
  want(["a", "1"]);
  await give("a");
  want(["a", undefined]); // it is being written: shown, and not read
  assert.equal(pictures.of("a").of, "a@1");
  want(["a", "2"]);
  assert.equal(pictures.of("a").of, "a@1");
  assert.deepEqual(released, []);
  await give("a");
  assert.equal(pictures.of("a").of, "a@2");
  assert.deepEqual(released, ["a@1"]);
});

test("a file that is gone is read no more, and its picture is let go", async () => {
  const { asked, give, want, pictures, released } = byHand();
  want(["a", "1"], ["b", "1"], ["c", "1"]);
  await give("a");
  want(["c", "1"]);
  assert.deepEqual(released, ["a@1"]);
  assert.equal(asked[1].signal.aborted, true);
  await give("b"); // it came all the same
  assert.deepEqual(released, ["a@1", "b@1"]);
  assert.equal(pictures.of("b"), undefined);
});

test("one that has no picture is asked for once, and nobody is told", async () => {
  const { ids, give, want, changes } = byHand();
  want(["a", "1"]);
  await give("a", false);
  want(["a", "1"]);
  assert.deepEqual(ids(), ["a"]);
  assert.equal(changes(), 0);
});

test("the end lets all of them go", async () => {
  const { asked, give, want, pictures, released } = byHand();
  want(["a", "1"], ["b", "1"]);
  await give("a");
  pictures.end();
  assert.deepEqual(released, ["a@1"]);
  assert.equal(asked[1].signal.aborted, true);
});

test("the kind of a file by its name", () => {
  assert.deepEqual(["a.PDF", "b.tar.gz", "c", ".bashrc", "d.mp4.part", "e.crdownload", "f.xyz"].map(fileKind), ["pdf", "archive", undefined, undefined, "video", undefined, undefined]);
  assert.deepEqual(["a.JPG", "b.pdf", "c.jpg.part", "d.svg", "e.webp"].map(pictureFormat), ["jpeg", undefined, undefined, "svg", undefined]);
  assert.deepEqual(["a.jpg.part", "Unconfirmed 1.crdownload", "part"].map(isArriving), [true, true, false]);
});
