// The production bundle: one minified ESM file, React in production mode, classes compiled.
import { build } from "esbuild";
import { statSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { styleCompilerEsbuild } from "@rouge-kit/style/plugins";
import { interfaceLine } from "./interface-line.mjs";
import { compileCatalogs, packagesOf, writeCatalogs } from "./catalogs.mjs";

// The command the launcher leaves out of its one file, as it does this module.
export { intlCommand } from "./intl.mjs";
export { catalogFiles } from "./catalogs.mjs";

export async function bundle({ entry, outfile, css, write = true }) {
  const t0 = performance.now();
  const r = await build({
    entryPoints: [resolve(entry)],
    outfile: resolve(outfile),
    bundle: true,
    write,
    platform: "node",
    format: "esm",
    target: "es2023",
    minify: true,
    jsx: "automatic",
    jsxImportSource: "@rouge-kit/react",
    define: { "process.env.NODE_ENV": '"production"' },
    external: ["bun:sqlite", "bun:jsc", "node:*"],
    // The first line says which interface the bundle was built for; the launcher reads it.
    banner: { js: interfaceLine() + "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
    plugins: [styleCompilerEsbuild({ css: css && resolve(css), root: dirname(resolve(entry)) })],
    logLevel: "warning",
    metafile: true,
  });
  // The translations of every package the bundle holds code of, one file a language.
  const inputs = Object.keys(r.metafile.inputs).map((path) => resolve(path));
  const catalogs = compileCatalogs({ app: packagesOf([resolve(entry)])[0], packages: packagesOf(inputs) });
  if (write) writeCatalogs(outfile, catalogs);
  const ms = Math.round(performance.now() - t0);
  if (write) console.log(`${outfile}: ${(statSync(resolve(outfile)).size / 1024).toFixed(0)} KiB in ${ms} ms, ${r.warnings.length} warnings`);
  return { ...r, catalogs };
}
