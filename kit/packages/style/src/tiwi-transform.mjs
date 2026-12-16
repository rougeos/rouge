// The build step for styled components: the class strings of Tiwi templates become compiled
// style objects.
//
//   const Card = tiwi.view`p-2 bg-surface ${{ isUrgent: "shadow-red-200", size: { sm: "p-1" } }}`;
//   ->
//   __tiwiReg({"\0a1b2:0": {pt: 8, ...}, "\0a1b2:1": {shadow: [...]}, "\0a1b2:2": {pt: 4, ...}});
//   const Card = tiwi.view`\0a1b2:0${{ isUrgent: "\0a1b2:1", size: { sm: "\0a1b2:2" } }}`;
//
// The tagged template stays a tagged template, so Tiwi's own component code runs unchanged: only
// each class string becomes a token, and the merge (src/index.ts) looks tokens up. No class is
// parsed at run time. Each class string is overwritten in place, so source maps stay exact.
//
// Context rule. Tailwind combines some classes through CSS variables: `shadow-red-200` only sets
// the colour of a shadow that `shadow-md` defines; `ring-accent` the colour of `ring-2`; `from-*`
// and `to-*` the stops of `bg-linear-*`. A variant string compiled alone would lose them. So every
// string of a component (each base segment, each variant value) is resolved together with the
// component's base classes and those of the component it extends, in this module or another:
// style(base ++ part), restricted to what the part sets itself plus what differs from style(base).
//
// Extension across modules: `tiwi(Base)` where Base is imported is followed to Base's module (a
// relative import or a workspace package), which is parsed for its definitions. The files read
// are returned as `deps`, so the plugins rebuild an extending module when its base changes.
import { readFileSync, statSync, existsSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, resolve as resolvePath } from "node:path";
import { createHash } from "node:crypto";
import { parseSync } from "oxc-parser";
import { NESTED } from "./resolve.mjs";

/** The module our styled components are imported from. */
export const TIWI_MODULE = "@rouge-kit/style";

function lineCol(code, offset) {
  let line = 1, col = 1;
  for (let i = 0; i < offset && i < code.length; i++) {
    if (code.charCodeAt(i) === 10) { line++; col = 1; } else col++;
  }
  return { line, column: col };
}

function walk(node, fn) {
  if (!node || typeof node.type !== "string") return;
  if (fn(node) === false) return;
  for (const k in node) {
    if (k === "parent") continue;
    const v = node[k];
    if (Array.isArray(v)) for (const c of v) { if (c && typeof c.type === "string") walk(c, fn); }
    else if (v && typeof v.type === "string") walk(v, fn);
  }
}

const eq = (a, b) => JSON.stringify(a) === JSON.stringify(b);

/** Properties of `both` that the part sets itself or that differ from the context alone. */
export function pickInContext(both, own, ctx) {
  const out = {};
  for (const k of new Set([...Object.keys(own), ...Object.keys(both)])) {
    if (!(k in both)) continue;
    if (NESTED.has(k) && both[k] && typeof both[k] === "object") {
      const sub = pickInContext(both[k], own[k] ?? {}, ctx[k] ?? {});
      if (Object.keys(sub).length) out[k] = sub;
    } else if (k in own || !eq(both[k], ctx[k])) out[k] = both[k];
  }
  return out;
}

/** Class tokens of a string with their offsets in it. */
function tokens(text) {
  const out = [];
  const re = /\S+/g;
  let m;
  while ((m = re.exec(text))) out.push({ cls: m[0], at: m.index });
  return out;
}

function langOf(id) {
  return id.endsWith(".tsx") ? "tsx" : id.endsWith(".ts") || id.endsWith(".mts") ? "ts" : id.endsWith(".jsx") ? "jsx" : "js";
}

