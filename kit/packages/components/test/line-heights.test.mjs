// The type scale's lines are macOS's (D98): each token's and each control size's line is what
// AppKit measured for the same font and size (macOS 27.0.1, tests/bench/appkit/lines.swift;
// design/tokens.md, "Line heights"). Run with Node's type stripping.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { SCALE } from "../src/scale.ts";

const INTER = { 10: 12, 11: 14, 12: 15, 13: 16, 14: 17, 15: 19, 16: 20, 18: 21, 20: 24, 24: 29, 28: 34, 36: 44 };
// The monospace lines are kept from the first monospace font (design/tokens.md).
const CODE = { 11: 13, 12: 15, 13: 16, 14: 17 };
const theme = readFileSync(new URL("../../../design/theme.css", import.meta.url), "utf8");

test("the theme's text tokens", () => {
  const tokens = [...theme.matchAll(/--text-([\w-]+): (\d+)px;\s*--text-\1--line-height: (\d+)px;/g)];
  assert.ok(tokens.length >= 7, "the theme's text tokens are found");
  for (const [, name, size, line] of tokens) {
    const table = name.startsWith("code-") ? CODE : INTER;
    assert.equal(Number(line), table[size], `text-${name}: ${size}/${line}`);
  }
});

test("the control scale", () => {
  for (const [name, m] of Object.entries(SCALE.sizes)) assert.equal(m.line, INTER[m.text], `${name}: ${m.text}/${m.line}`);
});
