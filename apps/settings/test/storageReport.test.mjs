import assert from "node:assert/strict";
import { test } from "node:test";
import { storageReport } from "../src/storageReport.ts";

// T802's decimal GB example. All sizes and names are invented.
const GB = 1_000_000_000;
const account = { capacity: 314 * GB, free: 80 * GB, growth: 72 * GB, files: 170 * GB, appData: 64 * GB, reclaimableCache: 6 * GB };
const report = {
  diskCapacity: 512 * GB, account, system: 24 * GB, reserve: 8 * GB, sharedRuntimes: 12 * GB,
  apps: [
    ["Mail", 1, 3, 0, 0], ["Photo Editor", 4, 17, 2, 1], ["Browser", 1, 4, 1, 0],
    ["Music Player", 2, 14, 2, 0], ["Video Calls", 2, 5, 1, 0],
  ].map(([name, program, data, cache, temporary]) => ({
    kind: "app", id: name, name, isInstalled: true, program: program * GB, data: data * GB, cache: cache * GB, temporary: temporary * GB,
  })).concat({ kind: "app", id: "maps", name: "Trail Maps", isInstalled: false, retained: 14 * GB }),
  files: [
    ["Movies", "Coastal walk.mov", 31, 31], ["Downloads", "Garden renders.zip", 9, 9],
    ["Projects/Virtual machines", "Test machine.img", 28, 120], ["Movies/Exports", "Coastal walk.mov", 14, 14],
    ["Documents/Audio", "Field recordings.zip", 7, 7], ["Documents/Archive", "Book scans.zip", 3, 3],
  ].map(([folder, name, disk, size]) => ({ kind: "file", id: folder, folder, name, bytes: disk * GB, logicalSize: size * GB })),
  others: { total: 60 * GB, accounts: [
    { id: "a", label: "A", bytes: 18 * GB }, { id: "b", label: "B", bytes: 42 * GB },
  ] },
};

test("divide only the account even if the disk has assigned every byte", () => {
  const input = { ...report, diskUsed: report.diskCapacity, diskFree: 0 };
  const before = structuredClone(input);
  const result = storageReport(input);
  assert.deepEqual(input, before);
  assert.deepEqual(result.account, {
    ...account, available: 152 * GB, used: 234 * GB, rest: 0,
    parts: [{ tone: "files", bytes: 170 * GB }, { tone: "apps", bytes: 64 * GB }, { tone: "free", bytes: 80 * GB }],
  });
  assert.equal("diskUsed" in result, false);
  assert.equal("diskFree" in result, false);
  assert.equal(result.sharedRuntimes, 12 * GB);
  assert.deepEqual(result.appTotals, { programs: 10 * GB, data: 64 * GB, total: 74 * GB });
  assert.deepEqual(result.apps.map(row => row.bytes / GB), [24, 18, 14, 8, 6, 4]);
  assert.equal(result.apps[0].privateBytes, 20 * GB);
  assert.equal(result.apps[2].isInstalled, false);
  assert.equal(result.apps[2].privateBytes, 14 * GB);
});

test("rank by allocated size, retaining sparse files and repeated names without summing shared blocks", () => {
  const { files } = storageReport(report);
  assert.deepEqual(files.map(row => row.bytes / GB), [31, 28, 14, 9, 7, 3]);
  assert.equal(files[1].logicalSize, 120 * GB);
  assert.equal(files[0].name, files[2].name);
  assert.notEqual(files[0].id, files[2].id);
  const shared = report.files.map(file => ({ ...file, bytes: 80 * GB }));
  assert.equal(storageReport({ ...report, files: shared }).account.files, 170 * GB);
});

test("show only supplied account totals and reject contradictory or duplicate accounts", () => {
  const { total, accounts } = report.others;
  assert.deepEqual(storageReport(report).others.accounts, accounts.toReversed());
  const combined = { total, accounts: undefined };
  assert.deepEqual(storageReport({ ...report, others: combined }).others, combined);
  for (const others of [undefined, { total: 0, accounts }, { total, accounts: [accounts[0], accounts[0]] }]) {
    assert.equal(storageReport({ ...report, others }).others, undefined);
  }
});

test("leave missing categories unattributed and avoid invented savings or growth", () => {
  const result = storageReport({
    ...report, apps: undefined, others: undefined, sharedRuntimes: undefined, system: undefined, reserve: undefined,
    account: { ...account, growth: undefined, appData: undefined },
  });
  assert.equal(result.account.rest, 64 * GB);
  assert.deepEqual(result.account.parts.map(part => part.tone), ["files", "rest", "free"]);
  assert.equal(result.account.available, undefined);
  assert.equal(result.account.reclaimableCache, undefined);
  assert.equal(result.appTotals, undefined);
  assert.equal(result.sharedRuntimes, undefined);
  assert.deepEqual(result.apps, []);
});

