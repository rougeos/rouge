// Measuring controls in snapshot pictures: plain functions over a picture and a box, so they can
// run on any renderer's output (the snapshot PNGs today, the canvas's agent interface later).
//
// A picture is { w, h, scale, px: Uint8Array RGBA }. Boxes are in points, in the picture's own
// coordinates (the snapshot's frame is the origin); functions convert to device pixels.
import { readFileSync, writeFileSync } from "node:fs";
import { inflateSync, deflateSync } from "node:zlib";

// ---------------------------------------------------------------- PNG

export function readPng(file, scale = 1) {
  const b = readFileSync(file);
  let w = 0, h = 0, depth = 0, type = 0;
  const idat = [];
  for (let o = 8; o < b.length;) {
    const len = b.readUInt32BE(o), t = b.toString("latin1", o + 4, o + 8), d = b.subarray(o + 8, o + 8 + len);
    if (t === "IHDR") { w = d.readUInt32BE(0); h = d.readUInt32BE(4); depth = d[8]; type = d[9]; if (d[12]) throw new Error("interlaced PNG"); }
    else if (t === "IDAT") idat.push(d);
    o += 12 + len;
  }
  if (depth !== 8 || (type !== 6 && type !== 2)) throw new Error(`PNG ${file}: only 8 bit RGB or RGBA`);
  const ch = type === 6 ? 4 : 3, stride = w * ch;
  const raw = inflateSync(Buffer.concat(idat));
  const px = new Uint8Array(w * h * 4);
  const prev = new Uint8Array(stride), cur = new Uint8Array(stride);
  for (let y = 0; y < h; y++) {
    const f = raw[y * (stride + 1)];
    const line = raw.subarray(y * (stride + 1) + 1, (y + 1) * (stride + 1));
    for (let x = 0; x < stride; x++) {
      const a = x >= ch ? cur[x - ch] : 0, up = prev[x], c = x >= ch ? prev[x - ch] : 0;
      let v = line[x];
      if (f === 1) v += a; else if (f === 2) v += up; else if (f === 3) v += (a + up) >> 1;
      else if (f === 4) { const p = a + up - c, pa = Math.abs(p - a), pb = Math.abs(p - up), pc = Math.abs(p - c); v += pa <= pb && pa <= pc ? a : pb <= pc ? up : c; }
      cur[x] = v & 255;
    }
    for (let x = 0; x < w; x++) {
      const o = (y * w + x) * 4;
      px[o] = cur[x * ch]; px[o + 1] = cur[x * ch + 1]; px[o + 2] = cur[x * ch + 2]; px[o + 3] = ch === 4 ? cur[x * ch + 3] : 255;
    }
    prev.set(cur);
  }
  return { w, h, scale, px };
}

const crcTable = Array.from({ length: 256 }, (_, n) => { let c = n; for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1; return c >>> 0; });
const crc = (b) => { let c = 0xffffffff; for (const x of b) c = crcTable[(c ^ x) & 255] ^ (c >>> 8); return (c ^ 0xffffffff) >>> 0; };
function chunk(type, data) {
  const len = Buffer.alloc(4); len.writeUInt32BE(data.length);
  const td = Buffer.concat([Buffer.from(type, "latin1"), data]);
  const c = Buffer.alloc(4); c.writeUInt32BE(crc(td));
  return Buffer.concat([len, td, c]);
}
export function writePng(file, { w, h, px }) {
  const raw = Buffer.alloc(h * (w * 4 + 1));
  for (let y = 0; y < h; y++) Buffer.from(px.buffer, px.byteOffset + y * w * 4, w * 4).copy(raw, y * (w * 4 + 1) + 1);
  const ihdr = Buffer.alloc(13); ihdr.writeUInt32BE(w, 0); ihdr.writeUInt32BE(h, 4); ihdr[8] = 8; ihdr[9] = 6;
  writeFileSync(file, Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk("IHDR", ihdr), chunk("IDAT", deflateSync(raw)), chunk("IEND", Buffer.alloc(0))]));
}

