// What a stranger's text is made into before the question shows it.
import assert from "node:assert/strict";
import test from "node:test";
import { named, plain, quoted } from "../src/plainText.ts";

test("a stranger's text breaks no line, turns no writing around and is set apart", () => {
  assert.equal(plain("one\ntwo\r\n\tthree\u2028four\u0007"), "\u2068one two three four \u2069");
  assert.equal(plain("a\u202Eb\u2066c\u2069d\u200Fe\u061C"), "\u2068abcde\u2069");
});

test("a stranger's reason does not end our quotes", () => {
  assert.equal(quoted("x” and more: “y\" «z» 「w」"), "\u2068x' and more: 'y' 'z' 'w'\u2069");
});

test("a stranger's name is short, ends no quotes, and is empty where nothing of it is seen", () => {
  assert.equal(named("x” ❝y❞ \u200B"), "\u2068x' 'y'\u2069");
  assert.equal(named("n".repeat(200)), `\u2068${"n".repeat(40)}…\u2069`);
  assert.equal(named("\u200B\u2800"), "\u2068\u2069");
});
