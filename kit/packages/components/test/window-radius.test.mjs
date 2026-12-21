// The window's radius told to the platform (window-context.ts, WINDOW_RADIUS, which WindowFrame
// gives as `windowRadius`) is the one the frame draws with: the `rounded-window` token.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const read = (path) => readFileSync(new URL(path, import.meta.url), "utf8");

test("WINDOW_RADIUS is the rounded-window token", () => {
  const token = read("../../../design/theme.css").match(/--radius-window:\s*(\d+(?:\.\d+)?)px;/);
  const constant = read("../src/window-context.ts").match(/export const WINDOW_RADIUS = (\d+(?:\.\d+)?);/);
  assert.ok(token, "--radius-window in design/theme.css");
  assert.ok(constant, "WINDOW_RADIUS in src/window-context.ts");
  assert.equal(Number(constant[1]), Number(token[1]));
});