/** Local names bound to our `tiwi` in a module. */
export function tiwiTags(program) {
  const tags = new Set();
  for (const st of program.body) {
    if (st.type !== "ImportDeclaration" || st.source.value !== TIWI_MODULE) continue;
    for (const sp of st.specifiers) {
      const imported = sp.imported?.name ?? sp.imported?.value;
      if (sp.type === "ImportDefaultSpecifier" || imported === "tiwi" || imported === "default") tags.add(sp.local.name);
    }
  }
  return tags;
}

/** `tiwi.view` -> { base: null }, `tiwi(Base)` -> { base: "Base" }, anything else -> null. */
function styledTag(tag, tags) {
  if (tag.type === "MemberExpression" && !tag.computed && tag.object.type === "Identifier" && tags.has(tag.object.name)) return { base: null };
  if (tag.type === "CallExpression" && tag.callee.type === "Identifier" && tags.has(tag.callee.name)) {
    const a = tag.arguments[0];
    return { base: a?.type === "Identifier" ? a.name : null, baseNode: a };
  }
  return null;
}

/** Base classes of a styled template (its text outside the variant objects). */
function baseClassesOf(n) {
  return n.quasi.quasis.flatMap((q) => tokens(q.value.cooked ?? "").map((t) => t.cls));
}

/** Every class a styled template names, base and variants: for the "no effect" check. */
function allClassesOf(n) {
  const out = baseClassesOf(n);
  const strs = (v) => (v?.type === "Literal" && typeof v.value === "string" ? v.value : v?.type === "TemplateLiteral" && !v.expressions.length ? v.quasis[0].value.cooked ?? "" : null);
  for (const e of n.quasi.expressions) {
    if (e.type !== "ObjectExpression") continue;
    for (const p of e.properties) {
      if (p.type !== "Property") continue;
      const s = strs(p.value);
      if (s != null) out.push(...tokens(s).map((t) => t.cls));
      else if (p.value.type === "ObjectExpression") for (const g of p.value.properties) { const t = strs(g.value); if (t != null) out.push(...tokens(t).map((x) => x.cls)); }
    }
  }
  return out;
}

/**
 * Reads modules for their styled definitions, to follow `tiwi(Base)` across modules. Cached by
 * file and modification time.
 */
