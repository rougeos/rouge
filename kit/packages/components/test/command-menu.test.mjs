// A menu tree of commands, made the entries that a menu draws.
import assert from "node:assert/strict";
import { test } from "node:test";
import { commandEntries } from "../src/command-menu.ts";

const line = { kind: "separator" };
const row = (value, state) => ({ kind: "command", value, id: value, title: value, isEnabled: true, isRole: false, ...state });
const short = (entries) => entries.map((entry) => ("separator" in entry ? "-" : entry.submenu ? [entry.value, short(entry.submenu)] : entry.value));

test("a row that its handler leaves out leaves no line behind it", () => {
  const out = { isHidden: true };
  assert.deepEqual(short(commandEntries([row("a"), line, row("b", out), line, row("c")])), ["a", "-", "c"]);
  assert.deepEqual(short(commandEntries([row("a", out), line, row("b"), line, row("c", out)])), ["b"]);
  assert.deepEqual(short(commandEntries([{ kind: "submenu", value: "more", title: "More", items: [row("a"), line, row("b", out)] }])), [["more", ["a"]]]);
  assert.deepEqual(commandEntries([row("a", out), line]), []);
});

test("a row that cannot run stays, disabled, with its lines", () => {
  const entries = commandEntries([row("a"), line, row("b", { isEnabled: false })]);
  assert.deepEqual(short(entries), ["a", "-", "b"]);
  assert.equal(entries[2].isDisabled, true);
});
