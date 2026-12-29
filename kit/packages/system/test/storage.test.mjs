// The storage report as an app gets it (src/sources.ts), with a stand-in helper (fakeHelper.mjs):
// each report replaces the one before it whole, a figure is never filled in, and with no helper to
// ask there is no reading. What the helper makes of the service's file is desktop/system/tests/storage.py's.
import { after, test } from "node:test";
import assert from "node:assert/strict";
import { cpSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { setTimeout as sleep } from "node:timers/promises";

const here = dirname(fileURLToPath(import.meta.url));
const dir = mkdtempSync(join(tmpdir(), "kit-storage-test-"));
after(() => rmSync(dir, { recursive: true, force: true }));
process.env.KIT_SYSTEM_HELPER = join(here, "fakeHelper.mjs");
process.env.FAKE_HELPER_PLAN = join(dir, "plan.json");
process.env.FAKE_HELPER_LOG = join(dir, "log.txt");
writeFileSync(process.env.FAKE_HELPER_LOG, "");
const ends = () => readFileSync(process.env.FAKE_HELPER_LOG, "utf8").split("storage ended\n").length;

const whole = (bytes) => ({ kind: "whole", bytes });
const figures = { capacity: whole(1000), used: whole(100), free: whole(200), shared: whole(300), others: whole(150), system: whole(200), kept: whole(50) };
const admin = { view: "admin", ...figures, accounts: [{ key: "a", user: "marked-bob", holds: whole(100) }, { key: "b", holds: { kind: "missing", reason: "busy" } }] };
const own = { view: "own", ...figures, others: { kind: "partial", bytes: 0, reason: "busy" }, system: { kind: "missing" } };
const line = (value) => ({ source: "storage.report", state: "value", value });
const first = { protocol: 1, family: "storage" };

const { current, watch } = await import("../src/family.ts");
const { storage } = await import("../src/sources.ts");

/** Every value a subscriber is told, from a helper that writes `lines`. */
async function told(lines, count, source = storage.report) {
  writeFileSync(process.env.FAKE_HELPER_PLAN, JSON.stringify({ storage: { lines: [first, ...lines], then: "wait" } }));
  const before = ends();
  const values = [];
  const stop = watch(source, () => values.push(current(source)));
  const end = Date.now() + 60_000;
  while (values.length < count && Date.now() < end) await sleep(10);
  stop();
  // Its helper has gone before the next one's plan is written, and before the folder is removed.
  while (ends() === before && Date.now() < end) await sleep(10);
  return values;
}

test("a report replaces the one before it: no account's line outlives the role", async () => {
  const [before, after] = await told([line(admin), line(own)], 2);
  assert.deepEqual(before.value.accounts, [
    { key: "a", user: "marked-bob", holds: whole(100) },
    { key: "b", user: undefined, holds: { kind: "missing", reason: "busy" } },
  ]);
  assert.equal(after.value.view, "own");
  assert.equal(after.value.accounts, undefined);
  assert.ok(!JSON.stringify(after).includes("marked"));
});

test("the three states of a figure, and none read as 0", async () => {
  const [{ value }] = await told([line(own)], 1);
  assert.deepEqual(value.capacity, whole(1000));
  assert.deepEqual(value.others, { kind: "partial", bytes: 0, reason: "busy" });
  assert.deepEqual(value.system, { kind: "missing", reason: "not-known" });
  const [{ value: bare }] = await told([line({ view: "own" })], 1);
  assert.deepEqual(bare.used, { kind: "missing", reason: "not-known" });
});

test("no reading is noService, and what was told is dropped", async () => {
  const [, gone] = await told([line(admin), { source: "storage.report", state: "noService" }], 2);
  assert.deepEqual(gone, { kind: "noService" });
});

test("with no helper to ask, as on a Mac, there is no reading, at each new watch", async () => {
  // A copy of the package, far from any build of the helper.
  const copy = join(dir, "packages/system/src");
  cpSync(join(here, "../src"), copy, { recursive: true });
  const family = await import(join(copy, "family.ts"));
  const { storage: its } = await import(join(copy, "sources.ts"));
  const env = { helper: process.env.KIT_SYSTEM_HELPER, addon: process.env.KIT_ADDON };
  delete process.env.KIT_SYSTEM_HELPER;
  delete process.env.KIT_ADDON;
  try {
    for (const _ of [1, 2]) {
      const stop = family.watch(its.report, () => {});
      assert.deepEqual(family.current(its.report), { kind: "noService" });
      stop();
    }
  } finally {
    process.env.KIT_SYSTEM_HELPER = env.helper;
    if (env.addon !== undefined) process.env.KIT_ADDON = env.addon;
  }
});
