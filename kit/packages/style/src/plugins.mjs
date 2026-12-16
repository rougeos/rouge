// The build step as a Vite plugin, an esbuild plugin and a Bun plugin. One pass compiles both
// forms: styled components (`tiwi.view\`...\``) and inline `className` strings.
//
// Every class we cannot draw exactly is an error that names the class, file, line and column,
// and fails the build (in dev mode, the module).
import { readFile } from "node:fs/promises";
import { dirname, resolve as resolvePath } from "node:path";
import { fileURLToPath } from "node:url";
import { createResolver } from "./resolve.mjs";
import { transformSource, formatDiagnostic } from "./transform.mjs";
import { createModuleIndex } from "./tiwi-transform.mjs";

export { formatDiagnostic };

const FILTER = /\.(tsx|jsx|ts)$/;
// This package's own sources (the Tiwi entry and its vendored copy) are not app code.
const PKG = resolvePath(dirname(fileURLToPath(import.meta.url)), "..");
const OWN = [PKG + "/src/", PKG + "/vendor/"];
const skip = (id) => id.includes("node_modules") || OWN.some((d) => id.startsWith(d));

/** An inline source map, for bundlers that take a module's map from its text (esbuild, Bun). */
function withInlineMap(out) {
  if (!out.map) return out.code;
  return out.code + "\n//# sourceMappingURL=data:application/json;base64," + Buffer.from(out.map.toString()).toString("base64") + "\n";
}

/**
 * Options: css (path to the app's Tailwind entry CSS; default: Tailwind, our utilities and the
 * design tokens), strict (warnings fail the build too), verbose, include (RegExp on the module id).
 */
export function styleCompiler(opts = {}) {
  let resolver;
  const include = opts.include ?? FILTER;
  const index = createModuleIndex();
  const dependents = new Map(); // base module file -> modules that extend a component of it
  return {
    name: "style-compiler",
    enforce: "pre",
    async transform(code, id) {
      if (!include.test(id) || skip(id)) return null;
      resolver ??= await createResolver({ cssFile: opts.css });
      const out = transformSource(code, id, resolver, { ...opts, index });
      if (!out) return null;
      for (const dep of out.deps ?? []) {
        if (!dependents.has(dep)) dependents.set(dep, new Set());
        dependents.get(dep).add(id);
        this.addWatchFile?.(dep);
      }
      for (const d of out.diagnostics) {
        const loc = { file: d.file, line: d.line, column: d.column - 1 };
        if (d.level === "error" || (opts.strict && d.level === "warning")) this.error({ message: d.message, loc });
        else if (d.level === "warning") this.warn({ message: d.message, loc });
        else if (opts.verbose) this.info?.(formatDiagnostic(d));
      }
      return out.map ? { code: out.code, map: out.map } : null;
    },
    // A base component's classes are compiled into the modules that extend it (the context
    // rule): when its file changes, those modules are compiled again and hot-updated with it.
    hotUpdate({ file, modules }) {
      const ids = dependents.get(file);
      if (!ids?.size) return;
      const graph = this.environment.moduleGraph;
      const extra = [];
      for (const id of ids) {
        for (const m of graph.getModulesByFile(id) ?? []) {
          graph.invalidateModule(m);
          extra.push(m);
        }
      }
      return [...modules, ...extra];
    },
  };
}

function esbuildMessages(out, opts, code) {
  const lines = code.split("\n");
  const toMsg = (d) => ({ text: d.message, location: { file: d.file, line: d.line, column: d.column - 1, lineText: lines[d.line - 1] ?? "" } });
  return {
    errors: out.diagnostics.filter((d) => d.level === "error" || (opts.strict && d.level === "warning")).map(toMsg),
    warnings: out.diagnostics.filter((d) => d.level === "warning" && !opts.strict).map(toMsg),
  };
}

export function styleCompilerEsbuild(opts = {}) {
  return {
    name: "style-compiler",
    setup(build) {
      let resolver;
      const index = createModuleIndex();
      build.onLoad({ filter: FILTER }, async (args) => {
        if (skip(args.path)) return null;
        resolver ??= await createResolver({ cssFile: opts.css });
        const code = await readFile(args.path, "utf8");
        const out = transformSource(code, args.path, resolver, { ...opts, index });
        if (!out) return null;
        return {
          contents: withInlineMap(out),
          loader: args.path.endsWith("x") ? "tsx" : "ts",
          watchFiles: out.deps ?? [],
          ...esbuildMessages(out, opts, code),
        };
      });
    },
  };
}

/** Bun: `Bun.plugin(styleCompilerBun({ css }))` in a preload, or in `Bun.build({ plugins })`. */
export function styleCompilerBun(opts = {}) {
  return {
    name: "style-compiler",
    setup(build) {
      let resolver;
      const index = createModuleIndex();
      build.onLoad({ filter: FILTER }, async (args) => {
        const code = await readFile(args.path, "utf8");
        const loader = args.path.endsWith("x") ? "tsx" : "ts";
        if (skip(args.path)) return { contents: code, loader };
        resolver ??= await createResolver({ cssFile: opts.css });
        const out = transformSource(code, args.path, resolver, { ...opts, index });
        for (const d of out?.diagnostics ?? []) if (d.level !== "info") console.error(formatDiagnostic(d));
        if (out?.diagnostics.some((d) => d.level === "error")) throw new Error("style compiler: classes that cannot be drawn (see above)");
        return { contents: out ? withInlineMap(out) : code, loader };
      });
    },
  };
}
