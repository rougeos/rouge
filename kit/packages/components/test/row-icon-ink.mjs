// The ink of a row's icon by tone and by selection, in a table (T521, T523; table.tsx) and in a list
// (T1141; list.tsx), from the snapshots of "Table: filled icons" and "List: filled icons":
//
//   node test/row-icon-ink.mjs <snapshot folder> [scale]
//
// The first line of each entry (filled icons, tones by row) shows each look with two rows
// selected: Receipts, a folder in the accent, and Meeting Notes, a document in the secondary ink.
// The rule held here, light and dark:
//   - at rest the icon has its own tone: the folder's is the accent, not the text's ink;
//   - on the accent selection, while the rows have the focus, it takes the selection's ink: the
//     same as the row's text;
//   - on the tint it takes the primary ink: the same as the row's text;
//   - on a gray fill (the fill look, the accent without the focus, and in the list's entry the accent
//     in an inactive window) it keeps its own tone: the same as the icon of a row at rest of that
//     tone (Projects, Untitled);
//   - a disabled row's icon (Locked Archive, a folder) is as dim as its text, with a tone and without.
// In the table's entry of rows whose item is not there now (`isAbsent`, T772):
//   - at rest such a row's text is paler than another row's and stronger than a disabled one's, its
//     icon is as pale as its text, and its picture is at half strength, as a disabled row's is;
//   - selected, its text and its icon are those of any selected row, and its picture is whole;
//   - the pictures there are apps' icons (`isPictureIcon`), so the row's ground shows around them, with
//     no line at the edge of their place.
// And in the list, where a row says for itself what its icon is, an icon that asks for no tone has the
// text's ink, at rest and on every selection, also beside rows that have one.
// An icon's ink is its strongest pixel against the row's own fill: in a table in the 17 pt from its
// first ink, 6 pt clear of the row's ends, in a list in its 16 pt box; and 3 pt clear of the row's top
// and bottom (a keyboard focus ring is drawn on the row's edge). The text's ink is the strongest pixel
// of the Kind cell, or of the list's title. Two inks are the same within 24 of 255 on each channel
// (the secondary ink is translucent: over the gray fill it is 15 darker than over the window) and
// different beyond 40. The exit status is the number of failed checks.
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { readPng, devBox, at, dominant, extreme } from "./picture.mjs";

const [dir, scaleArg = "1"] = process.argv.slice(2);
const scale = Number(scaleArg);
let failed = 0;
const check = (name, ok, detail) => { if (!ok) failed++; console.log(`${ok ? "PASS" : "FAIL"} ${name}: ${detail}`); };
const dist = (a, b) => Math.max(Math.abs(a[0] - b[0]), Math.abs(a[1] - b[1]), Math.abs(a[2] - b[2]));
const SAME = 24, APART = 40;
const rgb = (c) => `rgb(${c.join(",")})`;

/** An entry's pictures and the bounds of what is in them, from the picture's corner. */
function open(name, title) {
  const file = readdirSync(dir).find((f) => f.endsWith(`--${title}.tree.json`));
  if (!file) { check(`${name}.found`, false, `no entry ${title} in ${dir}`); return undefined; }
  const tree = JSON.parse(readFileSync(join(dir, file), "utf8"));
  const [ox, oy] = tree.bounds;
  const byId = new Map();
  (function walk(n) { if (n.id) byId.set(n.id, n); for (const c of n.children ?? []) walk(c); })(tree);
  return { byId, local: ([x, y, w, h]) => [x - ox, y - oy, w, h], picture: (mode) => readPng(join(dir, file.replace(".tree.json", `.${mode}.png`)), scale) };
}

/** Where a table's row has its icon and its text, or why that is not known. */
function tableRow(pic, row, fill, local) {
  const kind = (row.children ?? [])[1];
  if (!kind) return "has no second cell";
  const [x, y, w, h] = local(row.bounds);
  const [x0, y0, x1, y1] = devBox(pic, [x + 6, y + 3, w - 12, h - 6]);
  let first = -1;
  for (let xx = x0; xx < x1 && first < 0; xx++) for (let yy = y0; yy < y1; yy++) if (dist(at(pic, xx, yy), fill) > APART) { first = xx; break; }
  if (first < 0) return "has no ink";
  const [kx, ky, kw, kh] = local(kind.bounds);
  return { icon: [first / scale, y + 3, 17, h - 6], text: [kx, ky + 3, kw, kh - 6] };
}

