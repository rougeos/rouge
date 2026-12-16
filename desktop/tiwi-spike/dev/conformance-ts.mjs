// The TypeScript side of the conformance test: resolves each line of a class list with the
// React layer's build-time resolver (Tailwind v4's engine plus the mapping table) and prints
// {line: {style, errors}} as JSON. Only error and warning issues count as rejections; info notes
// ("partly: ...") are kept separately.
//
//   node dev/conformance-ts.mjs <react-layer-root> <classes.txt> > ts.json
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const [root, list] = process.argv.slice(2);
const { createResolver } = await import(pathToFileURL(resolve(root, "packages/tailwind-rune/src/resolve.mjs")).href);
const r = await createResolver({ cssFile: resolve(root, "app/src/app.css") });
const out = {};
for (const raw of readFileSync(list, "utf8").split("\n")) {
  const line = raw.trim();
  if (!line || line.startsWith("#")) continue;
  const { style, issues } = r.resolveClasses(line.split(/\s+/));
  out[line] = {
    style,
    rejected: issues.filter((i) => i.level !== "info").map((i) => `${i.cls}: ${i.message}`),
    notes: issues.filter((i) => i.level === "info").map((i) => `${i.cls}: ${i.message}`),
  };
}
process.stdout.write(JSON.stringify(out, null, 1) + "\n");
