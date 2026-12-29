// Build-time resolution of Tailwind classes into our style properties (crates/core/src/style.rs).
//
// Method: Tailwind v4's own engine (its design system, loaded from the app's CSS with the theme
// inlined) turns each class into CSS declarations, so the theme, the spacing and colour scales and
// arbitrary values (`w-[420px]`, `bg-[#f25966]`) all come from Tailwind. This file then maps the
// declarations onto our style properties with a table (PROPS, in resolve/properties.mjs).
// Variants are read from the class name and become nested parts of the style object (`hover`,
// `press`, `focus`, `focus_visible`, the component states `open` .. `invalid`, `disabled`, `dark`,
// `sm` .. `xxl`), resolved in Rust.
//
// The rule: a class we cannot draw exactly is an error that names the class, never a silent
// approximation. Every issue this file reports is an error; the build stops on it. Where our
// vocabulary gives a Tailwind class a meaning of its own, that meaning is documented in the
// package README ("What classes mean here"): transitions are springs, and so on.
import { __unstable__loadDesignSystem } from "tailwindcss";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, join, resolve as resolvePath } from "node:path";
import { fileURLToPath } from "node:url";
import { PSEUDO, RANK, STATE_PROPS, VARIANTS, hasPart, layersOf, pathOf, splitVariants, variantError } from "./resolve/variants.mjs";
import { bezierForEase, evalNum, springForEase, splitTop, substitute, timedEase } from "./resolve/values.mjs";
import { COMPOSED, LOST, NO_CURSOR, PARTED, PROPS } from "./resolve/properties.mjs";

// What this module exported before it was split, from where it now lives.
export { NESTED, STATE_PROPS, splitVariants } from "./resolve/variants.mjs";
export { bezierForEase, bezierPeak, bounceForOvershoot, evalLinear, evalNum, parseColor, parseColorRaw, round3, springForEase, splitTop, substitute, timedEase } from "./resolve/values.mjs";
export { FAMILY_OF_PROP, len, LOST, parseShadows, PARTED, PROPS } from "./resolve/properties.mjs";

const require = createRequire(import.meta.url);
const OWN_DIR = dirname(fileURLToPath(import.meta.url));
/** The design tokens: the one theme both resolvers read (the Rust one embeds the same file). */
export const THEME_FILE = join(OWN_DIR, "..", "..", "..", "design", "theme.css");

/** What an app gets when it names no CSS entry: Tailwind's theme and utilities, ours, and the design tokens. */
export const DEFAULT_CSS = '@import "tailwindcss/theme" theme(inline); @import "tailwindcss/utilities"; @import "@rouge-kit/style/utilities.css"; @import "@rouge-kit/style/theme.css";';

// ------------------------------------------------------------------ the resolver

const eq = (a, b) => JSON.stringify(a) === JSON.stringify(b);
/** What the parts that are worked out once a set's classes are read become. */
const WORKED_OUT = { __bw: ["bw", "bws"], __corners: ["radius", "corners"], __pos: ["abs"], __inset: ["abs"], __none: ["motion"], __dur: ["motion", "presence"], __ease: ["motion", "presence"] };
/** What the properties made of several classes are called in a message. */
const NAMES = { ring: "ring", shadow: "shadow", grad: "gradient", off: "offset" };

