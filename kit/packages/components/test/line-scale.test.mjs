// macOS's line heights (scale.ts `macosLineHeight`), held to what AppKit measured (macOS 27.0.1,
// tests/bench/appkit/lines.swift; design/tokens.md, "macOS's line heights"), as the core's
// `macos_line_height` is in crates/core/tests/style.rs. Run with Node's type stripping.
import { test } from "node:test";
import assert from "node:assert/strict";
import { macosLineHeight } from "../src/scale.ts";

test("Inter", () => {
  const measured = { 10: 12, 11: 14, 12: 15, 13: 16, 14: 17, 15: 19, 16: 20, 18: 21, 20: 24, 24: 29, 28: 34, 36: 44 };
  for (const [size, line] of Object.entries(measured)) assert.equal(macosLineHeight(Number(size)), line, `Inter ${size}`);
});

test("Fira Code", () => {
  const measured = { 11: 13, 12: 15, 13: 16, 14: 17 };
  for (const [size, line] of Object.entries(measured)) assert.equal(macosLineHeight(Number(size), true), line, `Fira Code ${size}`);
});
