// Exercise Software's Kit client and helper protocol on generated catalogs.
import assert from "node:assert/strict";
import { mkdir, readdir, readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { beforeEach, test } from "node:test";
import { setTimeout as delay } from "node:timers/promises";
import { gzipSync } from "node:zlib";
import { bundleControllers } from "./bundleControllers.mjs";

const { folder, controllers } = await bundleControllers("catalog-reader", `
  export { appsService } from "@rouge-kit/system";
  export { startFakeService } from "@rouge-kit/system/testing";
  export { CatalogChanged, readCatalog } from "./src/readCatalog.ts";
  export { readCatalogIcon } from "./src/useStoreIcons.ts";
  export { iconShape } from "@rouge-kit/components/app-icons";
  export { resolveListings } from "./src/listings.ts";
`);
// In the native module's place: a picture is only named by what holds it.
let released = 0;
globalThis.__kitHost = { putPixels: () => ({ id: 1, release() { released++; } }) };

const { appsService, iconShape, startFakeService, CatalogChanged, readCatalog, readCatalogIcon, resolveListings } = controllers;

// This executable stands in only for the parser. Its open input carries generated
// records, including cases impossible to exercise with the production binary.
const helper = join(folder, "catalog-reader.cjs");
const marker = join(folder, "reading");
await writeFile(helper, `#!${process.execPath}
const fs = require("node:fs");
if (process.cwd() !== "/" || process.argv.length !== 3 || process.argv[2] !== String(process.ppid) ||
    process.env.KIT_APP_HELPER) process.exit(2);
const input = fs.fstatSync(3);
if (!input.isFile() || input.nlink !== 0 || (input.mode & 0o777) !== 0o600) process.exit(3);
try { fs.writeSync(3, "x"); process.exit(4); } catch (error) { if (error.code !== "EBADF") process.exit(5); }
const data = require("node:zlib").gunzipSync(fs.readFileSync(3));
const mode = data.toString("utf8", 0, data.indexOf(10));
const bytes = data.subarray(data.indexOf(10) + 1);
if (mode === "split") {
  const middle = bytes.indexOf("é") + 1;
  process.stdout.write(bytes.subarray(0, middle));
  setTimeout(() => process.stdout.write(bytes.subarray(middle)), 10);
} else {
  process.stdout.write(bytes, () => {
    if (mode === "failed") process.exitCode = 1;
    if (mode === "wait") {
      fs.writeFileSync(${JSON.stringify(marker)}, String(process.pid));
      setInterval(() => {}, 1000);
    }
  });
}
`, { mode: 0o700 });

const bundle = "app/org.example.Maps/x86_64/stable";
const row = { bundle, name: "Café", summary: "Maps & trails" };
const lines = (...records) => records.map(value => JSON.stringify(value) + "\n").join("");
const counts = { components: 1, records: 1 };
const complete = lines(row, counts);

const id = "com.rougeos.Store";
const cache = join(folder, id, "cache");
await mkdir(cache, { recursive: true });
const source = appsService.list.read({ apps: [], sources: [{
  name: "store", title: "Store", ours: true, state: "on", branch: "stable", mark: "supplier",
  catalogue: { path: "/unused", asked: 10, mark: "edition", source_mark: "supplier" },
}] }).sources[0];
Object.defineProperty(source.catalogue.value, "path", {
  get() { throw new Error("Unexpected catalog path access"); },
});

let answer;
beforeEach(async t => {
  answer = assert.fail;
  const service = await startFakeService(appsService.list.service, call => answer(call));
  t.after(() => service.stop());
  for (const [name, value] of Object.entries({
    KIT_APP_ID: id, KIT_APP_HELPER: helper, XDG_CACHE_HOME: cache, XDG_RUNTIME_DIR: service.folder,
  })) {
    const saved = process.env[name];
    process.env[name] = value;
    t.after(() => {
      if (saved === undefined) delete process.env[name];
      else process.env[name] = saved;
    });
  }
  t.after(async () => assert.deepEqual(await readdir(cache), []));
});

const marks = { source: "store", source_mark: "supplier", catalogue_mark: "edition" };
function transfer(serve, signal = new AbortController().signal, origin = source) {
  answer = call => {
    assert.equal(call.method, "Text");
    assert.equal(call.isFollowed, true);
    assert.deepEqual(call.parameters, { ...marks, source: origin.name });
    serve(call);
  };
  return readCatalog(origin, "x86_64", signal, "fr");
}

function send(call, bytes, size = bytes.length) {
  call.progress({ bytes: bytes.toString("base64"), size });
}

function packed(data, mode = "ok") {
  return gzipSync(Buffer.concat([Buffer.from(mode + "\n"), Buffer.from(data)]));
}

function read(data, mode, signal, origin) {
  return transfer(call => {
    const bytes = packed(data, mode);
    send(call, bytes.subarray(0, 5), bytes.length);
    send(call, bytes.subarray(5), bytes.length);
    call.answer({ end: "done" });
  }, signal, origin);
}

test("only the listing resolver chooses a build after a complete transfer", async () => {
  const beta = { bundle: "app/org.example.Maps/x86_64/beta" };
  const arm = { bundle: "app/org.example.Maps/aarch64/stable", name: "Other" };
  const entries = await read(lines(beta, row, arm, { records: 3, components: 2 }), "split");
  assert.deepEqual(entries, [beta, row, arm]);
  const { rows } = resolveListings(source, "x86_64", entries);
  assert.deepEqual(rows.map(item => item.name), [row.name]);
  assert.deepEqual(await read(lines({ components: 0, records: 0 })), []);
});

const flatport = { ...source, name: "flatport", title: "Flatport", isOurs: false };
const fields = {
  tier: "silver", wayland: "native", sandbox: "disclosed",
  disclosures: "secret-service-keyring,proprietary-extra-data",
  testedVersion: "3.84.1", testedArch: "x86_64", testedDate: "2026-12-26",
};
function readResults(records, origin = flatport) {
  return read(lines(...records, { components: records.length, records: records.length }), "ok", undefined, origin);
}

test("the hardware result retains its release, architectures and date even on another architecture", async () => {
  const entries = await readResults([
    { ...row, bundle: "app/org.example.Maps/aarch64/stable", flatport: fields },
    { ...row, flatport: { ...fields, testedArch: "x86_64,aarch64", testedDate: "2024-02-29" } },
  ]);
  const [arm] = resolveListings(flatport, "aarch64", entries).rows;
  assert.deepEqual(arm.flatport, {
    wayland: "native", sandbox: "disclosed", disclosures: ["secret-service-keyring", "proprietary-extra-data"],
    tested: { tier: "silver", version: "3.84.1", architectures: ["x86_64"], date: "2026-12-26" },
  });
  const [x86] = resolveListings(flatport, "x86_64", entries).rows;
  assert.deepEqual(x86.flatport.tested.architectures, ["x86_64", "aarch64"]);
  assert.equal(x86.flatport.tested.date, "2024-02-29");
});

test("without a hardware test even a published tier does not supply a rating", async () => {
  const details = { wayland: "native", sandbox: "strict" };
  const entries = await readResults([row, ...["pending", "gold", "compatible"].map(tier => ({
    ...row, flatport: { ...details, tier },
  }))]);
  assert.deepEqual(entries[0], row);
  for (const entry of entries.slice(1)) {
    assert.deepEqual(entry.flatport.details, { ...details, disclosures: [] });
  }
});

test("unknown codes, malformed fields or a partial test drop the optional record alone", async () => {
  const invalid = [
    null, true, [], {}, { ...fields, extra: "new" }, { ...fields, wayland: "x11" },
    { ...fields, sandbox: "root" }, { ...fields, disclosures: "unknown" },
    { ...fields, disclosures: "secret-service-keyring,secret-service-keyring" },
    { ...fields, tier: "pending" }, { ...fields, tier: "platinum" }, { ...fields, tier: undefined },
    { ...fields, testedArch: undefined }, { ...fields, testedDate: undefined }, { ...fields, testedVersion: undefined },
    { ...fields, testedVersion: "é".repeat(129) }, { ...fields, testedVersion: "" },
    { ...fields, testedVersion: "abc\u202edef" }, { ...fields, testedVersion: "1\n2" },
    { ...fields, testedDate: "2026-02-29" }, { ...fields, testedDate: "2026-13-34" },
    { ...fields, testedDate: "2026-1-03" }, { ...fields, testedArch: ["x86_64"] },
    { ...fields, testedArch: "x86_64,arm64" }, { ...fields, testedArch: "aarch64,aarch64" },
  ];
  const entries = await readResults(invalid.map(flatport => ({ ...row, flatport })));
  assert.deepEqual(entries, invalid.map(() => row));
});

test("a label, another source, changed marks or a different bundle cannot inherit the test", async () => {
  const entry = { ...row, flatport: fields };
  const entries = await readResults([entry]);
  assert.equal(resolveListings(flatport, "x86_64", [entry]).rows[0].flatport, undefined);
  for (const other of [
    { ...flatport, name: "flathub" }, { ...flatport, name: "FlatPort" }, { ...flatport, isOurs: true },
  ]) {
    assert.deepEqual(await readResults([entry], other), [row]);
    assert.equal(resolveListings(other, "x86_64", entries).rows[0].flatport, undefined);
  }
  const mark = { kind: "value", value: "new" };
  for (const other of [
    { ...flatport, mark, catalogue: { kind: "value", value: { mark: source.catalogue.value.mark, sourceMark: mark } } },
    { ...flatport, catalogue: { kind: "value", value: { mark, sourceMark: source.mark } } },
  ]) {
    assert.equal(resolveListings(other, "x86_64", entries).rows[0].flatport, undefined);
  }
  const moved = { ...entries[0], bundle: "app/org.example.Maps/x86_64/beta" };
  assert.equal(resolveListings(flatport, "x86_64", [moved]).rows[0].flatport, undefined);
  const unsupported = await readResults([{ ...entry, bundle: "app/org.example.Maps/riscv64/stable" }]);
  assert.equal(resolveListings(flatport, "riscv64", unsupported).rows[0].flatport, undefined);
});

test("cached icons keep the exact name, size and competing claims until matching", async () => {
  const icon = { type: "cached", name: "different-name.png", width: 64, height: 64 };
  const large = { ...icon, width: 128, height: 128 };
  const entry = { ...row, artwork: [icon, large] };
  const entries = await read(lines(entry, counts));
  assert.deepEqual(entries, [entry]);
  assert.deepEqual(resolveListings(source, "x86_64", entries).rows[0].artwork,
    [{ size: 64, name: icon.name }, { size: 128, name: large.name }]);
  const rival = { ...row, bundle: "app/org.example.Rival/x86_64/stable", artwork: [icon] };
  const clash = await read(lines(entry, rival, { components: 2, records: 2 }));
  assert.deepEqual(resolveListings(source, "x86_64", clash).rows[0].artwork, [{ size: 128, name: large.name }]);
  for (const artwork of [[{ ...icon, name: "../other.png" }], [{ ...icon, height: 32 }],
    [{ ...icon, type: "remote" }], [{ ...icon, scale: 2 }], Array(17).fill(icon)]) {
    await assert.rejects(read(lines({ ...row, artwork }, counts)), /Invalid catalog listing/);
  }
});

test("absent helper, cache or matching marks never start an import", async () => {
  const disputed = { mark: source.catalogue.value.mark, sourceMark: { kind: "value", value: "previous" } };
  for (const changed of [
    { isOn: false }, { catalogue: { kind: "missing", reason: "never-fetched" } },
    { catalogue: { kind: "value", value: disputed } },
  ]) {
    assert.equal(await transfer(assert.fail, undefined, { ...source, ...changed }), undefined);
  }
  delete process.env.XDG_CACHE_HOME;
  assert.equal(await transfer(assert.fail), undefined);
  process.env.XDG_CACHE_HOME = cache;
  delete process.env.KIT_APP_HELPER;
  assert.equal(await transfer(assert.fail), undefined);
  process.env.KIT_APP_HELPER = join(folder, "absent");
  await assert.rejects(read(complete), { code: "ENOENT" });
});

test("Text must confirm a nonempty bounded catalog before the parser can run", async () => {
  await assert.rejects(transfer(call => {
    send(call, packed(complete).subarray(0, -2));
    call.answer({ end: "done" });
  }));
  process.env.KIT_APP_HELPER = join(folder, "absent");
  function finish(end) {
    return transfer(call => {
      send(call, packed(complete));
      end(call);
    });
  }
  await assert.rejects(finish(call => call.answer({ end: "changed" })), CatalogChanged);
  await assert.rejects(finish(call => call.fail("UnknownSource")), CatalogChanged);
  assert.equal(await finish(call => call.fail("Busy")), undefined);
  assert.equal(await finish(call => call.fail("Failed")), undefined);
  assert.equal(await finish(call => call.answer({ end: "unknown" })), undefined);
  await assert.rejects(finish(call => call.close()), { name: "CatalogInterrupted" });
  assert.equal(await transfer(call => call.answer({ end: "done" })), undefined);
  process.env.XDG_RUNTIME_DIR = join(folder, "absent");
  await assert.rejects(transfer(assert.fail), { name: "CatalogInterrupted" });
});

test("Text rejects oversized parts, inconsistent totals and truncated or excess data before running the reader", async () => {
  process.env.KIT_APP_HELPER = join(folder, "absent");
  for (const parts of [
    [[1, (16 << 20) + 1]], [[524289, 524289]], [[1, 2], [2, 3]], [[1, 2]], [[2, 1]], [[1, 1.5]], [[0, 1]], [[1, 0]],
  ]) {
    assert.equal(await transfer(call => {
      for (const [length, total] of parts) send(call, Buffer.alloc(length), total);
      call.answer({ end: "done" });
    }), undefined);
  }
});

test("a partial stream, invalid fields, inconsistent counts or unsuccessful exit rejects the whole import", async () => {
  for (const data of [
    "", lines(row), complete.trimEnd(), complete + lines(row), complete + lines(counts), lines(row, row, counts),
    "invalid\n" + complete, lines({ records: 0, components: -1 }),
    lines(row, { records: 1, components: 0 }), lines(row, { records: 1, components: 1.5 }),
    lines(row, { records: 1, components: 20_001 }), lines(row, { records: 1 }),
    lines({ bundle, name: 12 }, counts), lines({ bundle, summary: "é".repeat(8193) }, counts),
    lines({ name: "Missing bundle" }, counts), lines({ bundle, artwork: [] }, counts),
    Buffer.concat([Buffer.from(complete), Buffer.from([0xc3])]),
  ]) {
    await assert.rejects(read(data));
  }
  await assert.rejects(read(complete, "failed"), /reader failed/);
});

test("a long unfinished line and too many complete rows both exceed the reader's limits", async () => {
  await assert.rejects(read(" ".repeat(300 << 10) + complete), /line limit|Unexpected catalog output/);
  const long = lines({ bundle }).repeat(30_001) + lines({ records: 30_001, components: 2_000 });
  await assert.rejects(read(long), /Invalid catalog listing/);
});

test("cancellation before or during Text stops the transfer", async () => {
  await assert.rejects(transfer(assert.fail, AbortSignal.abort()), { name: "AbortError" });
  const request = new AbortController();
  await assert.rejects(transfer(call => {
    send(call, packed(complete));
    request.abort();
  }, request.signal), { name: "AbortError" });
});

test("cancellation kills and collects the running helper before releasing the read", async () => {
  const request = new AbortController();
  const stopped = assert.rejects(read(lines(row), "wait", request.signal), { name: "AbortError" });
  let pid;
  try {
    for (let i = 0; !pid && i < 300; i++) {
      await delay(10);
      pid = Number(await readFile(marker, "utf8").catch(() => ""));
    }
    assert.ok(pid);
  } finally {
    request.abort();
    await stopped;
  }
  assert.throws(() => process.kill(pid, 0), { code: "ESRCH" });
  assert.deepEqual(await read(complete), [row]);
});

const name = "a-different-name.png";
const [listing] = resolveListings(source, "x86_64", [{
  ...row, artwork: [64, 128].map(width => ({ type: "cached", name, width, height: width })),
}]).rows;
const opaque = Buffer.from([0, 7, 200, 255]);
const picture = { item: 0, kind: "png", bytes: opaque.toString("base64") };

test("Art skips a disabled, replaced or mismatched source before asking for bytes", async () => {
  for (const candidate of [
    { ...listing, origin: { ...source, isOn: false } },
    { ...listing, origin: { ...source, mark: { kind: "value", value: "new" } } },
    { ...listing, source: "other" },
  ]) {
    assert.equal(await readCatalogIcon(candidate, listing.artwork[0], 64, new AbortController().signal, assert.fail), undefined);
  }
});

test("Art asks for the declared size and keeps the decoder's dimensions and ownership", async () => {
  for (const variant of listing.artwork) {
    const target = variant.size === 64 ? 128 : 64;
    answer = call => {
      assert.equal(call.method, "Art");
      assert.equal(call.isFollowed, true);
      assert.deepEqual(call.parameters, { size: variant.size, catalogue: { ...marks, names: [name] } });
      call.progress({ picture });
      call.answer({ end: "done" });
    };
    let opened;
    const pixels = { width: 37, height: 26, rgba: new Uint8Array(37 * 26 * 4).fill(255) };
    const { signal } = new AbortController();
    const result = await readCatalogIcon(listing, variant, target, signal, async ({ file, ...options }) => {
      opened = file;
      assert.deepEqual(options, {
        size: { width: target, height: target }, fit: "contain", formats: ["png"], isBackground: target === 64, signal,
      });
      assert.equal((await file.stat()).nlink, 0);
      await assert.rejects(file.write("x"), { code: "EBADF" });
      assert.deepEqual(await file.readFile(), opaque);
      return { kind: "pixels", pixels };
    });
    assert.equal(opened.fd, -1);
    assert.deepEqual([result.width, result.height], [37, 26]);
    // Looked at as every app's icon is, for the shape AppIcon draws it in (a wide one stays whole).
    assert.equal(iconShape(result), "other");
  }
});

test("a missing or provisional picture never reaches the decoder", async () => {
  function readArt(end, part = picture) {
    answer = call => {
      call.progress({ picture: part });
      end(call);
    };
    return readCatalogIcon(listing, listing.artwork[0], 64, new AbortController().signal, assert.fail);
  }
  const done = call => call.answer({ end: "done" });
  assert.equal(await readArt(done, { item: 0, bytes_missing: "unavailable" }), undefined);
  assert.equal(await readArt(done, { ...picture, kind: "svg" }), undefined);
  await assert.rejects(readArt(call => call.answer({ end: "changed" })), CatalogChanged);
  await assert.rejects(readArt(call => call.fail("UnknownSource")), CatalogChanged);
  await assert.rejects(readArt(call => call.close()), { name: "CatalogInterrupted" });
  await assert.rejects(readArt(call => call.fail("Busy")), /Incomplete catalog artwork/);
  await assert.rejects(readArt(done, { ...picture, item: 1 }), /Incomplete catalog artwork/);
});

test("a picture returned after cancellation is released before the read ends", async () => {
  const request = new AbortController();
  const before = released;
  answer = call => {
    call.progress({ picture });
    call.answer({ end: "done" });
  };
  await assert.rejects(readCatalogIcon(listing, listing.artwork[0], 64, request.signal, async () => {
    request.abort();
    return { kind: "pixels", pixels: { width: 2, height: 2, rgba: new Uint8Array(16) } };
  }), { name: "AbortError" });
  assert.equal(released, before + 1);
});

test("two Art calls keep their places until their decoders finish, even across views", { timeout: 5000 }, async () => {
  const both = Promise.withResolvers();
  const finish = Promise.withResolvers();
  let calls = 0;
  let decoding = 0;
  answer = call => {
    calls++;
    call.progress({ picture });
    call.answer({ end: "done" });
  };
  const reads = [0, 1, 2].map(() => readCatalogIcon(listing, listing.artwork[0], 64,
    new AbortController().signal, async () => {
      if (++decoding === 2) both.resolve();
      await finish.promise;
      return { kind: "unsupported" };
    }));
  await both.promise;
  assert.equal(calls, 2);
  finish.resolve();
  assert.deepEqual(await Promise.all(reads), [undefined, undefined, undefined]);
  assert.equal(calls, 3);
});
