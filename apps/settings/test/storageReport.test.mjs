import assert from "node:assert/strict";
import { test } from "node:test";
import { appStorage, storageReport } from "../src/storageReport.ts";

// T802's decimal GB example. All sizes and names are invented.
const GB = 1_000_000_000;
const account = { capacity: 314 * GB, free: 80 * GB, growth: 72 * GB, files: 170 * GB, appData: 64 * GB, reclaimableCache: 6 * GB };
const whole = value => ({ kind: "whole", value });
const partial = value => ({ kind: "partial", value, reason: "interrupted" });
const unavailable = { kind: "unavailable", reason: "cannot split" };
const group = copies => ({ inventory: whole(copies) });
const copy = (id, estimate, isStarting = true) => ({ id, reference: `app/${id}/aarch64/stable`, estimate, isStarting });
const samples = [
  ["Mail", 1, 3, 0, 0], ["Photo Editor", 4, 17, 2, 1], ["Browser", 1, 4, 1, 0],
  ["Music Player", 2, 14, 2, 0], ["Video Calls", 2, 5, 1, 0],
].map(([name, program, data, cache, temporary], index) => ({
  id: "org.example.App" + index, name, program: program * GB, data: data * GB, cache: cache * GB, temporary: temporary * GB,
}));
const report = {
  diskCapacity: 512 * GB, account, system: 24 * GB, reserve: 8 * GB, sharedRuntimes: 12 * GB,
  programs: { account: group(samples.map(app => copy(app.id, app.program))), image: group([]) },
  apps: whole({
    unmatched: 0,
    rows: [...samples.map(({ program, ...row }) => row), { id: "maps", name: "Trail Maps", bytes: 14 * GB }],
  }),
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
  assert.equal(result.programs.account.estimate, 10 * GB);
  assert.equal(result.account.appData, 64 * GB);
  assert.deepEqual(result.split, { active: 50 * GB, retained: 14 * GB, unmatched: 0 });
  assert.deepEqual(result.apps.map(row => row.bytes / GB), [20, 16, 14, 6, 5, 3]);
  assert.equal(result.apps[2].status, "retained");
  assert.equal("appTotals" in result, false);
  assert.equal("program" in result.apps[0], false);
});

test("rank by allocated size, retaining sparse files and repeated names without summing shared blocks", () => {
  const { files, fileCoverage } = storageReport(report);
  assert.deepEqual(fileCoverage, { kind: "whole" });
  assert.deepEqual(files.map(row => row.bytes / GB), [31, 28, 14, 9, 7, 3]);
  assert.equal(files[1].logicalSize, 120 * GB);
  assert.equal(files[0].name, files[2].name);
  assert.notEqual(files[0].id, files[2].id);
  const shared = report.files.map(file => ({ ...file, bytes: 80 * GB }));
  assert.equal(storageReport({ ...report, files: shared }).account.files, 170 * GB);
});

test("file coverage distinguishes an empty reading from partial, unavailable and rejected rows", () => {
  for (const [files, expected] of [
    [[], { kind: "whole" }],
    [whole([]), { kind: "whole" }],
    [partial([]), { kind: "partial", reason: "interrupted" }],
    [unavailable, unavailable],
    [undefined, { kind: "unavailable", reason: "not-known" }],
    [whole([{ ...report.files[0], bytes: -1 }]), { kind: "partial", reason: "invalid-rows" }],
  ]) {
    const result = storageReport({ ...report, files });
    assert.deepEqual(result.files, []);
    assert.deepEqual(result.fileCoverage, expected);
    assert.equal(result.account.files, account.files);
  }
});

