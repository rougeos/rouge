// The ink of a table row's icon by tone and by selection (T521, T523; table.tsx, `iconTone`), from
// the snapshot of "Table: filled icons":
//
//   node test/table-icon-ink.mjs <snapshot folder> [scale]
//
// The first line of that entry (filled icons, tones by row) shows each look with two rows
// selected: Receipts, a folder in the accent, and Meeting Notes, a document in the secondary ink.
// The rule held here, light and dark:
//   - at rest the icon has its own tone: the folder's is the accent, not the text's ink;
//   - on the accent selection, while the table has the focus, it takes the selection's ink: the
//     same as the row's text;
//   - on the tint it takes the primary ink: the same as the row's text;
//   - on the gray fill (the fill look, and the accent without the focus) it keeps its own tone:
//     the same as the icon of a row at rest of that tone (Projects, Untitled).
// An icon's ink is its strongest pixel against the row's own fill, in the 17 pt from its first
// ink, 6 pt clear of the row's ends and 3 pt clear of its top and bottom (a keyboard focus ring is
// drawn on the row's edge); the text's ink is the strongest pixel of the Kind cell. Two inks are
// the same within 24 of 255 on each channel (the secondary ink is translucent: over the gray fill
// it is 15 darker than over the window) and different beyond 40. The exit status is the number of
// failed checks.
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { readPng, devBox, at, dominant, extreme } from "./picture.mjs";

const [dir, scaleArg = "1"] = process.argv.slice(2);
const scale = Number(scaleArg);
let failed = 0;
const check = (name, ok, detail) => { if (!ok) failed++; console.log(`${ok ? "PASS" : "FAIL"} ${name}: ${detail}`); };
const dist = (a, b) => Math.max(Math.abs(a[0] - b[0]), Math.abs(a[1] - b[1]), Math.abs(a[2] - b[2]));
const SAME = 24, APART = 40;

const file = readdirSync(dir).find((f) => /table-filled-icons\.tree\.json$/.test(f));
if (!file) { console.log(`FAIL table-icon-ink.found: no "Table: filled icons" entry in ${dir}`); process.exit(1); }
const tree = JSON.parse(readFileSync(join(dir, file), "utf8"));
const [ox, oy] = tree.bounds;
const byId = new Map();
(function walk(n) { if (n.id) byId.set(n.id, n); for (const c of n.children ?? []) walk(c); })(tree);

const local = ([x, y, w, h]) => [x - ox, y - oy, w, h];

/** The row's fill, its icon's ink and its text's ink, or a reason it could not be read. */
function inks(pic, id) {
  const row = byId.get(id);
  if (!row) return `no row #${id}`;
  const kind = (row.children ?? [])[1];
  if (!kind) return `row #${id} has no second cell`;
  const [x, y, w, h] = local(row.bounds);
  const fill = dominant(pic, [x + 6, y + 3, w - 12, h - 6]);
  const [x0, y0, x1, y1] = devBox(pic, [x + 6, y + 3, w - 12, h - 6]);
  let first = -1;
  for (let xx = x0; xx < x1 && first < 0; xx++) for (let yy = y0; yy < y1; yy++) if (dist(at(pic, xx, yy), fill) > APART) { first = xx; break; }
  if (first < 0) return `row #${id} has no ink`;
  const icon = extreme(pic, [first / scale, y + 3, 17, h - 6], fill);
  const [kx, ky, kw, kh] = local(kind.bounds);
  const text = extreme(pic, [kx, ky + 3, kw, kh - 6], fill);
  return { fill, icon, text };
}

const rgb = (c) => `rgb(${c.join(",")})`;
for (const mode of ["light", "dark"]) {
  const pic = readPng(join(dir, file.replace(".tree.json", `.${mode}.png`)), scale);
  const read = (id) => { const r = inks(pic, id); if (typeof r === "string") check(`table-icon-ink.${id}.${mode}`, false, r); return typeof r === "string" ? undefined : r; };
  // At rest, in the table with the fill look: the folder's own tone is not the text's ink.
  const projects = read("tfi-filled-tones-fill-projects");
  const untitled = read("tfi-filled-tones-fill-untitled");
  if (projects) check(`table-icon-ink.rest.accent.${mode}`, dist(projects.icon, projects.text) > APART,
    `the folder's icon ${rgb(projects.icon)}, its text ${rgb(projects.text)}: wanted apart`);
  if (!projects || !untitled) continue;
  const own = { receipts: projects.icon, notes: untitled.icon };
  for (const [table, rule] of [["fill", "own"], ["accent", "text"], ["tint", "text"], ["accent-rest", "own"]]) {
    for (const key of ["receipts", "notes"]) {
      const r = read(`tfi-filled-tones-${table}-${key}`);
      if (!r) continue;
      if (rule === "own") {
        check(`table-icon-ink.${table}.${key}.${mode}`, dist(r.icon, own[key]) <= SAME && dist(r.icon, r.text) > APART,
          `selected, the icon ${rgb(r.icon)} over ${rgb(r.fill)}; its tone at rest ${rgb(own[key])}, the row's text ${rgb(r.text)}: wanted its tone`);
      } else {
        check(`table-icon-ink.${table}.${key}.${mode}`, dist(r.icon, r.text) <= SAME && dist(r.icon, own[key]) > APART,
          `selected, the icon ${rgb(r.icon)} over ${rgb(r.fill)}; the row's text ${rgb(r.text)}, its tone at rest ${rgb(own[key])}: wanted the text's ink`);
      }
    }
  }
}
// Not process.exit() (toolbar-size.mjs says why).
process.exitCode = failed;
