// Loads Iconify JSON sets and resolves the concept map into SVG documents.
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { concepts, linear, sets } from './concepts.mjs';

const cache = new Map();
const localSets = ['lucide-ours', 'lucide-adj', 'tabler-ours'];
export function loadSet(pkgDir, prefix) {
  if (!cache.has(prefix)) {
    let json, info;
    if (localSets.includes(prefix)) {
      // Built by ../lucide-filled/build.mjs into ICONS_LOCAL (default: <pkgDir>/../local).
      const dir = process.env.ICONS_LOCAL || join(pkgDir, '..', 'local');
      json = JSON.parse(readFileSync(join(dir, prefix + '.json'), 'utf8'));
      info = { name: prefix, total: Object.keys(json.icons).length, license: { title: 'ISC / MIT' } };
    } else {
      const dir = join(pkgDir, 'node_modules', '@iconify-json', prefix);
      json = JSON.parse(readFileSync(join(dir, 'icons.json'), 'utf8'));
      info = JSON.parse(readFileSync(join(dir, 'info.json'), 'utf8'));
    }
    cache.set(prefix, { json, info });
  }
  return cache.get(prefix);
}

// Returns { body, width, height } for an icon (following aliases and their transforms), or null.
export function getIcon(pkgDir, prefix, name) {
  const { json } = loadSet(pkgDir, prefix);
  const tf = { hFlip: false, vFlip: false, rotate: 0 };
  let n = name;
  for (let i = 0; i < 8; i++) {
    const icon = json.icons[n];
    const W = json.width ?? 16, H = json.height ?? 16;
    if (icon) {
      let body = icon.body;
      const width = icon.width ?? W, height = icon.height ?? H;
      const hf = tf.hFlip !== !!icon.hFlip, vf = tf.vFlip !== !!icon.vFlip;
      const rot = (tf.rotate + (icon.rotate ?? 0)) % 4;
      if (hf || vf || rot) {
        const t = [];
        if (rot) t.push(`rotate(${rot * 90} ${width / 2} ${height / 2})`);
        if (hf) t.push(`translate(${width} 0) scale(-1 1)`);
        if (vf) t.push(`translate(0 ${height}) scale(1 -1)`);
        body = `<g transform="${t.join(' ')}">${body}</g>`;
      }
      return { body, width, height, left: icon.left ?? 0, top: icon.top ?? 0 };
    }
    const a = json.aliases?.[n];
    if (!a) return null;
    if (a.hFlip) tf.hFlip = !tf.hFlip;
    if (a.vFlip) tf.vFlip = !tf.vFlip;
    if (a.rotate) tf.rotate += a.rotate;
    n = a.parent;
  }
  return null;
}

export function svgDoc(icon, size, extraStyle = '') {
  const vb = `${icon.left} ${icon.top} ${icon.width} ${icon.height}`;
  return `<svg xmlns="http://www.w3.org/2000/svg" width="${size}" height="${size}" viewBox="${vb}" color="#000"${extraStyle}>${icon.body}</svg>`;
}

// Resolves one set: for each concept, the outline and filled Iconify names that exist.
// `variant` picks a weight suffix (Phosphor) or a size (Fluent).
export function resolveSet(pkgDir, key, { weight, size } = {}) {
  const s = sets[key];
  const prefix = weight && s.alt?.[weight] ? s.alt[weight] : s.prefix;
  const out = {};
  for (const c of concepts) {
    const m = s.map[c];
    if (m == null) { out[c] = null; continue; }
    let oName, fName;
    if (Array.isArray(m)) [oName, fName] = m;
    else {
      oName = s.o(m, size);
      fName = s.f ? s.f(m, size) : null;
      if (s.weights && weight) oName = m + s.weights[weight];
    }
    let o = getIcon(pkgDir, prefix, oName);
    // Sets whose outline suffix is absent for some icons (Material: no "-outline" when the
    // glyph has nothing to fill): fall back to the bare name.
    if (!o && !Array.isArray(m) && s.prefix === 'material-symbols') { oName = m; o = getIcon(pkgDir, prefix, m); }
    // Fluent: not every icon is drawn at every size; fall back to 20, then 24.
    let drawnAt = size;
    if (!o && s.sized) for (const z of [20, 24, 16]) { o = getIcon(pkgDir, prefix, s.o(m, z)); if (o) { oName = s.o(m, z); fName = s.f(m, z); drawnAt = z; break; } }
    // Pure strokes have nothing to fill: the outline stands for both. (Some sets' "filled" names
    // for these are different glyphs: a cross in a filled square, a triangle for a chevron.)
    let f = fName && !linear.has(c) ? getIcon(pkgDir, prefix, fName) : null;
    if (f && fName === oName) f = null;
    out[c] = o ? { oName, o, fName: f ? fName : null, f, linear: linear.has(c), drawnAt } : { missing: oName };
  }
  return { prefix, icons: out };
}
