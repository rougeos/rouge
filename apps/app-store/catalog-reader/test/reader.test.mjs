// A checkout proof of T2067's launch rules, independent of the app and the service.
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { mkdtemp, open, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { after, test } from "node:test";
import { fileURLToPath } from "node:url";
import { gzipSync } from "node:zlib";

const target = process.env.CARGO_TARGET_DIR || fileURLToPath(new URL("../target", import.meta.url));
const reader = join(target, "release", "catalog-reader");
const scratch = await mkdtemp(join(target, "trial-"));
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

function icon(name, size = 64, extra = "") {
  return `<icon type="cached" width="${size}" height="${size}"${extra}>${name}</icon>`;
}

test("both builds keep direct cached icon claims, including conflicting names at the same size", async () => {
  const longest = "a".repeat(251) + ".png";
  const icons = icon("org.example.Maps.desktop.png") + icon("_Maps-2&#46;png", 64, ' scale="1"') +
    icon(`<![CDATA[${longest}]]>`, 128);
  const withIcons = component.replace("</component>", icons + "</component>");
  const { result } = await run(gzipSync(`<components>${withIcons}${component}</components>`));
  const artwork = [
    { type: "cached", width: 64, height: 64, name: "org.example.Maps.desktop.png" },
    { type: "cached", width: 64, height: 64, name: "_Maps-2.png" },
    { type: "cached", width: 128, height: 128, name: longest },
  ];
  assert.deepEqual(result.listings.map(row => row.artwork), [artwork, artwork, undefined, undefined]);
});

test("unsupported icons and invalid PNG leaves leave a listing unchanged", async () => {
  const invalid = [
    `<description>${icon("nested.png")}</description>`,
    '<icon type="remote" width="64" height="64">remote.png</icon>',
    '<icon type="stock" width="64" height="64">stock.png</icon>',
    '<icon type="cached" height="64">unknown.png</icon>',
    '<icon type="cached" width="64" height="128">rectangle.png</icon>',
    icon("small.png", 48), icon("double.png", 128, ' scale="2"'), icon("bad.png", 64, ' scale="bad"'),
    ...["", ".png", ".hidden.png", "../foo.png", "sub/foo.png", "a\\b.png", "café.png", "a b.png",
      "file.svg", "file.PNG", "a".repeat(252) + ".png"].map(name => icon(name)),
  ].join("");
  const desktop = `<component type="desktop">${invalid}${bundle}</component>`;
  const { result } = await run(gzipSync(`<components>${desktop}</components>`));
  assert.deepEqual(result.listings, [{ bundle: "app/org.example.Maps/x86_64/stable" }]);
});

test("a seventeenth valid claim fails the import instead of concealing a conflict", async () => {
  const claims = icon("shared.png").repeat(16);
  const catalog = extra => gzipSync(`<components><component type="desktop">${bundle}${claims}${extra}</component></components>`);
  assert.equal((await run(catalog(icon("ignored.svg")))).result.listings[0].artwork.length, 16);
  const overflow = await run(catalog(icon("other.png")));
  assert.equal(overflow.code, 1);
  assert.equal(overflow.result, undefined);
});

const value = (key, text) => `<value key="FlatPort::${key}">${text}</value>`;
const custom = fields => `<custom>${fields}</custom>`;
const armBundle = bundle.replace("x86_64", "aarch64");
const app = fields => `<component type="desktop">${armBundle}<name>Maps</name>${fields}</component>`;
const armListing = { bundle: "app/org.example.Maps/aarch64/stable", name: "Maps" };
const rating = value("tier", "silver") + value("wayland", "native") + value("sandbox", "disclosed");
const disclosures = "secret-service-keyring,proprietary-extra-data";
const details = rating + value("disclosures", disclosures);
const tested = value("tested-version", "3&#46;84.1") + value("tested-arch", "x86_64") +
  value("tested-date", "<![CDATA[2026-12-26]]>");

test("FlatPort fields keep the reported hardware test separate from the bundle architecture", async () => {
  const unrelated = '<value key="Other::tier">gold</value>' + value("other", "ignored");
  const pending = value("tier", "pending") + value("wayland", "native") + value("sandbox", "strict");
  const apps = [
    app(custom(unrelated + details + tested + unrelated)),
    app(custom(details + tested.replace("x86_64", "x86_64,aarch64"))),
    app(custom(pending)),
    app(custom(unrelated)),
    app(""),
  ];
  const { result } = await run(gzipSync(`<components>${apps.join("")}</components>`));
  const record = {
    tier: "silver", wayland: "native", sandbox: "disclosed", disclosures,
    testedVersion: "3.84.1", testedArch: "x86_64", testedDate: "2026-12-26",
  };
  assert.deepEqual(result.listings, [
    { ...armListing, flatport: record },
    { ...armListing, flatport: { ...record, testedArch: "x86_64,aarch64" } },
    { ...armListing, flatport: { tier: "pending", wayland: "native", sandbox: "strict" } },
    armListing, armListing,
  ]);
});

test("misplaced, conflicting or incomplete FlatPort fields leave ordinary listings intact", async () => {
  const fields = details + tested;
  const rejected = [
    fields,
    `<description>${custom(fields)}</description>`,
    custom(`<other>${fields}</other>`),
    custom(fields.replace("silver", "<em>silver</em>")),
    custom(fields.replace("silver", "")),
    custom(fields.replace("silver", "sil&#10;ver")),
    custom(fields.replace("<value ", '<value xml:lang="de" ')),
    custom(fields.replace(value("sandbox", "disclosed"), "")),
    custom(details + value("tested-date", "2026-12-26")),
    custom(fields.replace(value("tested-arch", "x86_64"), "")),
    custom(fields + value("tier", "gold")),
    custom(value("tested-arch", "x86_64") + fields),
    custom(fields) + custom(value("disclosures", "direct-camera-v4l2")),
  ];
  const apps = rejected.map(app).join("") + app(custom(fields) + bundle) + app(custom(fields));
  const { result } = await run(gzipSync(`<components>${apps}</components>`));
  assert.deepEqual(result.listings.slice(0, -1), [
    ...rejected.map(() => armListing), armListing, { ...armListing, bundle: "app/org.example.Maps/x86_64/stable" },
  ]);
  assert.equal(result.listings.at(-1).flatport.tier, "silver");
});

test("FlatPort limits count decoded UTF-8 bytes across XML events without clipping a field", async () => {
  const maximum = "é".repeat(128);
  const codes = "a".repeat(1024);
  const entry = (version, list) => app(custom(rating + value("disclosures", list) +
    tested.replace("3&#46;84.1", version)));
  const apps = [
    entry(maximum, codes),
    entry(maximum + "&#49;", codes),
    entry(maximum, codes + "<![CDATA[b]]>"),
    entry("1", "b".repeat(16_385)),
  ];
  const { result } = await run(gzipSync(`<components>${apps.join("")}</components>`));
  assert.equal(result.listings[0].flatport.testedVersion, maximum);
  assert.equal(result.listings[0].flatport.disclosures, codes);
  assert.deepEqual(result.listings.slice(1), [armListing, armListing, armListing]);
});

test("reject a missing, incomplete or inconsistent final record", () => {
  for (const line of ["", '{"records":0}\n', '{"records":0,"components":0}', '{"records":1,"components":1}\n']) {
    assert.throws(() => complete(Buffer.from(line)));
  }
});

// More than a pipe can hold, so the child is still writing when the first bytes arrive.
const large = gzipSync(`<components>${component.repeat(15000)}</components>`);

test("malformed XML, truncated gzip and oversize fields fail the entire read", async () => {
  const invalidText = Buffer.from(`<components>${component}</components>`);
  invalidText[invalidText.indexOf("Maps")] = 0xff;
  for (const input of [
    gzipSync(invalidText),
    gzipSync(`<components>${component.replace("&amp;", "&unknown;")}</components>`),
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
