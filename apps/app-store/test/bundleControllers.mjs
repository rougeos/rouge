import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { join } from "node:path";
import { after } from "node:test";
import { pathToFileURL } from "node:url";
import { build } from "esbuild";

const app = join(import.meta.dirname, "..");
const scratch = join(app, "../../build");

export async function bundleControllers(name, contents, plugins = []) {
  await mkdir(scratch, { recursive: true });
  // Each suite needs its own module instance, even in a shared test process.
  const folder = await mkdtemp(join(scratch, `store-${name}-`));
  after(() => rm(folder, { recursive: true, force: true }));
  const bundle = join(folder, "controller.mjs");
  await build({
    stdin: { contents, resolveDir: app },
    outfile: bundle,
    platform: "node",
    format: "esm",
    jsx: "automatic",
    jsxImportSource: "@rouge-kit/react",
    plugins,
    bundle: true,
    external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
    banner: { js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
  });
  return { folder, controllers: await import(pathToFileURL(bundle).href) };
}
