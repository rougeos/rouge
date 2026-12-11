// Release build: minified ESM bundles (React in production mode) plus the native addon.
//   node tools/build.mjs        ->  dist/app.mjs, dist/hello.mjs, dist/react_blitz.node
//   node tools/build.mjs qjs    ->  dist-qjs/app.mjs, dist-qjs/hello.mjs (for native/qjs-host)
import { build } from "esbuild";
import { copyFileSync, mkdirSync, statSync } from "node:fs";
import { resolve } from "node:path";

const root = resolve(import.meta.dirname, "..");
const qjs = process.argv[2] === "qjs";
const outDir = `${root}/${qjs ? "dist-qjs" : "dist"}`;
mkdirSync(outDir, { recursive: true });

const stubs = {
  name: "qjs-stubs",
  setup(b) {
    b.onResolve({ filter: /^(node:|bun:)/ }, () => ({ path: `${root}/tools/qjs-stubs.mjs` }));
  },
};

for (const [entry, out] of [
  ["app/main.tsx", "app.mjs"],
  ["app/hello.tsx", "hello.mjs"],
  // Layers for the cost breakdown (README, "What is in an app process").
  ["app/layers/l0-bare.ts", "l0-bare.mjs"],
  ["app/layers/l1-react-noop.tsx", "l1-react-noop.mjs"],
  ["app/layers/l2-window.ts", "l2-window.mjs"],
]) {
  await build({
    entryPoints: [`${root}/${entry}`],
    outfile: `${outDir}/${out}`,
    bundle: true,
    platform: qjs ? "neutral" : "node",
    mainFields: ["main", "module"],
    format: "esm",
    target: "es2023",
    minify: true,
    jsx: "automatic",
    define: { "process.env.NODE_ENV": '"production"' },
    external: qjs ? [] : ["bun:sqlite", "node:*"],
    plugins: qjs ? [stubs] : [],
    // Lets bundled CommonJS (react) call require() for Node built-ins in an ESM bundle.
    banner: qjs ? {} : { js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
    logLevel: "warning",
  });
}
if (!qjs) copyFileSync(`${root}/native/react_blitz.node`, `${outDir}/react_blitz.node`);
for (const f of ["app.mjs", "hello.mjs", ...(qjs ? [] : ["react_blitz.node"])]) {
  console.log(`${qjs ? "dist-qjs" : "dist"}/${f}: ${(statSync(`${outDir}/${f}`).size / 1024).toFixed(0)} KiB`);
}
