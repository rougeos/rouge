// Picture operations for the canvas's control API and the checks: crop, pad, place side by side, magnify with a pixel
// grid, overlays, labels, pixel diff, ink bounds, colour samples and contrast. All on RGBA
// pictures (png.mjs) in device pixels.
import { Img } from "./png.mjs";

export function crop(img, x, y, w, h, bg = [0, 0, 0, 0]) {
  const out = new Img(w, h);
  for (let j = 0; j < h; j++) {
    for (let i = 0; i < w; i++) {
      const sx = x + i, sy = y + j, d = (j * w + i) * 4;
      if (sx < 0 || sy < 0 || sx >= img.width || sy >= img.height) { out.data[d] = bg[0]; out.data[d + 1] = bg[1]; out.data[d + 2] = bg[2]; out.data[d + 3] = bg[3]; continue; }
      img.data.copy(out.data, d, (sy * img.width + sx) * 4, (sy * img.width + sx) * 4 + 4);
    }
  }
  return out;
}

export function fill(img, [r, g, b, a = 255]) {
  for (let i = 0; i < img.data.length; i += 4) { img.data[i] = r; img.data[i + 1] = g; img.data[i + 2] = b; img.data[i + 3] = a; }
  return img;
}

export function paste(dst, src, x, y) {
  for (let j = 0; j < src.height; j++) {
    const dy = y + j;
    if (dy < 0 || dy >= dst.height) continue;
    for (let i = 0; i < src.width; i++) {
      const dx = x + i;
      if (dx < 0 || dx >= dst.width) continue;
      src.data.copy(dst.data, (dy * dst.width + dx) * 4, (j * src.width + i) * 4, (j * src.width + i) * 4 + 4);
    }
  }
}

/** Pictures in a row (or a column), `gap` pixels apart, on a neutral grey. */
export function sideBySide(imgs, { gap = 8, vertical = false, bg = [128, 128, 128, 255] } = {}) {
  const w = vertical ? Math.max(...imgs.map((i) => i.width)) : imgs.reduce((s, i) => s + i.width, 0) + gap * (imgs.length - 1);
  const h = vertical ? imgs.reduce((s, i) => s + i.height, 0) + gap * (imgs.length - 1) : Math.max(...imgs.map((i) => i.height));
  const out = fill(new Img(w, h), bg);
  let at = 0;
  for (const i of imgs) {
    paste(out, i, vertical ? 0 : at, vertical ? at : 0);
    at += (vertical ? i.height : i.width) + gap;
  }
  return out;
}

/**
 * Magnifies by an integer factor with nearest-neighbour sampling, so every device pixel is a
 * square; with `grid`, lines between pixels (light on dark pixels, dark on light ones).
 */
export function magnify(img, k, { grid = true } = {}) {
  if (k <= 1) return img;
  const out = new Img(img.width * k, img.height * k);
  for (let y = 0; y < img.height; y++) {
    for (let x = 0; x < img.width; x++) {
      const s = (y * img.width + x) * 4;
      for (let j = 0; j < k; j++) for (let i = 0; i < k; i++) img.data.copy(out.data, ((y * k + j) * out.width + x * k + i) * 4, s, s + 4);
    }
  }
  if (grid && k >= 4) {
    for (let y = 0; y < out.height; y++) {
      for (let x = 0; x < out.width; x++) {
        if (x % k && y % k) continue;
        const i = (y * out.width + x) * 4, d = out.data;
        const lum = 0.299 * d[i] + 0.587 * d[i + 1] + 0.114 * d[i + 2];
        const t = lum > 128 ? 0 : 255, kk = 0.18;
        d[i] = Math.round(d[i] + (t - d[i]) * kk); d[i + 1] = Math.round(d[i + 1] + (t - d[i + 1]) * kk); d[i + 2] = Math.round(d[i + 2] + (t - d[i + 2]) * kk);
      }
    }
  }
  return out;
}

// ------------------------------------------------------------------ drawing on a picture

export const COLORS = { bounds: [255, 0, 170], padding: [0, 170, 255], baseline: [255, 120, 0], cap: [0, 200, 120], center: [255, 40, 40], ink: [0, 220, 220], ruler: [60, 60, 60] };

/** A line from (x0, y0) to (x1, y1), axis-aligned, in picture pixels. */
export function hline(img, x0, x1, y, c, k = 1) { for (let x = Math.round(x0); x <= Math.round(x1); x++) img.blend(x, Math.round(y), c, k); }
export function vline(img, x, y0, y1, c, k = 1) { for (let y = Math.round(y0); y <= Math.round(y1); y++) img.blend(Math.round(x), y, c, k); }
/** The outline of a box from (x, y) to (x + w, y + h): its right and bottom lines lie on the
 *  pixels just past the box, so on a magnified picture every line sits on the box's edge. */
