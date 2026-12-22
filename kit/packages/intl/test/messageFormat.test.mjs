// The MF2 subset (src/messageFormat.ts): parse, the canonical form ids are made from, selection
// and formatting with English's rules; and every unsupported feature an error that names it. Run
// with Node's type stripping.
import { test } from "node:test";
import assert from "node:assert/strict";
import { formatMessage, MessageSyntaxError, parseMessage, writeMessage } from "../src/messageFormat.ts";
import { ENGLISH } from "../src/language.ts";

const text = (source, values = {}) =>
  formatMessage(parseMessage(source), values, ENGLISH).map((p) => (p.kind === "text" ? p.value : `<${p.markup}:${p.name}>`)).join("");

const FILES = [".input {$count :integer}", ".match $count", "0 {{No files selected}}", "one {{{$count} file selected}}", "* {{{$count} files selected}}"].join("\n");

test("messages are written back in their canonical form, unchanged", () => {
  for (const source of [
    "Welcome back",
    "Last synced by {$name} at {$syncedAt}",
    "Press {#key}Return{/key} to save, or {#link}read the help{/link}.",
    "Tap {#icon/} to share.",
    "Braces in text: \\{ and \\} and a backslash \\\\",
    "A literal {|in bars|} and a number {42}",
    "{$count :integer} done",
    FILES,
    ".input {$place :number select=ordinal}\n.match $place\none {{{$place}st}}\ntwo {{{$place}nd}}\nfew {{{$place}rd}}\n* {{{$place}th}}",
    ".input {$pronoun :string}\n.input {$count :integer}\n.match $pronoun $count\nshe one {{She shared a file}}\nshe * {{She shared {$count} files}}\n* one {{They shared a file}}\n* * {{They shared {$count} files}}",
    "{{.starts with a dot}}",
    "{{ starts with a space}}",
  ]) {
    assert.equal(writeMessage(parseMessage(source)), source, source);
  }
});

test("the canonical form is one form: spacing and quoting are normalized", () => {
  assert.equal(writeMessage(parseMessage(".input   {$n :integer}\n\n.match $n\n  one   {{a}}  *  {{b}}")), ".input {$n :integer}\n.match $n\none {{a}}\n* {{b}}");
  assert.equal(writeMessage(parseMessage("{{Hello}}")), "Hello");
  assert.equal(writeMessage(parseMessage("{ $name }")), "{$name}");
  assert.equal(writeMessage(parseMessage("{|plain|}")), "{plain}");
});

test("plurals: an exact value before its category, the category before *, numbers in English", () => {
  assert.equal(text(FILES, { count: 0 }), "No files selected");
  assert.equal(text(FILES, { count: 1 }), "1 file selected");
  assert.equal(text(FILES, { count: 2 }), "2 files selected");
  assert.equal(text(FILES, { count: 1204 }), "1,204 files selected");
  const exact = ".input {$n :integer}\n.match $n\none {{one}}\n1 {{exactly one}}\n* {{other}}";
  assert.equal(text(exact, { n: 1 }), "exactly one");
  assert.equal(text(exact, { n: 3 }), "other");
});

test("ordinals in English", () => {
  const m = ".input {$p :number select=ordinal}\n.match $p\none {{{$p}st}}\ntwo {{{$p}nd}}\nfew {{{$p}rd}}\n* {{{$p}th}}";
  assert.deepEqual([1, 2, 3, 4, 11, 12, 13, 21, 22, 23, 101, 111].map((p) => text(m, { p })), ["1st", "2nd", "3rd", "4th", "11th", "12th", "13th", "21st", "22nd", "23rd", "101st", "111th"]);
});

test("two selectors: the first decides, the second breaks its ties", () => {
  const m = ".input {$pronoun :string}\n.input {$count :integer}\n.match $pronoun $count\nshe one {{She shared a file}}\nshe * {{She shared {$count} files}}\n* one {{They shared a file}}\n* * {{They shared {$count} files}}";
  assert.equal(text(m, { pronoun: "she", count: 1 }), "She shared a file");
  assert.equal(text(m, { pronoun: "she", count: 3 }), "She shared 3 files");
  assert.equal(text(m, { pronoun: "he", count: 1 }), "They shared a file");
  assert.equal(text(m, { pronoun: "they", count: 5 }), "They shared 5 files");
});

test("a choice by name, and a value that is missing", () => {
  const m = ".input {$status :string}\n.match $status\nonline {{{$name} is online}}\naway {{{$name} is away}}\n* {{{$name} is offline}}";
  assert.equal(text(m, { status: "away", name: "Ada" }), "Ada is away");
  assert.equal(text(m, { status: "gone", name: "Ada" }), "Ada is offline");
  assert.equal(text(m, {}), "{$name} is offline", "MF2's fallback: the value's name, and the * variant");
});

test("markup is kept as parts around its words", () => {
  assert.equal(text("Press {#key}Return{/key} to save, or {#link}read the help{/link}."), "Press <open:key>Return<close:key> to save, or <open:link>read the help<close:link>.");
  assert.equal(text("Tap {#icon/} to share."), "Tap <standalone:icon> to share.");
});

test("what is not supported is an error that says so", () => {
  const cases = [
    [".local $x = {1}\n{{x}}", /\.local is not supported/],
    ["{$when :date}", /:date is not supported/],
    ["{$x :number @locale=fr}", /attributes/],
    ["{#link href=x}a{/link}", /options on markup/],
    ["{#link}open", /\{#link\} is opened and never closed/],
    ["a{/b}", /closes a tag that is not open/],
    ["{#a}{#b}x{/a}{/b}", /closes a tag that is not open/],
    [".input {$n :integer}\n.match $n\none {{a}}", /needs a variant whose keys are all \*/],
    [".input {$n :integer}\n.match $n\none two {{a}}\n* {{b}}", /2 keys for 1 selectors/],
    [".match $n\n* {{a}}", /declare it with \.input/],
    ["unescaped } brace", /written "\\}"/],
    ["{:integer}", /no value before it/],
    ["bad \\escape", /backslash escapes only/],
  ];
  for (const [source, expected] of cases) {
    assert.throws(() => parseMessage(source), (e) => e instanceof MessageSyntaxError && expected.test(e.message), source);
  }
});
