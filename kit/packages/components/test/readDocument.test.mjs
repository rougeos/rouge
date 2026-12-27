// What a document holds (src/readDocument.ts), against the cases that the editor's own reading is
// held to (crates/core/tests/document.rs reads the same file).
import { readFileSync } from "node:fs";
import { test } from "node:test";
import assert from "node:assert/strict";
import { readDocument } from "../src/readDocument.ts";

const { cases, pieces, longest, count, hash } = JSON.parse(readFileSync(new URL("../../../crates/core/tests/document-lines.json", import.meta.url), "utf8"));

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

test("so is every short line of a mark's characters", () => {
  let all = [""];
  for (let last = all, length = 0; length < longest; length++) {
    last = last.flatMap(line => pieces.map(piece => line + piece));
    all = all.concat(last);
  }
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
