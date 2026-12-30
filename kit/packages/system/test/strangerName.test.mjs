// What a name that somebody else chose is made into before it is shown (strangerName.ts).
import assert from "node:assert/strict";
import test from "node:test";
import { foreignName, unquoted } from "../src/strangerName.ts";

const bare = said => foreignName(said)?.replace(/^\u2068|\u2069$/g, "");

test("a foreign name is one line, set apart, and turns no writing around", () => {
  assert.equal(foreignName(" one\ntwo\t\u202Ethree\u2066 "), "\u2068one two three\u2069");
});

test("it cannot close our quotes, and keeps its apostrophes", () => {
  assert.equal(bare('a” “b" «c» 「d」 『e』 ＂f〞 ❝g❞ ʺh″'), "a' 'b' 'c' 'd' 'e' 'f' 'g' 'h'");
  assert.equal(unquoted("„x‟ Bob’s ‘y’"), "'x' Bob’s ‘y’");
  assert.equal(bare("Bob’s phone"), "Bob’s phone");
});

test("a long one is cut as it is seen, and marks are not piled on a letter", () => {
  assert.equal(bare("x".repeat(200)), `${"x".repeat(40)}…`);
  assert.equal(bare("👩‍👩‍👧".repeat(40)), "👩‍👩‍👧".repeat(40));
  assert.equal([...bare(`a${"\u0301".repeat(50)}`)].length, 4);
});

test("one of which nothing is seen is none", () => {
  for (const said of [undefined, "", "  ", "\u200B\u2800\u200D", "\uFEFF"]) {
    assert.equal(foreignName(said), undefined);
  }
});
