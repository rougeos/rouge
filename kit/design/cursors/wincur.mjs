// Reads Windows cursor files (.cur, and the animated .ani) into RGBA images with hot spots, for the
// cursor review page's optional Windows reference row. The files are data only: nothing in them
// is run, and every offset is checked against the buffer before it is read.
import { decodePng } from "./xcursor.mjs";

const need = (cond, what) => { if (!cond) throw new Error(`bad cursor file: ${what}`); };

// A .cur (or .ico) file: an ICONDIR and its entries; each image is a PNG or a DIB.
export async function parseCur(buf) {
  need(buf.length >= 6 && buf.readUInt16LE(0) === 0 && [1, 2].includes(buf.readUInt16LE(2)), "header");
  const count = buf.readUInt16LE(4);
  need(6 + count * 16 <= buf.length, "directory");
  const images = [];
  for (let i = 0; i < count; i++) {
    const e = 6 + i * 16;
    const hot = [buf.readUInt16LE(e + 4), buf.readUInt16LE(e + 6)];
    const size = buf.readUInt32LE(e + 8), off = buf.readUInt32LE(e + 12);
    need(off + size <= buf.length, "image bounds");
    const data = buf.subarray(off, off + size);
    const img = data.subarray(0, 8).equals(Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]))
      ? await decodePng(data) : dib(data);
    images.push({ ...img, hot });
  }
  return images;
}

// A device-independent bitmap as stored in icons: the height counts the colour image and the
// 1-bit AND mask below it; rows run bottom up.
function dib(d) {
  need(d.length >= 40, "DIB header");
  const hs = d.readUInt32LE(0), w = d.readInt32LE(4), h2 = d.readInt32LE(8), bpp = d.readUInt16LE(14);
  need(d.readUInt32LE(16) === 0, "compressed DIB");
  const h = Math.abs(h2) / 2;
  need(w > 0 && w <= 512 && h > 0 && h <= 512, "DIB size");
  let p = hs;
  let palette = [];
  if (bpp <= 8) {
    const n = d.readUInt32LE(32) || 1 << bpp;
    need(p + n * 4 <= d.length, "palette");
    for (let i = 0; i < n; i++) palette.push([d[p + i * 4 + 2], d[p + i * 4 + 1], d[p + i * 4]]);
    p += n * 4;
  }
  const stride = Math.ceil((w * bpp) / 32) * 4, mstride = Math.ceil(w / 32) * 4;
  need(p + stride * h <= d.length, "pixels");
  const hasMask = p + stride * h + mstride * h <= d.length;
  const rgba = Buffer.alloc(w * h * 4);
  let anyAlpha = false;
  for (let y = 0; y < h; y++) {
    const row = p + (h - 1 - y) * stride;
    for (let x = 0; x < w; x++) {
      let r, g, b, a = 255;
      if (bpp === 32) { b = d[row + x * 4]; g = d[row + x * 4 + 1]; r = d[row + x * 4 + 2]; a = d[row + x * 4 + 3]; if (a) anyAlpha = true; }
      else if (bpp === 24) { b = d[row + x * 3]; g = d[row + x * 3 + 1]; r = d[row + x * 3 + 2]; }
      else {
        const bit = x * bpp, v = (d[row + (bit >> 3)] >> (8 - bpp - (bit & 7))) & ((1 << bpp) - 1);
        [r, g, b] = palette[v] ?? [0, 0, 0];
      }
      rgba.set([r, g, b, a], (y * w + x) * 4);
    }
  }
  // Without an alpha channel, the AND mask says which pixels are transparent.
  if (bpp !== 32 || !anyAlpha) {
    if (hasMask) {
      const m0 = p + stride * h;
      for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) {
        const bit = (d[m0 + (h - 1 - y) * mstride + (x >> 3)] >> (7 - (x & 7))) & 1;
        rgba[(y * w + x) * 4 + 3] = bit ? 0 : 255;
      }
    }
  }
  return { w, h, rgba };
}

// An .ani file: RIFF 'ACON' with 'anih' (frame and step counts, the default rate in 1/60 s),
// an optional 'rate' and 'seq ', and a LIST 'fram' of 'icon' chunks, each a .cur file.
export async function parseAni(buf) {
  need(buf.toString("latin1", 0, 4) === "RIFF" && buf.toString("latin1", 8, 12) === "ACON", "RIFF ACON");
  let frames = [], rate = null, seq = null, head = null;
  const walk = async (start, end) => {
    let p = start;
    while (p + 8 <= end) {
      const id = buf.toString("latin1", p, p + 4), size = buf.readUInt32LE(p + 4), body = p + 8;
      need(body + size <= buf.length, "chunk bounds");
      if (id === "anih") head = { frames: buf.readUInt32LE(body + 4), steps: buf.readUInt32LE(body + 8), jif: buf.readUInt32LE(body + 28), flags: buf.readUInt32LE(body + 32) };
      else if (id === "rate") rate = Array.from({ length: size / 4 }, (_, i) => buf.readUInt32LE(body + i * 4));
      else if (id === "seq ") seq = Array.from({ length: size / 4 }, (_, i) => buf.readUInt32LE(body + i * 4));
      else if (id === "LIST") await walk(body + 4, body + size);
      else if (id === "icon") frames.push(await parseCur(buf.subarray(body, body + size)));
      p = body + size + (size & 1);
    }
  };
  await walk(12, buf.length);
  need(head && frames.length, "frames");
  const steps = seq ?? frames.map((_, i) => i);
  return steps.map((f, i) => ({ images: frames[f], delay: Math.round(((rate?.[i] ?? head.jif) * 1000) / 60) }));
}
