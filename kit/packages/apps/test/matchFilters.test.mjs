// The filters of a file dialog. What a filter lets through is checked in Rust (crates/core/src/filters.rs); here,
// that names, filters and answers keep their places on the way, and what the call does when it is given up or
// misused. Linux, with the native module built with the checks' hooks, but for the first tests.
import { after, test } from "node:test";
import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { loadHost } from "@rouge-kit/react/platform";
import { MAX_NAMES, matchFilters } from "../src/index.ts";
import { readMatches } from "../src/matchFilters.ts";

const root = mkdtempSync(join(tmpdir(), "kit-filters-test-"));
mkdirSync(join(root, "mime"));
writeFileSync(join(root, "mime/globs2"), "50:x-kit/test:*.kit\n50:x-kit/other:*.other\n");
process.env.KIT_TEST_IMAGE_SHARE = root;

const kinds = (...kinds) => ({ kinds, patterns: [] });
const patterns = (...patterns) => ({ kinds: [], patterns });
/** For each name, the filters it fits, with "?" first for one whose kind is unknown. */
const ask = async (names, filters) => {
  const result = await matchFilters(names, filters);
  assert.equal(result.kind, "matched");
  return names.map((_, name) => [
    ...(result.matches.isUnknown(name) ? ["?"] : []),
    ...filters.map((_, filter) => filter).filter(filter => result.matches.fits(name, filter)),
  ]);
};

async function missing() {
  if (process.platform !== "linux") return "checked on Linux";
  try {
    if (!loadHost().matchFilters) return "the native module is older than the operation";
  } catch (error) {
    return `no native module: ${error.message}`;
  }
  const [found] = await ask(["a.kit"], [kinds("x-kit/test")]);
  return found.includes(0) ? undefined : "the native module was built without the checks' hooks";
}
const reason = await missing();
const options = { skip: process.env.CI && process.platform === "linux" ? false : (reason ?? false), timeout: 60_000 };
// Below what is waited for: Node cleans up as soon as the tests it knows of have ended.
after(() => rmSync(root, { recursive: true, force: true }));

test("bits are read by name and filter, and an index past the lists throws", () => {
  // Eight filters: two bytes a name.
  const matches = readMatches(Uint8Array.of(0b0000_0001, 1, 0b1000_0010, 0), { names: 2, filters: 8 });
  assert.deepEqual([matches.isUnknown(0), matches.isUnknown(1)], [true, false]);
  const fitting = name => Array.from({ length: 8 }, (_, filter) => filter).filter(filter => matches.fits(name, filter));
  assert.deepEqual([fitting(0), fitting(1)], [[7], [0, 6]]);
  for (const [name, filter] of [[2, 0], [-1, 0], [0.5, 0], [0, 8], [0, -1]]) {
    assert.throws(() => matches.fits(name, filter), RangeError);
  }
  assert.throws(() => matches.isUnknown(2), RangeError);
});

test("a mistake of the caller's rejects", async () => {
  await assert.rejects(matchFilters([1], []), TypeError);
  await assert.rejects(matchFilters(Array(MAX_NAMES + 1).fill("a"), []), RangeError);
  await assert.rejects(matchFilters([], Array(257).fill(kinds("a/b"))), RangeError);
  await assert.rejects(matchFilters([], [patterns(...Array(2049).fill("a"))]), RangeError);
  await assert.rejects(matchFilters([], [patterns("é".repeat(128))]), RangeError);
});

test("one given up before it began does not begin", async () => {
  assert.deepEqual(await matchFilters(["a.kit"], [kinds("x-kit/test")], { signal: AbortSignal.abort() }), { kind: "canceled" });
});

test("names, text or bytes, are answered in their order", options, async () => {
  assert.equal(reason, undefined);
  const names = ["a.kit", Buffer.from([0x63, 0xff, 0x2e, 0x6b, 0x69, 0x74]), "é.other", "", "what.ever"];
  const filters = [kinds("x-kit/*"), patterns("*.ever", "é*"), kinds("*/*"), kinds("x-kit/test")];
  assert.deepEqual(await ask(names, filters), [[0, 2, 3], [0, 2, 3], [0, 1, 2], ["?", 2], ["?", 1, 2]]);
  assert.deepEqual(await ask([], filters), []);
  assert.deepEqual(await ask(["a.kit"], []), [[]]);
});

test("the lists may change once the call is made", options, async () => {
  const names = ["a.kit", "b.other"];
  const filters = [kinds("x-kit/test")];
  const asked = matchFilters(names, filters);
  names.length = 0;
  filters.length = 0;
  const { matches } = await asked;
  assert.deepEqual([matches.fits(0, 0), matches.fits(1, 0)], [true, false]);
});

test("as many names and filters as a call takes", options, async () => {
  const names = Array.from({ length: MAX_NAMES }, (_, i) => `${i % 256}.kit`);
  const { matches } = await matchFilters(names, Array.from({ length: 256 }, (_, i) => patterns(`${i}.kit`)));
  for (const name of [0, 255, 256, 40_000, MAX_NAMES - 1]) {
    for (let filter = 0; filter < 256; filter++) {
      assert.equal(matches.fits(name, filter), filter === name % 256, `${name}, ${filter}`);
    }
  }
});

test("one given up answers at once", options, async () => {
  const controller = new AbortController();
  const names = Array(MAX_NAMES).fill(`${"a".repeat(200)}.kit`);
  const asked = matchFilters(names, [patterns(...Array.from({ length: 2000 }, (_, i) => `*a*b${i}*`))], { signal: controller.signal });
  const from = performance.now();
  setTimeout(() => controller.abort(), 20);
  assert.deepEqual(await asked, { kind: "canceled" });
  assert.ok(performance.now() - from < 2_000, `${performance.now() - from} ms`);
});

test("a name with a zero byte is refused", options, async () => {
  await assert.rejects(matchFilters(["a\0b"], []), /zero byte/);
});

test("without a database, every kind is unknown and patterns still match", options, async () => {
  process.env.KIT_TEST_IMAGE_SHARE = join(root, "nowhere");
  try {
    assert.deepEqual(await ask(["a.kit"], [kinds("x-kit/test"), patterns("*.kit"), kinds("*/*")]), [["?", 1, 2]]);
  } finally {
    process.env.KIT_TEST_IMAGE_SHARE = root;
  }
});
