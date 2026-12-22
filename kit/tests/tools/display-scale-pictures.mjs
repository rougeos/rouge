// Makes the pictures of the canvas's "Lab/Display scale" entries (T289,
// apps/canvas/entries/displayScale.canvas.tsx) in apps/canvas/entries/display-scale/, from
// snapshots of that file's hidden fixtures ("Scene", "Lines at 1.25", "Lines at 1.5", "Lines at
// 1.75") at 1.25, 1.5, 1.75 and 2. Run from kit/, then commit what it writes:
//
//   for s in 1.25 1.5 1.75 2; do
//     node packages/canvas/node/cli.mjs snapshot apps/canvas --only "Lab/Display scale/Scene,Lab/Display scale/Lines*" --scale $s --out <dir>/s$s
//   done                      # or apps/canvas/dev/snapshot-mac with the same options, on a Mac
//   node tests/tools/display-scale-pictures.mjs <dir>
//
// It writes, for each scale S and each appearance (light, dark):
// - scene-S-exact: the scene drawn at S, as the snapshot drew it;
// - scene-S-shrunk: the scene drawn at 2, shrunk to the same size with one bilinear sample at each
//   pixel's center, in the picture's own (sRGB-encoded) values, with no smaller levels: what a
//   compositor does when it draws a window's buffer of scale 2 onto a screen at S with linear
//   filtering (GNOME's way for windows that cannot draw at S; the proposal's section 8.1);
// - lines-S-pixel, lines-S-whole, lines-S-exact: the line fixture drawn at S, cut into its three
//   cells (112 by 72 points each, side by side): the 1 pt line one device pixel wide, the nearest
//   whole number of pixels, and its exact width.
// Every picture is opaque, written as 8-bit RGB with a filter chosen per row, so it stays small.
import { mkdirSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { deflateSync } from "node:zlib";
import { readPng } from "../../packages/components/test/picture.mjs";

//
// Constants.
//

const SCALES = ["1.25", "1.5", "1.75"];
const MODES = ["light", "dark"];
const WAYS = ["pixel", "whole", "exact"];
/** One cell of the line fixture, in points (displayScale.canvas.tsx's CELL). */
const CELL = [112, 72];
const OUT = join(dirname(fileURLToPath(import.meta.url)), "..", "..", "apps", "canvas", "entries", "display-scale");

//
// Pictures.
//

/** The snapshot of the fixture whose file name ends in `slug`, in folder `dir`. */
function snapshot(dir, slug, mode) {
  const name = readdirSync(dir).find(f => f.endsWith(`--${slug}.${mode}.png`));
  if (!name) {
    throw new Error(`no ${slug}.${mode}.png in ${dir}`);
  }
  return readPng(join(dir, name));
}

/** `src` shrunk by `f` (the output is `f` times the input) to `w` by `h`: one bilinear sample at
 *  each output pixel's center, mapped back into the source (u = (x + 0.5) / f - 0.5), clamped to
 *  the edge, as a GPU samples a texture with linear filtering and no mipmaps. */
function bilinear(src, f, w, h) {
  const px = new Uint8Array(w * h * 4);
  const coord = (i, n) => {
    const u = Math.min(Math.max((i + 0.5) / f - 0.5, 0), n - 1);
    const i0 = Math.floor(u);
    return [i0, Math.min(i0 + 1, n - 1), u - i0];
  };
  const xs = Array.from({ length: w }, (_, x) => coord(x, src.w));
  for (let y = 0; y < h; y++) {
    const [y0, y1, fy] = coord(y, src.h);
    for (let x = 0; x < w; x++) {
      const [x0, x1, fx] = xs[x];
      for (let c = 0; c < 3; c++) {
        const p = (yy, xx) => src.px[(yy * src.w + xx) * 4 + c];
        const top = p(y0, x0) * (1 - fx) + p(y0, x1) * fx;
        const bottom = p(y1, x0) * (1 - fx) + p(y1, x1) * fx;
        px[(y * w + x) * 4 + c] = Math.round(top * (1 - fy) + bottom * fy);
      }
      px[(y * w + x) * 4 + 3] = 255;
    }
  }
  return { w, h, px };
}

/** The part of `src` at `x`, `y` (pixels), `w` by `h`. */
function crop(src, x, y, w, h) {
  const px = new Uint8Array(w * h * 4);
  for (let r = 0; r < h; r++) {
    px.set(src.px.subarray(((y + r) * src.w + x) * 4, ((y + r) * src.w + x + w) * 4), r * w * 4);
  }
  return { w, h, px };
}

//
// PNG out.
//

const CRC = Array.from({ length: 256 }, (_, n) => {
  let c = n;
  for (let k = 0; k < 8; k++) {
    c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
  }
  return c >>> 0;
});

function chunk(type, data) {
  const head = Buffer.alloc(4);
  head.writeUInt32BE(data.length);
  const body = Buffer.concat([Buffer.from(type, "latin1"), data]);
  let c = 0xffffffff;
  for (const b of body) {
    c = CRC[(c ^ b) & 255] ^ (c >>> 8);
  }
  const crc = Buffer.alloc(4);
  crc.writeUInt32BE((c ^ 0xffffffff) >>> 0);
  return Buffer.concat([head, body, crc]);
}

/** An opaque picture as an 8-bit RGB PNG, each row with the filter whose output sums smallest. */
function writeRgb(file, { w, h, px }) {
  const stride = w * 3;
  const rows = Array.from({ length: h }, (_, y) => {
    const row = Buffer.alloc(stride);
    for (let x = 0; x < w; x++) {
      row[x * 3] = px[(y * w + x) * 4];
      row[x * 3 + 1] = px[(y * w + x) * 4 + 1];
      row[x * 3 + 2] = px[(y * w + x) * 4 + 2];
    }
    return row;
  });
  const out = [];
  rows.forEach((cur, y) => {
    const prev = y ? rows[y - 1] : Buffer.alloc(stride);
    const candidates = [0, 1, 2, 3, 4].map(f => {
      const line = Buffer.alloc(stride + 1);
      line[0] = f;
      for (let i = 0; i < stride; i++) {
        const a = i >= 3 ? cur[i - 3] : 0;
        const b = prev[i];
        const c = i >= 3 ? prev[i - 3] : 0;
        const p = a + b - c;
        const paeth = Math.abs(p - a) <= Math.abs(p - b) && Math.abs(p - a) <= Math.abs(p - c) ? a : Math.abs(p - b) <= Math.abs(p - c) ? b : c;
        const pred = [0, a, b, (a + b) >> 1, paeth][f];
        line[i + 1] = (cur[i] - pred) & 255;
      }
      return line;
    });
    const cost = line => line.subarray(1).reduce((s, v) => s + (v < 128 ? v : 256 - v), 0);
    out.push(candidates.reduce((best, line) => (cost(line) < cost(best) ? line : best)));
  });
  const ihdr = Buffer.alloc(13);
  ihdr.writeUInt32BE(w, 0);
  ihdr.writeUInt32BE(h, 4);
  ihdr[8] = 8;
  ihdr[9] = 2;
  const sig = Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]);
  writeFileSync(file, Buffer.concat([sig, chunk("IHDR", ihdr), chunk("IDAT", deflateSync(Buffer.concat(out), { level: 9 })), chunk("IEND", Buffer.alloc(0))]));
}

