// The production bundle: one minified ESM file, React in production mode, classes compiled.
import { build } from "esbuild";
import { statSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { styleCompilerEsbuild } from "@rouge-kit/style/plugins";
import { interfaceLine } from "./interface-line.mjs";

export async function bundle({ entry, outfile, css, metafile = false, write = true }) {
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
    metafile,
  });
  const ms = Math.round(performance.now() - t0);
  if (write) console.log(`${outfile}: ${(statSync(resolve(outfile)).size / 1024).toFixed(0)} KiB in ${ms} ms, ${r.warnings.length} warnings`);
  return r;
}