export function createModuleIndex() {
  const cache = new Map(); // file -> { mtime, defs: Map<name, {ctx, from?}>, reexports: [...] }
  const EXT = ["", ".tsx", ".ts", ".jsx", ".js", "/index.tsx", "/index.ts"];

  function resolveImport(from, spec) {
    if (spec.startsWith(".")) {
      for (const e of EXT) {
        const f = resolvePath(dirname(from), spec + e);
        if (existsSync(f) && statSync(f).isFile()) return f;
      }
      return null;
    }
    try { return createRequire(from).resolve(spec); } catch { return null; }
  }

  function load(file) {
    let mtime;
    try { mtime = statSync(file).mtimeMs; } catch { return null; }
    const hit = cache.get(file);
    if (hit && hit.mtime === mtime) return hit;
    const code = readFileSync(file, "utf8");
    const mod = { mtime, defs: new Map(), imports: new Map(), exports: new Map(), star: [] };
    cache.set(file, mod);
    if (!code.includes(TIWI_MODULE) && !code.includes("export")) return mod;
    let program;
    try { program = parseSync(file, code, { lang: langOf(file), sourceType: "module" }).program; } catch { return mod; }
    const tags = tiwiTags(program);
    for (const st of program.body) {
      if (st.type === "ImportDeclaration") {
        for (const sp of st.specifiers) {
          const imported = sp.type === "ImportDefaultSpecifier" ? "default" : sp.imported?.name ?? sp.imported?.value;
          if (imported) mod.imports.set(sp.local.name, { spec: st.source.value, name: imported });
        }
      } else if (st.type === "ExportNamedDeclaration") {
        if (st.source) for (const sp of st.specifiers) mod.exports.set(sp.exported.name ?? sp.exported.value, { spec: st.source.value, name: sp.local.name ?? sp.local.value });
        else for (const sp of st.specifiers ?? []) mod.exports.set(sp.exported.name ?? sp.exported.value, { local: sp.local.name ?? sp.local.value });
      } else if (st.type === "ExportAllDeclaration" && !st.exported) mod.star.push(st.source.value);
      else if (st.type === "ExportDefaultDeclaration" && st.declaration.type === "Identifier") mod.exports.set("default", { local: st.declaration.name });
    }
    walk(program, (node) => {
      if (node.type === "VariableDeclarator" && node.id.type === "Identifier" && node.init?.type === "TaggedTemplateExpression") {
        const info = styledTag(node.init.tag, tags);
        if (info) {
          mod.defs.set(node.id.name, { own: baseClassesOf(node.init), base: info.base });
          return false;
        }
      }
      if (node.type === "ExportNamedDeclaration" && node.declaration?.type === "VariableDeclaration")
        for (const d of node.declaration.declarations) if (d.id.type === "Identifier") mod.exports.set(d.id.name, { local: d.id.name });
    });
    return mod;
  }

  /**
   * The full base classes of `name` as seen from `file` (its own and its bases', outermost
   * first), or null when it is not a styled component we can see. `deps` collects files read.
   */
  function contextOf(file, name, deps, depth = 0) {
    if (depth > 20) return null;
    const mod = load(file);
    if (!mod) return null;
    const def = mod.defs.get(name);
    if (def) {
      const inner = def.base ? contextOf(file, def.base, deps, depth + 1) : [];
      return [...(inner ?? []), ...def.own];
    }
    const imp = mod.imports.get(name);
    if (imp) {
      if (imp.spec === TIWI_MODULE) return null;
      const target = resolveImport(file, imp.spec);
      if (!target) return null;
      deps.add(target);
      return exportedContext(target, imp.name, deps, depth + 1);
    }
    return null;
  }

  function exportedContext(file, exported, deps, depth) {
    const mod = load(file);
    if (!mod) return null;
    const ex = mod.exports.get(exported);
    if (ex?.local) return contextOf(file, ex.local, deps, depth);
    if (ex?.spec) {
      const target = resolveImport(file, ex.spec);
      if (!target) return null;
      deps.add(target);
      return exportedContext(target, ex.name, deps, depth + 1);
    }
    if (mod.defs.has(exported)) return contextOf(file, exported, deps, depth);
    for (const spec of mod.star) {
      const target = resolveImport(file, spec);
      if (!target) continue;
      const r = exportedContext(target, exported, new Set(), depth + 1);
      if (r) { deps.add(target); return exportedContext(target, exported, deps, depth + 1); }
    }
    return null;
  }

  /** The context of `name` imported from `spec` by `file` (the module being compiled). */
  function importedContext(file, spec, name, deps) {
    if (spec === TIWI_MODULE) return null;
    const target = resolveImport(file, spec);
    if (!target) return null;
    deps.add(target);
    return exportedContext(target, name, deps, 1);
  }

  return { contextOf, importedContext, resolveImport, load };
}

const defaultIndex = createModuleIndex();

/**
 * Compiles the styled templates of a parsed module in place, on the caller's MagicString `s`.
 * Returns { count, header, body, deps } (nothing to add when count is 0), pushing diagnostics.
 */
const CACHES = new WeakMap(); // resolver -> (class list -> result)

