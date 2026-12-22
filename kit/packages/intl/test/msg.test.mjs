// The message value and what makes it (src/msg.ts, t.ts, forms.ts and the components), run with
// Node's type stripping: as text, as React children, in the pseudo-language, and as it draws
// where the build did not run.
import { test } from "node:test";
import assert from "node:assert/strict";
import { createElement, isValidElement } from "react";
import { isMsg, MESSAGE, msg, Ordinal, Plural, plural, select, Select, setLanguage, t, Tr } from "../src/index.ts";
import { formsMessage } from "../src/forms.ts";

test("a message value is text where it is shown", () => {
  const m = msg("Hk3s9QpA", "Last synced by {$name}", { name: "Ada" });
  assert.equal(String(m), "Last synced by Ada");
  assert.equal(`${m}`, "Last synced by Ada");
  assert.equal(m.id, "Hk3s9QpA");
  assert.ok(isMsg(m));
  assert.ok(!isMsg("Last synced by Ada"));
  assert.equal(m[MESSAGE], true);
  assert.equal(MESSAGE, Symbol.for("rouge-kit.message"), "the reconciler knows a message by this symbol, without importing the package");
});

test("as React children: its text, or its text with the elements of its markup around their words", () => {
  assert.deepEqual([...msg(undefined, "Welcome back")], ["Welcome back"]);
  const key = createElement("text", { tw: "bold" });
  const icon = createElement("icon", { glyph: "share" });
  const nodes = [...msg(undefined, "Press {#key}Return{/key} to save {#icon/}", {}, { key, icon })];
  assert.equal(nodes.length, 4);
  assert.equal(nodes[0], "Press ");
  assert.ok(isValidElement(nodes[1]));
  assert.equal(nodes[1].type, "text");
  assert.equal(nodes[1].props.tw, "bold");
  assert.equal(nodes[1].props.children, "Return");
  assert.equal(nodes[2], " to save ");
  assert.equal(nodes[3].type, "icon");
  assert.notEqual(nodes[1].key, nodes[3].key, "each element of a sentence has its own key");
  assert.equal(String(msg(undefined, "Press {#key}Return{/key} to save", {}, { key })), "Press Return to save");
});

test("t, where the build did not run: values numbered, no id; t.string is text now", () => {
  const name = "Notes";
  const m = t`${name} — Edited`;
  assert.ok(isMsg(m));
  assert.equal(m.message, "{$_0} — Edited");
  assert.equal(m.id, undefined);
  assert.equal(String(m), "Notes — Edited");
  assert.equal(t.string`Copied from ${name}`, "Copied from Notes");
  assert.equal(t({ id: "open-verb", context: "verb" })`Open`.id, "open-verb");
  assert.equal(t.string({ context: "verb" })`Open`, "Open");
  assert.equal(String(t`Braces {stay} text`), "Braces {stay} text");
});

test("the function forms, alone and inside t", () => {
  assert.equal(String(plural(1, { one: "# task", other: "# tasks" })), "1 task");
  assert.equal(String(plural(3, { one: "# task", other: "# tasks" })), "3 tasks");
  assert.equal(String(plural(0, { _0: "No tasks", one: "# task", other: "# tasks" })), "No tasks");
  const count = 3;
  assert.equal(String(t`${plural(count, { one: "# task", other: "# tasks" })} will be deleted.`), "3 tasks will be deleted.");
  assert.equal(String(select("away", { away: "away", other: "offline" })), "away");
  assert.equal(formsMessage("plural", "value", { _0: "none", one: "# file", other: "# files" }), ".input {$value :integer}\n.match $value\n0 {{none}}\none {{{$value} file}}\n* {{{$value} files}}");
  assert.equal(formsMessage("ordinal", "place", { one: "#st", two: "#nd", few: "#rd", other: "#th" }), ".input {$place :integer select=ordinal}\n.match $place\none {{{$place}st}}\ntwo {{{$place}nd}}\nfew {{{$place}rd}}\n* {{{$place}th}}");
});

test("the components, where the build did not run: the English form", () => {
  assert.equal(Tr({ children: "Welcome back" }), "Welcome back");
  assert.equal(Plural({ value: 0, _0: "No files", one: "# file", other: "# files" }), "No files");
  assert.equal(Plural({ value: 1, one: "# file", other: "# files" }), "1 file");
  assert.equal(Plural({ value: 1204, one: "# file", other: "# files" }), "1,204 files");
  assert.equal(Ordinal({ value: 22, one: "#st", two: "#nd", few: "#rd", other: "#th" }), "22nd");
  assert.equal(Select({ value: "away", away: "is away", other: "is offline" }), "is away");
  assert.equal(Select({ value: "gone", away: "is away", other: "is offline" }), "is offline");
});

test("the pseudo-language: words accented, values as they are, lengthened and bracketed", () => {
  setLanguage("pseudo-long");
  try {
    assert.equal(String(msg(undefined, "Save")), "⟦Šåvé····⟧");
    assert.equal(String(msg(undefined, "Hello {$name}", { name: "Ada" })), "⟦Ĥéļļö Ada·········⟧");
    assert.equal(String(plural(2, { one: "# task", other: "# tasks" })), "⟦2 ţåšķš·······⟧");
    const nodes = [...msg(undefined, "Press {#key}Return{/key}", {}, { key: createElement("text") })];
    assert.equal(nodes[0], "⟦Pŕéšš ");
    assert.equal(nodes[1].props.children, "Ŕéţûŕñ");
    assert.match(nodes[2], /^·+⟧$/);
  } finally {
    setLanguage("en");
  }
  assert.equal(String(msg(undefined, "Save")), "Save");
});
