// A checkout proof of T2067's launch rules, independent of the app and the service.
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { mkdtemp, open, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { after, test } from "node:test";
import { fileURLToPath } from "node:url";
import { gzipSync } from "node:zlib";

const reader = fileURLToPath(new URL("../target/release/catalog-reader", import.meta.url));
const scratch = await mkdtemp(new URL("../target/trial-", import.meta.url));
after(() => rm(scratch, { recursive: true, force: true }));

const bundle = '<bundle type="flatpak">app/org.example.Maps/x86_64/stable</bundle>';
const component = `<component type="desktop-application">
  <name>Maps &amp; Hikes</name><name xml:lang="fr">Cartes</name>
  <summary><![CDATA[Plan a trip]]></summary>
  ${bundle}<bundle type="flatpak">app/org.example.Maps/x86_64/beta</bundle>
</component>`;
const sample = gzipSync(`<components>${component}<component type="generic">${bundle}</component></components>`);

// No rows become visible until both the stream and the process have ended.
function complete(bytes) {
  const lines = new TextDecoder("utf-8", { fatal: true }).decode(bytes).split("\n");
  assert.equal(lines.pop(), "");
  const counts = JSON.parse(lines.pop());
  assert.ok(Number.isSafeInteger(counts.components) && counts.components >= 0);
  assert.equal(counts.records, lines.length);
  const listings = lines.map(line => JSON.parse(line));
  assert.ok(listings.every(row => typeof row.bundle === "string"));
  return { counts, listings };
}

async function run(input, { pid = process.pid, stop, timeout = 5000, limit = 24 << 20 } = {}) {
  const path = join(scratch, "catalog.xml.gz");
  await writeFile(path, input);
  const file = await open(path, "r");
  const controller = new AbortController();
  try {
    const child = spawn(reader, [String(pid)], {
      cwd: "/",
      env: {},
      shell: false,
      stdio: ["ignore", "pipe", "ignore", file.fd],
      timeout,
      killSignal: "SIGKILL",
      signal: controller.signal,
    });
    const chunks = [];
    let size = 0;
    let error;
    const closed = new Promise(resolve => {
      child.on("error", cause => { error = cause; });
      child.on("close", (code, signal) => resolve({ code, signal }));
    });
    child.stdout.on("error", cause => { error = cause; });
    child.stdout.on("data", chunk => {
      size += chunk.length;
      if (size > limit) {
        child.kill("SIGKILL");
        child.stdout.destroy();
        return;
      }
      chunks.push(chunk);
      if (chunks.length === 1) {
        if (stop === "cancel") {
          controller.abort();
        }
        if (stop === "close") {
          child.stdout.destroy();
        }
        if (stop === "stall") {
          child.stdout.pause();
        }
      }
    });
    // Drain any bytes left in the pipe after the timeout kills a stalled writer.
    child.once("exit", () => child.stdout.resume());
    const { code, signal } = await closed;
    if (error && error.name !== "AbortError") {
      throw error;
    }
    const result = code === 0 && !signal && !controller.signal.aborted && size <= limit
      ? complete(Buffer.concat(chunks)) : undefined;
    return { result, size, code, signal };
  } finally {
    await file.close();
  }
}

test("the checkout reader uses the open file and returns one listing per desktop bundle", async () => {
  const { result } = await run(sample);
  assert.deepEqual(result, {
    counts: { records: 2, components: 2 },
    listings: [
      { bundle: "app/org.example.Maps/x86_64/stable", name: "Maps & Hikes", summary: "Plan a trip" },
      { bundle: "app/org.example.Maps/x86_64/beta", name: "Maps & Hikes", summary: "Plan a trip" },
    ],
  });
  assert.equal((await run(sample, { pid: process.pid + 1 })).code, 1);
});

test("reject a missing, incomplete or inconsistent final record", () => {
  for (const line of ["", '{"records":0}\n', '{"records":0,"components":0}', '{"records":1,"components":1}\n']) {
    assert.throws(() => complete(Buffer.from(line)));
  }
});

// More than a pipe can hold, so the child is still writing when the first bytes arrive.
const large = gzipSync(`<components>${component.repeat(15000)}</components>`);

test("malformed XML, truncated gzip and oversize fields fail the entire read", async () => {
  for (const input of [
    gzipSync(`<components>${component}</wrong>`),
    gzipSync(`<components>${component}`),
    gzipSync(`<components>${component.replace("Maps", "x".repeat(16385))}</components>`),
    gzipSync(`<components>${component}</components>trailing`),
    gzipSync("<!DOCTYPE components><components/>"),
  ]) {
    assert.equal((await run(input)).code, 1);
  }
  const partial = await run(large.subarray(0, -1));
  assert.ok(partial.size > 0);
  assert.equal(partial.code, 1);
  assert.equal(partial.result, undefined);
});

test("cancel, timeout and the caller's byte limit kill the child and discard partial results", async () => {
  for (const options of [{ stop: "cancel" }, { stop: "stall", timeout: 500 }, { limit: 1024 }]) {
    const stopped = await run(large, options);
    assert.ok(stopped.size > 0);
    assert.equal(stopped.signal, "SIGKILL");
    assert.equal(stopped.result, undefined);
  }
});

test("closing stdout while stderr is ignored exits with an ordinary failure", async () => {
  const stopped = await run(large, { stop: "close" });
  assert.ok(stopped.size > 0);
  assert.equal(stopped.code, 1);
  assert.equal(stopped.result, undefined);
});

test("the reader enforces compressed, expanded and output byte limits", async () => {
  // Valid empty catalogs on either side of the caps, with each XML token under 64 KiB.
  const comment = `<!--${"x".repeat(32768)}-->`;
  const padded = (count, level) => Buffer.concat([
    gzipSync("<components>"), ...Array(count).fill(gzipSync(comment, { level })), gzipSync("</components>"),
  ]);
  assert.equal((await run(padded(2, 0))).result.counts.records, 0);
  assert.equal((await run(padded(512, 0))).code, 1);
  assert.equal((await run(padded(3072, 6))).code, 1);

  const many = `<component type="desktop-application"><name>${"x".repeat(16384)}</name>${bundle.repeat(16)}</component>`;
  const oversized = await run(gzipSync(`<components>${many.repeat(96)}</components>`));
  assert.ok(oversized.size > 23 << 20 && oversized.size <= 24 << 20);
  assert.equal(oversized.code, 1);
  assert.equal(oversized.result, undefined);
});
