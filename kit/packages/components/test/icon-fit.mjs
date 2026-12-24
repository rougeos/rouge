// Icons fitted to whole pixels on a display at scale 1 (docs/icons-at-1x.md), from two snapshots
// of "Icons at whole pixels" at one scale: one as it is, one drawn with KIT_ICON_FIT=0.
//
//   node test/icon-fit.mjs <snapshot folder> <the one with KIT_ICON_FIT=0> <scale>
//
// At scale 1, for 16, 14 and 12 pt:
//   - a plus is centered: its two middle columns, and rows, have the same half tone, as without the
//     fit, and nothing beside them; the middle of its ink is the icon's;
//   - the sides, the bottom and the top of a calendar and a folder, outline and filled, fill whole
//     pixels: along a line across them every pixel is the ink's or the paper's;
//   - a server's two lights, which are dots a pixel wide, are drawn, in full ink;
//   - an outline with no straight stem (a circle, a star, a check, an x) is drawn as without the fit,
//     pixel for pixel.
// At 20 pt, past the largest size that is fitted, every icon is drawn as without the fit, byte for
// byte, light and dark.
// At any other scale both pictures are the same, pixel for pixel, light and dark. The exit status is
// the number of failed checks.
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { readPng, devBox, at } from "./picture.mjs";

const [dir, plainDir, scaleArg = "1"] = process.argv.slice(2);
const scale = Number(scaleArg);
let failed = 0;
const check = (name, ok, detail) => { if (!ok) failed++; console.log(`${ok ? "PASS" : "FAIL"} ${name}: ${detail}`); };
const percent = (c) => `${Math.round(c * 100)}%`;

const slug = (folder) => readdirSync(folder).find((f) => /--icons-at-whole-pixels\.tree\.json$/.test(f))?.replace(".tree.json", "");
const [name, plainName] = [slug(dir), slug(plainDir)];
if (!name || !plainName) { console.log(`FAIL icon-fit.found: no "Icons at whole pixels" entry in ${name ? plainDir : dir}`); process.exit(1); }
const picture = (folder, slug, mode) => readPng(join(folder, `${slug}.${mode}.png`), scale);

