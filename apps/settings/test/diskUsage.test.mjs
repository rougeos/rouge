import assert from "node:assert/strict";
import { test } from "node:test";
import { diskUsage } from "../src/diskUsage.ts";

const whole = bytes => ({ kind: "whole", bytes });
const partial = bytes => ({ kind: "partial", bytes, reason: "busy" });
const missing = { kind: "missing", reason: "not-read" };
const MiB = 1024 * 1024;
const full = {
  view: "own", capacity: whole(4096 * MiB), used: whole(1024 * MiB), free: whole(0),
  shared: whole(256 * MiB), others: whole(1792 * MiB), system: whole(1024 * MiB),
  kept: whole(0), accounts: undefined,
};
const unowned = {
  view: "admin", capacity: full.capacity, used: whole(896 * MiB), free: whole(128 * MiB),
  shared: whole(0), others: whole(1024 * MiB), system: whole(1920 * MiB), kept: whole(128 * MiB),
  accounts: ["a", "b"].map(key => ({ key, user: undefined, holds: whole(512 * MiB) })),
};
const complete = { isComplete: true, unmeasured: 0 };

test("an assigned disk can offer space to share without a single byte writable now", () => {
  const result = diskUsage(full);
  assert.equal(result.writableNow, 0);
  assert.equal(result.upTo, 256 * MiB);
  assert.deepEqual(result.used, full.used);
  assert.deepEqual(result.partition, complete);
});

test("two splits of the same unused space have different writable amounts", () => {
  const unused = 489449717760;
  for (const shared of [0, MiB]) {
    const result = diskUsage({
      view: "own", capacity: whole(511101108224), used: whole(2289434624), free: whole(unused - shared),
      shared: whole(shared), others: whole(4311744512), system: whole(10755244032),
      kept: whole(4294967296), accounts: undefined,
    });
    assert.equal(result.writableNow, unused - shared);
    assert.equal(result.upTo, unused);
    assert.deepEqual(result.partition, complete);
  }
});

test("unowned folders keep distinct keys and no detail survives a replacement at the same total", () => {
  const first = diskUsage(unowned);
  assert.deepEqual(first.accounts.map(row => row.key), ["a", "b"]);
  assert.deepEqual(first.partition, complete);
  const accounts = [{ key: "c", user: "Example", holds: unowned.others }];
  const next = diskUsage({ ...unowned, accounts });
  assert.deepEqual(next.accounts, accounts);
  const own = diskUsage({ ...unowned, view: "own", accounts: undefined });
  assert.deepEqual(own.others, next.others);
  assert.equal(own.accounts, undefined);
  assert.equal(JSON.stringify(own).includes("Example"), false);
  assert.deepEqual(diskUsage({ ...unowned, view: "own", accounts }), own);
  assert.equal(diskUsage(undefined), undefined);
});

test("a busy folder leaves a gap separate from system, even with a partial zero shared", () => {
  const accounts = [unowned.accounts[0], { key: "b", user: "Example", holds: { kind: "missing", reason: "busy" } }];
  const result = diskUsage({
    ...unowned, shared: partial(0), others: partial(512 * MiB), accounts,
    system: whole(1536 * MiB), kept: whole(512 * MiB),
  });
  assert.deepEqual(result.accounts, accounts);
  assert.deepEqual(result.others, partial(512 * MiB));
  assert.deepEqual(result.shared, partial(0));
  assert.deepEqual(result.partition, { isComplete: false, unmeasured: 512 * MiB });
  assert.equal(result.system.bytes, 1536 * MiB);
  assert.equal(result.writableNow, 128 * MiB);
  assert.equal(result.upTo, undefined);
});

test("empty, partly measured zero, all missing and unreadable lists differ even at zero remaining", () => {
  const a = { key: "a", user: undefined, holds: missing };
  const b = { key: "b", user: "Example", holds: whole(0) };
  for (const [others, accounts] of [
    [whole(0), []], [partial(0), [a, b]], [partial(0), [{ ...b, holds: partial(0) }]],
    [missing, [a]], [missing, undefined],
  ]) {
    const result = diskUsage({ ...unowned, system: whole(2944 * MiB), others, accounts });
    assert.deepEqual(result.others, others);
    assert.deepEqual(result.accounts, accounts);
    assert.deepEqual(result.partition, { isComplete: others.kind === "whole", unmeasured: 0 });
  }
});

test("unavailable capacity and account readings leave independent figures usable", () => {
  const unknown = { kind: "missing", reason: "not-known" };
  const result = diskUsage({ ...unowned, capacity: unknown });
  assert.deepEqual(result.capacity, unknown);
  assert.equal(result.partition, undefined);
  assert.equal(result.writableNow, 128 * MiB);
  assert.equal(result.upTo, 128 * MiB);
  for (const free of [missing, partial(0)]) {
    const busy = diskUsage({ ...full, used: missing, free });
    assert.equal(busy.writableNow, undefined);
    assert.equal(busy.upTo, undefined);
    assert.deepEqual(busy.shared, full.shared);
    assert.deepEqual(busy.partition, { isComplete: false, unmeasured: 1024 * MiB });
  }
});

test("do not invent a gap on a whole undercount or a partition on an overcount", () => {
  for (const system of [whole(full.system.bytes - 1), whole(full.system.bytes + 1), partial(full.system.bytes + 1)]) {
    const result = diskUsage({ ...full, system });
    assert.equal(result.partition, undefined);
    assert.deepEqual(result.system, system);
    assert.equal(result.writableNow, 0);
  }
});

test("detail cannot contradict the reported amount or make partial zero out of no measurement", () => {
  const accounts = [{ key: "c", user: undefined, holds: missing }];
  assert.equal(diskUsage({ ...unowned, others: partial(0), accounts }).accounts, undefined);
  assert.equal(diskUsage({ ...unowned, others: partial(unowned.others.bytes) }).accounts, undefined);
  assert.equal(diskUsage({ ...unowned, others: whole(unowned.others.bytes - 1) }).accounts, undefined);
});

test("free plus shared cannot exceed a known disk size", () => {
  const large = diskUsage({ ...unowned, shared: full.capacity });
  assert.equal(large.writableNow, 128 * MiB);
  assert.equal(large.upTo, undefined);
  assert.equal(large.partition, undefined);
  const small = diskUsage({ ...unowned, capacity: whole(1) });
  assert.equal(small.writableNow, undefined);
  assert.equal(small.upTo, undefined);
});

test("individually exact figures can overflow when combined", () => {
  const limit = Number.MAX_SAFE_INTEGER;
  const large = {
    ...full, capacity: whole(limit), used: whole(0), others: whole(0), system: whole(0),
    free: whole(limit - 1), shared: whole(1),
  };
  assert.deepEqual(diskUsage(large).partition, complete);
  assert.equal(diskUsage(large).upTo, limit);
  const result = diskUsage({ ...large, shared: whole(2) });
  assert.equal(result.partition, undefined);
  assert.equal(result.upTo, undefined);
  assert.equal(result.writableNow, limit - 1);
  const unknown = diskUsage({ ...large, capacity: missing, shared: whole(2) });
  assert.equal(unknown.upTo, undefined);
  const accounts = unowned.accounts.map(row => ({ ...row, holds: whole(limit) }));
  assert.equal(diskUsage({ ...unowned, others: whole(limit), accounts }).accounts, undefined);
});