test("incomplete app rows, duplicate IDs and conflicting cache estimates cannot inflate totals", () => {
  const [first, ...rest] = report.apps;
  for (const field of ["program", "data", "cache", "temporary"]) {
    const result = storageReport({ ...report, apps: [{ ...first, [field]: undefined, bytes: 12 * GB }, ...rest] });
    assert.equal(result.apps.at(-1).bytes, undefined);
    assert.equal(result.appTotals, undefined);
    assert.equal(result.account.reclaimableCache, undefined);
  }
  for (const apps of [rest, [first, ...report.apps], [{ ...rest.at(-1), retained: undefined }]]) {
    const result = storageReport({ ...report, apps });
    assert.equal(result.appTotals, undefined);
    assert.equal(result.account.reclaimableCache, undefined);
  }
  for (const reclaimableCache of [undefined, -1, 6 * GB + 1]) {
    assert.equal(storageReport({ ...report, account: { ...account, reclaimableCache } }).account.reclaimableCache, undefined);
  }
});

test("measured zero stays distinct from missing, impossible or imprecise readings", () => {
  const empty = storageReport({ ...report, apps: [], files: [], account: {
    capacity: GB, free: GB, growth: 0, files: 0, appData: 0, reclaimableCache: 0,
  } });
  assert.equal(empty.account.used, 0);
  assert.equal(empty.account.available, GB);
  assert.equal(empty.account.reclaimableCache, 0);
  assert.deepEqual(empty.appTotals, { programs: 0, data: 0, total: 0 });
  for (const invalid of [undefined, NaN, Infinity, -1, 0.5, Number.MAX_SAFE_INTEGER + 1]) {
    assert.equal(storageReport({ ...report, diskCapacity: invalid }), undefined);
    assert.equal(storageReport({ ...report, account: { ...account, free: invalid } }), undefined);
    assert.equal(storageReport({ ...report, account: { ...account, growth: invalid } }).account.available, undefined);
  }
  for (const change of [{ capacity: 0 }, { capacity: 513 * GB }, { free: 315 * GB }, { appData: 64 * GB + 1 }]) {
    assert.equal(storageReport({ ...report, account: { ...account, ...change } }), undefined);
  }
  assert.equal(storageReport({ ...report, account: { ...account, growth: 199 * GB } }).account.available, undefined);
});

test("do not use a guessed inventory or classify a missing measurement as a free byte", () => {
  assert.equal(storageReport(undefined), undefined);
  const [first] = report.files;
  const bad = storageReport({
    ...report, sharedRuntimes: -1, reserve: Infinity, system: Number.MAX_SAFE_INTEGER,
    files: [{ ...first, bytes: undefined }], account: { ...account, files: undefined },
  });
  assert.equal(bad.account.rest, 170 * GB);
  assert.equal(bad.account.free, account.free);
  assert.equal(bad.sharedRuntimes, undefined);
  assert.equal(bad.reserve, undefined);
  assert.equal(bad.system, undefined);
  assert.deepEqual(bad.files, []);
  const conflict = storageReport({ ...report, account: { ...account, appData: 63 * GB } });
  assert.equal(conflict.appTotals, undefined);
  assert.equal(conflict.account.reclaimableCache, undefined);
  const overflow = storageReport({
    ...report, diskCapacity: Number.MAX_SAFE_INTEGER,
    apps: report.apps.map(app => app.isInstalled ? { ...app, program: 2 ** 52 } : app),
  });
  assert.equal(overflow.appTotals, undefined);
  assert.equal(overflow.account.reclaimableCache, undefined);
});

test("installed estimates across versions can exceed disk capacity without changing account figures", () => {
  const result = storageReport({
    ...report, sharedRuntimes: 530 * GB,
    apps: report.apps.map(app => app.isInstalled ? { ...app, program: 100 * GB } : app),
  });
  assert.equal(result.appTotals.total, 564 * GB);
  assert.equal(result.sharedRuntimes, 530 * GB);
  assert.equal(result.account.used, 234 * GB);
  assert.equal(result.account.reclaimableCache, 6 * GB);
});

test("an unmeasured shared runtime size stays absent without affecting complete app measurements", () => {
  const result = storageReport({ ...report, sharedRuntimes: undefined });
  assert.equal(result.sharedRuntimes, undefined);
  assert.equal(result.account.appData, 64 * GB);
  assert.equal(result.appTotals.total, 74 * GB);
  assert.equal(storageReport({ ...report, sharedRuntimes: 0 }).sharedRuntimes, 0);
});
