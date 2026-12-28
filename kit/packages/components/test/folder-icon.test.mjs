// A folder's icon (T1907, src/folder-drawing.ts and src/folder-colors.ts): its yellow is the theme's,
// each folder is a drawing of its own at every size, its picture is whole pixels where folders are shown,
// and in any accent the sign is told from the folder and the selected folder from its row.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { contrast } from "../src/accent-ink.ts";
import { folderColors, selectedFolderColors } from "../src/folder-colors.ts";
import { folderSvg, PICTURE } from "../src/folder-drawing.ts";
import { useIconAccent } from "../src/useIconAccent.ts";

const KINDS = [undefined, "documents", "downloads", "projects"];
const EITHER = [false, true];

/** The theme's yellow, eight other hues, and one that is nearly black and one nearly white. */
const ACCENTS = ["#f0b100", "#ff6900", "#fb2c36", "#f6339a", "#8e51ff", "#2b7fff", "#00bba7", "#00c950", "#62748e", "#101014", "#f4f4f8"];

test("the folder's accent is the theme's, in light", () => {
  const theme = readFileSync(new URL("../../../design/theme.css", import.meta.url), "utf8");
  assert.equal(useIconAccent(), theme.match(/--color-accent:\s*light-dark\((#[0-9a-f]{6}),/)?.[1]);
});

test("every folder and state is a drawing of its own", () => {
  // A folder without a sign has nothing to move for a bar, and nothing to redraw on whole pixels.
  const drawings = KINDS.flatMap(kind => EITHER.flatMap(isSmall => EITHER.flatMap(isOnAccent => EITHER
    .filter(hasBar => kind !== undefined || (!hasBar && !isSmall))
    .map(hasBar => folderSvg({ kind, isSmall, isOnAccent, hasBar }, ACCENTS[0])))));
  assert.equal(drawings.length, 26);
  assert.equal(new Set(drawings).size, drawings.length);
});

test("the picture and a sixteenth of its tile are whole pixels where folders are shown", () => {
  const [, corner, side] = folderSvg({ kind: undefined, isSmall: false, isOnAccent: false, hasBar: false }, ACCENTS[0]).match(/viewBox="(\S+) \1 (\S+) \2"/).map(Number);
  assert.equal(side / 832, PICTURE);
  // From the picture's corner to the tile's, which the folder's straight edges are counted from.
  const parts = [16, 48, 64, 96].flatMap(tile => [tile * PICTURE, tile / 16, ((96 - corner) / 832) * tile]);
  assert.deepEqual(parts.filter(part => !Number.isInteger(part)), []);
});

test("in any accent the sign is told from the front, and the selected folder from its row", () => {
  const faint = ACCENTS.flatMap(accent => {
    const c = folderColors(accent), on = selectedFolderColors(accent);
    return [
      ["the sign", contrast(c.floorTop, c.front), 1.6],
      ["the sign at 16", contrast(c.side, c.front), 2],
      ["the selected folder's sign", contrast(on.floorTop, on.front), 3],
      // On a light accent its deep edges say where it ends, on a deep one its pale front.
      ["the selected folder on its row", Math.max(contrast(on.front, accent), contrast(on.side, accent)), 2],
    ].filter(([, ratio, least]) => ratio < least).map(([what, ratio, least]) => `${accent}: ${what} is ${ratio.toFixed(2)}:1, under ${least}`);
  });
  assert.deepEqual(faint, []);
});
