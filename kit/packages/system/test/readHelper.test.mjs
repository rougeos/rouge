// The helper's output read in chunks cut anywhere (src/family.ts, readHelper): its first line
// decides, and after a refused first line nothing is read, whatever the cuts. The same bytes are
// fed in one chunk, split at every position, and one byte at a time. Run with Node's type
// stripping.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readHelper } from "../src/family.ts";

function read(chunks) {
  const seen = [];
  const feed = readHelper("power", {
    onAccept: () => seen.push("accept"),
    onRefuse: (first) => seen.push(`refuse ${first}`),
    onLine: (line) => seen.push(`line ${line}`),
  });
  for (const c of chunks) feed(c);
  return seen;
}

function everyCut(bytes) {
  const all = [[bytes], [...bytes]];
  for (let i = 0; i <= bytes.length; i++) all.push([bytes.slice(0, i), bytes.slice(i)]);
  return all;
}

const FIRST = '{"protocol":1,"family":"power"}';
const VALUE = '{"source":"power.battery","state":"value","value":{"n":4}}';

test("an accepted first line, then each line once, whatever the cuts", () => {
  const bytes = `${FIRST}\n${VALUE}\n${VALUE}\n`;
  for (const chunks of everyCut(bytes)) {
    assert.deepEqual(read(chunks), ["accept", `line ${VALUE}`, `line ${VALUE}`], JSON.stringify(chunks));
  }
});

test("a first line that is not the protocol's: refused, and nothing after it is read", () => {
  for (const first of ["not json", "null", "4", '{"protocol":0,"family":"power"}', '{"protocol":1,"family":"sound"}', "", "{}"]) {
    const bytes = `${first}\n${FIRST}\n${VALUE}\n`;
    for (const chunks of everyCut(bytes)) {
      assert.deepEqual(read(chunks), [`refuse ${first}`], JSON.stringify(chunks));
    }
  }
});

test("a line is read only once it is whole", () => {
  assert.deepEqual(read([`${FIRST}\n${VALUE}`]), ["accept"]);
  assert.deepEqual(read([`${FIRST}`]), []);
});

test("an endless first line is refused; an endless later line is skipped", () => {
  const big = "x".repeat((1 << 20) + 10);
  assert.deepEqual(read([big, `\n${FIRST}\n${VALUE}\n`]), ["refuse a first line too long"]);
  assert.deepEqual(read([`${FIRST}\n`, big, `${big}\n${VALUE}\n`]), ["accept", `line ${VALUE}`]);
});
