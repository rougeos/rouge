// The ink of a row's icon by tone and by selection, in a table (T521, T523; table.tsx) and in a list
// (T1141; list.tsx), from the snapshots of "Table: filled icons" and "List: filled icons"; and where
// a table's icon stands under its heading (T1671, at the end):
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
//   - the pictures there are apps' icons (the column's `app`), so the row's ground shows around them, with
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
// A column's heading starts where what is under it does, the icon where the rows have one (owner,
// T1133: "in the Name column, it doesn't really look aligned with the icons"; T1671): in every
// table of the entries, with icons, with pictures and with neither, sorted or not. A picture is not
// in the tree, as it says nothing: its row's name is where it is beside an icon, 24 pt further. Nor is
// an icon drawn in colors (T2386): a table that has no others is known by what stands before a name in
// the snapshot. A numeric column's heading is at its end, and is left out.
let tables = 0;
/** Whether something is drawn in the 16 pt of a row from `x`. */
const isDrawnAt = (pic, x, [, y, , h]) => {
  const [x0, y0, x1, y1] = devBox(pic, [x, y + 3, 16, h - 6]);
  const fill = at(pic, x0 - 1, y0);
  for (let xx = x0; xx < x1; xx++) for (let yy = y0; yy < y1; yy++) if (dist(at(pic, xx, yy), fill) > APART) return true;
  return false;
};
for (const file of readdirSync(dir).filter((f) => f.endsWith(".tree.json"))) {
  const tree = JSON.parse(readFileSync(join(dir, file), "utf8"));
  const [ox, oy] = tree.bounds;
  let light;
  (function walk(n) {
    for (const c of n.children ?? []) walk(c);
    if (n.role !== "grid") return;
    const all = [];
    (function flat(m) { all.push(m); for (const c of m.children ?? []) flat(c); })(n);
    const cells = (row, role) => (row.children ?? []).filter((c) => c.role === role);
    const start = (cell, ...roles) => (cell.children ?? []).find((c) => roles.includes(c.role))?.bounds[0];
    const headings = all.filter((m) => m.role === "columnheader").map((c, i) => ({ at: start(c, "text"), inset: i === 0 ? 18 : 8, from: c.bounds[0] }));
    const rows = all.filter((m) => m.role === "row" && cells(m, "gridcell").length);
    // Where rows open (T1661), the first heading is over the chevrons: the first column starts one
    // chevron's place (16 pt) after it, and 16 pt more for each level.
    const isTree = rows.some((row) => (row.states ?? []).some((s) => s === "expanded" || s === "collapsed"));
    const isDrawing = (row) => {
      const from = headings[0]?.at, name = start(cells(row, "gridcell")[0], "text");
      if (isTree || from === undefined || !(name >= from + 16)) return false;
      light ??= readPng(join(dir, file.replace(".tree.json", ".light.png")), scale);
      const [x, y, w, h] = row.bounds;
      return isDrawnAt(light, from - ox, [x - ox, y - oy, w, h]);
    };
    const hasIcons = rows.some((row) => start(cells(row, "gridcell")[0], "image") !== undefined) || rows.some(isDrawing);
    let top = Infinity;
    const off = [];
    let read = 0;
    for (const row of rows) {
      cells(row, "gridcell").forEach((cell, i) => {
        const [h, icon, name] = [headings[i], start(cell, "image"), start(cell, "text")];
        if (!h || h.at === undefined || Math.abs(h.at - h.from - h.inset) > 0.1) return;
        read++;
        let lead = 0;
        if (i === 0 && isTree) {
          const past = (icon ?? name - (hasIcons ? 24 : 0)) - h.at;
          lead = Math.max(1, Math.round(past / 16)) * 16;
          if (icon !== undefined || name !== undefined) top = Math.min(top, lead);
        }
        const nameAt = h.at + lead + (i === 0 && hasIcons ? 24 : 0);
        if (icon !== undefined && Math.abs(icon - h.at - lead) > 0.1) off.push(`${row.id}, column ${i + 1}: an icon at ${icon} under a heading at ${h.at}`);
        else if (name !== undefined && Math.abs(name - nameAt) > 0.1) off.push(`${row.id}, column ${i + 1}: a name at ${name} under a heading at ${h.at}, wanted ${nameAt}`);
      });
    }
    if (!read) return;
    if (isTree && top !== 16) off.push(`the top rows start ${top} pt past the heading, wanted 16`);
    tables++;
    check(`table-heading.${n.id}`, !off.length, off.length ? `${off.length} of ${read} cells start elsewhere: ${off[0]}` : `${read} cells, ${hasIcons ? "with" : "without"} icons, start under their headings`);
  })(tree);
}
check("table-heading.found", tables > 0, `${tables} tables read`);
const apps = open("table-absent", "table-rows-whose-item-is-not-there-now");
for (const mode of apps ? ["light", "dark"] : []) {
  const name = "table-absent";
  const pic = apps.picture(mode);
  // The last cell ends past the selection's round end, where the ground shows.
  const read = reader(name, apps, mode, (...given) => {
    const boxes = tableRow(...given);
    return typeof boxes === "string" ? boxes : { ...boxes, text: boxes.text.map((v, i) => (i === 2 ? v - 16 : v)) };
  });
  const [there, absent, installing] = ["terminal", "radio", "player"].map((id) => read(`tab-rest-${id}`));
  if (there && absent && installing) {
    const [a, b, c] = [there, absent, installing].map((r) => dist(r.text, r.fill));
    check(`${name}.rest.text.${mode}`, a - b > APART && Math.abs(b - c) <= SAME, `the text's contrast ${a} there, ${b} removed, ${c} being installed: wanted two looks, the last two paler`);
    check(`${name}.rest.icon.${mode}`, dist(absent.icon, absent.text) <= SAME, `the icon ${rgb(absent.icon)}, the row's text ${rgb(absent.text)}: wanted the text's ink`);
  }
  // Selected, with the focus and without it, a row that is not there stays paler than one that is.
  for (const look of ["focused", "unfocused"]) {
    const [there, one] = ["notes", "radio"].map((id) => read(`tab-${look}-${id}`));
    if (there && one) check(`${name}.${look}.${mode}`, dist(there.text, there.fill) - dist(one.text, one.fill) > APART && dist(one.icon, one.text) <= SAME,
      `selected, the text's contrast ${dist(there.text, there.fill)} there and ${dist(one.text, one.fill)} absent, whose icon is ${rgb(one.icon)} beside text ${rgb(one.text)}`);
  }
  // A point of the picture's flat part, 5 pt above its middle and clear of its symbol, against the same
  // point of it whole. The picture is 16 pt, 8 pt inside the row.
  const point = (id, dx = 0, dy = -5) => {
    const row = apps.byId.get(id);
    if (!row) return void check(`${name}.${id}.${mode}`, false, `no row #${id}`);
    const [x, y, , h] = apps.local(row.bounds);
    return at(pic, Math.floor((x + 19 + dx) * scale), Math.floor((y + h / 2 + dy) * scale));
  };
  // Its picture is at half strength in all three: the same color of its own, halfway to each row's
  // ground.
  const [rest, focused, unfocused] = ["rest", "focused", "unfocused"].map((look) => ({ color: point(`tab-${look}-browser`), row: read(`tab-${look}-browser`) }));
  if (rest.color && rest.row) {
    const whole = rest.color.slice(0, 3).map((v, i) => 2 * v - rest.row.fill[i]);
    for (const [look, one] of [["focused", focused], ["unfocused", unfocused]]) {
      if (!one.color || !one.row) continue;
      const half = whole.map((v, i) => Math.round((v + one.row.fill[i]) / 2));
      check(`${name}.picture.${look}.${mode}`, dist(one.color, half) <= 8, `${rgb(one.color)}: wanted ${rgb(half)}, half of the picture's ${rgb(whole)} over ${rgb(one.row.fill)}`);
    }
  }
  for (const id of ["tab-rest-mail", "tab-focused-mail"]) {
    const row = read(id);
    const edges = [[-10.9, 0], [4.9, 0], [-3, -7.9], [-3, 7.9]].map(([dx, dy]) => point(id, dx, dy));
    if (row && edges.every(Boolean)) check(`${name}.no-line.${id}.${mode}`, edges.every((c) => dist(c, row.fill) <= 2), `at the edges of the icon's place ${edges.map(rgb).join(" ")}: wanted the row's ground ${rgb(row.fill)}`);
  }
  // The icon's own violet there is known: blue leads red by 66, and by half of it faded.
  const videos = point("tab-rest-videos");
  if (videos) check(`${name}.picture.rest.${mode}`, Math.abs(videos[2] - videos[0] - 33) <= 6, `the picture of an app being installed ${rgb(videos)}: wanted at half strength`);
}
// A drawn icon keeps its colors, so a row that stands back dims it instead (T772, T2386): in the
// same look and on the same ground, a folder that is not there now is halfway between a folder that
// is and the row's ground. With the focus (`0`) and without it.
const drawn = open("table-drawn-back", "rows-that-stand-back");
for (const mode of drawn ? ["light", "dark"] : []) {
  const name = "table-drawn-back";
  const pic = drawn.picture(mode);
  const read = reader(name, drawn, mode, () => ({ icon: [0, 0, 1, 1], text: [0, 0, 1, 1] }));
  for (const [look, at_] of [["focused", 0], ["unfocused", 1]]) {
    const [there, absent] = ["documents", "downloads"].map((id) => {
      const row = drawn.byId.get(`${mode}-back-${at_}-${id}`);
      if (!row) return void check(`${name}.${id}.${look}.${mode}`, false, "no row");
      const [x, y, w, h] = drawn.local(row.bounds);
      // Low and to the start in the folder's body, clear of its emblem.
      return { color: at(pic, Math.floor((x + 12) * scale), Math.floor((y + h / 2 + 4) * scale)), fill: read(`${mode}-back-${at_}-${id}`)?.fill };
    });
    if (!there?.fill || !absent?.fill) continue;
    const half = there.color.slice(0, 3).map((v, i) => Math.round((v + there.fill[i]) / 2));
    check(`${name}.${look}.${mode}`, dist(there.color, there.fill) > APART && dist(absent.color, half) <= 10,
      `the folder ${rgb(there.color)} there and ${rgb(absent.color)} not there, over ${rgb(there.fill)}: wanted ${rgb(half)}`);
  }
}
// Not process.exit() (toolbar-size.mjs says why).
process.exitCode = failed;
