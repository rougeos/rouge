// The approved app icons as pixels, which canvas entries show (canvas/approvedIconPixels.ts), are of the
// drawings as they are (T2462: one drawing had changed and its pixels had not).
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readdirSync, readFileSync } from "node:fs";
import { test } from "node:test";

const drawings = new URL("../../../design/app-icons/", import.meta.url);

test("the approved icons' pixels are written from the drawings as they are", () => {
  const written = readFileSync(new URL("../canvas/approvedIconPixels.ts", import.meta.url), "utf8");
  const said = [...written.matchAll(/^ {2}\/\/ sha256 (\w+) (\S+)$/gm)].map(([, sum, file]) => `${file} ${sum}`);
  const now = readdirSync(drawings).filter(file => /^com\.rougeos\..+\.svg$/.test(file)).sort()
    .map(file => `${file} ${createHash("sha256").update(readFileSync(new URL(file, drawings))).digest("hex")}`);
  assert.deepEqual(said, now, "run design/app-icons/pixels.py again");
});
