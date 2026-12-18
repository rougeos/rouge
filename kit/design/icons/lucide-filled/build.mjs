// Builds the filled twins from their constructions (twins.mjs, tabler.mjs) with Skia's path
// operations (CanvasKit), and writes plain filled SVG paths.
//
//   node build.mjs <pkgDir> <outDir>
//
// <pkgDir>: npm folder with canvaskit-wasm and the Iconify Lucide and Tabler sets (see README.md).
// Writes:
//   svg/<concept>.svg, svg-adjusted/<concept>.svg, tabler-svg/<concept>.svg   next to this script
//   ../overrides/<name>.filled.svg                                            the twins of our own outlines
//   <outDir>/lucide-ours.json, lucide-adj.json, tabler-ours.json             Iconify-form sets for
//                                                                             the comparison page
import { createRequire } from 'node:module';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { GAP, KNOCK, twins, adjusted, own } from './twins.mjs';
import { tablerTwins } from './tabler.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const [pkgDir, outDir] = process.argv.slice(2);
if (!pkgDir || !outDir) { console.error('usage: node build.mjs <pkgDir> <outDir>'); process.exit(2); }
const req = createRequire(join(pkgDir, 'package.json'));
// The full build carries Skia's path operations (union, difference, simplify).
const CK = await req('canvaskit-wasm/full')({ locateFile: (f) => join(dirname(req.resolve('canvaskit-wasm/full')), f) });
const W = 2; // Lucide's and Tabler's stroke width on the 24 grid

const P = (d) => { const p = CK.Path.MakeFromSVGString(d); if (!p) throw new Error('bad path: ' + d); return p; };
const stroked = (d, w = W) => P(d).makeStroked({ width: w, cap: CK.StrokeCap.Round, join: CK.StrokeJoin.Round });
const filled = (d) => P(d); // the area inside d (non-zero winding; open paths close implicitly)
// After every operation the result is simplified and rewritten with non-zero winding, so holes
// survive the next operation and plain SVG (fill-rule nonzero) draws them.
const clean = (p) => { const s = p._makeSimplified(); return s.makeAsWinding() ?? s; };
const union = (a, b) => (a ? clean(CK.Path.MakeFromOp(a, b, CK.PathOp.Union)) : clean(b));
const minus = (a, b) => clean(CK.Path.MakeFromOp(a, b, CK.PathOp.Difference));

// The footprint a step adds, optionally grown by g on every side.
function footprint(step, g = 0) {
  switch (step.op) {
    case 'fill': return union(filled(step.d), stroked(step.d, W + 2 * g));
    case 'stroke': return stroked(step.d, (step.w ?? W) + 2 * g);
    case 'solid': return g ? union(filled(step.d), stroked(step.d, 2 * g)) : filled(step.d);
    default: throw new Error('no footprint for ' + step.op);
  }
}
export function construct(steps, gap = GAP) {
  let p = null;
  for (const s of steps) {
    if (s.op === 'cut') p = minus(p, stroked(s.d, s.w ?? gap));
    else if (s.op === 'hole') p = minus(p, filled(s.d));
    else if (s.op === 'knock') { p = minus(p, footprint(s.step, s.g ?? KNOCK)); p = union(p, footprint(s.step)); }
    else p = union(p, footprint(s));
  }
  return p;
}
const round = (d) => d.replace(/-?\d*\.\d+(e-?\d+)?/g, (n) => String(Math.round(+n * 1000) / 1000));
// Plain SVG has no even-odd flag here: a path Skia could not rewrite with non-zero winding would
// draw its holes filled, so it stops the build.
const pathData = (p) => {
  if (p.getFillType() !== CK.FillType.Winding) throw new Error('a twin could not be rewritten with non-zero winding; reorder its steps');
  return round(p.toSVGString());
};
// Moves a path: rewrite its commands (verb, then points; a conic's last number is its weight).
const NPTS = { 0: 1, 1: 1, 2: 2, 3: 2, 4: 3, 5: 0 };
const shift = (d, [x, y]) => {
  const c = Array.from(P(d).toCmds()), out = [];
  for (let i = 0; i < c.length;) {
    const v = c[i++], n = NPTS[v]; out.push(v);
    for (let k = 0; k < n; k++) { out.push(c[i++] + x, c[i++] + y); }
    if (v === 3) out.push(c[i++]);
  }
  return CK.Path.MakeFromCmds(out);
};

