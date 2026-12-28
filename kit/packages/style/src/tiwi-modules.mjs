// The index of styled definitions across modules, to follow `tiwi(Base)` to Base's module (a
// relative import or a workspace package) (tiwi-transform.mjs).

import { readFileSync, statSync, existsSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, resolve as resolvePath } from "node:path";
import { parseSync } from "oxc-parser";
import { TIWI_MODULE, walk, tiwiTags, styledTag, baseClassesOf, variantsOf } from "./tiwi-syntax.mjs";

function langOf(id) {
  return id.endsWith(".tsx") ? "tsx" : id.endsWith(".ts") || id.endsWith(".mts") ? "ts" : id.endsWith(".jsx") ? "jsx" : "js";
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
          mod.defs.set(node.id.name, { own: baseClassesOf(node.init), variants: variantsOf(node.init), base: info.base });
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
   * first) and its variants and theirs, as `{ ctx, variants }`, or null when it is not a styled
   * component we can see. `deps` collects files read.
   */
  function contextOf(file, name, deps, depth = 0) {
    if (depth > 20) return null;
    const mod = load(file);
    if (!mod) return null;
    const def = mod.defs.get(name);
    if (def) {
      const inner = def.base ? contextOf(file, def.base, deps, depth + 1) : [];
      return { ctx: [...(inner?.ctx ?? []), ...def.own], variants: [...(inner?.variants ?? []), ...def.variants] };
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
