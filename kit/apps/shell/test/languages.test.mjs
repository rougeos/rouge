// Every text the desktop's program can show, and the locked screen's, has a current translation in each
// language it declares (T2209): its parts' packages and the framework's, which the program draws. `intl check --all`
// lets a missing text pass; a build of the program refuses one, and this says so before any build.
import { test } from "node:test";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { compileCatalogs } from "../../../packages/cli/node/catalogs.mjs";

const KIT = join(dirname(fileURLToPath(import.meta.url)), "../../..");

/** The program and every package of ours that it depends on, by their `package.json`s. */
function packagesOfProgram(dir, found = new Set()) {
  if (found.has(dir)) return found;
  found.add(dir);
  for (const name of Object.keys(JSON.parse(readFileSync(join(dir, "package.json"), "utf8")).dependencies ?? {})) {
    if (!name.startsWith("@rouge-kit/")) continue;
    const short = name.slice("@rouge-kit/".length);
    packagesOfProgram(join(KIT, short.startsWith("shell-") ? "apps" : "packages", short), found);
  }
  return found;
}

for (const program of ["apps/shell", "apps/lock"]) {
  test(`no text of ${program} is missing or out of date in a language it declares`, () => {
    compileCatalogs({ app: join(KIT, program), packages: [...packagesOfProgram(join(KIT, program))] });
  });
}
