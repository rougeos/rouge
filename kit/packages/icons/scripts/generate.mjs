// Generates the icon set (@rouge-kit/icons) from its sources: every icon of Lucide at the pinned
// version, our filled twins and our overrides layered on top (D68).
//
//   node scripts/generate.mjs <lucide-static package folder>      (lucide-static 1.92.0)
//
// Sources, in order of precedence for each name:
//   1. kit/design/icons/overrides/<name>.svg and <name>.filled.svg: our own drawings, or
//      <name>.solid.svg: a drawing that is only filled, with no outline;
//   2. the filled twins in kit/design/icons/lucide-filled/svg/<concept>.svg, matched to Lucide
//      names through their construction file (lucide-filled/twins.mjs);
//   3. Lucide's published SVG of that name.
// Every drawing element (path, circle, rect, line, polyline, polygon, ellipse) becomes path data;
// groups may translate. An element with an `opacity` is the icon's faint layer. Writes:
//   src/index.ts       one export per icon (camel case of its name), so a bundler keeps only
//                      the icons an app imports; each typed with whether it has a filled twin;
//   manifest.json      every name with where its outline and filled drawings come from, for
//                      other generators (the Rust interface's, later).
// The SVG files and the manifest are the source of truth; src/index.ts is derived.
import { readFileSync, writeFileSync, existsSync, readdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const PKG = join(here, "..");
const KIT = join(PKG, "..", "..");
const ICONS = join(KIT, "design", "icons");
export const LUCIDE_VERSION = "1.92.0";

// ------------------------------------------------------------------ SVG to path data

const num = (s) => parseFloat(s);
const attrs = (tag) => Object.fromEntries([...tag.matchAll(/([a-zA-Z][a-zA-Z0-9-:]*)="([^"]*)"/g)].map((m) => [m[1], m[2]]));
const f = (n) => String(Math.round(n * 1000) / 1000);

/** Moves path data by (dx, dy): absolute coordinates shift, relative ones stay. */
/**
 * Path data moved by (dx, dy) and written out in one plain form: every number separated by a
 * space, arc flags read one digit at a time ("a1 1 0 001 1", "7.54.54" are legal SVG that not
 * every parser reads). Absolute coordinates shift; relative ones stay.
 */
export function translatePath(d, dx = 0, dy = 0) {
  const ARGS = { M: 2, L: 2, T: 2, H: 1, V: 1, C: 6, S: 4, Q: 4, A: 7, Z: 0 };
  const NUM = /^[\s,]*(-?(?:\d+\.?\d*|\.\d+)(?:[eE][-+]?\d+)?)/;
  const FLAG = /^[\s,]*([01])/;
  let rest = d.trim(), out = [], cmd = null;
  while (rest.length) {
    const c = rest.match(/^[\s,]*([a-zA-Z])/);
    // A path's first moveto is absolute even when written "m" (SVG); writing it "M" keeps that
    // true once paths are joined into one.
    let first = false;
    if (c) { cmd = c[1]; if (!out.length && cmd === "m") { cmd = "M"; first = true; } rest = rest.slice(c[0].length); out.push(cmd); if (cmd.toUpperCase() === "Z") continue; }
    else if (!cmd) throw new Error(`path data starts with a number: ${d.slice(0, 30)}`);
    else if (/^[\s,]*$/.test(rest)) break;
    const up = cmd.toUpperCase(), abs = cmd === up, n = ARGS[up];
    if (n === undefined) throw new Error(`unknown path command ${cmd}`);
    const a = [];
    for (let k = 0; k < n; k++) {
      const m = rest.match(up === "A" && (k === 3 || k === 4) ? FLAG : NUM);
      if (!m) throw new Error(`bad path data near "${rest.slice(0, 20)}"`);
      a.push(num(m[1]));
      rest = rest.slice(m[0].length);
    }
    if (abs) {
      if (up === "H") a[0] += dx;
      else if (up === "V") a[0] += dy;
      else if (up === "A") { a[5] += dx; a[6] += dy; }
      else for (let k = 0; k < n; k += 2) { a[k] += dx; a[k + 1] += dy; }
    }
    out.push(a.map(f).join(" "));
    // Further coordinate groups repeat the command (an M's become L's).
    if (up === "M") cmd = abs && !first ? "L" : "l";
    rest = rest.replace(/^[\s,]+/, "");
    if (rest.length && !/^[a-zA-Z]/.test(rest)) out.push(cmd);
  }
  return out.join(" ").replace(/ ([a-zA-Z])/g, "$1").replace(/([a-zA-Z]) /g, "$1");
}

function elementPath(name, a) {
  switch (name) {
    case "path": return a.d;
    case "circle": case "ellipse": {
      const cx = num(a.cx ?? 0), cy = num(a.cy ?? 0), rx = num(a.r ?? a.rx), ry = num(a.r ?? a.ry);
      return `M${f(cx - rx)} ${f(cy)}a${f(rx)} ${f(ry)} 0 1 0 ${f(2 * rx)} 0a${f(rx)} ${f(ry)} 0 1 0 ${f(-2 * rx)} 0`;
    }
    case "rect": {
      const x = num(a.x ?? 0), y = num(a.y ?? 0), w = num(a.width), h = num(a.height);
      const r = Math.min(num(a.rx ?? a.ry ?? 0), w / 2, h / 2);
      if (!r) return `M${f(x)} ${f(y)}h${f(w)}v${f(h)}h${f(-w)}Z`;
      return `M${f(x + r)} ${f(y)}h${f(w - 2 * r)}a${f(r)} ${f(r)} 0 0 1 ${f(r)} ${f(r)}v${f(h - 2 * r)}a${f(r)} ${f(r)} 0 0 1 ${f(-r)} ${f(r)}h${f(-(w - 2 * r))}a${f(r)} ${f(r)} 0 0 1 ${f(-r)} ${f(-r)}v${f(-(h - 2 * r))}a${f(r)} ${f(r)} 0 0 1 ${f(r)} ${f(-r)}Z`;
    }
    case "line": return `M${a.x1} ${a.y1}L${a.x2} ${a.y2}`;
    case "polyline": case "polygon": {
      const p = a.points.trim().split(/[\s,]+/);
      let d = `M${p[0]} ${p[1]}`;
      for (let k = 2; k < p.length; k += 2) d += `L${p[k]} ${p[k + 1]}`;
      return name === "polygon" ? d + "Z" : d;
    }
    default: return null;
  }
}

/** One SVG file as path data: every drawing element, with group translations applied. With
 *  `isFaint`, the elements that have an `opacity` (the faint layer), else the others. */
export function svgToPath(svg, file, isFaint = false) {
  const vb = svg.match(/viewBox="([^"]*)"/)?.[1].split(/[\s,]+/).map(num) ?? [0, 0, 24, 24];
  if (vb[0] || vb[1] || vb[2] !== 24 || vb[3] !== 24) throw new Error(`${file}: the grid must be 0 0 24 24`);
  const parts = [];
  const shift = [[0, 0]];
  for (const m of svg.replace(/<!--[\s\S]*?-->/g, "").matchAll(/<(\/?)([a-zA-Z]+)([^>]*?)(\/?)>/g)) {
    const [, close, name, rest, self] = m;
    if (name === "svg" || name === "title" || name === "desc") continue;
    if (name === "g") {
      if (close) { shift.pop(); continue; }
      const a = attrs(rest);
      const t = a.transform?.match(/^translate\(\s*(-?[\d.]+)[\s,]*(-?[\d.]+)?\s*\)$/);
      if (a.transform && !t) throw new Error(`${file}: only translate() transforms are read`);
      const [px, py] = shift[shift.length - 1];
      shift.push([px + (t ? num(t[1]) : 0), py + (t && t[2] ? num(t[2]) : 0)]);
      if (self) shift.pop();
      continue;
    }
    if (close) continue;
    const a = attrs(rest);
    if (a.transform) throw new Error(`${file}: transforms on drawing elements are not read`);
    if ((a.opacity !== undefined) !== isFaint) continue;
    const d = elementPath(name, a);
    if (d == null) throw new Error(`${file}: <${name}> is not a drawing element we read`);
    const [dx, dy] = shift[shift.length - 1];
    parts.push(translatePath(d.trim(), dx, dy));
  }
  return parts.join(" ");
}

// ------------------------------------------------------------------ sources

/** Lucide name -> concept, from the twins' construction file. */
async function twinConcepts() {
  const { twins } = await import(pathToFileURL(join(ICONS, "lucide-filled", "twins.mjs")).href);
  return Object.fromEntries(Object.entries(twins).map(([concept, t]) => [t.lucide, concept]));
}

const RESERVED = new Set("break case catch class const continue debugger default delete do else enum export extends false finally for function if import in instanceof new null return super switch this throw true try typeof var void while with yield let static implements interface package private protected public await".split(" "));
/** `chevron-down` -> `chevronDown`; a name starting with a digit gets a leading `i`; a reserved word gets `Icon` after it (`deleteIcon`). */
export const exportName = (name) => {
  const c = name.replace(/-([a-z0-9])/g, (_, x) => x.toUpperCase());
  return /^[0-9]/.test(c) ? "i" + c : RESERVED.has(c) ? c + "Icon" : c;
};

async function main() {
  const lucidePkg = process.argv[2];
  const lucideDir = lucidePkg && join(lucidePkg, "icons");
  if (!lucideDir || !existsSync(join(lucideDir, "x.svg"))) {
    console.error(`usage: node scripts/generate.mjs <lucide-static ${LUCIDE_VERSION} package folder>`);
    process.exit(2);
  }
  const version = JSON.parse(readFileSync(join(lucidePkg, "package.json"), "utf8")).version;
  if (version !== LUCIDE_VERSION) {
    console.error(`icons: lucide-static ${version} given; the set is pinned to ${LUCIDE_VERSION} (change LUCIDE_VERSION on purpose, and check the twins)`);
    process.exit(1);
  }
  const concepts = await twinConcepts();
  const overrides = join(ICONS, "overrides");
  const problems0 = [];
  // Lucide's current names (icon-nodes.json); its other files are older names kept as aliases,
  // which we export too, pointing at the same icon, so names stay stable across Lucide renames.
  const canonical = new Set(Object.keys(JSON.parse(readFileSync(join(lucidePkg, "icon-nodes.json"), "utf8"))));
  const body = (f) => readFileSync(join(lucideDir, f), "utf8").replace(/\s*class="[^"]*"/, "");
  const byBody = new Map();
  for (const n of canonical) byBody.set(body(`${n}.svg`), n);
  const aliases = [];
  for (const f of readdirSync(lucideDir)) {
    const n = f.slice(0, -4);
    if (!f.endsWith(".svg") || canonical.has(n)) continue;
    const to = byBody.get(body(f));
    if (!to) problems0.push(`${n}: in Lucide's folder but neither a current name nor a copy of one`);
    else aliases.push([n, to]);
  }
  // The twins name the Lucide icon they were drawn on; an older name means the current one.
  for (const [alias, to] of aliases) if (concepts[alias] && !concepts[to]) concepts[to] = concepts[alias];
  const names = new Set(canonical);
  for (const f of readdirSync(overrides)) if (f.endsWith(".svg")) names.add(f.replace(/(\.filled|\.solid)?\.svg$/, ""));
  const out = [], problems = problems0, manifest = { lucide: LUCIDE_VERSION, grid: 24, icons: {}, aliases: {} };
  const seen = new Map();
  for (const name of [...names].sort()) {
    const own = join(overrides, `${name}.svg`);
    const ownFilled = join(overrides, `${name}.filled.svg`);
    const solid = join(overrides, `${name}.solid.svg`);
    const lucide = join(lucideDir, `${name}.svg`);
    if (existsSync(solid)) {
      if (existsSync(own) || existsSync(ownFilled)) problems.push(`${name}: a solid drawing has no outline and no twin (overrides/${name}.svg or .filled.svg is there too)`);
      const svg = readFileSync(solid, "utf8"), id = exportName(name);
      let fl, faint;
      try { [fl, faint] = [svgToPath(svg, solid), svgToPath(svg, solid, true)]; } catch (e) { problems.push(e.message); continue; }
      if (seen.has(id)) problems.push(`${name} and ${seen.get(id)} share the export name ${id}`);
      seen.set(id, name);
      manifest.icons[name] = { outline: null, filled: { from: "override", file: solid.slice(KIT.length + 1) } };
      out.push([name, id, "", fl, faint]);
      continue;
    }
    const oFile = existsSync(own) ? own : existsSync(lucide) ? lucide : null;
    if (!oFile) { problems.push(`${name}: a filled override with no outline (not in Lucide, no overrides/${name}.svg)`); continue; }
    const twin = concepts[name] && join(ICONS, "lucide-filled", "svg", `${concepts[name]}.svg`);
    if (concepts[name] && !existsSync(twin)) problems.push(`${name}: twins.mjs constructs "${concepts[name]}" but lucide-filled/svg/${concepts[name]}.svg is missing (run lucide-filled/build.mjs)`);
    const fFile = existsSync(ownFilled) ? ownFilled : twin && existsSync(twin) ? twin : null;
    let o, fl = null;
    try {
      o = svgToPath(readFileSync(oFile, "utf8"), oFile);
      if (fFile) fl = svgToPath(readFileSync(fFile, "utf8"), fFile);
    } catch (e) { problems.push(e.message); continue; }
    const id = exportName(name);
    if (seen.has(id)) problems.push(`${name} and ${seen.get(id)} share the export name ${id}`);
    seen.set(id, name);
    const rel = (f) => f.slice(KIT.length + 1);
    manifest.icons[name] = {
      outline: oFile === own ? { from: "override", file: rel(own) } : { from: "lucide" },
      filled: fFile ? (fFile === ownFilled ? { from: "override", file: rel(ownFilled) } : { from: "twin", file: rel(fFile) }) : null,
    };
    out.push([name, id, o, fl]);
  }
  const aliasOut = [];
  for (const [alias, to] of aliases.sort()) {
    const id = exportName(alias);
    if (seen.has(id)) continue; // an older spelling whose export name a current icon already has
    seen.set(id, alias);
    manifest.aliases[alias] = to;
    aliasOut.push([id, exportName(to)]);
  }
  if (problems.length) {
    console.error("icons: cannot generate:\n  " + problems.join("\n  "));
    process.exit(1);
  }
  const lic = readFileSync(join(lucidePkg, "LICENSE"), "utf8").trim();
  const filledCount = out.filter((x) => x[3] != null).length;
  let ts = `// Generated by scripts/generate.mjs from Lucide ${LUCIDE_VERSION}, our filled twins and our
// overrides (D68; see README.md). Do not edit: change the drawings and run the generator.
// ${out.length} icons, ${filledCount} with a filled twin.
//
// Lucide's licence, which covers its drawings and the ones we derived from them:
//
${lic.split("\n").map((l) => ("// " + l).trimEnd()).join("\n")}

/** An icon: path data on a 24 unit grid. \`o\` is the outline, stroked with round caps and
 *  joins; \`f\`, when present, is the filled twin, filled with non-zero winding. An icon that is
 *  only a filled drawing has an empty \`o\`, and is drawn filled whether asked to be or not.
 *  \`faint\`, when present, is filled under either, in the same color at a fraction of its
 *  strength: the parts that are not lit (a signal's missing bars). */
export interface Icon {
  readonly name: string;
  readonly o: string;
  readonly f?: string;
  readonly faint?: string;
}
/** An icon that has a filled drawing: only these may be drawn filled. */
export interface FilledIcon extends Icon {
  readonly f: string;
}

`;
  for (const [name, id, o, fl, faint] of out) {
    ts += `export const ${id}: ${fl != null ? "FilledIcon" : "Icon"} = { name: ${JSON.stringify(name)}, o: ${JSON.stringify(o)}${fl != null ? `, f: ${JSON.stringify(fl)}` : ""}${faint ? `, faint: ${JSON.stringify(faint)}` : ""} };\n`;
  }
  ts += `\n// Lucide's older names for the icons above.\n`;
  for (const [id, to] of aliasOut) ts += `export { ${to} as ${id} };\n`;
  ts += `\n// Drawn to a value, by hand-written code beside this file.\nexport { batteryLevel } from "./batteryLevel.ts";\nexport { volumeLevel } from "./volumeLevel.ts";\n`;
  writeFileSync(join(PKG, "src", "index.ts"), ts);
  writeFileSync(join(PKG, "manifest.json"), JSON.stringify(manifest, null, 1) + "\n");
  console.log(`icons: ${out.length} icons (${filledCount} filled, ${Object.values(manifest.icons).filter((m) => m.outline?.from === "override").length} outline overrides, ${Object.values(manifest.icons).filter((m) => !m.outline).length} solid) written`);
}

if (process.argv[1] === fileURLToPath(import.meta.url)) await main();
