// Shadow tokens against a browser's rendering of the same CSS values.
//
//   node test/shadows-vs-browser.mjs <snapshot folder> <headless chromium> [scale] [--max a]
//
// For each box of the "Shadow tokens" entry, in light and dark, this writes a page with a box of
// the same size, place, radius and fill on the same background, with the token's CSS shadow as
// written in kit/design/tokens.md (Tailwind's values for xs, sm and lg; theme.css for floating
// and dialog), renders it with headless Chromium at the same scale, and compares the shadow's
// opacity along two lines: down from the middle of the box's bottom edge, and right from the
// middle of its right edge, 150 pt each. Opacity is read as how much darker than the background
// a pixel is (1 - pixel / background, the channels averaged), which is exact for a black shadow.
// Prints per box the largest difference (in opacity, and in levels of 255) and a few samples of
// each profile; exits non-zero when a difference exceeds --max (default 0.02) and two levels.
import { readFileSync, writeFileSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { execFileSync } from "node:child_process";
import { readPng, devBox, at, round } from "./picture.mjs";

const CSS = {
  xs: () => "0 1px 2px 0 rgb(0 0 0 / 0.05)",
  sm: () => "0 1px 3px 0 rgb(0 0 0 / 0.1), 0 1px 2px -1px rgb(0 0 0 / 0.1)",
  lg: () => "0 10px 15px -3px rgb(0 0 0 / 0.1), 0 4px 6px -4px rgb(0 0 0 / 0.1)",
  floating: (dark) => `inset 0 0 0 0.5px ${dark ? "rgb(255 255 255 / 0.2)" : "rgb(0 0 0 / 0.2)"}, 0 24px 72px rgb(0 0 0 / 0.28), 0 8px 24px rgb(0 0 0 / 0.16)`,
  dialog: () => "0 24px 80px rgb(0 0 0 / 0.32), 0 8px 24px rgb(0 0 0 / 0.18)",
};

const args = process.argv.slice(2);
const maxAt = args.indexOf("--max");
const limit = maxAt >= 0 ? Number(args.splice(maxAt, 2)[1]) : 0.02;
const [dir, chromium, scaleArg = "2"] = args;
const scale = Number(scaleArg);
const slug = "components-foundations--shadow-tokens";
const tree = JSON.parse(readFileSync(join(dir, `${slug}.tree.json`), "utf8"));
const [ox, oy, tw, th] = tree.bounds;
const tmp = mkdtempSync(join(tmpdir(), "shadows-"));
const boxes = [];
(function walk(n) {
  if (/^shadow@/.test(n.label ?? "")) boxes.push({ token: n.label.slice(7), b: [n.bounds[0] - ox, n.bounds[1] - oy, n.bounds[2], n.bounds[3]] });
  for (const c of n.children ?? []) walk(c);
})(tree);

const hex = (p) => `rgb(${p[0]} ${p[1]} ${p[2]})`;
const lum = (p) => (p[0] + p[1] + p[2]) / 3;
let worst = 0;
for (const mode of ["light", "dark"]) {
  const pic = readPng(join(dir, `${slug}.${mode}.png`), scale);
  const bg = at(pic, 4, 4);
  const page = join(tmp, `${mode}.html`), shot = join(tmp, `${mode}.png`);
  const divs = boxes.map(({ token, b }) => {
    const [x0, y0] = devBox(pic, b);
    const fill = at(pic, x0 + Math.round(b[2] * scale / 2), y0 + Math.round(b[3] * scale / 2));
    return `<div style="position:absolute;left:${b[0]}px;top:${b[1]}px;width:${b[2]}px;height:${b[3]}px;border-radius:12px;background:${hex(fill)};box-shadow:${CSS[token](mode === "dark")}"></div>`;
  }).join("");
  writeFileSync(page, `<!doctype html><html><body style="margin:0;background:${hex(bg)};width:${tw}px;height:${th}px;overflow:hidden">${divs}</body></html>`);
  execFileSync(chromium, ["--no-sandbox", "--hide-scrollbars", `--force-device-scale-factor=${scale}`, `--window-size=${tw},${th}`, `--screenshot=${shot}`, `file://${page}`], { stdio: "ignore" });
  const ref = readPng(shot, scale);
  const bgl = lum(bg);
  for (const { token, b } of boxes) {
    const [x0, y0, x1, y1] = devBox(pic, b);
    const cx = (x0 + x1) >> 1, cy = (y0 + y1) >> 1, reach = 150 * scale;
    const alpha = (img, x, y) => 1 - lum(at(img, x, y)) / bgl;
    let max = 0, levels = 0;
    const down = [], right = [];
    for (let d = 1; d < reach; d++) {
      const a = [alpha(pic, cx, y1 - 1 + d), alpha(ref, cx, y1 - 1 + d)];
      const c = [alpha(pic, x1 - 1 + d, cy), alpha(ref, x1 - 1 + d, cy)];
      max = Math.max(max, Math.abs(a[0] - a[1]), Math.abs(c[0] - c[1]));
      levels = Math.max(levels, Math.abs(lum(at(pic, cx, y1 - 1 + d)) - lum(at(ref, cx, y1 - 1 + d))), Math.abs(lum(at(pic, x1 - 1 + d, cy)) - lum(at(ref, x1 - 1 + d, cy))));
      if ([1, 2, 4, 8, 16, 32, 64, 128, 200].includes(d)) { down.push([d / scale, round(a[0]), round(a[1])]); right.push([d / scale, round(c[0]), round(c[1])]); }
    }
    // On a dark background one level of 255 is several hundredths of opacity, so a difference
    // passes when it is within the limit or within two levels.
    if (levels > 2) worst = Math.max(worst, max);
    console.log(JSON.stringify({ token, mode, largest_opacity_difference: round(max), largest_level_difference: round(levels), "down [pt, ours, browser]": down, "right [pt, ours, browser]": right }));
  }
}
rmSync(tmp, { recursive: true });
console.log(`\nlargest opacity difference ${round(worst)} (limit ${limit})`);
process.exitCode = worst > limit ? 1 : 0; // not process.exit(): see checks.mjs