/** A box of the picture (points) magnified `k` times per device pixel, with a device-pixel grid every `grid` pixels (0: none). */
export function magnify(pic, box, k = 8, grid = 0) {
  const [x0, y0, x1, y1] = devBox(pic, box);
  const w = (x1 - x0) * k, h = (y1 - y0) * k, px = new Uint8Array(w * h * 4);
  for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) {
    const sx = x0 + Math.floor(x / k), sy = y0 + Math.floor(y / k), s = (sy * pic.w + sx) * 4, o = (y * w + x) * 4;
    const line = grid && (x % k === 0 || y % k === 0);
    px[o] = line ? (pic.px[s] * 3 + 255) / 4 : pic.px[s]; px[o + 1] = line ? pic.px[s + 1] * 0.75 : pic.px[s + 1]; px[o + 2] = line ? pic.px[s + 2] * 0.75 : pic.px[s + 2]; px[o + 3] = 255;
  }
  return { w, h, scale: pic.scale * k, px };
}

// ---------------------------------------------------------------- measuring

/** A box in points -> device pixels [x0, y0, x1, y1), clamped to the picture. */
export function devBox(pic, [x, y, w, h]) {
  const s = pic.scale;
  // A box of at least a point covers at least one device pixel, whatever the rounding (at scale 1
  // a 1 pt strip on a half point can otherwise round to none).
  const x0 = Math.max(0, Math.round(x * s)), y0 = Math.max(0, Math.round(y * s));
  const x1 = Math.min(pic.w, Math.max(Math.round((x + w) * s), w > 0 ? x0 + 1 : x0));
  const y1 = Math.min(pic.h, Math.max(Math.round((y + h) * s), h > 0 ? y0 + 1 : y0));
  return [x0, y0, x1, y1];
}

export const at = (pic, x, y) => { const o = (y * pic.w + x) * 4; return [pic.px[o], pic.px[o + 1], pic.px[o + 2], pic.px[o + 3]]; };
const dist = (a, b) => Math.max(Math.abs(a[0] - b[0]), Math.abs(a[1] - b[1]), Math.abs(a[2] - b[2]));

/** The most common colour in a box (the control's own fill, or the background). */
export function dominant(pic, box) {
  const [x0, y0, x1, y1] = devBox(pic, box), n = new Map();
  for (let y = y0; y < y1; y++) for (let x = x0; x < x1; x++) { const k = at(pic, x, y).slice(0, 3).join(","); n.set(k, (n.get(k) ?? 0) + 1); }
  if (!n.size) throw new Error(`dominant: the box ${JSON.stringify(box)} has no pixel in the ${pic.w}×${pic.h} picture`);
  return [...n.entries()].sort((a, b) => b[1] - a[1])[0][0].split(",").map(Number);
}

/**
 * The ink in a box: every pixel that differs from `bg` by more than `tol`, weighted by how much.
 * Returns the bounds (points, as fractions of device pixels) and the weighted centre, or null.
 */
export function ink(pic, box, bg = dominant(pic, box), tol = 24) {
  const [x0, y0, x1, y1] = devBox(pic, box);
  let minX = Infinity, minY = Infinity, maxX = -Infinity, maxY = -Infinity, sw = 0, sx = 0, sy = 0;
  for (let y = y0; y < y1; y++) for (let x = x0; x < x1; x++) {
    const d = dist(at(pic, x, y), bg);
    if (d <= tol) continue;
    minX = Math.min(minX, x); minY = Math.min(minY, y); maxX = Math.max(maxX, x + 1); maxY = Math.max(maxY, y + 1);
    sw += d; sx += d * (x + 0.5); sy += d * (y + 0.5);
  }
  if (!sw) return null;
  const s = pic.scale;
  return { bounds: [minX / s, minY / s, (maxX - minX) / s, (maxY - minY) / s], centre: [sx / sw / s, sy / sw / s] };
}

/** How far the ink's bounds sit from the box's centre, in points: [dx, dy] (positive: right, down). */
export function inkOffset(pic, box, bg, tol) {
  const i = ink(pic, box, bg, tol);
  if (!i) return null;
  const [bx, by, bw, bh] = i.bounds;
  return [round(bx + bw / 2 - (box[0] + box[2] / 2)), round(by + bh / 2 - (box[1] + box[3] / 2))];
}

/**
 * The vertical band the ink occupies, ignoring antialiasing tails: rows whose summed coverage
 * reaches `share` of the fullest row. Each row's coverage is the share of `fg` over `bg` in its
 * pixels. Returns [top, bottom] in points, to a device pixel; for a text label, cap top to baseline
 * (with no descender), and its centre is what optical centring compares with the control's.
 */
