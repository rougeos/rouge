#!/usr/bin/env node
// The framework's side of the picture helper against the real one, with real files (T681):
//
//   node packages/pictures/test/realHelper.mjs HELPER WORK [--in-flatpak]
//
// HELPER is the helper's path, WORK an empty folder this may write in. It needs this file, and
// src/helper.ts beside it as in the package; nothing else of the framework's, no network and no
// display. It runs as an ordinary user, on Linux. One line a check, PASS or FAIL; the exit status is
// 1 if one failed. The base's image tests run it: the helper is only on that image. What a broken
// or hostile answer does is checked with a stand-in, everywhere (readPicture.test.mjs).
//
// With `--in-flatpak` it runs inside a Flatpak whose framework extension has the helper at HELPER, and
// each file goes through Flatpak's portal. There is no PDF there yet.
import { readdirSync, readFileSync, writeFileSync } from "node:fs";
import { open } from "node:fs/promises";
import { join } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";
import { crc32, deflateSync } from "node:zlib";
import { askHelper, helperInFlatpak } from "../src/helper.ts";

const [path, work, where] = process.argv.slice(2);
if (!path || !work || (where && where !== "--in-flatpak")) {
  console.error("usage: realHelper.mjs HELPER WORK [--in-flatpak]");
  process.exit(2);
}
const helper = where ? helperInFlatpak(path) : { command: [path], isInFlatpak: false };

//
// The files. 60 by 40, in quarters: red and green above, blue and gray below.
//

const QUARTERS = [[200, 60, 40], [40, 160, 60], [40, 60, 200], [128, 128, 128]];
const quarterAt = (x, y) => QUARTERS[(y < 0.5 ? 0 : 2) + (x < 0.5 ? 0 : 1)];

function png(width, height) {
  const chunk = (type, data) => {
    const body = Buffer.concat([Buffer.from(type), data]);
    const [length, check] = [Buffer.alloc(4), Buffer.alloc(4)];
    length.writeUInt32BE(data.length);
    check.writeUInt32BE(crc32(body));
    return Buffer.concat([length, body, check]);
  };
  const row = (y) => {
    const bytes = Buffer.alloc(1 + width * 3);
    for (let x = 0; x < width; x++) bytes.set(quarterAt(x / width, y / height), 1 + x * 3);
    return bytes;
  };
  const [top, bottom] = [row(0), row(height - 1)];
  const header = Buffer.alloc(13);
  header.writeUInt32BE(width, 0);
  header.writeUInt32BE(height, 4);
  header.set([8, 2, 0, 0, 0], 8);
  const rows = Buffer.concat(Array.from({ length: height }, (_, y) => (y < height / 2 ? top : bottom)));
  return Buffer.concat([
    Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk("IHDR", header), chunk("IDAT", deflateSync(rows, { level: 1 })), chunk("IEND", Buffer.alloc(0)),
  ]);
}

/** Two pages, the second twice as large, each in the quarters. */
function pdf() {
  const paint = (w, h) => [[0, 1], [1, 1], [0, 0], [1, 0]]
    .map(([x, y], i) => `${QUARTERS[i].map((c) => (c / 255).toFixed(4)).join(" ")} rg ${(x * w) / 2} ${(y * h) / 2} ${w / 2} ${h / 2} re f`).join("\n");
  const stream = (text) => `<< /Length ${text.length} >>\nstream\n${text}\nendstream`;
  const objects = [
    "<< /Type /Catalog /Pages 2 0 R >>", "<< /Type /Pages /Kids [3 0 R 4 0 R] /Count 2 >>",
    "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 60 40] /Contents 5 0 R /Resources << >> >>",
    "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 120 80] /Contents 6 0 R /Resources << >> >>",
    stream(paint(60, 40)), stream(paint(120, 80)),
  ];
  let text = "%PDF-1.4\n";
  const at = objects.map((object, i) => {
    const start = text.length;
    text += `${i + 1} 0 obj\n${object}\nendobj\n`;
    return start;
  });
  const table = text.length;
  text += `xref\n0 ${objects.length + 1}\n0000000000 65535 f \n${at.map((n) => `${String(n).padStart(10, "0")} 00000 n \n`).join("")}`;
  return Buffer.from(`${text}trailer\n<< /Size ${objects.length + 1} /Root 1 0 R >>\nstartxref\n${table}\n%%EOF\n`);
}

