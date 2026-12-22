// The translation pass over every source of the workspace, as the build runs it: nothing of ours
// may make it speak. A warning printed at every start of an app (a local named `t` in a file that
// imports `t`) is read by nobody after the first day, so it is a failure here (T170).
// Text outside a message in an app is the one warning left to the apps' own work (unwrappedLevel).
// The sources are kit's (its apps/ and packages/). The repository's own apps/, beside kit/ (T244),
// is not read on purpose: those apps and their warnings are the apps' coordinator's.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync, readdirSync, statSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { transformIntl } from "../src/transform.mjs";

const KIT = resolve(dirname(fileURLToPath(import.meta.url)), "../../..");
const SKIP = new Set(["node_modules", "dist", "target", "build", ".git"]);

const sources = (dir, out = []) => {
  for (const name of readdirSync(dir)) {
    if (SKIP.has(name)) continue;
    const path = join(dir, name);
    if (statSync(path).isDirectory()) sources(path, out);
    else if (/\.(tsx|jsx|ts)$/.test(name) && !name.endsWith(".d.ts")) out.push(path);
  }
  return out;
};

test("no source of the workspace gets a diagnostic from the translation pass", () => {
  const files = ["apps", "packages"].flatMap((root) => sources(join(KIT, root)));
  assert.ok(files.length > 100, `only ${files.length} sources found under ${KIT}`);
  const found = files.flatMap((file) =>
    transformIntl(readFileSync(file, "utf8"), file).diagnostics.map((d) => `${relative(KIT, file)}:${d.line}:${d.column} ${d.level}: ${d.message}`));
  assert.deepEqual(found, []);
});
