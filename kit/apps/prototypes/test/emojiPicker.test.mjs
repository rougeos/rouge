// The emoji picker prototype's pure parts (emoji-picker/, T616): the made-up catalog, the skin
// tones, the search and its order, and the grid's rows and arrow keys.
import { test } from "node:test";
import assert from "node:assert/strict";
import { CATEGORIES, withTone } from "../emoji-picker/emoji.ts";
import { SAMPLE } from "../emoji-picker/sample.ts";
import { buildIndex, fold, search } from "../emoji-picker/search.ts";
import { keepPlaces } from "../emoji-picker/places.ts";
import { gridOf, move } from "../emoji-picker/rows.ts";
import { fullCatalog } from "../emoji-picker/fullCatalog.ts";

const RGI = /^\p{RGI_Emoji}$/v;
const MODIFIER_BASE = /^\p{Emoji_Modifier_Base}/u;
const index = buildIndex(SAMPLE);
const names = (q, uses = new Map()) => search(index, q, uses).map((e) => e.name);
const text = { title: (id) => id, glyph: (e) => e.text, label: (e) => e.name };

test("the sample: about 370 emoji, each an emoji, none twice, every category filled", () => {
  assert.ok(SAMPLE.length >= 250 && SAMPLE.length <= 400, `${SAMPLE.length}`);
  assert.equal(new Set(SAMPLE.map((e) => e.text)).size, SAMPLE.length);
  for (const e of SAMPLE) {
    assert.ok(RGI.test(e.text), `${e.name} is not an emoji as written`);
    assert.ok(e.keywords.length > 0, e.name);
  }
  for (const c of CATEGORIES) {
    assert.ok(SAMPLE.some((e) => e.category === c), c);
  }
});

test("a tone is offered exactly where the toned form is an emoji", () => {
  for (const e of SAMPLE) {
    assert.equal(e.hasTones, MODIFIER_BASE.test(e.text) && RGI.test(withTone(e.text, 3)), e.name);
    if (e.hasTones) {
      for (const tone of [1, 2, 3, 4, 5]) {
        assert.ok(RGI.test(withTone(e.text, tone)), `${e.name} in tone ${tone}`);
      }
    }
  }
  assert.equal(withTone("✌️", 3), "✌\u{1F3FD}");
  assert.equal(withTone("👍", 0), "👍");
});

test("search: the start of a word, of the name first", () => {
  assert.equal(names("thu")[0], "Thumbs up");
  assert.deepEqual(names("thumbs").slice(0, 2), ["Thumbs up", "Thumbs down"]);
  assert.equal(names("thumbs d")[0], "Thumbs down");
  assert.equal(names("heart")[0], "Heart hands");
  assert.deepEqual(names("❤"), ["Red heart"], "a pasted emoji finds itself");
  assert.ok(names("love").includes("Red heart"), "a keyword finds it");
  assert.ok(names("ball").includes("Basketball"), "inside a name from three letters");
  assert.ok(!names("al").includes("Basketball"), "not from two");
  assert.deepEqual(names("zzqx"), []);
  assert.deepEqual(names("   "), []);
});

test("search: case, accents and punctuation do not matter", () => {
  assert.equal(fold("Jack-o'-Lantern"), "jack o lantern");
  assert.equal(fold("Café  Crème"), "cafe creme");
  assert.equal(names("JACK O")[0], "Jack-o'-lantern");
  assert.equal(names("upside down")[0], "Upside-down face");
});

test("search: what is used often is lifted, never past a match in the name", () => {
  const plain = names("smile");
  assert.equal(plain[0], "Smile with happy eyes", "the name starts with it");
  assert.ok(plain.indexOf("Wide smile") < plain.indexOf("Warm smile"), "equals in the catalog's order");
  assert.equal(names("smile", new Map([["😊", 5]]))[0], "Warm smile", "a favorite passes a name's start");
  assert.equal(names("heart")[0], "Heart hands");
  assert.equal(names("heart", new Map([["❤️", 20]]))[0], "Red heart");
  assert.equal(names("love")[0], "I love you hand", "a word of the name");
  assert.equal(names("love", new Map([["❤️", 1000]]))[0], "I love you hand", "a keyword never passes it");
});

test("search: a script written without spaces is found inside the words", () => {
  const kanji = buildIndex([{ text: "🍣", name: "寿司", keywords: ["魚"], category: "food", hasTones: false }]);
  assert.equal(search(kanji, "司", new Map()).length, 1);
});

test("the grid: rows of a fixed width under headers, and the arrows between them", () => {
  const a = SAMPLE.slice(0, 11);
  const b = SAMPLE.slice(11, 14);
  const grid = gridOf([{ id: "smileys", emoji: a }, { id: "people", emoji: b }], 5, "smileys:😀", text);
  // h, 5, 5, 1, h, 3
  assert.deepEqual(grid.records.map((r) => (r.isHeader ? "h" : String([0, 1, 2, 3, 4].filter((i) => r[`c${i}`] !== "").length))), ["h", "5", "5", "1", "h", "3"]);
  assert.equal(grid.records[1].sel, 0);
  assert.equal(grid.records[2].sel, -1);
  const key = (e, s = "smileys") => `${s}:${e.text}`;
  assert.equal(move(grid, key(a[4]), "ArrowRight", 3, false), key(a[5]), "right wraps to the next row");
  assert.equal(move(grid, key(a[5]), "ArrowLeft", 3, true), key(a[6]), "right to left: left moves on");
  assert.equal(move(grid, key(a[8]), "ArrowDown", 3, false), key(a[10]), "down to a shorter row: its last cell");
  assert.equal(move(grid, key(a[10]), "ArrowDown", 3, false), key(b[0], "people"), "down across a header");
  assert.equal(move(grid, key(b[2], "people"), "ArrowUp", 3, false), key(a[10]));
  assert.equal(move(grid, undefined, "ArrowDown", 3, false), key(a[0]), "nothing selected: the first");
  assert.equal(move(grid, key(a[0]), "End", 3, false), key(b[2], "people"));
  assert.equal(grid.places.get(key(a[7])).record, grid.records[2].key);
});

test("search results stand alone, with no header", () => {
  const grid = gridOf([{ id: "results", emoji: SAMPLE.slice(0, 3) }], 8, undefined, text);
  assert.equal(grid.records.length, 1);
  assert.equal(grid.headers.size, 0);
});

test("frequently used: each keeps its place, and a newcomer takes the place of one that fell out", () => {
  assert.deepEqual(keepPlaces([], ["a", "b", "c", "d"], 3), ["a", "b", "c"], "the first time: by use");
  assert.deepEqual(keepPlaces(["a", "b", "c"], ["c", "b", "a", "d"], 3), ["a", "b", "c"], "a change of rank moves none");
  assert.deepEqual(keepPlaces(["a", "b", "c"], ["d", "c", "a", "b"], 3), ["a", "d", "c"]);
  assert.deepEqual(keepPlaces(["a"], ["b", "a"], 3), ["a", "b"], "room left: added at the end");
  assert.deepEqual(keepPlaces(["a", "b", "c"], ["c", "a"], 3), ["a", "c"], "one forgotten leaves no hole");
});

test("the full count: the runtime's emoji with made-up words", () => {
  const full = fullCatalog();
  assert.ok(full.length > 3500, `${full.length}`);
  assert.equal(new Set(full.map((e) => e.text)).size, full.length);
});
