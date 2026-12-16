// Cap height and x-height of the fonts the canvas draws with, read from the font files' own
// tables (OS/2 and head), for text measurements: the text engine gives the baseline, the font
// gives where capitals and lowercase letters reach above it.
import { readFileSync } from "node:fs";

const cache = new Map();

/** `{ family, unitsPerEm, capHeight, xHeight, ascender, descender }` of a TrueType or OpenType file. */
export function fontMetrics(file) {
  if (cache.has(file)) return cache.get(file);
  let out = null;
  try {
    const b = readFileSync(file);
    const n = b.readUInt16BE(4), tables = {};
    for (let i = 0; i < n; i++) {
      const o = 12 + i * 16;
      tables[b.toString("latin1", o, o + 4)] = b.readUInt32BE(o + 8);
    }
    const upm = b.readUInt16BE(tables.head + 18);
    const os2 = tables["OS/2"];
    const version = b.readUInt16BE(os2);
    out = {
      unitsPerEm: upm,
      ascender: b.readInt16BE(os2 + 68),
      descender: b.readInt16BE(os2 + 70),
      xHeight: version >= 2 ? b.readInt16BE(os2 + 86) : null,
      capHeight: version >= 2 ? b.readInt16BE(os2 + 88) : null,
    };
  } catch {}
  cache.set(file, out);
  return out;
}

/** The interface or code font's metrics, from the files the launcher passed (KIT_FONT_*). */
export function metricsFor({ mono = false } = {}) {
  const list = (mono ? process.env.KIT_FONT_CODE : process.env.KIT_FONT_INTERFACE) ?? "";
  const file = list.split(":").filter(Boolean)[0];
  return file ? { file, ...fontMetrics(file) } : null;
}