test("file coverage excludes every ambiguous ID before validating sizes and keeps the other references", () => {
  const [large, duplicate, sparse, sameName, repeated] = report.files;
  const zero = { ...large, id: "zero", bytes: 0, logicalSize: 0 };
  const rows = [
    sameName, duplicate, zero, repeated, sparse, { ...duplicate, bytes: -1 }, large, repeated,
    { ...large, id: "oversize", bytes: account.capacity }, { ...large, id: "invalid", logicalSize: 0.5 },
  ];
  const baseline = storageReport(report);
  for (const [files, reason] of [
    [rows, "invalid-rows"], [whole(rows.toReversed()), "invalid-rows"], [partial(rows), "interrupted"],
  ]) {
    const input = { ...report, files };
    const before = structuredClone(input);
    const result = storageReport(input);
    assert.deepEqual(result.files, [large, sparse, sameName, zero]);
    for (const row of result.files) assert.ok(rows.includes(row));
    assert.deepEqual(result, { ...baseline, files: result.files, fileCoverage: { kind: "partial", reason } });
    assert.deepEqual(input, before);
  }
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
    ...report, apps: unavailable, others: undefined, sharedRuntimes: undefined, system: undefined, reserve: undefined,
    account: { ...account, growth: undefined, appData: undefined },
  });
  assert.equal(result.account.rest, 64 * GB);
  assert.deepEqual(result.account.parts.map(part => part.tone), ["files", "rest", "free"]);
  assert.equal(result.account.available, undefined);
  assert.equal(result.account.reclaimableCache, undefined);
  assert.equal(result.split, undefined);
  assert.equal(result.sharedRuntimes, undefined);
  assert.deepEqual(result.apps, []);
});

