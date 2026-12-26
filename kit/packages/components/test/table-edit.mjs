// The field that edits a name in its row of a table (T754; cellField.tsx), from the snapshot of
// "Table: a name edited in its row":
//
//   node test/table-edit.mjs <snapshot folder> [scale]
//
// The rule held here, light and dark:
//   - the text does not move as the field opens: "Book list.txt" in the field and in a row at rest
//     have their first ink at the same distance from their rows' sides and top, within one pixel;
//   - the field, with its 2 pt focus ring, stays inside its row and its column, a name longer than
//     the column included, and clear of the icon beside it;
//   - an open field stands out of its row, which is in the accent, by its own fill: the focus ring,
//     the accent at half strength, does not show there;
//   - a refused name differs from an open field by its border, which stands out of the row too.
// The exit status is the number of failed checks.
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { readPng, devBox, at, dominant } from "./picture.mjs";

const [dir, scaleArg = "1"] = process.argv.slice(2);
const scale = Number(scaleArg);
let failed = 0;
const check = (name, ok, detail) => { if (!ok) failed++; console.log(`${ok ? "PASS" : "FAIL"} table-edit.${name}: ${detail}`); };
const dist = (a, b) => Math.max(Math.abs(a[0] - b[0]), Math.abs(a[1] - b[1]), Math.abs(a[2] - b[2]));
const APART = 40, RING = 2, TEXT = 5; // the text's start, from the field's side

const file = readdirSync(dir).find((f) => /a-name-edited-in-its-row\.tree\.json$/.test(f));
if (!file) { console.log(`FAIL table-edit.found: no "Table: a name edited in its row" entry in ${dir}`); process.exit(1); }
const tree = JSON.parse(readFileSync(join(dir, file), "utf8"));
const [ox, oy] = tree.bounds;
const byId = new Map();
(function walk(n) { if (n.id) byId.set(n.id, n); for (const c of n.children ?? []) walk(c); })(tree);
const box = (id) => { const n = byId.get(id); if (!n) throw new Error(`no #${id} in the entry`); const [x, y, w, h] = n.bounds; return [x - ox, y - oy, w, h]; };

/** The first column and row of ink in a box, in device pixels. */
function firstInk(pic, b) {
  const fill = dominant(pic, b), [x0, y0, x1, y1] = devBox(pic, b);
  let left = Infinity, top = Infinity;
  for (let y = y0; y < y1; y++) for (let x = x0; x < x1; x++) if (dist(at(pic, x, y), fill) > APART) { left = Math.min(left, x); top = Math.min(top, y); }
  return [left, top];
}
/** The color in the middle of a field's left side, `d` points in from its edge (negative: outside). */
const side = (pic, [x, y, , h], d) => at(pic, Math.floor((x + d) * scale), Math.floor((y + h / 2) * scale));
const rgb = (c) => `rgb(${c.slice(0, 3).join(",")})`;

const STILLS = ["books", "refused", "minutes"];
const ROWS = { books: "books", refused: "packing", minutes: "minutes" };
for (const still of STILLS) {
  const field = box(`ten-still-${still}-edit`), row = box(`ten-still-${still}-${ROWS[still]}`), next = box(`ten-still-${still}-h-kind`);
  const [l, t, r, b] = [field[0] - RING, field[1] - RING, field[0] + field[2] + RING, field[1] + field[3] + RING];
  check(`${still}.inside-its-row`, t >= row[1] - 0.01 && b <= row[1] + row[3] + 0.01 && l > row[0], `the field with its ring ${[l, t, r, b].map((v) => v.toFixed(1))}, the row ${row.map((v) => v.toFixed(1))}`);
  check(`${still}.inside-its-column`, r <= next[0] + 0.01, `its right side with its ring at ${r.toFixed(1)}, the next column at ${next[0].toFixed(1)}`);
}
for (const mode of ["light", "dark"]) {
  const pic = readPng(join(dir, file.replace(".tree.json", `.${mode}.png`)), scale);
  const field = box("ten-still-books-edit"), row = box("ten-still-books-books"), rest = box("ten-books");
  // The same part of both rows: from the text's start, inside the field's border.
  const from = field[0] + TEXT - 1 - row[0];
  const ink = (r) => { const b = [r[0] + from, r[1] + 4, 60, r[3] - 8], [x, y] = firstInk(pic, b); return [x - r[0] * scale, y - r[1] * scale]; };
  const [open, still] = [ink(row), ink(rest)];
  check(`text-stays.${mode}`, Math.abs(open[0] - still[0]) <= 1 && Math.abs(open[1] - still[1]) <= 1, `first ink in pixels from the row: ${open} in the field, ${still} at rest`);
  // Between the icon and the ring there is a column of the row's own fill.
  const fill = dominant(pic, [row[0] + 200, row[1] + 4, 60, row[3] - 8]);
  const [x0, y0, x1, y1] = devBox(pic, [field[0] - RING - 3, row[1] + 4, 3, row[3] - 8]);
  let clear = 0;
  for (let x = x0; x < x1; x++) { let is = true; for (let y = y0; y < y1; y++) is &&= dist(at(pic, x, y), fill) <= APART / 2; clear += is ? 1 : 0; }
  check(`clear-of-the-icon.${mode}`, clear >= 1, `${clear} of the ${x1 - x0} pixel columns beside the ring are the row's fill`);
  const refused = box("ten-still-refused-edit");
  const [b0, b1, inside] = [side(pic, field, 0.5), side(pic, refused, 0.5), side(pic, field, 2.5)];
  check(`stands-out.${mode}`, dist(inside, fill) > APART, `the field ${rgb(inside)}, its row ${rgb(fill)}: wanted apart`);
  check(`refused.border.${mode}`, dist(b0, b1) > APART && dist(b1, fill) > APART, `the border ${rgb(b0)} open, ${rgb(b1)} refused, the row ${rgb(fill)}: wanted apart`);
}
// Not process.exit() (toolbar-size.mjs says why).
process.exitCode = failed;
