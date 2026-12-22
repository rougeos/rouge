// Fails when package-lock.json does not know every workspace package. A lock file that misses
// one still installs without complaint, but `npm ci` does not link the package, so whatever
// imports it fails only at run time (the canvas listed "Cannot find module" for every component
// entry on a clean install). Run by `npm test`.
//
// The workspace is the repository's root (T244): kit's folders listed one by one, and every app
// under apps/ through the pattern apps/*, so an app made by `kit-react create` is in the lock only
// after `npm install` at the root. It also fails on a kit/node_modules left by the layout before,
// which Node would find before the root's.
import { readFileSync, readdirSync, existsSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "../../..");
if (existsSync(join(root, "kit/node_modules"))) {
  console.error("lock-check: kit/node_modules is left from before the workspace moved to the repository's root (T244), and"
    + " its packages are found before the root's. Remove it, then install at the root: rm -rf kit/node_modules && npm ci");
  process.exit(1);
}
const pkg = JSON.parse(readFileSync(join(root, "package.json"), "utf8"));
const lock = JSON.parse(readFileSync(join(root, "package-lock.json"), "utf8"));
// A pattern is a folder and a final /*: each of its folders that holds a package.json.
const folders = pkg.workspaces.flatMap((w) => {
  if (!w.includes("*")) return [w];
  if (!/^[^*]+\/\*$/.test(w)) throw new Error(`lock-check: workspace ${w}: only a final /* is understood`);
  const base = w.slice(0, -2);
  if (!existsSync(join(root, base))) return [];
  return readdirSync(join(root, base), { withFileTypes: true })
    .filter((e) => e.isDirectory() && existsSync(join(root, base, e.name, "package.json")))
    .map((e) => `${base}/${e.name}`).sort();
});
const missing = [];
for (const dir of folders) {
  const file = join(root, dir, "package.json");
  if (!existsSync(file)) { missing.push(`${dir}: listed as a workspace, but has no package.json`); continue; }
  const { name } = JSON.parse(readFileSync(file, "utf8"));
  if (!lock.packages[dir]) missing.push(`${dir}: not in package-lock.json`);
  else if (lock.packages[`node_modules/${name}`]?.resolved !== dir) missing.push(`${name}: not linked to ${dir} in package-lock.json`);
}
if (missing.length) {
  console.error(`lock-check: package-lock.json is out of date; run \`npm install\` at the repository's root\n  ${missing.join("\n  ")}`);
  process.exit(1);
}
console.log(`lock-check: ${folders.length} workspace packages, all in package-lock.json`);
