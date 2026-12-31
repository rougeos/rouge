// Fails when yarn.lock does not know every workspace package, and when a package.json asks for a
// range instead of one version (D567). Run by `tools/yarn test`, before the tests, and needs no
// install.
//
// The workspace is the repository's root (T244): kit's folders listed one by one, and every app
// under apps/ through the pattern apps/*, so an app made by `kit-react create` is in the lock only
// after `tools/yarn install` at the root. It also fails on a kit/node_modules left by the layout
// before, which Node would find before the root's.
import { readFileSync, readdirSync, existsSync, statSync } from "node:fs";
import { dirname, join, relative } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "../../..");
if (existsSync(join(root, "kit/node_modules"))) {
  console.error("lock-check: kit/node_modules is left from before the workspace moved to the repository's root (T244), and"
    + " its packages are found before the root's. Remove it, then install at the root: rm -rf kit/node_modules && tools/yarn install");
  process.exit(1);
}
const manifest = (dir) => JSON.parse(readFileSync(join(root, dir, "package.json"), "utf8"));
const pkg = manifest(".");
// Match the image resolver (os/files/kit-launcher/node-modules.mjs). A final /* includes every visible folder.
const folders = pkg.workspaces.flatMap((w) => {
  if (!w.includes("*")) return [w];
  if (!/^[^*]+\/\*$/.test(w)) throw new Error(`lock-check: workspace ${w}: only a final /* is understood`);
  const base = w.slice(0, -2);
  const dir = join(root, base);
  if (!existsSync(dir)) return [];
  return readdirSync(dir)
    .filter((name) => !name.startsWith(".") && statSync(join(dir, name)).isDirectory())
    .sort().map((name) => `${base}/${name}`);
});
const manifests = [];
const missing = [];
// The lock's own lines for the workspace's packages: `resolution: "NAME@workspace:FOLDER"`.
const locked = new Map([...readFileSync(join(root, "yarn.lock"), "utf8")
  .matchAll(/^ {2}resolution: "(.+)@workspace:([^"]+)"$/gm)].map((m) => [m[2], m[1]]));
for (const dir of folders) {
  if (!existsSync(join(root, dir, "package.json"))) { manifests.push(`${dir}/package.json`); continue; }
  const { name } = manifest(dir);
  if (locked.get(dir) !== name) missing.push(`${dir}: ${name} is not in yarn.lock`);
}
for (const dir of locked.keys()) if (dir !== "." && !folders.includes(dir)) missing.push(`${dir}: in yarn.lock, not a workspace of package.json`);
if (manifests.length) {
  console.error(`lock-check: missing workspace manifests\n  ${manifests.join("\n  ")}\n`
    + "Add the missing package.json files or move non-package folders out of the workspace pattern.");
}
if (missing.length) {
  console.error(`lock-check: yarn.lock is out of date; run \`tools/yarn install\` at the repository's root\n  ${missing.join("\n  ")}`);
}

// Exact versions in every package.json of these folders, the workspace's or not. web/ keeps its
// own. A version, `workspace:*`, or a tarball's address (a range would be `^`, `~`, `*`, `>=`).
const EXACT = /^(\d+\.\d+\.\d+(-[0-9A-Za-z.-]+)?|workspace:\*|https:\/\/\S+\.tgz)$/;
const SECTIONS = ["dependencies", "devDependencies", "peerDependencies", "optionalDependencies", "resolutions"];
const SKIPPED = new Set(["node_modules", "target", "build", "dist", "results", "run", "fixtures"]);
const ranges = [];
let looked = 0;
const look = (dir) => {
  for (const e of readdirSync(join(root, dir), { withFileTypes: true })) {
    if (e.isDirectory() && !SKIPPED.has(e.name) && !e.name.startsWith(".")) look(join(dir, e.name));
    else if (e.isFile() && e.name === "package.json") {
      const d = manifest(dir);
      looked++;
      for (const section of SECTIONS) {
        for (const [name, version] of Object.entries(d[section] ?? {})) {
          if (!EXACT.test(version)) ranges.push(`${relative(".", join(dir, e.name))}: ${section}: ${name}: ${JSON.stringify(version)}`);
        }
      }
    }
  }
};
for (const dir of ["kit", "desktop", "apps", "tools"]) if (existsSync(join(root, dir))) look(dir);
for (const section of SECTIONS) {
  for (const [name, version] of Object.entries(pkg[section] ?? {})) {
    if (!EXACT.test(version)) ranges.push(`package.json: ${section}: ${name}: ${JSON.stringify(version)}`);
  }
}
if (ranges.length) {
  console.error(`lock-check: a package.json asks for one version, never a range (D567)\n  ${ranges.join("\n  ")}`);
}
if (manifests.length || missing.length || ranges.length) process.exit(1);
console.log(`lock-check: ${folders.length} workspace packages, all in yarn.lock; ${looked + 1} package.json files ask for exact versions`);