export function rect(img, x, y, w, h, c, k = 1) {
  const x1 = Math.min(x + w, img.width - 1), y1 = Math.min(y + h, img.height - 1);
  hline(img, x, x1, y, c, k); hline(img, x, x1, y1, c, k);
  vline(img, x, y, y1, c, k); vline(img, x1, y, y1, c, k);
}
export function cross(img, x, y, size, c) { hline(img, x - size, x + size, y, c); vline(img, x, y - size, y + size, c); }

// A 3×5 pixel font for labels and ruler numbers: digits, capitals and a little punctuation.
const GLYPHS = {
  "0": "111101101101111", "1": "010110010010111", "2": "111001111100111", "3": "111001111001111", "4": "101101111001001",
  "5": "111100111001111", "6": "111100111101111", "7": "111001010010010", "8": "111101111101111", "9": "111101111001111",
  A: "010101111101101", B: "110101110101110", C: "011100100100011", D: "110101101101110", E: "111100110100111",
  F: "111100110100100", G: "011100101101011", H: "101101111101101", I: "111010010010111", J: "001001001101010",
  K: "101101110101101", L: "100100100100111", M: "101111111101101", N: "110101101101101", O: "010101101101010",
  P: "110101110100100", Q: "010101101110011", R: "110101110101101", S: "011100010001110", T: "111010010010010",
  U: "101101101101111", V: "101101101101010", W: "101101111111101", X: "101101010101101", Y: "101101010010010",
  Z: "111001010100111", " ": "000000000000000", "-": "000000111000000", ".": "000000000000010", "/": "001001010100100",
  ":": "000010000010000", ",": "000000000010100", "(": "010100100100010", ")": "010001001001010", "#": "101111101111101",
  "+": "000010111010000", "=": "000111000111000", "_": "000000000000111", "?": "111001010000010", "%": "101001010100101",
};

/** Text in the small font, `k` pixels per font pixel; returns the width drawn. */
export function label(img, text, x, y, c = [20, 20, 20], k = 2, bg = null) {
  const s = String(text).toUpperCase();
  const w = s.length * 4 * k;
  if (bg) for (let j = -k; j < 6 * k; j++) for (let i = -k; i < w; i++) img.blend(x + i, y + j, bg, 0.85);
  for (let n = 0; n < s.length; n++) {
    const g = GLYPHS[s[n]] ?? GLYPHS["?"];
    for (let r = 0; r < 5; r++) for (let q = 0; q < 3; q++) {
      if (g[r * 3 + q] !== "1") continue;
      for (let j = 0; j < k; j++) for (let i = 0; i < k; i++) img.blend(x + (n * 4 + q) * k + i, y + r * k + j, c);
    }
  }
  return w;
}

/** Rulers along the top and the left: a tick every device pixel, longer every 4 and 8, numbered every `every`. */
export function rulers(img, k, { every = 8, origin = [0, 0] } = {}) {
  const band = 18;
  const out = fill(new Img(img.width + band, img.height + band), [245, 245, 245, 255]);
  paste(out, img, band, band);
  const px = Math.round(img.width / k), py = Math.round(img.height / k);
  for (let i = 0; i <= px; i++) {
    const len = i % every === 0 ? 10 : i % 4 === 0 ? 6 : 3;
    if (k >= 3 || i % 4 === 0) vline(out, band + i * k, band - len, band - 1, COLORS.ruler);
    if (i % every === 0) label(out, String(i + origin[0]), band + i * k + 2, 1, COLORS.ruler, 1);
  }
  for (let j = 0; j <= py; j++) {
    const len = j % every === 0 ? 10 : j % 4 === 0 ? 6 : 3;
    if (k >= 3 || j % 4 === 0) hline(out, band - len, band - 1, band + j * k, COLORS.ruler);
    if (j % every === 0) label(out, String(j + origin[1]), 1, band + j * k + 2, COLORS.ruler, 1);
  }
  return { img: out, offset: band };
}

// ------------------------------------------------------------------ measuring pixels

const dist = (d, i, b) => Math.abs(d[i] - b[0]) + Math.abs(d[i + 1] - b[1]) + Math.abs(d[i + 2] - b[2]);

