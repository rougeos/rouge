// A film's strip: its frames side by side in rows, each under its time, to be read at one look.
import { Img } from "@rouge-kit/inspect/png";

/** 5 by 7 letters, a row a number: what the times are written with. */
const GLYPHS = {
  0: [14, 17, 19, 21, 25, 17, 14], 1: [4, 12, 4, 4, 4, 4, 14], 2: [14, 17, 1, 2, 4, 8, 31], 3: [31, 2, 4, 2, 1, 17, 14], 4: [2, 6, 10, 18, 31, 2, 2],
  5: [31, 16, 30, 1, 1, 17, 14], 6: [6, 8, 16, 30, 17, 17, 14], 7: [31, 1, 2, 4, 8, 8, 8], 8: [14, 17, 17, 14, 17, 17, 14], 9: [14, 17, 17, 15, 1, 2, 12],
  ".": [0, 0, 0, 0, 0, 12, 12], m: [0, 0, 26, 21, 21, 21, 21], s: [0, 0, 15, 16, 14, 1, 30], " ": [0, 0, 0, 0, 0, 0, 0],
};

const INK = [26, 26, 26], PAPER = 214;
/** The most pixels across: a wider strip is made of smaller frames. */
const WIDEST = 3200;
const GAP = 12, DOT = 3, LABEL = 7 * DOT + GAP;

function write(img, x, y, text) {
  for (const [i, c] of [...text].entries()) {
    for (const [row, bits] of (GLYPHS[c] ?? GLYPHS[" "]).entries()) {
      for (let col = 0; col < 5; col++) {
        if (!(bits & (16 >> col))) continue;
        for (let dy = 0; dy < DOT; dy++) for (let dx = 0; dx < DOT; dx++) img.set(x + (i * 6 + col) * DOT + dx, y + row * DOT + dy, ...INK);
      }
    }
  }
}

/** Every `n`th pixel each way, as the mean of its square. */
function shrunk(img, n) {
  if (n === 1) return img;
  const out = new Img(Math.floor(img.width / n), Math.floor(img.height / n));
  for (let y = 0; y < out.height; y++) {
    for (let x = 0; x < out.width; x++) {
      const sum = [0, 0, 0, 0];
      for (let dy = 0; dy < n; dy++) for (let dx = 0; dx < n; dx++) img.at(x * n + dx, y * n + dy).forEach((v, i) => { sum[i] += v; });
      out.set(x, y, ...sum.map((v) => Math.round(v / (n * n))));
    }
  }
  return out;
}

/** The strip of these frames (`{ t, img }`), `cols` to a row; by default a column for a tall
 *  enough strip, so that a wide frame stands above the next and a narrow one beside it. */
export function strip(frames, cols) {
  const widest = Math.max(...frames.map((f) => f.img.width)), tallest = Math.max(...frames.map((f) => f.img.height));
  const across = cols ?? Math.min(frames.length, Math.max(1, Math.round(Math.sqrt((frames.length * tallest) / widest))));
  const n = Math.max(1, Math.ceil((across * (widest + GAP) + GAP) / WIDEST));
  const cell = [Math.max(Math.floor(widest / n), 9 * 6 * DOT), Math.floor(tallest / n) + LABEL];
  const rows = Math.ceil(frames.length / across);
  const out = new Img(across * (cell[0] + GAP) + GAP, rows * (cell[1] + GAP) + GAP);
  out.data.fill(PAPER);
  for (let i = 3; i < out.data.length; i += 4) out.data[i] = 255;
  for (const [i, frame] of frames.entries()) {
    const x = GAP + (i % across) * (cell[0] + GAP), y = GAP + Math.floor(i / across) * (cell[1] + GAP);
    write(out, x, y, `${Math.round(frame.t * 10) / 10} ms`);
    const img = shrunk(frame.img, n);
    for (let row = 0; row < img.height; row++) img.data.copy(out.data, ((y + LABEL + row) * out.width + x) * 4, row * img.width * 4, (row + 1) * img.width * 4);
  }
  return out;
}
