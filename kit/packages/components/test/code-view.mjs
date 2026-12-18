// The code view's colors, from the snapshot of "Code view: TSX and Rust" (CodeView.canvas.tsx):
//
//   node test/code-view.mjs <snapshot folder> [scale]
//
// In each code view (TSX and Rust), in light and dark: the well is surface-3, and the ink of every
// kind of token that its sample holds is drawn in that kind's syntax token (kit/design/theme.css),
// found as pixels at the token's color (the cores of the glyphs' stems). This proves the coloring
// end to end: the tokenizer, the theme's tokens, the classes and the renderer. For the colored
// kinds it is a strong check (antialiasing between a gray ink and the well never lands on a hue);
// for the gray ones (comment, punctuation) the plain ink's antialiased edges can land there too, so
// for those it shows only that nothing is missing. Run at scale 2 (snapshots.sh): at scale 1 the
// stems of 13 px text are too thin to count on full-ink pixels. The exit status is the number of
// failed checks.
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { at, devBox, dominant, readPng } from "./picture.mjs";

const [dir, scaleArg = "1"] = process.argv.slice(2);
const scale = Number(scaleArg);
let failed = 0;
const check = (name, ok, detail) => { if (!ok) failed++; console.log(`${ok ? "PASS" : "FAIL"} ${name}: ${detail}`); };
const dist = (a, b) => Math.max(Math.abs(a[0] - b[0]), Math.abs(a[1] - b[1]), Math.abs(a[2] - b[2]));
const hex = (h) => [1, 3, 5].map((i) => parseInt(h.slice(i, i + 2), 16));

// The tokens, light and dark, read from the theme.
const theme = readFileSync(new URL("../../../design/theme.css", import.meta.url), "utf8");
const token = (name) => {
  const m = new RegExp(`--color-${name}:\\s*light-dark\\((#[0-9a-f]{6}),\\s*(#[0-9a-f]{6})\\)`).exec(theme);
  if (!m) throw new Error(`no --color-${name} pair in theme.css`);
  return { light: hex(m[1]), dark: hex(m[2]) };
};
const WELL = token("surface-3");
// The kinds each sample holds (CodeView.canvas.tsx).
const KINDS = {
  "code-tsx": ["keyword", "string", "comment", "function", "type", "tag", "attribute", "punctuation", "plain", "number"],
  "code-rust": ["keyword", "string", "comment", "function", "type", "attribute", "punctuation", "plain", "number"],
};

const file = readdirSync(dir).find((f) => /code-view-tsx-and-rust\.tree\.json$/.test(f));
if (!file) { console.log(`FAIL code-view.found: no "Code view: TSX and Rust" entry in ${dir}`); process.exit(1); }
const tree = JSON.parse(readFileSync(join(dir, file), "utf8"));
const [ox, oy] = tree.bounds;
const nodes = {};
(function walk(n) {
  if (n.id && n.id in KINDS) nodes[n.id] = n;
  if (n.id && /^code-(tsx|rust)-lines$/.test(n.id)) nodes[n.id] = n;
  for (const c of n.children ?? []) walk(c);
})(tree);

for (const mode of ["light", "dark"]) {
  const pic = readPng(join(dir, file.replace(".tree.json", `.${mode}.png`)), scale);
  for (const [id, kinds] of Object.entries(KINDS)) {
    // The scrolling lines, or the whole view when the tree does not list them (its header is on
    // the same well).
    const lines = nodes[`${id}-lines`] ?? nodes[id];
    if (!lines) { check(`code-view.${id}.${mode}`, false, "the code view was not found in the tree"); continue; }
    const box = [lines.bounds[0] - ox, lines.bounds[1] - oy, lines.bounds[2], lines.bounds[3]];
    const bg = dominant(pic, box);
    check(`code-view.${id}.well.${mode}`, dist(bg, WELL[mode]) <= 2, `the well is rgb(${bg}), surface-3 is rgb(${WELL[mode]})`);
    const [x0, y0, x1, y1] = devBox(pic, box);
    for (const kind of kinds) {
      const want = token(`syntax-${kind}`)[mode];
      let n = 0;
      for (let y = y0; y < y1; y++) for (let x = x0; x < x1; x++) if (dist(at(pic, x, y), want) <= 10) n++;
      // A few dozen device pixels: at least a word's stems.
      const need = 12 * scale * scale;
      check(`code-view.${id}.${kind}.${mode}`, n >= need, `${n} pixels at rgb(${want}) (needs ${need})`);
    }
  }
}
process.exit(failed);
