// What a document holds (src/readDocument.ts), against the cases that the editor's own reading is
// held to (crates/core/tests/document.rs reads the same file).
import { readFileSync } from "node:fs";
import { test } from "node:test";
import assert from "node:assert/strict";
import { plainDocument, readDocument } from "../src/readDocument.ts";

const { cases, plain, pieces, longest, count, hash } = JSON.parse(readFileSync(new URL("../../../crates/core/tests/document-lines.json", import.meta.url), "utf8"));

/** A line as the cases write it: what it is, its level, its number if it has one, its text. */
const written = line => {
  const kind = line.kind === "task" ? (line.isDone ? "done" : "open") : line.kind;
  return `${kind} ${line.level ?? 0} ${line.kind === "number" ? `${line.number}. ` : ""}${line.text}`;
};

test("each case is read as the editor reads it", () => {
  for (const { value, title, lines } of cases) {
    const document = readDocument(value);
    assert.equal(document.title, title);
    assert.deepEqual(document.lines.map(written), lines, JSON.stringify(value));
    assert.equal(document.text, document.lines.map(line => line.text).join("\n"));
  }
});

/** Every line of up to `longest` of the pieces that marks are made of, the shorter ones first. */
const shortLines = () => {
  let all = [""];
  for (let last = all, length = 0; length < longest; length++) {
    last = last.flatMap(line => pieces.map(piece => line + piece));
    all = all.concat(last);
  }
  return all;
};

test("so is every short line of a mark's characters", () => {
  const all = shortLines();
  // FNV-1a, 32 bits, over the lines as written: all of them are ASCII.
  let now = 0x811c9dc5;
  for (const line of all) {
    for (const c of `${written(readDocument(`Title\n${line}`).lines[0])}\n`) {
      now = Math.imul(now ^ c.charCodeAt(0), 0x01000193) >>> 0;
    }
  }
  assert.equal(all.length, count);
  assert.equal(now, hash);
});

/** A title and a text come back as they were, with no item among the lines. */
const comesBack = (title, text) => {
  const document = readDocument(plainDocument({ title, text }));
  assert.equal(document.title, title);
  assert.equal(document.text, text);
  assert.ok(document.lines.every(line => line.kind === "text"), JSON.stringify(text));
};

test("a title and a text are written as the editor writes them, and come back", () => {
  for (const { title, text, value } of plain) {
    assert.equal(plainDocument({ title, text }), value);
    comesBack(title, text);
  }
});

test("so do every short line of a mark's characters, as a title and as a text", () => {
  const all = shortLines();
  for (const line of all) {
    comesBack(line, `${line}\n${line}`);
  }
  comesBack("All", all.join("\n"));
});

test("a line break in a title becomes a space", () => {
  assert.equal(plainDocument({ title: "One\n- two", text: "- a" }), "One - two\n\\- a");
});
