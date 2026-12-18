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
import { PSEUDO, RANK, STATE_PROPS, VARIANTS, splitVariants, variantError } from "./resolve/variants.mjs";
import { bezierForEase, springForEase, splitTop, substitute, timedEase } from "./resolve/values.mjs";
import { PROPS } from "./resolve/properties.mjs";

// What this module exported before it was split, from where it now lives.
export { NESTED, STATE_PROPS, splitVariants } from "./resolve/variants.mjs";
export { bezierForEase, bezierPeak, bounceForOvershoot, evalLinear, evalNum, parseColor, parseColorRaw, round3, springForEase, splitTop, substitute, timedEase } from "./resolve/values.mjs";
export { FAMILY_OF_PROP, len, parseShadows, PROPS } from "./resolve/properties.mjs";

const require = createRequire(import.meta.url);
const OWN_DIR = dirname(fileURLToPath(import.meta.url));
/** The design tokens: the one theme both resolvers read (the Rust one embeds the same file). */
export const THEME_FILE = join(OWN_DIR, "..", "..", "..", "design", "theme.css");

/** What an app gets when it names no CSS entry: Tailwind's theme and utilities, ours, and the design tokens. */
export const DEFAULT_CSS = '@import "tailwindcss/theme" theme(inline); @import "tailwindcss/utilities"; @import "@rouge-kit/style/utilities.css"; @import "@rouge-kit/style/theme.css";';

