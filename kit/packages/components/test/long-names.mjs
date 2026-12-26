// A name longer than its line (src/text.canvas.tsx), in light and dark:
//   - beside a button, from "Text: long names": the text stays in its box, so nothing is drawn
//     between it and the button, nor after the button, for a name with nowhere to break (in plain
//     text, as a styled run, in two lines at most) as for a short one; a name with spaces still
//     wraps between its words, a short one takes one line;
//   - inside a word a line breaks between characters, never inside one, from "Text: long names,
//     two spellings": accents as marks are drawn as the composed letters are, and joined emoji
//     with no place to break between them as those with one, at three widths;
//   - the accessibility tree has every name whole.
//
//   node test/long-names.mjs <snapshot folder> [scale]
// Exit status: the number of failed checks.
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { readPng, at } from "./picture.mjs";

const [dir, scaleArg = "1"] = process.argv.slice(2);
const scale = Number(scaleArg);
let failed = 0;
const check = (name, ok, detail) => { if (!ok) failed++; console.log(`${ok ? "PASS" : "FAIL"} long-names.${name}: ${detail}`); };

/** An entry's slug and its elements by id: their boxes from the picture's corner, and labels. */
function entryOf(ending) {
  const file = readdirSync(dir).find((f) => f.endsWith(`${ending}.tree.json`));
  if (!file) { return undefined; }
  const tree = JSON.parse(readFileSync(join(dir, file), "utf8"));
  const [ox, oy] = tree.bounds;
  const nodes = {};
  (function walk(n) {
    if (n.id) { nodes[n.id] = { box: [n.bounds[0] - ox, n.bounds[1] - oy, n.bounds[2], n.bounds[3]], label: n.label }; }
    for (const c of n.children ?? []) { walk(c); }
  })(tree);
  return { slug: file.replace(/\.tree\.json$/, ""), nodes };
}

const names = entryOf("text-long-names"), spellings = entryOf("text-long-names-two-spellings");
if (!names || !spellings) { console.log("FAIL long-names: no snapshot of its entries"); process.exit(1); }

/** The pixels in the box that are not the color of its top start corner, as rows from the box's
 *  top: each row's first and last such column from the box's start. */
function ink(pic, [x, y, w, h]) {
  const x0 = Math.ceil(x * scale), y0 = Math.ceil(y * scale), x1 = Math.floor((x + w) * scale), y1 = Math.floor((y + h) * scale);
  const ground = at(pic, x0, y0);
  const rows = new Map();
  for (let py = y0; py < y1; py++) {
    for (let px = x0; px < x1; px++) {
      if (Math.max(...[0, 1, 2].map((i) => Math.abs(at(pic, px, py)[i] - ground[i]))) > 24) {
        const row = rows.get(py - y0);
        rows.set(py - y0, [row?.[0] ?? px - x0, px - x0]);
      }
    }
  }
  return rows;
}

const boxOf = (id) => names.nodes[id].box;
const line = boxOf("short-text")[3];
const lines = (id) => Math.round(boxOf(id)[3] / line);
check("short-one-line", line > 10 && line < 30, `${line} pt tall`);
check("spaces-wrap-between-words", lines("spaced-text") === 4, `${lines("spaced-text")} lines`);
check("clamped.two-lines", lines("clamped-text") === 2, `${lines("clamped-text")} lines`);
for (const id of ["unbroken", "accents", "run", "clamped"]) {
  if (id !== "clamped") { check(`${id}.takes-more-lines`, lines(`${id}-text`) > 3, `${lines(`${id}-text`)} lines`); }
  check(`${id}.whole-for-a-screen-reader`, /Dawn\.jpg”?\.$/.test(names.nodes[`${id}-text`].label ?? ""), names.nodes[`${id}-text`].label?.length);
}

/** Where each line of the text in the box starts and ends, in points from the box's start. */
function ends(pic, box, tall) {
  const out = [];
  for (const [y, [first, last]] of ink(pic, box)) {
    const i = Math.floor(y / (tall * scale));
    out[i] = [Math.min(out[i]?.[0] ?? Infinity, first / scale), Math.max(out[i]?.[1] ?? 0, last / scale)];
  }
  return out;
}

const LEEWAY = 1.5; // points: a letter with a mark may be a hair wider than the composed one
for (const appearance of ["light", "dark"]) {
  const pic = readPng(join(dir, `${names.slug}.${appearance}.png`), scale);
  for (const id of ["short", "spaced", "unbroken", "accents", "run", "clamped"]) {
    const row = boxOf(`${id}-row`), text = boxOf(`${id}-text`), button = boxOf(`${id}-button`);
    const between = [text[0] + text[2] + 1, row[1], button[0] - text[0] - text[2] - 2, row[3]];
    const after = [button[0] + button[2] + 1, row[1] + 12, row[0] + row[2] - button[0] - button[2] - 2, row[3] - 24];
    const over = ink(pic, between).size, past = ink(pic, after).size;
    check(`${appearance}.${id}.clear-of-the-button`, over === 0 && past === 0, `rows of ink between the text and the button: ${over}, after it: ${past}`);
  }
  const pairs = readPng(join(dir, `${spellings.slug}.${appearance}.png`), scale);
  for (const id of ["accents", "family"]) {
    for (const w of ["60", "75", "100"]) {
      const [a, b] = ["plain", "other"].map((s) => spellings.nodes[`${id}-${w}-${s}`].box);
      const tall = a[3] / Math.round(a[3] / line);
      const [p, o] = [a, b].map((box) => ends(pairs, box, tall));
      const same = p.length === o.length && p.every((e, n) => Math.abs(e[0] - o[n][0]) <= LEEWAY && Math.abs(e[1] - o[n][1]) <= LEEWAY);
      const show = (all) => all.map((e) => e.map((v) => v.toFixed(1)).join("-")).join(" ");
      check(`${appearance}.${id}-${w}.no-character-broken`, p.length > 1 && a[3] === b[3] && same, `lines from and to, ${show(p)} against ${show(o)}`);
    }
  }
}
process.exitCode = failed;
