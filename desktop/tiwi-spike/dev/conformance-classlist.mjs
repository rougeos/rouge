// Writes every class Tailwind's engine lists for the app's CSS (the list the editor extension
// completes, our @utility additions included), one per line, for the wide conformance run.
//   node dev/conformance-classlist.mjs <react-layer-root> > all-classes.txt
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const [root] = process.argv.slice(2);
const { createResolver } = await import(pathToFileURL(resolve(root, "packages/tailwind-rune/src/resolve.mjs")).href);
const r = await createResolver({ cssFile: resolve(root, "app/src/app.css") });
const out = [];
for (const [name, meta] of r.designSystem.getClassList()) {
  out.push(name);
  for (const m of meta.modifiers ?? []) if (["50", "[0.3]"].includes(m)) out.push(`${name}/${m}`);
}
process.stdout.write(out.join("\n") + "\n");
