// Every text the desktop's program can show, and the locked screen's, has a current translation in each
// language it declares (T2209): its parts' packages and every package of the framework, the ones it does not draw too, so
// that a new one cannot be forgotten (an app that declares a language needs all it bundles to have
// it). `intl check --all` lets a missing text pass; a build refuses one, and this says so earlier.
import { test } from "node:test";
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { compileCatalogs } from "../../../../kit/packages/cli/node/catalogs.mjs";

const KIT = join(dirname(fileURLToPath(import.meta.url)), "../../../../kit");

/** The program and every package of ours that it depends on, by their `package.json`s. */
function packagesOfProgram(dir, found = new Set()) {
  if (found.has(dir)) return found;
  found.add(dir);
  for (const name of Object.keys(JSON.parse(readFileSync(join(dir, "package.json"), "utf8")).dependencies ?? {})) {
    if (!name.startsWith("@rouge-kit/")) continue;
    const short = name.slice("@rouge-kit/".length);
    const ofFramework = join(KIT, "packages", short);
    packagesOfProgram(existsSync(join(ofFramework, "package.json")) ? ofFramework : join(KIT, "../desktop/apps", short), found);
  }
  return found;
}

const framework = readdirSync(join(KIT, "packages"))
  .map((name) => join(KIT, "packages", name))
  .filter((dir) => existsSync(join(dir, "package.json")));

for (const program of ["../desktop/apps/shell", "../desktop/apps/lock"]) {
  test(`no text of ${program} or the framework is missing or out of date in a language it declares`, () => {
    const app = join(KIT, program);
    compileCatalogs({ app, packages: [...new Set([...packagesOfProgram(app), ...framework])] });
  });
}
