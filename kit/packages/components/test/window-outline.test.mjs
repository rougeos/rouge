// The line just outside a window's edge in light (T622) is one color: the design's
// `--window-outline`, in both window shadow tokens, and the one the compositor puts in the shadow
// it makes itself when it has no piece (desktop/compositor/src/frames.rs, MADE_OUTLINE), which
// cannot read the theme.
import { test, before } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createResolver } from "../../style/src/resolve.mjs";

const TOKENS = ["shadow-window", "shadow-window-inactive"];
let design;
before(async () => { design = await createResolver(); });

/** The token's line in light, as [red, green, blue, alpha] bytes. */
function outline(token) {
  const { style, issues } = design.resolveClasses([token]);
  assert.deepEqual(issues, []);
  const [x, y, blur, spread, color] = style.shadow[0];
  assert.deepEqual([x, y, blur, spread], [0, 0, 0, 1], `${token}: a line 1 pt wide, just outside the edge`);
  return color.l.slice(1).match(/../g).map(h => parseInt(h, 16));
}

test("a window has the same light outline with focus and without", () => {
  assert.deepEqual(outline(TOKENS[0]), outline(TOKENS[1]));
  assert.notEqual(outline(TOKENS[0])[3], 0, "the line shows in light");
});

test("the compositor's own shadow has the design's outline", () => {
  const source = readFileSync(new URL("../../../../desktop/compositor/src/frames.rs", import.meta.url), "utf8");
  const made = source.match(/const MADE_OUTLINE: \[u8; 4\] = \[(\d+), (\d+), (\d+), (\d+)\];/);
  assert.ok(made, "MADE_OUTLINE in desktop/compositor/src/frames.rs");
  assert.deepEqual(made.slice(1).map(Number), outline(TOKENS[0]));
});