// ------------------------------------------------------------------ the resolver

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
  // `@media (prefers-color-scheme: dark)` block (the theme's disabled fade).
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
    else if (!css) out = { error: "Tailwind does not know this class" };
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
   * ring and shadow colours, border style) are combined per variant group, as in CSS.
   * Returns { style, issues: [{cls, level: "error", message}] }.
   */
  function resolveClasses(classes) {
    const issues = [];
    const err = (cls, message) => issues.push({ cls, level: "error", message });
    const groups = new Map(); // variant path -> [{cls, decls}]
    for (const raw of classes) {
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
      path.sort((a, b) => RANK[a] - RANK[b]);
      const key = path.join(".");
      if (!groups.has(key)) groups.set(key, []);
      groups.get(key).push({ cls, decls: d.decls });
      // An opacity token with a dark value: the same class under `dark:` with that value, first in
      // its group so a `dark:` class the author wrote still wins.
      const dv = !path.includes("dark") && utility.startsWith("opacity-") ? darkVars.get(`--${utility}`) : undefined;
      if (dv != null) {
        const dkey = ["dark", ...path].join(".");
        if (!groups.has(dkey)) groups.set(dkey, []);
        groups.get(dkey).unshift({ cls, decls: [["opacity", dv]] });
      }
    }
    const style = {};
    const baseVars = { __theme: themeVar };
    const basePlace = { pos: null, ins: {} };
    for (const [key, items] of [...groups].sort((a, b) => a[0].split(".").length - b[0].split(".").length || (a[0] === "" ? -1 : 0))) {
      const vars = { ...baseVars };
      const own = new Set();
      for (const it of items) for (const [p, v] of it.decls) if (p.startsWith("--tw-")) { vars[p] = v; own.add(p); }
      if (key === "") Object.assign(baseVars, vars);
      vars.__own = own;
      const part = {};
      let dur = null, ease = null, none = false, pos = null, ins = {}, bw = null, insetCls = null;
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
            if (k === "__dur") dur = v;
            else if (k === "__ease") ease = { v, cls: it.cls };
            else if (k === "__none") none = true;
            else if (k === "__pos") pos = v;
            else if (k === "__inset") { ins = { ...ins, ...v }; insetCls ??= it.cls; }
            else if (k === "__bw") bw = { ...(bw ?? {}), ...v };
            else if (k === "__corners") {
              const [keys, n] = v;
              const c = part.corners ?? (part.radius != null ? [part.radius, part.radius, part.radius, part.radius] : [0, 0, 0, 0]);
              const idx = { tl: 0, tr: 1, br: 2, bl: 3 };
              for (const kk of keys) c[idx[kk]] = n;
              if (c.every((x) => x === c[0])) { part.radius = c[0]; delete part.corners; } else { part.corners = c; delete part.radius; }
            } else part[k] = v;
          }
        }
      }
      if (bw) {
        const w = ["t", "r", "b", "l"].map((s) => bw[s] ?? 0);
        if (w.every((x) => x === w[0])) part.bw = w[0];
        else part.bws = w;
      }
      if (none) part.motion = { d: 0, b: 0 };
      else if (ease && timedEase(ease.v)) {
        // A curve that leaves 0..1 (an overshoot) plays exactly, on its duration (timedEase).
        part.motion = { d: dur ?? 0.15, e: timedEase(ease.v) };
      } else if (dur != null || ease != null) {
        // Tailwind's settling curves become springs of the same duration (springForEase above).
        const sp = ease ? springForEase(ease.v) : { bounce: 0 };
        // Name the class that chose the curve (ease-in), not the one that applies it (transition).
        const easeCls = items.find((i) => i.decls.some(([p]) => p === "--tw-ease"))?.cls ?? ease?.cls;
        // A curve no spring draws (ease-in, linear) is drawn exactly on an entrance or an exit,
        // which are tweens: on an element with enter-* or exit-*, it times those alone.
        const bez = sp.no && (part.enter || part.exit) ? bezierForEase(ease.v) : null;
        if (bez) part.presence = { d: dur ?? 0.15, e: bez };
        else if (sp.no) err(easeCls, `not supported: ${sp.no}${part.enter || part.exit ? "" : " (on an element with enter-* or exit-* classes it times the entrance and exit, which it draws exactly)"}`);
        else part.motion = { d: dur ?? 0.15, b: sp.bounce };
      }
      if (pos === "abs") {
        // Free edges are null: the element keeps its place in the flow on that axis.
        const e = (s) => (ins[s] == null || ins[s] === "auto" ? null : ins[s]);
        const [l, t, rr, b] = ["left", "top", "right", "bottom"].map(e);
        part.abs = rr == null && b == null ? [l, t] : [l, t, rr, b];
      } else if (pos === "flow") {
        part.abs = false;
        if (Object.keys(ins).length) err(insetCls, "insets on an element in the flow do nothing");
      } else if (Object.keys(ins).length && basePlace.pos === "abs" && key !== "") {
        // `md:left-4` on an element the base classes place: the base's edges, this one changed.
        const all = { ...basePlace.ins, ...ins };
        const e = (s) => (all[s] == null || all[s] === "auto" ? null : all[s]);
        const [l, t, rr, b] = ["left", "top", "right", "bottom"].map(e);
        part.abs = rr == null && b == null ? [l, t] : [l, t, rr, b];
      } else if (Object.keys(ins).length) err(insetCls, "insets without `absolute` do nothing");
      if (key === "") Object.assign(basePlace, { pos, ins });
      // Place the part at its path, checking what interaction states can carry.
      const path = key ? key.split(".") : [];
      const state = path.find((p) => STATE_PROPS[p]);
      if (state) {
        for (const k of Object.keys(part)) {
          if (!STATE_PROPS[state].has(k)) {
            err(items[0].cls, `"${k}" cannot change on ${state} (${state} states are painted without a rebuild; supported: ${[...STATE_PROPS[state]].join(", ")})`);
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
          else { err(items[0].cls, `"${k}" cannot be set on ${path[path.length - 1]}: (only ${from === "fill" ? "a background colour" : "a text colour"})`); delete part[k]; }
        }
        path.pop();
      }
      let target = style;
      for (const p of path) target = target[p] ??= {};
      Object.assign(target, part);
    }
    return { style, issues };
  }

  return { resolveClasses, designSystem: ds, utilityDecls, themeVar, files };
}
