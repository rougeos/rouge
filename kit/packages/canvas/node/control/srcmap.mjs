// From a JSX source position recorded in dev mode to the line in the file.
//
// The JSX transform records positions in the code it is given, which the style compiler has
// already rewritten (tokens for class strings, imports added), so they drift from the file's own
// lines. The style compiler's own source map, from the file to its output, takes them back: the
// file is compiled again here (the same compiler, the same classes) and its map read.
import { readFileSync } from "node:fs";
import { transformSource } from "@rouge-kit/style/transform";

const B64 = new Map([..."ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/"].map((c, i) => [c, i]));

/** Decodes a source map's `mappings` into lines of [genCol, src, srcLine, srcCol] segments. */
export function decodeMappings(mappings) {
  const lines = [];
  let src = 0, sl = 0, sc = 0;
  for (const line of mappings.split(";")) {
    const segs = [];
    let gc = 0;
    for (const seg of line.split(",")) {
      if (!seg) continue;
      const v = [];
      let shift = 0, val = 0;
      for (const ch of seg) {
        const d = B64.get(ch);
        val += (d & 31) << shift;
        if (d & 32) shift += 5;
        else { v.push(val & 1 ? -(val >>> 1) : val >>> 1); val = 0; shift = 0; }
      }
      gc += v[0];
      if (v.length >= 4) { src += v[1]; sl += v[2]; sc += v[3]; segs.push([gc, src, sl, sc]); }
    }
    lines.push(segs);
  }
  return lines;
}

/** The source position (line and column from 1) a generated one (line from 1, column from 0) maps to. */
export function originalPosition(lines, line, col) {
  const segs = lines[line - 1];
  if (!segs?.length) return null;
  let best = null;
  for (const s of segs) if (s[0] <= col) best = s; else break;
  if (!best) return null;
  return { line: best[2] + 1, column: best[3] + 1 + (col - best[0]) };
}

const cache = new Map(); // file -> {mtime, lines|null}

/**
 * The file's own line and column for a position (line, column from 1) recorded by dev mode's JSX
 * transform in `file`. `resolver` is the style compiler's (`createResolver`).
 */
export function fileLine(file, line, col, resolver, mtime) {
  let c = cache.get(file);
  if (!c || c.mtime !== mtime) {
    let lines = null;
    try {
      const out = transformSource(readFileSync(file, "utf8"), file, resolver, {});
      if (out?.map) lines = decodeMappings(typeof out.map.mappings === "string" ? out.map.mappings : JSON.parse(out.map.toString()).mappings);
    } catch {}
    cache.set(file, (c = { mtime, lines }));
  }
  if (!c.lines) return { line, column: col };
  return originalPosition(c.lines, line, col - 1) ?? { line, column: col };
}