export function styledPass({ code, id, program, s, resolver, opts = {}, diagnostics, index = defaultIndex }) {
  const tags = tiwiTags(program);
  if (!tags.size) return { count: 0, deps: [] };
  const hash = createHash("sha1").update(id).digest("hex").slice(0, 6);
  const table = {};
  let n = 0;
  const deps = new Set();
  // Kept across compilations (a hot update recompiles a module whose class lists mostly did not
  // change); results are never mutated.
  let resolveCache = CACHES.get(resolver);
  if (!resolveCache) CACHES.set(resolver, (resolveCache = new Map()));
  if (resolveCache.size > 50000) resolveCache.clear();
  const res = (classes) => {
    const k = classes.join(" ");
    let r = resolveCache.get(k);
    if (!r) resolveCache.set(k, (r = resolver.resolveClasses(classes)));
    return r;
  };
  const at = (offset) => ({ file: id, ...lineCol(code, offset) });
  const report = (offset, level, cls, message) => diagnostics.push({ ...at(offset), level, cls, message });

  /** Compiles one class string (absolute offset `start`) in the context `ctx`; returns a token. */
  const compile = (text, start, ctx, all) => {
    const toks = tokens(text);
    if (!toks.length) return null;
    const classes = toks.map((t) => t.cls);
    const own = res(classes);
    // Issues come from the classes in their context (`left-2` in a variant is fine when the base
    // says `absolute`), reported for this string's own classes.
    const mine = new Set(classes.map((c) => c.replace(/^!|!$/g, "")));
    // (Once each: the same class may also be in the context.)
    const seen = new Set();
    const inContext = res([...ctx, ...classes]).issues.filter((i) => mine.has(i.cls) && !seen.has(i.cls + i.message) && seen.add(i.cls + i.message));
    for (const i of inContext) {
      const t = toks.find((t) => t.cls === i.cls || t.cls.replace(/^!|!$/g, "") === i.cls) ?? toks[0];
      report(start + t.at, i.level, i.cls, `${i.cls}: ${i.message}`);
    }
    const both = res([...ctx, ...classes]).style;
    const base = res(ctx).style;
    const style = pickInContext(both, own.style, base);
    // A class with no effect alone or with every class of the component (`shadow-red-200`
    // with no shadow anywhere): Tailwind would draw nothing either, so it is a mistake.
    for (const t of toks) {
      if (inContext.some((i) => i.cls === t.cls)) continue;
      const alone = res([t.cls]);
      if (Object.keys(alone.style).length || alone.issues.length) continue;
      const rest = all.filter((c) => c !== t.cls);
      if (!Object.keys(pickInContext(res([...rest, t.cls]).style, {}, res(rest).style)).length)
        report(start + t.at, "error", t.cls, `${t.cls}: has no effect: alone and with this component's other classes it sets nothing (a colour without its shadow, ring or gradient, or the reverse)`);
    }
    const tok = `\u0000${hash}:${n++}`;
    table[tok] = style;
    return tok;
  };

  const isStr = (v) => v && ((v.type === "Literal" && typeof v.value === "string") || (v.type === "TemplateLiteral" && v.expressions.length === 0));
  const strOf = (v) => (v.type === "Literal" ? { text: v.value, start: v.start + 1 } : { text: v.quasis[0].value.cooked ?? "", start: v.start + 1 });
  const known = new Map(); // component name in this module -> its full base classes
  const imports = new Map(); // local name -> { spec, name }
  for (const st of program.body) {
    if (st.type !== "ImportDeclaration") continue;
    for (const sp of st.specifiers) {
      const imported = sp.type === "ImportDefaultSpecifier" ? "default" : sp.imported?.name ?? sp.imported?.value;
      if (imported) imports.set(sp.local.name, { spec: st.source.value, name: imported });
    }
  }

  const handle = (node, name) => {
    const info = styledTag(node.tag, tags);
    if (!info) return;
    let inherited = [];
    if (info.base) {
      if (known.has(info.base)) inherited = known.get(info.base);
      else {
        const imp = imports.get(info.base);
        const ctx = imp ? index.importedContext(id, imp.spec, imp.name, deps) : null;
        if (ctx) inherited = ctx;
        else if (opts.verbose) report(info.baseNode.start, "info", info.base, `${info.base} is not a styled component the compiler can see; its classes are not used as context`);
      }
    }
    const ctx = [...inherited, ...baseClassesOf(node)];
    const all = [...inherited, ...allClassesOf(node)];
    if (name) known.set(name, ctx);
    // A base segment is resolved with what comes before it (the base component's classes and the
    // earlier segments); a variant with all of the base.
    const prior = [...inherited];
    for (const q of node.quasi.quasis) {
      const raw = q.value.raw;
      if (!raw.length) continue;
      // The element's span is its raw text (ESTree); check, as parsers differ on this.
      const start = code.slice(q.start, q.start + raw.length) === raw ? q.start : code.indexOf(raw, q.start);
      const tok = compile(q.value.cooked ?? "", start, [...prior], all);
      prior.push(...tokens(q.value.cooked ?? "").map((t) => t.cls));
      s.overwrite(start, start + raw.length, tok ? JSON.stringify(tok).slice(1, -1) : "", { contentOnly: true });
    }
    for (const e of node.quasi.expressions) {
      if (e.type !== "ObjectExpression") {
        report(e.start, "error", code.slice(e.start, e.end), `variant definition \`${code.slice(e.start, e.end).slice(0, 40)}\` is not an object literal: its classes cannot be compiled (write the object inside the template)`);
        continue;
      }
      for (const p of e.properties) {
        if (p.type !== "Property" || p.computed) {
          report(p.start, "error", "", "a computed or spread variant cannot be compiled");
          continue;
        }
        const key = p.key.type === "Identifier" ? p.key.name : p.key.value;
        if (key === "$defaultVariants") continue;
        if (isStr(p.value)) {
          const { text, start } = strOf(p.value);
          s.overwrite(p.value.start, p.value.end, JSON.stringify(compile(text, start, ctx, all) ?? ""), { contentOnly: true });
        } else if (p.value.type === "ObjectExpression") {
          for (const g of p.value.properties) {
            if (g.type !== "Property" || g.computed || !isStr(g.value)) {
              report(g.start, "error", "", `a value of variant "${key}" is not a class string: it cannot be compiled`);
              continue;
            }
            const { text, start } = strOf(g.value);
            s.overwrite(g.value.start, g.value.end, JSON.stringify(compile(text, start, ctx, all) ?? ""), { contentOnly: true });
          }
        } else report(p.value.start, "error", "", `variant "${key}" is neither a class string nor a group of class strings`);
      }
    }
  };

  walk(program, (node) => {
    if (node.type === "VariableDeclarator" && node.init?.type === "TaggedTemplateExpression" && node.id.type === "Identifier") {
      handle(node.init, node.id.name);
      return false;
    }
    if (node.type === "TaggedTemplateExpression") {
      handle(node, null);
      return false;
    }
  });

  if (n === 0) return { count: 0, deps: [...deps] };
  // Fast Refresh: a component made by a tagged template is not one the refresh transforms
  // register (they know function components and HOC calls), so an edit would give it a new
  // identity and remount everything under it, losing state. Register the module's top-level
  // styled components under their names, with whichever registration function the dev setup
  // provides: `$RefreshReg$` (Vite's React plugin) or `__kit_reg` (our dev runner).
  const names = [];
  for (let st of program.body) {
    if (st.type === "ExportNamedDeclaration" && st.declaration) st = st.declaration;
    if (st.type !== "VariableDeclaration") continue;
    for (const d of st.declarations) {
      if (d.id.type === "Identifier" && /^[A-Z]/.test(d.id.name) && d.init?.type === "TaggedTemplateExpression" && styledTag(d.init.tag, tags)) names.push(d.id.name);
    }
  }
  const footer = names.length
    ? `\nif (typeof __kit_reg === "function") { ${names.map((x) => `__kit_reg(${x}, ${JSON.stringify(x)});`).join(" ")} }` +
      ` else if (typeof $RefreshReg$ === "function") { ${names.map((x) => `$RefreshReg$(${x}, ${JSON.stringify(x)});`).join(" ")} }\n`
    : "";
  return {
    count: n,
    header: `import { __tiwiReg } from "${TIWI_MODULE}";\n`,
    body: `__tiwiReg(${JSON.stringify(table)});\n`,
    footer,
    deps: [...deps],
    table,
  };
}
