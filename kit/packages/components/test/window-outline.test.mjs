// The line just outside a window's edge in light (T622) is one color: the design's
// `--window-outline`, in both window shadow tokens, and the one the compositor puts in the shadow
// it makes itself when it has no piece (desktop/compositor/src/frames.rs, MADE_OUTLINE), which
// cannot read the theme. In dark the two states differ, and it has both (T812). The light line just
// inside the edge is one too (T828): the window frame's ring, the painter's piece, the framework's
// around an app's own window, and the compositor's own when it has no piece. And so are the colors
// of a title bar, which the compositor draws as our own windows' material, and the bar's measures,
// which are the window frame's short title bar (T828).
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

const read = path => readFileSync(new URL(`../../../../${path}`, import.meta.url), "utf8");

test("a window has the same light outline with focus and without", () => {
  assert.deepEqual(outline(TOKENS[0]), outline(TOKENS[1]));
  assert.notEqual(outline(TOKENS[0])[3], 0, "the line shows in light");
});

test("the compositor's own shadow has the design's outline, in light and in dark", () => {
  const source = read("desktop/compositor/src/frames.rs");
  const made = name => {
    const found = source.match(new RegExp(`const ${name}: \\[u8; 4\\] = \\[(\\d+), (\\d+), (\\d+), (\\d+)\\];`));
    assert.ok(found, `${name} in desktop/compositor/src/frames.rs`);
    return found.slice(1).map(Number);
  };
  assert.deepEqual(made("MADE_OUTLINE"), outline(TOKENS[0]));
  assert.deepEqual(made("MADE_OUTLINE_DARK"), outline(TOKENS[0], true));
  assert.deepEqual(made("MADE_OUTLINE_DARK_INACTIVE"), outline(TOKENS[1], true));
});

test("a title bar the compositor draws has our own windows' colors", () => {
  const source = read("desktop/compositor/src/fill.rs");
  const made = name => {
    const found = source.match(new RegExp(`const ${name}: Tone = Tone \\{ rgb: \\[(\\d+), (\\d+), (\\d+)\\], a: (\\d+) \\};`));
    assert.ok(found, `${name} in desktop/compositor/src/fill.rs`);
    return found.slice(1).map(Number);
  };
  const frame = read("kit/packages/components/src/windowFrame.tsx");
  for (const [utility, name] of [["bg-material", "MATERIAL"], ["bg-chrome", "CHROME"]]) {
    assert.match(frame, new RegExp(`unified: \`[^\`]*\\b${utility}\\n`), `the window frame's own is ${utility}`);
    const { style, issues } = design.resolveClasses([utility]);
    assert.deepEqual(issues, []);
    const bytes = hex => hex.slice(1).match(/../g).map(h => parseInt(h, 16));
    assert.deepEqual(made(name), bytes(style.fill.l), `${utility} in light`);
    assert.deepEqual(made(`${name}_DARK`), bytes(style.fill.d), `${utility} in dark`);
  }
});

test("a title bar the compositor draws has the measures of the window frame's short one", () => {
  const compositor = read("desktop/compositor/src/decorations.rs");
  const library = read("kit/packages/components/src/window-context.ts");
  const measure = (source, declared) => Number(source.match(new RegExp(`const ${declared} = (\\d+);`))?.[1]);
  const heights = JSON.parse(library.match(/TITLE_BAR_HEIGHT = (\{.*\}) as const;/)[1].replace(/(\w+):/g, '"$1":'));
  assert.equal(measure(compositor, "BAR: i32"), heights.short, "its height");
  for (const [name, own] of [["LIGHT: i32", "WINDOW_LIGHT"], ["LIGHT_STEP: i32", "WINDOW_LIGHT_STEP"], ["TITLE_GAP: i32", "TITLE_GAP"]]) {
    const value = measure(library, own);
    assert.ok(value > 0, own);
    assert.equal(measure(compositor, name), value, own);
  }
  // The frame's own bar is as tall as the table says.
  const bar = read("kit/packages/components/src/windowFrame.tsx").match(/title: \{\n\s*regular: "(\S+)",\n\s*short: "(\S+)",/);
  assert.deepEqual(bar.slice(1).map(utility => design.resolveClasses([utility]).style.h), [heights.regular, heights.short]);
});

test("the light line inside the edge is the window frame's, whoever draws it", () => {
  const ring = path => {
    const found = read(path).match(/^\s*(ring-\[[\d.]+px\])\n\s*(ring-[a-z-]+)$/m);
    assert.ok(found, `the ring in ${path}`);
    const { style, issues } = design.resolveClasses(found.slice(1));
    assert.deepEqual(issues, []);
    return style.ring;
  };
  const frame = ring("kit/packages/components/src/windowFrame.tsx");
  assert.deepEqual(ring("desktop/apps/shell-painter/src/rimPiece.tsx"), frame, "the painter's piece");
  const [width, , color] = frame;
  const number = (path, name) => Number(read(path).match(new RegExp(`const ${name}: f32 = ([\\d.]+);`))?.[1]);
  assert.equal(number("kit/crates/core/src/theme.rs", "WINDOW_RIM_WIDTH"), width, "the framework's");
  const compositor = "desktop/compositor/src/frames.rs";
  assert.equal(number(compositor, "MADE_RIM_WIDTH"), width, "the compositor's own");
  const made = name => read(compositor).match(new RegExp(`const ${name}: \\[u8; 4\\] = \\[([\\d, ]+)\\];`))?.[1].split(", ").map(Number);
  const bytes = hex => hex.slice(1).match(/../g).map(h => parseInt(h, 16));
  assert.deepEqual(made("MADE_RIM"), bytes(color.l));
  assert.deepEqual(made("MADE_RIM_DARK"), bytes(color.d));
});
