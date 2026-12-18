// Xcursor files (the format libXcursor and libwayland-cursor load) and PNG output, with Node's
// own modules only.
import { deflateSync, crc32 } from "node:zlib";

const IMAGE = 0xfffd0002;

/** Every image in an Xcursor file: { nominal, w, h, hot: [x, y], delay, rgba } (straight alpha). */
export function parseXcursor(buf) {
  if (buf.toString("latin1", 0, 4) !== "Xcur") throw new Error("not an Xcursor file");
  const ntoc = buf.readUInt32LE(12);
  const images = [];
  for (let i = 0; i < ntoc; i++) {
    const at = 16 + i * 12;
    if (buf.readUInt32LE(at) !== IMAGE) continue;
    const pos = buf.readUInt32LE(at + 8);
    const nominal = buf.readUInt32LE(pos + 8);
    const w = buf.readUInt32LE(pos + 16), h = buf.readUInt32LE(pos + 20);
    const hot = [buf.readUInt32LE(pos + 24), buf.readUInt32LE(pos + 28)];
    const delay = buf.readUInt32LE(pos + 32);
    const rgba = Buffer.alloc(w * h * 4);
    for (let p = 0; p < w * h; p++) {
      const argb = buf.readUInt32LE(pos + 36 + p * 4);
      const a = argb >>> 24;
      // Xcursor pixels are premultiplied ARGB.
      const un = (c) => (a ? Math.min(255, Math.round((c * 255) / a)) : 0);
      rgba[p * 4] = un((argb >>> 16) & 255);
      rgba[p * 4 + 1] = un((argb >>> 8) & 255);
      rgba[p * 4 + 2] = un(argb & 255);
      rgba[p * 4 + 3] = a;
    }
    images.push({ nominal, w, h, hot, delay, rgba });
  }
  return images;
}

/** The images libXcursor would pick for a size: the nominal size nearest to it, all its frames. */
export function bestSize(images, size) {
  const sizes = [...new Set(images.map((i) => i.nominal))];
  if (!sizes.length) return null;
  const best = sizes.reduce((a, b) => (Math.abs(b - size) < Math.abs(a - size) ? b : a));
  return { nominal: best, sizes: sizes.sort((a, b) => a - b), frames: images.filter((i) => i.nominal === best) };
}

/** Encodes straight-alpha RGBA as a PNG. */
export function encodePng(w, h, rgba) {
  const raw = Buffer.alloc((w * 4 + 1) * h);
  for (let y = 0; y < h; y++) rgba.copy(raw, y * (w * 4 + 1) + 1, y * w * 4, (y + 1) * w * 4);
  const chunk = (type, data) => {
    const len = Buffer.alloc(4); len.writeUInt32BE(data.length);
    const td = Buffer.concat([Buffer.from(type, "latin1"), data]);
    const crc = Buffer.alloc(4); crc.writeUInt32BE(crc32(td) >>> 0);
    return Buffer.concat([len, td, crc]);
  };
  const ihdr = Buffer.alloc(13);
  ihdr.writeUInt32BE(w, 0); ihdr.writeUInt32BE(h, 4); ihdr[8] = 8; ihdr[9] = 6;
  return Buffer.concat([
    Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]),
    chunk("IHDR", ihdr), chunk("IDAT", deflateSync(raw, { level: 9 })), chunk("IEND", Buffer.alloc(0)),
  ]);
}

/** Decodes a PNG of 8-bit RGBA or RGB (non-interlaced), as AppKit and most tools write them. */
export async function decodePng(buf) {
  const { inflateSync } = await import("node:zlib");
  let pos = 8, w = 0, h = 0, type = 0, depth = 0;
  const idat = [];
  while (pos < buf.length) {
    const len = buf.readUInt32BE(pos), t = buf.toString("latin1", pos + 4, pos + 8);
    const d = buf.subarray(pos + 8, pos + 8 + len);
    if (t === "IHDR") { w = d.readUInt32BE(0); h = d.readUInt32BE(4); depth = d[8]; type = d[9]; if (d[12]) throw new Error("interlaced PNG"); }
    if (t === "IDAT") idat.push(d);
    pos += 12 + len;
  }
  if (depth !== 8 || (type !== 6 && type !== 2)) throw new Error(`PNG type ${type} depth ${depth} not handled`);
  const bpp = type === 6 ? 4 : 3, stride = w * bpp;
  const raw = inflateSync(Buffer.concat(idat));
  const out = Buffer.alloc(w * h * 4), prev = Buffer.alloc(stride), cur = Buffer.alloc(stride);
  for (let y = 0; y < h; y++) {
    const f = raw[y * (stride + 1)];
    raw.copy(cur, 0, y * (stride + 1) + 1, (y + 1) * (stride + 1));
    for (let i = 0; i < stride; i++) {
      const a = i >= bpp ? cur[i - bpp] : 0, b = prev[i], c = i >= bpp ? prev[i - bpp] : 0;
      let p = 0;
      if (f === 1) p = a; else if (f === 2) p = b; else if (f === 3) p = (a + b) >> 1;
      else if (f === 4) { const pa = Math.abs(b - c), pb = Math.abs(a - c), pc = Math.abs(a + b - 2 * c); p = pa <= pb && pa <= pc ? a : pb <= pc ? b : c; }
      cur[i] = (cur[i] + p) & 255;
    }
    for (let x = 0; x < w; x++) {
      out[(y * w + x) * 4] = cur[x * bpp]; out[(y * w + x) * 4 + 1] = cur[x * bpp + 1]; out[(y * w + x) * 4 + 2] = cur[x * bpp + 2];
      out[(y * w + x) * 4 + 3] = bpp === 4 ? cur[x * bpp + 3] : 255;
    }
    cur.copy(prev);
  }
  return { w, h, rgba: out };
}
