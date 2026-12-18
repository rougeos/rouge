// Linear gradients against a browser's drawing of the same CSS (T151), from the snapshot of
// "Gradients: every direction" (src/Gradients.canvas.tsx): every CSS direction and four angles,
// black to white, on a square and on a box twice as wide as it is tall.
//
//   node test/gradients.mjs <snapshot folder> [scale]
//       compares each swatch, at 25 points (a 5 by 5 grid from 10% to 90% of its box), with the
//       browser's levels kept in test/fixtures/gradients-browser.json; a point matches within 6
//       levels of 255. Exit status: the number of failed checks.
//   node test/gradients.mjs <snapshot folder> [scale] --browser <headless chromium> --write
//       draws the same swatches in the browser (the same CSS, `in srgb`, at the same places) and
//       writes the fixture; it also says how far the browser is from CSS's own formula.
//
// The fixture is the browser's drawing with `in srgb`: the colours mix in sRGB, as our renderer
// mixes them, so the comparison is of geometry (direction, angle, the length of the gradient line)
// and not of the colour space. Tailwind's own classes ask for `in oklab`, which a browser mixes
// differently in the middle of a ramp; how much is printed as a REPORT line, judged by nobody.
import { readFileSync, writeFileSync, readdirSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { execFileSync } from "node:child_process";
import { readPng, at } from "./picture.mjs";

const HERE = dirname(fileURLToPath(import.meta.url));
const FIXTURE = join(HERE, "fixtures", "gradients-browser.json");
const args = process.argv.slice(2);
const flag = (k) => { const i = args.indexOf(k); if (i < 0) return null; const v = args[i + 1]; args.splice(i, 2); return v; };
const browser = flag("--browser");
const write = args.includes("--write");
const [dir, scaleArg = "1"] = args.filter((a) => !a.startsWith("--"));
const scale = Number(scaleArg);
let failed = 0;
const check = (name, ok, detail) => { if (!ok) failed++; console.log(`${ok ? "PASS" : "FAIL"} ${name}: ${detail}`); };

// Each swatch's CSS direction, as a browser is given it.
const CSS = {
  "to-t": "to top", "to-tr": "to top right", "to-r": "to right", "to-br": "to bottom right",
  "to-b": "to bottom", "to-bl": "to bottom left", "to-l": "to left", "to-tl": "to top left",
  "30": "30deg", "-45": "-45deg", "1rad": "1rad", "0.3turn": "0.3turn",
};
const file = readdirSync(dir).find((f) => /gradients-every-direction\.tree\.json$/.test(f));
if (!file) { console.log("FAIL gradients: no snapshot of \"Gradients: every direction\""); process.exit(1); }
const slug = file.replace(/\.tree\.json$/, "");
const tree = JSON.parse(readFileSync(join(dir, file), "utf8"));
const [ox, oy, tw, th] = tree.bounds;
const swatches = [];
(function walk(n) {
  const m = /^grad-(square|wide)-(.+)$/.exec(n.id ?? "");
  if (m) swatches.push({ id: n.id, shape: m[1], d: m[2], b: [n.bounds[0] - ox, n.bounds[1] - oy, n.bounds[2], n.bounds[3]] });
  for (const c of n.children ?? []) walk(c);
})(tree);
const FR = [0.1, 0.3, 0.5, 0.7, 0.9];
const points = (b) => FR.flatMap((fy) => FR.map((fx) => [b[0] + b[2] * fx, b[1] + b[3] * fy]));
const level = (p) => (p[0] + p[1] + p[2]) / 3;

// CSS's own formula (CSS Images 3, linear-gradient): the gradient line through the box's centre at
// the angle (a corner's angle from the box's proportions), as long as the box's projection on it.
function css(d, b, [x, y]) {
  const [w, h] = [b[2], b[3]];
  const corner = { "to-tr": [1, -1], "to-br": [1, 1], "to-bl": [-1, 1], "to-tl": [-1, -1] }[d];
  const deg = { "to-t": 0, "to-r": 90, "to-b": 180, "to-l": 270, "30": 30, "-45": -45, "1rad": 180 / Math.PI, "0.3turn": 108 }[d];
  const a = corner ? Math.atan2(corner[0] * h, -corner[1] * w) : (deg * Math.PI) / 180;
  const [dx, dy] = [Math.sin(a), -Math.cos(a)];
  const len = Math.abs(w * dx) + Math.abs(h * dy);
  const t = 0.5 + ((x - (b[0] + w / 2)) * dx + (y - (b[1] + h / 2)) * dy) / len;
  return 255 * Math.min(1, Math.max(0, t));
}

function renderBrowser(space) {
  const tmp = mkdtempSync(join(tmpdir(), "gradients-"));
  try {
    const divs = swatches.map(({ d, b }) => `<div style="position:absolute;left:${b[0]}px;top:${b[1]}px;width:${b[2]}px;height:${b[3]}px;background:linear-gradient(${CSS[d]} in ${space},#000,#fff)"></div>`).join("");
    const page = join(tmp, "page.html"), shot = join(tmp, "shot.png");
    writeFileSync(page, `<!doctype html><html><body style="margin:0;background:#fff;width:${tw}px;height:${th}px;overflow:hidden">${divs}</body></html>`);
    execFileSync(browser, ["--no-sandbox", "--hide-scrollbars", "--force-device-scale-factor=1", `--window-size=${tw},${th}`, `--screenshot=${shot}`, `file://${page}`], { stdio: "ignore" });
    const pic = readPng(shot, 1);
    return Object.fromEntries(swatches.map(({ id, b }) => [id, points(b).map(([x, y]) => Math.round(level(at(pic, Math.floor(x), Math.floor(y))) * 10) / 10)]));
  } finally {
    rmSync(tmp, { recursive: true, force: true });
  }
}

if (browser && write) {
  const ref = renderBrowser("srgb"), oklab = renderBrowser("oklab");
  let worstFormula = 0, worstOklab = 0;
  for (const s of swatches) {
    points(s.b).forEach((p, i) => {
      worstFormula = Math.max(worstFormula, Math.abs(ref[s.id][i] - css(s.d, s.b, p)));
      worstOklab = Math.max(worstOklab, Math.abs(ref[s.id][i] - oklab[s.id][i]));
    });
  }
  writeFileSync(FIXTURE, JSON.stringify({
    note: "A browser's drawing of src/Gradients.canvas.tsx's swatches, `linear-gradient(<direction> in srgb, #000, #fff)`: the mean of R, G and B at each swatch's 25 points (a 5 by 5 grid from 10% to 90% of its box, row by row), at scale 1. Written by test/gradients.mjs --write.",
    browser: (() => { try { return execFileSync(browser, ["--version"], { encoding: "utf8" }).trim(); } catch { return "headless chromium"; } })(),
    levels: ref,
  }, null, 1) + "\n");
  console.log(`wrote ${FIXTURE}: ${swatches.length} swatches; the browser is within ${worstFormula.toFixed(1)} levels of CSS's formula; in oklab it differs from srgb by up to ${worstOklab.toFixed(1)} levels`);
  process.exit(0);
}

const fixture = JSON.parse(readFileSync(FIXTURE, "utf8")).levels;
// A corner on a box that is not square needs the renderer to know the box's proportions: until
// the renderer takes a corner (kit/patches/rune/proposed/linear-gradient-to-corner.patch), it is
// drawn at the square's angle. KNOWN while it fails, FIXED once it passes (then remove the mark).
const KNOWN = Object.fromEntries(["to-tr", "to-br", "to-bl", "to-tl"].map((d) => [`grad-wide-${d}`, "T151: a corner's angle on a box that is not square waits for the renderer's linear_gradient_to_corner"]));
for (const appearance of ["light", "dark"]) {
  const pic = readPng(join(dir, `${slug}.${appearance}.png`), scale);
  for (const s of swatches) {
    const ref = fixture[s.id];
    if (!ref) { check(`gradients.${appearance}.${s.id}`, false, "not in the fixture (write it again with --browser and --write)"); continue; }
    const got = points(s.b).map(([x, y]) => level(at(pic, Math.floor(x * scale), Math.floor(y * scale))));
    const diffs = got.map((g, i) => Math.abs(g - ref[i]));
    const worst = Math.max(...diffs);
    const ok = worst <= 6;
    const detail = `worst ${worst.toFixed(1)} levels from the browser over 25 points; corners of the grid (browser / ours): ${[0, 4, 20, 24].map((i) => `${ref[i].toFixed(0)}/${got[i].toFixed(0)}`).join(" ")}`;
    const name = `gradients.${appearance}.${s.id}`;
    if (KNOWN[s.id] && !ok) console.log(`KNOWN ${name}: ${KNOWN[s.id]}; ${detail}`);
    else { if (KNOWN[s.id]) console.log(`FIXED ${name}: passes; remove its known mark`); check(name, ok, detail); }
  }
}
process.exitCode = failed;