/** The most common colour of the picture's pixels where `mask(x, y)` holds. */
export function modeColor(img, mask = () => true) {
  const counts = new Map();
  let best = null, bestN = 0;
  for (let y = 0; y < img.height; y++) for (let x = 0; x < img.width; x++) {
    if (!mask(x, y)) continue;
    const i = (y * img.width + x) * 4, k = (img.data[i] << 16) | (img.data[i + 1] << 8) | img.data[i + 2];
    const n = (counts.get(k) ?? 0) + 1;
    counts.set(k, n);
    if (n > bestN) { bestN = n; best = k; }
  }
  return best === null ? [0, 0, 0] : [(best >> 16) & 255, (best >> 8) & 255, best & 255];
}

/**
 * Ink: what is drawn that differs from the background (the most common colour of the region).
 * `mask(x, y)` limits the region (picture pixels). Returns the bounding box of pixels that
 * differ by more than `threshold` (sum of channel differences, 0 to 765), and the centre of
 * ink weighted by how much each pixel differs, so anti-aliased edges count in proportion.
 */
export function ink(img, { mask = () => true, threshold = 24, background } = {}) {
  const bg = background ?? modeColor(img, mask);
  let x0 = Infinity, y0 = Infinity, x1 = -Infinity, y1 = -Infinity, sw = 0, sx = 0, sy = 0, maxd = 0, n = 0;
  for (let y = 0; y < img.height; y++) for (let x = 0; x < img.width; x++) {
    if (!mask(x, y)) continue;
    const d = dist(img.data, (y * img.width + x) * 4, bg);
    if (d > maxd) maxd = d;
  }
  for (let y = 0; y < img.height; y++) for (let x = 0; x < img.width; x++) {
    if (!mask(x, y)) continue;
    const d = dist(img.data, (y * img.width + x) * 4, bg);
    if (d <= threshold) continue;
    n++;
    if (x < x0) x0 = x; if (y < y0) y0 = y; if (x > x1) x1 = x; if (y > y1) y1 = y;
    const w = maxd ? d / maxd : 0;
    sw += w; sx += w * (x + 0.5); sy += w * (y + 0.5);
  }
  if (!n) return { background: bg, pixels: 0, box: null, center: null };
  return { background: bg, pixels: n, box: [x0, y0, x1 - x0 + 1, y1 - y0 + 1], center: [sx / sw, sy / sw] };
}

/** Pixels that differ between two pictures of the same size, by more than `threshold`. */
export function diff(a, b, { threshold = 0 } = {}) {
  const w = Math.max(a.width, b.width), h = Math.max(a.height, b.height);
  const out = new Img(w, h);
  let n = 0, x0 = Infinity, y0 = Infinity, x1 = -1, y1 = -1, maxd = 0;
  for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) {
    const inA = x < a.width && y < a.height, inB = x < b.width && y < b.height;
    const pa = inA ? a.at(x, y) : [0, 0, 0, 0], pb = inB ? b.at(x, y) : [0, 0, 0, 0];
    const d = Math.abs(pa[0] - pb[0]) + Math.abs(pa[1] - pb[1]) + Math.abs(pa[2] - pb[2]) + Math.abs(pa[3] - pb[3]);
    const g = Math.round((0.299 * pb[0] + 0.587 * pb[1] + 0.114 * pb[2]) * 0.35 + 166);
    if (d > threshold || inA !== inB) {
      n++; maxd = Math.max(maxd, d);
      if (x < x0) x0 = x; if (y < y0) y0 = y; if (x > x1) x1 = x; if (y > y1) y1 = y;
      out.set(x, y, 230, 20, 60, 255);
    } else out.set(x, y, g, g, g, 255);
  }
  return { pixels: n, box: n ? [x0, y0, x1 - x0 + 1, y1 - y0 + 1] : null, maxDifference: maxd, sizes: [[a.width, a.height], [b.width, b.height]], img: out };
}

// ------------------------------------------------------------------ colour

const lin = (c) => { c /= 255; return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4; };
export const luminance = ([r, g, b]) => 0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b);
/** WCAG 2 contrast ratio of two opaque colours. */
export function contrast(a, b) {
  const la = luminance(a), lb = luminance(b);
  return (Math.max(la, lb) + 0.05) / (Math.min(la, lb) + 0.05);
}
export const toHex = ([r, g, b, a]) => "#" + [r, g, b].map((v) => v.toString(16).padStart(2, "0")).join("") + (a === undefined || a === 255 ? "" : a.toString(16).padStart(2, "0"));
export function parseHex(s) {
  const h = s.replace(/^#/, "");
  const v = h.length === 3 ? h.split("").map((c) => parseInt(c + c, 16)) : [0, 2, 4].map((i) => parseInt(h.slice(i, i + 2), 16));
  if (v.some(Number.isNaN)) throw new Error(`not a colour: ${s}`);
  return v;
}