if (scale !== 1) {
  for (const mode of ["light", "dark"]) {
    const [a, b] = [picture(dir, name, mode), picture(plainDir, plainName, mode)];
    let different = 0;
    for (let i = 0; i < a.px.length; i += 4) if ([0, 1, 2, 3].some((k) => a.px[i + k] !== b.px[i + k])) different++;
    check(`icon-fit.as-before.${mode}`, a.w === b.w && a.h === b.h && !different, `${a.w}x${a.h} at scale ${scale}, ${different} pixels differ`);
  }
} else {
  const tree = JSON.parse(readFileSync(join(dir, `${name}.tree.json`), "utf8"));
  const [ox, oy] = tree.bounds;
  const [fitted, plain] = [picture(dir, name, "light"), picture(plainDir, plainName, "light")];
  const boxes = new Map();
  (function walk(n) { if (n.id?.startsWith("fit-")) boxes.set(n.id, [n.bounds[0] - ox, n.bounds[1] - oy, n.bounds[2], n.bounds[3]]); for (const c of n.children ?? []) walk(c); })(tree);
  /** An icon's coverage, 0 (paper) to 1 (ink), as rows of pixels. */
  const read = (pic, id, size) => {
    if (!boxes.has(id)) throw new Error(`${id} is not in the tree`);
    const [x0, y0] = devBox(pic, boxes.get(id));
    return Array.from({ length: size }, (_, y) => Array.from({ length: size }, (_, x) => 1 - at(pic, x0 + x, y0 + y)[0] / 255));
  };
  const turned = (rows) => rows[0].map((_, x) => rows.map((row) => row[x]));

  for (const mode of ["light", "dark"]) {
    const [a, b] = [picture(dir, name, mode), picture(plainDir, plainName, mode)];
    const larger = [...boxes].filter(([id]) => id.startsWith("fit-20-")), changed = [];
    for (const [id, box] of larger) {
      const [x0, y0, x1, y1] = devBox(a, box);
      const bytes = (pic) => Array.from({ length: y1 - y0 }, (_, y) => Buffer.from(pic.px.subarray(((y0 + y) * pic.w + x0) * 4, ((y0 + y) * pic.w + x1) * 4)));
      if (!Buffer.concat(bytes(a)).equals(Buffer.concat(bytes(b)))) changed.push(id);
    }
    check(`icon-fit.larger.20.${mode}`, larger.length > 20 && !changed.length, `${larger.length} icons, ${changed.length} differ from the drawing without the fit${changed.length ? `: ${changed.slice(0, 5).join(", ")}` : ""}`);
  }

  for (const size of [16, 14, 12]) {
    const middle = size / 2, quarter = Math.round(size / 4);
    const pluses = [fitted, plain].map((pic) => read(pic, `fit-${size}-plus`, size));
    for (const [line, now, before] of [["upright", ...pluses.map((p) => p[quarter])], ["bar", ...pluses.map((p) => turned(p)[quarter])]]) {
      const [a, b] = [now[middle - 1], now[middle]];
      const beside = Math.max(...now.filter((_, k) => k !== middle - 1 && k !== middle));
      check(`icon-fit.centered.${size}.${line}`, Math.abs(a - b) <= 0.02 && a > 0.3 && a < 0.8 && beside < 0.01 && Math.abs(a - before[middle - 1]) < 0.01,
        `${percent(a)} and ${percent(b)} either side of the middle, ${percent(beside)} beside them; ${percent(before[middle - 1])} without the fit`);
    }
    // A twentieth of a pixel: the renderer draws a line's two round ends a little differently, which
    // puts today's plus 0.035 off at 14 px.
    let ink = 0, sx = 0, sy = 0;
    pluses[0].forEach((row, y) => row.forEach((c, x) => { ink += c; sx += c * (x + 0.5); sy += c * (y + 0.5); }));
    check(`icon-fit.balanced.${size}.plus`, Math.hypot(sx / ink - middle, sy / ink - middle) < 0.05, `the middle of its ink at ${(sx / ink).toFixed(2)}, ${(sy / ink).toFixed(2)} of ${size}`);

    for (const icon of ["calendar", "folder", "calendar-filled", "folder-filled"]) {
      const rows = read(fitted, `fit-${size}-${icon}`, size);
      // Across the sides, under the calendar's line; and down through the top and the bottom, between
      // the calendar's rings and right of the folder's tab.
      const [row, column] = [Math.floor(size * 0.7), Math.floor(size * (icon.startsWith("folder") ? 0.7 : 0.5))];
      for (const [across, line] of [["sides", rows[row]], ["ends", turned(rows)[column]]]) {
        const soft = line.filter((c) => c > 0.03 && c < 0.97), inked = line.filter((c) => c >= 0.97).length;
        check(`icon-fit.whole.${size}.${icon}.${across}`, !soft.length && inked >= 2, line.map((c) => (c < 0.03 ? "." : c > 0.97 ? "#" : percent(c))).join(" "));
      }
    }

    // The lights are at 6, 6 and 6, 18 of the drawing's 24 units.
    const server = read(fitted, `fit-${size}-server`, size), left = Math.floor(size / 4);
    const lights = [left, size - 1 - left].map((y) => Math.max(...[-1, 0, 1].flatMap((dy) => [-1, 0, 1].map((dx) => server[y + dy][left + dx]))));
    check(`icon-fit.dots.${size}.server`, lights.every((c) => c > 0.7), `the darkest pixel of each light ${lights.map(percent).join(" and ")}`);

    for (const icon of ["circle", "star", "check", "x", "chevron-right"]) {
      const [now, before] = [fitted, plain].map((pic) => read(pic, `fit-${size}-${icon}`, size));
      const most = Math.max(...now.flatMap((row, y) => row.map((c, x) => Math.abs(c - before[y][x]))));
      check(`icon-fit.left.${size}.${icon}`, most === 0 && now.flat().some((c) => c > 0.3), `at most ${percent(most)} from the drawing without the fit`);
    }
  }
}
// Not process.exit() (toolbar-size.mjs says why).
process.exitCode = failed;
