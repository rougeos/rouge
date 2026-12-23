// The line just outside a window's edge in light (T622) is one color: the design's
// `--window-outline`, in both window shadow tokens, and the one the compositor puts in the shadow
// it makes itself when it has no piece (desktop/compositor/src/frames.rs, MADE_OUTLINE), which
// cannot read the theme. In dark the two states differ, and it has both (T812).
import { test, before } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createResolver } from "../../style/src/resolve.mjs";

const TOKENS = ["shadow-window", "shadow-window-inactive"];
let design;
before(async () => { design = await createResolver(); });

/** The token's line in light (or dark), as [red, green, blue, alpha] bytes. */
function outline(token, isDark = false) {
  const { style, issues } = design.resolveClasses([token]);
  assert.deepEqual(issues, []);
  const [x, y, blur, spread, color] = style.shadow[0];
  assert.deepEqual([x, y, blur, spread], [0, 0, 0, 1], `${token}: a line 1 pt wide, just outside the edge`);
  return color[isDark ? "d" : "l"].slice(1).match(/../g).map(h => parseInt(h, 16));
}

test("a window has the same light outline with focus and without", () => {
  assert.deepEqual(outline(TOKENS[0]), outline(TOKENS[1]));
  assert.notEqual(outline(TOKENS[0])[3], 0, "the line shows in light");
});

test("the compositor's own shadow has the design's outline, in light and in dark", () => {
  const source = readFileSync(new URL("../../../../desktop/compositor/src/frames.rs", import.meta.url), "utf8");
  const made = name => {
    const found = source.match(new RegExp(`const ${name}: \\[u8; 4\\] = \\[(\\d+), (\\d+), (\\d+), (\\d+)\\];`));
    assert.ok(found, `${name} in desktop/compositor/src/frames.rs`);
    return found.slice(1).map(Number);
  };
  assert.deepEqual(made("MADE_OUTLINE"), outline(TOKENS[0]));
  assert.deepEqual(made("MADE_OUTLINE_DARK"), outline(TOKENS[0], true));
  assert.deepEqual(made("MADE_OUTLINE_DARK_INACTIVE"), outline(TOKENS[1], true));
});
