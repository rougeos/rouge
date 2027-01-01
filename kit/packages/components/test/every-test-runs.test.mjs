// No test file of the library is left out unseen. `test` (before the build, `unit-first`) runs test/*, and
// `test:native` (after it, the `unit` stage of tests/ci/suite.sh) test/native/*, which need the built
// module. A test file anywhere else, or either list not run, is red here.
import assert from "node:assert/strict";
import { test } from "node:test";
import { readdirSync, readFileSync } from "node:fs";
import { dirname } from "node:path";

const here = new URL(".", import.meta.url);
const read = path => readFileSync(new URL(path, here), "utf8");

test("every test file is in a list that runs", () => {
  const files = readdirSync(here, { recursive: true }).filter(file => file.endsWith(".test.mjs") && !file.includes("node_modules"));
  assert.deepEqual(files.filter(file => dirname(file) !== "." && dirname(file) !== "native"), []);
  const { scripts } = JSON.parse(read("../package.json"));
  assert.equal(scripts.test, "node --test test/*.test.mjs");
  assert.equal(scripts["test:native"], "node --test test/native/*.test.mjs");
  // In `unit`, after the branch that leaves some packages to `unit-first`: on both of its ways.
  const unit = read("../../../tests/ci/suite.sh").split("\nunit)\n")[1].split(";;")[0];
  assert.match(unit.slice(unit.lastIndexOf("\n  fi\n")), /cd packages\/components && .*yarn run test:native/);
});
