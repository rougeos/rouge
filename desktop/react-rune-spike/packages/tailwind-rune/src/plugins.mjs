// The same transform as a Vite plugin, an esbuild plugin and a Bun plugin.
import { readFile } from "node:fs/promises";
import { createResolver } from "./resolve.mjs";
import { transformSource, formatDiagnostic } from "./transform.mjs";

const FILTER = /\.(tsx|jsx|ts)$/;

/**
 * Options: css (path to the app's Tailwind entry CSS), strict (warnings fail the build),
 * verbose (also print "partly" notes), include (RegExp on the module id).
 */
export function tailwindRune(opts = {}) {
  let resolver;
  const include = opts.include ?? /\/(app|packages)\/.*\.(tsx|jsx|ts)$/;
  return {
    name: "tailwind-rune",
    enforce: "pre",
    async transform(code, id) {
      if (!include.test(id) || id.includes("node_modules")) return null;
      resolver ??= await createResolver({ cssFile: opts.css });
      const out = transformSource(code, id, resolver, opts);
      if (!out) return null;
      for (const d of out.diagnostics) {
        const loc = { file: d.file, line: d.line, column: d.column - 1 };
        if (d.level === "error" || (opts.strict && d.level === "warning")) this.error({ message: d.message, loc });
        else if (d.level === "warning") this.warn({ message: d.message, loc });
        else if (opts.verbose) this.info?.(formatDiagnostic(d));
      }
      return { code: out.code, map: out.map };
    },
  };
}

export function tailwindRuneEsbuild(opts = {}) {
  return {
    name: "tailwind-rune",
    setup(build) {
      let resolver;
      build.onLoad({ filter: FILTER }, async (args) => {
        if (args.path.includes("node_modules")) return null;
        resolver ??= await createResolver({ cssFile: opts.css });
        const code = await readFile(args.path, "utf8");
        const out = transformSource(code, args.path, resolver, opts);
        if (!out) return null;
        const toMsg = (d) => ({ text: d.message, location: { file: d.file, line: d.line, column: d.column - 1 } });
        return {
          contents: out.code,
          loader: args.path.endsWith("x") ? "tsx" : "ts",
          errors: out.diagnostics.filter((d) => d.level === "error" || (opts.strict && d.level === "warning")).map(toMsg),
          warnings: out.diagnostics.filter((d) => d.level === "warning" && !opts.strict).map(toMsg),
        };
      });
    },
  };
}

/** Bun: `Bun.plugin(tailwindRuneBun({ css }))` in a preload, or in `Bun.build({ plugins })`. */
export function tailwindRuneBun(opts = {}) {
  return {
    name: "tailwind-rune",
    setup(build) {
      let resolver;
      build.onLoad({ filter: FILTER }, async (args) => {
        const code = await readFile(args.path, "utf8");
        if (args.path.includes("node_modules")) return { contents: code, loader: args.path.endsWith("x") ? "tsx" : "ts" };
        resolver ??= await createResolver({ cssFile: opts.css });
        const out = transformSource(code, args.path, resolver, opts);
        for (const d of out?.diagnostics ?? []) if (d.level !== "info") console.error(formatDiagnostic(d));
        if (out?.diagnostics.some((d) => d.level === "error")) throw new Error("tailwind-rune: unknown classes (see above)");
        return { contents: out?.code ?? code, loader: args.path.endsWith("x") ? "tsx" : "ts" };
      });
    },
  };
}
