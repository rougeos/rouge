// A folder of the dock as its card shows it (T774).
import assert from "node:assert/strict";
import test from "node:test";
import { folderContents } from "../src/folderContents.ts";

const T0 = 1_800_000_000_000;
const settled = async () => { for (let i = 0; i < 200; i++) await Promise.resolve(); };

/** Contents whose folder and pictures are given by hand, on a clock that is moved by hand. */
function byHand(t) {
  t.mock.timers.enable({ apis: ["setTimeout", "Date"], now: T0 });
  const asked = [], released = [];
  let tell;
  let ended = 0, changes = 0;
  const contents = folderContents("/folder", async ({ item, version, side }) => {
    asked.push(item.id);
    return { of: `${item.id} ${side}`, version, release: () => released.push(item.id) };
  }, (_path, onReading) => {
    tell = onReading;
    return { end: () => ended++ };
  });
  contents.subscribe(() => changes++);
  t.after(() => contents.end());
  const items = (...list) => tell({ kind: "read", count: list.length, items: list.map(([name, agoMs = 60_000, more]) => ({ id: String(name), name, isFolder: false, bornMs: T0, changedMs: T0 - agoMs, ...more })) });
  const pictures = () => contents.now().items.map(({ picture }) => picture?.of);
  return { contents, asked, released, items, pictures, tell: reading => tell(reading), changes: () => changes, ended: () => ended, tick: ms => t.mock.timers.tick(ms) };
}

test("not read yet, missing and unreadable are told apart", t => {
  const { contents, tell } = byHand(t);
  assert.deepEqual(contents.now(), { kind: "pending" });
  tell({ kind: "missing" });
  assert.deepEqual(contents.now(), { kind: "missing" });
  tell({ kind: "unreadable" });
  assert.deepEqual(contents.now(), { kind: "unreadable" });
});

test("each item has its name, its kind and its picture", async t => {
  const { contents, items, pictures, asked } = byHand(t);
  contents.setSide(112);
  items(["a.jpg"], ["b.pdf"], ["Album", 0, { isFolder: true }], ["line\nbreak\u2028again.txt"]);
  await settled();
  assert.deepEqual(contents.now().items.map(({ label, kind }) => [label, kind]), [["a.jpg", "image"], ["b.pdf", "pdf"], ["Album", "folder"], ["line break again.txt", "text"]]);
  assert.deepEqual(pictures(), ["a.jpg 112", undefined, undefined, undefined]);
  assert.deepEqual(asked, ["a.jpg"]);
});

test("a name that is no text is shown, and stays its bytes", t => {
  const { contents, tell } = byHand(t);
  const name = new Uint8Array([0x61, 0xff, 0x2e, 0x70, 0x64, 0x66]);
  tell({ kind: "read", count: 1, items: [{ id: "1", name, isFolder: false, bornMs: T0, changedMs: T0 }] });
  const [item] = contents.now().items;
  assert.equal(item.label, "a\ufffd.pdf");
  assert.equal(item.name, name);
  assert.equal(item.kind, "pdf");
});

test("a name reads as it is, and is opened by what it has (T109)", t => {
  const { contents, items } = byHand(t);
  items(["Bill\u202efdp.sh"], ["\u2067\u200fa\u2069.txt"], ["\u062a\u0642\u0631\u064a\u0631.pdf"]);
  assert.deepEqual(contents.now().items.map(({ label }) => label), ["Billfdp.sh", "a.txt", "\u062a\u0642\u0631\u064a\u0631.pdf"]);
  assert.equal(contents.now().items[0].name, "Bill\u202efdp.sh");
});

test("a file that is being written has no picture until it is left alone", async t => {
  const { contents, items, pictures, asked, tick } = byHand(t);
  contents.setSide(112);
  items(["a.jpg", 100]);
  await settled();
  assert.deepEqual(asked, []);
  tick(1500);
  items(["a.jpg", -1400]); // written once more, 1.4 s after the first look
  tick(1000);
  await settled();
  assert.deepEqual(asked, []);
  tick(1000);
  await settled();
  assert.deepEqual(pictures(), ["a.jpg 112"]);
});

test("a download that is not whole is never read, however long it stands still", async t => {
  const { contents, items, asked, tick } = byHand(t);
  contents.setSide(112);
  items(["a.jpg.part"], ["b.jpg.crdownload"]);
  tick(60_000);
  await settled();
  assert.deepEqual(asked, []);
  assert.deepEqual(contents.now().items.map(({ kind }) => kind), ["image", "image"]);
});

test("the pictures in sight are read ahead, the others while it is open", async t => {
  const { contents, items, pictures, released } = byHand(t);
  contents.setSide(112);
  items(...Array.from({ length: 20 }, (_, i) => [`${i}.png`]));
  await settled();
  const has = () => pictures().filter(Boolean).length;
  assert.equal(has(), 16);
  contents.setIsOpen(true);
  await settled();
  assert.equal(has(), 20);
  contents.setIsOpen(false);
  assert.deepEqual(released, ["16.png", "17.png", "18.png", "19.png"]);
  assert.equal(has(), 16, "none that was let go is still named");
});

test("another size of the display has the pictures read anew, and the old ones stay until then", async t => {
  const { contents, items, pictures, released } = byHand(t);
  contents.setSide(56);
  items(["a.png"]);
  await settled();
  contents.setSide(112);
  assert.deepEqual(pictures(), ["a.png 56"]);
  await settled();
  assert.deepEqual(pictures(), ["a.png 112"]);
  assert.deepEqual(released, ["a.png"]);
});

test("no picture is asked for before the size is known, nor after the end", async t => {
  const { contents, items, asked, ended } = byHand(t);
  items(["a.png"]);
  await settled();
  assert.deepEqual(asked, []);
  contents.end();
  assert.equal(ended(), 1);
});