function parseRule(css) {
  // One rule per utility: `.cls { decl; decl; @supports (...) { ... } }`. Nested blocks are
  // progressive enhancements; the plain declarations before them are the fallback we use.
  const open = css.indexOf("{");
  if (open < 0) return null;
  const selector = css.slice(0, open).trim();
  let depth = 0, body = "";
  for (let i = open + 1; i < css.length; i++) {
    const c = css[i];
    if (c === "{") { depth++; continue; }
    if (c === "}") { if (depth === 0) break; depth--; body += ";"; continue; }
    if (depth === 0) body += c;
  }
  const decls = [];
  for (const line of splitTop(body.replace(/@(supports|media)[^;{]*;?/g, ""), ";")) {
    const i = line.indexOf(":");
    if (i < 0) continue;
    decls.push([line.slice(0, i).trim(), line.slice(i + 1).trim()]);
  }
  return { selector, decls };
}

/** Our own stylesheets, by the names an app's CSS imports them with. */
export function ownStylesheet(id) {
  if (id === "@rouge-kit/style/utilities.css") return join(OWN_DIR, "..", "utilities.css");
  if (id === "@rouge-kit/style/theme.css") return THEME_FILE;
  return null;
}

export async function createResolver({ cssFile, css } = {}) {
  const twDir = dirname(require.resolve("tailwindcss/package.json"));
  const input = css ?? (cssFile ? readFileSync(cssFile, "utf8") : DEFAULT_CSS);
  const base = cssFile ? dirname(resolvePath(cssFile)) : process.cwd();
  // Tokens that are not colours and still differ in dark: custom properties in a
  // `@media (prefers-color-scheme: dark)` block. The theme has none since T862; an app's own may.
  const darkVars = new Map();
  const readDark = (text) => {
    for (const m of text.matchAll(/@media\s*\(\s*prefers-color-scheme:\s*dark\s*\)\s*\{/g)) {
      let d = 1, j = m.index + m[0].length;
      for (; j < text.length && d > 0; j++) { if (text[j] === "{") d++; else if (text[j] === "}") d--; }
      const body = text.slice(m.index + m[0].length, j).replace(/\/\*[\s\S]*?\*\//g, "");
      for (const v of body.matchAll(/(--[\w-]+)\s*:\s*([^;}]+)/g)) darkVars.set(v[1], v[2].trim());
    }
  };
  readDark(input);
  // Every stylesheet read, for a host that compiles again when one of them is saved (plugins.mjs).
  const files = new Set(cssFile ? [resolvePath(cssFile)] : []);
  const ds = await __unstable__loadDesignSystem(input, {
    base,
    async loadStylesheet(id, from) {
      let file = ownStylesheet(id);
      if (!file && (id === "tailwindcss" || id.startsWith("tailwindcss/"))) file = join(twDir, (id === "tailwindcss" ? "index" : id.slice(12)) + ".css");
      file ??= resolvePath(from, id);
      const content = readFileSync(file, "utf8");
      files.add(resolvePath(file));
      readDark(content);
      return { path: file, base: dirname(file), content };
    },
  });
  const cache = new Map();
  const themeVar = (name) => ds.theme.get([name]) ?? null;

  /** Declarations of one bare utility (no variants), or an error. */
  function utilityDecls(utility) {
    if (cache.has(utility)) return cache.get(utility);
    const [css] = ds.candidatesToCss([utility]);
    let out;
    // `group` and `peer` are markers with no CSS of their own.
    if (utility === "group" || utility.startsWith("group/")) out = { decls: [["--ui-group", "1"]] };
    else if (utility === "peer" || utility.startsWith("peer/")) out = { unsupported: "peer markers are not mapped; a neighbour's press is adjacent-active:", decls: [] };
    else if (!css) out = { error: utility.startsWith("cursor-") ? `not supported: ${NO_CURSOR}` : "Tailwind does not know this class" };
    else {
      const rule = parseRule(css);
      const sel = rule?.selector ?? "";
      if (!rule) out = { error: "no rule" };
      else if (sel.startsWith("@")) out = { unsupported: `${sel.split(/\s/)[0]} rules are not mapped`, decls: [] };
      else if (/[>~+ ]/.test(sel.replace(/\\./g, "")) || sel.includes(":where") || sel.includes(":is(")) out = { unsupported: "it styles children or siblings (a CSS selector with no equivalent here)", decls: [] };
      else if (sel.includes("::")) out = { unsupported: "pseudo-elements (::before, ::placeholder ...)", decls: [] };
      else {
        const decls = rule.decls;
        // A font family's feature settings from the theme (Tailwind's `--font-mono--font-feature-settings`),
        // which Tailwind's own utility does not emit: our mono face is drawn without ligatures.
        const fam = utility.match(/^font-([a-z0-9-]+)$/)?.[1];
        if (fam && decls.some(([p]) => p === "font-family")) {
          const fs = themeVar(`--font-${fam}--font-feature-settings`);
          decls.push(["font-feature-settings", fs ?? "normal"]);
        }
        out = { decls };
      }
    }
    cache.set(utility, out);
    return out;
  }

  /**
   * Resolves a list of classes into one style object. Cross-class variables (gradient stops,
   * ring and shadow colours, border style) are combined as in CSS: a class under some variants is
   * drawn with the variables of every class that applies when it does (`ring-2 dark:ring-accent`).
   * Returns { style, issues: [{cls, level: "error", message}] }.
   */
  function resolveClasses(classes) {
    const issues = [];
    const err = (cls, message) => { if (!issues.some((i) => i.cls === cls && i.message === message)) issues.push({ cls, level: "error", message }); };
    const groups = new Map(); // set of variants (layersOf) -> [{cls, at, decls}], `at` its place in the list
    const groupOf = (path) => { const k = layersOf(path); if (!groups.has(k)) groups.set(k, []); return groups.get(k); };
    for (const [at, raw] of classes.entries()) {
      const cls = raw.replace(/^!|!$/g, "");
      if (!cls) continue;
      const { variants, utility } = splitVariants(cls);
      const path = [];
      let ok = true;
      for (const v of variants) {
        const p = VARIANTS[v];
        if (!p) { err(cls, `variant "${v}:" is not supported: ${variantError(v)}`); ok = false; break; }
        if (path.includes(p)) { err(cls, `variant "${v}:" is repeated`); ok = false; break; }
        path.push(p);
      }
      if (!ok) continue;
      if (variants.length && !ds.candidatesToCss([cls])[0]) { err(cls, "Tailwind does not know this class"); continue; }
      const d = utilityDecls(utility);
      if (d.error) { err(cls, d.error); continue; }
      if (d.unsupported) { err(cls, `not supported: ${d.unsupported}`); continue; }
      if (path.some((p) => RANK[p] === 4) && path[path.length - 1] !== "placeholder" && path[path.length - 1] !== "selection") { err(cls, "placeholder: and selection: must be the last variant"); continue; }
      if (path.filter((p) => RANK[p] >= 3).length > 1) { err(cls, `two states at once (${path.filter((p) => RANK[p] >= 3).join(", ")})`); continue; }
      const states = path.filter((p) => RANK[p] === 3);
      if (states.length > 1) { err(cls, `two interaction states at once (${states.join(", ")})`); continue; }
      groupOf(path).push({ cls, at, decls: d.decls });
      // An opacity token with a dark value: the same class under `dark:` with that value, first in
      // its group so a `dark:` class the author wrote still wins.
      const dv = !path.includes("dark") && utility.startsWith("opacity-") ? darkVars.get(`--${utility}`) : undefined;
      if (dv != null) groupOf(["dark", ...path]).unshift({ cls, at, decls: [["opacity", dv]] });
    }
    // The sets of variants to work out: those written and, where classes that make one property
    // together are under different ones, those in which they meet (`focus:ring-2 dark:ring-accent`
    // meet in dark, focused).
    const meets = new Map([...groups.keys()].map((k) => [k, []])); // set of variants -> the COMPOSED properties to work out in it
    for (const c of COMPOSED) {
      const sets = new Set();
      for (const [k, items] of groups) {
        if (!items.some((it) => it.decls.some(([p]) => p === c.prop || c.vars.test(p)))) continue;
        for (const m of [...sets]) sets.add(m | k);
        sets.add(k);
      }
      for (const m of sets) { if (!meets.has(m)) meets.set(m, []); meets.get(m).push(c); }
    }
    const style = {};
    const basePlace = { pos: null, ins: {} };
    const parts = []; // what each set gave, the lowest first: { layers, part, isSprung }
    for (const layers of [...meets.keys()].sort((a, b) => a - b)) {
      const items = groups.get(layers) ?? [];
      // The classes that apply when these variants do, the ones on top last, and their variables.
      const under = [...groups.keys()].filter((k) => (k & layers) === k).sort((a, b) => a - b).flatMap((k) => groups.get(k));
      const vars = { __theme: themeVar };
      for (const it of under) for (const [p, v] of it.decls) if (p.startsWith("--tw-")) vars[p] = v;
      const own = new Set(items.flatMap((it) => it.decls.map(([p]) => p)).filter((p) => p.startsWith("--tw-")));
      vars.__own = own;
      const below = parts.filter((x) => (x.layers & layers) === x.layers);
      const part = {};
      const from = {}; // style property -> the class to name when it cannot stand here
      let dur = null, ease = null, none = false, pos = null, ins = {}, bw = null, insetCls = null;
      // A variant that changes some sides or corners keeps the base's others.
      const atRest = layers ? parts.find((x) => !x.layers)?.part : undefined;
      for (const it of items) {
        for (const [prop, rawV] of it.decls) {
          if (prop.startsWith("--tw-")) continue;
          // `border` writes the border style through a variable whose default is solid: only an
          // explicit border-solid, border-dashed ... sets it.
          if (/^border(-[a-z]+)?-style$/.test(prop) && rawV.includes("var(--tw-border-style)") && !own.has("--tw-border-style")) continue;
          const val = substitute(rawV, vars);
          const map = PROPS[prop];
          if (!map) { err(it.cls, `CSS property "${prop}" has no equivalent in our style properties`); continue; }
          const res = map(val, vars);
          if (res.no) { err(it.cls, `not supported: ${res.no}`); continue; }
          for (const [k, v] of Object.entries(res.ok)) {
            for (const name of WORKED_OUT[k] ?? [k]) from[name] = it.cls;
            if (k === "__dur") dur = v;
            else if (k === "__ease") ease = { v, cls: it.cls };
            else if (k === "__none") { none = true; delete part.motion; }
            else if (k === "motion") { part.motion = v; none = false; }
            else if (k === "__pos") pos = v;
            else if (k === "__inset") { ins = { ...ins, ...v }; insetCls ??= it.cls; }
            else if (k === "__bw") bw = { ...(bw ?? {}), ...v };
            else if (k === "__corners") {
              const [keys, n] = v;
              const was = part.corners ?? part.radius != null ? part : atRest;
              const c = [...(was?.corners ?? Array(4).fill(was?.radius ?? 0))];
              const idx = { tl: 0, tr: 1, br: 2, bl: 3 };
              for (const kk of keys) c[idx[kk]] = n;
              if (c.every((x) => x === c[0])) { part.radius = c[0]; delete part.corners; } else { part.corners = c; delete part.radius; }
            } else part[k] = v;
          }
        }
      }
      if (bw) {
        const w = ["t", "r", "b", "l"].map((s, i) => bw[s] ?? atRest?.bws?.[i] ?? atRest?.bw ?? 0);
        if (w.every((x) => x === w[0])) part.bw = w[0];
        else part.bws = w;
      }
      // A spring wins over a transition beside it, or at rest under a variant's.
      const isSprung = part.motion != null || (!none && (below.findLast((x) => x.part.motion)?.isSprung ?? false));
      if (none) part.motion = { d: 0, b: 0 };
      else if (dur != null || ease != null) {
        // One of the two under a variant keeps the other as it is without.
        dur ??= evalNum(substitute(vars["--tw-duration"] ?? "", vars))?.n ?? 0.15;
        if (!ease && vars["--tw-ease"]) ease = { v: substitute(vars["--tw-ease"], vars).trim(), cls: items.find((i) => i.decls.some(([p]) => p === "--tw-duration"))?.cls };
        const timed = ease ? timedEase(ease.v) : null;
        // Tailwind's settling curves become springs of the same duration (springForEase above).
        const sp = ease ? springForEase(ease.v) : { bounce: 0 };
        // Name the class that chose the curve (ease-in), not the one that applies it (transition).
        const easeCls = items.find((i) => i.decls.some(([p]) => p === "--tw-ease"))?.cls ?? ease?.cls;
        // A curve no spring draws (ease-in, linear) is drawn exactly on an entrance or an exit,
        // which are tweens: on an element with enter-* or exit-*, it times those alone.
        const bez = !timed && sp.no && (part.enter || part.exit) ? bezierForEase(ease.v) : null;
        if (bez) part.presence = { d: dur, e: bez };
        else if (isSprung) {
          for (const it of items) if (it.decls.some(([p]) => p === "--tw-duration" || p === "--tw-ease")) err(it.cls, "does nothing beside a spring, which has a time and a curve of its own (use another spring-* or motion-* class, or none)");
        }
        // A curve that leaves 0..1 (an overshoot) plays exactly, on its duration (timedEase).
        else if (timed) part.motion = { d: dur, e: timed };
        else if (sp.no) err(easeCls, `not supported: ${sp.no}${part.enter || part.exit ? "" : " (on an element with enter-* or exit-* classes it times the entrance and exit, which it draws exactly)"}`);
        else part.motion = { d: dur, b: sp.bounce };
      }
      if (pos === "abs") {
        // Free edges are null: the element keeps its place in the flow on that axis.
        const e = (s) => (ins[s] == null || ins[s] === "auto" ? null : ins[s]);
        const [l, t, rr, b] = ["left", "top", "right", "bottom"].map(e);
        part.abs = rr == null && b == null ? [l, t] : [l, t, rr, b];
      } else if (pos === "flow") {
        part.abs = false;
        if (Object.keys(ins).length) err(insetCls, "insets on an element in the flow do nothing");
      } else if (Object.keys(ins).length && basePlace.pos === "abs" && layers) {
        // `md:left-4` on an element the base classes place: the base's edges, this one changed.
        const all = { ...basePlace.ins, ...ins };
        const e = (s) => (all[s] == null || all[s] === "auto" ? null : all[s]);
        const [l, t, rr, b] = ["left", "top", "right", "bottom"].map(e);
        part.abs = rr == null && b == null ? [l, t] : [l, t, rr, b];
      } else if (Object.keys(ins).length) err(insetCls, "insets without `absolute` do nothing");
      if (!layers) Object.assign(basePlace, { pos, ins });
      const path = pathOf(layers);
      // A property several classes make together, where this set changes a part of it only: worked
      // out from all of them, and said here unless what lies below says the same.
      for (const c of meets.get(layers)) {
        const made = under.filter((it) => it.decls.some(([p]) => p === c.prop || c.vars.test(p)));
        const decl = made.flatMap((it) => it.decls).findLast(([p]) => p === c.prop);
        if (!decl) continue; // a color with nothing to color
        const all = { ...vars, __own: new Set(Object.keys(vars)) };
        const res = PROPS[c.prop](substitute(decl[1], all), all);
        const { cls } = made.reduce((a, b) => (b.at > a.at ? b : a)); // the last one written: in a variant's string, one of its own
        if (res.no) { err(cls, `not supported: ${res.no}`); continue; }
        for (const k of c.keys) {
          if (k in part || !(k in res.ok) || eq(res.ok[k], below.findLast((x) => k in x.part)?.part[k])) continue;
          if (!hasPart(path)) { err(cls, `${path.join(" and ")} at once would draw a ${NAMES[k]} made of classes under each, which is not a part of a style (write all of the ${NAMES[k]}'s classes under each)`); continue; }
          part[k] = res.ok[k];
          from[k] = cls;
        }
      }
      parts.push({ layers, part, isSprung });
      // Place the part at its path, checking what interaction states can carry.
      const state = path.find((p) => STATE_PROPS[p]);
      if (state) {
        for (const k of Object.keys(part)) {
          if (!STATE_PROPS[state].has(k)) {
            err(from[k] ?? items.at(-1).cls, `"${k}" cannot change on ${state} (${state} states are painted without a rebuild; supported: ${[...STATE_PROPS[state]].join(", ")})`);
            delete part[k];
          }
        }
      }
      // A text field's pseudo-elements: their one property moves onto the field (placeholder
      // colour, selection colour), in the state or appearance part it was written under.
      const pseudo = path.length && PSEUDO[path[path.length - 1]];
      if (pseudo) {
        const [from, to] = pseudo;
        for (const k of Object.keys(part)) {
          if (k === from) { part[to] = part[from]; delete part[from]; }
          else { err(from[k] ?? items.at(-1).cls, `"${k}" cannot be set on ${path[path.length - 1]}: (only ${from === "fill" ? "a background colour" : "a text colour"})`); delete part[k]; }
        }
        path.pop();
      }
      if (!Object.keys(part).length) continue;
      let target = style;
      for (const p of path) target = target[p] ??= {};
      Object.assign(target, part);
    }
    lostParts(groups, parts, err);
    return { style, issues };
  }

  /** Two variants of one list that can both be on, each with a part of one value: their two parts,
   *  laid over each other, are not what their classes make together. */
  function lostParts(groups, parts, err) {
    const sets = [...groups.keys()].filter((k) => k).sort((a, b) => a - b);
    sets.forEach((k2, i) => {
      for (const k1 of sets.slice(0, i)) {
        const on = (k) => (k & (k1 | k2)) === k;
        const items = [...groups.keys()].filter(on).sort((a, b) => a - b).flatMap((k) => groups.get(k));
        const flat = items.map((it) => splitVariants(it.cls).utility);
        const together = resolveClasses(flat);
        if (together.issues.length) continue;
        const drawn = Object.assign({}, ...parts.filter((x) => on(x.layers)).map((x) => x.part));
        const prop = Object.keys(PARTED).find((p) => !eq(drawn[p], together.style[p]));
        if (!prop) continue;
        const named = (k) => groups.get(k).find((it) => !eq(resolveClasses(flat.toSpliced(items.indexOf(it), 1)).style[prop], together.style[prop]))?.cls ?? groups.get(k)[0].cls;
        err(named(k2), LOST(named(k1), named(k2), prop));
      }
    });
  }

  return { resolveClasses, designSystem: ds, utilityDecls, themeVar, files };
}