test("measured zero stays distinct from missing, impossible or imprecise readings", () => {
  const empty = storageReport({ ...report, apps: whole({ rows: [], unmatched: 0 }), files: [],
    programs: { account: group([]), image: group([]) }, account: {
      capacity: GB, free: GB, growth: 0, files: 0, appData: 0, reclaimableCache: 0,
    },
  });
  assert.equal(empty.account.used, 0);
  assert.equal(empty.account.available, GB);
  assert.equal(empty.account.reclaimableCache, 0);
  assert.deepEqual(empty.split, { active: 0, retained: 0, unmatched: 0 });
  assert.equal(empty.programs.account.estimate, 0);
  assert.equal(empty.programs.image.estimate, 0);
  for (const invalid of [undefined, NaN, Infinity, -1, 0.5, Number.MAX_SAFE_INTEGER + 1]) {
    assert.equal(storageReport({ ...report, diskCapacity: invalid }), undefined);
    assert.equal(storageReport({ ...report, account: { ...account, free: invalid } }).account, undefined);
    assert.equal(storageReport({ ...report, account: { ...account, growth: invalid } }).account.available, undefined);
  }
  for (const change of [{ capacity: 0 }, { capacity: 513 * GB }, { free: 315 * GB }, { appData: 64 * GB + 1 }]) {
    assert.equal(storageReport({ ...report, account: { ...account, ...change } }).account, undefined);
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
  assert.equal(conflict.split, undefined);
  assert.equal(conflict.account.reclaimableCache, undefined);
});

// T831. One app on the image and in the account. Its data is held once.
const id = "org.example.Painter";
const local = copy(id, 40);
const image = copy(id, 90, false);
const rows = [
  { id, name: "Painter", data: 20, cache: 8, temporary: 2 },
  { id: "org.example.Former", name: "Former", bytes: 25 },
];
const sample = {
  diskCapacity: 1000, sharedRuntimes: 12, files: [],
  account: { capacity: 500, free: 200, files: 120, appData: 70, reclaimableCache: 8 },
  apps: whole({ rows, unmatched: 15 }),
  programs: { account: group([local]), image: group([image]) },
};
const read = (account = sample.programs.account, image = sample.programs.image) =>
  storageReport({ ...sample, programs: { account, image } });

test("installed estimates never contribute to account data or per-app allocated bytes", () => {
  const mixed = storageReport({
    ...sample, account: { ...sample.account, appData: 55 }, apps: whole({ rows, unmatched: 0 }),
  });
  assert.deepEqual([mixed.appTotals?.total, mixed.apps[0].bytes], [undefined, 30]);
  assert.equal(mixed.programs.account.estimate, 40);
  assert.equal(mixed.programs.image.estimate, 90);
  assert.equal(mixed.account.appData, 55);
  assert.equal(mixed.account.reclaimableCache, 8);
  assert.deepEqual(mixed.split, { active: 30, retained: 25, unmatched: 0 });
});

test("a full reference per place distinguishes branches, architectures and same-size starting copies", () => {
  const beta = { ...local, reference: `app/${id}/aarch64/beta`, estimate: 46, isStarting: false };
  const alternate = { ...local, reference: `app/${id}/x86_64/stable`, estimate: 44, isStarting: false };
  const result = read(group([local, beta, alternate]));
  assert.equal(result.programs.account.estimate, 130);
  assert.equal(result.programs.image.estimate, 90);
  assert.deepEqual(result.apps.map(a => a.bytes), [30, 25]);
  assert.deepEqual(result.apps[0].start, { place: "account", reference: local.reference });
  assert.deepEqual(result.split, { active: 30, retained: 25, unmatched: 15 });
  assert.deepEqual(result.account.parts.map(part => part.bytes), [120, 70, 110, 200]);
  const switched = read(group([{ ...local, isStarting: false }, { ...beta, estimate: 40, isStarting: true }]));
  assert.deepEqual(switched.apps[0].start, { place: "account", reference: beta.reference });
  const alone = read(group([]), group([{ ...image, isStarting: true }]));
  assert.deepEqual(alone.apps[0].start, { place: "image", reference: image.reference });
  assert.equal(alone.programs.account.estimate, 0);
  assert.deepEqual(alone.account.parts, result.account.parts);
});

test("conflicting starts, missing starts and ambiguous references never choose a copy", () => {
  for (const result of [
    read(group([local]), group([{ ...image, isStarting: true }])),
    read(group([{ ...local, isStarting: false }])),
    read(group([{ ...local, reference: "" }])),
    read(group([local, { ...local, estimate: 50 }])),
    read(group([local, local]), group([{ ...image, isStarting: true }])),
  ]) {
    assert.equal(result.apps[0].start, undefined);
    assert.equal(result.apps[0].status, "unmatched");
    assert.equal(result.account.appData, 70);
    assert.equal(result.programs.image.estimate, 90);
  }
  const ambiguous = group([local, { ...local, estimate: 50 }]);
  assert.equal(read(ambiguous).programs.account.estimate, undefined);
  const given = read({ ...ambiguous, estimate: 90 });
  assert.equal(given.programs.account.estimate, 90);
  assert.deepEqual(given.programs.account.copies, []);
  assert.equal(given.split.retained, undefined);
});

test("partial inventory cannot establish retained data or a zero program estimate", () => {
  for (const inventory of [partial([]), unavailable]) {
    const result = read({ inventory });
    assert.equal(result.programs.account.estimate, undefined);
    assert.equal(result.programs.account.reason, inventory.reason);
    assert.equal(result.programs.image.estimate, 90);
    assert.deepEqual(result.split, { active: 0, retained: undefined, unmatched: 70 });
    assert.equal(result.account.reclaimableCache, undefined);
  }
  const localOnly = read({ inventory: partial([local]) });
  assert.deepEqual(localOnly.split, { active: 30, retained: undefined, unmatched: 40 });
  assert.equal(localOnly.programs.account.estimate, undefined);
  assert.equal(read(undefined, { inventory: partial([]) }).programs.account.estimate, 40);
  assert.deepEqual(read(group([]), group([])).split, { active: 0, retained: 55, unmatched: 15 });
  const retainedOnly = storageReport({
    ...sample, account: { ...sample.account, appData: 25 }, apps: whole({ rows: rows.slice(1), unmatched: 0 }),
    programs: { account: { inventory: partial([]) }, image: group([]) },
  });
  assert.equal(retainedOnly.programs.account.estimate, undefined);
  assert.deepEqual(retainedOnly.split, { active: 0, retained: undefined, unmatched: 25 });
});

test("an authoritative total survives absent, partial or contradictory details without guessed unmatched bytes", () => {
  for (const apps of [
    unavailable, partial({ rows, unmatched: 15 }), whole({ rows, unmatched: undefined }),
    whole({ rows, unmatched: 16 }), whole({ rows, unmatched: 0 }),
    whole({ rows: [rows[0], rows[0]], unmatched: 10 }),
    whole({ rows: [rows[0], { ...rows[1], bytes: undefined }], unmatched: 15 }),
  ]) {
    const result = storageReport({ ...sample, apps });
    assert.equal(result.account.appData, 70);
    assert.equal(result.account.rest, 110);
    assert.equal(result.split, undefined);
    assert.equal(result.account.reclaimableCache, undefined);
    assert.equal(result.detailReason, apps.reason);
  }
  const invalid = storageReport({
    ...sample, apps: whole({ rows: [{ ...rows[0], cache: undefined, bytes: 30 }, rows[1]], unmatched: 15 }),
  });
  assert.equal(invalid.split, undefined);
  assert.equal(invalid.apps.at(-1).bytes, undefined);
  const wholeOnly = read({ inventory: unavailable, estimate: 60 });
  assert.equal(wholeOnly.programs.account.estimate, 60);
  assert.equal(wholeOnly.programs.account.isComplete, false);
});

test("independent coverage preserves whole readings and never invents cache savings", () => {
  const missing = { kind: "partial", reason: "interrupted" };
  for (const [field, expected] of [["files", [70, 230, 200]], ["appData", [120, 180, 200]]]) {
    const result = storageReport({ ...sample, account: { ...sample.account, [field]: missing } });
    assert.equal(result.account[field], undefined);
    assert.deepEqual(result.account.parts.map(part => part.bytes), expected);
    assert.equal(result.programs.account.estimate, 40);
  }
  const absent = storageReport({ ...sample, account: undefined });
  assert.equal(absent.account, undefined);
  assert.equal(absent.programs.account.estimate, 40);
  assert.equal(absent.programs.image.estimate, 90);
  assert.equal(absent.sharedRuntimes, 12);
  for (const field of ["data", "cache", "temporary"]) {
    const apps = whole({ rows: [{ ...rows[0], [field]: missing }, rows[1]], unmatched: 15 });
    const result = storageReport({ ...sample, apps });
    assert.equal(result.apps.at(-1).bytes, undefined);
    assert.equal(result.split, undefined);
    assert.equal(result.account.reclaimableCache, undefined);
  }
  for (const reclaimableCache of [undefined, -1, 6 * GB + 1]) {
    assert.equal(storageReport({ ...report, account: { ...account, reclaimableCache } }).account.reclaimableCache, undefined);
  }
});

test("shared or program estimates can exceed disk capacity independently of allocated bytes", () => {
  for (const sharedRuntimes of [unavailable, 0, 1300]) {
    const programs = { ...sample.programs, account: group([{ ...local, estimate: 2000 }]) };
    const result = storageReport({ ...sample, programs, sharedRuntimes });
    assert.equal(result.sharedRuntimes, sharedRuntimes === unavailable ? undefined : sharedRuntimes);
    assert.equal(result.programs.account.estimate, 2000);
    assert.equal(result.account.free, 200);
    assert.equal(result.account.used, 300);
    assert.equal(result.account.reclaimableCache, undefined);
  }
  const overflow = read(group([copy(id, 2 ** 52), copy("org.example.Other", 2 ** 52)]));
  assert.equal(overflow.programs.account.estimate, undefined);
  assert.equal(overflow.programs.image.estimate, 90);
});

test("missing size, incomplete inventory and incomplete data are independent", () => {
  const missingSize = read(group([{ ...local, estimate: unavailable }]));
  assert.equal(missingSize.programs.account.estimate, undefined);
  assert.deepEqual(missingSize.split, { active: 30, retained: 25, unmatched: 15 });
  const unknownData = storageReport({ ...sample, account: { ...sample.account, appData: unavailable } });
  assert.equal(unknownData.account.appData, undefined);
  assert.equal(unknownData.split, undefined);
  assert.equal(unknownData.programs.account.estimate, 40);
  const noAccount = storageReport({ ...sample, account: { ...sample.account, free: undefined } });
  assert.equal(noAccount.account, undefined);
  assert.equal(noAccount.programs.image.estimate, 90);
  const partialZero = read({ inventory: partial([{ ...local, estimate: 0 }]) });
  assert.equal(partialZero.programs.account.estimate, undefined);
  assert.equal(partialZero.programs.account.copies[0].estimate, 0);
});

const reading = {
  account: { appData: 25, reclaimableCache: 3 },
  programs: { account: group([local]), image: group([image]) },
  apps: whole({ rows: [{ id, name: "Painter", data: 19, cache: 4, temporary: 2 }], unmatched: 0 }),
  sharedRuntimes: 10,
};

test("an independent app reading survives a missing or smaller disk reading", () => {
  const result = appStorage(reading);
  assert.equal(result.appData, 25);
  assert.equal(result.apps[0].bytes, 25);
  assert.equal(result.programs.account.estimate, 40);
  assert.equal(result.programs.image.estimate, 90);
  assert.equal(result.sharedRuntimes, 10);
  assert.equal(result.reclaimableCache, 3);
  assert.deepEqual(result.split, { active: 25, retained: 0, unmatched: 0 });
  const small = { ...sample, ...reading, account: { ...reading.account, capacity: 100, free: 80 } };
  assert.equal(storageReport(small).account.appData, undefined);
  assert.deepEqual(appStorage(small), result);
  assert.equal(appStorage(undefined), undefined);
});

test("only two complete inventories can establish that data was retained", () => {
  const removed = { ...reading, programs: { account: group([]), image: group([]) } };
  for (const place of ["account", "image"]) {
    const programs = { ...removed.programs, [place]: { inventory: partial([]) } };
    const uncertain = appStorage({ ...removed, programs });
    assert.equal(uncertain.apps[0].status, "unmatched");
    assert.equal(uncertain.split.retained, undefined);
    assert.equal(uncertain.reclaimableCache, undefined);
  }
  assert.deepEqual(appStorage(removed).split, { active: 0, retained: 25, unmatched: 0 });
  assert.deepEqual(appStorage(reading).split, { active: 25, retained: 0, unmatched: 0 });
});

test("unknown app measurements leave independent estimates intact and zero stays measurable", () => {
  const missing = appStorage({ ...reading, account: undefined, sharedRuntimes: unavailable });
  assert.equal(missing.appData, undefined);
  assert.equal(missing.apps[0].bytes, 25);
  assert.equal(missing.split, undefined);
  assert.equal(missing.sharedRuntimes, undefined);
  assert.equal(missing.programs.account.estimate, 40);
  const empty = appStorage({
    ...reading, account: { appData: 0, reclaimableCache: 0 },
    apps: whole({ rows: [], unmatched: 0 }), sharedRuntimes: 0,
  });
  assert.equal(empty.appData, 0);
  assert.equal(empty.sharedRuntimes, 0);
  assert.equal(empty.reclaimableCache, 0);
  assert.deepEqual(empty.split, { active: 0, retained: 0, unmatched: 0 });
  const incomplete = appStorage({ ...reading, apps: unavailable });
  assert.equal(incomplete.appData, 25);
  assert.equal(incomplete.detailReason, unavailable.reason);
  assert.equal(incomplete.reclaimableCache, undefined);
});