//
// Main.
//

const [root] = process.argv.slice(2);
if (!root) {
  console.error("usage: node tests/tools/display-scale-pictures.mjs <folder with s1.25, s1.5, s1.75 and s2>");
  process.exit(2);
}
mkdirSync(OUT, { recursive: true });
let bytes = 0;
const write = (name, pic) => {
  const file = join(OUT, name);
  writeRgb(file, pic);
  bytes += readFileSync(file).length;
  console.log(`${name}: ${pic.w} by ${pic.h}`);
};
for (const s of SCALES) {
  const dir = join(root, `s${s}`);
  for (const mode of MODES) {
    const exact = snapshot(dir, "scene", mode);
    const two = snapshot(join(root, "s2"), "scene", mode);
    write(`scene-${s}-exact.${mode}.png`, exact);
    write(`scene-${s}-shrunk.${mode}.png`, bilinear(two, Number(s) / 2, exact.w, exact.h));
    const lines = snapshot(dir, `lines-at-${s.replace(".", "-")}`, mode);
    const [cw, ch] = CELL.map(v => v * Number(s));
    WAYS.forEach((way, i) => write(`lines-${s}-${way}.${mode}.png`, crop(lines, i * cw, 0, cw, ch)));
  }
}
console.log(`${Math.round(bytes / 1024)} KB in ${OUT}`);
