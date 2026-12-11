// Bundles desktop/bench/apps/react-rows.tsx with the React spike's own esbuild settings
// (tools/build.mjs on branch spike/react), for Node/Bun (dist/rows.mjs) and for the QuickJS-ng
// host (dist-qjs/rows.mjs).
//   node desktop/bench/build-react.mjs <spike folder> <output folder>
// The spike folder is an extracted copy of desktop/react-spike with node_modules installed.
import { copyFileSync, mkdirSync } from "node:fs";
import { createRequire } from "node:module";
import { resolve } from "node:path";

const [spike, out] = process.argv.slice(2).map((p) => resolve(p));
const { build } = createRequire(`${spike}/package.json`)("esbuild");
copyFileSync(resolve(import.meta.dirname, "apps/react-rows.tsx"), `${spike}/app/bench-rows.tsx`);
const stubs = {
  name: "qjs-stubs",
  setup(b) {
    b.onResolve({ filter: /^(node:|bun:)/ }, () => ({ path: `${spike}/tools/qjs-stubs.mjs` }));
  },
};
for (const qjs of [false, true]) {
  const dir = `${out}/${qjs ? "dist-qjs" : "dist"}`;
  mkdirSync(dir, { recursive: true });
  await build({
    entryPoints: [`${spike}/app/bench-rows.tsx`],
    outfile: `${dir}/rows.mjs`,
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
    banner: qjs ? {} : { js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
    logLevel: "warning",
  });
  console.log(`${dir}/rows.mjs`);
}