/** The same of a list's row: 6 pt in, a 22 pt column with the icon in its middle, then the title. */
function listRow(pic, row, fill, local) {
  const [x, y, w, h] = local(row.bounds);
  return { icon: [x + 9, y + 3, 16, h - 6], text: [x + 28, y + 3, w - 34, h - 6] };
}

/** A reader of an entry's rows in one mode: the row's fill, its icon's ink and its text's ink. A row
 *  that cannot be read is a failed check. */
const reader = (name, entry, mode, rowOf) => {
  const pic = entry.picture(mode);
  return (id) => {
    const row = entry.byId.get(id);
    if (!row) return void check(`${name}.${id}.${mode}`, false, `no row #${id}`);
    const [x, y, w, h] = entry.local(row.bounds);
    const fill = dominant(pic, [x + 6, y + 3, w - 12, h - 6]);
    const boxes = rowOf(pic, row, fill, entry.local);
    if (typeof boxes === "string") return void check(`${name}.${id}.${mode}`, false, `row #${id} ${boxes}`);
    return { fill, icon: extreme(pic, boxes.icon, fill), text: extreme(pic, boxes.text, fill) };
  };
};

for (const [name, title, prefix, plain, rowOf, looks] of [
  ["table-icon-ink", "table-filled-icons", "tfi-filled-tones", "tfi-outline", tableRow, [["fill", "own"], ["accent", "text"], ["tint", "text"], ["accent-rest", "own"]]],
  ["list-icon-ink", "list-filled-icons", "lfi-tones", "lfi-default", listRow, [["fill", "own"], ["accent", "text"], ["tint", "text"], ["accent-rest", "own"], ["accent-inactive", "own"]]],
]) {
  const entry = open(name, title);
  if (!entry) continue;
  for (const mode of ["light", "dark"]) {
    const read = reader(name, entry, mode, rowOf);
    // At rest, with the fill look: the folder's own tone is not the text's ink.
    const projects = read(`${prefix}-fill-projects`);
    const untitled = read(`${prefix}-fill-untitled`);
    if (!projects || !untitled) continue;
    check(`${name}.rest.accent.${mode}`, dist(projects.icon, projects.text) > APART,
      `the folder's icon ${rgb(projects.icon)}, its text ${rgb(projects.text)}: wanted apart`);
    const own = { receipts: projects.icon, notes: untitled.icon };
    for (const [look, rule] of looks) {
      for (const key of ["receipts", "notes"]) {
        const r = read(`${prefix}-${look}-${key}`);
        if (!r) continue;
        if (rule === "own") {
          check(`${name}.${look}.${key}.${mode}`, dist(r.icon, own[key]) <= SAME && dist(r.icon, r.text) > APART,
            `selected, the icon ${rgb(r.icon)} over ${rgb(r.fill)}; its tone at rest ${rgb(own[key])}, the row's text ${rgb(r.text)}: wanted its tone`);
        } else {
          check(`${name}.${look}.${key}.${mode}`, dist(r.icon, r.text) <= SAME && dist(r.icon, own[key]) > APART,
            `selected, the icon ${rgb(r.icon)} over ${rgb(r.fill)}; the row's text ${rgb(r.text)}, its tone at rest ${rgb(own[key])}: wanted the text's ink`);
        }
      }
    }
    // As its text: a disabled folder, and in a list the rows that ask for no tone, in a list of their
    // own and beside folders that have one.
    for (const [what, id] of [
      ["disabled", `${prefix}-fill-locked`],
      ["disabled.default", `${plain}-fill-locked`],
      ...(name === "table-icon-ink" ? [] : looks.flatMap(([look]) => [["default.projects", `lfi-default-${look}-projects`], ["default.receipts", `lfi-default-${look}-receipts`], ["beside.notes", `lfi-folders-${look}-notes`]]
        .map(([key, rowId]) => [`${key}.${look}`, rowId]))),
    ]) {
      const r = read(id);
      if (r) check(`${name}.${what}.${mode}`, dist(r.icon, r.text) <= SAME, `the icon ${rgb(r.icon)} over ${rgb(r.fill)}, the row's text ${rgb(r.text)}: wanted the text's ink`);
    }
  }
}
const apps = open("table-absent", "table-rows-whose-item-is-not-there-now");
for (const mode of apps ? ["light", "dark"] : []) {
  const name = "table-absent";
  const pic = apps.picture(mode);
  // The last cell ends past the selection's round end, where the ground shows.
  const read = reader(name, apps, mode, (...given) => {
    const boxes = tableRow(...given);
    return typeof boxes === "string" ? boxes : { ...boxes, text: boxes.text.map((v, i) => (i === 2 ? v - 16 : v)) };
  });
  const [there, absent, off] = ["terminal", "radio", "player"].map((id) => read(`tab-rest-${id}`));
  if (there && absent && off) {
    const [a, b, c] = [there, absent, off].map((r) => dist(r.text, r.fill));
    check(`${name}.rest.text.${mode}`, a - b > APART && b - c > APART, `the text's contrast ${a} there, ${b} absent, ${c} disabled: wanted three steps`);
    check(`${name}.rest.icon.${mode}`, dist(absent.icon, absent.text) <= SAME, `the icon ${rgb(absent.icon)}, the row's text ${rgb(absent.text)}: wanted the text's ink`);
  }
  for (const look of ["focused", "unfocused"]) {
    const [other, one] = ["notes", "radio"].map((id) => read(`tab-${look}-${id}`));
    if (other && one) check(`${name}.${look}.${mode}`, dist(one.fill, other.fill) <= 2 && dist(one.text, other.text) <= SAME && dist(one.icon, one.text) <= SAME,
      `selected, text ${rgb(one.text)} and icon ${rgb(one.icon)} over ${rgb(one.fill)}; another's text ${rgb(other.text)} over ${rgb(other.fill)}: wanted the same`);
  }
  // A point of the picture's flat part, 5 pt above its middle and clear of its disc, against the same
  // point of it whole. The picture is 16 pt in a place of 22, 8 pt inside the row.
  const point = (id, dx = 0, dy = -5) => {
    const row = apps.byId.get(id);
    if (!row) return void check(`${name}.${id}.${mode}`, false, `no row #${id}`);
    const [x, y, , h] = apps.local(row.bounds);
    return at(pic, Math.floor((x + 19 + dx) * scale), Math.floor((y + h / 2 + dy) * scale));
  };
  const [whole, faded, plain] = ["tab-unfocused-music", "tab-rest-music", "tab-focused-music"].map((id) => point(id));
  const [calendar, camera] = ["tab-rest-calendar", "tab-rest-camera"].map((id) => point(id));
  if (whole && faded && plain && absent) {
    const half = whole.slice(0, 3).map((v, i) => Math.round((v + absent.fill[i]) / 2));
    check(`${name}.picture.${mode}`, dist(faded, half) <= 6 && dist(whole, plain) <= 2, `at rest ${rgb(faded)}, selected ${rgb(whole)} and ${rgb(plain)}: wanted ${rgb(half)} at rest`);
  }
  for (const id of ["tab-rest-calendar", "tab-focused-notes"]) {
    const row = read(id);
    const edges = [[-7.9, 0], [7.9, 0], [0, -7.9], [0, 7.9]].map(([dx, dy]) => point(id, dx, dy));
    if (row && edges.every(Boolean)) check(`${name}.no-line.${id}.${mode}`, edges.every((c) => dist(c, row.fill) <= 2), `at the edges of the icon's place ${edges.map(rgb).join(" ")}: wanted the row's ground ${rgb(row.fill)}`);
  }
  // The camera's own colors are known (Table.canvas.tsx): blue leads red by 24 to 30, and by half of it faded.
  if (calendar && camera) check(`${name}.disabled-picture.${mode}`, camera[2] - camera[0] >= 8 && camera[2] - camera[0] <= 18, `the disabled row's picture ${rgb(camera)}: wanted at half strength`);
}
// Not process.exit() (toolbar-size.mjs says why).
process.exitCode = failed;
