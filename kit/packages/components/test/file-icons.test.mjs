// The icons of the kinds of file (T1128, src/file-drawing.ts), as a row gets them: each is a drawing of
// its own at both sizes, on the folder's grid, and its sign is told from the paper.
import { test } from "node:test";
import assert from "node:assert/strict";
import { contrast } from "../src/accent-ink.ts";
import { drawnIcons } from "../src/drawn-icons.ts";

const KINDS = ["file", "text", "pdf", "image", "video", "audio", "sheet", "slides", "code", "archive"];
const draw = (name, isSmall, isOnAccent = false) => drawnIcons[name].svg({ isSmall, isOnAccent, accent: "#f0b100" });
const viewBox = svg => svg.match(/viewBox="([^"]+)"/)[1];

test("every kind of file is a drawing of its own, large and small", () => {
  const drawings = KINDS.flatMap(name => [draw(name, false), draw(name, true)]);
  assert.equal(new Set(drawings).size, 2 * KINDS.length);
  assert.deepEqual(drawings.filter(svg => /undefined|NaN/.test(svg)), []);
});

test("a file's picture is as large beside its tile as a folder's", () => {
  assert.deepEqual([...new Set(KINDS.flatMap(name => [draw(name, false), draw(name, true)]).map(viewBox))], [viewBox(draw("folder", false))]);
});

test("a file keeps its paper and its sign on a selected row", () => {
  assert.deepEqual(KINDS.filter(name => draw(name, true, true) !== draw(name, true)), []);
});

test("a sign is told from the paper", () => {
  // At 16 the sign is the last thing drawn; at the larger sizes its wall is.
  const last = svg => svg.match(/.*fill="(#[0-9a-f]{6})"/)[1];
  const faint = KINDS.filter(name => name !== "file").flatMap(name => [false, true].map(isSmall => [name, isSmall, contrast(last(draw(name, isSmall)), "#f7f8f9")])).filter(([, , ratio]) => ratio < 4);
  assert.deepEqual(faint, []);
});
