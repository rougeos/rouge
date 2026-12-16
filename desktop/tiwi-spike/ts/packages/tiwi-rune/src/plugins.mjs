// The styled-component step as a Vite and an esbuild plugin. It runs before the layer's own
// Tailwind step (tailwind-rune), which still compiles inline `className` and `cn(...)`.
//
//   Vite:    plugins: [tiwiRune({ css }), tailwindRune({ css }), ...]
//   esbuild: plugins: [tiwiRuneEsbuild({ css })]   (runs both steps: esbuild takes one onLoad)
import { readFile } from "node:fs/promises";
import { createResolver } from "tailwind-rune/resolve";
import { transformSource, formatDiagnostic } from "tailwind-rune/transform";
import { transformStyled } from "./transform.mjs";

export { formatDiagnostic };

export function tiwiRune(opts = {}) {
  let resolver;
  const include = opts.include ?? /\/(app|packages)\/.*\.(tsx|jsx|ts)$/;
  return {
    name: "tiwi-rune",
    enforce: "pre",
    async transform(code, id) {
      if (!include.test(id) || id.includes("node_modules")) return null;
      resolver ??= await createResolver({ cssFile: opts.css });
      const out = transformStyled(code, id, resolver, opts);
      if (!out) return null;
      for (const d of out.diagnostics) {
        const loc = { file: d.file, line: d.line, column: d.column - 1 };
        if (d.level === "error" || (opts.strict && d.level === "warning")) this.error({ message: d.message, loc });
        else if (d.level === "warning") this.warn({ message: d.message, loc });
      }
      return out.map ? { code: out.code, map: out.map } : null;
    },
  };
}

export function tiwiRuneEsbuild(opts = {}) {
  return {
    name: "tiwi-rune",
    setup(build) {
      let resolver;
      build.onLoad({ filter: /\.(tsx|jsx|ts)$/ }, async (args) => {
        if (args.path.includes("node_modules")) return null;
        resolver ??= await createResolver({ cssFile: opts.css });
        let code = await readFile(args.path, "utf8");
        const diags = [];
        const a = transformStyled(code, args.path, resolver, opts);
        if (a) { code = a.code; diags.push(...a.diagnostics); }
        const b = transformSource(code, args.path, resolver, opts);
        if (b) { code = b.code; diags.push(...b.diagnostics); }
        if (!a && !b) return null;
        const toMsg = (d) => ({ text: d.message, location: { file: d.file, line: d.line, column: d.column - 1 } });
        return {
          contents: code,
          loader: args.path.endsWith("x") ? "tsx" : "ts",
          errors: diags.filter((d) => d.level === "error" || (opts.strict && d.level === "warning")).map(toMsg),
          warnings: diags.filter((d) => d.level === "warning" && !opts.strict).map(toMsg),
        };
      });
    },
  };
}
