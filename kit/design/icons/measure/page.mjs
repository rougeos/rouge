// Builds the comparison page: one self-contained HTML file (inline SVG, CSS, script and font).
//
//   node page.mjs <pkgDir> <measure.json> <template.html> <out.html>
//
// Reads the icons from the Iconify packages in <pkgDir>, the numbers written by measure.mjs, and
// fills the template's two placeholders: /*DATA*/ (a JSON object) and /*FONTS*/ (@font-face rules
// with Inter, from @fontsource/inter, as data URLs).
import { readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { concepts, linear, sets } from './concepts.mjs';
import { loadSet, resolveSet } from './load.mjs';
import { facts, opinion, versus } from './facts.mjs';
import { twins, adjusted, GAP, KNOCK } from '../lucide-filled/twins.mjs';
import { tablerTwins } from '../lucide-filled/tabler.mjs';

const [pkgDir, measurePath, templatePath, outPath] = process.argv.slice(2);
const M = JSON.parse(readFileSync(measurePath, 'utf8'));

// Shared pool of SVG drawings: "viewBox|body", referenced by index.
const pool = [], index = new Map();
const add = (ic) => {
  if (!ic) return -1;
  const k = `${ic.left} ${ic.top} ${ic.width} ${ic.height}|${ic.body}`;
  if (!index.has(k)) { index.set(k, pool.length); pool.push(k); }
  return index.get(k);
};
const table = (r) => Object.fromEntries(concepts.map((c) => {
  const x = r.icons[c];
  return [c, !x || x.missing ? null : [add(x.o), add(x.f)]];
}));

// Variants each set offers: weights (Phosphor, Material) and drawn sizes (Fluent).
const variants = {
  ph: { light: { weight: 'light' }, bold: { weight: 'bold' } },
  'material-symbols': { light: { weight: 'light' } },
  fluent: { 16: { size: 16 }, 24: { size: 24 } },
};
// Sets drawn with strokes, whose stroke width the page can change (in the set's own units).
const strokes = {
  lucide: { light: 1.5, regular: 2, bold: 2.5 },
  tabler: { light: 1.5, regular: 2, bold: 2.5 },
  iconoir: { light: 1, regular: 1.5, bold: 2 },
  heroicons: { light: 1, regular: 1.5, bold: 2 },
  hugeicons: { light: 1, regular: 1.5, bold: 2 },
  solar: { light: 1, regular: 1.5, bold: 2 },
};

// How many drawings each style has, counted from the Iconify set.
const ourStyle = [(n) => !/-filled$/.test(n), (n) => /-filled$/.test(n)];
const styleCount = {
  'lucide-ours': ourStyle, 'lucide-adj': ourStyle, 'tabler-ours': ourStyle,
  lucide: [() => true, null],
  ph: [(n) => !/-(fill|thin|light|bold|duotone)$/.test(n), (n) => /-fill$/.test(n)],
  tabler: [(n) => !/-filled$/.test(n), (n) => /-filled$/.test(n)],
  'material-symbols': [(n) => /-outline$/.test(n), (n, all) => all.has(n + '-outline')],
  fluent: [(n) => /-20-regular$/.test(n), (n) => /-20-filled$/.test(n)],
  heroicons: [(n) => !/-solid$/.test(n), (n) => /^(?!.*-(20|16)-solid$).*-solid$/.test(n)],
  ri: [(n) => /-line$/.test(n), (n) => /-fill$/.test(n)],
  ion: [(n) => /-outline$/.test(n), (n, all) => all.has(n + '-outline')],
  bi: [(n) => !/-fill$/.test(n), (n) => /-fill$/.test(n)],
  iconoir: [(n) => !/-solid$/.test(n), (n) => /-solid$/.test(n)],
  solar: [(n) => /-linear$/.test(n), (n) => /-bold$/.test(n)],
  carbon: [(n) => !/-filled$/.test(n), (n) => /-filled$/.test(n)],
  hugeicons: [() => true, null],
  mingcute: [(n) => /-line$/.test(n), (n) => /-fill$/.test(n)],
};

const ALIGN = ['folder', 'file', 'image', 'search', 'settings', 'close', 'check', 'plus', 'chevron-right', 'trash',
  'edit', 'copy', 'star', 'heart', 'bell', 'user', 'lock', 'home', 'chat', 'play'];

const out = {
  concepts, linear: [...linear], align: ALIGN, opinion, versus, sets: [],
  // Our twins: the judgement calls, the corrections of the adjusted variant, and the gaps used.
  ours: {
    gap: GAP, knock: KNOCK, shapes: Object.keys(twins),
    notes: Object.fromEntries(Object.entries(twins).filter(([, t]) => t.note).map(([c, t]) => [c, t.note])),
    tabler: Object.fromEntries(Object.entries(tablerTwins).map(([c, t]) => [c, t.note || ''])),
    adjusted: Object.entries(adjusted).map(([c, a]) => [c, a.why]),
  },
};
for (const key of Object.keys(sets)) {
  const s = sets[key];
  const v = { regular: table(resolveSet(pkgDir, key, { size: s.sized ? 20 : undefined })) };
  for (const [name, opt] of Object.entries(variants[key] ?? {})) v[name] = table(resolveSet(pkgDir, key, opt));
  const { json, info } = loadSet(pkgDir, s.prefix);
  const names = Object.keys(json.icons), all = new Set(names);
  const [isO, isF] = styleCount[key];
  const ms = M.sets[key].perSize;
  const slim = (S) => {
    const { rows, summary } = ms[S];
    const keep = {};
    for (const c of concepts) {
      const r = rows[c];
      if (!r) continue;
      const m = (x) => x && { dx: x.dx, dy: x.dy, gx: x.gx, gy: x.gy, extent: x.extent, coverage: x.coverage, bbox: x.bbox, px: ALIGN.includes(c) ? x.px : undefined };
      keep[c] = { o: m(r.o), f: m(r.f), on: r.oName, fn: r.fName };
    }
    return { rows: keep, summary };
  };
  out.sets.push({
    key, label: s.label, variants: v, stroke: strokes[key] ?? null,
    weights: key === 'ph' ? ['light', 'regular', 'bold'] : key === 'material-symbols' ? ['light', 'regular'] : strokes[key] ? ['light', 'regular', 'bold'] : null,
    // Our sets copy every Lucide or Tabler name (aliases included): count the upstream set instead,
    // plus our twins.
    counts: s.local
      ? (() => { const up = loadSet(pkgDir, key === 'tabler-ours' ? 'tabler' : 'lucide'); const un = Object.keys(up.json.icons); const [uo, uf] = styleCount[key === 'tabler-ours' ? 'tabler' : 'lucide']; return { total: up.info.total, outline: un.filter((n) => uo(n)).length, filled: (uf ? un.filter((n) => uf(n)).length : 0) + Object.keys(key === 'tabler-ours' ? tablerTwins : twins).length }; })()
      : { total: info.total, outline: names.filter((n) => isO(n, all)).length, filled: isF ? names.filter((n) => isF(n, all)).length : 0 },
    m: { 16: slim(16), 20: slim(20) },
    facts: facts[key],
  });
}

const font = (w) => {
  const b = readFileSync(join(pkgDir, 'node_modules/@fontsource/inter/files', `inter-latin-${w}-normal.woff2`)).toString('base64');
  return `@font-face{font-family:"Inter";font-style:normal;font-weight:${w};font-display:block;src:url(data:font/woff2;base64,${b}) format("woff2")}`;
};
out.pool = pool;
const html = readFileSync(templatePath, 'utf8')
  .replace('/*FONTS*/', [400, 500, 600].map(font).join('\n'))
  .replace('/*DATA*/', () => JSON.stringify(out).replace(/</g, '\\u003c'));
writeFileSync(outPath, html);
console.log(`wrote ${outPath}: ${(html.length / 1024).toFixed(0)} KB, ${pool.length} drawings`);
