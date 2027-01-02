import assert from "node:assert/strict";
import { createReadStream, createWriteStream } from "node:fs";
import { mkdir, mkdtemp, readFile, rename, rm, stat, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { pipeline } from "node:stream/promises";
import { test } from "node:test";
import { isMeasuringRate, TransferMeter } from "../src/transferProgress.ts";

function copy(meter, at, completedBytes, totalBytes, id = "a") {
  meter.observe({ id, phase: "copying", completedBytes, totalBytes }, at);
  return meter.snapshot(at).transfers.find(transfer => transfer.id === id);
}

test("discovery and unknown sizes allow no percentage, but a copy can still have a speed", () => {
  const meter = new TransferMeter();
  meter.observe({ id: "a", phase: "discovering", completedBytes: 0 }, 0);
  assert.equal(meter.snapshot(9_000).transfers[0].fraction, undefined);
  assert.equal(meter.snapshot(9_000).bytesPerSecond, undefined);
  assert.equal(copy(meter, 9_500, 20).bytesPerSecond, undefined);
  const unknown = copy(meter, 10_500, 60);
  assert.equal(unknown.fraction, undefined);
  assert.equal(unknown.bytesPerSecond, 40);
  assert.equal(copy(meter, 11_000, 60, 100).fraction, 0.6);
  const changed = copy(meter, 11_500, 120, 100);
  assert.equal(changed.completedBytes, 120);
  assert.equal(changed.totalBytes, undefined);
  assert.equal(changed.fraction, undefined);
  meter.observe({ id: "a", phase: "completed", completedBytes: 120, totalBytes: 150 }, 12_000);
  assert.equal(meter.snapshot(12_000).transfers[0].fraction, undefined);
});

test("a copy by items has its bar by items, no rate, and no share in the speed of the others", () => {
  const meter = new TransferMeter();
  copy(meter, 0, 0, 1_000, "written");
  copy(meter, 1_000, 100, 1_000, "written");
  // Shared data is not written: the count stays at nothing, and the total gets smaller.
  for (const [at, fraction, total] of [[0, 0, 900], [1_000, 0.4, 500], [2_000, 0.7, 100]]) {
    meter.observe({ id: "a", phase: "copying", completedBytes: 0, totalBytes: total, byItems: { fraction } }, at);
    const row = meter.get("a", at);
    assert.equal(row.fraction, fraction);
    assert.equal(row.bytesPerSecond, undefined);
    assert.equal(isMeasuringRate(row), false);
  }
  assert.equal(meter.snapshot(1_000).bytesPerSecond, 100);
  // Where the items could not all be counted there is no share to show.
  meter.observe({ id: "a", phase: "copying", completedBytes: 0, byItems: {} }, 3_000);
  assert.equal(meter.get("a", 3_000).fraction, undefined);
  meter.observe({ id: "a", phase: "finalizing", completedBytes: 0, byItems: { fraction: 1 } }, 3_500);
  assert.equal(meter.get("a", 3_500).fraction, undefined);
});

test("one entry per ID across views and one total only when every copy has a measurement", () => {
  const meter = new TransferMeter();
  copy(meter, 0, 0, 1_000);
  copy(meter, 1_000, 100, 1_000);
  copy(meter, 1_000, 100, 1_000);
  copy(meter, 1_000, 0, undefined, "b");
  const first = meter.snapshot(1_000);
  assert.equal(first.transfers.length, 2);
  assert.equal(first.transfers[0].bytesPerSecond, 100);
  assert.equal(first.bytesPerSecond, undefined);
  copy(meter, 2_000, 200, 1_000);
  copy(meter, 2_000, 40, undefined, "b");
  const all = meter.snapshot(2_000);
  assert.deepEqual(all.transfers.map(row => row.bytesPerSecond), [100, 40]);
  assert.equal(all.bytesPerSecond, 140);
  assert.deepEqual(meter.snapshot(2_000), all);
  assert.equal(first.transfers[0].completedBytes, 100);
  meter.observe({ id: "b", phase: "conflict", completedBytes: 40 }, 2_000);
  assert.equal(meter.snapshot(2_000).bytesPerSecond, 100);
  assert.equal(copy(meter, 3_000, 40, 80, "b").bytesPerSecond, undefined);
  assert.equal(copy(meter, 4_000, 60, 80, "b").bytesPerSecond, 20);
  meter.remove("a");
  assert.equal(meter.snapshot(4_000).bytesPerSecond, 20);
  meter.remove("b");
  assert.deepEqual(meter.snapshot(4_000), { transfers: [], bytesPerSecond: undefined });
});

test("a burst drains from the recent rate, even when no more events arrive", () => {
  const meter = new TransferMeter();
  copy(meter, 0, 0);
  assert.equal(meter.snapshot(1_999).bytesPerSecond, undefined);
  assert.equal(meter.snapshot(2_000).bytesPerSecond, 0);
  copy(meter, 2_000, 0);
  copy(meter, 2_500, 1_000);
  copy(meter, 2_500, 2_000);
  assert.equal(meter.snapshot(3_000).bytesPerSecond, 1_000);
  assert.equal(meter.snapshot(4_000).bytesPerSecond, 1_000);
  assert.equal(meter.snapshot(4_250).bytesPerSecond, 500);
  assert.equal(meter.snapshot(4_500).bytesPerSecond, 0);
  assert.equal(copy(meter, 5_000, 2_050).bytesPerSecond, 20);
});

test("a burst after a stall counts the bytes written since the first new report", () => {
  for (const gap of [1, 50, 99, 100, 101]) {
    const meter = new TransferMeter();
    copy(meter, 0, 0);
    copy(meter, 1_000, 1_000);
    assert.equal(meter.snapshot(10_999).bytesPerSecond, 0);
    assert.equal(copy(meter, 11_000, 1_001).bytesPerSecond, 0.1);
    copy(meter, 11_000 + gap, 2_001);
    // Both reports are inside these two-second windows. At the start
    // of each window the cumulative count was between 1,000 and 1,001.
    for (const at of [11_000 + gap, 12_000, 13_000]) {
      const rate = meter.snapshot(at).bytesPerSecond;
      assert.ok(rate >= 500 && rate <= 500.5, `${gap} ms apart at ${at} ms: ${rate} B/s`);
    }
    assert.equal(meter.snapshot(13_000 + gap).bytesPerSecond, 0);
  }
});

test("frequent reports count all writes and forget the old rate", () => {
  const meter = new TransferMeter();
  copy(meter, 0, 0);
  copy(meter, 1, 1_000_000);
  for (let i = 1; i <= 50_000; i++) {
    meter.observe({ id: "a", phase: "copying", completedBytes: 1_000_000 + i }, 1 + i / 10);
  }
  assert.equal(meter.snapshot(5_001).transfers[0].completedBytes, 1_050_000);
  assert.equal(meter.snapshot(5_001).bytesPerSecond, 10_000);
});

test("equal, invalid or backward timestamps and regressing counts cannot invent speed", () => {
  const meter = new TransferMeter();
  copy(meter, 100, 0);
  assert.equal(copy(meter, 100, 100).bytesPerSecond, undefined);
  copy(meter, 99, 200);
  copy(meter, NaN, 200);
  copy(meter, Infinity, 200);
  for (const count of [-1, 3, NaN, Infinity, Number.MAX_SAFE_INTEGER + 1]) {
    copy(meter, 200, count);
  }
  for (const now of [99, NaN, Infinity]) {
    assert.equal(meter.snapshot(now).bytesPerSecond, undefined);
  }
  assert.equal(meter.snapshot(600).bytesPerSecond, undefined);
  assert.equal(copy(meter, 1_100, 250).bytesPerSecond, 150);
});

test("a view cannot turn two closely spaced samples into a rate", () => {
  const meter = new TransferMeter();
  const step = 16 << 20;
  copy(meter, 99.99, 0);
  copy(meter, 100.01, step);
  assert.equal(copy(meter, 103, 2 * step).bytesPerSecond, undefined);
  assert.equal(copy(meter, 600, 3 * step).bytesPerSecond, undefined);
  assert.equal(meter.snapshot(2_200).bytesPerSecond, undefined);
  assert.equal(meter.snapshot(2_600).bytesPerSecond, 0);
  assert.equal(copy(meter, 4_600, 4 * step).bytesPerSecond, step / 4);
});

test("the last write is distinct from finalizing, successful completion and failure", () => {
  for (const phase of ["completed", "failed", "canceled"]) {
    const meter = new TransferMeter();
    copy(meter, 0, 0, 100);
    const last = copy(meter, 1_000, 100, 100);
    assert.equal(last.phase, "copying");
    assert.equal(last.fraction, 1);
    assert.equal(last.bytesPerSecond, 100);
    meter.observe({ ...last, phase: "finalizing" }, 1_000);
    const finishing = copy(meter, 1_050, 100, 100);
    assert.equal(finishing.phase, "finalizing");
    assert.equal(finishing.bytesPerSecond, undefined);
    assert.equal(finishing.fraction, undefined);
    meter.observe({ ...last, phase }, 1_100);
    const result = copy(meter, 1_150, 100, 100);
    assert.equal(result.phase, phase);
    assert.equal(result.fraction, phase === "completed" ? 1 : undefined);
    assert.equal(result.bytesPerSecond, undefined);
    assert.equal(meter.snapshot(1_150).bytesPerSecond, undefined);
  }
});

test("empty files have no byte fraction and never look stalled", () => {
  const meter = new TransferMeter();
  copy(meter, 0, 0, 0);
  for (const phase of ["copying", "finalizing", "completed"]) {
    meter.observe({ id: "a", phase, completedBytes: 0, totalBytes: 0 }, 3_000);
    const row = meter.snapshot(6_000).transfers[0];
    assert.equal(row.fraction, undefined);
    assert.equal(row.bytesPerSecond, undefined);
  }
});

// The streams and rename below touch only generated fixtures. The production
// operation and its filesystem guarantees belong to Kit (T800).
async function fixture(t) {
  const build = new URL("../../../build/", import.meta.url);
  await mkdir(build, { recursive: true });
  const root = await mkdtemp(new URL("files-transfer-", build));
  t.after(() => rm(root, { recursive: true, force: true }));
  const source = join(root, "generated");
  const target = join(root, "target");
  const data = Buffer.alloc(512 * 1024 + 37, 0x4b);
  await writeFile(source, data);
  return { source, target, data };
}

for (const scenario of ["success", "cancel", "existing target", "missing source"]) {
  test(`local copy reports written bytes on ${scenario}`, async t => {
    const { source, target, data } = await fixture(t);
    const meter = new TransferMeter();
    const id = "copy";
    meter.observe({ id, phase: "discovering", completedBytes: 0 }, 0);
    const { size: totalBytes } = await stat(source);
    if (scenario === "existing target") {
      await writeFile(target, "keep");
    }
    if (scenario === "missing source") {
      await rm(source);
    }

    const controller = new AbortController();
    const reader = createReadStream(source, { highWaterMark: 64 * 1024 });
    // Force backpressure after each chunk. Sample only successful writes.
    const writer = createWriteStream(target, { flags: "wx", highWaterMark: 1 });
    // Real writes can finish before a rate exists. Space the samples
    // on a controlled clock so even fast disks exercise the calculation.
    let at = 0;
    function observe(phase) {
      at += 200;
      meter.observe({ id, phase, completedBytes: writer.bytesWritten, totalBytes }, at);
      return meter.snapshot(at).transfers[0];
    }

    let lastWrite;
    observe("copying");
    writer.on("drain", () => {
      observe("copying");
      if (scenario === "cancel") {
        controller.abort();
      }
    });
    writer.on("finish", () => {
      lastWrite = observe("copying");
      observe("finalizing");
    });
    const result = await pipeline(reader, writer, { signal: controller.signal }).then(
      () => observe("completed"),
      error => {
        if (error.code === "ABORT_ERR") {
          return observe("canceled");
        }
        if (error.code === "EEXIST") {
          return observe("conflict");
        }
        assert.equal(error.code, "ENOENT");
        return observe("failed");
      },
    );

    assert.equal(result.bytesPerSecond, undefined);
    assert.equal(result.completedBytes, writer.bytesWritten);
    if (scenario !== "missing source") {
      assert.deepEqual(await readFile(source), data);
    }
    if (scenario === "success") {
      assert.equal(result.phase, "completed");
      assert.equal(result.completedBytes, data.length);
      assert.deepEqual(await readFile(target), data);
      assert.equal(lastWrite.completedBytes, data.length);
      assert.ok(lastWrite.bytesPerSecond > 0 && Number.isFinite(lastWrite.bytesPerSecond));
      t.diagnostic(`${data.length} bytes reported at ${Math.round(lastWrite.bytesPerSecond)} B/s on the controlled clock before finalizing`);
    } else if (scenario === "cancel") {
      assert.equal(result.phase, "canceled");
      assert.ok(result.completedBytes > 0 && result.completedBytes < data.length);
      assert.equal((await stat(target)).size, result.completedBytes);
    } else {
      assert.equal(result.completedBytes, 0);
      assert.equal(result.phase, scenario === "existing target" ? "conflict" : "failed");
      if (scenario === "existing target") {
        assert.equal(await readFile(target, "utf8"), "keep");
      }
    }
  });
}

test("a local rename moves the same file with no byte progress or speed", async t => {
  const { source, target, data } = await fixture(t);
  const meter = new TransferMeter();
  const before = await stat(source, { bigint: true });
  meter.observe({ id: "move", phase: "renaming", completedBytes: 0 });
  const moving = meter.snapshot().transfers[0];
  const start = performance.now();
  await rename(source, target);
  const elapsed = performance.now() - start;
  meter.observe({ id: "move", phase: "completed", completedBytes: 0 });
  const after = await stat(target, { bigint: true });
  assert.equal(after.dev, before.dev);
  assert.equal(after.ino, before.ino);
  assert.deepEqual(await readFile(target), data);
  await assert.rejects(stat(source), { code: "ENOENT" });
  for (const row of [moving, meter.snapshot().transfers[0]]) {
    assert.equal(row.completedBytes, 0);
    assert.equal(row.totalBytes, undefined);
    assert.equal(row.fraction, undefined);
    assert.equal(row.bytesPerSecond, undefined);
  }
  t.diagnostic(`Renamed ${data.length} byte file in ${elapsed.toFixed(3)} ms`);
});
