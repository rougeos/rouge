// The React Compiler as a Vite plugin for the dev pipeline (dev/dev-worker.mjs loads it when
// RR_REACT_COMPILER=1): a Babel pass after the Tailwind transform and before the Fast Refresh
// transform, TSX in and TSX out.
import { createRequire } from "node:module";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const req = createRequire(resolve(dirname(fileURLToPath(import.meta.url)), "package.json"));
const babel = req("@babel/core");
const compiler = req("babel-plugin-react-compiler");

export function reactCompiler() {
  let n = 0;
  return {
    name: "react-compiler",
    enforce: "pre",
    async transform(code, id) {
      if (!/\/(app|opt)\/.*\.tsx$/.test(id) || id.includes("node_modules")) return null;
      const r = await babel.transformAsync(code, {
        filename: id, babelrc: false, configFile: false, sourceMaps: true,
        parserOpts: { plugins: ["jsx", "typescript"] },
        plugins: [[compiler, { target: "19", logger: { logEvent: (_f, e) => { if (e.kind === "CompileSuccess") n++; } } }]],
      });
      if (process.env.RR_DEBUG_COMPILER) console.error(`[react-compiler] ${id}: ${n} functions compiled so far`);
      return { code: r.code, map: r.map };
    },
  };
}
