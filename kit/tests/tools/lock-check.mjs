// Fails when package-lock.json does not know every workspace package. A lock file that misses
// one still installs without complaint, but `npm ci` does not link the package, so whatever
// imports it fails only at run time (the canvas listed "Cannot find module" for every component
// entry on a clean install). Run by `npm test` at the root.
import { readFileSync, existsSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "../..");
const pkg = JSON.parse(readFileSync(join(root, "package.json"), "utf8"));
const lock = JSON.parse(readFileSync(join(root, "package-lock.json"), "utf8"));
const missing = [];
for (const dir of pkg.workspaces) {
  const file = join(root, dir, "package.json");
  if (!existsSync(file)) { missing.push(`${dir}: listed as a workspace, but has no package.json`); continue; }
  const { name } = JSON.parse(readFileSync(file, "utf8"));
  if (!lock.packages[dir]) missing.push(`${dir}: not in package-lock.json`);
  else if (lock.packages[`node_modules/${name}`]?.resolved !== dir) missing.push(`${name}: not linked to ${dir} in package-lock.json`);
}
if (missing.length) {
  console.error(`lock-check: package-lock.json is out of date; run \`npm install --package-lock-only\` in kit/\n  ${missing.join("\n  ")}`);
  process.exit(1);
}
console.log(`lock-check: ${pkg.workspaces.length} workspace packages, all in package-lock.json`);