const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="60" height="40">${QUARTERS
  .map((color, i) => `<rect x="${(i % 2) * 30}" y="${i < 2 ? 0 : 20}" width="30" height="20" fill="rgb(${color})"/>`).join("")}</svg>`;

// The same quarters as a JPEG.
const JPEG = `/9j/4AAQSkZJRgABAQAASABIAAD/wAARCAAoADwDASIAAhEBAxEB/8QAHwAAAQUBAQEBAQEAAAAAAAAAAAECAwQFBgcICQoL/8QAtRAAAgEDAwIEAwUF
BAQAAAF9AQIDAAQRBRIhMUEGE1FhByJxFDKBkaEII0KxwRVS0fAkM2JyggkKFhcYGRolJicoKSo0NTY3ODk6Q0RFRkdISUpTVFVWV1hZWmNkZWZnaGlq
c3R1dnd4eXqDhIWGh4iJipKTlJWWl5iZmqKjpKWmp6ipqrKztLW2t7i5usLDxMXGx8jJytLT1NXW19jZ2uHi4+Tl5ufo6erx8vP09fb3+Pn6/8QAHwEA
AwEBAQEBAQEBAQAAAAAAAAECAwQFBgcICQoL/8QAtREAAgECBAQDBAcFBAQAAQJ3AAECAxEEBSExBhJBUQdhcRMiMoEIFEKRobHBCSMzUvAVYnLRChYk
NOEl8RcYGRomJygpKjU2Nzg5OkNERUZHSElKU1RVVldYWVpjZGVmZ2hpanN0dXZ3eHl6goOEhYaHiImKkpOUlZaXmJmaoqOkpaanqKmqsrO0tba3uLm6
wsPExcbHyMnK0tPU1dbX2Nna4uPk5ebn6Onq8vP09fb3+Pn6/9sAQwABAQEBAQECAQECAwICAgMEAwMDAwQFBAQEBAQFBgUFBQUFBQYGBgYGBgYGBwcH
BwcHCAgICAgJCQkJCQkJCQkJ/9sAQwEBAQECAgIEAgIECQYFBgkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJ
/90ABAAE/9oADAMBAAIRAxEAPwD4fooor/O8/wCkAK2vD3/IYh/4F/6Caxa2vD3/ACGIf+Bf+gmtKPxo/A/pWf8AJruJP+wHF/8ApioenUUUV7h/xNhR
RRQB/9D8p/8Ahdn/AFDP/I3/ANro/wCF2f8AUM/8jf8A2uvB6K/1y/4p2eDn/Qn/APK+J/8Alx6X/E9/it/0Nf8Ayjh//lR7x/wuz/qGf+Rv/tdej/CT
4if8Jp8QtP8ADX2P7N9p83955m/bsid/u7VznbjrXyBXun7NX/Ja9F/7ef8A0mlr4nxL+gL4S5dw5mGYYPKeWrSo1Zxft8Q7SjCTi7Oq07NJ2aafVHBm
v0wPEXiDC1MhzfMfaYbExdKpH2VGPNTqJwnHmjTUleLavFqSvdNPU/SD/hCf+nn/AMc/+yo/4Qn/AKef/HP/ALKu8or/ACH/AOIZ5H/z4/8AJpf/ACR+
Kf8AEvXB/wD0B/8AlSr/APJnB/8ACE/9PP8A45/9lR/whP8A08/+Of8A2Vd5RR/xDPI/+fH/AJNL/wCSD/iXrg//AKA//KlX/wCTP//R/C+iiiv+kg/l
cK90/Zq/5LXov/bz/wCk0teF17p+zV/yWvRf+3n/ANJpa/NvGX/kj81/7B63/puR6uRf79R/xR/NH6uUUUV/gAf0mFFFFAH/2Q==`;

const FILES = {
  small: png(60, 40),
  // Long enough to be ended in the middle: 48 million pixels.
  large: png(8000, 6000),
  cut: png(600, 400).subarray(0, 300),
  jpeg: Buffer.from(JPEG, "base64"),
  svg: Buffer.from(svg),
  pdf: pdf(),
  text: Buffer.from("no picture at all\n".repeat(50)),
};

//
// The checks.
//

let failures = 0;
const check = (name, ok, seen) => {
  if (!ok) failures++;
  console.log(`${ok ? "PASS" : "FAIL"} pictures.${name}: ${JSON.stringify(seen)}`);
};

const files = {};
for (const [name, bytes] of Object.entries(FILES)) {
  writeFileSync(join(work, name), bytes);
  files[name] = await open(join(work, name), "r");
}

const why = [];
const read = (file, more = {}) => askHelper(helper, {
  file, size: { width: 30, height: 30 }, fit: "contain", formats: ["jpeg", "png", "svg", "pdf"], isBackground: false, signal: new AbortController().signal, ...more,
}, (reason) => why.push(reason));

/** The result without its pixels, and whether its quarters have the colors they should. */
function told(result) {
  const { pixels, ...facts } = result;
  if (!pixels) return facts;
  const { width, height, rgba } = pixels;
  const isRight = [0, 1, 2, 3].every((i) => {
    const [x, y] = [Math.floor(width * (i % 2 ? 0.75 : 0.25)), Math.floor(height * (i < 2 ? 0.25 : 0.75))];
    const at = (y * width + x) * 4;
    return QUARTERS[i].every((c, n) => Math.abs(c - rgba[at + n]) <= 6) && rgba[at + 3] === 255;
  });
  return { ...facts, size: [width, height], isRight };
}
const same = (a, b) => JSON.stringify(a) === JSON.stringify(b);
const pixels60 = { width: 60, height: 40, unit: "pixels" };
const isIn = (result, format, size, more = {}) => {
  const want = { original: pixels60, page: 1, pages: 1, ...more };
  return result.kind === "pixels" && result.format === format && same(result.size, size) && result.isRight
    && same(result.original, want.original) && result.page === want.page && result.pages === want.pages;
};

/** The processes that this one has started and that are still there, but for those already dead. */
const children = () => readdirSync("/proc").filter((pid) => /^\d+$/.test(pid)).filter((pid) => {
  try {
    const [state, parent] = readFileSync(`/proc/${pid}/stat`, "utf8").replace(/^.*\) /s, "").split(" ");
    return Number(parent) === process.pid && state !== "Z";
  } catch {
    return false;
  }
});

let seen = told(await read(files.small));
check("png-contained", isIn(seen, "png", [30, 20]), seen);
seen = told(await read(files.small, { size: { width: 500, height: 500 } }));
check("png-never-enlarged", isIn(seen, "png", [60, 40]), seen);
seen = told(await read(files.jpeg, { fit: "cover", size: { width: 24, height: 24 }, isBackground: true }));
check("jpeg-covers-a-square", isIn(seen, "jpeg", [24, 24]), seen);
seen = told(await read(files.svg, { size: { width: 120, height: 120 } }));
check("svg-fills-the-box", isIn(seen, "svg", [120, 80]), seen);
if (helper.isInFlatpak) {
  seen = await read(files.pdf);
  check("no-pdf-in-a-flatpak", same(seen, { kind: "unsupported" }), seen);
} else {
  seen = told(await read(files.pdf, { page: 2, size: { width: 240, height: 240 } }));
  check("pdf-second-page", isIn(seen, "pdf", [240, 160], { original: { width: 120, height: 80, unit: "points" }, page: 2, pages: 2 }), seen);

  seen = await read(files.pdf, { page: 3 });
  check("no-such-page", same(seen, { kind: "noSuchPage", pages: 2 }), seen);
}
seen = await read(files.pdf, { formats: ["jpeg", "png"] });
check("a-format-not-asked-for", same(seen, { kind: "unsupported" }), seen);
seen = await read(files.text);
check("no-picture-at-all", same(seen, { kind: "unsupported" }), seen);
seen = await read(files.cut);
check("a-picture-cut-short", same(seen, { kind: "damaged" }), seen);

// One open file, as Quick Look decodes a changed one again from its start.
seen = [await read(files.small), await read(files.small), ...await Promise.all([read(files.small), read(files.small)])];
await files.small.readFile();
seen = [...seen, await read(files.small)].map(told);
check("one-open-file-many-times", seen.every((one) => isIn(one, "png", [30, 20])), seen.map(({ kind }) => kind));
check("the-file-stays-open", (await files.small.stat()).isFile(), {});

// Ended in the middle.
const whole = performance.now();
seen = told(await read(files.large, { size: { width: 4000, height: 4000 } }));
const took = Math.round(performance.now() - whole);
check("a-large-picture", isIn(seen, "png", [4000, 3000], { original: { width: 8000, height: 6000, unit: "pixels" } }), { ...seen, ms: took });

// The file's own size, for a window that takes its own from it, while the picture is still decoded.
for (const [name, file, want, more] of [
  ["png", files.large, { format: "png", original: { width: 8000, height: 6000, unit: "pixels" }, page: 1, pages: 1 }, {}],
  ["pdf", files.pdf, { format: "pdf", original: { width: 120, height: 80, unit: "points" }, page: 2, pages: 2 }, { page: 2 }],
].filter(([name]) => name !== "pdf" || !helper.isInFlatpak)) {
  const facts = [];
  const start = performance.now();
  const result = await read(file, {
    size: { width: 4000, height: 4000 }, ...more,
    onFacts: (told) => facts.push({ told, ms: Math.round((performance.now() - start) * 10) / 10, running: children().length }),
  });
  // For the short PDF either may come first; the large picture is still running when its facts come.
  const isInTime = name === "pdf" || facts[0]?.running > 0;
  check(`facts-first-${name}`, result.kind === "pixels" && facts.length === 1 && same(facts[0].told, want) && isInTime && children().length === 0, {
    facts, ms: Math.round(performance.now() - start),
  });
}

const showing = new AbortController();
const answer = read(files.large, { size: { width: 4000, height: 4000 }, signal: showing.signal });
await sleep(Math.min(40, took / 3));
const running = children().length;
const from = performance.now();
showing.abort();
seen = await answer;
check("canceled-once-it-has-gone", running === 1 && same(seen, { kind: "canceled" }) && children().length === 0, {
  ...seen, running, left: children().length, ms: Math.round((performance.now() - from) * 10) / 10,
});

// An arrow key held: each showing ended by the next.
const canceled = [];
let most = 0;
let last = new AbortController();
for (let i = 0; i < 20; i++) {
  canceled.push(read(files.large, { signal: last.signal }));
  await sleep(25);
  most = Math.max(most, children().length);
  last.abort();
  last = new AbortController();
}
// In a Flatpak one that is ended goes once its sandbox has started, up to 80 ms later (T1016): a few
// overlap there, and never more than those.
const atMost = helper.isInFlatpak ? 4 : 1;
seen = told(await read(files.small, { signal: last.signal }));
const kinds = (await Promise.all(canceled)).map(({ kind }) => kind);
check("twenty-quick-changes", isIn(seen, "png", [30, 20]) && kinds.every((kind) => kind === "canceled") && most <= atMost && children().length === 0, {
  last: seen.kind, canceled: kinds.filter((kind) => kind === "canceled").length, most, left: children().length,
});

check("nothing-failed", why.length === 0, why);
await Promise.all(Object.values(files).map((file) => file.close()));
console.log(`${failures} failed`);
process.exitCode = failures ? 1 : 0;
