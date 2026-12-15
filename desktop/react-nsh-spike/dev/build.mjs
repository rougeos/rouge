// Compiles the React app (TSX with React's JSX) and React itself into one ES module that Native
// Shell's bundler then takes as a plain dependency of the app entry (app/App.tsx). Native Shell
// compiles every .tsx it bundles into its own renderer's calls and has no per-file JSX switch,
// so React's JSX is compiled here first.
import * as esbuild from "esbuild";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("..", import.meta.url));
const dev = process.argv.includes("--dev");
const options = {
  absWorkingDir: root,
  entryPoints: ["src/main.tsx"],
  outfile: "app/gen/react-app.js",
  bundle: true,
  format: "esm",
  target: "es2022",
  jsx: "automatic",
  external: ["nsh", "nsh:rt", "nsh/*"],
  define: {
    "process.env.NODE_ENV": JSON.stringify(dev ? "development" : "production"),
    // How text changes (nsh-react/reconciler.ts `config`): "replace" (default) or "signal".
    "process.env.NSH_REACT_TEXT": JSON.stringify(process.env.NSH_REACT_TEXT ?? "replace"),
  },
  minify: !dev,
  legalComments: "none",
  logLevel: "info",
};
if (process.argv.includes("--watch")) await (await esbuild.context(options)).watch();
else await esbuild.build(options);