export function inkBand(pic, box, bg, fg, share = 0.12, floor = 0.05) {
  const [x0, y0, x1, y1] = devBox(pic, box), span = dist(fg, bg) || 1, rows = [];
  for (let y = y0; y < y1; y++) {
    let c = 0;
    // A pixel within `floor` of the background is not ink: a control on a material (a bar's frosted
    // fill over a gradient) is not one colour top to bottom, and its faint drift, summed along
    // every row, otherwise adds up to a band's share and carries a descender's rows over it.
    for (let x = x0; x < x1; x++) { const v = dist(at(pic, x, y), bg) / span; if (v > floor) c += Math.min(1, v); }
    rows.push(c);
  }
  const max = Math.max(...rows);
  if (!max) return null;
  const first = rows.findIndex((c) => c >= max * share);
  let last = rows.length - 1 - [...rows].reverse().findIndex((c) => c >= max * share);
  // A descender is not part of the band (cap top to baseline): below the baseline only a few
  // letters' tails are drawn, so the band ends in a run of thin rows. A run at least 1.5 pt tall
  // under half the band's median row is cut off (a round letter's overshoot is a pixel or less).
  const median = rows.slice(first, last + 1).sort((a, b) => a - b)[Math.floor((last - first + 1) / 2)];
  let base = last;
  while (base > first && rows[base] < median / 2) base--;
  if (last - base >= 1.5 * pic.scale) last = base;
  // Sub-pixel edges: a partly covered edge row counts for its share of the next row in.
  const edge = (i, j) => Math.min(1, rows[i] / Math.max(rows[j], 1e-9));
  // At scale 1, where a row is a whole point: in mixed-case text only a capital or two reach cap
  // height, so the cap's rows are thin and its partly covered top row can fall under the share
  // (the band then starts up to a point low). When the row above the band holds a fifth of the
  // first row's ink, that row is the partial edge. Not at scale 2, where a row is half a point and
  // the row above is as likely an ascender's tip (f, l, t rise above the caps).
  const above = first > 0 && pic.scale === 1 ? rows[first - 1] / Math.max(rows[first], 1e-9) : 0;
  const top = above >= 0.2 ? y0 + first - Math.min(1, above) : y0 + first + 1 - edge(first, Math.min(first + 1, rows.length - 1));
  const bottom = y0 + last + edge(last, Math.max(last - 1, 0));
  return [round(top / pic.scale), round(bottom / pic.scale)];
}

/** The vertical offset of the ink band's centre from the box's centre, in points (negative: high). */
export function bandOffset(pic, box, bg, fg, share) {
  const b = inkBand(pic, box, bg, fg, share);
  return b ? round((b[0] + b[1]) / 2 - (box[1] + box[3] / 2)) : null;
}

/** Where a control's painted edge is on each side of a box (points), scanning in from outside against `bg`. */
export function paintedBox(pic, box, bg, tol = 6, margin = 4) {
  const grown = [box[0] - margin, box[1] - margin, box[2] + 2 * margin, box[3] + 2 * margin];
  const i = ink(pic, grown, bg, tol);
  return i ? i.bounds.map(round) : null;
}

/**
 * A rounded shape's corner profile: for each device-pixel row from the top edge down to `r` points,
 * how far in from the side (points) the shape's edge is, from the coverage of the row's pixels.
 * Compared against a circular arc and a continuous curve of the same radius.
 */
export function cornerProfile(pic, box, bg, fill, r) {
  const [x0, y0] = devBox(pic, box), s = pic.scale, out = [];
  const cov = (p) => { const span = dist(fill, bg) || 1; return Math.min(1, dist(p, bg) / span); };
  for (let row = 0; row < Math.round(r * s); row++) {
    let c = 0;
    for (let x = x0; x < x0 + Math.round(r * s) + 2; x++) c += cov(at(pic, x, y0 + row));
    out.push(round((Math.round(r * s) + 2 - c) / s));
  }
  return out;
}

/** Inset from the side of a circular arc of radius r at height y (points from the top edge), sampled at a row's centre. */
export function arcInset(r, y) {
  const dy = r - y;
  return dy <= 0 ? 0 : r - Math.sqrt(Math.max(0, r * r - dy * dy));
}

export const round = (v) => Math.round(v * 100) / 100;

/** The pixel in a box that differs most from `bg`: the ink's full colour. */
export function extreme(pic, box, bg) {
  const [x0, y0, x1, y1] = devBox(pic, box);
  let best = bg, d = -1;
  for (let y = y0; y < y1; y++) for (let x = x0; x < x1; x++) { const p = at(pic, x, y), e = dist(p, bg); if (e > d) { d = e; best = p; } }
  return best.slice(0, 3);
}
