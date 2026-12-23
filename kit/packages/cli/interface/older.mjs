// The bundle kept with each published number: the app of app/, built once, as the number was first
// published, and never again (docs/interface-number.md, "The older bundle").
import { createHash } from "node:crypto";
import { execFileSync } from "node:child_process";
import { copyFileSync, existsSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { bundle } from "../node/build.mjs";

const APP = join(dirname(fileURLToPath(import.meta.url)), "app");
const TOP = resolve(APP, "../../../../..");
/** The files kept, beside older.json, which holds their sums. */
const FILES = ["app.mjs", "package.json", "main.tsx", "LICENSES.txt"];
export const MOST_BYTES = 400 * 1024;

const sum = (file) => createHash("sha256").update(readFileSync(file)).digest("hex");
const git = (cwd, ...args) => execFileSync("git", args, { cwd, encoding: "utf8", stdio: ["ignore", "pipe", "pipe"] }).trim();

/** The license of each outside package with code in the bundle, whole. */
function licenses(metafile) {
  const inputs = Object.values(metafile.outputs)[0].inputs;
  const folders = Object.keys(inputs).filter((f) => inputs[f].bytesInOutput).map((f) => /^.*node_modules\/(?:@[^/]+\/)?[^/]+/.exec(resolve(f))?.[0]).filter(Boolean);
  const packages = [...new Set(folders)].sort().map((folder) => {
    const { name, version } = JSON.parse(readFileSync(join(folder, "package.json"), "utf8"));
    const file = readdirSync(folder).find((f) => /^(licen[sc]e|copying)(\.|$)/i.test(f));
    if (!file) throw new Error(`${name} ${version} has no license file to keep beside the bundle`);
    return `${name} ${version}\n\n${readFileSync(join(folder, file), "utf8").trim()}\n`;
  });
  const icons = readFileSync(join(TOP, "kit/packages/icons/LICENSE-lucide"), "utf8").trim();
  const own = readFileSync(join(TOP, "LICENSE"), "utf8").trim();
  return [`The framework and this app\n\n${own}\n`, `The framework's icons\n\n${icons}\n`, ...packages].join(`\n${"-".repeat(80)}\n\n`);
}

/** Builds the app and writes what is kept of it into `dir`. `commit`: what it is built from. */
export async function writeApp(dir, commit) {
  mkdirSync(dir, { recursive: true });
  const { metafile } = await bundle({ entry: join(APP, "main.tsx"), css: join(APP, "app.css"), outfile: join(dir, "app.mjs"), metafile: true });
  const bytes = readFileSync(join(dir, "app.mjs")).length;
  if (bytes > MOST_BYTES) throw new Error(`the app's bundle is ${bytes} bytes, and at most ${MOST_BYTES} are kept`);
  for (const f of ["package.json", "main.tsx"]) copyFileSync(join(APP, f), join(dir, f));
  writeFileSync(join(dir, "LICENSES.txt"), licenses(metafile));
  const app = relative(TOP, APP);
  const made = {
    commit,
    command: `node kit/packages/cli/node/cli.mjs build --entry ${app}/main.tsx --css ${app}/app.css --out app.mjs`,
    sha256: Object.fromEntries(FILES.map((f) => [f, sum(join(dir, f))])),
  };
  // Last: a folder without it is not finished.
  writeFileSync(join(dir, "older.json"), `${JSON.stringify(made, null, 2)}\n`);
}

/** The commit the working tree is, for a publication: nothing may be changed in it. */
export function cleanCommit() {
  if (git(TOP, "status", "--porcelain")) throw new Error("publish from a clean checkout: the bundle kept names the commit it was built from");
  return git(TOP, "rev-parse", "HEAD");
}

/** What stands against the bundles kept under `published`: one that is missing, or is no longer
 *  what was put there. A change made together with its sum is seen by git alone, where the history is
 *  there to be read: an ordinary checkout has it, the workflow's does not. */
export function olderProblems(published) {
  if (!existsSync(published)) return [];
  const wrong = [];
  for (const number of readdirSync(published)) {
    const at = (f) => join(published, number, f);
    if (!existsSync(at("older.json"))) {
      wrong.push(`published/${number} has no bundle beside its lists`);
      continue;
    }
    const { sha256 } = JSON.parse(readFileSync(at("older.json"), "utf8"));
    for (const f of FILES) if (!existsSync(at(f)) || sum(at(f)) !== sha256[f]) wrong.push(`published/${number}/${f} is not the one published`);
  }
  for (const f of changedInGit(published)) wrong.push(`${f} was changed after it was published: a bundle is only ever added`);
  return wrong;
}

function changedInGit(published) {
  const kept = ["older.json", ...FILES].map((f) => `:(glob)*/${f}`);
  const changed = ["--diff-filter=a", "--no-renames", "--name-only", "--relative"];
  try {
    const before = git(published, "log", "--full-history", "--format=", ...changed, "--", ...kept);
    const now = git(published, "diff", "HEAD", ...changed, "--", ...kept);
    return [...new Set(`${before}\n${now}`.split("\n").filter(Boolean))].map((f) => `published/${f}`).sort();
  } catch {
    return []; // not a git checkout (a package of the sources), or one git will not read
  }
}