const svgFile = (d) => `<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24"><path fill="currentColor" d="${d}"/></svg>\n`;
const lucideStroke = (inner) => `<g fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" stroke-width="2">${inner}</g>`;

// Iconify sets to start from.
const iconify = (prefix) => JSON.parse(readFileSync(join(pkgDir, 'node_modules/@iconify-json', prefix, 'icons.json'), 'utf8'));
const bodyOf = (set, name) => { let n = name; for (let i = 0; i < 5 && !set.icons[n]; i++) n = set.aliases?.[n]?.parent; return set.icons[n]?.body; };
const lucide = iconify('lucide'), tabler = iconify('tabler');

for (const dir of ['svg', 'svg-adjusted', 'tabler-svg']) mkdirSync(join(here, dir), { recursive: true });
mkdirSync(outDir, { recursive: true });

// Lucide + our fills, and Lucide adjusted. Names follow Lucide's; twins are "<name>-filled".
const ours = { prefix: 'lucide-ours', width: 24, height: 24, icons: {} };
const adj = { prefix: 'lucide-adj', width: 24, height: 24, icons: {} };
for (const [name, ic] of Object.entries(lucide.icons)) { ours.icons[name] = { body: ic.body }; adj.icons[name] = { body: ic.body }; }
for (const [name, a] of Object.entries(lucide.aliases ?? {})) if (!a.hFlip && !a.vFlip && !a.rotate && lucide.icons[a.parent]) {
  ours.icons[name] = { body: lucide.icons[a.parent].body }; adj.icons[name] = { body: lucide.icons[a.parent].body };
}
const lucideName = { plus: 'plus', close: 'x', chat: 'message-circle' };
for (const [concept, t] of Object.entries(twins)) {
  const d = pathData(construct(t.steps));
  ours.icons[`${t.lucide}-filled`] = { body: `<path fill="currentColor" d="${d}"/>` };
  writeFileSync(join(here, 'svg', `${concept}.svg`), svgFile(d));
  let da = d;
  if (adjusted[concept]?.shift) da = pathData(shift(d, adjusted[concept].shift));
  adj.icons[`${t.lucide}-filled`] = { body: `<path fill="currentColor" d="${da}"/>` };
}
for (const [concept, a] of Object.entries(adjusted)) {
  const name = lucideName[concept];
  let body;
  if (a.d) body = lucideStroke(`<path d="${a.d}"/>`);
  else body = `<g transform="translate(${a.shift.join(' ')})">${bodyOf(lucide, name)}</g>`;
  adj.icons[name] = { body };
  writeFileSync(join(here, 'svg-adjusted', `${concept}.svg`), `<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24">${body}</svg>\n`);
  if (a.shift) writeFileSync(join(here, 'svg-adjusted', `${concept}-filled.svg`), svgFile(pathData(shift(pathData(construct(twins[concept].steps)), a.shift))));
}

// Twins of our own outlines, written next to them as overrides/<name>.filled.svg.
for (const [name, t] of Object.entries(own)) writeFileSync(join(here, '..', 'overrides', `${name}.filled.svg`), svgFile(pathData(construct(t.steps))));

// Tabler, completed with our twins where it has none.
const tab = { prefix: 'tabler-ours', width: 24, height: 24, icons: {} };
for (const [name, ic] of Object.entries(tabler.icons)) tab.icons[name] = { body: ic.body };
for (const [name, a] of Object.entries(tabler.aliases ?? {})) if (!a.hFlip && !a.vFlip && !a.rotate && tabler.icons[a.parent]) tab.icons[name] = { body: tabler.icons[a.parent].body };
for (const [concept, t] of Object.entries(tablerTwins)) {
  const d = pathData(construct(t.steps));
  tab.icons[`${t.tabler}-filled`] = { body: `<path fill="currentColor" d="${d}"/>` };
  writeFileSync(join(here, 'tabler-svg', `${concept}.svg`), svgFile(d));
}

for (const s of [ours, adj, tab]) writeFileSync(join(outDir, `${s.prefix}.json`), JSON.stringify(s));
console.log(`twins: ${Object.keys(twins).length} Lucide, ${Object.keys(tablerTwins).length} Tabler; adjusted: ${Object.keys(adjusted).join(', ')}`);
